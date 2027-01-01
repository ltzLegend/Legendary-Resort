//! The part that talks to the game (calls as in the resort's other plugins).
use crate::{ask::{self, LINES, SAY}, hands, plan::*};
include!("../../common/caps.rs");
use std::{ffi::{c_char, c_void, CStr, CString}, sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::*}, time::Instant};
#[repr(C)] #[derive(Clone, Copy, Default)] struct PadState { buttons: u16, left: u8, right: u8, sticks: [i16; 4] }
type HeardWord = extern "C" fn(*const c_char, *const c_char, *mut c_void); type Typed = extern "C" fn(u32, u16, u8, i32, i32, i32, i32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn getPadState(out: *mut PadState) -> i32; fn keyboardHandlerRegister(h: Typed); fn keyboardHandlerUnregister(h: Typed); fn blockGameKey(vk: i32);
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn drawPoly(p: *const f32, n: i32, c: u32); fn drawTextFont(s: *const c_char, x: f32, y: f32, size: f32, c: u32, align: i32, font: i32); fn getTextWidthFont(s: *const c_char, size: f32, font: i32) -> f32; fn createTextureFromPixels(px: *const u32, w: i32, h: i32) -> i32; fn drawImage(t: i32, x: f32, y: f32, w: f32, h: f32, o: f32);
    fn eventSubscribe(m: *mut c_void, name: *const c_char, h: HeardWord, ctx: *mut c_void) -> i32; fn eventUnsubscribe(id: i32) -> i32;
}
/// Is somebody in one of the game's own scenes (its workout, sitting down, a talk)? Our lines would stand in its picture and take its buttons.
const SCENE: u64 = 0x44F20B4EC549384F;
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const HOLD_OFF: u64 = 0xF863094301664992; const NO_WANDERING: u64 = 0xB1C4929E3F0CECF8; const BUILD: u32 = 1794606036;
/// What a button does otherwise and must not while a line stands on it: jumping and climbing for all, then reloading, getting into a car, ducking, cover and striking.
const NO_JUMP: u64 = 0xD9D0E1C0; const OTHER: [&[u64]; 4] = [&[], &[0xE30CD707], &[0xCEFD9220], &[0xDB096B85, 0xDE794E3E, 0xB2F377E8]];
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false); static ORDER: AtomicU32 = AtomicU32::new(0); static EAR: AtomicI32 = AtomicI32::new(0);
fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryAsk139 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
/// A test followed through the window's picture while another program lies over it (LegendaryWatch.txt in the mods folder begins with "on").
fn watched() -> bool {
    static BEGAN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new(); static ASKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); static ON: AtomicBool = AtomicBool::new(false); let now = BEGAN.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1; let was = ASKED.load(Relaxed);
    if was == 0 || now - was >= 2000 { ASKED.store(now, Relaxed); ON.store(std::env::current_exe().ok().and_then(|p| std::fs::read_to_string(p.parent()?.join("mods").join("LegendaryWatch.txt")).ok()).is_some_and(|s| s.trim_start().starts_with("on")), Relaxed); } ON.load(Relaxed)
}
// ---- the keyboard (common/hands.rs): this plugin keeps the page all the others read
/// The buttons whose keys went down since the last picture.
static TAPPED: AtomicU32 = AtomicU32::new(0);
/// The keys he holds.
static HELD: AtomicU32 = AtomicU32::new(0);
extern "C" fn typed(code: u32, _: u16, _: u8, _: i32, alt: i32, _: i32, up: i32) { hands::press(&HELD, code, up); if up != 0 || alt != 0 { return } if hands::is_play(code) { by_keys(true); } TAPPED.fetch_or(hands::button(code), AcqRel); }
/// What he plays with now; the lines in the corner show its buttons or its keys.
fn by_keys(on: bool) { if let Some(d) = hands::desk() { if d.typed.swap(on as u32, AcqRel) != on as u32 { static TOLD: AtomicU32 = AtomicU32::new(0); if TOLD.fetch_add(1, Relaxed) < 40 { log(if on { "he plays at the keyboard" } else { "he plays with the controller" }); } } } }
/// The player's own table of keys: `LegendaryKeys.txt` (`file::place` says where). It is written when it is not there, and read again when it changes.
struct Keys { file: Option<std::path::PathBuf>, was: Option<std::time::SystemTime>, asked: Option<Instant> }
impl Keys {
    fn new() -> Keys { Keys { file: std::env::current_exe().ok().and_then(|p| crate::file::place(&p)), was: None, asked: None } }
    fn look(&mut self) {
        if self.asked.is_some_and(|t| t.elapsed().as_millis() < 2000) { return } let first = self.asked.is_none(); self.asked = Some(Instant::now()); let Some(f) = &self.file else { if first { set_keys(&crate::file::read("").0); } return };
        if first && !f.exists() { log(if std::fs::write(f, crate::file::written()).is_ok() { "LegendaryKeys.txt is written: his keys can be changed there" } else { "LegendaryKeys.txt cannot be written here" }); }
        let now = std::fs::metadata(f).and_then(|m| m.modified()).ok(); if !first && now == self.was { return } self.was = now;
        let (t, odd) = crate::file::read(&std::fs::read_to_string(f).unwrap_or_default()); set_keys(&t); let own = t.iter().zip(&hands::TABLE).filter(|(a, b)| **a != b.keys).count(); log(&format!("keys: {} of {} buttons have keys of his own", own, t.len())); for o in odd.iter().take(12) { log(&format!("LegendaryKeys.txt: {o}")); }
    }
}
fn set_keys(t: &[[u8; 3]; hands::N]) { if let Some(d) = hands::desk() { for (r, k) in d.keys.iter().zip(t) { for i in 0..3 { r[i].store(k[i], Relaxed); } } d.turn.fetch_add(1, AcqRel); } }
/// A test presses a button: event `legendary.ask {"press":"A"}`; `{"keys":1}` and `{"keys":0}`: as if he had touched the keyboard or the controller.
extern "C" fn heard(_: *const c_char, json: *const c_char, _: *mut c_void) { if json.is_null() { return } let s = unsafe { CStr::from_ptr(json) }.to_string_lossy().to_string(); if let Some(c) = s.split("\"press\"").nth(1).and_then(|r| r.chars().find(|c| "AXYB".contains(*c))) { ORDER.store(1 + "AXYB".find(c).unwrap_or(0) as u32, Release); } if let Some(c) = s.split("\"keys\":").nth(1).and_then(|r| r.trim_start().chars().next()) { by_keys(c == '1'); } }
extern "C" fn unload() { STOP.store(true, Release); unsafe { keyboardHandlerUnregister(typed); } let e = EAR.swap(0, AcqRel); if e > 0 { unsafe { eventUnsubscribe(e); } } }
// ---- the look, the same as in the corner of the slot machines
const PALE: u32 = 0xF7F3E8FF; const BRIGHT: u32 = 0xF3CC74FF; const SIZE: f32 = 0.0205; const EDGE: f32 = 0.976; const FOOT: f32 = 0.952; const MOST: f32 = 0.40;
fn disc(x: f32, y: f32, r: f32, a: f32, c: u32) { let mut p = [0f32; 52]; for i in 0..26 { let (s, q) = (i as f32 * std::f32::consts::TAU / 26.0).sin_cos(); p[2 * i] = x + r * q / a; p[2 * i + 1] = y + r * s; } unsafe { drawPoly(p.as_ptr(), 26, c) } }
fn see(c: u32, o: f32) -> u32 { c & !255 | ((c & 255) as f32 * o.clamp(0.0, 1.0)) as u32 }
/// The button behind a line's number.
const BITS: [u32; 4] = [hands::A, hands::X, hands::Y, hands::B];
fn button(k: u32, x: f32, y: f32, a: f32, o: f32) { if hands::typing() { return key_draw(BITS[k.min(3) as usize], x, y, SIZE, a, o) } let (cx, cy) = (x + SIZE * 0.58 / a, y + SIZE * 0.62); disc(cx, cy, SIZE * 0.60, a, see(0x0A0D10B0, o)); let (c, t) = [(0x3FA95BE6u32, c"A"), (0x3E78C9E6, c"X"), (0xCB9A2BE6, c"Y"), (0xC9473EE6, c"B")][k.min(3) as usize]; disc(cx, cy, SIZE * 0.53, a, see(c, o)); unsafe { drawTextFont(t.as_ptr(), cx, cy - SIZE * 0.47, SIZE * 0.80, see(0xFFFFFFFF, o), 1, 0) } }
fn word(c: &CString, x: f32, y: f32, a: f32, col: u32, o: f32) { let d = (SIZE * 0.055).max(0.0010); unsafe { for (dx, dy) in [(d, d), (-d * 0.6, d * 0.8), (d * 0.8, -d * 0.5)] { drawTextFont(c.as_ptr(), x + dx / a, y + dy, SIZE, see(0x05070A9E, o), 0, 0) } drawTextFont(c.as_ptr(), x, y, SIZE, see(col, o), 0, 0) } }
fn shade() -> i32 {
    static T: AtomicI32 = AtomicI32::new(-1); let old = T.load(SeqCst); if old != -1 { return old } const W: usize = 96; const H: usize = 48; let soft = |t: f32| { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let mut px = vec![0u32; W * H]; for y in 0..H { for x in 0..W { let a = soft((x as f32 + 0.5) / W as f32 / 0.42) * soft((y as f32 + 0.5) / H as f32 / 0.55); let k = |c: f32| (c * a + 0.5) as u32; px[y * W + x] = k(255.0) << 24 | k(5.0) << 16 | k(6.0) << 8 | k(9.0); } }
    let made = unsafe { createTextureFromPixels(px.as_ptr(), W as i32, H as i32) }; T.store(if made >= 0 { made } else { -2 }, SeqCst); made
}
fn aspect() -> f32 { raw(ASPECT, &[0]).map(|r| f32::from_bits(r[0] as u32)).filter(|a| (1.0..4.0).contains(a)).unwrap_or(16.0 / 9.0) }
/// A line where it stands on the screen.
#[derive(Clone)] struct Laid { turn: u32, key: u32, text: CString, x: f32, y: f32, col: u32 }
/// The room a line's button takes.
fn lead(key: u32, a: f32) -> f32 { if key == SAY { 0.0 } else if hands::typing() { key_wide(BITS[key.min(3) as usize], SIZE, a) + SIZE * 0.35 / a } else { SIZE * 1.51 / a } }
fn lay(l: &[Ask], foot: f32, a: f32, taken: u32) -> Vec<Laid> {
    let t: Vec<CString> = l.iter().map(|q| CString::new(q.text.as_str()).unwrap_or_default()).collect(); let w: Vec<f32> = t.iter().zip(l).map(|(c, q)| lead(q.key, a) + unsafe { getTextWidthFont(c.as_ptr(), SIZE, 0) }).collect(); let gap = SIZE * 1.15 / a; let own: Vec<f32> = w.iter().zip(l).map(|(&w, q)| if q.key == SAY { w.max(MOST) } else { w }).collect(); let r = rows(&own, gap, MOST); let mut out = vec![]; let mut y = foot - SIZE * 1.42 * r.len() as f32;
    for row in r { let mut x = EDGE - row.iter().map(|&i| w[i]).sum::<f32>() - gap * (row.len() - 1) as f32; for i in row { out.push(Laid { turn: l[i].turn, key: l[i].key, text: t[i].clone(), x, y, col: if l[i].turn == taken { BRIGHT } else { PALE } }); x += w[i] + gap; } y += SIZE * 1.42; } out
}
fn paint(l: &[Laid], o: f32, a: f32) { if l.is_empty() || o <= 0.01 { return } let (x, y) = l.iter().fold((1.0f32, 1.0f32), |m, q| (m.0.min(q.x), m.1.min(q.y))); let t = shade(); if t >= 0 { let (u, v) = ((x - 0.075).max(0.0), (y - 0.070).max(0.0)); unsafe { drawImage(t, u, v, 1.0 - u, 1.0 - v, 0.60 * o) } } for q in l { if q.key != SAY { button(q.key, q.x, q.y, a, o); } word(&q.text, q.x + lead(q.key, a), q.y, a, q.col, o); } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } if unsafe { getGameVersion() } != BUILD { log("inactive: another game build"); return } let Some(page) = ask::page() else { log("inactive: no memory to share"); return }; EAR.store(unsafe { eventSubscribe(MODULE, c"legendary.ask".as_ptr(), heard, std::ptr::null_mut()) }, Release);
    log(&format!("ready: room for {LINES} lines, event {}", EAR.load(Relaxed))); let hold = unsafe { nativeExists(HOLD_OFF) } != 0; let wander = unsafe { nativeExists(NO_WANDERING) } != 0; let mut keys = Keys::new(); keys.look(); unsafe { keyboardHandlerRegister(typed); } let mut asked = false;
    let mut calm: Option<u32> = None; let mut was = 0xFFFFu16; let mut last: Vec<Laid> = vec![]; let mut gone: Option<(Vec<Laid>, u32)> = None; let mut taken = 0u32; let mut run = false; let mut v = 0.0f32; let mut at: Option<([f32; 2], Instant)> = None; let mut seen: std::collections::HashMap<u32, u32> = Default::default(); let mut told = 0u32;
    loop {
        if STOP.load(Acquire) { return } let now = ask::ticks();
        let all: Vec<Ask> = page.lines.iter().enumerate().filter(|(_, l)| { if l.state.load(Acquire) != 2 { return false } if l.key.load(Acquire) != SAY { return now.wrapping_sub(l.alive.load(Acquire)) < 700 } let on = now.wrapping_sub(l.born.load(Acquire)) < l.spare[0].load(Acquire); if !on { l.state.store(0, Release); } on }).map(|(i, l)| { let mut b: Vec<u8> = l.text.iter().map(|c| c.load(Relaxed)).collect(); b.truncate(b.iter().position(|&c| c == 0).unwrap_or(b.len())); Ask { slot: i, turn: l.turn.load(Acquire), key: l.key.load(Acquire).min(SAY), text: String::from_utf8_lossy(&b).trim().to_string(), born: l.born.load(Acquire) } }).filter(|q| !q.text.is_empty()).collect();
        let mut pad = PadState::default(); let there = unsafe { getPadState(&mut pad) } != 0; let new = (pad.buttons & !was) as u32 | TAPPED.swap(0, AcqRel); was = pad.buttons; let order = ORDER.swap(0, AcqRel);
        // the last thing he touched says what the lines show; without a controller it is the keyboard from the start
        if let Some(d) = hands::desk() { d.alive.store(now, Release); } if hands::is_pad(pad.buttons, pad.left, pad.right, pad.sticks) { by_keys(false); } else if !asked { by_keys(!there); } asked = true; keys.look();
        // The game's wandering camera comes when nobody has touched anything for half a minute, and any key sends it away. A key of ours the game never sees: sit
        // down with it and that camera stayed, over the table, for good (seen 30 Dec 2026). So such a key sends it away here, and it stays away while he goes on.
        if wander && new != 0 && hands::typing() && !all.is_empty() { if calm.is_none() { raw(NO_WANDERING, &[1]); } calm = Some(now); } else if calm.is_some_and(|t| now.wrapping_sub(t) > 25_000) { raw(NO_WANDERING, &[0]); calm = None; }
        if all.is_empty() && last.is_empty() && gone.is_none() { at = None; v = 0.0; run = false; unsafe { scriptWait(25); } continue }
        // how fast he goes, on the ground
        if let Some(p) = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| raw(POSITION, &[e[0], e[1], 0])) { let q = [f32::from_bits(p[0] as u32), f32::from_bits((p[0] >> 32) as u32)]; if let Some((o, t)) = at { let dt = t.elapsed().as_secs_f32().clamp(0.004, 0.25); let d = (q[0] - o[0]).hypot(q[1] - o[1]); if d < 2.0 { v += (d / dt - v) * (1.0 - (-dt / 0.12).exp()); } } at = Some((q, Instant::now())); }
        let push = (pad.sticks[0] as f32 / 32767.0).hypot(pad.sticks[1] as f32 / 32767.0) > 0.45 || hands::typing() && HELD.load(Relaxed) & hands::WALK != 0; run = push && running(run, v); let view = unsafe { gameInView() } != 0 || watched();
        let own = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| raw(SCENE, &[e[0], e[1], u32::MAX as u64, 0, 0])).is_some_and(|r| r[0] as u8 != 0);
        let show = if view && !run && !own { shown(&all) } else { vec![] }; let a = aspect();
        for q in &show { seen.entry(q.turn).or_insert(now); } if seen.len() > 200 { seen.retain(|t, _| show.iter().any(|q| q.turn == *t)); }
        // a button goes to the line that stands on it, once it has been there for a moment
        for q in show.iter().filter(|q| q.key != SAY) { let bit = BITS[q.key as usize]; let ripe = now.wrapping_sub(*seen.get(&q.turn).unwrap_or(&now)) >= 90; if ripe && new & bit != 0 || order == q.key + 1 { let l = &page.lines[q.slot]; if l.turn.load(Acquire) == q.turn { l.hit.store(1, Release); taken = q.turn; told += 1; if told <= 400 { log(&format!("{}: {}", ["A", "X", "Y", "B"][q.key as usize], q.text)); } } } }
        if hold && show.iter().any(|q| q.key != SAY) { for &c in std::iter::once(&NO_JUMP).chain(show.iter().filter(|q| q.key != SAY).flat_map(|q| OTHER[q.key as usize])) { raw(HOLD_OFF, &[0, c, 1]); } }
        // and its keys stay ours while the line stands: E, Enter, F and X do something else in the game
        if hands::typing() { for q in show.iter().filter(|q| q.key != SAY) { if let Some(i) = hands::TABLE.iter().position(|b| b.bit == BITS[q.key as usize]) { for k in hands::keys(i) { if k != 0 { unsafe { blockGameKey(k as i32); } } } } } }
        let other = if now.wrapping_sub(page.tall_at.load(Acquire)) < 160 { page.tall.load(Acquire) as f32 / 1e6 } else { 0.0 }; let laid = lay(&show, FOOT - other - if other > 0.0 { 0.012 } else { 0.0 }, a, taken);
        // what was there a moment ago goes softly
        if !last.is_empty() && !last.iter().map(|q| (q.turn, &q.text)).eq(laid.iter().map(|q| (q.turn, &q.text))) { let mut l = last.clone(); for q in &mut l { if q.turn == taken { q.col = BRIGHT; } } gone = Some((l, now)); }
        if view { if let Some((l, t)) = &gone { let age = now.wrapping_sub(*t); let long = if l.iter().any(|q| q.turn == taken) { 260 } else { 140 }; if age >= long { gone = None; } else { let o = clear((long - age) * 140 / long); let still: Vec<Laid> = l.iter().filter(|q| !laid.iter().any(|n| (n.x - q.x).abs() < 0.12 && (n.y - q.y).abs() < SIZE)).cloned().collect(); paint(&still, o, a); } } let o = show.iter().map(|q| clear(now.wrapping_sub(*seen.get(&q.turn).unwrap_or(&now)))).fold(0.0f32, f32::max); paint(&laid, o, a); } else { gone = None; }
        last = laid; unsafe { scriptWait(0); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

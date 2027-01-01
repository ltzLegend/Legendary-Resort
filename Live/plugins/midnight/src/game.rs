//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
use crate::{plan::*, room};
use std::{ffi::{c_char, c_void, CStr, CString}, sync::{atomic::{AtomicBool, AtomicU32, Ordering::*}, Mutex}, time::{Duration, Instant}};
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[repr(C)] #[derive(Clone, Copy, Default)] struct PadState { buttons: u16, left: u8, right: u8, sticks: [i16; 4] }
type Heard = extern "C" fn(*const c_char, *const c_char, *mut c_void); type Typed = extern "C" fn(u32, u16, u8, i32, i32, i32, i32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;    
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn drawPoly(p: *const f32, n: i32, c: u32); fn drawTextFont(s: *const c_char, x: f32, y: f32, size: f32, c: u32, align: i32, font: i32); fn getTextWidthFont(s: *const c_char, size: f32, font: i32) -> f32;
    fn createTextureFromPixels(px: *const u32, w: i32, h: i32) -> i32; fn drawImage(t: i32, x: f32, y: f32, w: f32, h: f32, o: f32); fn getPadState(out: *mut PadState) -> i32; fn blockGameInput(what: u32); fn keyboardHandlerRegister(h: Typed); fn keyboardHandlerUnregister(h: Typed);
    fn audioPlayAt(path: *const u16, at: Xyz, range: f32, volume: f32, again: i32) -> i32; fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32;
    fn eventEmit(name: *const c_char, json: *const c_char) -> i32; fn eventSubscribe(m: *mut c_void, name: *const c_char, h: Heard, ctx: *mut c_void) -> i32; fn eventUnsubscribe(id: i32) -> i32;
    fn getGameImage(size: *mut u64) -> *const u8;
}
#[link(name = "kernel32")] extern "system" { fn GetLocalTime(t: *mut [u16; 8]); }
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" { fn captureScreen(path: *const c_char, overlay: i32) -> i32; fn captureScreenState(id: i32) -> i32; }
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106; const ANY: u64 = 0x7F07AEBCA854B5CF;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE;
const CAM: u64 = 0xD81D29F467466460; const CAM_AIM: u64 = 0xE3C5BF3D6B74C6CB; const CAM_SHOW: u64 = 0x1B6BD1B0CCD7EE98; const CAM_END: u64 = 0x2802AEBAB1981F49; const CAM_IS: u64 = 0x89B028FBEAC52BA8; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const HOLD_OFF: u64 = 0xF863094301664992;
const ON_SCREEN: u64 = 0x3374F13934AF2850; const ROT: u64 = 0x0121BBE16337CEB2;
const NEEDED: [u64; 33] = [ON_SCREEN, PLAYER, POSITION, IN_CAR, DEAD, HOUR, MINUTE, LIGHT, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, CAM, CAM_AIM, CAM_SHOW, CAM_END, CAM_IS];
const CLEAR: u64 = 0xE9500D321E10C3ED; const CAM_PUT: u64 = 0x611B6219061182BE; const CAM_FOV: u64 = 0x77262BD6D89991A6; const TIE: u64 = 0x54F86920946442C7; const NUMBER: u64 = 0x3893EDB145357016;
const WALK: u64 = 0xB0E190742894A84B; const TURN: u64 = 0xF53C7A8EE2256CF5; const STILL: u64 = 0x126CE6A66E641EC1;
const MORE: [u64; 5] = [ROT, CLEAR, CAM_PUT, TIE, NUMBER];
const PACE: u64 = 0xAF7AB7A9697D509F; const MALE: u64 = 0x8B7745B99260A055;
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryMidnight93 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn joaat(s: &str) -> u32 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) }
fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn erase(e: &mut Id, person: bool) { if *e != Id::default() { let mut c = *e; call(if person { DELETE_PED } else { DELETE }, &[&mut c as *mut Id as u64]); } *e = Id::default(); }
fn ago(ms: u64) -> Instant { Instant::now().checked_sub(Duration::from_millis(ms)).unwrap_or_else(Instant::now) }
fn beside() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.to_path_buf())).unwrap_or_default() }
fn mods() -> std::path::PathBuf { beside().join("mods") }
/// A test run of mine: only then the settings may give orders (LegendaryWatch.txt begins with "on").
fn watched() -> bool { std::fs::read_to_string(mods().join("LegendaryWatch.txt")).is_ok_and(|s| s.trim_start().starts_with("on")) }
/// Asks for a model; true when it is there.
fn have(key: u64) -> bool { if yes(LOADED, &[key]) { return true } call(REQUEST, &[key, 0]); false }
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
/// `name`: "folder/file" of the resort's own sounds.
fn noise(name: &str, at: V, range: f32, volume: f32) -> i32 { if volume <= 0.0 { return 0 } let mut p = mods().join("Standing41D").join("sounds"); for q in format!("{name}.wav").split('/') { p = p.join(q); } let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), 0) } }
// ---- things
struct Piece { key: u64, at: V, turn: f32, far: u32, id: Id, since: Instant, shown: bool, want: bool, bad: u8 }
impl Piece {
    fn new(key: u64, at: V, turn: f32, far: u32) -> Piece { Piece { key, at, turn, far, id: Id::default(), since: ago(1000), shown: true, want: true, bad: 0 } }
    fn keep(&mut self) -> bool {
        if self.key == 0 || self.bad > 4 || self.since.elapsed().as_millis() < 90 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(self.at); let mut e = Id::default(); self.since = Instant::now(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(self.turn)]); call(FAR, &[e.0, e.1, self.far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); call(DISPLAY, &[e.0, e.1, self.want as u64]); self.id = e; self.shown = self.want; true
    }
    /// Said once more to one that is out of sight: a piece made a moment ago does not always hear it (seen: a burst that stood in the sky through the countdown).
    fn unseen(&self) { if self.id != Id::default() && !self.shown { call(DISPLAY, &[self.id.0, self.id.1, 0]); } }
    fn show(&mut self, on: bool) { self.want = on; if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn standing(&self) -> bool { self.id != Id::default() }
    fn end(&mut self) { erase(&mut self.id, false); self.bad = 0; self.since = ago(1000); }
}
fn tie(thing: Id, who: Id, hand: &str, o: [f32; 6]) { let n = raw(NUMBER, &[who.0, who.1, joaat(hand) as u64]).map_or(-1, |r| r[0] as i32); let (p, t) = ([o[0], o[1], o[2]], [o[3].to_radians(), o[4].to_radians(), o[5].to_radians()]); call(TOUCH, &[thing.0, thing.1, 0, 0, 0]); call(TIE, &[thing.0, thing.1, who.0, who.1, n as u32 as u64, xy(p), f(p[2]), xy(t), f(t[2]), 0, 0, 0, 0, 2]); }
fn hold(key: u64, who: Id, hand: &str, o: [f32; 6]) -> Id { let Some(w) = place(who) else { return Id::default() }; let mut e = Id::default(); if key == 0 || unsafe { spawnObject(key, Xyz(w[0], w[1], w[2] - 0.8, 0.), &mut e) } == 0 { return Id::default() } call(MISSION, &[e.0, e.1, 1, 1]); tie(e, who, hand, o); e }
// ---- his picture before the year in lights: he throws up his arms, three seconds to smile while the camera comes nearer, a flash, a postcard's edge; the picture is kept
const AIM: V = [-17.4, 79.65, 5.55];
// (the camera, the flash and the card are those of the sleigh at Christmas)
const CLICK: f32 = 4.4; const CARD: f32 = 8.0;
struct Shot { cam: u64, me: Id, came: V, since: Instant, clicked: bool, slow: bool, saved: i32, name: String, fov: f32 }
impl Shot {
    fn eye(k: f32) -> V { let (a, b) = (LENS, AIM); let r = 1.10 - 0.16 * k; [b[0] + (a[0] - b[0]) * r, b[1] + (a[1] - b[1]) * r, b[2] + (a[2] - b[2]) * r + 0.05] }
    /// He stands before the letters with both arms up, his face to the lens.
    fn stand(me: Id) { let l = { let g = gap(LENS, POSE).max(0.1); [(LENS[0] - POSE[0]) / g, (LENS[1] - POSE[1]) / g] }; let w = world(POSE); call(CLEAR, &[me.0, me.1, 1, 0]); call(SET_POS, &[me.0, me.1, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[me.0, me.1, f(heading(l))]); call(IN_PLACE, &[me.0, me.1, joaat("stand_cheer") as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); }
    fn new(me: Id, came: V, s: &Settings) -> Option<Shot> {
        let e = world(Shot::eye(0.0)); let a = world(AIM); let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(s.fov), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return None }
        call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 1, 600, 1, 0, 0]); Shot::stand(me); noise("nye/toot_1", POSE, 24.0, 0.7 * s.sound); Some(Shot { cam: c, me, came, since: Instant::now(), clicked: false, slow: false, saved: 0, name: String::new(), fov: s.fov }) }
    fn pace(&mut self, slow: bool) { if slow != self.slow { self.slow = slow; if unsafe { nativeExists(PACE) } != 0 { call(PACE, &[f(if slow { 0.02 } else { 1.0 })]); } } }
    fn file() -> Option<std::path::PathBuf> { let d = mods().parent()?.parent()?.join("Pictures"); std::fs::create_dir_all(&d).ok()?; (1..10000).map(|n| d.join(format!("Legendary {n:03}.png"))).find(|p| !p.exists()) }
    fn step(&mut self) -> bool {
        let t = self.since.elapsed().as_secs_f32(); unsafe { blockGameInput(1 | 2 | 8); }
        if t < CLICK { let k = (t / CLICK).clamp(0.0, 1.0); let e = world(Shot::eye(k * k * (3.0 - 2.0 * k))); call(CAM_PUT, &[self.cam, xy(e), f(e[2])]); if t > CLICK - 3.0 { let n = CString::new(format!("Smile!  {}", (CLICK - t).ceil() as i32)).unwrap_or_default(); unsafe { drawTextFont(n.as_ptr(), 0.978, 0.945, 0.026, 0xFFFFFFE6, 2, 3); } } return false }
        if !self.clicked { self.clicked = true; let p = mods().join("Standing41D").join("sounds").join("prom").join("shutter.wav"); let w = world(LENS); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), 20.0, 0.9, 0); } if let Some(p) = Shot::file() { if let Ok(c) = CString::new(p.to_string_lossy().as_ref()) { self.saved = unsafe { captureScreen(c.as_ptr(), 0) }; self.name = p.file_name().map_or(String::new(), |n| n.to_string_lossy().into()); log(&format!("picture {} asked: {}", self.name, self.saved)); } } }
        if t > CLICK + 0.12 { self.pace(t < CARD - 0.25); }
        if self.saved > 0 { let s = unsafe { captureScreenState(self.saved) }; if s != 0 { log(&format!("picture {}: {}", self.name, if s == 1 { "kept" } else { "not kept" })); self.saved = 0; } }
        postcard((t - CLICK - 0.15) / 0.35, (CARD - t) / 0.3); let k = (1.0 - (t - CLICK) / 0.55).clamp(0.0, 1.0); if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, 0xFFFFFF00 | (245.0 * k * k) as u32); } } t > CARD }
    fn end(&mut self) { self.pace(false); if yes(CAM_IS, &[self.cam]) { call(CAM_SHOW, &[0, 1, 700, 1, 0, 0]); call(CAM_END, &[self.cam, 0]); } call(CLEAR, &[self.me.0, self.me.1, 0, 0]); let w = world(self.came); call(SET_POS, &[self.me.0, self.me.1, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); unsafe { blockGameInput(0); } }
}
/// The white edge of a postcard with a thin gold line inside, and the house's name below.
fn postcard(come: f32, go: f32) {
    let k = come.clamp(0.0, 1.0).min(go.clamp(0.0, 1.0)); if k <= 0.0 { return } let a = (255.0 * k) as u32; let (w, g, ink) = (0xF7F2E600 | a, 0xC79A3E00 | a, 0x1B142600 | a); let (x, y, b) = (0.021, 0.037, 0.125);
    unsafe { drawRect(0.0, 0.0, 1.0, y, w); drawRect(0.0, 1.0 - b, 1.0, b, w); drawRect(0.0, y, x, 1.0 - b - y, w); drawRect(1.0 - x, y, x, 1.0 - b - y, w);
        let (p, q) = (0.0022, 0.0039); drawRect(x, y, 1.0 - 2.0 * x, q, g); drawRect(x, 1.0 - b - q, 1.0 - 2.0 * x, q, g); drawRect(x, y, p, 1.0 - b - y, g); drawRect(1.0 - x - p, y, p, 1.0 - b - y, g);
        drawTextFont(c"HAPPY NEW YEAR".as_ptr(), x + 0.004, 1.0 - b + 0.024, 0.062, ink, 0, 5); drawTextFont(c"LEGENDARY RESORT  &  CASINO".as_ptr(), 1.0 - x - 0.004, 1.0 - b + 0.030, 0.026, g, 2, 3); drawTextFont(c"Midnight by the lagoon".as_ptr(), 1.0 - x - 0.004, 1.0 - b + 0.064, 0.030, ink, 2, 5); }
}


// ---- those who celebrate
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Change, Going }
struct Guest { key: u64, id: Id, hat: Id, life: Life, since: Instant, rest: Instant, act: u32, when: usize, turn: u32, alpha: i32, bad: u32, tries: u32, delay: u128 }
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), hat: Id::default(), life: Life::None, since: ago(9000), rest: ago(9000), act: 0, when: 0, turn: 0, alpha: 0, bad: 0, tries: 0, delay: 0 } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); } fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn end(&mut self) { erase(&mut self.hat, false); erase(&mut self.id, true); let t = self.turn; *self = Guest { turn: t + 1, ..Guest::new() }; }
    fn begin(&mut self, i: usize) { self.act = joaat(act(i, self.when, self.turn)); call(IN_PLACE, &[self.id.0, self.id.1, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); }
    fn look(i: usize) -> [f32; 2] { let (p, l) = GUESTS[i]; let g = gap(p, [l[0], l[1], 0.0]).max(0.1); [(l[0] - p[0]) / g, (l[1] - p[1]) / g] }
    fn put(&self, i: usize, up: f32) { let w = world(GUESTS[i].0); call(SET_POS, &[self.id.0, self.id.1, xy(w), f(w[2] + up), 1, 0, 1, f(0.0)]); call(HEADING, &[self.id.0, self.id.1, f(heading(Guest::look(i)))]); }
    /// One step of his evening; true when somebody was asked for or made in this turn.
    fn keep(&mut self, i: usize, wanted: bool, when: usize, hat: &[f32; 6]) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { self.id = Id::default(); self.end(); return false } if self.bad > 5 { return false } let Id(a, b) = self.id;
        match self.life {
            Life::None => { if !wanted || self.ms() < 200 || self.rest.elapsed().as_millis() < 5000 || !room::room(6) { return false } self.key = CROWD[(mix(i as u32, self.turn) as usize + i * 5) % CROWD.len()]; call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world(GUESTS[i].0); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(Guest::look(i)), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryMidnight93"); self.rest = Instant::now(); self.go(Life::None); return true }
                self.id = e; call(DISPLAY, &[e.0, e.1, 0]); call(ALPHA, &[e.0, e.1, 0, 0]); call(BLOCK, &[e.0, e.1, 1]); self.put(i, 1.045); self.when = when; self.begin(i); self.go(Life::Coming); true }
            Life::Coming | Life::Change => { if yes(USING, &[a, b, self.act as u64]) && self.ms() > 500 { let z = place(self.id).map_or(1.0, |p| p[2] - DECK); if self.life == Life::Coming { self.put(i, if (z - 1.0).abs() < 0.3 { z } else { 1.0 }); call(FREEZE, &[a, b, 1]); call(DISPLAY, &[a, b, 1]); } self.go(Life::Shown); } else if self.ms() > 7500 { log(&format!("guest {i} does not begin {}", act(i, self.when, self.turn))); if self.life == Life::Change && self.tries < 3 { self.tries += 1; self.turn += 1; call(CLEAR, &[a, b, 1, 0]); self.begin(i); self.go(Life::Change); } else { self.bad += 1; let n = self.bad; self.end(); self.bad = n; } } false }
            Life::Shown => {
                if self.alpha < 255 { self.alpha = (self.alpha + 9).min(255); call(ALPHA, &[a, b, self.alpha as u64, 0]); if self.hat != Id::default() { call(ALPHA, &[self.hat.0, self.hat.1, self.alpha as u64, 0]); } }
                if self.hat == Id::default() && self.alpha > 20 && self.bad < 90 { let k = ON_HEAD[if yes(MALE, &[a, b]) { [0, 0, 2][i % 3] } else { [1, 2, 1][i % 3] }]; if have(k) { self.hat = hold(k, self.id, "SKEL_Head", *hat); if self.hat != Id::default() { call(ALPHA, &[self.hat.0, self.hat.1, self.alpha as u64, 0]); } } }
                if !wanted { self.go(Life::Going); return false }
                // the countdown, midnight: not all in the same moment
                if self.when != when { if self.delay == 0 { self.delay = self.ms() + 60 + (mix(i as u32, when as u32) % 900) as u128; } if self.ms() >= self.delay { self.delay = 0; self.when = when; self.turn += 1; self.tries = 0; call(FREEZE, &[a, b, 0]); call(CLEAR, &[a, b, 1, 0]); self.begin(i); self.go(Life::Change); } } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 600).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); if self.hat != Id::default() { call(ALPHA, &[self.hat.0, self.hat.1, k as u64, 0]); } } else { self.end(); } false }
        }
    }
}
// ---- the show and all that stands
/// What is heard: at which second of the show, what, where, how far, how loud.
type Cue = (f32, &'static str, V, f32, f32);
fn cues(fire: &[Burst]) -> Vec<Cue> {
    let m = [MAST.1[0], MAST.1[1], 6.4]; let mut v: Vec<Cue> = (0..10).map(|k| (k as f32, "nye/tick", BOARD.1, 60.0, 0.75)).collect();
    v.extend([(TEN, "nye/zero", BOARD.1, 80.0, 0.9), (TEN + 0.05, "nye/cannon", MUZZLES[0], 60.0, 0.9), (TEN + 0.13, "nye/cannon", MUZZLES[3], 60.0, 0.9), (TEN + 0.15, "board/cheer_1", m, 60.0, 0.9), (TEN + 0.7, "final/joy", m, 50.0, 0.8), (TEN + 1.4, "nye/auld", m, 95.0, 0.95), (TEN + 1.6, "home/pour_1", TOAST.1, 14.0, 0.7), (TEN + 5.2, "board/cheer_3", m, 60.0, 0.6), (TEN + 38.0, "board/cheer_2", m, 60.0, 0.8), (TEN + 44.6, "final/clap_2", m, 50.0, 0.8)]);
    for k in 0..7u32 { v.push((TEN + 0.6 + 11.0 * part(k, 40), if k % 2 == 0 { "nye/toot_1" } else { "nye/toot_2" }, TABLES[k as usize % 6], 30.0, 0.5)); }
    for (i, b) in fire.iter().enumerate() { v.push((TEN + b.at - RISE, if i % 3 == 0 { "nye/rocket_2" } else { "nye/rocket_1" }, TUBES[b.tube], 120.0, 0.55)); v.push((TEN + b.at + 0.10, ["nye/boom_1", "nye/boom_2", "nye/boom_3"][i % 3], b.place, 260.0, 0.95)); if b.kind == 3 || i % 5 == 0 { v.push((TEN + b.at + 0.95, "nye/crackle", b.place, 220.0, 0.7)); } }
    v.sort_by(|a, b| a.0.total_cmp(&b.0)); v
}
struct All { still: Vec<Piece>, runner: Piece, chips: Vec<Piece>, year: Vec<Piece>, steps: Vec<Piece>, board: Vec<Piece>, digits: Vec<(usize, usize, Piece)>, letters: Vec<Vec<Piece>>, toast: Vec<Piece>, edge: Vec<Piece>, paper: Vec<Piece>, fire: Vec<Vec<Piece>>, rockets: Vec<Piece>, guests: Vec<Guest>, down: f32, ask: (i32, u8), show: Option<Instant>, score: Vec<Burst>, cues: Vec<Cue>, next: usize, set: u64, song: i32, shot: Option<Shot>, held: Option<Instant> }
impl All {
    fn new() -> All {
        let p = |k: u64, at: V, t: f32, far: u32| Piece::new(k, at, t, far); let hide = |mut q: Piece| { q.want = false; q }; let mut still: Vec<Piece> = PIECES.iter().map(|q| p(q.0, q.1, q.2, q.3)).collect(); still.push(p(MAST.0, MAST.1, MAST.2, 260)); still.push(p(BARGE.0[0], BARGE.1, BARGE.2, 200)); still.push(p(TOAST.0[0], TOAST.1, TOAST.2, 90)); still.push(p(TOAST.0[1], TOAST.1, TOAST.2, 90));
        let mut digits = vec![]; for (n, at) in PLACES.iter().enumerate() { for d in 0..10usize { if n == 0 && d > 1 || n == 2 && d > 5 { continue } digits.push((n, d, hide(p(DIGITS[d], *at, BOARD.2, 130)))); } }
        let mut fire = vec![]; for k in 0..4 { for _ in 0..SETS { fire.push(BURSTS[k].iter().map(|&q| hide(p(q, [-9.0, 126.0, 36.0], 0.0, 520))).collect()); } }
        All { still, runner: p(RUNNER.0, RUNNER.1, MAST.2, 200), chips: CHIP.0.iter().map(|&k| hide(p(k, CHIP.1, MAST.2, 260))).collect(), year: YEAR.iter().map(|&k| hide(p(k, MAST.1, MAST.2, 200))).collect(), steps: STEPS.iter().flat_map(|s| [hide(p(s.0, s.2, MAST.2, 200)), hide(p(s.1, s.2, MAST.2, 200))]).collect(), board: vec![p(BOARD.0, BOARD.1, BOARD.2, 160), p(COLON.0, COLON.1, BOARD.2, 130)], digits,
            letters: LETTERS.0.iter().map(|l| l.0.iter().map(|&k| hide(p(k, l.1, LETTERS.1, 200))).collect()).collect(), toast: TOAST.0[2..].iter().map(|&k| hide(p(k, TOAST.1, TOAST.2, 90))).collect(), edge: BARGE.0[1..].iter().map(|&k| hide(p(k, BARGE.1, BARGE.2, 200))).collect(), paper: PAPER.iter().map(|q| hide(p(q.0, q.1, q.2, 70))).collect(), fire, rockets: (0..ROCKETS).map(|_| hide(p(ROCKET, TUBES[0], 0.0, 520))).collect(),
            guests: (0..GUESTS.len()).map(|_| Guest::new()).collect(), down: 0.0, ask: (0, 0), show: None, score: score(), cues: vec![], next: 0, set: 0, song: 0, shot: None, held: None }
    }
    fn each(&mut self) -> Vec<&mut Piece> { let mut v: Vec<&mut Piece> = self.still.iter_mut().chain(self.chips.iter_mut()).chain(std::iter::once(&mut self.runner)).chain(&mut self.year).chain(&mut self.steps).chain(&mut self.board).collect(); for l in &mut self.letters { v.extend(l.iter_mut()); } v.extend(self.toast.iter_mut().chain(&mut self.edge).chain(&mut self.paper)); v.extend(self.digits.iter_mut().map(|d| &mut d.2)); v }
    fn hush(&mut self) { if self.ask.0 > 0 { unsafe { hudPromptDelete(self.ask.0); } } self.ask = (0, 0); }
    fn douse(&mut self) { for p in self.fire.iter_mut().flatten().chain(&mut self.rockets) { p.end(); } self.set = 0; }
    fn clear(&mut self) { self.hush(); if let Some(mut s) = self.shot.take() { s.end(); } self.douse(); for g in &mut self.guests { g.end(); } for p in self.each() { p.end(); } if self.song > 0 { unsafe { audioStop(self.song); } } self.song = 0; self.show = None; }
    fn begin(&mut self, late: f32) { self.show = Some(Instant::now().checked_sub(Duration::from_secs_f32(late.clamp(0.0, 30.0))).unwrap_or_else(Instant::now)); self.cues = cues(&self.score); self.next = self.cues.iter().position(|c| c.0 >= late).unwrap_or(0); self.set = 0; self.song = 0; self.held = None; self.hush(); log(&format!("the countdown begins ({} bursts, {} noises)", self.score.len(), self.cues.len())); }
}
/// One of several in the same place is seen; the old one stays until the new one is there.
fn only(set: &mut [Piece], k: Option<usize>) { match k { None => for p in set { p.show(false); }, Some(k) if set.get(k).is_some_and(|p| p.standing()) => for (i, p) in set.iter_mut().enumerate() { p.show(i == k); }, _ => {} } }
/// Moves a thing up or down (what is made later is made there).
fn at_height(p: &mut Piece, z: f32) { if (p.at[2] - z).abs() > 0.0004 { p.at[2] = z; if p.standing() { let w = world(p.at); call(SET_POS, &[p.id.0, p.id.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); } } }
fn set_down(p: &mut Piece, at: V, turn: Option<f32>) { p.at = at; if let Some(t) = turn { p.turn = t; } if p.standing() { let w = world(at); call(SET_POS, &[p.id.0, p.id.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); if turn.is_some() { call(HEADING, &[p.id.0, p.id.1, f(p.turn)]); } } }
fn eve() -> bool { let mut t = [0u16; 8]; unsafe { GetLocalTime(&mut t); } season(t[1] as u32, t[3] as u32) }
static mut ALL: Option<All> = None;
extern "C" fn unload() { STOP.store(true, Release); unsafe { if let Some(r) = ALL.as_mut() { r.clear(); } } }
/// What lies over the picture while the show is on: the paper from the cannons, the ten numbers, the wish. A script of its own draws it, in every picture: the show stands still for a
/// picture or two whenever it makes one of its pieces, and what it had drawn was gone meanwhile (30 December 2026: the number was missing in four of seven pictures).
static OVER_ALL: Mutex<Option<(Instant, f32, bool, Instant)>> = Mutex::new(None);      // since when; how far off he is; whether his picture is being taken; when this was said
extern "C" fn painter() {
    loop {
        let on = OVER_ALL.lock().ok().and_then(|o| *o).filter(|o| o.3.elapsed().as_millis() < 1500); unsafe { scriptWait(if on.is_some() { 0 } else { 60 }); } if STOP.load(Acquire) { return }
        let Some((since, d, shot, _)) = on else { continue }; let t = since.elapsed().as_secs_f32();
        let a = { let r = raw(ASPECT, &[0]).map(|r| f32::from_bits(r[0] as u32)).unwrap_or(1.78); if (1.0..4.0).contains(&r) { r } else { 1.78 } }; let near = (1.0 - (d - 16.0) / 12.0).clamp(0.0, 1.0); let o = ((t - TEN - 0.05) / 0.3).min((TEN + 17.0 - t) / 4.0).clamp(0.0, 1.0) * near;
        if o > 0.01 { for i in 0..170 { let (x, y, s, r, c, w) = scrap(i, t - TEN); if !(-0.02..1.02).contains(&y) { continue } let (sn, cs) = r.sin_cos(); let mut p = [0f32; 8]; for (j, (u, v)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() { let (u, v) = (u * s, v * s * 0.6 * w); p[2 * j] = x + (u * cs - v * sn) / a; p[2 * j + 1] = y + u * sn + v * cs; } unsafe { drawPoly(p.as_ptr(), 4, PAPERS[c] | (242.0 * o) as u32); } } }
        // above, in the middle: the lower right corner belongs to the lines of whatever he is doing (they lay over each other, seen 30 Dec 2026)
        if d < 90.0 && !shot { if t < TEN { let k = t.fract(); let n = CString::new(format!("{}", (TEN - t).ceil().clamp(1.0, 10.0) as i32)).unwrap_or_default(); unsafe { drawTextFont(n.as_ptr(), 0.5, 0.045, 0.075, 0xF3CC7400 | (255.0 * (1.0 - k * k * 0.75)) as u32, 1, 5); } } else { let o = ((t - TEN) / 0.25).min((TEN + 13.0 - t) / 1.2).clamp(0.0, 1.0); if o > 0.01 { unsafe { drawTextFont(c"Happy New Year from Legendary".as_ptr(), 0.5, 0.060, 0.038, 0xF3CC7400 | (255.0 * o) as u32, 1, 5); } } } }
    }
}
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().chain(&MORE).copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let file = mods().join("LegendaryMidnight93.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.todo.clone(); let mut seen = watched(); let mut now = eve(); unsafe { ALL = Some(All::new()); } let q = unsafe { ALL.as_mut().unwrap() }; log(&format!("ready: New Year {now}, {} bursts", q.score.len()));
    let (mut last, mut looked, mut told, mut clock, mut wait, mut rest, mut turn, mut counted, mut struck) = (Instant::now(), Instant::now(), Instant::now(), 0.0f32, 400u32, ago(9000), 0usize, -1i32, false);
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); seen = watched(); now = eve(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; log("settings read"); } }
        if !set.on.unwrap_or(now) { if q.still.iter().any(|p| p.standing()) { q.clear(); log("the New Year is a few days old"); } wait = 1000; continue }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03];
        let d = gap(feet, MAST.1); if d > 250.0 { if q.still.iter().any(|p| p.standing()) { q.clear(); log("put away"); } wait = 500; continue } wait = 0;
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let dusk = dark(hour, minute); let night = dusk > 0.35; let mut show = q.show.map(|s| s.elapsed().as_secs_f32());
        // every night at five minutes to twelve (ten seconds of ours), when he can see it
        if hour == 23 && minute >= 55 { if !struck && show.is_none() && d < 110.0 { struck = true; q.begin(0.0); show = Some(0.0); } } else if hour != 23 { struck = false; }
        if show.is_some_and(|t| t > OVER) { q.show = None; q.held = Some(Instant::now()); q.douse(); q.song = 0; show = None; rest = Instant::now(); log("the show is over"); }
        if let Ok(mut o) = OVER_ALL.lock() { *o = q.show.map(|s| (s, d, q.shot.is_some(), Instant::now())); }
        let low = past(hour) || q.held.is_some_and(|h| h.elapsed().as_secs() < 90);
        // the pieces: each when he is near enough to see it, two a turn
        { let mut made = 0; for p in q.each() { let g = gap(p.at, feet); let far = p.far as f32; if g < far + 8.0 { if made < 2 && p.keep() { made += 1; } } else if g > far + 30.0 && p.standing() { p.end(); } } }
        // the chip on its mast; without a show it glides, a metre in a second
        let (to, colour) = chip(show, night, low); if show.is_some() { q.down = to; } else { q.down += (to - q.down).clamp(-dt, dt); } for p in &mut q.chips { at_height(p, CHIP.1[2] - q.down); } at_height(&mut q.runner, RUNNER.1[2] - q.down); only(&mut q.chips, Some(colour));
        let n = lamps(show, low); for (k, s) in q.steps.chunks_mut(2).enumerate() { only(s, Some((k >= 10 - n) as usize)); } only(&mut q.year, Some(year(show, low) as usize));
        for (n, v) in board(hour, minute, show).iter().enumerate() { let up = q.digits.iter().any(|x| x.0 == n && Some(x.1) == *v && x.2.standing()); for x in q.digits.iter_mut().filter(|x| x.0 == n) { if v.is_none() || up { x.2.show(Some(x.1) == *v); } } }
        let l = letters(clock, show, night); for s in &mut q.letters { only(s, Some(if q.shot.is_some() { 1 } else { l })); } let (pours, fill) = toast(show, low); q.toast[0].show(pours); { let (_, glass) = q.toast.split_at_mut(1); only(glass, Some(fill)); } only(&mut q.edge, Some(night as usize)); let lies = low || show.is_some_and(|t| t > TEN + 5.0); for p in &mut q.paper { p.show(lies); }
        // the show: what is heard, the rockets, the bursts and their light on the deck
        if let Some(t) = show {
            while q.next < q.cues.len() && q.cues[q.next].0 <= t { let c = q.cues[q.next]; q.next += 1; if t - c.0 < 0.6 { let id = noise(c.1, c.2, c.3, c.4 * set.sound); if c.1 == "nye/auld" { q.song = id; } } }
            let mut made = 0; for p in q.rockets.iter_mut().chain(q.fire.iter_mut().flatten()) { if made >= 6 { break } if !p.standing() && p.keep() { made += 1; } }
            for (i, p) in q.fire.iter().flatten().chain(&q.rockets).enumerate() { if i % 24 == turn % 24 { p.unseen(); } }
            for i in 0..q.score.len() { let b = q.score[i]; let u = t - TEN - b.at; let s = b.kind * SETS + b.set; if u < -RISE || u > LIFE + 0.4 { continue }
                if q.set >> i & 1 == 0 { q.set |= 1 << i; for p in &mut q.fire[s] { p.show(false); set_down(p, b.place, Some(b.turn)); } }
                let r = &mut q.rockets[i % ROCKETS]; if u < 0.0 { set_down(r, rocket(&b, u + RISE), None); r.show(true); } else if u < 0.3 { r.show(false); }
                let k = step(u); for (j, p) in q.fire[s].iter_mut().enumerate() { p.show(Some(j) == k); }
                let (c, g) = glow(b.kind, u); if g > 0.01 && set.flash > 0.0 { let w = world(b.place); call(LIGHT, &[xy(w), f(w[2]), c[0] as u64, c[1] as u64, c[2] as u64, f(70.0), f(set.flash * 4.0 * g)]); let w = world([b.place[0] * 0.5 - 3.0, 101.0, 24.0]); call(LIGHT, &[xy(w), f(w[2]), c[0] as u64, c[1] as u64, c[2] as u64, f(48.0), f(set.flash * g)]); } }
        }
        // those who celebrate
        let on_deck = d < 42.0 && (feet[2] - DECK).abs() < 6.0; let when = match show { Some(t) if t < TEN => 1, Some(_) => 2, None => if low { 2 } else { 0 } }; let most = if night || show.is_some() { set.guests } else { set.guests / 3 }; let mut people = 0; let mut busy = false; let mut hats = set.hat; if hats == [0.0; 6] { hats = HAT; }
        for k in 0..q.guests.len() { let i = (turn + k) % q.guests.len(); let g = &mut q.guests[i]; if g.life == Life::None && (busy || !on_deck || i >= most) { continue } if g.keep(i, on_deck && i < most, when, &hats) { busy = true; } } for g in &q.guests { people += (g.id != Id::default()) as i32; } if people != counted && (people > 0 || counted > 0) { counted = people; room::mine(room::FINAL, people as usize); }
        // what he can do here
        let mut hit = 0u8; if seen && set.todo != done { done = set.todo.clone(); log(&format!("asked by the file: {done}")); let mut w = done.split_whitespace(); match w.next() { Some("show") => { q.show = None; q.douse(); q.begin(w.next().and_then(|v| v.parse().ok()).unwrap_or(0.0)); } Some("photo") => hit = 2, Some("stop") => { q.show = None; q.douse(); if q.song > 0 { unsafe { audioStop(q.song); } } q.song = 0; } _ => {} } }
        if let Some(s) = q.shot.as_mut() { if s.step() || yes(DEAD, &[me.0, me.1]) { let mut s = q.shot.take().unwrap(); s.end(); rest = Instant::now(); } }
        else { let free = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !yes(DEAD, &[me.0, me.1]) && (unsafe { gameInView() } != 0 || seen) && rest.elapsed().as_millis() > 1500 && !yes(ANY, &[me.0, me.1, 0]); let want = if !free { 0 } else if at_letters(feet) { 2 } else if at_drop(feet) && q.show.is_none() && q.held.is_none_or(|h| h.elapsed().as_secs() > 20) { 1 } else { 0 };
            if want != q.ask.1 { q.hush(); if want != 0 { q.ask = (unsafe { hudPrompt(if want == 1 { c"Start the countdown" } else { c"Picture with the new year" }.as_ptr()) }, want); } } if q.ask.0 > 0 && unsafe { hudPromptPressed(q.ask.0) } != 0 { hit = q.ask.1; }
            match hit { 1 if q.show.is_none() => { q.begin(0.0); } 2 => { q.hush(); q.shot = Shot::new(me, feet, &set); } _ => {} } }
        // lamps
        if set.lamps > 0.0 && dusk > 0.02 { for (i, l) in LAMPS.iter().enumerate() { if gap(l.1, feet) > 70.0 { continue } let mut at = l.1; let mut k = 1.0; if i == 1 { at[2] -= q.down; k = 1.6; if show.is_some_and(|t| t >= TEN) || low { k = 2.2; } } let w = world(at); call(LIGHT, &[xy(w), f(w[2]), l.2[0] as u64, l.2[1] as u64, l.2[2] as u64, f(l.3 * 2.4), f(set.power * 2.6 * k * dusk * set.lamps)]); } }
        if set.lamps > 0.0 && dusk > 0.02 && on_deck { for i in 0..=TABLES.len() { let at = warm(i); if gap(at, feet) > 45.0 { continue } let w = world(at); call(LIGHT, &[xy(w), f(w[2]), 255, 208, 150, f(if i < TABLES.len() { 9.0 } else { 14.0 }), f(set.power * 2.6 * dusk * set.lamps)]); } }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); let n = q.each().iter().filter(|p| p.standing()).count(); let m = q.each().len(); let bad = q.each().iter().filter(|p| p.bad > 0).count(); log(&format!("{n} of {m} pieces, fire {}, him {d:.1} m, {hour}:{minute:02}, down {:.2}, show {show:?}, people {people}, bad {}", q.fire.iter().flatten().filter(|p| p.standing()).count(), q.down, bad)); }
    }
}
/// How a hat sits on the bone of the head: along it, forward, aside (m) and its turns (degrees).
/// Up, forward and to the side from the head bone, then the turns: the front of hat, tiara and glasses looks where he looks (they sat back to front and five centimetres too high).
const HAT: [f32; 6] = [0.023, 0.0, 0.0, 180.0, 90.0, 0.0];
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); scriptRegister(module, painter); } 0 => scriptUnregister(module), _ => {} } } 1 }

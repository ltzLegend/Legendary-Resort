//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form that was seen working live in this build:
//! seats and machines are started at their own place, already on them (the walk-up entry is never carried out by the game).
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::{act::{till_morning, Act, Dawn, Do, Night, Step}, places::{self, heading, PLACES, V}};
use std::{ffi::{c_char, c_void, CString}, sync::atomic::{AtomicBool, Ordering::*}, time::Instant};
#[repr(C)] #[derive(Clone, Copy, Default)] struct Point { x: f32, y: f32, z: f32, w: f32 }
#[repr(C)] #[derive(Clone, Copy, Default, PartialEq, Eq)] struct Id(u64, u64);
#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    fn scriptRegister(module: *mut c_void, entry: extern "C" fn()); fn scriptUnregister(module: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
    fn eventEmit(name: *const c_char, json: *const c_char) -> i32; fn pedBoneRotationSet(p: Id, tag: i32, x: f32, y: f32, z: f32) -> i32; fn pedBoneRotationClear(p: Id, tag: i32); fn getGameVersion() -> u32; fn spawnObject(key: u64, at: Point, out: *mut Id) -> i32; fn getHookVersion() -> u32; fn logLine(line: *const c_char); fn gameInView() -> i32;
    
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64;
}
const TAKEN: u64 = 0xBC7CEFEA7DA35C12; const PLAYER: u64 = 0x6471F11FF69D8A77; const COORDS: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const PUT_PED: u64 = 0xF9F5FD94F97BC258; const FACE: u64 = 0xBA3B9AE430D463F9;
const CLEAR: u64 = 0xE9500D321E10C3ED; const AT: u64 = 0xCB50C32EB2E09E03; const ACTING: u64 = 0xA837DD93CB2953EE; const ANY: u64 = 0x7F07AEBCA854B5CF; const HOLD_OFF: u64 = 0xF863094301664992;
const NOW: u64 = 0x834CDF67555CB075; const FREEZE: u64 = 0x294E68AB82610485; const SOLID: u64 = 0xF6BAC47309907DF6; const EXACT: u64 = 0x53E25C7ADC65CCAE; const NUMBER: u64 = 0x3893EDB145357016; const PLACE: u64 = 0xCB97E35A7D305AF1;
const NEEDED: [u64; 17] = [PLAYER, COORDS, IN_CAR, DEAD, PUT_PED, FACE, CLEAR, NOW, FREEZE, SOLID, EXACT, NUMBER, PLACE, clip::CALLS[0], clip::CALLS[1], clip::CALLS[3], clip::CALLS[4]];
const GAME_BUILD: u32 = 1794606036;
/// The clock of the world, his health and his breath: only where the game knows these calls.
const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LATER: u64 = 0x88FE2CC95483DAE3; const WHOLE: u64 = 0x92E8F3C3EA28A89F; const HEALTH: u64 = 0x742054EA53D89812; const BREATH: u64 = 0x76405DE098A97F2F;
/// What the pad does otherwise and must not while he is at it: walking, ducking, cover, reloading, jumping, striking, aiming.
const DEAF: [u64; 17] = [0x4D8FB4C1, 0xFDA83190, 0x8FD015D8, 0xD27782E3, 0x7065027D, 0xB4E465B5, 0xDB096B85, 0xDE794E3E, 0x750C8010, 0xE30CD707, 0x06052D11, 0xD9D0E1C0, 0xB2F377E8, 0x07CE1E61, 0xF84FA74F, 0x8FFC75D6, 0xCEFD9220];
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
fn log(s: &str) { if let Ok(c) = CString::new(s) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn joaat(s: &str) -> u64 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) as u64 }
fn world(p: V) -> V { let (c, s) = (0.9396926f32, 0.3420201f32); [-116.05 + c * p[0] - s * p[1], 3119.125 - s * p[0] - c * p[1], p[2]] }
fn site(w: V) -> V { let (c, s) = (0.9396926f32, 0.3420201f32); let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [c * x - s * y, -s * x - c * y, w[2]] }
fn me() -> Option<(Id, V, bool)> { let r = raw(PLAYER, &[])?; let e = Id(r[0], r[1]); if e == Id::default() { return None } let p: Point = unsafe { std::mem::transmute(raw(COORDS, &[e.0, e.1, 0])?) }; let p = site([p.x, p.y, p.z - 1.03]); if !p.iter().all(|v| v.is_finite()) { return None } Some((e, p, !yes(IN_CAR, &[e.0, e.1, 0, 0, 0]) && !yes(DEAD, &[e.0, e.1]))) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] enum What { Use(usize), Off, Faster, Slower, Hello, Drink(usize), /** another glass while he sits at a bar */ Order(usize) }
/// The small lines at the lower right, each on its own button; at most three.
#[derive(Default)] struct Prompts { have: Vec<(What, i32)> }
/// The same lines once more, for the moment the plugin is taken out: no line may stay on the screen without an owner.
static LINES: std::sync::Mutex<Vec<i32>> = std::sync::Mutex::new(Vec::new());
impl Prompts {
    fn step(&mut self, want: &[(What, &str)]) -> Option<What> {
        let hit = self.have.iter().find(|h| unsafe { hudPromptPressed(h.1) } != 0).map(|h| h.0);
        if !self.have.iter().map(|h| h.0).eq(want.iter().map(|w| w.0)) { self.clear(); for &(w, s) in want { let c = CString::new(s).unwrap_or_default();
            let id = unsafe { match w { What::Use(_) | What::Hello => hudPrompt(c.as_ptr()), What::Drink(_) | What::Order(_) => hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_X") as u32), What::Off => hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_B") as u32), What::Faster => hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_X") as u32), What::Slower => hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_Y") as u32) } }; self.have.push((w, id)); if let Ok(mut l) = LINES.lock() { l.push(id); } } }
        hit
    }
    fn clear(&mut self) { for (_, id) in self.have.drain(..) { if id > 0 { unsafe { hudPromptDelete(id); } } } if let Ok(mut l) = LINES.lock() { l.clear(); } }
}
fn bone(e: Id, name: &str) -> Option<V> { let n = raw(NUMBER, &[e.0, e.1, joaat(name)])?[0] as i32; if !(0..4000).contains(&n) { return None } let p: Point = unsafe { std::mem::transmute(raw(PLACE, &[e.0, e.1, n as u32 as u64])?) }; Some(site([p.x, p.y, p.z])) }
/// His root at a point of the site, without the game's own metre between a place on the ground and the root.
fn set_down(e: Id, p: V, look: f32) { let w = world(p); call(EXACT, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(FACE, &[e.0, e.1, f(heading(look))]); }
/// A place as it is used now: the built-in numbers, or those of LegendaryMoves78.txt ("bench at 22.2 27.45 7.11", "bench look -90", "bench near ...", "bar1 thing 0 X Y Z RX RY RZ").
#[derive(Clone)] struct Now { near: V, at: V, look: f32, things: Vec<(V, V)> }
struct Tuned { list: Vec<Now>, was: String, at: Option<Instant> }
impl Tuned {
    fn new() -> Tuned { Tuned { list: built_in(), was: String::new(), at: None } }
    fn look(&mut self) {
        if self.at.is_some_and(|a| a.elapsed().as_millis() < 1000) { return } self.at = Some(Instant::now());
        let s = std::env::current_exe().ok().and_then(|p| std::fs::read_to_string(p.parent()?.join("mods").join("LegendaryMoves78.txt")).ok()).unwrap_or_default(); if s == self.was { return }
        self.list = built_in(); let mut n = 0;
        for l in s.lines() {
            let w: Vec<&str> = l.split_whitespace().collect(); if w.len() < 3 || w[0].starts_with('#') { continue } let v: Vec<f32> = w[2..].iter().filter_map(|x| x.parse().ok()).collect(); if v.len() != w.len() - 2 || !v.iter().all(|x| x.is_finite() && x.abs() < 500.0) { continue }
            for (i, p) in PLACES.iter().enumerate() { if p.id != w[0] && !(w[0].ends_with('*') && p.id.starts_with(&w[0][..w[0].len() - 1])) { continue } let q = &mut self.list[i];
                match (w[1], v.len()) { ("at", 3) => q.at = [v[0], v[1], v[2]], ("up", 1) => q.at[2] = p.at[2] + v[0], ("ahead", 1) => q.at[1] = p.at[1] + v[0], ("near", 3) => q.near = [v[0], v[1], v[2]], ("look", 1) => q.look = v[0].to_radians(), ("thing", 7) => if let Some(t) = q.things.get_mut(v[0] as usize) { *t = ([v[1], v[2], v[3]], [v[4], v[5], v[6]]); }, _ => continue } n += 1; }
        }
        if !self.was.is_empty() || n > 0 { log(&format!("LegendaryMoves78 {n} numbers from the file")); } self.was = s;
    }
}
fn built_in() -> Vec<Now> { PLACES.iter().map(|p| Now { near: p.near, at: p.at, look: p.look, things: p.set.things.iter().map(|t| (t.off, t.turn)).collect() }).collect() }
/// A test followed through the window's picture while another program lies over it (LegendaryWatch.txt in the mods folder begins with "on").
fn watched() -> bool {
    static BEGAN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new(); static ASKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); static ON: AtomicBool = AtomicBool::new(false);
    let now = BEGAN.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1; let was = ASKED.load(Relaxed);
    if was == 0 || now - was >= 2000 { ASKED.store(now, Relaxed); let on = std::env::current_exe().ok().and_then(|p| std::fs::read_to_string(p.parent()?.join("mods").join("LegendaryWatch.txt")).ok()).is_some_and(|s| s.trim_start().starts_with("on")); ON.store(on, Relaxed); }
    ON.load(Relaxed)
}
mod clip { include!("clip.rs"); }
mod hold { include!("hold.rs"); }
mod lab { include!("lab.rs"); }
mod talk { include!("talk.rs"); }
extern "C" fn unload() { STOP.store(true, Release); if let Ok(mut l) = LINES.try_lock() { for id in l.drain(..) { if id > 0 { unsafe { hudPromptDelete(id); } } } } }
/// Behind a high back the camera has no room and ends up in his chest ("I sit down to enjoy the view and all I see is my insides", 25 Dec 2026): then he is not drawn, and the view is what one sees.
fn inside(e: Id, end: bool) {
    static GONE: AtomicBool = AtomicBool::new(false); let was = GONE.load(Acquire); let k = if was { 1.3 } else { 1.0 };
    let near = !end && raw(CAMERA, &[]).is_some_and(|r| { let c = site([f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]); [("SKEL_Head", 0.33f32), ("SKEL_Spine3", 0.40), ("SKEL_Pelvis", 0.38)].iter().any(|(b, m)| bone(e, b).is_some_and(|p| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt() < m * k)) });
    if near != was { GONE.store(near, Release); call(DISPLAY, &[e.0, e.1, !near as u64]); log(if near { "LegendaryMoves78 the camera is in him: he is not drawn" } else { "LegendaryMoves78 he is drawn again" }); }
}
const CAMERA: u64 = 0xF467A691A6ACDFDF; const DISPLAY: u64 = 0x37B27ED0E86B4B03;
/// Into the water (1), out of it (0), or he stands before it (2): the casino plugin changes his clothes, in the dark.
fn wash(n: u8) { unsafe { eventEmit(c"legendary.wash".as_ptr(), [c"{\"on\":0}", c"{\"on\":1}", c"{\"on\":2}"][n as usize].as_ptr()); } }
/// As well as he can be: after a night's sleep, after a shake.
fn restore(e: Id) { unsafe { if nativeExists(WHOLE) != 0 && nativeExists(HEALTH) != 0 { let n = raw(WHOLE, &[e.0, e.1, 0]).map_or(0, |r| r[0] as u32); if (50..5000).contains(&n) { call(HEALTH, &[e.0, e.1, n as u64, 0, 0, 0, 0]); } } if nativeExists(BREATH) != 0 { call(BREATH, &[e.0, e.1, f(100.0)]); } } }
/// So much goes from the money of the house (LegendaryFloor41 keeps it), in dollars.
fn pay(n: u32) { static K: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(78_000); let k = K.fetch_add(1, Relaxed); if let Ok(c) = CString::new(format!("{{\"id\":{k},\"take\":{}}}", n * 100)) { unsafe { eventEmit(c"legendary.bet".as_ptr(), c.as_ptr()); } } }
/// Off whatever he is at: the clip, the things, and he can be touched and walk again. The order matters: he is never left untouchable.
fn free(e: Id, things: &mut Vec<hold::Held>) { inside(e, true); for t in things.iter_mut() { t.away(); } things.clear(); call(NOW, &[e.0, e.1, 1, 1]); call(SOLID, &[e.0, e.1, 1, 1, 0]); call(FREEZE, &[e.0, e.1, 0]); }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); }
    let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != GAME_BUILD || !missing.is_empty() { log(&format!("LegendaryMoves78 inactive: another game build, or calls are missing {missing:X?}")); return }
    log(&format!("LegendaryMoves78 ready (ViceHook {:06X}): {} things to use", unsafe { getHookVersion() }, PLACES.len()));
    let mut act = Act::default(); let mut at = 0usize; let mut prompts = Prompts::default(); let mut last = Instant::now(); let mut enough = false; let mut faster = 0i32; let mut rest = Instant::now(); let born = Instant::now();
    let mut busy = Busy::default(); let mut bench = lab::Lab::default(); let mut tuned = Tuned::new(); let mut things: Vec<hold::Held> = vec![]; let mut now: Option<(u64, u64)> = None; let mut wanted: Option<(places::Clip, bool)> = None; let mut held: Option<Id> = None; let mut base = [0.0f32; 3]; let mut talk = talk::Talk::default(); let mut glass = 0usize; let mut fresh: Option<(Instant, usize)> = None; let mut soon = Instant::now(); let mut night: Option<Night> = None; let mut brew: Option<(Instant, usize)> = None; let mut cups = 0usize;
    loop {
        unsafe { scriptWait(if act.on() || !prompts.have.is_empty() { 0 } else { 120 }); }
        let dt = last.elapsed().as_secs_f32().min(0.1); last = Instant::now(); let who = me(); let view = unsafe { gameInView() } != 0 || watched();
        if STOP.load(Acquire) { prompts.clear(); if let Some(e) = held.take() { if act.on() && places::wet(PLACES[at].set) { wash(0); } free(e, &mut things); } return }
        let Some((e, p, able)) = who else { prompts.clear(); if let Some(h) = held.take() { free(h, &mut things); } act = Act::default(); continue };
        // another person is him now, he was hit, or something else has taken him away: let go at once
        if held.is_some_and(|h| h != e) || act.on() && !able || held.is_some() && (p[0] - base[0]).hypot(p[1] - base[1]) > 2.5 { if act.on() && places::wet(PLACES[at].set) { wash(0); } if let Some(h) = held.take() { free(h, &mut things); } act = Act::default(); prompts.clear(); rest = Instant::now(); log("LegendaryMoves78 let go"); continue }
        if watched() { bench.step(e); if std::mem::take(&mut bench.stop) { enough = true; } if bench.faster != 0 { faster = std::mem::take(&mut bench.faster); }
            if let Some(i) = bench.start.take().and_then(|n| PLACES.iter().position(|u| u.id == n)) { if act.begin(PLACES[i].set, 7) { at = i; enough = false; faster = 0; now = None; wanted = None; } } } if !act.on() { tuned.look(); }
        if act.on() {
            let s = PLACES[at].set; let u = tuned.list[at].clone(); let over = now.is_some_and(|(d, c)| !clip::playing(e, d, c) || clip::at(e, d, c) > 0.965);
            match act.tick(s, if view { dt } else { 0.0 }, wanted.is_none() && over, std::mem::take(&mut faster), std::mem::take(&mut enough)) {
                Do::Enter => {
                    if s.soft { base = p; held = Some(e); call(CLEAR, &[e.0, e.1, 1, 0]); } else { base = u.at; call(NOW, &[e.0, e.1, 1, 1]); call(SOLID, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); held = Some(e); set_down(e, u.at, u.look); }
                    if places::wet(s) { wash(1); } for t in things.iter_mut() { t.away(); } things = s.things.iter().zip(&u.things).map(|(t, n)| { let mut t = *t; if places::shake(s) { t.model = places::SHAKERS[cups % places::SHAKERS.len()]; cups += 1; } hold::Held::new(t, n.0, n.1) }).collect(); wanted = Some((s.main[act.pace], true)); glass = of_menu(s).unwrap_or(0); fresh = None; log(&format!("LegendaryMoves78 {}: he begins", PLACES[at].id));
                }
                Do::Main(n) => wanted = Some((s.main[n], true)),
                Do::Once(n) => wanted = Some((s.between[n], false)),
                // (whatever he had in his hand goes with it: until 31 December 2026 the shaker of the gym stayed tied to his hand for the rest of the evening)
                Do::Leave if s.soft => { if let Some((d, c)) = now.take() { clip::end(e, d, c, 0.35); } for t in things.iter_mut() { t.away(); } things.clear(); call(CLEAR, &[e.0, e.1, 1, 0]); held = None; wanted = None; log(&format!("LegendaryMoves78 {}: he is done on his feet", PLACES[at].id)); }
                Do::Leave => { if places::wet(s) { wash(0); } free(e, &mut things); held = None; now = None; wanted = None; let w = world(u.near); call(PUT_PED, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, 0, f(-1.0)]); call(FACE, &[e.0, e.1, f(heading(u.look))]); log(&format!("LegendaryMoves78 {}: he is done", PLACES[at].id)); }
                Do::Done => { rest = Instant::now(); }
                Do::Nothing => {}
            }
            // the clip that is wanted, as soon as its folder is in
            if let Some(((d, c), round)) = wanted { let (d, c) = (joaat(d), joaat(c)); if clip::ready(d) { let begin = now.is_none(); clip::play(e, d, c, clip::How { flags: if round { clip::LOOP } else { 0 }, into: if act.into > 0.0 { act.into } else if s.soft { 0.45 } else if begin { 0.02 } else { 0.35 }, out: 0.35, ..clip::How::default() }); now = Some((d, c)); wanted = None; } }
            // what he has ordered comes: not while he has the old glass at his lips
            if let Some((t, n)) = fresh { let calm = now == Some((joaat(s.main[0].0), joaat(s.main[0].1))) && wanted.is_none(); let t = t.elapsed().as_secs_f32(); if t > 1.7 && calm || t > 9.0 { if let Some(h) = things.first_mut() { h.change(MENU[n].0); } glass = n; fresh = None; log(&format!("LegendaryMoves78 {}: a new glass, {}", PLACES[at].id, MENU[n].0)); } }
            if held.is_some() { for t in &mut things { t.step(e); } inside(e, false); }
            if unsafe { nativeExists(HOLD_OFF) } != 0 { for c in DEAF { call(HOLD_OFF, &[0, c, 1]); } }
            // a night in his bed
            if let Some(n) = night.as_mut() { if act.step != Step::Busy { night = None; } else { match n.tick(if view { dt } else { 0.0 }) { Dawn::Morning => { let g = |n: u64| raw(n, &[]).map_or(0, |r| r[0] as u32); let (h, m) = till_morning(g(HOUR), g(MINUTE)); if unsafe { nativeExists(LATER) } != 0 { call(LATER, &[h as u64, m as u64, 0]); } restore(e); log(&format!("LegendaryMoves78 he has slept {h} h {m} min")); } Dawn::Up => { enough = true; } Dawn::Nothing => {} } } }
            let k = act.dark().max(night.as_ref().map_or(0.0, |n| n.dark())); if act.step == Step::Leaving { night = None; } if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k * 255.0) as u32) } }
        }
        talk.step(e, p, view && able && !act.on() && rest.elapsed().as_millis() > 700 && !sits(e), dt, &tuned.list, bench.grip.is_some_and(|t| t > Instant::now()));
        // it is ready: he takes it where he stands, if he has not walked off
        if let Some((t, i)) = brew { if t.elapsed().as_millis() > 3100 { brew = None; let n = tuned.list[i].near; if able && !act.on() && (p[0] - n[0]).hypot(p[1] - n[1]) < 3.0 && act.begin(PLACES[i].set, born.elapsed().as_nanos() as u64) { at = i; enough = false; faster = 0; now = None; wanted = None; restore(e); } } }
        let mut want: Vec<(What, &str)> = vec![];
        if view && rest.elapsed().as_millis() > 700 {
            if act.on() { if act.step == Step::Busy && night.is_none() { want.push((What::Off, PLACES[at].off)); if fresh.is_none() && of_menu(PLACES[at].set).is_some() { let n = (glass + 1) % MENU.len(); want.push((What::Order(n), if PLACES[at].id.starts_with("ph") { MENU[n].2 } else { MENU[n].1 })); } if !PLACES[at].set.word.is_empty() { want.push((What::Faster, PLACES[at].set.word)); } else if PLACES[at].set.main.len() > 1 && PLACES[at].set.beats.is_empty() { if act.pace + 1 < PLACES[at].set.main.len() { want.push((What::Faster, "Faster")); } if act.pace > 0 { want.push((What::Slower, "Slower")); } } } }
            else if able && brew.is_none() && !sits(e) { if let Some(i) = asked(p, &tuned.list).filter(|&i| !busy.taken(i, e, &tuned.list[i])) { want.push((What::Use(i), PLACES[i].ask)); if places::wet(PLACES[i].set) && soon.elapsed().as_secs() >= 3 { soon = Instant::now(); wash(2); } clip::ready(joaat(PLACES[i].set.main[PLACES[i].set.first].0)); } }
        }
        if talk.who.is_some() && !act.on() { want.clear(); if talk.quiet() { want.push((What::Hello, "Say hello")); } if let Some(i) = talk.seat.filter(|&i| !busy.taken(i, e, &tuned.list[i])) { want.push((What::Drink(i), "Buy a drink")); clip::ready(joaat(PLACES[i].set.main[PLACES[i].set.first].0)); } }
        if !want.is_empty() && !act.on() && unsafe { nativeExists(HOLD_OFF) } != 0 { for c in [0xDB096B85u64, 0xDE794E3E] { call(HOLD_OFF, &[0, c, 1]); } }
        match prompts.step(&want) { Some(What::Hello) => talk.hello(e), Some(w @ (What::Use(i) | What::Drink(i))) if !act.on() => { if matches!(w, What::Drink(_)) { talk.poured(); } if places::shake(PLACES[i].set) { if brew.is_none() { pay(8); talk::sound("gym", "blender", [27.07, 22.41, 8.4]); brew = Some((Instant::now(), i)); log("LegendaryMoves78 a shake is made for him"); } } else if act.begin(PLACES[i].set, born.elapsed().as_nanos() as u64) { at = i; enough = false; faster = 0; now = None; wanted = None; } } Some(What::Off) => enough = true, Some(What::Order(n)) => { fresh = Some((Instant::now(), n)); talk.again(e, p); } Some(What::Faster) if act.on() && places::sleeps(PLACES[at].set) => { night = Some(Night::default()); log("LegendaryMoves78 he goes to sleep"); } Some(What::Faster) => faster = 1, Some(What::Slower) => faster = -1, _ => {} }
    }
}
/// He sits somewhere already: in the game's own way, or at a card table, where the casino floor has him sit by one plain movement (settled.rs there).
fn sits(e: Id) -> bool { yes(ANY, &[e.0, e.1, 0]) || ["ambient@scenarios@sit@chair@attable@male_a@average@base", "ambient@scenarios@sit@chair@attable@female_a@average@base"].iter().any(|d| clip::playing(e, joaat(d) as u64, joaat("base") as u64)) }
/// What can be had at a bar: the glass, and the line that asks for it.
const MENU: [(&str, &str, &str); 3] = [("prop_am_glass_brandy_01a", "Order a whiskey", "Pour a whiskey"), ("prop_am_drink_cocktail_03a", "Order a cocktail", "Mix a cocktail"), ("prop_am_drink_champagne_01a", "Order champagne", "Pour champagne")];
/// Which of these he gets first at a seat before a bar; nothing at the other seats.
fn of_menu(s: &places::Set) -> Option<usize> { if ![&places::DRINK, &places::DRINK_SUN, &places::SOFA].iter().any(|k| std::ptr::eq::<places::Set>(*k, s)) { return None } s.things.first().and_then(|t| MENU.iter().position(|m| m.0 == t.model)) }
/// How much room a place needs (m), or nothing where the guests leave it to him anyway (the roof, the club, the sportsbook). The game counts a person as a
/// ball of nearly a metre: on a stool or a sofa only the seat itself is asked about, or the neighbours would keep it from him.
fn room(id: &str) -> Option<f32> { let is = |l: &[&str]| l.iter().any(|k| id.starts_with(k)); if id.contains("decks") || is(&["sky", "club", "vip", "board", "hall", "deck", "beach", "hl"]) { None } else if is(&["bar", "su"]) { Some(0.05) } else if id == "lgtub" { Some(0.42) } else { Some(0.75) } }
/// Whether a guest is at a place already (looked at twice a second): then he is not asked.
#[derive(Default)] struct Busy { last: Option<(usize, Instant, bool)> }
impl Busy {
    fn taken(&mut self, i: usize, me: Id, u: &Now) -> bool {
        if let Some((n, t, v)) = self.last { if n == i && t.elapsed().as_millis() < 500 { return v } }
        // the game itself knows whether somebody but him is within three quarters of a metre; on stools and sofas the neighbours sit nearer than that
        let q = world([u.at[0], u.at[1], u.at[2] + 0.4]); let v = !PLACES[i].set.soft && room(PLACES[i].id).is_some_and(|r| yes(TAKEN, &[xy(q), f(q[2]), f(r), 0, 0, 1, 0, 0, me.0, me.1, 0]));
        self.last = Some((i, Instant::now(), v)); v
    }
}
/// The place he is asked about: the nearest within reach, on the same floor, with the numbers in use.
fn asked(p: V, l: &[Now]) -> Option<usize> { l.iter().enumerate().filter(|(_, u)| (p[2] - u.near[2]).abs() < 1.0).map(|(i, u)| (i, (p[0] - u.near[0]).hypot(p[1] - u.near[1]) - PLACES[i].reach)).filter(|a| a.1 < 0.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0) }
#[no_mangle]
pub extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 { unsafe { match reason { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

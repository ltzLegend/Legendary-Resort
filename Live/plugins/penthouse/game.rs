//! The part that talks to the game. Ids are those of ViceHook's sdk/inc/natives.h; each was seen working live in this build before it came here
//! (camera, objects and people in the casino plugin, the effects by console on 22 Dec 2026).
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::{bath::{Bath, Do, Step, Wash, FOLDER}, board, fixtures::{self, *}, pool::{balls::*, brain::*, rules::*, session::*}, words::{self, Mark, Row}};
use std::{collections::HashMap, ffi::{c_char, c_void, CStr, CString}, os::windows::ffi::OsStrExt, path::PathBuf, sync::{atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::*}, mpsc}, time::Instant};
#[repr(C)] #[derive(Clone, Copy, Default)] struct Point { x: f32, y: f32, z: f32, w: f32 }
#[repr(C)] #[derive(Clone, Copy, Default, PartialEq, Eq)] struct Id(u64, u64);
#[repr(C)] #[derive(Clone, Copy, Default)] struct PadState { buttons: u16, left: u8, right: u8, sticks: [i16; 4] }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Mouse { size: u32, x: f32, y: f32, inside: i32, buttons: u32, wheel: i32 }
#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    fn scriptRegister(module: *mut c_void, entry: extern "C" fn()); fn scriptUnregister(module: *mut c_void); fn scriptWait(ms: u32);
    fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
    fn keyboardHandlerRegister(handler: extern "C" fn(u32, u16, u8, i32, i32, i32, i32)); fn keyboardHandlerUnregister(handler: extern "C" fn(u32, u16, u8, i32, i32, i32, i32));
    fn getGameVersion() -> u32; fn getHookVersion() -> u32; fn logLine(line: *const c_char); fn gameInView() -> i32;
    
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn drawPoly(p: *const f32, n: i32, c: u32); fn drawLine(x: f32, y: f32, u: f32, v: f32, width: f32, c: u32);
    fn drawTextFont(s: *const c_char, x: f32, y: f32, size: f32, c: u32, align: i32, font: i32); fn getTextWidthFont(s: *const c_char, size: f32, font: i32) -> f32;
    fn createTextureFromPixels(px: *const u32, w: i32, h: i32) -> i32; fn drawImage(t: i32, x: f32, y: f32, w: f32, h: f32, o: f32);
    fn getPadState(out: *mut PadState) -> i32; fn getMouseState(out: *mut Mouse) -> i32; fn blockGameInput(what: u32);
    fn spawnObject(key: u64, at: Point, out: *mut Id) -> i32; fn spawnPed(key: u64, at: Point, heading: f32, out: *mut Id) -> i32;
    fn audioPlayAt(path: *const u16, at: Point, range: f32, volume: f32, again: i32) -> i32; fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32; fn audioPlaying(id: i32) -> i32; fn pedBoneRotationSet(p: Who, tag: i32, x: f32, y: f32, z: f32) -> i32; fn pedBoneRotationClear(p: Who, tag: i32); fn eventEmit(name: *const c_char, json: *const c_char) -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64;
}
const PLAYER: u64 = 0x6471F11FF69D8A77; const COORDS: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const EXISTS: u64 = 0xD1F0E9882BD42914;
const PUT_PED: u64 = 0xF9F5FD94F97BC258; const PUT: u64 = 0x53E25C7ADC65CCAE; const FACE: u64 = 0xBA3B9AE430D463F9; const TILT: u64 = 0x0121BBE16337CEB2; const FREEZE: u64 = 0x294E68AB82610485; const VISIBLE: u64 = 0x37B27ED0E86B4B03;
const TOUCH: u64 = 0xF6BAC47309907DF6; const LOD: u64 = 0x58378840A04BF80F; const KEEP: u64 = 0xF7D1A79123E63D77; const DELETE: u64 = 0x42E65B68B32C7387;
const CAM: u64 = 0xD81D29F467466460; const CAM_AIM: u64 = 0xE3C5BF3D6B74C6CB; const CAM_SHOW: u64 = 0x1B6BD1B0CCD7EE98; const CAM_END: u64 = 0x2802AEBAB1981F49; const CAM_IS: u64 = 0x89B028FBEAC52BA8; const CAM_PUT: u64 = 0x611B6219061182BE; const CAM_FOV: u64 = 0x77262BD6D89991A6;
const PROJECT: u64 = 0x3374F13934AF2850; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const HOLD_OFF: u64 = 0xF863094301664992;
const STILL: u64 = 0x126CE6A66E641EC1; const CLEAR: u64 = 0xE9500D321E10C3ED; const GO: u64 = 0x1FBF2ED19E1C9F48; const BONE: u64 = 0x3893EDB145357016; const BONE_AT: u64 = 0xCB97E35A7D305AF1; const TURN_TO: u64 = 0x6780E0C26C46C5C8; const CALM: u64 = 0x9268240B607556B2;
/// The game's own washing under a beach shower (its activities are asked for by the joaat of their name), and the wet skin that comes with it.
const SCENARIO: u64 = 0xEDD6EAB0ADB4ABC9; const ACTING: u64 = 0xA837DD93CB2953EE; const WET_ON: u64 = 0xF84ACFE64AB7A1B6; const WET_TO: u64 = 0x2DA8E55FBB349BB8; const WET_BY: u64 = 0x8F175D3406300A44;
const WASH: &str = "prop_beachshower_wash"; const UNDER: V = [-64.90, 108.78, fixtures::FLOOR];
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_SET: u64 = 0x4F05327FC98B0C76; const FX_END: u64 = 0x863676D6BA6A670A; const FX_IS: u64 = 0x9E1770D5622A500A;
const NEEDED: [u64; 34] = [PLAYER, COORDS, IN_CAR, DEAD, EXISTS, PUT_PED, PUT, FACE, TILT, FREEZE, VISIBLE, TOUCH, LOD, KEEP, DELETE, CAM, CAM_AIM, CAM_SHOW, CAM_END, CAM_IS, CAM_PUT, CAM_FOV, PROJECT, STILL, CLEAR, GO, BONE, BONE_AT, FX_ASK, FX_IN, FX_USE, FX_START, FX_SET, FX_END];
const GAME_BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut();
static STOP: AtomicBool = AtomicBool::new(false); static KEYS: AtomicU32 = AtomicU32::new(0);
fn log(s: &str) { if let Ok(c) = CString::new(s) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn joaat(s: &str) -> u64 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) as u64 }
/// Site metres to the world and back.
fn world(p: V) -> V { let (c, s) = (0.9396926f32, 0.3420201f32); [-116.05 + c * p[0] - s * p[1], 3119.125 - s * p[0] - c * p[1], p[2]] }
fn site(w: V) -> V { let (c, s) = (0.9396926f32, 0.3420201f32); let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [c * x - s * y, -s * x - c * y, w[2]] }
fn point(p: V) -> Point { let w = world(p); Point { x: w[0], y: w[1], z: w[2], w: 0.0 } }
fn show(e: Id, on: bool) { call(VISIBLE, &[e.0, e.1, on as u64]); }
fn put(e: Id, p: board::Pose) { let w = world(p.at); call(PUT, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(TILT, &[e.0, e.1, f(p.turn[0]) | f(p.turn[1]) << 32, f(p.turn[2]), 2, 1]); }
fn remove(e: Id) { if e != Id::default() && yes(EXISTS, &[e.0, e.1]) { let mut q = e; call(DELETE, &[&mut q as *mut Id as u64]); } }

// ---- keyboard: held keys, for whoever has no pad at hand
extern "C" fn key(code: u32, _: u16, _: u8, _: i32, _: i32, _: i32, up: i32) { crate::hands::press(&KEYS, code, up); }
struct Hands { mouse: Option<f32> }
impl Hands {
    fn read(&mut self) -> Pad {
        let mut s = PadState::default(); unsafe { getPadState(&mut s); } use crate::hands as h; let k = KEYS.load(Acquire); let on = |b: u32| k & b != 0; let ax = |v: i16| (v as f32 / 32767.0).clamp(-1.0, 1.0); let two = |a: bool, b: bool| a as i32 as f32 - b as i32 as f32; let bit = |b: u16| s.buttons & b != 0;
        let mut m = Mouse { size: 24, ..Mouse::default() }; let seen = unsafe { getMouseState(&mut m) } != 0; let moved = match (seen, self.mouse) { (true, Some(x)) => (m.x - x).clamp(-0.2, 0.2), _ => 0.0 }; self.mouse = seen.then_some(m.x);
        Pad { lx: (ax(s.sticks[0]) + two(on(h::GO_RIGHT), on(h::GO_LEFT))).clamp(-1.0, 1.0), ly: (ax(s.sticks[1]) + two(on(h::GO_UP), on(h::GO_DOWN))).clamp(-1.0, 1.0), rx: (ax(s.sticks[2]) + two(on(h::SEE_RIGHT), on(h::SEE_LEFT))).clamp(-1.0, 1.0), ry: (ax(s.sticks[3]) + two(on(h::SEE_UP), on(h::SEE_DOWN))).clamp(-1.0, 1.0), lt: (s.left as f32 / 255.0).max(if on(h::LT) { 1.0 } else { 0.0 }),
            a: bit(0x1000) || on(h::A) || seen && m.buttons & 1 != 0, b: bit(0x2000) || on(h::B), x: bit(0x4000) || on(h::X), y: bit(0x8000) || on(h::Y), up: bit(1) || on(h::UP), down: bit(2) || on(h::DOWN), left: bit(4) || on(h::LEFT), right: bit(8) || on(h::RIGHT), mouse: moved }
    }
}

// ---- sounds, when their files are there
struct Ears { dir: PathBuf, have: HashMap<String, Option<Vec<u16>>>, hum: [i32; 4], loud: [f32; 4] }
impl Ears {
    fn new() -> Ears { let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join(r"mods\Standing41D\sounds"))).unwrap_or_default(); Ears { dir, have: HashMap::new(), hum: [0; 4], loud: [0.0; 4] } }
    fn file(&mut self, n: &str) -> Option<&Vec<u16>> { let d = &self.dir; self.have.entry(n.into()).or_insert_with(|| { let p = d.join(n.replace('/', "\\") + ".wav"); p.is_file().then(|| p.as_os_str().encode_wide().chain(Some(0)).collect()) }).as_ref() }
    fn play(&mut self, n: &str, at: V, range: f32, loud: f32) { if let Some(p) = self.file(n) { unsafe { audioPlayAt(p.as_ptr(), point(at), range, loud, 0); } } }
    fn hums(&mut self, x: &Fixtures) {
        for (i, h) in HUMS.iter().enumerate() {
            let want = x.level[index(h.0)] * h.4;
            if want <= 0.0 { if self.hum[i] > 0 { unsafe { audioStop(self.hum[i]); } self.hum[i] = 0; } continue }
            if self.hum[i] <= 0 { let Some(p) = self.file(h.1) else { continue }; let id = unsafe { audioPlayAt(p.as_ptr(), point(h.2), h.3, want, 1) }; self.hum[i] = id.max(0); self.loud[i] = want; }
            else if (self.loud[i] - want).abs() > 0.02 || want == h.4 && self.loud[i] != want { unsafe { audioVolume(self.hum[i], want); } self.loud[i] = want; }
        }
    }
    fn quiet(&mut self) { for h in &mut self.hum { if *h > 0 { unsafe { audioStop(*h); } *h = 0; } } }
}

// ---- effects
struct Fx { id: [i32; JETS.len()], flow: [f32; JETS.len()], asked: bool, ready: bool, looked: Instant, t: Tuning }
impl Fx {
    fn new() -> Fx { Fx { id: [0; JETS.len()], flow: [-1.0; JETS.len()], asked: false, ready: false, looked: Instant::now(), t: Tuning::default() } }
    fn tune(&mut self, t: Tuning) { if t != self.t { self.t = t; for i in 0..JETS.len() { if JETS[i].part == Part::Water { self.end(i); } } } }
    fn end(&mut self, i: usize) { if self.id[i] != 0 { call(FX_END, &[self.id[i] as u32 as u64, 0]); self.id[i] = 0; self.flow[i] = -1.0; } }
    fn clear(&mut self) { for i in 0..JETS.len() { self.end(i); } }
    fn step(&mut self, x: &Fixtures) {
        if x.level.iter().all(|&l| l <= 0.0) { self.clear(); return }
        if !self.ready {
            let mut packs: Vec<&str> = JETS.iter().map(|j| j.pack).collect(); packs.sort(); packs.dedup();
            if !self.asked || self.looked.elapsed().as_millis() > 1500 { for p in &packs { call(FX_ASK, &[joaat(p)]); } self.asked = true; self.looked = Instant::now(); }
            if !packs.iter().all(|p| yes(FX_IN, &[joaat(p)])) { return } self.ready = true; log("LegendaryPenthouse62 effects are in");
        }
        let check = self.looked.elapsed().as_millis() > 1000; if check { self.looked = Instant::now(); }
        let mut begun = 0;
        for (i, j) in JETS.iter().enumerate() {
            let l = x.level[index(j.part)]; if l <= 0.0 { self.end(i); continue }
            if check && self.id[i] != 0 && !yes(FX_IS, &[self.id[i] as u32 as u64]) { self.id[i] = 0; self.flow[i] = -1.0; }
            if self.id[i] == 0 {
                if begun >= 3 { continue } begun += 1; let w = world(j.at); call(FX_USE, &[joaat(j.pack)]);
                // the turn is about the world's own axes; half a turn about x points down whatever the yaw
                let r = raw(FX_START, &[joaat(j.name), xy(w), f(w[2]), xy(j.turn), f(j.turn[2]), f(if j.part == Part::Water { self.t.scale } else { j.scale }), 0, 0, 0, 0, 0]); self.id[i] = r.map_or(0, |r| r[0] as u32 as i32); if self.id[i] == 0 { continue }
                for (n, v) in j.set { call(FX_SET, &[self.id[i] as u32 as u64, joaat(n), f(*v), 0]); }
                if j.part == Part::Water { for (n, v) in [("spread", self.t.spread), ("count", self.t.count)] { call(FX_SET, &[self.id[i] as u32 as u64, joaat(n), f(v), 0]); } }
            }
            if let Some((n, full)) = j.flow { let v = l * full * if j.part == Part::Water { self.t.pressure } else { 1.0 }; if (v - self.flow[i]).abs() > 0.015 || l >= 1.0 && self.flow[i] != v { call(FX_SET, &[self.id[i] as u32 as u64, joaat(n), f(v), 0]); self.flow[i] = v; } }
        }
    }
}

// ---- the light in the shower: five glowing pieces in one place, one of them shown, and the light it throws on water and stone
const LIGHT: u64 = 0xF206D80B2D261FB3; const HOUR: u64 = 0x3D4E6E6637D30DF7;
struct Neon { id: [Id; 5], colour: usize, last: Instant, tries: u32, lamps: bool }
impl Neon {
    fn file() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join(r"mods\LegendaryPenthouse62.light"))).unwrap_or_default() }
    fn new() -> Neon { let c = std::fs::read_to_string(Neon::file()).ok().and_then(|s| s.trim().parse::<usize>().ok()).filter(|&c| c < 5).unwrap_or(0); Neon { id: [Id::default(); 5], colour: c, last: Instant::now(), tries: 0, lamps: unsafe { nativeExists(LIGHT) != 0 && nativeExists(HOUR) != 0 } } }
    fn next(&mut self) { self.colour = (self.colour + 1) % 5; for (i, e) in self.id.iter().enumerate() { if *e != Id::default() { show(*e, i == self.colour); } } let _ = std::fs::write(Neon::file(), format!("{}\n", self.colour)); }
    fn step(&mut self, t: &Tuning) {
        if self.tries < 60 && self.last.elapsed().as_millis() > 60 { if let Some(i) = self.id.iter().position(|&e| e == Id::default()) {
            self.last = Instant::now(); self.tries += 1; let at = [-64.90, 108.78, fixtures::FLOOR]; let mut e = Id::default();
            if unsafe { spawnObject(crate::keys::LIGHTS[i], point(at), &mut e) } != 0 && e != Id::default() { call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(LOD, &[e.0, e.1, 60]); call(KEEP, &[e.0, e.1, 1, 1]); put(e, board::Pose { at, turn: [0.0, 0.0, -0.34906585] }); show(e, i == self.colour); self.id[i] = e; if self.id.iter().all(|&e| e != Id::default()) { log("LegendaryPenthouse62 the shower's light is in"); } }
        } }
        if self.lamps && t.glow > 0.0 { let h = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let k = if (7..19).contains(&h) { t.day } else { 1.0 }; let c = COLOURS[self.colour].1;
            for (p, s) in GLOWS { let w = world(p); call(LIGHT, &[xy(w), f(w[2]), c[0] as u64, c[1] as u64, c[2] as u64, f(t.range), f(t.glow * s * k)]); } }
    }
    fn clear(&mut self) { for e in self.id { remove(e); } self.id = [Id::default(); 5]; self.tries = 0; }
}

// ---- the balls, the cue and the other man
const BALLS: [&str; 16] = ["prop_am_pool_ball_cue", "prop_am_pool_ball_01a", "prop_am_pool_ball_02a", "prop_am_pool_ball_03a", "prop_am_pool_ball_04a", "prop_am_pool_ball_05a", "prop_am_pool_ball_06a", "prop_am_pool_ball_07a", "prop_am_pool_ball_08a", "prop_am_pool_ball_09a", "prop_am_pool_ball_10a", "prop_am_pool_ball_11a", "prop_am_pool_ball_12a", "prop_am_pool_ball_13a", "prop_am_pool_ball_14a", "prop_am_pool_ball_15a"];
/// The cue stands in its place of the rack on the wall until somebody plays (it lay across the table before: "it can just hang on the wall with the others", 24 Dec 2026). The rack: relief135/rack136.py.
const LYING: Cue = Cue { tip: [-0.127, 2.283, 1.9454], dir: [0.0, 0.0, 1.0] };
struct Things { id: [Id; 17], at: [Option<board::Pose>; 17], seen: [bool; 17], last: Instant, tries: u32 }
impl Things {
    fn new() -> Things { Things { id: [Id::default(); 17], at: [None; 17], seen: [true; 17], last: Instant::now(), tries: 0 } }
    fn all(&self) -> bool { self.id.iter().all(|&e| e != Id::default()) }
    /// One more of them, at its place, a few times a second.
    fn bring(&mut self, t: &Table, b: &Balls) {
        if self.all() || self.tries > 120 || self.last.elapsed().as_millis() < 40 { return } self.last = Instant::now(); let Some(i) = self.id.iter().position(|&e| e == Id::default()) else { return };
        let p = if i < 16 { board::ball(t, &b.b[i]).unwrap_or(board::Pose { at: board::site([0.0, 0.0, 0.40]), turn: [0.0; 3] }) } else { board::cue(&LYING) };
        let mut e = Id::default(); self.tries += 1; if unsafe { spawnObject(crate::keys::KEYS[i], point(p.at), &mut e) } == 0 || e == Id::default() { return }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(LOD, &[e.0, e.1, 60]); call(KEEP, &[e.0, e.1, 1, 1]); put(e, p); self.id[i] = e; self.at[i] = Some(p); self.seen[i] = true;
        if self.all() { log("LegendaryPenthouse62 balls and cue are on the table"); }
    }
    fn set(&mut self, i: usize, p: Option<board::Pose>) {
        let e = self.id[i]; if e == Id::default() { return }
        match p { Some(p) => { if self.at[i] != Some(p) { put(e, p); self.at[i] = Some(p); } if !self.seen[i] { show(e, true); self.seen[i] = true; } } None => if self.seen[i] { show(e, false); self.seen[i] = false; } }
    }
    fn lay(&mut self, t: &Table, b: &Balls, c: Option<&Cue>) { for i in 0..16 { self.set(i, board::ball(t, &b.b[i])); } self.set(16, c.map(board::cue)); }
    fn clear(&mut self) { for e in self.id { remove(e); } *self = Things::new(); }
}
/// A man in a good suit (a_m_m_aa_corporate_formal_mixed_high_00).
const PRO: u64 = 0x37E46824DE0001A9;
struct Man { id: Id, post: Id, at: [f32; 2], goal: [f32; 2], way: Vec<[f32; 2]>, since: Instant, shown: bool, face: f32, turned: bool }
fn foot(p: [f32; 2], z: f32) -> V { board::site([p[0], p[1], z]) }
/// A ball nobody sees over the table's middle, turned as the table is. People are sent to places told from it: sent to places of the world they do
/// not take a step (seen 22 Dec 2026), told from a thing they walk.
fn post() -> Id {
    let p = board::Pose { at: board::site([0.0, 0.0, 1.0]), turn: [0.0, 0.0, board::YAW] }; let mut e = Id::default(); if unsafe { spawnObject(crate::keys::KEYS[0], point(p.at), &mut e) } == 0 || e == Id::default() { return Id::default() }
    call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(KEEP, &[e.0, e.1, 1, 1]); show(e, false); put(e, p); e
}
/// A cue somebody holds beside him while he waits or walks: upright through his right hand, its foot a little behind the hand.
struct Held { id: Id, foot: Option<[f32; 2]>, seen: bool, bone: Option<i32>, tries: u32, was: Option<[f32; 3]>, pace: [f32; 2], walks: f32 }
impl Held {
    fn new() -> Held { Held { id: Id::default(), foot: None, seen: true, bone: None, tries: 0, was: None, pace: [0.0; 2], walks: 0.0 } }
    fn step(&mut self, man: Id, on: bool, dt: f32) {
        if self.id == Id::default() { if !on || self.tries > 20 { return } self.tries += 1; let mut e = Id::default(); if unsafe { spawnObject(crate::keys::KEYS[16], point(board::site([0.0, 0.0, 0.4])), &mut e) } == 0 || e == Id::default() { return } call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(KEEP, &[e.0, e.1, 1, 1]); show(e, false); self.seen = false; self.id = e; }
        if self.bone.is_none() { self.bone = raw(BONE, &[man.0, man.1, joaat("SKEL_R_HAND")]).map(|r| r[0] as u32 as i32).filter(|b| (0..4000).contains(b)); }
        let hand = if on { self.bone.and_then(|b| raw(BONE_AT, &[man.0, man.1, b as u32 as u64])).map(|r| { let p: Point = unsafe { std::mem::transmute(r) }; let q = site([p.x, p.y, p.z]); [q[0] - board::AT[0], board::AT[1] - q[1], q[2] - board::FLOOR] }).filter(|h| h.iter().all(|v| v.is_finite()) && (0.45..1.55).contains(&h[2])) } else { None };
        let Some(h) = hand else { if self.seen { show(self.id, false); self.seen = false; } self.foot = None; self.was = None; self.walks = 0.0; return };
        // how he goes, calmly: the hand swings while he walks, his way does not
        if let Some(w) = self.was { let u = 1.0 - (-dt * 3.5).exp(); for i in 0..2 { let v = ((h[i] - w[i]) / dt.max(0.004)).clamp(-3.0, 3.0); self.pace[i] += (v - self.pace[i]) * u; } } self.was = Some(h); let v = self.pace[0].hypot(self.pace[1]); let goes = ((v - 0.18) / 0.35).clamp(0.0, 1.0); self.walks += (goes - self.walks) * (1.0 - (-dt * 5.0).exp());
        // the foot comes after the hand; standing it is a hand's width nearer the table
        let r = h[0].hypot(h[1]).max(0.1); let to = [h[0] - h[0] / r * 0.05, h[1] - h[1] / r * 0.05]; let k = 1.0 - (-dt * 7.0).exp();
        let q = match self.foot { Some(q) if (q[0] - to[0]).hypot(q[1] - to[1]) < 0.7 => [q[0] + (to[0] - q[0]) * k, q[1] + (to[1] - q[1]) * k], _ => to }; self.foot = Some(q);
        let up = [h[0] - q[0], h[1] - q[1], h[2] - 0.035]; let l = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2]).sqrt(); let d = up.map(|v| v / l);
        // standing it rests on the floor; walking he carries it clear of the floor, the tip a little ahead
        let m = self.walks; let a = [d[0] + (self.pace[0] / v.max(0.2) * 0.20 - d[0]) * m, d[1] + (self.pace[1] / v.max(0.2) * 0.20 - d[1]) * m, d[2] + (0.98 - d[2]) * m]; let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt(); let d = a.map(|v| v / n); let below = l + (0.60 - l) * m; let k = 1.4984 - below;
        put(self.id, board::cue(&Cue { tip: [h[0] + d[0] * k, h[1] + d[1] * k, h[2] + d[2] * k], dir: d })); if !self.seen { show(self.id, true); self.seen = true; }
    }
}
impl Held {
    /// The same cue once more, farther back in the same line: an extension on the one he shoots with.
    fn behind(&mut self, c: &Cue, by: f32) {
        if self.id == Id::default() { if self.tries > 20 { return } self.tries += 1; let mut e = Id::default(); if unsafe { spawnObject(crate::keys::KEYS[16], point(board::site([0.0, 0.0, 0.4])), &mut e) } == 0 || e == Id::default() { return } call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(KEEP, &[e.0, e.1, 1, 1]); self.id = e; self.seen = true; }
        put(self.id, board::cue(&Cue { tip: std::array::from_fn(|i| c.tip[i] - c.dir[i] * by), dir: c.dir })); if !self.seen { show(self.id, true); self.seen = true; } self.foot = None; self.was = None; self.walks = 0.0;
    }
}
impl Man {
    fn new(p: [f32; 2], face: f32) -> Option<Man> {
        let mut e = Id::default(); if unsafe { spawnPed(PRO, point(foot(p, 0.02)), board::heading(face), &mut e) } == 0 || e == Id::default() { log("LegendaryPenthouse62: the house pro did not come"); return None }
        call(KEEP, &[e.0, e.1, 1, 1]); call(CALM, &[e.0, e.1, 1]); let m = Man { id: e, post: post(), at: p, goal: p, way: vec![], since: Instant::now(), shown: true, face, turned: false }; m.place(p, face); Some(m)
    }
    fn place(&self, p: [f32; 2], face: f32) { let w = world(foot(p, 0.005)); call(CLEAR, &[self.id.0, self.id.1, 1, 0]); call(PUT_PED, &[self.id.0, self.id.1, xy(w), f(w[2]), 0, 0, 0, 0, f(-1.0)]); call(FACE, &[self.id.0, self.id.1, f(board::heading(face))]); call(STILL, &[self.id.0, self.id.1, u32::MAX as u64]); }
    fn here(&self) -> Option<[f32; 2]> { feet(self.id).map(|p| [p[0] - board::AT[0], board::AT[1] - p[1]]) }
    fn go(&self, p: [f32; 2]) { if self.post != Id::default() { call(GO, &[self.id.0, self.id.1, self.post.0, self.post.1, xy([p[0], p[1], 0.0]), f(0.0), f(1.0), 9000, 0]); } }
    /// Walks to where he should be; when nobody sees him he is simply there.
    fn step(&mut self, want: ([f32; 2], f32, bool), other: Option<[f32; 2]>) {
        let (p, face, seen) = want; let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        if !seen { if self.shown { show(self.id, false); self.shown = false; } self.at = p; self.goal = p; self.face = face; self.way.clear(); return }
        if !self.shown { self.place(p, face); show(self.id, true); self.shown = true; self.at = p; self.goal = p; self.face = face; self.way.clear(); self.turned = true; return }
        if far(p, self.goal) > 0.35 { let from = self.here().unwrap_or(self.at); self.goal = p; self.face = face; self.way = board::round(from, p, other); self.since = Instant::now(); self.turned = false; let q = self.way[0]; call(CLEAR, &[self.id.0, self.id.1, 1, 0]); self.go(q); return }
        if let Some(&q) = self.way.first() {
            let h = self.here().unwrap_or(q); let late = self.since.elapsed().as_secs_f32() > 6.0; let last = self.way.len() == 1;
            if far(h, q) < (if last { 0.22 } else { 0.45 }) || late { self.way.remove(0); self.at = h; self.since = Instant::now(); if let Some(&n) = self.way.first() { self.go(n); } else if late { log("LegendaryPenthouse62: he did not get to his place on foot"); self.place(self.goal, self.face); } }
        } else if !self.turned && self.since.elapsed().as_millis() > 250 { self.turned = true; if unsafe { nativeExists(TURN_TO) } != 0 { call(CLEAR, &[self.id.0, self.id.1, 1, 0]); call(TURN_TO, &[self.id.0, self.id.1, f(board::heading(self.face)), 1200]); } }
    }
    fn arrived(&self) -> bool { self.way.is_empty() }
}
fn feet(e: Id) -> Option<V> { raw(COORDS, &[e.0, e.1, 0]).map(|r| { let p: Point = unsafe { std::mem::transmute(r) }; site([p.x, p.y, p.z - 1.03]) }).filter(|p| p.iter().all(|v| v.is_finite())) }

// ---- pictures over the picture
fn faded(c: u32, o: f32) -> u32 { (c & !255) | ((c & 255) as f32 * o.clamp(0.0, 1.0)) as u32 }
fn disc(x: f32, y: f32, r: f32, a: f32, c: u32) { let mut p = [0f32; 44]; for i in 0..22 { let (s, q) = (i as f32 * std::f32::consts::TAU / 22.0).sin_cos(); p[2 * i] = x + r * q / a; p[2 * i + 1] = y + r * s; } unsafe { drawPoly(p.as_ptr(), 22, c) } }
use crate::hands;
include!("../common/caps.rs");
/// The keys that stand for a button while he plays at the keyboard; the cue is aimed with the mouse.
fn caps(b: Button) -> &'static [u32] { match b { Button::A => &[hands::A], Button::B => &[hands::B], Button::X => &[hands::X], Button::Y => &[hands::Y], Button::Stick => &[hands::WALK], Button::Look => &[hands::MOUSE], Button::Cross => &[hands::CROSS] } }
fn button(b: Button, x: f32, y: f32, size: f32, a: f32) {
    if hands::typing() { return keys_draw(caps(b), x, y, size, a, 1.0) }
    let (cx, cy) = (x + size * 0.58 / a, y + size * 0.62); disc(cx, cy, size * 0.60, a, 0x0A0D10B0);
    let (c, t) = match b { Button::A => (0x3FA95BE6u32, c"A"), Button::B => (0xC9473EE6, c"B"), Button::X => (0x3E78C9E6, c"X"), Button::Y => (0xD8A92EE6, c"Y"), Button::Stick => (0x6E6B66E6, c"L"), Button::Look => (0x6E6B66E6, c"R"), Button::Cross => (0, c"") };
    if b != Button::Cross { disc(cx, cy, size * 0.53, a, c); unsafe { drawTextFont(t.as_ptr(), cx, cy - size * 0.47, size * 0.80, 0xFFFFFFFF, 1, 0) } return }
    let (w, l) = (size * 0.15, size * 0.46);
    for (dx, dy) in [(0.0f32, -1.0f32), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] { let q = [(dx * w - dy * w, dy * w + dx * w), (dx * l - dy * w, dy * l + dx * w), (dx * l + dy * w, dy * l - dx * w), (dx * w + dy * w, dy * w - dx * w)]; let mut p = [0f32; 8]; for (i, (u, v)) in q.into_iter().enumerate() { p[2 * i] = cx + u / a; p[2 * i + 1] = cy + v; } unsafe { drawPoly(p.as_ptr(), 4, 0xF3CC74FF) } }
}
fn shade() -> i32 {
    static T: AtomicI32 = AtomicI32::new(-1); let old = T.load(SeqCst); if old != -1 { return old } const W: usize = 96; const H: usize = 48; let soft = |t: f32| { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let mut px = vec![0u32; W * H]; for y in 0..H { for x in 0..W { let a = soft((x as f32 + 0.5) / W as f32 / 0.42) * soft((y as f32 + 0.5) / H as f32 / 0.55); let k = |c: f32| (c * a + 0.5) as u32; px[y * W + x] = k(255.0) << 24 | k(5.0) << 16 | k(6.0) << 8 | k(9.0); } }
    let made = unsafe { createTextureFromPixels(px.as_ptr(), W as i32, H as i32) }; T.store(if made >= 0 { made } else { -2 }, SeqCst); made
}
/// The rows in the corner, as at the machines and tables downstairs; returns how high they reach.
fn corner(rows: &[Row], a: f32) -> f32 {
    const EDGE: f32 = 0.976; let (mut y, mut left) = (0.952f32, EDGE);
    let laid: Vec<_> = rows.iter().map(|r| { y -= r.size * 1.42; let made: Vec<(f32, Option<CString>)> = r.bits.iter().map(|(m, s)| match m { Mark::Text(_) => { let c = CString::new(s.as_str()).unwrap_or_default(); (unsafe { getTextWidthFont(c.as_ptr(), r.size, 0) }, Some(c)) } Mark::Key(b) => (if hands::typing() { keys_wide(caps(*b), r.size, a) } else { r.size * 1.16 / a }, None), Mark::Gap(k) => (k * r.size / a, None) }).collect(); let x = EDGE - made.iter().map(|m| m.0).sum::<f32>(); left = left.min(x); (r, made, x, y) }).collect();
    crate::ask::tall(0.952 - y);
    if left < EDGE { let t = shade(); if t >= 0 { let (u, v) = ((left - 0.085).max(0.0), (y - 0.100).max(0.0)); unsafe { drawImage(t, u, v, 1.0 - u, 1.0 - v, 0.66) } } }
    for (r, made, mut x, y) in laid { for ((m, _), (w, c)) in r.bits.iter().zip(&made) { match (m, c) {
        (Mark::Text(col), Some(c)) => unsafe { let d = (r.size * 0.055).max(0.0010); for (dx, dy) in [(d, d), (-d * 0.6, d * 0.8), (d * 0.8, -d * 0.5)] { drawTextFont(c.as_ptr(), x + dx / a, y + dy, r.size, 0x05070A9E, 0, 0) } drawTextFont(c.as_ptr(), x, y, r.size, *col, 0, 0) },
        (Mark::Key(b), _) => button(*b, x, y, r.size, a), _ => {} } x += w; } }
    y
}
#[repr(C, align(16))] struct Out([f32; 4]);
fn screen(p: V) -> Option<[f32; 2]> { let (mut x, mut y) = (Out([f32::NAN; 4]), Out([f32::NAN; 4])); let w = world(p); if !yes(PROJECT, &[xy(w), f(w[2]), &mut x as *mut Out as u64, &mut y as *mut Out as u64]) { return None } let q = [x.0[0], y.0[0]]; q.iter().all(|v| (-0.2..=1.2).contains(v)).then_some(q) }
fn paint(o: &Show, a: f32) {
    let mut line = |p: V, q: V, wide: f32, c: u32| if let (Some(u), Some(v)) = (screen(p), screen(q)) { unsafe { drawLine(u[0], u[1], v[0], v[1], wide, c) } };
    for l in &o.lines { line(board::site(l.a), board::site(l.b), l.wide * 1.25, l.color); }
    for (p, r, c) in &o.rings { let q = board::ring(*p, *r); let s: Vec<Option<[f32; 2]>> = q.iter().map(|&v| screen(v)).collect(); for w in s.windows(2) { if let [Some(u), Some(v)] = w { unsafe { drawLine(u[0], u[1], v[0], v[1], 0.0020, *c) } } } }
    let top = corner(&words::rows(o), a);
    if o.power.is_some() || o.spin.is_some() {
        let y = top - 0.026; let mut right = 0.976f32;
        if let Some(t) = o.spin { let r = 0.019; let x = right - r / a; disc(x, y, r + 0.0022, a, 0x0A0D10B0); disc(x, y, r, a, 0xF4EFE2F0); disc(x + t[0] * r * 1.55 / a, y - t[1] * r * 1.55, 0.0044, a, 0xC9372EFF); right = x - (r + 0.014) / a; }
        if let Some(p) = o.power { let (w, h) = (0.120, 0.0095); let x = right - w; let c = if p > 0.88 { 0xE05A3CFF } else { 0xF3CC74FF }; unsafe { drawRect(x - 0.0014 / a, y - h * 0.5 - 0.0014, w + 0.0028 / a, h + 0.0028, 0x0A0D10C8); drawRect(x, y - h * 0.5, w, h, 0x3A3731D0); drawRect(x, y - h * 0.5, w * p, h, c); } }
    }
}
/// Controls the game must not hear while he plays: walking, crouching, cover, jumping, reloading, striking, shooting, getting into cars.
const DEAF: [u64; 17] = [0x4D8FB4C1, 0xFDA83190, 0x8FD015D8, 0xD27782E3, 0x7065027D, 0xB4E465B5, 0xDB096B85, 0xDE794E3E, 0x750C8010, 0xE30CD707, 0x06052D11, 0xD9D0E1C0, 0xB2F377E8, 0x07CE1E61, 0xF84FA74F, 0x8FFC75D6, 0xCEFD9220];
fn deaf() { if unsafe { nativeExists(HOLD_OFF) } != 0 { for c in DEAF { call(HOLD_OFF, &[0, c, 1]); } } }

// ---- bent over the cue, the way the game's own pool players are ("There's in game code for actual playing pool already.. we can use that", 24 and 28 Dec 2026)
#[repr(C)] #[derive(Clone, Copy)] struct Who(u64, u64);
const POOL: &str = "gameplay@sports@pool@proto@base"; const OVER: &str = "aim"; const EXACT: u64 = 0x53E25C7ADC65CCAE;
const fn elf(name: &[u8]) -> i32 { let mut h = 0u32; let mut i = 0; while i < name.len() { h = (h << 4).wrapping_add(name[i].to_ascii_uppercase() as u32); let g = h & 0xF000_0000; if g != 0 { h ^= g >> 24; } h &= !g; i += 1; } (h % 0xFE8F + 0x170) as i32 }
const FOREARM: i32 = elf(b"SKEL_R_FOREARM"); const UPPER_ARM: i32 = elf(b"SKEL_R_UPPERARM");
const WAIT: &str = "idle"; const RISE: &str = "aim_release"; const TIE: u64 = 0x54F86920946442C7;
/// He has gone down and both hands are on the cue after so many seconds; and he stands again.
const DOWN: f32 = 1.15; const UP: f32 = 1.35;
/// Only in a test run (LegendaryPenthouse62.txt: `carry 1`): the cue stays in the animated palm while he walks, too.
static CARRY: AtomicBool = AtomicBool::new(false);
fn pose(who: Id, name: &str, flags: u32, into: f32, from: f32) { clip::play(who, joaat(POOL), joaat(name), clip::How { flags, into, out: 0.25, from, ..clip::How::default() }) }
/// The cue as the game's own players have it: tied to the palm that its clips move, upright while he waits, on his left hand when he goes down on the shot.
struct Palm { id: Id, on: bool, tries: u32 }
impl Palm {
    fn new() -> Palm { Palm { id: Id::default(), on: false, tries: 0 } }
    fn can() -> bool { unsafe { nativeExists(TIE) != 0 && nativeExists(BONE) != 0 } }
    fn step(&mut self, man: Id, on: bool) {
        if self.id == Id::default() {
            if !on || self.tries > 20 { return } self.tries += 1; let mut e = Id::default(); if unsafe { spawnObject(crate::keys::KEYS[16], point(board::site([0.0, 0.0, 0.4])), &mut e) } == 0 || e == Id::default() { return }
            let b = raw(BONE, &[man.0, man.1, joaat("PH_R_Hand")]).map_or(-1, |r| r[0] as u32 as i32); if !(0..4000).contains(&b) { remove(e); self.tries = 99; log("LegendaryPenthouse62: no palm to hold a cue"); return }
            call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(KEEP, &[e.0, e.1, 1, 1]); call(TIE, &[e.0, e.1, man.0, man.1, b as u32 as u64, 0, 0, 0, 0, 0, 0, 0, 0, 2]); show(e, false); self.id = e; self.on = false;
        }
        // said anew in every step: whoever is hidden or shown takes along what is tied to his hand, and two cues were to be seen, or none (31 Dec 2026)
        show(self.id, on); self.on = on;
    }
    fn there(&self) -> bool { self.id != Id::default() }
}
struct Bow { who: Id, him: bool, from: Option<([f32; 2], f32)>, since: Instant, /** when the pose was asked for last */ asked: Instant }
impl Bow {
    /// I am seen only when I am down already; he goes down while one looks.
    fn down(who: Id, him: bool, from: Option<([f32; 2], f32)>) -> Bow { call(FREEZE, &[who.0, who.1, 1]); pose(who, OVER, clip::HOLD, if him { 0.30 } else { 0.02 }, if him { 0.0 } else { 0.92 }); Bow { who, him, from, since: Instant::now(), asked: Instant::now() } }
    /// Both his hands are on the cue that shoots.
    fn ready(&self) -> bool { !self.him || self.since.elapsed().as_secs_f32() >= DOWN }
    /// He stands where he has to, and his right arm goes with the cue.
    fn hold(&mut self, p: [f32; 2], face: f32, b: &crate::pool::session::Bent) {
        let t = self.since.elapsed().as_secs_f32(); let soft = |k: f32| { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }; let k = self.from.map_or(1.0, |_| soft(t / 0.55));
        let (q, a) = match self.from { Some((o, b)) if k < 1.0 => { let turn = (face - b + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; ([o[0] + (p[0] - o[0]) * k, o[1] + (p[1] - o[1]) * k], b + turn * k) } _ => (p, face) };
        let w = world(foot(q, 1.043 + b.up * k)); call(EXACT, &[self.who.0, self.who.1, xy(w), f(w[2]), 1, 1, 0, f(-1.0)]); call(FACE, &[self.who.0, self.who.1, f(board::heading(a))]);
        if self.asked.elapsed().as_millis() > 220 && !clip::playing(self.who, joaat(POOL), joaat(OVER)) { self.asked = Instant::now(); pose(self.who, OVER, clip::HOLD, if self.him && t < 1.0 { 0.10 } else { 0.03 }, if self.him { (t / 1.8).min(0.92) } else { 0.92 }); }
        let m = if self.him { soft((t - DOWN) / 0.35) } else { 1.0 }; let h = Who(self.who.0, self.who.1); if m > 0.0 { unsafe { pedBoneRotationSet(h, FOREARM, 0.0, 0.0, b.arm[0] * m); pedBoneRotationSet(h, UPPER_ARM, 0.0, b.arm[2] * m, b.arm[1] * m); } }
    }
    /// Up again, the cue in his hand.
    fn up(&self) { let h = Who(self.who.0, self.who.1); unsafe { pedBoneRotationClear(h, FOREARM); pedBoneRotationClear(h, UPPER_ARM); } pose(self.who, RISE, clip::HOLD, 0.15, 0.0); }
}
// ---- an evening at the table
struct Game { e: Evening, cam: u64, me: Id, stood: Option<([f32; 2], bool)>, him: Option<Man>, idea: Option<mpsc::Receiver<Plan>>, plan: Option<Plan>, since: Instant, even: f32, owe: f32, pick: u64, last: Show, place: Option<([f32; 2], f32, bool)>, cues: [Held; 2], bow: Option<Bow>, palms: [Palm; 2], /** since when each of us gets up from his shot */ rise: [Option<Instant>; 2], /** the pose of whoever waits is on, and when it was asked for */ waits: [bool; 2], asked: [Instant; 2] }
impl Game {
    fn new(me: Id, mode: Mode) -> Option<Game> {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64); let e = Evening::new(mode, seed, FRIEND);
        let v = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA"), xy(world(board::site([-1.6, 0.0, 1.6]))), f(board::FLOOR + 1.6), 0, 0, f(50.0), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if v == 0 || v == u32::MAX as u64 || !yes(CAM_IS, &[v]) { log("LegendaryPenthouse62: no camera to be had"); return None }
        call(CAM_SHOW, &[1, 0, 0, 1, 0, 0]); call(FREEZE, &[me.0, me.1, 1]); show(me, false);
        let him = if mode == Mode::Versus { Man::new([1.05, 1.70], -2.1) } else { None };
        Some(Game { e, cam: v, me, stood: None, him, idea: None, plan: None, since: Instant::now(), even: 1.0 / 60.0, owe: 0.0, pick: seed, last: Show::default(), place: None, cues: [Held::new(), Held::new()], bow: None, palms: [Palm::new(), Palm::new()], rise: [None; 2], waits: [false; 2], asked: [Instant::now(); 2] })
    }
    /// False: he has got up from the table.
    fn step(&mut self, hands: &mut Hands, dt: f32, things: &mut Things, ears: &mut Ears) -> bool {
        // even steps: the pictures come at uneven moments, and what rolls by the clock would stumble with them
        self.even += (dt - self.even) * 0.12; self.owe += dt - self.even; let give = self.owe * 0.10; self.owe -= give; let step = (self.even + give).clamp(0.0, 0.10);
        let o = self.e.step(&hands.read(), step); if self.e.done { return false }
        if self.e.wants_thought() && self.idea.is_none() && self.plan.is_none() { let (tx, rx) = mpsc::channel(); let (t, b, m, k, s) = self.e.think_about(); self.idea = Some(rx); std::thread::spawn(move || { let mut c = Chance(s); let _ = tx.send(choose(&t, &b, &m, Side::Him, k, &mut c)); }); }
        if let Some(r) = &self.idea { if let Ok(p) = r.try_recv() { self.plan = Some(p); self.idea = None; } }
        // he shoots when he has thought, and when he has got there
        if let Some(p) = self.plan.take() { self.e.here = self.him.is_none(); self.e.thought(p); }
        if let Some(v) = o.view { let (e, a) = (world(board::site(v.eye)), world(board::site(v.aim))); call(CAM_PUT, &[self.cam, xy(e), f(e[2]), 0]); call(CAM_AIM, &[self.cam, xy(a), f(a[2])]); call(CAM_FOV, &[self.cam, f(v.fov)]); }
        // who shoots is bent over his cue, as the game's own players are
        let ours = clip::ready(joaat(POOL)) && Palm::can(); let bent = o.bent.and_then(|b| { let him = b.side == Side::Him; let at = if him { o.him } else { o.me }?; let id = if him { self.him.as_ref()?.id } else { self.me }; (ours && id != Id::default()).then_some((b, id, him, at)) });
        if self.bow.as_ref().is_some_and(|b| bent.as_ref().is_none_or(|n| n.1 != b.who)) { if let Some(b) = self.bow.take() { b.up(); self.rise[b.him as usize] = Some(Instant::now()); } }
        if let Some((b, id, him, at)) = &bent {
            let i = *him as usize; self.waits[i] = false; self.rise[i] = None;
            if self.bow.is_none() { let from = if *him { self.him.as_ref().and_then(|h| h.here().map(|p| (p, h.face))) } else { None }; self.bow = Some(Bow::down(*id, *him, from)); }
            if let Some(w) = &mut self.bow { w.hold(at.0, at.1, b); } if *him { if let Some(h) = &mut self.him { h.at = at.0; h.goal = at.0; h.face = at.1; h.way.clear(); h.turned = true; if !h.shown { show(h.id, true); h.shown = true; } } } else { if !self.stood.is_some_and(|s| s.1) { show(self.me, true); } self.stood = Some((at.0, true)); }
        }
        for i in 0..2 { if self.rise[i].is_some_and(|t| t.elapsed().as_secs_f32() > UP) { self.rise[i] = None; if i == 1 { if let Some(h) = &mut self.him { call(FREEZE, &[h.id.0, h.id.1, 0]); h.since = Instant::now(); } } } }
        let ready = self.bow.as_ref().is_none_or(|b| b.ready()); things.lay(&self.e.t, &self.e.b, o.cue.as_ref().filter(|_| ready));
        let mine_bent = bent.as_ref().is_some_and(|b| !b.2); let his_bent = bent.as_ref().is_some_and(|b| b.2);
        if let (Some((p, face, seen)), false) = (o.me, mine_bent) {
            // he is put somewhere else only while nobody looks; what the eye follows stays where it is
            let mine = self.e.mode == Mode::Alone || self.e.m.turn == Side::Me; let old = self.stood;
            let shown = old.is_some_and(|s| s.1); let far = old.is_none_or(|(q, _)| (q[0] - p[0]).hypot(q[1] - p[1]) > 0.05);
            // when the other man needs my place I step aside, once
            let clash = !mine && self.him.as_ref().is_some_and(|h| old.is_some_and(|(q, _)| (h.goal[0] - q[0]).hypot(h.goal[1] - q[1]) < 0.75)); let p = if clash { [p[0], if p[1] > 0.0 { 2.15 } else { -2.15 }] } else { p };
            if mine && seen && !shown || clash || o.cut && self.rise[0].is_none() || old.is_none() || mine && !seen && far && self.since.elapsed().as_millis() > 300 { self.since = Instant::now(); let w = world(foot(p, 0.02)); call(PUT_PED, &[self.me.0, self.me.1, xy(w), f(w[2]), 0, 0, 0, 0, f(-1.0)]); call(FACE, &[self.me.0, self.me.1, f(board::heading(face))]); self.stood = Some((p, shown)); if self.rise[0].is_none() { self.waits[0] = false; } }
            let want = if mine { seen } else { true }; if want != shown || old.is_none() { show(self.me, want); let q = self.stood.map_or(p, |s| s.0); self.stood = Some((q, want)); }
        }
        self.place = o.him.or(self.place); let there = self.stood.map(|s| s.0); if let (Some(h), Some(w)) = (&mut self.him, self.place) { if !his_bent && self.rise[1].is_none() { let walked = h.way.len(); h.step(w, there); if !h.way.is_empty() && walked == 0 { self.waits[1] = false; } } self.e.here = h.arrived() && h.turned && self.rise[1].is_none() && matches!(self.e.phase, Phase::Think(_)) && o.him.is_some(); }
        // whoever is seen and does not shoot has his cue in his hand: standing he waits as the game's players do, the cue upright in his palm
        let mine = self.e.mode == Mode::Alone || self.e.m.turn == Side::Me; let shown = self.stood.is_some_and(|s| s.1);
        let stands = self.him.as_ref().is_some_and(|h| h.shown && h.way.is_empty() && h.turned && h.since.elapsed().as_millis() > 1450); let him = self.him.as_ref().map(|h| h.id).unwrap_or_default();
        let runs = |who: Id| who != Id::default() && [WAIT, OVER, RISE].iter().any(|c| clip::playing(who, joaat(POOL), joaat(c)));
        for (i, who, wants) in [(0usize, self.me, shown && !mine_bent), (1, him, stands && !his_bent)] {
            if !(ours && wants && self.rise[i].is_none()) { if self.rise[i].is_none() { self.waits[i] = false; } continue }
            if !self.waits[i] || self.asked[i].elapsed().as_millis() > 500 && !clip::playing(who, joaat(POOL), joaat(WAIT)) { pose(who, WAIT, clip::LOOP, 0.30, 0.0); self.waits[i] = true; self.asked[i] = Instant::now(); }
        }
        let long = bent.as_ref().zip(o.cue).filter(|_| ready).map(|(b, c)| (b.2, c, b.0.far + 0.26 - 1.4984)).filter(|l| l.2 > 0.02);
        let palm = [ours && shown && !mine_bent && runs(self.me), ours && self.him.as_ref().is_some_and(|h| h.shown) && (if his_bent { !ready } else { true }) && (runs(him) || CARRY.load(Acquire))];
        self.palms[0].step(self.me, palm[0]); if him != Id::default() { self.palms[1].step(him, palm[1]); } let palm = [palm[0] && self.palms[0].there(), palm[1] && self.palms[1].there()];
        if let Some((false, c, by)) = long { self.cues[0].behind(&c, by); } else { self.cues[0].step(self.me, shown && !palm[0] && !mine_bent && !(mine && o.cue.is_some()), dt); }
        if let Some((true, c, by)) = long { self.cues[1].behind(&c, by); } else if let Some(h) = &self.him { self.cues[1].step(h.id, h.shown && !palm[1] && !his_bent && (mine || o.cue.is_none()), dt); }
        for (n, at) in &o.noise { self.pick = self.pick.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); if let Some((file, loud, range)) = words::sound(*n, self.pick >> 33) { ears.play(&file, board::site(*at), range, loud); } }
        self.last = o; true
    }
    fn end(&mut self) {
        if let Some(b) = self.bow.take() { b.up(); } if self.waits[0] || self.rise[0].is_some() || clip::playing(self.me, joaat(POOL), joaat(RISE)) { call(CLEAR, &[self.me.0, self.me.1, 1, 0]); } for p in &self.palms { remove(p.id); }
        if yes(CAM_IS, &[self.cam]) { call(CAM_SHOW, &[0, 0, 0, 1, 0, 0]); call(CAM_END, &[self.cam, 0]); }
        call(FREEZE, &[self.me.0, self.me.1, 0]); show(self.me, true); if let Some(h) = self.him.take() { remove(h.id); remove(h.post); } for c in &self.cues { remove(c.id); }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)] enum What { Shower, Versus, Alone, Song, Silence, Glow, Bath, Enough, /** what he washes next */ Wash }
/// Into the shower (1), out of it (0), or he stands before it (2): the casino plugin changes his clothes.
fn wash(n: u8) { unsafe { eventEmit(c"legendary.wash".as_ptr(), [c"{\"on\":0}", c"{\"on\":1}", c"{\"on\":2}"][n as usize].as_ptr()); } }
fn tell(s: &str) { if let Ok(c) = CString::new(s) { unsafe { eventEmit(c"legendary.music".as_ptr(), c.as_ptr()); } } }
struct Prompts { have: Vec<(What, bool, i32)>, said: Vec<String> }
impl Prompts {
    /// Shows these and no others; what was pressed comes back.
    fn step(&mut self, want: &[(What, bool, String)]) -> Option<What> {
        let mut hit = None; for (w, _, id) in &self.have { if unsafe { hudPromptPressed(*id) } != 0 { hit = Some(*w); } }
        if self.have.len() != want.len() || self.have.iter().zip(want).any(|(h, w)| h.0 != w.0 || h.1 != w.1) || self.said.iter().zip(want).any(|(h, w)| *h != w.2) {
            self.clear(); self.said = want.iter().map(|w| w.2.clone()).collect(); for (w, on, s) in want { let c = CString::new(s.as_str()).unwrap_or_default(); let other = match w { What::Alone | What::Silence | What::Glow => "INPUT_CONTEXT_Y", What::Shower => "INPUT_CONTEXT_X", What::Enough => "INPUT_CONTEXT_B", _ => "" }; let id = unsafe { if other.is_empty() { hudPrompt(c.as_ptr()) } else { hudPromptFor(c.as_ptr(), joaat(other) as u32) } }; self.have.push((*w, *on, id)); }
        }
        hit
    }
    fn clear(&mut self) { for (_, _, id) in self.have.drain(..) { if id > 0 { unsafe { hudPromptDelete(id); } } } }
}
mod clip { include!("clip.rs"); }
/// The game's own recordings of people under the showers on its beaches: only when the others do not come.
const RINSE: &str = "ambient@scenarios@prop@beachshower@wash@male_a@average@base"; const RINSE_A: &str = "ambient@scenarios@prop@beachshower@wash@male_a@average@idles@idle_lo"; const RINSE_B: &str = "ambient@scenarios@prop@beachshower@wash@male_a@average@idles@idle_med";
const ROUND: [(&str, &str); 8] = [(RINSE, "base"), (RINSE_A, "idle_a"), (RINSE_B, "idle_d"), (RINSE, "base"), (RINSE_A, "idle_b"), (RINSE_B, "idle_e"), (RINSE_A, "idle_c"), (RINSE_B, "idle_f")];
const MALE: u64 = 0x8B7745B99260A055;
/// He washes (what, and in which order: bath.rs): whose clips, which of them is on, since when, and whether it has been begun.
#[derive(Clone, Copy)] struct Rinse { whose: usize, wash: Wash, n: usize, since: Instant, on: bool }
impl Rinse {
    fn new(e: Id) -> Rinse { let w = Rinse::whose(e); Rinse { whose: w, wash: Wash::new(w), n: 0, since: Instant::now(), on: false } }
    fn whose(e: Id) -> usize { (e != Id::default() && unsafe { nativeExists(MALE) } != 0 && !yes(MALE, &[e.0, e.1])) as usize }
    fn fetch(e: Id) { clip::ready(FOLDER[Rinse::whose(e)]); }
    /// Under the rain panel, his face to the room.
    fn stand(e: Id) { let w = world(UNDER); call(CLEAR, &[e.0, e.1, 1, 0]); call(PUT_PED, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, 0, f(-1.0)]); call(FACE, &[e.0, e.1, f(-0.349_065_9)]); }
    /// He says what he washes next.
    fn choose(&mut self) { self.wash.choose(); self.on = false; self.since = Instant::now(); }
    fn now(&self) -> (u64, u64) { if self.whose < 2 { (FOLDER[self.whose], self.wash.clip()) } else { (joaat(ROUND[self.n].0), joaat(ROUND[self.n].1)) } }
    fn is(&self, e: Id) -> bool { let (d, c) = self.now(); self.on && clip::playing(e, d, c) }
    /// One picture later: the next one as soon as this one has come to its end. The hands go on without a stop.
    fn step(&mut self, e: Id) {
        let (d, c) = self.now(); let t = self.since.elapsed().as_secs_f32();
        if !self.on { if clip::ready(d) { clip::play(e, d, c, clip::How { flags: 0, into: if self.n == 0 && self.whose > 1 { 0.35 } else { 0.26 }, out: 0.30, ..clip::How::default() }); self.on = true; self.since = Instant::now(); } else if self.whose < 2 && t > 4.0 { *self = Rinse { whose: 2, wash: self.wash, n: 0, since: Instant::now(), on: false }; log("LegendaryPenthouse62: the clips of the bathrooms did not come"); } return }
        let at = clip::at(e, d, c); let over = t > 0.25 && !clip::playing(e, d, c) || t > 0.20 && at > 0.94 || self.whose < 2 && t > self.wash.most();
        if over { if self.whose < 2 { self.wash.over(); } else { self.n = (self.n + 1) % ROUND.len(); } self.on = false; self.since = Instant::now(); }
    }
}
/// Wet skin and hair, from the feet up to above his head.
fn wet(e: Id, k: f32) { for (n, a) in [(WET_ON, None), (WET_TO, Some(2.0 * k)), (WET_BY, Some(k))] { if unsafe { nativeExists(n) } != 0 { match a { None => call(n, &[e.0, e.1]), Some(v) => call(n, &[e.0, e.1, f(v)]) } } } }
fn me() -> Option<(Id, V, bool)> { let r = raw(PLAYER, &[])?; let e = Id(r[0], r[1]); if e == Id::default() { return None } let p = feet(e)?; Some((e, p, !yes(IN_CAR, &[e.0, e.1, 0, 0, 0]) && !yes(DEAD, &[e.0, e.1]))) }
/// A test followed through the window's picture while another program lies over it (LegendaryWatch.txt in the mods folder begins with "on").
fn watched() -> bool {
    static BEGAN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new(); static ASKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); static ON: AtomicBool = AtomicBool::new(false);
    let now = BEGAN.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1; let was = ASKED.load(Relaxed);
    if was == 0 || now - was >= 2000 { ASKED.store(now, Relaxed); let on = std::env::current_exe().ok().and_then(|p| std::fs::read_to_string(p.parent()?.join("mods").join("LegendaryWatch.txt")).ok()).is_some_and(|s| s.trim_start().starts_with("on")); ON.store(on, Relaxed); }
    ON.load(Relaxed)
}
extern "C" fn unload() { STOP.store(true, Release); }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); }
    let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != GAME_BUILD || !missing.is_empty() { log(&format!("LegendaryPenthouse62 inactive: another game build, or calls are missing {missing:X?}")); return }
    log(&format!("LegendaryPenthouse62 ready (ViceHook {:06X}): shower, fire, spa, pool table, music", unsafe { getHookVersion() }));
    let mut x = Fixtures::default(); let mut fx = Fx::new(); let mut ears = Ears::new(); let mut things = Things::new(); let mut neon = Neon::new(); let tuning = std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join(r"mods\LegendaryPenthouse62.txt"))).unwrap_or_default(); let mut tune = Tuning::default(); let mut tuned = Instant::now() - std::time::Duration::from_secs(9); let mut prompts = Prompts { have: vec![], said: vec![] }; let mut hands = Hands { mouse: None }; let mut game: Option<Game> = None;
    let table = Table::new(crate::pool::place::MEASURE); let mut laid = rack(&table, &mut Chance(41)); let mut last = Instant::now(); let mut dark: Option<(Instant, Option<Mode>)> = None; let mut light: Option<Instant> = None; let mut away = 0.0f32; let mut rest = Instant::now();
    let mut bath = Bath::default(); let mut bare = false; let mut blink: Option<Instant> = None; let mut enough = false; let mut rinse = Rinse::new(Id::default()); let mut soon = Instant::now();
    let mut radio = Radio::default(); tell(&radio.word()); let mut bar = (Instant::now(), 6.0f32, 77u64);
    loop {
        let near = x.level.iter().any(|&l| l > 0.0) || game.is_some() || dark.is_some() || bath.on();
        unsafe { scriptWait(if near { 0 } else { 200 }); }
        let dt = last.elapsed().as_secs_f32().min(0.5); last = Instant::now(); let who = me();
        // up here, or on his way in the lift: it all runs when the doors open
        let soon_ = crate::bound::bound().map(|b| site([b[0], b[1], b[2] - 1.03])); let up = soon_.or(who.as_ref().map(|w| w.1)).is_some_and(up_here);
        if STOP.load(Acquire) { if let Some(mut g) = game.take() { g.end(); } if bath.on() { if let Some((e, ..)) = who { call(CLEAR, &[e.0, e.1, 0, 0]); } } prompts.clear(); fx.clear(); ears.quiet(); things.clear(); neon.clear(); return }
        let view = (unsafe { gameInView() } != 0 || watched());
        x.step(soon_.or(who.map(|w| w.1)), dt.min(0.1)); fx.step(&x); ears.hums(&x);
        if up && tuned.elapsed().as_millis() > 1500 { tuned = Instant::now(); let told = std::fs::read_to_string(&tuning).unwrap_or_default(); tune = Tuning::read(&told); fx.tune(tune); CARRY.store(told.lines().any(|l| l.trim() == "carry 1"), Release); }
        if up { neon.step(&tune); } else if away > 4.0 && neon.id[0] != Id::default() { neon.clear(); }
        if up { away = 0.0; if game.is_none() { things.bring(&table, &laid); } } else { away += dt; if away > 4.0 && things.id[0] != Id::default() { things.clear(); laid = rack(&table, &mut Chance(rest.elapsed().as_nanos() as u64)); } }
        let aspect = raw(ASPECT, &[]).map(|r| f32::from_bits(r[0] as u32)).filter(|a| (1.1..4.0).contains(a)).unwrap_or(16.0 / 9.0);
        // the man behind the bar is at work: a glass, some ice, a drink poured
        if up && view && bar.0.elapsed().as_secs_f32() > bar.1 { bar.2 = bar.2.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let k = bar.2 >> 33; bar = (Instant::now(), 9.0 + (k % 1400) as f32 / 100.0, bar.2);
            ears.play(["home/glass_1", "home/ice_1", "home/glass_2", "home/pour_1", "home/ice_2", "home/glass_3", "home/pour_2"][(k / 1400 % 7) as usize], [-64.90, 98.30, fixtures::FLOOR + 1.1], 9.0, 0.34); }
        // dressed again in a short dark moment
        if let Some(b) = blink { let t = b.elapsed().as_secs_f32(); let k = if t < 0.22 { t / 0.22 } else if t < 0.55 { 1.0 } else { (1.0 - (t - 0.55) / 0.35).max(0.0) }; if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k * 255.0) as u32) } } if t > 0.24 && bare { bare = false; wash(0); } if t > 0.9 { blink = None; } }
        // under the shower
        if bath.on() {
            match who {
                Some((e, p, true)) if up => {
                    if bath.step == Step::Washing { rinse.step(e); }
                    match bath.tick(if view { dt.min(0.1) } else { 0.0 }, rinse.is(e), std::mem::take(&mut enough) || bath.step == Step::Washing && !at_shower(p)) {
                        Do::Enter => { Rinse::stand(e); rinse = Rinse::new(e); if !x.shower { x.shower = true; ears.play("home/shower_on", [-64.9, 108.8, fixtures::FLOOR + 1.6], 11.0, 0.8); } log("LegendaryPenthouse62 he is under the shower"); wash(1); bare = true; }
                        Do::Again => { log("LegendaryPenthouse62 asked once more to wash"); rinse.on = false; }
                        Do::Leave => { log(&format!("LegendaryPenthouse62 he has had enough, washing {}", rinse.is(e))); call(CLEAR, &[e.0, e.1, 0, 0]); }
                        Do::Done => { x.shower = false; ears.play("home/shower_off", [-64.9, 108.8, fixtures::FLOOR + 1.6], 11.0, 0.8); rest = Instant::now(); blink = Some(Instant::now()); }
                        Do::Nothing => {}
                    }
                    if bath.wet > 0.0 { wet(e, bath.wet); } if bath.holds() { deaf(); }
                    let k = bath.dark(); if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k * 255.0) as u32) } }
                }
                _ => { bath = Bath::default(); x.shower = false; if bare { bare = false; wash(0); } }
            }
        }
        // at the table
        if let Some(g) = &mut game {
            unsafe { blockGameInput(1 | 2 | 8); } deaf();
            let gone = !up || who.is_none_or(|w| !w.2 || w.0 != g.me || (w.1[0] - board::AT[0]).hypot(w.1[1] - board::AT[1]) > 8.0); /* or he is somewhere else in the flat */ let on = !gone && if view && dark.is_none() { g.step(&mut hands, dt, &mut things, &mut ears) } else { true };
            if gone { g.end(); laid = g.e.b.clone(); game = None; dark = None; light = None; rest = Instant::now(); continue }
            if view { paint(&g.last, aspect); }
            if !on && dark.is_none() { dark = Some((Instant::now(), None)); }
        } else {
            let mut want: Vec<(What, bool, String)> = vec![];
            if let (Some((_, p, true)), true, true, true) = (who, view, dark.is_none(), rest.elapsed().as_millis() > 700) {
                if bath.on() { if bath.step == Step::Washing { if rinse.whose < 2 { want.push((What::Wash, true, rinse.wash.next().into())); } want.push((What::Enough, true, "Step out".into())); want.push((What::Glow, true, format!("Light   ({})", COLOURS[neon.colour].0))); } } else if at_shower(p) { if let Some((e, ..)) = who { Rinse::fetch(e); } if soon.elapsed().as_secs() >= 3 { soon = Instant::now(); wash(2); } want.push((What::Bath, false, "Take a shower".into())); want.push((What::Shower, x.shower, x.words().into())); want.push((What::Glow, x.shower, format!("Light   ({})", COLOURS[neon.colour].0))); } else if at_music(p) { let (s, on) = radio.asks(); want.push((What::Song, on, s)); if on { want.push((What::Silence, on, "Music off".into())); } } else if things.all() && board::asked(p) { want.push((What::Versus, false, "Play pool against the house pro".into())); want.push((What::Alone, false, "Play pool alone".into())); }
            }
            match prompts.step(&want) {
                Some(What::Shower) => { x.shower = !x.shower; ears.play(if x.shower { "home/shower_on" } else { "home/shower_off" }, [-64.9, 108.8, fixtures::FLOOR + 1.6], 11.0, 0.8); }
                Some(What::Bath) => { bath.begin(); enough = false; }
                Some(What::Enough) => enough = true,
                Some(What::Wash) => { rinse.choose(); log(&format!("LegendaryPenthouse62 he washes: {:X}", rinse.wash.clip())); }
                Some(What::Song) => { if radio.on.is_none() { ears.play("home/screen_on", [-59.55, 89.4, fixtures::FLOOR + 1.6], 9.0, 0.5); } tell(&radio.next()); }
                Some(What::Silence) => tell(&radio.off()),
                Some(What::Glow) => { neon.next(); ears.play("home/screen_on", [-64.9, 108.0, fixtures::FLOOR + 1.6], 7.0, 0.25); }
                Some(w) => { prompts.clear(); dark = Some((Instant::now(), Some(if w == What::Alone { Mode::Alone } else { Mode::Versus }))); }
                None => {}
            }
            if !want.is_empty() && unsafe { nativeExists(HOLD_OFF) } != 0 { for c in [0xDB096B85u64, 0xDE794E3E, 0xD9D0E1C0] { call(HOLD_OFF, &[0, c, 1]); } }
        }
        // a short dark moment before and after, while the camera and the people change places
        if let Some((t, to)) = dark {
            let k = t.elapsed().as_secs_f32() / 0.22; unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k.clamp(0.004, 1.0) * 255.0) as u32) }
            if k >= 1.15 {
                dark = None; light = Some(Instant::now());
                match to {
                    Some(m) => { if let Some((e, ..)) = who { game = Game::new(e, m); hands.mouse = None; if let Some(g) = &mut game { g.since = Instant::now(); log(if m == Mode::Alone { "LegendaryPenthouse62 he plays alone" } else { "LegendaryPenthouse62 he plays the house pro" }); } } light = Some(Instant::now()); last = Instant::now(); }
                    None => { if let Some(mut g) = game.take() { g.end(); laid = rack(&table, &mut Chance(g.pick)); things.lay(&table, &laid, Some(&LYING)); } rest = Instant::now(); }
                }
            }
        }
        if let Some(t) = light { let k = t.elapsed().as_secs_f32(); let a = 1.0 - ((k - 0.10) / 0.40).clamp(0.0, 1.0); if a <= 0.0 { light = None; } else { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (a * 255.0) as u32) } } }
    }
}
#[no_mangle]
pub extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
    unsafe { match reason { 1 => { MODULE = module; scriptRegister(module, entry); keyboardHandlerRegister(key) } 0 => { keyboardHandlerUnregister(key); scriptUnregister(module) } _ => {} } } 1
}

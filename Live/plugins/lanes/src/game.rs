//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
use crate::{hud_rows::*, pins::{self, Heard, Shot, Throw}, plan::*, room, score::{split, Call, Card}, swing};
use std::{ffi::{c_char, c_void, CStr, CString}, sync::{atomic::{AtomicBool, AtomicU32, Ordering, Ordering::*}, Mutex}, time::{Duration, Instant}};
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
impl Id { pub fn valid(&self) -> bool { *self != Id::default() } }
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[repr(C)] #[derive(Clone, Copy, Default)] struct PadState { buttons: u16, left: u8, right: u8, sticks: [i16; 4] }
#[repr(C)] #[derive(Clone, Copy)] struct Who(u64, u64);
type HeardWord = extern "C" fn(*const c_char, *const c_char, *mut c_void); type Typed = extern "C" fn(u32, u16, u8, i32, i32, i32, i32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;   
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn drawPoly(p: *const f32, n: i32, c: u32); fn drawTextFont(s: *const c_char, x: f32, y: f32, size: f32, c: u32, align: i32, font: i32); fn getTextWidthFont(s: *const c_char, size: f32, font: i32) -> f32;
    fn createTextureFromPixels(px: *const u32, w: i32, h: i32) -> i32; fn drawImage(t: i32, x: f32, y: f32, w: f32, h: f32, o: f32); fn getPadState(out: *mut PadState) -> i32; fn blockGameInput(what: u32); fn keyboardHandlerRegister(h: Typed); fn keyboardHandlerUnregister(h: Typed);
    fn audioPlayAt(path: *const u16, at: Xyz, range: f32, volume: f32, again: i32) -> i32; fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32;
    fn eventEmit(name: *const c_char, json: *const c_char) -> i32; fn eventSubscribe(m: *mut c_void, name: *const c_char, h: HeardWord, ctx: *mut c_void) -> i32; fn eventUnsubscribe(id: i32) -> i32;
    fn outfitSave(p: Who) -> u32; fn outfitApply(p: Who, look: u32) -> i32; fn outfitRelease(look: u32);
}
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106; const ANY: u64 = 0x7F07AEBCA854B5CF;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE; const HOLD_OFF: u64 = 0xF863094301664992; const CLEAR: u64 = 0xE9500D321E10C3ED;
const TIE: u64 = 0x54F86920946442C7;
const CAM: u64 = 0xD81D29F467466460; const CAM_AIM: u64 = 0xE3C5BF3D6B74C6CB; const CAM_SHOW: u64 = 0x1B6BD1B0CCD7EE98; const CAM_END: u64 = 0x2802AEBAB1981F49; const CAM_IS: u64 = 0x89B028FBEAC52BA8; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const CAM_PUT: u64 = 0x611B6219061182BE; const CAM_FOV: u64 = 0x77262BD6D89991A6;
const LIGHT: u64 = 0xF206D80B2D261FB3; const MINUTE: u64 = 0x47DC2440B1E9DDCE;
const NEEDED: [u64; 39] = [PLAYER, POSITION, IN_CAR, DEAD, HOUR, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, ANY, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, HOLD_OFF, CLEAR, TIE, CAM, CAM_AIM, CAM_SHOW, CAM_END, CAM_IS, ASPECT, CAM_PUT, CAM_FOV, LIGHT, MINUTE];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryLanes96 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn joaat(s: &str) -> u64 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) as u64 }
fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn erase(e: &mut Id, person: bool) { if *e != Id::default() { let mut c = *e; call(if person { DELETE_PED } else { DELETE }, &[&mut c as *mut Id as u64]); } *e = Id::default(); }
fn ago(ms: u64) -> Instant { Instant::now().checked_sub(Duration::from_millis(ms)).unwrap_or_else(Instant::now) }
fn mods() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))).unwrap_or_default() }
/// A test run of mine: only then the settings may give orders (LegendaryWatch.txt begins with "on").
fn watched() -> bool { std::fs::read_to_string(mods().join("LegendaryWatch.txt")).is_ok_and(|s| s.trim_start().starts_with("on")) }
#[path = "hud.rs"] mod hud;
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let mut p = mods().join("Standing41D").join("sounds").join("lanes"); for q in name.split('/') { p.push(q); } p.set_extension("wav"); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
/// A noise that goes on, louder or softer.
struct Hum { name: &'static str, at: V, range: f32, full: f32, id: i32, gain: f32, sent: f32 }
impl Hum { fn new(name: &'static str, at: V, range: f32, full: f32) -> Hum { Hum { name, at, range, full, id: 0, gain: 0.0, sent: -1.0 } }
    fn step(&mut self, want: f32, dt: f32) { let want = want * self.full; self.gain += (want - self.gain).clamp(-dt * 0.8, dt * 0.8); if self.gain > 0.005 && self.id <= 0 { self.id = noise(self.name, self.at, self.range, self.gain.max(0.01), true); self.sent = self.gain; } else if self.id > 0 { if self.gain <= 0.004 && want <= 0.0 { self.end(); } else if (self.gain - self.sent).abs() > 0.012 { self.sent = self.gain; unsafe { audioVolume(self.id, self.gain); } } } }
    fn end(&mut self) { if self.id > 0 { unsafe { audioStop(self.id); } } self.id = 0; self.gain = 0.0; self.sent = -1.0; } }
// ---- buttons
static KEYS: AtomicU32 = AtomicU32::new(0);
extern "C" fn typed(code: u32, _: u16, _: u8, _: i32, _: i32, _: i32, up: i32) { crate::hands::press(&KEYS, code, up); }
struct Buttons { was: u32, since: Instant, again: Instant, stick: [f32; 2], /** the left stick, sideways */ left: f32 }
impl Buttons { fn new() -> Buttons { KEYS.store(0, Release); Buttons { was: 0xFFFF, since: Instant::now(), again: Instant::now(), stick: [0.0; 2], left: 0.0 } }
    fn read(&mut self) -> Option<Key> { let mut s = PadState::default(); unsafe { getPadState(&mut s); } let a = |v: i16| { let v = v as f32 / 32767.0; if v.abs() < 0.18 { 0.0 } else { (v - 0.18 * v.signum()) / 0.82 } }; self.stick = [a(s.sticks[2]), a(s.sticks[3])];
        let keys = KEYS.load(Acquire); let now = (s.buttons as u32 | keys) & 0x7300; for (b, k, v) in [(0x10000, 0, -1.0), (0x20000, 0, 1.0)] { if keys & b != 0 { self.left = v; let _ = k; } } if keys & 0x30000 == 0 { self.left = a(s.sticks[0]); if s.buttons & 4 != 0 { self.left = -0.6; } if s.buttons & 8 != 0 { self.left = 0.6; } } { use crate::hands::{LEFT, RIGHT, SEE_LEFT, SEE_RIGHT}; if keys & (LEFT | SEE_LEFT) != 0 { self.stick[0] = -0.7; } if keys & (RIGHT | SEE_RIGHT) != 0 { self.stick[0] = 0.7; } } let new = now & !self.was; if now != self.was { self.since = Instant::now(); self.again = Instant::now(); } self.was = now;
        let k = if new != 0 { new } else if now & 0x300 != 0 && self.since.elapsed().as_millis() > 430 && self.again.elapsed().as_millis() > 150 { self.again = Instant::now(); now & 0x300 } else { 0 };
        [(0x100, Key::SpinLeft), (0x200, Key::SpinRight), (0x1000, Key::Yes), (0x2000, Key::Back), (0x4000, Key::Ball)].iter().find(|q| k & q.0 != 0).map(|q| q.1) } }
const DEAF: [u64; 17] = [0x4D8FB4C1, 0xFDA83190, 0x8FD015D8, 0xD27782E3, 0x7065027D, 0xB4E465B5, 0xDB096B85, 0xDE794E3E, 0x750C8010, 0xE30CD707, 0x06052D11, 0xD9D0E1C0, 0xB2F377E8, 0x07CE1E61, 0xF84FA74F, 0x8FFC75D6, 0xCEFD9220];
fn deaf() { unsafe { blockGameInput(1 | 2 | 8); if nativeExists(HOLD_OFF) != 0 { for c in DEAF { call(HOLD_OFF, &[0, c, 1]); } } } }
// ---- things
struct Piece { key: u64, at: V, turn: f32, far: u32, id: Id, since: Instant, shown: bool, want: bool, bad: u8 }
impl Piece {
    fn turned(key: u64, at: V, turn: f32, far: u32, want: bool) -> Piece { Piece { key, at, turn, far, id: Id::default(), since: ago(1000), shown: want, want, bad: 0 } }
    fn keep(&mut self) -> bool {
        if self.bad > 4 || self.since.elapsed().as_millis() < 90 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } else if !self.shown { call(DISPLAY, &[self.id.0, self.id.1, 0]); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(self.at); let mut e = Id::default(); self.since = Instant::now(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(self.turn)]); call(FAR, &[e.0, e.1, self.far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); call(DISPLAY, &[e.0, e.1, self.want as u64]); self.id = e; self.shown = self.want; true
    }
    fn show(&mut self, on: bool) { self.want = on; if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn put(&self, at: V) { if self.id != Id::default() { let w = world(at); call(SET_POS, &[self.id.0, self.id.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); } }
    fn standing(&self) -> bool { self.id != Id::default() }
    fn end(&mut self) { erase(&mut self.id, false); self.bad = 0; self.since = ago(1000); }
}
// ---- the camera
#[derive(Clone, Copy, PartialEq, Debug)] struct View { eye: V, aim: V, fov: f32 }
fn camera(cam: &mut u64, v: View) { let (e, a) = (world(v.eye), world(v.aim)); if *cam == 0 { let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(v.fov), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return } *cam = c; call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 0, 0, 1, 0, 0]); return } call(CAM_PUT, &[*cam, xy(e), f(e[2])]); call(CAM_AIM, &[*cam, xy(a), f(a[2])]); call(CAM_FOV, &[*cam, f(v.fov)]); }
fn cam_off(cam: &mut u64, ms: u64) { if *cam != 0 && yes(CAM_IS, &[*cam]) { call(CAM_SHOW, &[0, (ms > 0) as u64, ms, 1, 0, 0]); call(CAM_END, &[*cam, 0]); } *cam = 0; }
// ---- the small prompts
struct Prompts { have: Vec<(u8, String, i32)> }
impl Prompts {
    /// Shows these and no others (1 the button to do, 2 the button to stop); what was pressed comes back.
    fn step(&mut self, want: &[(u8, String)]) -> u8 {
        let hit = self.have.iter().filter(|h| h.2 > 0 && unsafe { hudPromptPressed(h.2) } != 0).map(|h| h.0).next().unwrap_or(0);
        if self.have.len() != want.len() || self.have.iter().zip(want).any(|(h, w)| h.0 != w.0 || h.1 != w.1) { self.clear(); for (k, t) in want { let c = CString::new(t.as_str()).unwrap_or_default(); let _ = k; let id = unsafe { hudPrompt(c.as_ptr()) }; self.have.push((*k, t.clone(), id)); } }
        hit
    }
    fn clear(&mut self) { for h in self.have.drain(..) { if h.2 > 0 { unsafe { hudPromptDelete(h.2); } } } }
}
// ---- steps where the game has no walking net
fn have(key: u64) -> bool { if yes(LOADED, &[key]) { return true } call(REQUEST, &[key, 0]); false }
include!("../../common/walk.rs");
#[path = "../../spa/src/clip.rs"] mod clip;
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" { fn pedBoneRotationSet(p: Who, tag: i32, x: f32, y: f32, z: f32) -> i32; fn pedBoneRotationClear(p: Who, tag: i32); fn worldGetAll(kind: i32, out: *mut Id, cap: i32) -> i32; }
const TILT: u64 = 0x0121BBE16337CEB2; const BONE_PLACE: u64 = 0xCB97E35A7D305AF1; const TURN_OF: u64 = 0x8D09B8C0C54C5889; const NUMBER: u64 = 0x3893EDB145357016; const ON_SCREEN: u64 = 0x3374F13934AF2850;
const GENERATORS: u64 = 0x62AF3F33444ECB04;
fn point(r: [u64; 2]) -> Option<V> { let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
/// The number under which the turning of a joint is asked for.
const fn elf(name: &[u8]) -> i32 { let mut h = 0u32; let mut i = 0; while i < name.len() { h = (h << 4).wrapping_add(name[i].to_ascii_uppercase() as u32); let g = h & 0xF000_0000; if g != 0 { h ^= g >> 24; } h &= !g; i += 1; } (h % 0xFE8F + 0x170) as i32 }
/// Turned freely: a turn worked out in lane metres, put on a thing that stood upright with this heading.
fn tilt(e: Id, q: pins::Q, rest: f32) {
    // the site's own directions in the world: x, d, up; they form a left-handed set, so a turn goes through as B R B'
    let b = [[C, -S, 0.0f32], [-S, -C, 0.0], [0.0, 0.0, 1.0]]; let r: [V; 3] = std::array::from_fn(|i| { let mut e = [0.0; 3]; e[i] = 1.0; pins::carry(q, e) }); let to = |v: V| -> V { std::array::from_fn(|k| b[0][k] * v[0] + b[1][k] * v[1] + b[2][k] * v[2]) }; let back = |v: V| -> V { std::array::from_fn(|i| pins::dot(b[i], v)) };
    let turned = |v: V| { let l = back(v); to(std::array::from_fn(|k| r[0][k] * l[0] + r[1][k] * l[1] + r[2][k] * l[2])) }; let (s, c) = rest.sin_cos(); let m = [turned([c, s, 0.0]), turned([-s, c, 0.0]), turned([0.0, 0.0, 1.0])];
    let pitch = m[1][2].clamp(-1.0, 1.0).asin(); let roll = (-m[0][2]).atan2(m[2][2]); let yaw = (-m[1][0]).atan2(m[1][1]); call(TILT, &[e.0, e.1, f(pitch) | f(roll) << 32, f(yaw), 2, 1]);
}
fn set_at(e: Id, at: V) { let w = world(at); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); }
fn hang(key: u64, at: V, far: u32) -> Id { if !have(key) { return Id::default() } let w = world(at); let mut e = Id::default(); if unsafe { spawnObject(key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { return Id::default() } call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(FAR, &[e.0, e.1, far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); e }
// ---- somebody who throws
const POSE: (&str, &str) = ("gameplay@sports@basketball@proto@loco@idle", "idle");
struct Thrower { who: Id, rest: Option<swing::Rest>, since: Instant, lane: usize, /** where he stands, to his left of the lane's middle */ u: f32, ball: Id, colour: usize, /** how far right of him the ball leaves the hand */ x: f32, size: f32, bad: bool, last: V, /** when the joints began to turn; how much of the turns is left at the end */ began: Option<Instant>, left: f32, /** how far beside his mark he stood when he came */ slid: [f32; 2], counted: bool, /** the still pose was asked for (the game does not count a clip that stands as one that plays) */ begun: bool }
/// So many throw just now: the game's helper turns 64 joints at once, a thrower needs 21.
static THROWING: AtomicU32 = AtomicU32::new(0);
/// He is over in the arcade: one bowler at a time then, so that the hands over there have joints to turn.
static EAST: AtomicBool = AtomicBool::new(false);
fn soft(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
impl Thrower {
    /// He stands at his mark, looking at the pins, in the game's still pose of somebody with a ball in the right hand.
    fn stand(who: Id, lane: usize, from: f32, colour: usize) -> Thrower { let mut t = Thrower { who, rest: None, since: Instant::now(), lane, u: from + 0.154, ball: Id::default(), colour, x: 0.154, size: 1.0, bad: false, last: [0.0; 3], began: None, left: 1.0, slid: [0.0; 2], counted: true, begun: false }; THROWING.fetch_add(1, AcqRel); if let Some(p) = place(who).map(local) { let l = &LANES[lane]; let q = [p[0] - l.x - t.u, p[1] - l.foul[1] + swing::RUN]; if q[0].hypot(q[1]) < 0.8 { t.slid = q; } } let Id(a, b) = who; call(CLEAR, &[a, b, 1, 0]); call(TOUCH, &[a, b, 0, 0, 0]); call(FREEZE, &[a, b, 1]); t.place([0.0; 3]); clip::ready(joaat(POSE.0)); t }
    fn place(&mut self, moved: V) { let k = 1.0 - soft(self.since.elapsed().as_secs_f32() / 0.55); let p = on_lane(self.lane, self.u - moved[0] + self.slid[0] * k, -swing::RUN + moved[1] + self.slid[1] * k, 1.0 + moved[2]); let w = world(p); let Id(a, b) = self.who; call(SET_POS, &[a, b, xy(w), f(w[2]), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading([0.0, 1.0]))]); }
    fn ready(&mut self) -> bool {
        if self.bad { return false } if self.rest.is_some() { return true } let Id(a, b) = self.who; let (d, c) = (joaat(POSE.0), joaat(POSE.1)); let ms = self.since.elapsed().as_millis(); if ms > 6000 { self.bad = true; log("he does not take the pose"); return false }
        if !clip::ready(d) { return false } if !self.begun { self.begun = true; self.since = Instant::now(); clip::play(self.who, d, c, clip::How { flags: clip::LOOP | clip::NO_SOLID | clip::NO_PHYSICS, upper: false, into: 0.12, out: 0.25, from: 0.0, pace: 0.0, ms: -1 }); return false }
        // the pose has settled: every joint is read once
        self.place([0.0; 3]); if ms < 800 { return false } let h = heading([0.0, 1.0]); let (s, k) = h.sin_cos(); let foot = world(on_lane(self.lane, self.u, -swing::RUN, 0.0)); let mut r = swing::Rest { at: [[0.0; 3]; 21], ax: [swing::ONE; 21] };
        for i in 0..21 { let n = raw(NUMBER, &[a, b, joaat(swing::CALLED[i])]).map_or(-1, |r| r[0] as i32); let (Some(p), Some(t)) = (raw(BONE_PLACE, &[a, b, n as u32 as u64]).and_then(point), raw(TURN_OF, &[a, b, n as u32 as u64, 0, 2]).and_then(point)) else { self.bad = true; return false }; if n < 0 { log(&format!("no joint {}", swing::CALLED[i])); self.bad = true; return false }
            let d = [p[0] - foot[0], p[1] - foot[1], p[2] - foot[2]]; r.at[i] = [d[0] * k + d[1] * s, -d[0] * s + d[1] * k, d[2]]; r.ax[i] = swing::both(&swing::both(&swing::about(2, (t[2] - h).to_degrees()), &swing::about(0, t[0].to_degrees())), &swing::about(1, t[1].to_degrees())); }
        self.size = (r.at[0][2] / 0.96).clamp(0.85, 1.15); let q = swing::turns(&r, &swing::pose(swing::RELEASE, self.size)).2; self.x = q[0]; if said() { log(&format!("pose: hips {:?} head {:?} right hand {:?} left foot {:?}, the ball leaves at {q:?}", r.at[0], r.at[6], r.at[10], r.at[20])); } self.rest = Some(r); true
    }
    /// All joints for this moment of the throw; the ball's middle in lane metres.
    fn pose(&mut self, t: f32) -> Option<V> {
        let r = self.rest.as_ref()?; let (turns, moved, ball) = swing::turns(r, &swing::pose(t, self.size)); let k = soft(self.began.get_or_insert_with(Instant::now).elapsed().as_secs_f32() / 0.35) * self.left; let w = Who(self.who.0, self.who.1); for i in 0..21 { let a = turns[i]; unsafe { pedBoneRotationSet(w, TAGS[i], a[0] * k, a[1] * k, a[2] * k); } } self.place([moved[0], moved[1], moved[2] * k]); let b = [self.u - ball[0], -swing::RUN + ball[1], ball[2]]; self.last = b; Some(b)
    }
    fn hold(&mut self, at: V, q: pins::Q, far: u32) { if self.ball == Id::default() { self.ball = hang(BALLS[self.colour % BALLS.len()], on_lane(self.lane, at[0], at[1], at[2]), far); } if self.ball != Id::default() { set_at(self.ball, on_lane(self.lane, at[0], at[1], at[2])); tilt(self.ball, q, 0.0); } }
    fn loose(&self) { unsafe { pedBoneRotationClear(Who(self.who.0, self.who.1), 0); } }
    /// The hands are where the ball is.
    fn settled(&self) -> bool { self.began.is_some_and(|b| b.elapsed().as_millis() > 280) }
    /// He is his own again.
    fn end(&mut self) { if self.counted { self.counted = false; THROWING.fetch_sub(1, AcqRel); } self.loose(); let Id(a, b) = self.who; clip::end(self.who, joaat(POSE.0), joaat(POSE.1), 0.3); erase(&mut self.ball, false); if yes(EXISTS, &[a, b]) { call(TOUCH, &[a, b, 1, 1, 0]); call(FREEZE, &[a, b, 0]); } }
}
const TAGS: [i32; 21] = { let mut o = [0; 21]; let mut i = 0; while i < 21 { o[i] = elf(swing::CALLED[i].as_bytes()); i += 1; } o };
static SAY: AtomicBool = AtomicBool::new(false); fn said() -> bool { SAY.load(Relaxed) }
/// The ball's turning while it is in the hand and just after.
fn rolled(t: f32) -> pins::Q { let (s, c) = (-t * 1.6).sin_cos(); [s, 0.0, 0.0, c] }
// ---- a shot being worked out beside the game
struct Work(std::sync::Arc<Mutex<Option<Shot>>>);
impl Work { fn begin(t: Throw, up: [bool; 10]) -> Work { let a = std::sync::Arc::new(Mutex::new(None)); let b = a.clone(); let _ = std::thread::Builder::new().stack_size(1 << 20).spawn(move || { let s = pins::roll(t, up); if let Ok(mut g) = b.lock() { *g = Some(s); } }); Work(a) } fn take(&self) -> Option<Shot> { self.0.try_lock().ok().and_then(|mut g| g.take()) } }
// ---- what is written on a lane's screen
#[derive(Clone, Copy, PartialEq, Debug)] enum Show { Idle, Card, Play(usize) }
struct Figure { key: u64, at: V, id: Id, bad: u8 }
struct Sign { lane: usize, show: Show, since: Instant, want: Vec<(u64, V)>, have: Vec<Figure>, frame: usize, frames: Vec<Id>, first: usize }
impl Sign {
    fn new(lane: usize) -> Sign { Sign { lane, show: Show::Idle, since: Instant::now(), want: vec![], have: vec![], frame: 0, frames: vec![], first: usize::MAX } }
    /// The card of the one who plays: name, sum, frame, the ten lights.
    fn card(&mut self, name: usize, c: &Card, up: &[bool; 10]) {
        let s = SCREENS[self.lane]; let at = |x: f32, z: f32| [s[0] + x, s[1], s[2] + z]; let mut w = vec![]; w.push((NAMES[name].0, at(0.68 - NAMES[name].1 / 2.0 - 0.02, 0.305))); w.push((WORDS[0].0, at(-0.33, 0.315)));
        let n = c.next().map_or(10, |n| n.frame + 1); let mut x = -0.33 - WORDS[0].1 / 2.0 - 0.03; for d in n.to_string().bytes() { let q = SMALL[(d - b'0') as usize]; w.push((q.0, at(x - q.1 / 2.0 + 0.012, 0.315))); x -= q.1 - 0.018; }
        let sum = c.now().to_string(); let wide: f32 = sum.bytes().map(|d| BIG[(d - b'0') as usize].1 * 0.94).sum(); let mut x = 0.24 + wide / 2.0; for d in sum.bytes() { let q = BIG[(d - b'0') as usize]; let half = q.1 * 0.47; x -= half; w.push((q.0, at(x, -0.03))); x -= half; }
        for i in 0..10 { let p = pins::SPOTS[i]; w.push((LIGHTS[if up[i] { 0 } else { 1 }].0, at(-0.40 + p[0] * 0.44, -0.12 + p[1] * 0.30))); }
        // the signs of the last frames along the foot
        let shown = c.frames_shown(); for (k, m) in shown.iter().rev().take(5).rev().enumerate() { for (j, ch) in m.chars().enumerate() { let q = SMALL[match ch { 'X' => 10, '/' => 11, '-' => 12, d => d as usize - 48 }]; w.push((q.0, at(0.62 - k as f32 * 0.27 - j as f32 * 0.075, -0.33))); } }
        self.want = w;
    }
    fn set(&mut self, s: Show) { if self.show != s { self.show = s; self.since = Instant::now(); } }
    /// One step; true when something was made. `near`: he is close enough to see it.
    fn step(&mut self, near: bool, busy: bool) -> bool {
        if !near { self.end(); return false } let mut made = false; let (first, count, ms, again) = match self.show { Show::Idle => (96, 8, 300, true), Show::Play(k) => (k * 16, 16, 100, false), Show::Card => (usize::MAX, 0, 1, false) };
        if self.first != first { for e in &mut self.frames { erase(e, false); } self.frames.clear(); self.first = first; self.frame = usize::MAX; }
        let s = SCREENS[self.lane]; if count > 0 { if self.frames.len() < count && !busy { let k = self.frames.len(); let e = hang(SHOWS[first + k], [s[0], s[1] - 0.004, s[2]], 60); if e != Id::default() { call(HEADING, &[e.0, e.1, f(FACE)]); call(DISPLAY, &[e.0, e.1, 0]); self.frames.push(e); made = true; if self.frames.len() == count && !again { self.since = Instant::now(); } } }
            if self.frames.len() == count { let t = (self.since.elapsed().as_millis() / ms) as usize; let k = if again { t % count } else { t.min(count - 1) }; if k != self.frame { if let Some(e) = self.frames.get(k) { call(DISPLAY, &[e.0, e.1, 1]); } if let Some(e) = self.frames.get(self.frame) { call(DISPLAY, &[e.0, e.1, 0]); } self.frame = k; } } }
        // figures: the new ones first, then the old ones go
        let want: &[(u64, V)] = if self.show == Show::Card { &self.want } else { &[] }; let same = |g: &Figure, w: &(u64, V)| g.key == w.0 && (g.at[0] - w.1[0]).abs() + (g.at[2] - w.1[2]).abs() < 0.002; let mut open = false;
        for w in want { if self.have.iter().any(|g| same(g, w)) { continue } open = true; if busy || made { continue } let e = hang(w.0, w.1, 45); if e != Id::default() { call(HEADING, &[e.0, e.1, f(FACE)]); self.have.push(Figure { key: w.0, at: w.1, id: e, bad: 0 }); made = true; } }
        if !open { let mut k = 0; while k < self.have.len() { if want.iter().any(|w| same(&self.have[k], w)) { k += 1; } else { let mut g = self.have.swap_remove(k); erase(&mut g.id, false); } } } made
    }
    fn end(&mut self) { for e in &mut self.frames { erase(e, false); } self.frames.clear(); self.first = usize::MAX; for g in &mut self.have { erase(&mut g.id, false); } self.have.clear(); }
}
// ---- a lane with its machine
struct Kit { i: usize, stripe: Vec<Piece>, rake: Vec<Piece>, setter: Vec<Piece>, feeder: Vec<Piece>, waiting: Piece, pins: Vec<Piece>, up: [bool; 10], shot: Option<(Shot, Instant, usize)>, clear: Option<(Instant, bool)>, noises: u8, sign: Sign, colour: usize, moved: bool, flash: Option<Instant> }
impl Kit {
    fn new(i: usize) -> Kit { let l = &LANES[i]; Kit { i, stripe: (0..3).map(|k| Piece::turned(STRIPE[k], l.stripe.0, l.stripe.1, 100, k == l.stripe.2)).collect(), rake: (0..2).map(|k| Piece::turned(SWEEP[k], l.sweep.0, l.sweep.1, 60, k == 0)).collect(), setter: (0..2).map(|k| Piece::turned(SETTER[k], l.setter.0, l.setter.1, 60, k == 0)).collect(), feeder: if i % 2 == 0 { (0..2).map(|k| Piece::turned(FEEDER[k], l.feeder.0, l.feeder.1, 60, k == 0)).collect() } else { vec![] },
        waiting: Piece::turned(BALLS[i % 6], l.ball, 0.0, 45, true), pins: (0..10).map(|k| { let p = pins::SPOTS[k]; Piece::turned(PIN, on_lane(i, p[0], pins::HEAD_PIN + p[1], 0.0), 0.0, 60, true) }).collect(), up: [true; 10], shot: None, clear: None, noises: 0, sign: Sign::new(i), colour: i % 6, moved: false, flash: None } }
    fn pieces(&mut self) -> impl Iterator<Item = &mut Piece> { self.stripe.iter_mut().chain(&mut self.rake).chain(&mut self.setter).chain(&mut self.feeder).chain(&mut self.pins).chain(std::iter::once(&mut self.waiting)) }
    fn ball_waits(&mut self, on: bool) { self.waiting.show(on); }
    fn light(&mut self, k: usize) { for (i, p) in self.stripe.iter_mut().enumerate() { p.show(i == k); } }
    /// The ball is on its way: from now on the pins do what was worked out.
    fn send(&mut self, s: Shot, at: Instant) { self.shot = Some((s, at, 0)); }
    fn clean(&mut self, fresh: bool) { self.clear = Some((Instant::now(), fresh)); self.noises = 0; }
    fn put(&self, k: usize, at: V, q: pins::Q) { let p = &self.pins[k]; if p.standing() { set_at(p.id, on_lane(self.i, at[0], at[1], at[2])); tilt(p.id, q, 0.0); } }
    fn step(&mut self, sound: f32, far: f32) {
        if let Some(q) = self.flash { let t = q.elapsed().as_secs_f32(); if t > 2.6 { self.flash = None; self.light(LANES[self.i].stripe.2); } else { self.light((t * 9.0) as usize % 3); } }
        const STILL: pins::Q = [0.0, 0.0, 0.0, 1.0]; let spot = |k: usize| { let p = pins::SPOTS[k]; [p[0], pins::HEAD_PIN + p[1], 0.0] };
        if let Some((s, at, heard)) = &mut self.shot { let t = at.elapsed().as_secs_f32(); let begin = s.begins as f32 / pins::RATE;
            while *heard < s.heard.len() && s.heard[*heard].0 <= t { let (_, v, k) = s.heard[*heard]; *heard += 1; if far > 60.0 || t > 11.0 { continue } let i = self.i; let mut say = |n: &str, y: f32, r: f32, g: f32| { noise(n, on_lane(i, 0.0, y, 0.4), r, (g * sound).min(1.0), false); };
                match k { Heard::Down if s.heard[*heard - 1].0 < 0.6 => say("set_down", 0.5, 26.0, 0.35 + 0.5 * v), Heard::Gutter => say("gutter_drop", 6.0, 30.0, 0.8), Heard::Wood | Heard::Rear | Heard::Down => {} } }
            // one crash for the whole hit, by how much falls
            if !self.moved && t >= begin && s.begins > 0 { self.moved = true; let n = (0..10).filter(|&k| self.up[k] && !s.stood[k]).count(); let name = match n { 0 => "", 1 => "pin_01", 2 | 3 => "pin_02", 4..=6 => "pin_04", 7..=9 => "pin_07", _ => "strike" }; if !name.is_empty() && far < 90.0 { noise(name, on_lane(self.i, 0.0, 18.6, 0.3), 46.0, 0.95 * sound, false); } }
            let s = &self.shot.as_ref().unwrap().0; for k in 0..10 { if let Some(p) = pins::when(&s.pins[k], t - begin).or_else(|| (t > begin).then(|| s.pins[k].last().copied()).flatten()) { self.put(k, p.at, p.turn); } } }
        if let Some((at, fresh)) = self.clear { let t = at.elapsed().as_secs_f32(); let r = rig(t); let lane = self.i; if self.noises == 0 { self.noises = 1; noise("sweep", on_lane(lane, 0.0, 18.0, 0.9), 34.0, 0.55 * sound, false); } if self.noises == 1 && t > 1.0 { self.noises = 2; noise("return_rumble", on_lane(lane, 0.7, 3.0, 0.0), 26.0, 0.35 * sound, false); } if self.noises == 2 && t > 2.1 { self.noises = 3; noise("pinsetter", on_lane(lane, 0.0, 18.6, 1.1), 34.0, 0.55 * sound, false); } if self.noises == 3 && t > 3.0 { self.noises = 4; noise("return_arrive", LANES[lane].ball, 18.0, 0.5 * sound, false); self.waiting.show(true); }
            self.rake[0].show(!r.rake_down); self.rake[1].show(r.rake_down); let b = LANES[lane].sweep.0; self.rake[1].put([b[0], b[1] + r.push, b[2]]); self.setter[0].show(!r.setter_down); self.setter[1].show(r.setter_down); if self.feeder.len() == 2 { let d = (1.4..2.6).contains(&t); self.feeder[0].show(!d); self.feeder[1].show(d); }
            let front = 17.78 + r.push + 0.10; let stood = self.shot.as_ref().map_or(self.up, |s| s.0.stood);
            for k in 0..10 { if stood[k] && !fresh || (self.shot.is_none() && !fresh && self.up[k]) { let mut p = spot(k); p[2] = r.lift; self.put(k, p, STILL); continue }
                match r.fresh { Some(h) if fresh => { self.pins[k].show(true); let mut p = spot(k); p[2] = h; self.put(k, p, STILL); } _ => { let was = self.up[k]; let lies = self.shot.as_ref().and_then(|s| s.0.pins[k].last().copied()).unwrap_or(pins::Place { at: spot(k), turn: STILL }); if r.fallen && was { let mut p = lies.at; if stood[k] { p[2] += r.lift; } else { p[1] = p[1].max(front.min(19.7)); } self.put(k, p, lies.turn); } else { self.pins[k].show(false); } } } }
            if t >= CYCLE { self.up = if fresh { [true; 10] } else { stood }; self.shot = None; self.clear = None; self.moved = false; for k in 0..10 { self.pins[k].show(self.up[k]); if self.up[k] { self.put(k, spot(k), STILL); } } self.rake[1].put(b); } }
    }
    fn end(&mut self) { for p in self.pieces() { p.end(); } self.sign.end(); self.shot = None; self.clear = None; self.up = [true; 10]; }
}
// ---- the others
const GUESTS: [u64; 14] = [0x37E46824DE0001A9, 0x05FE32FB3876D61D, 0xF383E91505DB5484, 0x14025792E77E3CF0, 0x91D8F38C82134E06, 0x7059B405E39238C3, 0xC0234446BB032630, 0x9E64B8BEF9416991, 0xF404154F7CFDECAE, 0x99639DB7E96597F0, 0xD4CB29AF7A2C9401, 0x5E71AA00C46D8770, 0x462CA4008CE9CB29, 0xFD8BE3600D59CC8B];
const HOUSE: [u64; 2] = [0x15351206AFC0F40F, 0xD1C2D92A76D4C40C];
fn looks(r: Role, i: usize, turn: u32, here: &[u64]) -> u64 { if let Role::Staff(n) = r { return HOUSE[n % 2] } let k = mix(i as u32 + 31, turn) as usize; (0..GUESTS.len()).map(|j| GUESTS[(k + j) % GUESTS.len()]).find(|m| !here.contains(m)).unwrap_or(GUESTS[k % GUESTS.len()]) }
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Change, Going, /** he bowls: another part of the plugin leads him */ Away }
struct Soul { i: usize, role: Role, key: u64, id: Id, life: Life, since: Instant, rest: Instant, act: &'static str, turn: u32, alpha: i32, bad: u32, tries: u32 }
impl Soul {
    fn new(i: usize, role: Role, turn: u32) -> Soul { Soul { i, role, key: 0, id: Id::default(), life: Life::None, since: ago(9000), rest: ago(9000), act: "", turn, alpha: 0, bad: 0, tries: 0 } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); } fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn end(&mut self) { erase(&mut self.id, true); let b = self.bad; *self = Soul::new(self.i, self.role, self.turn + 1); self.bad = b; }
    fn begin(&mut self) { self.act = does(self.role, self.turn); self.start(); }
    fn start(&mut self) { let (p, l) = stands(self.role); let w = world(p); let Id(a, b) = self.id; call(FREEZE, &[a, b, 0]); call(CLEAR, &[a, b, 1, 0]); call(AT_SEAT, &[a, b, joaat(self.act), xy(w), f(w[2]), f(heading(l)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); }
    fn at_it(&mut self) -> bool { yes(USING, &[self.id.0, self.id.1, joaat(self.act)]) }
    /// One step; true when somebody was asked for or made in this turn. `here`: the looks of the others.
    fn keep(&mut self, wanted: bool, here: &[u64]) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { self.id = Id::default(); self.end(); return false } if self.bad > 5 { return false } let Id(a, b) = self.id; let (p, l) = stands(self.role);
        match self.life {
            Life::None => { if !wanted || self.ms() < 200 || self.rest.elapsed().as_millis() < 5000 || !room::room(3) { return false } self.key = looks(self.role, self.i, self.turn, here); call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world([p[0], p[1], FLOOR]); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(l), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryLanes96"); self.rest = Instant::now(); self.go(Life::None); return true }
                self.id = e; call(DISPLAY, &[e.0, e.1, 0]); call(ALPHA, &[e.0, e.1, 0, 0]); call(BLOCK, &[e.0, e.1, 1]); call(TOUCH, &[e.0, e.1, 0, 0, 0]); self.begin(); self.go(Life::Coming); true }
            Life::Coming | Life::Change => { if self.at_it() && self.ms() > 600 { call(FREEZE, &[a, b, 1]); if self.life == Life::Coming { call(DISPLAY, &[a, b, 1]); } self.tries = 0; self.go(Life::Shown); } else if self.ms() > 7500 { log(&format!("{:?} does not begin {}", self.role, self.act)); self.turn += 1; self.tries += 1; if self.tries < 3 { self.begin(); self.go(self.life); } else { self.bad += 1; self.end(); } } false }
            Life::Shown | Life::Away => { if self.alpha < 255 { self.alpha = (self.alpha + 9).min(255); call(ALPHA, &[a, b, self.alpha as u64, 0]); } if !wanted && self.life == Life::Shown { self.go(Life::Going); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 600).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { self.end(); } false }
        }
    }
}
/// A guest's own game on his lane, over and over.
#[derive(Clone, Copy, PartialEq, Debug)] enum Turn { Rest, Up, Stand, Swing, Roll, Look, Home }
struct Duty { lane: usize, name: usize, card: Card, up: [bool; 10], step: Turn, since: Instant, th: Option<Thrower>, work: Option<Work>, shot: Option<Shot>, let_go: Instant, seed: u32, wait: f32, glad: bool, rolling: i32 }
impl Duty {
    fn new(n: usize) -> Duty { Duty { lane: SELF[n], name: 2 + n * 3, card: Card::default(), up: [true; 10], step: Turn::Rest, since: Instant::now(), th: None, work: None, shot: None, let_go: Instant::now(), seed: 1000 + n as u32 * 731, wait: 4.0 + n as f32 * 5.0, glad: false, rolling: 0 } }
    fn go(&mut self, t: Turn) { self.step = t; self.since = Instant::now(); } fn t(&self) -> f32 { self.since.elapsed().as_secs_f32() }
    fn stop(&mut self) { if let Some(mut t) = self.th.take() { t.end(); } self.work = None; if self.rolling > 0 { unsafe { audioStop(self.rolling); } self.rolling = 0; } self.go(Turn::Rest); }
    fn play(&mut self, who: &mut Soul, kit: &mut Kit, post: &Post, sound: f32, near: bool) {
        if who.id == Id::default() || !matches!(who.life, Life::Shown | Life::Away) { if self.step != Turn::Rest { if let Some(mut t) = self.th.take() { t.end(); } self.go(Turn::Rest); } return }
        let me = who.id; let start = on_lane(self.lane, 0.154 - 0.1, -swing::RUN, 0.0); let Some(at) = place(me).map(local) else { return };
        match self.step {
            Turn::Rest => { if near && self.t() > self.wait && kit.clear.is_none() && kit.shot.is_none() { if self.card.over() { self.card = Card::default(); self.name = 2 + (self.name + 3) % (NAMES.len() - 2); } self.up = kit.up; self.seed = self.seed.wrapping_mul(31).wrapping_add(17); who.go(Life::Away); let Id(a, b) = me; call(FREEZE, &[a, b, 0]); call(CLEAR, &[a, b, 0, 0]); call(TOUCH, &[a, b, 1, 1, 0]); post.send(me, start, 1.0, 9000); self.go(Turn::Up); } }
            Turn::Up => { let d = gap(at, start); if d > 0.45 && self.t() > 1.5 && (self.t() * 2.0) as u32 % 6 == 5 { post.send(me, start, 1.0, 9000); } if (d < 0.32 || self.t() > 3.2) && THROWING.load(Acquire) < if EAST.load(Relaxed) { 1 } else { 2 } && room::bent_by_others(room::J_LANES) + 21 * (THROWING.load(Acquire) as i32 + 1) <= 64 { let throw = guest_throw(self.seed, &self.up, 0.35 + 0.4 * chance(self.lane as u32, 5)); kit.ball_waits(false); self.th = Some(Thrower::stand(me, self.lane, throw.from, kit.colour)); self.work = Some(Work::begin(throw, self.up)); self.shot = None; self.go(Turn::Stand); } }
            Turn::Stand => { let Some(t) = self.th.as_mut() else { return self.go(Turn::Home) }; if t.bad { t.end(); self.th = None; return self.go(Turn::Home) } if t.ready() { if let Some(b) = t.pose(0.0) { if t.settled() { t.hold(b, rolled(0.0), 60); } } if self.shot.is_none() { self.shot = self.work.as_ref().and_then(|w| w.take()); } if self.shot.is_some() && self.t() > 2.0 + chance(self.seed, 8) * 1.4 { self.go(Turn::Swing); } } }
            Turn::Swing => { let t = self.t(); let Some(th) = self.th.as_mut() else { return self.go(Turn::Home) }; if let Some(b) = th.pose(t.min(swing::DONE)) { if t < swing::RELEASE { th.hold(b, rolled(t), 60); } else if let Some(s) = self.shot.take() { self.let_go = Instant::now() - Duration::from_secs_f32(t - swing::RELEASE); let fall = (0..10).filter(|&i| self.up[i] && !s.stood[i]).count(); let c = self.card.roll(fall as u8, s.gutter); self.glad = matches!(c, Call::Strike | Call::Spare); self.wait = stays(&s); self.shot = Some(s.clone()); kit.send(s, self.let_go); if near && sound > 0.0 { self.rolling = noise("roll", on_lane(self.lane, 0.0, 5.0, 0.1), 24.0, 0.30 * sound, true); } self.go(Turn::Roll); self.since = Instant::now() - Duration::from_secs_f32(t - swing::RELEASE); } } }
            Turn::Look => { let t = self.t(); if let Some(th) = self.th.as_mut() { th.left = 1.0 - soft(t / 0.4); th.pose(swing::DONE); } if t > 0.4 || self.th.is_none() { self.go(Turn::Home); } }
            Turn::Roll => { let t = self.t(); if let (Some(th), Some(s)) = (self.th.as_mut(), self.shot.as_ref()) { let k = swing::RELEASE + t; if k < swing::DONE { th.pose(k); } match pins::when(&s.ball, t) { Some(p) => { let e = (1.0 - t / 0.12).clamp(0.0, 1.0); let b: V = if e > 0.0 { let l = th.last; std::array::from_fn(|i| p.at[i] + (l[i] - p.at[i]) * e * 0.5) } else { p.at }; th.hold(b, p.turn, 60); } None => { erase(&mut th.ball, false); } }
                    if self.rolling > 0 && t > s.at { unsafe { audioStop(self.rolling); } self.rolling = 0; } if t > self.wait.max(swing::DONE - swing::RELEASE) { let f = self.card.next().is_none_or(|n| n.fresh); kit.clean(f); self.up = if f { [true; 10] } else { s.stood }; kit.sign.set(match self.card.rolls.last() { _ if s.gutter => Show::Play(3), _ if self.glad && f && self.card.row() >= 3 => Show::Play(4), Some(10) if self.card.row() > 0 => Show::Play(0), _ if self.glad => Show::Play(1), _ if split(&s.stood) => Show::Play(2), _ => Show::Card }); if near { if self.glad { kit.flash = Some(Instant::now()); noise("cheer_small", on_lane(self.lane, 0.0, -6.5, 1.4), 26.0, 0.7 * sound, false); } } self.go(Turn::Look); } } else { self.go(Turn::Home); } }
            Turn::Home => { if let Some(mut t) = self.th.take() { t.end(); let w = waits(self.lane); post.send(me, w, 1.0, 9000); } let w = waits(self.lane); if gap(at, w) < 0.40 && self.t() > 0.5 || self.t() > 8.5 { who.act = if self.glad { "stand_cheer" } else { does(who.role, who.turn) }; call(TOUCH, &[me.0, me.1, 0, 0, 0]); who.start(); who.go(Life::Change); let more = self.card.next().is_some_and(|n| !n.fresh); self.wait = if more { 2.5 } else { 7.0 + 9.0 * chance(self.seed, 4) }; self.go(Turn::Rest); } }
        }
    }
}
// ---- his own game
struct Mine { g: Game, th: Option<Thrower>, work: Option<Work>, hands: Buttons, cam: u64, me: Id, came: V, let_go: Instant, rolling: i32, colour: usize, line: Vec<[f32; 2]>, lined: (f32, f32, f32), cheered: bool }
fn on_screen(p: V) -> Option<[f32; 2]> { #[repr(C, align(16))] struct Out([f32; 4]); let w = world(p); let (mut x, mut y) = (Out([f32::NAN; 4]), Out([f32::NAN; 4])); let r = raw(ON_SCREEN, &[xy(w), f(w[2]), &mut x as *mut Out as u64, &mut y as *mut Out as u64])?; let q = [x.0[0], y.0[0]]; (r[0] as u32 != 0 && q.iter().all(|v| (0.0..=1.0).contains(v))).then_some(q) }
fn text(s: &str, x: f32, y: f32, size: f32, c: u32, align: i32) { let t = CString::new(s).unwrap_or_default(); unsafe { drawTextFont(t.as_ptr(), x, y, size, c, align, 0); } }
impl Mine {
    fn new(me: Id, came: V, lane: usize, colour: usize, seed: u32) -> Mine { Mine { g: Game::new(lane, colour, seed), th: None, work: None, hands: Buttons::new(), cam: 0, me, came, let_go: Instant::now(), rolling: 0, colour, line: vec![], lined: (9.0, 9.0, 9.0), cheered: false } }
    fn him(&self) -> f32 { let t = match self.g.step { _ if self.g.after() => swing::DONE, Step::Swing => self.g.t, Step::Roll => swing::RELEASE + self.g.t, Step::Cheer | Step::Over => swing::DONE, _ => 0.0 }; -swing::RUN + swing::pose(t.min(swing::DONE), 1.0).hips[1] }
    fn camera(&mut self) { let (e, a, v) = self.g.view(self.him()); let l = self.g.lane; let (e, a) = (on_lane(l, e[0], e[1], e[2]), on_lane(l, a[0], a[1], a[2])); let mut c = self.cam; camera(&mut c, View { eye: e, aim: a, fov: v }); self.cam = c; }
    fn end(&mut self) { cam_off(&mut self.cam, 0); if let Some(mut t) = self.th.take() { t.end(); } if self.rolling > 0 { unsafe { audioStop(self.rolling); } self.rolling = 0; } let Id(a, b) = self.me; call(CLEAR, &[a, b, 1, 0]); let w = world(self.came); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading([0.0, 1.0]))]); call(TOUCH, &[a, b, 1, 1, 0]); call(FREEZE, &[a, b, 0]); unsafe { blockGameInput(0); } }
    /// The card, the strength and the rows at the lower right; small dots on the wood where the ball would go.
    fn draw(&mut self, set: &Settings) {
        let g = &self.g; let _ = set; if matches!(g.step, Step::Dark | Step::Away | Step::Done) { return } let a = hud::aspect(); let mut rows = vec![]; let name = |s: String, c: u32| Row::new(0.0275).text(&s, c);
        match g.step { Step::Aim => { let mut r = Row::new(0.0205).key(Button::Left, "Move").key(Button::Right, "Aim").key(Button::Shoulders, "Spin"); if g.busy <= 0.0 { r = r.key(Button::A, "Throw"); } rows.push(r); rows.push(Row::new(0.0185).key(Button::X, "Ball").key(Button::B, "Leave")); } Step::Power => rows.push(Row::new(0.0205).key(Button::A, "Now").key(Button::B, "Back")), Step::Over => rows.push(Row::new(0.0205).key(Button::A, "Play again").key(Button::B, "Leave")), _ => {} }
        let n = g.card.next(); let line = match (g.step, g.call, n) { (Step::Over, _, _) => format!("Final score {}", g.card.now()), (_, Some(Call::Strike), _) => match g.card.row() { 1 => "Strike".into(), 2 => "Double".into(), 3 => "Turkey".into(), k => format!("{k} strikes in a row") }, (_, Some(Call::Spare), _) => "Spare".into(), (_, Some(Call::Gutter), _) => "Gutter ball".into(), (_, Some(Call::Open(1)), _) => "1 pin".into(), (_, Some(Call::Open(k)), _) => format!("{k} pins"), (_, _, Some(n)) => format!("Frame {}   ball {}", n.frame + 1, n.ball + 1), _ => String::new() };
        let s = (g.spin * 4.0).round() as i32; if g.step == Step::Aim && s != 0 { rows.push(Row::new(0.0190).text(&format!("Spin {} {}", if s > 0 { "left" } else { "right" }, ["", "a touch", "some", "a lot", "full"][s.unsigned_abs().min(4) as usize]), QUIET)); }
        rows.push(name(line, if g.call.is_some_and(|c| matches!(c, Call::Strike | Call::Spare)) || g.step == Step::Over { BRIGHT } else { PALE })); hud::corner(&rows, 1.0);
        // the card: ten small boxes over the rows
        let top = 0.952 - rows.iter().map(|r| r.size * 1.42).sum::<f32>() - 0.062; let (w, h) = (0.0262 * (16.0 / 9.0) / a, 0.046); let x0 = 0.976 - w * 10.6; let b = boxes(&g.card); let now = n.map_or(10, |n| n.frame);
        for f_ in 0..10 { let last = f_ == 9; let x = x0 + w * f_ as f32; let wide = if last { w * 1.6 } else { w }; unsafe { drawRect(x + 0.0006, top, wide - 0.0012, h, if f_ == now { 0x2B1640D8 } else { 0x0A0B12B4 }); drawRect(x + 0.0006, top + h - 0.0022, wide - 0.0012, 0.0022, if f_ == now { 0xF3CC74FF } else { 0x6B5A3CB0 }); } let mid = x + wide * 0.5; text(&b[f_].0.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" "), mid, top + 0.0035, 0.0165, if b[f_].0.contains(['X', '/']) { 0xF3CC74FF } else { 0xE9E4D8FF }, 1); text(&b[f_].1, mid, top + 0.0215, 0.0185, 0xFFFFFFFF, 1); }
        // the strength
        if g.step == Step::Power { let (bw, bh) = (w * 10.6, 0.0125); let (x, y) = (x0, top - 0.030); unsafe { drawRect(x - 0.0012, y - 0.002, bw + 0.0024, bh + 0.004, 0x07080CC8); drawRect(x + bw * BEST[0], y, bw * (BEST[1] - BEST[0]), bh, 0x8C6A1EFF); drawRect(x, y, bw * g.gauge, bh, if (BEST[0]..=BEST[1]).contains(&g.gauge) { 0xFFD774FF } else if g.gauge > BEST[1] { 0xF0476BFF } else { 0x5BD6E8FF }); drawRect(x + bw * g.gauge - 0.0010, y - 0.0035, 0.0020, bh + 0.007, 0xFFFFFFFF); } }
        if matches!(g.step, Step::Aim | Step::Power) { let key = (g.from, g.angle, g.spin); if key != self.lined { self.lined = key; self.line = pins::path(Throw { from: g.from, speed: 7.9, angle: g.angle, spin: g.spin }); }
            for (k, p) in self.line.iter().enumerate() { let y = p[1]; if y < 1.2 || y > 13.5 { continue } if let Some(q) = on_screen(on_lane(g.lane, p[0], y, 0.006)) { let s = 0.0052 * (4.2 / (y + 3.4)).clamp(0.22, 1.0); let fade = ((14.0 - y) / 9.0).clamp(0.15, 1.0); let c = 0xFFE9B000u32 | (235.0 * fade) as u32; let _ = k; let mut v = [0f32; 16]; for i in 0..8 { let (sn, cs) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos(); v[2 * i] = q[0] + cs * s * 1.25 / a; v[2 * i + 1] = q[1] + sn * s * 0.62; } unsafe { drawPoly(v.as_ptr(), 8, c); } } } }
    }
}
// ---- parked cars stay away from the ground the house stands on
fn no_cars(me: Id) -> u32 { let c = [-28.0f32, 210.0]; let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]); for (x, d) in [(-45.5, 185.0), (-10.5, 185.0), (-10.5, 231.5), (-45.5, 231.5)] { let w = world([x, d, 0.0]); for k in 0..2 { lo[k] = lo[k].min(w[k]); hi[k] = hi[k].max(w[k]); } }
    call(GENERATORS, &[xy([lo[0], lo[1], 0.0]), f(-2.0), xy([hi[0], hi[1], 0.0]), f(14.0), 0, 0]); let mut v = vec![Id::default(); 512]; let n = unsafe { worldGetAll(1, v.as_mut_ptr(), 512) }.clamp(0, 512) as usize; let _ = (me, c); let mut gone = 0; let mine = raw(LAST_CAR, &[]).map_or(Id::default(), |r| Id(r[0], r[1]));
    for e in &v[..n] { let Some(p) = place(*e).map(local) else { continue }; if p[0] < -45.2 || p[0] > -10.8 || p[1] < 186.0 || p[1] > 231.2 || p[2] > 12.0 { continue } if *e == mine { continue } let mut c = *e; call(MISSION, &[c.0, c.1, 1, 1]); call(DELETE, &[&mut c as *mut Id as u64]); gone += 1; } gone }
const LAST_CAR: u64 = 0xF4F4E615D069188D;
// ---- all of it
struct House { still: Vec<Piece>, chase: Vec<Piece>, kits: Vec<Kit>, souls: Vec<Soul>, duties: Vec<Duty>, prompts: Prompts, mine: Option<Mine>, crowd: Hum, arcade: Vec<Hum>, post: Post }
impl House {
    fn new() -> House { House { still: FIXED.iter().map(|q| Piece::turned(q.0, q.1, q.2, q.3, true)).collect(), chase: CHASE.iter().enumerate().map(|(i, k)| Piece::turned(*k, SIGN.0, SIGN.1, 215, i == 0)).collect(), kits: (0..8).map(Kit::new).collect(), souls: roles().into_iter().enumerate().map(|(i, r)| Soul::new(i, r, 0)).collect(), duties: (0..SELF.len()).map(Duty::new).collect(), prompts: Prompts { have: vec![] }, mine: None, crowd: Hum::new("murmur", [-30.0, 206.0, 6.2], 24.0, 0.55), arcade: [("racer", 0, "velavolt"), ("hoops", 0, "rimvelvet"), ("hockey", 0, "glacerush"), ("claw", 0, "plush_orbit"), ("dance", 0, "beatweave"), ("photo", 0, "prism_pose")].iter().filter_map(|q| CABINETS.iter().find(|c| c.0 == q.0).map(|c| Hum::new(q.2, c.1, 8.5, 0.8))).collect(), post: Post::new([-28.0, 203.0, FLOOR + 0.4]) } }
    fn standing(&mut self) -> usize { let mut n = self.still.iter().chain(&self.chase).filter(|p| p.standing()).count(); for k in &mut self.kits { n += k.pieces().filter(|p| p.standing()).count() + k.sign.have.len() + k.sign.frames.len(); } n }
    fn clear(&mut self) { self.prompts.clear(); if let Some(mut m) = self.mine.take() { m.end(); } self.crowd.end(); for a in &mut self.arcade { a.end(); } for d in &mut self.duties { d.stop(); } for s in &mut self.souls { s.end(); s.bad = 0; } for k in &mut self.kits { k.end(); } for p in self.still.iter_mut().chain(&mut self.chase) { p.end(); } self.post.end(); }
}
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::BOARD, 0); room::bends(room::J_LANES, 0); unsafe { keyboardHandlerUnregister(typed); if let Some(h) = HOUSE_.as_mut() { h.clear(); } } }
static mut HOUSE_: Option<House> = None;
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); }
    let missing: Vec<u64> = NEEDED.iter().chain(&clip::CALLS).chain(&[TILT, BONE_PLACE, TURN_OF, ON_SCREEN, GENERATORS, STEP]).copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect(); if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    unsafe { keyboardHandlerRegister(typed); HOUSE_ = Some(House::new()); } let h = unsafe { HOUSE_.as_mut().unwrap() }; log(&format!("ready: {} things that stay, 8 lanes, {} people", h.still.len(), h.souls.len())); let file = mods().join("LegendaryLanes96.txt");
    let mut set = Settings::default(); let mut looked = ago(9000); let mut told = Instant::now(); let mut seen = false; let mut done = String::new(); let mut last = Instant::now(); let mut wait = 1000; let mut turn = 0usize; let mut counted = 0; let mut after = ago(9000); let mut near = false; let mut cars = ago(90000); let mut seed = 7u32; let mut quick: Option<f32> = None;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); seen = watched_run(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; SAY.store(set.say, Relaxed); log("settings read"); } }
        if !set.on { if h.standing() > 0 { h.clear(); } wait = 1000; continue }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03]; let d = off(feet);
        if h.mine.is_none() && d > 330.0 { if h.standing() > 0 { h.clear(); room::mine(room::BOARD, 0); counted = 0; log("put away"); } wait = 600; continue } wait = 0; room::far(d);
        // cars first, then the house
        if d < 320.0 && cars.elapsed().as_millis() > if d < 90.0 { 2500 } else { 6000 } { cars = Instant::now(); let n = no_cars(me); if n > 0 { log(&format!("{n} parked cars taken off the ground of the house")); } }
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let open = open(hour); let e = evening(hour, minute); let in_ = inside(feet); EAST.store(in_ && feet[0] > -28.4, Relaxed);
        let mut made = 0; for p in h.still.iter_mut().chain(&mut h.chase) { if made < 2 && d < p.far as f32 * 1.15 + 25.0 && p.keep() { made += 1; } } let close = d < 45.0; if d < 62.0 { for k in &mut h.kits { for p in k.pieces() { if made < 3 && p.keep() { made += 1; } } } } else if d > 75.0 && h.kits.iter().any(|k| k.waiting.standing()) && h.mine.is_none() { for u in &mut h.duties { u.stop(); } for k in &mut h.kits { k.end(); } }
        let step = (told.elapsed().as_millis() / 1).min(u128::MAX) as u64; let _ = step; let run = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_millis() as u64) / if open { 260 } else { 900 }) as usize % 3; for (i, p) in h.chase.iter_mut().enumerate() { p.show(i == run); }
        if set.lamps > 0.0 && d < 70.0 { for (i, l) in LAMPS.iter().enumerate() { let w = world(l.0); let last = i >= LAMPS.len() - 4; let own = if last { set.masks } else { set.hall }; let c = if last && e > 0.5 { PARTY[i % 4] } else { [l.1[0] as u64, l.1[1] as u64, l.1[2] as u64] }; let n = set.lamps * own * (l.4 * 2.4 * e + l.3 * 3.0 * (1.0 - e)) * if open { 1.0 } else { 0.25 } * if in_ { 1.0 } else { 2.4 }; if n > 0.01 { call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(l.2 * 1.25), f(n)]); } } }
        if set.lamps > 0.0 && d < 60.0 && open { for (x, dd, h, r, n, c) in SOFT { let w = world([x, dd, FLOOR + h]); call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(r), f(set.lamps * set.hall * n * if in_ { 1.0 } else { 1.8 })]); } }
        // over the pins, behind the masks: a real house has its pins in the light
        if set.lamps > 0.0 && d < 55.0 { for (i, l) in LANES.iter().enumerate() { let glad = h.kits[i].flash.is_some(); let w = world([l.x, l.foul[1] + 17.75, FLOOR + 1.32]); call(LIGHT, &[xy(w), f(w[2]), 255, if glad { 150 } else { 236 }, if glad { 225 } else { 214 }, f(2.6), f(set.lamps * set.pins * if open { 9.0 } else { 2.0 })]);
            // a strike or a spare: three lights run up the lane to whoever threw it
            if let Some(q) = h.kits[i].flash { let t = q.elapsed().as_secs_f32(); let k = (t / 0.25).min(1.0) * ((2.6 - t) / 0.5).clamp(0.0, 1.0); for (n, c) in [[255u64, 46, 160], [150, 70, 255], [60, 200, 255]].into_iter().enumerate() { let y = 17.5 - (t * 1.15 + n as f32 / 3.0).fract() * 24.0; let w = world(on_lane(i, 0.0, y, 1.35)); call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(4.6), f(set.lamps * 26.0 * k)]); } } } }
        near = if near { d < 40.0 } else { d < 30.0 }; let mut busy = false; let mut people = 0; let here: Vec<u64> = h.souls.iter().filter(|q| q.life != Life::None).map(|q| q.key).collect(); let mut nth = 0;
        for k in 0..h.souls.len() { let i = (turn + k) % h.souls.len(); let q = &mut h.souls[i]; let taken = matches!(q.role, Role::Bowls(n) if n >= set.bowlers || h.mine.as_ref().is_some_and(|m| m.g.lane == SELF[n])); let want = near && open && i < set.guests && !taken; if q.life == Life::None && (busy || !want) { continue } if q.keep(want, &here) { busy = true; } nth += 1; } let _ = nth; for q in &h.souls { people += (q.id != Id::default()) as i32; } if people != counted { counted = people; room::mine(room::BOARD, people as usize); }
        room::bends(room::J_LANES, 21 * THROWING.load(Acquire) as usize); if close { h.post.keep(); } for n in 0..h.duties.len() { let u = &mut h.duties[n]; let Some(q) = h.souls.iter_mut().find(|q| q.role == Role::Bowls(n)) else { continue }; let l = u.lane; if h.mine.as_ref().is_some_and(|m| m.g.lane == l) { if u.step != Turn::Rest { u.stop(); } continue } u.play(q, &mut h.kits[l], &h.post, set.sound, close && open); }
        for n in 0..h.duties.len() { if !near && h.duties[n].step == Turn::Rest { if let Some(q) = h.souls.iter_mut().find(|q| q.role == Role::Bowls(n) && q.life == Life::Away) { q.go(Life::Going); } } } h.crowd.step(if near && open { set.sound * if in_ { 1.0 } else { 0.25 } } else { 0.0 }, dt); for a in &mut h.arcade { let r = gap(feet, a.at); a.step(if in_ && open && r < 9.5 { set.sound } else { 0.0 }, dt); } for k in &mut h.kits { k.step(set.sound, d); }
        // the screens: one thing at a time; first the lane he plays on
        let mut some = false; for i in 0..8 { let k = (turn + i) % 8; let kit = &mut h.kits[k]; let play = h.mine.as_ref().filter(|m| m.g.lane == k).map(|m| (0usize, m.g.card.clone(), m.g.up)); let guest = h.duties.iter().find(|u| u.lane == k && set.bowlers > 0 && near && open).map(|u| (u.name, u.card.clone(), u.up)); let who = play.or(guest); let shows = matches!(kit.sign.show, Show::Play(_)); if shows && kit.sign.frames.len() == 16 && kit.sign.since.elapsed().as_millis() > 1900 { kit.sign.set(Show::Card); } match who { Some((n, c, up)) => { if !shows { kit.sign.set(Show::Card); } kit.sign.card(n, &c, &up); } None => kit.sign.set(Show::Idle) } if kit.sign.step(d < 32.0 && open, some) { some = true; } }
        // orders of a test run, his buttons, the prompt
        let mut key = None; let mut ask = None; if seen && set.todo != done { done = set.todo.clone(); log(&format!("asked by the file: {done}")); let v: Vec<&str> = done.split_whitespace().collect(); let num = |i: usize| v.get(i).and_then(|x| x.parse::<f32>().ok()); match v.first() { Some(&"bowl") => ask = Some(num(1).unwrap_or(3.0) as usize - 1), Some(&"throw") => { if let Some(m) = h.mine.as_mut() { m.g.from = num(2).unwrap_or(-0.1); m.g.angle = num(3).unwrap_or(0.55); m.g.spin = num(4).unwrap_or(0.0); } quick = Some(num(1).unwrap_or(0.82)); } Some(&"key") => key = [("yes", Key::Yes), ("back", Key::Back), ("spinleft", Key::SpinLeft), ("spinright", Key::SpinRight), ("ball", Key::Ball)].iter().find(|q| Some(&q.0) == v.get(1)).map(|q| q.1), _ => {} } }
        let gone = yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) || yes(DEAD, &[me.0, me.1]); let view = unsafe { gameInView() } != 0 || seen;
        if let Some(mut m) = h.mine.take() {
            if gone || m.me != me || !yes(EXISTS, &[me.0, me.1]) { m.end(); after = Instant::now(); continue }
            let pressed = if view { m.hands.read() } else { None }; let k = key.or(pressed); let s = m.hands.stick; let ready = m.th.as_mut().is_some_and(|t| t.ready()); let lane = m.g.lane; let mut k = k; if let (Some(p), Step::Aim) = (quick, m.g.step) { if ready && m.g.busy <= 0.0 && m.g.t > 1.2 { quick = None; k = None; let t = m.g.throw(p); m.g.go(Step::Swing); m.work = Some(Work::begin(t, m.g.up)); } }
            let what = m.g.tick(if view { dt.min(0.1) * if seen { set.pace } else { 1.0 } } else { 0.0 }, ready, k, -m.hands.left, -s[0]); if m.g.shot.is_none() && m.g.step == Step::Swing { m.g.shot = m.work.as_ref().and_then(|w| w.take()); if m.g.shot.is_some() { m.work = None; } }
            match what {
                Do::Stand => { if let Some(mut t) = m.th.take() { t.end(); } call(CLEAR, &[me.0, me.1, 1, 0]); h.kits[lane].ball_waits(false); m.th = Some(Thrower::stand(me, lane, m.g.from, m.g.colour)); }
                Do::Send(t) => m.work = Some(Work::begin(t, m.g.up)),
                Do::Tell(c) => { let s = set.sound; let at = on_lane(lane, 0.0, -5.5, 1.5); let row = m.g.card.row(); let over = m.g.card.over(); let show = match c { Call::Strike if over && m.g.card.now() == 300 => Some(5), Call::Strike if row >= 3 => Some(4), Call::Strike => Some(0), Call::Spare => Some(1), Call::Gutter => Some(3), Call::Open(_) if split(&m.g.up) => Some(2), _ => None }; if let Some(k) = show { h.kits[lane].sign.set(Show::Play(k)); } match c { Call::Strike => { h.kits[lane].flash = Some(Instant::now()); noise("cheer_strike", at, 30.0, 0.9 * s, false); } Call::Spare => { noise("cheer_small", at, 30.0, 0.8 * s, false); } Call::Gutter => { noise("aww", at, 30.0, 0.7 * s, false); } _ => {} } log(&format!("{c:?}, card {:?} = {}", m.g.card.rolls, m.g.card.now())); m.cheered = false; }
                Do::Clear(f) => h.kits[lane].clean(f),
                Do::NewGame => {} Do::Leave => { let c = m.g.dark(); m.end(); h.kits[lane].ball_waits(true); if h.kits[lane].up != [true; 10] || h.kits[lane].shot.is_some() { h.kits[lane].clean(true); } after = Instant::now(); let _ = c; log("he leaves the lane"); continue }
                Do::Nothing => {}
            }
            for q in &CHEERS { clip::ready(joaat(q.0)); } let g = &m.g; let (step, t) = (g.step, g.t); let mut lost = false;
            if let Some(th) = m.th.as_mut() { if th.bad { lost = true; } else if ready { match step {
                Step::Dark if m.g.after() => {}
                Step::Dark | Step::Aim | Step::Power => { th.u = g.from + th.x; th.colour = g.colour; if m.colour != g.colour { m.colour = g.colour; erase(&mut th.ball, false); } if let Some(b) = th.pose(0.0) { th.hold(b, rolled(0.0), 60); } }
                Step::Swing => { if let Some(b) = th.pose(t.min(swing::RELEASE)) { th.hold(b, rolled(t), 60); } m.let_go = Instant::now(); }
                Step::Roll => { let s = g.shot.as_ref(); if h.kits[lane].shot.is_none() { if let Some(s) = s { m.let_go = Instant::now() - Duration::from_secs_f32(t); h.kits[lane].send(s.clone(), m.let_go); m.rolling = noise("roll", on_lane(lane, 0.0, 3.0, 0.1), 26.0, 0.5 * set.sound, true); noise("shoe", on_lane(lane, 0.2, -0.3, 0.1), 16.0, 0.4 * set.sound, false); } } if swing::RELEASE + t < swing::DONE { th.pose(swing::RELEASE + t); }
                    if let Some(s) = s { match pins::when(&s.ball, t) { Some(p) => { let e = (1.0 - t / 0.12).clamp(0.0, 1.0); let l = th.last; let b: V = std::array::from_fn(|i| p.at[i] + (l[i] - p.at[i]) * e * 0.5); th.hold(b, p.turn, 60); } None => erase(&mut th.ball, false) } if m.rolling > 0 && t > s.at { unsafe { audioStop(m.rolling); } m.rolling = 0; } } }
                Step::Cheer | Step::Over => { if !m.cheered { let q = match g.call { Some(Call::Strike | Call::Spare) => 0, Some(Call::Gutter) => 1, _ => 2 }; let (a, b) = CHEERS[q]; if clip::ready(joaat(a)) { m.cheered = true; th.loose(); clip::end(me, joaat(POSE.0), joaat(POSE.1), 0.25); erase(&mut th.ball, false); let k = g.card.rolls.len() % b.len(); clip::play(me, joaat(a), joaat(b[k]), clip::How { flags: clip::NO_SOLID | clip::NO_PHYSICS, into: 0.25, out: 0.3, ..Default::default() }); } } }
                _ => {} } } }
            if lost { log("he cannot bowl just now"); m.end(); after = Instant::now(); continue }
            if !matches!(step, Step::Away | Step::Done) && m.th.is_some() { deaf(); m.camera(); if set.lamps > 0.0 && (matches!(step, Step::Cheer | Step::Over) || m.g.after()) { let y = m.him(); for (u, dy, h, n) in [(1.15f32, 2.1f32, 2.1f32, 24.0f32), (-0.9, 1.5, 1.7, 13.0)] { let w = world(on_lane(lane, m.g.from + 0.15 + u, y + dy, h)); call(LIGHT, &[xy(w), f(w[2]), 255, 226, 206, f(4.2), f(n * set.lamps)]); } } } let k = m.g.dark(); if view { m.draw(&set); } if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k * 255.0) as u32) } } h.mine = Some(m);
        } else {
            let k = after.elapsed().as_secs_f32(); if k < 0.4 && view { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, ((1.0 - k / 0.4) * 255.0) as u32) } } if in_ { for q in &CHEERS { clip::ready(joaat(q.0)); } } let free = !gone && view && after.elapsed().as_millis() > 1200 && in_ && open && !yes(ANY, &[me.0, me.1, 0]);
            // a lane nobody plays on, the nearest: he stands behind its approach or on it
            let lane = if free { (0..8).filter(|&l| !SELF[..set.bowlers.min(SELF.len())].contains(&l)).map(|l| (l, (feet[0] - LANES[l].x).abs())).filter(|q| q.1 < 0.95 && feet[1] > 202.2 && feet[1] < 208.8).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0) } else { None };
            let want: Vec<(u8, String)> = lane.map(|l| (1, format!("Bowl on lane {}", l + 1))).into_iter().collect(); let hit = h.prompts.step(&want) == 1; if let Some(l) = ask.or(if hit { lane } else { None }) { let l = l.min(7); h.prompts.clear(); seed = seed.wrapping_mul(33).wrapping_add(11); h.kits[l].clean(true); let mut m = Mine::new(me, [LANES[l].x, 204.2, FLOOR], l, h.kits[l].colour, seed); m.g.busy = CYCLE; log(&format!("he bowls on lane {}", l + 1)); h.mine = Some(m); }
        }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); let n = h.standing(); let s: Vec<String> = h.souls.iter().map(|q| format!("{:?}", q.life)).collect(); log(&format!("{n} pieces, people {people} {s:?}, him {:.2} {:.2} {:.2}, guests' games {:?}, his {:?}", feet[0], feet[1], feet[2], h.duties.iter().map(|u| (u.lane + 1, u.step, u.card.now())).collect::<Vec<_>>(), h.mine.as_ref().map(|m| (m.g.step, m.g.t, m.g.card.now())))); }
    }
}
/// Light where people stand and play: (x, d, height, reach, how much, colour).
/// In the evening the lamps before the masks take the colours of the strips instead of a cold white.
const PARTY: [[u64; 3]; 4] = [[64, 196, 255], [255, 56, 168], [150, 84, 255], [64, 196, 255]];
const SOFT: [(f32, f32, f32, f32, f32, [u64; 3]); 11] = [(-21.0, 218.0, 3.7, 9.0, 12.0, [255, 214, 236]), (-25.3, 212.0, 3.6, 8.5, 11.0, [236, 214, 255]), (-24.0, 223.2, 3.3, 7.5, 11.0, [255, 224, 206]), (-17.8, 224.0, 3.3, 7.5, 10.0, [232, 226, 255]), (-19.2, 210.6, 3.2, 7.0, 10.0, [255, 222, 196]), (-20.0, 203.0, 3.5, 8.0, 11.0, [255, 226, 204]), (-27.2, 201.6, 3.6, 8.0, 11.0, [255, 224, 214]), (-33.4, 202.6, 3.5, 8.0, 10.0, [255, 216, 224]), (-40.9, 202.8, 3.4, 6.5, 9.0, [255, 206, 214]), (-32.0, 206.2, 3.6, 7.0, 8.0, [255, 232, 214]), (-37.0, 206.2, 3.6, 7.0, 8.0, [255, 232, 214])];
/// Glad, and not so glad.
const CHEERS: [(&str, &[&str]); 3] = [("ambient@scenarios@stand@cheer@male_a@average@idles@idle_med", &["idle_f", "idle_d"]), ("gameplay@gestures@amb@male@common@standing", &["m_desp_punct_fronthigh_lr_002", "m_desp_punct_frontmid_lr_001"]), ("ambient@scenarios@stand@cheer@male_a@average@base", &["base"])];
fn watched_run() -> bool { std::fs::read_to_string(mods().join("LegendaryWatch.txt")).is_ok_and(|s| s.trim_start().starts_with("on")) }
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

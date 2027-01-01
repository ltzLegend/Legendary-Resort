//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::{hud_rows::*, plan::*, room};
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
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryArcade99 {s}")) { unsafe { logLine(c.as_ptr()) } } }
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
/// "pool/..." and "lanes/..." lie in folders of their own, all others with the arcade's.
fn noise(name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let mut p = mods().join("Standing41D").join("sounds"); if name.starts_with("pool/") || name.starts_with("lanes/") { for q in name.split('/') { p.push(q); } } else { p.push("arcade"); p.push(name.replace('/', "_")); } p.set_extension("wav"); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
/// A noise that goes on, louder or softer.
struct Hum { name: &'static str, at: V, range: f32, full: f32, id: i32, gain: f32, sent: f32 }
impl Hum { fn new(name: &'static str, at: V, range: f32, full: f32) -> Hum { Hum { name, at, range, full, id: 0, gain: 0.0, sent: -1.0 } }
    fn step(&mut self, want: f32, dt: f32) { let want = want * self.full; self.gain += (want - self.gain).clamp(-dt * 0.8, dt * 0.8); if self.gain > 0.005 && self.id <= 0 { self.id = noise(self.name, self.at, self.range, self.gain.max(0.01), true); self.sent = self.gain; } else if self.id > 0 { if self.gain <= 0.004 && want <= 0.0 { self.end(); } else if (self.gain - self.sent).abs() > 0.012 { self.sent = self.gain; unsafe { audioVolume(self.id, self.gain); } } } }
    fn end(&mut self) { if self.id > 0 { unsafe { audioStop(self.id); } } self.id = 0; self.gain = 0.0; self.sent = -1.0; } }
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
/// A pool table: the game's own, with the cloth and the frame made for the penthouse.
const TABLE: [u64; 3] = [0x301C91A7E61709BC, 0x1C6824BDC4969C53, 0x73529F0247A015A3];
// ---- the camera
#[derive(Clone, Copy, PartialEq, Debug)] struct View { eye: V, aim: V, fov: f32 }
fn camera(cam: &mut u64, v: View) { let (e, a) = (world(v.eye), world(v.aim)); if *cam == 0 { let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(v.fov), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return } *cam = c; call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 0, 0, 1, 0, 0]); return } call(CAM_PUT, &[*cam, xy(e), f(e[2])]); call(CAM_AIM, &[*cam, xy(a), f(a[2])]); call(CAM_FOV, &[*cam, f(v.fov)]); }
fn cam_off(cam: &mut u64, ms: u64) { if *cam != 0 && yes(CAM_IS, &[*cam]) { call(CAM_SHOW, &[0, (ms > 0) as u64, ms, 1, 0, 0]); call(CAM_END, &[*cam, 0]); } *cam = 0; }
// ---- things turned freely, and figures whose hands are on the controls
fn have(key: u64) -> bool { if yes(LOADED, &[key]) { return true } call(REQUEST, &[key, 0]); false }
#[path = "../../spa/src/clip.rs"] mod clip;
#[repr(C)] #[derive(Clone, Copy, Default)] struct Mouse { size: u32, x: f32, y: f32, inside: i32, buttons: u32, wheel: i32 }
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" { fn pedBoneRotationSet(p: Who, tag: i32, x: f32, y: f32, z: f32) -> i32; fn pedBoneRotationClear(p: Who, tag: i32); fn drawLine(x: f32, y: f32, u: f32, v: f32, width: f32, c: u32); fn getMouseState(out: *mut Mouse) -> i32; }
const TILT: u64 = 0x0121BBE16337CEB2; const BONE_PLACE: u64 = 0xCB97E35A7D305AF1; const TURN_OF: u64 = 0x8D09B8C0C54C5889; const NUMBER: u64 = 0x3893EDB145357016; const ON_SCREEN: u64 = 0x3374F13934AF2850; const WALK_TO: u64 = 0x1FBF2ED19E1C9F48; const TURN_TO: u64 = 0x6780E0C26C46C5C8;
fn point(r: [u64; 2]) -> Option<V> { let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
/// The number under which the turning of a joint is asked for.
const fn elf(name: &[u8]) -> i32 { let mut h = 0u32; let mut i = 0; while i < name.len() { h = (h << 4).wrapping_add(name[i].to_ascii_uppercase() as u32); let g = h & 0xF000_0000; if g != 0 { h ^= g >> 24; } h &= !g; i += 1; } (h % 0xFE8F + 0x170) as i32 }
const TAGS: [i32; 21] = { let mut o = [0; 21]; let mut i = 0; while i < 21 { o[i] = elf(body::CALLED[i].as_bytes()); i += 1; } o };
static SAY: AtomicBool = AtomicBool::new(false); fn said() -> bool { SAY.load(Relaxed) }
fn soft(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// A direction of the house in the world.
fn dir(v: V) -> V { [C * v[0] - S * v[1], -S * v[0] - C * v[1], v[2]] }
/// A turn about an axis of a cabinet's frame (x, d, z), degrees, positive as ARCADE-99 counts them.
fn spun(axis: V, deg: f32) -> body::M { let u = body::norm(axis); let (s, c) = deg.to_radians().sin_cos(); std::array::from_fn(|i| { let q = body::ONE[i]; body::add(body::add(body::mul(q, c), body::mul(body::cross(u, q), s)), body::mul(u, body::dot(u, q) * (1.0 - c))) }) }
fn yaw(deg: f32) -> body::M { body::about(2, deg) }
/// Put somewhere and turned: `m` in the frame of the house; the models' own y runs against d.
fn put(e: Id, at: V, m: &body::M) {
    let w = world(at); let ax = [dir(m[0]), body::mul(dir(m[1]), -1.0), dir(m[2])]; let (pitch, roll, turn) = (ax[1][2].clamp(-1.0, 1.0).asin(), (-ax[0][2]).atan2(ax[2][2]), (-ax[1][0]).atan2(ax[1][1]));
    call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(TILT, &[e.0, e.1, f(pitch) | f(roll) << 32, f(turn), 2, 1]);
}
struct Part { p: Piece, now: Option<(Id, V, body::M)> }
impl Part {
    fn set(&mut self, at: V, m: &body::M) { if !self.p.standing() { return } if let Some((e, a, q)) = &self.now { if *e == self.p.id && (0..3).all(|i| (a[i] - at[i]).abs() < 2e-5) && (0..3).all(|i| (0..3).all(|k| (q[i][k] - m[i][k]).abs() < 1e-4)) { return } } put(self.p.id, at, m); self.now = Some((self.p.id, at, *m)); }
    fn see(&mut self, on: bool) { self.p.show(on); }
}
fn quiet(e: Id) { call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); }
fn show_(e: Id, on: bool) { call(DISPLAY, &[e.0, e.1, on as u64]); }
/// The game's still pose of somebody who stands with a ball; every joint is turned from there.
const POSE: (&str, &str) = ("gameplay@sports@basketball@proto@loco@idle", "idle");
struct Figure { who: Id, foot: V, look: [f32; 2], rest: Option<body::Rest>, since: Instant, begun: bool, bad: bool, began: Option<Instant>, left: f32, on: [bool; 21] }
impl Figure {
    fn stand(who: Id, foot: V, look: [f32; 2]) -> Figure { let l = look[0].hypot(look[1]).max(1e-3); let g = Figure { who, foot, look: [look[0] / l, look[1] / l], rest: None, since: Instant::now(), begun: false, bad: false, began: None, left: 1.0, on: [false; 21] }; let Id(a, b) = who; call(CLEAR, &[a, b, 1, 0]); quiet(who); g.place([0.0; 3]); clip::ready(joaat(POSE.0)); g }
    fn right(&self) -> [f32; 2] { [-self.look[1], self.look[0]] }
    /// A place of the house as he sees it: to his right, ahead, over his soles. And a direction.
    fn mine(&self, p: V) -> body::P { self.way([p[0] - self.foot[0], p[1] - self.foot[1], p[2] - self.foot[2]]) }
    fn way(&self, v: V) -> body::P { let r = self.right(); [v[0] * r[0] + v[1] * r[1], v[0] * self.look[0] + v[1] * self.look[1], v[2]] }
    /// And back: a place in his frame, in the house.
    fn there(&self, p: body::P) -> V { let r = self.right(); [self.foot[0] + p[0] * r[0] + p[1] * self.look[0], self.foot[1] + p[0] * r[1] + p[1] * self.look[1], self.foot[2] + p[2]] }
    fn place(&self, moved: body::P) { let p = self.there([moved[0], moved[1], 1.0 + moved[2]]); let w = world(p); let Id(a, b) = self.who; call(SET_POS, &[a, b, xy(w), f(w[2]), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading(self.look))]); }
    fn ready(&mut self) -> bool {
        if self.bad { return false } if self.rest.is_some() { return true } let Id(a, b) = self.who; let (d, c) = (joaat(POSE.0), joaat(POSE.1)); let ms = self.since.elapsed().as_millis(); if ms > 6000 { self.bad = true; log("somebody does not take the pose"); return false }
        if !clip::ready(d) { return false } if !self.begun { self.begun = true; self.since = Instant::now(); clip::play(self.who, d, c, clip::How { flags: clip::LOOP | clip::NO_SOLID | clip::NO_PHYSICS, upper: false, into: 0.12, out: 0.25, from: 0.0, pace: 0.0, ms: -1 }); return false }
        // the pose has settled: every joint is read once
        self.place([0.0; 3]); if ms < 650 { return false } let h = heading(self.look); let (s, k) = h.sin_cos(); let foot = world(self.foot); let mut r = body::Rest { at: [[0.0; 3]; 21], ax: [body::ONE; 21] };
        for i in 0..21 { let n = raw(NUMBER, &[a, b, joaat(body::CALLED[i])]).map_or(-1, |r| r[0] as i32); if n < 0 { log(&format!("no joint {}", body::CALLED[i])); self.bad = true; return false } let (Some(p), Some(t)) = (raw(BONE_PLACE, &[a, b, n as u32 as u64]).and_then(point), raw(TURN_OF, &[a, b, n as u32 as u64, 0, 2]).and_then(point)) else { self.bad = true; return false };
            let d = [p[0] - foot[0], p[1] - foot[1], p[2] - foot[2]]; r.at[i] = [d[0] * k + d[1] * s, -d[0] * s + d[1] * k, d[2]]; r.ax[i] = body::both(&body::both(&body::about(2, (t[2] - h).to_degrees()), &body::about(0, t[0].to_degrees())), &body::about(1, t[1].to_degrees())); }
        if !(0.78..1.12).contains(&r.at[0][2]) || r.at[0][0].hypot(r.at[0][1]) > 0.35 { if ms < 3200 { return false } log(&format!("a pose that cannot be: hips {:?}", r.at[0])); self.bad = true; return false }
        if said() { log(&format!("pose: hips {:.2?} head {:.2?} right hand {:.2?} left hand {:.2?}", r.at[0], r.at[6], r.at[10], r.at[14])); } self.rest = Some(r); true
    }
    fn act(&mut self, a: &body::Act) {
        let Some(r) = self.rest.as_ref() else { return }; let t = body::turns(r, a); let k = soft(self.began.get_or_insert_with(Instant::now).elapsed().as_secs_f32() / 0.40) * self.left; let w = Who(self.who.0, self.who.1);
        for i in 0..21 { match t[i] { Some(q) => { unsafe { pedBoneRotationSet(w, TAGS[i], q[0] * k, q[1] * k, q[2] * k); } self.on[i] = true; } None => if self.on[i] { unsafe { pedBoneRotationClear(w, TAGS[i]); } self.on[i] = false; } } } self.place(body::mul(a.hips, k));
    }
    /// How far his hands are from where they should be, for the log of a test run.
    fn off(&self, a: &body::Act) -> [f32; 2] { let one = |bone: &str, h: Option<body::Hand>| -> f32 { let Some(h) = h else { return -1.0 }; let Id(x, y) = self.who; let n = raw(NUMBER, &[x, y, joaat(bone)]).map_or(-1, |r| r[0] as i32); let Some(p) = raw(BONE_PLACE, &[x, y, n as u32 as u64]).and_then(point) else { return -2.0 }; let q = self.mine(local(p)); let f_ = body::norm(h.fingers); let w = body::sub(body::sub(h.at, body::mul(f_, body::PALM)), body::mul(body::norm(h.palm), body::SKIN)); body::len(body::sub(q, w)) }; [one("SKEL_R_Hand", a.right), one("SKEL_L_Hand", a.left)] }
    fn joints(&self) -> usize { self.on.iter().filter(|o| **o).count() }
    fn end(&mut self) { unsafe { pedBoneRotationClear(Who(self.who.0, self.who.1), 0); } self.on = [false; 21]; clip::end(self.who, joaat(POSE.0), joaat(POSE.1), 0.3); }
}
/// What a pair of hands does at a machine: pictures of it, in his own frame.
mod hands { use crate::body::*;
    pub fn grip(at: P, palm: P, fingers: P) -> Option<Hand> { Some(Hand { at, palm, fingers }) }
    /// Both hands flat on the sides of a pinball table; a finger that presses takes the hand a little with it.
    pub fn pins(right: P, left: P, flip: [f32; 2], pull: f32, knob: P, sway: f32) -> Act {
        let l = grip([left[0] - 0.006 - 0.012 * flip[0], left[1] - 0.02, left[2] + 0.02], [1.0, 0.0, 0.0], [0.0, 1.0, -0.10]); let away = pull > 0.001;
        let r = if away { grip([knob[0] + 0.02, knob[1] - 0.05 - 0.09 * pull, knob[2] + 0.015], [-0.5, 0.2, -0.85], [-0.35, 0.93, 0.0]) } else { grip([right[0] + 0.006 + 0.012 * flip[1], right[1] - 0.02, right[2] + 0.02], [-1.0, 0.0, 0.0], [0.0, 1.0, -0.10]) };
        Act { hips: [0.02 * sway, 0.05, -0.01], lean: 15.0 + 1.2 * (flip[0] + flip[1]), side: 2.0 * sway, twist: 0.0, eyes: Some([0.0, 33.0]), right: r, left: l, feet: None } }
    /// The left hand round a stick, the right over the buttons.
    pub fn stick(stick: P, tilt: [f32; 2], button: P, press: f32, t: f32) -> Act { Act { hips: [0.0, 0.0, -0.005], lean: 9.0 + 0.8 * (t * 1.3).sin(), side: -1.5 * tilt[0], twist: 0.0, eyes: Some([0.0, 13.0]), left: grip([stick[0] + 0.035 * tilt[0] - 0.01, stick[1] + 0.035 * tilt[1] - 0.045, stick[2] - 0.005], [0.75, 0.25, -0.60], [0.55, 0.83, 0.0]), right: grip([button[0] + 0.01, button[1] - 0.045, button[2] + 0.045 - 0.014 * press], [0.0, 0.10, -1.0], [-0.10, 1.0, 0.10]), feet: None } }
    /// One hand on the mallet, the other one on the edge.
    pub fn mallet(m: P, edge: P, _: f32) -> Act { let far = (m[1] - 0.48).max(0.0); let over = (-m[0]).max(0.0); Act { hips: [m[0] * 0.30, 0.03 + far * 0.18, -0.03 - far * 0.10], lean: 20.0 + far * 60.0 + over * 14.0, side: m[0] * 12.0, twist: 4.0 - m[0] * 16.0 + over * 34.0 + far * 14.0, eyes: Some([-m[0] * 20.0, 34.0]), right: grip([m[0], m[1] - 0.045, m[2] + 0.055], [0.0, -0.55, -0.83], [-0.10 - over * 0.5, 0.83, -0.55]), left: grip([edge[0], edge[1], edge[2] + 0.02], [0.25, 0.20, -0.95], [0.35, 0.93, 0.0]), feet: None } }
    /// A ball between two hands. `up` 0 before the belly … 1 over the forehead, just let go.
    pub fn ball(c: P, up: f32, gone: f32) -> Act { let r = 0.112 + 0.05 * gone; let back = 1.0 - up; let y = c[1] - 0.030 * up; Act { hips: [0.0, 0.0, -0.075 * (up * 3.14159).sin().max(0.0) - 0.015], lean: 5.0 * back - 4.0 * up + back * (95.0 * (c[1] - 0.47).max(0.0) + 48.0 * (1.24 - c[2]).max(0.0)), side: c[0] * 14.0 * back, twist: 0.0, eyes: Some([0.0, 8.0 * back - 15.0]), right: grip([c[0] + r * 0.93, y - 0.01, c[2] - 0.035], [-0.95, 0.10 + 0.25 * up, 0.15], [-0.05, 0.55 * back + 0.15, 0.75 * up + 0.35]), left: grip([c[0] - r * 0.93, y - 0.01, c[2] - 0.035], [0.95, 0.10 + 0.25 * up, 0.15], [0.05, 0.55 * back + 0.15, 0.75 * up + 0.35]), feet: None } }
    /// He sits low, both hands on the wheel, the feet on the pedals.
    pub fn wheel(hips: P, rim: [P; 2], turn: f32, gas: f32, brake: f32, feet: [P; 2]) -> Act { let (s, c) = turn.clamp(-46.0, 46.0).to_radians().sin_cos(); let round = |p: P| { let m = mixp(rim[0], rim[1], 0.5); let d = sub(p, m); [m[0] + d[0] * c, m[1] - d[0].abs() * 0.0 - 0.42 * d[0] * s, m[2] + 0.90 * d[0] * s] }; let (r, l) = (round(rim[0]), round(rim[1]));
        Act { hips, lean: 17.0, side: turn * 0.045, twist: 0.0, eyes: Some([turn * 0.03, 2.0]), right: grip([r[0] + 0.012, r[1] - 0.012, r[2]], [-0.80, 0.55, -0.1], [-0.25 + 0.3 * s, 0.35, 0.85]), left: grip([l[0] - 0.012, l[1] - 0.012, l[2]], [0.80, 0.55, -0.1], [0.25 + 0.3 * s, 0.35, 0.85]), feet: Some([([feet[0][0], feet[0][1] - 0.06, feet[0][2] + 0.065 - 0.02 * gas], -22.0 + 16.0 * gas), ([feet[1][0], feet[1][1] - 0.06, feet[1][2] + 0.065 - 0.02 * brake], -22.0 + 16.0 * brake)]) } }
    /// On the dance floor: where each foot is (a column 0..3, or 4 the middle) and since when; the whole body keeps the beat.
    pub fn dance(feet: [(u8, f32); 2], beat: f32, rise: f32) -> Act {
        let home = [[0.10, 0.0], [-0.10, 0.0]]; let at = |c: u8| match c { 0 => [-0.41, 0.0], 1 => [0.0, 0.40], 2 => [0.0, -0.40], 3 => [0.41, 0.0], _ => [0.0, 0.0] }; let mut q = [([0.0f32; 3], 0.0f32); 2]; let mut mid = [0.0f32; 2];
        for i in 0..2 { let (c, t) = feet[i]; let go = (t / 0.10).clamp(0.0, 1.0); let back = ((t - 0.42) / 0.22).clamp(0.0, 1.0); let k = if c > 3 { 0.0 } else { go * go * (3.0 - 2.0 * go) * (1.0 - back * back * (3.0 - 2.0 * back)) }; let a = at(c); let s = if i == 0 { 1.0 } else { -1.0 }; let lift = if c > 3 { 0.0 } else { (go * 3.1416).sin().max(0.0) * 0.07 + (back * 3.1416).sin().max(0.0) * 0.05 }; let p = [home[i][0] + (a[0] + if c == 1 || c == 2 { 0.05 * s } else { 0.0 } - home[i][0]) * k, a[1] * k]; q[i] = ([p[0], p[1], 0.088 + rise + lift], 14.0 * k * (1.0 - go).max(0.0) + 10.0 * lift / 0.07); mid = [mid[0] + p[0] * 0.5, mid[1] + p[1] * 0.5]; }
        let b = (beat * std::f32::consts::TAU).cos(); let half = (beat * std::f32::consts::PI).sin(); Act { hips: [mid[0] * 0.72 + 0.018 * half, mid[1] * 0.62, rise - 0.055 + 0.020 * b], lean: 6.0 - mid[1] * 14.0 + 1.5 * b, side: mid[0] * 14.0 + 3.0 * half, twist: 5.0 * half, eyes: Some([0.0, 6.0]), right: grip([0.36 + mid[0] * 0.5, 0.20 + 0.05 * half, 1.08 + rise + 0.045 * b], [-0.7, 0.1, -0.5], [-0.15, 0.95, 0.25]), left: grip([-0.36 + mid[0] * 0.5, 0.20 - 0.05 * half, 1.08 + rise + 0.045 * b], [0.7, 0.1, -0.5], [0.15, 0.95, 0.25]), feet: Some(q) } }
}
// ---- the machines and their loose parts
use crate::{body, canvas::{self, Canvas, Shape}, claw, dance, hockey, hoops, pinball, race, retro};
/// Where the parts of a machine are in LOOSE.
struct Where { pin: [[usize; 4]; 3], race: [[usize; 4]; 2], hoop: [[usize; 4]; 2], bridge: usize, carriage: usize, head: usize, finger: [usize; 3], prize: [usize; 9], stick: usize, release: usize, pad: [[usize; 4]; 2], note: [[usize; 4]; 2], mallet: [usize; 2], puck: usize }
impl Where { fn new() -> Where { let ix = |t: String| LOOSE.iter().position(|q| q.0 == t).unwrap_or_else(|| { log(&format!("no part {t}")); 0 }); Where {
    pin: std::array::from_fn(|i| ["flip_l", "flip_r", "pull", "ball"].map(|p| ix(format!("pin_{p}_{}", i + 1)))), race: [193, 194].map(|n| ["wheel", "gear", "throttle", "brake"].map(|p| ix(format!("play_{n}_{p}")))), hoop: [195, 196].map(|n| ["basket", "ball_0", "ball_1", "ball_2"].map(|p| ix(format!("play_{n}_{p}")))),
    bridge: ix("play_197_bridge".into()), carriage: ix("play_197_carriage".into()), head: ix("play_197_head".into()), finger: std::array::from_fn(|i| ix(format!("play_197_finger_{i}"))), prize: std::array::from_fn(|i| ix(format!("play_197_prize_{i}"))), stick: ix("play_197_stick".into()), release: ix("play_197_release".into()),
    pad: ["R", "L"].map(|s| std::array::from_fn(|c| ix(format!("play_199_{s}{c}")))), note: ["R", "L"].map(|s| std::array::from_fn(|c| ix(format!("play_199_{s}_note{c}")))), mallet: [ix("play_200_south".into()), ix("play_200_north".into())], puck: ix("play_200_puck".into()) } } }
/// One of the arcade's noises: which, where, how loud.
type Said = Vec<(&'static str, V, f32)>;
struct Machines { w: Where, parts: Vec<Part>, /** more arrows for the dance floor: deck, column, two of them */ more: Vec<Part>, pins: [pinball::Table; 3], over: [f32; 3], rink: hockey::Rink, cages: [hoops::Cage; 2], crane: claw::Crane, tilt: [f32; 2], pushed: f32, floors: [dance::Floor; 2], steer: [f32; 2], pedals: [[f32; 2]; 2], pick: u32 }
fn songs() -> &'static [dance::Song] { &SONGS }
include!("songs.in");
impl Machines {
    fn new() -> Machines { let w = Where::new(); let note = LOOSE[w.note[0][0]].1; Machines { parts: LOOSE.iter().map(|q| Part { p: Piece::turned(q.1, q.2, q.3, 40, true), now: None }).collect(), more: (0..16).map(|k| { let (i, c) = (k / 8, k / 2 % 4); let q = LOOSE[w.note[i][c]]; Part { p: Piece::turned(note, q.2, q.3, 30, false), now: None } }).collect(), w, pins: [11, 23, 37].map(pinball::Table::new), over: [0.0; 3], rink: hockey::Rink::new(5, [0.45, 0.45]), cages: [hoops::Cage::new(), hoops::Cage::new()], crane: claw::Crane::new(77), tilt: [0.0; 2], pushed: 0.0, floors: [dance::Floor::new(SONGS[0], false), dance::Floor::new(SONGS[0], false)], steer: [0.0; 2], pedals: [[0.0; 2]; 2], pick: 0 } }
    fn keep(&mut self, most: usize) -> usize { let mut n = 0; for p in self.parts.iter_mut().chain(&mut self.more) { if n < most && p.p.keep() { n += 1; } } n }
    fn standing(&self) -> usize { self.parts.iter().chain(&self.more).filter(|p| p.p.standing()).count() }
    fn end(&mut self) { for p in self.parts.iter_mut().chain(&mut self.more) { p.p.end(); p.now = None; } }
    fn any(&mut self, n: u32) -> u32 { self.pick = self.pick.wrapping_mul(1664525).wrapping_add(1013904223); (self.pick >> 16) % n }
    // each machine: its parts where its game has them
    fn draw_pin(&mut self, i: usize) { let w = self.w.pin[i]; let t = &self.pins[i]; let d = PIN_D[i]; let (tl, tr, pull, p, see) = (t.turn[0], t.turn[1], t.pull, t.p, !matches!(t.ball, pinball::Ball::Gone(_)) && !t.over); for (k, turn) in [(0usize, -tl), (1, tr)] { let at = LOOSE[w[k]].2; self.parts[w[k]].set(at, &yaw(turn)); } let q = LOOSE[w[2]].2; self.parts[w[2]].set([q[0] + 0.091 * pull, q[1], q[2]], &yaw(0.0)); self.parts[w[3]].see(see); if see { self.parts[w[3]].set([-27.369 - p[0], d + p[1], 5.365], &yaw(0.0)); } }
    fn draw_rink(&mut self) { for i in 0..2 { let m = self.rink.men[i].at; self.parts[self.w.mallet[i]].set([RINK[0] + m[0], RINK[1] + m[1], FLOOR + 0.786], &yaw(0.0)); } let see = self.rink.there(); let p = self.rink.puck; let k = self.w.puck; self.parts[k].see(see); if see { self.parts[k].set([RINK[0] + p[0], RINK[1] + p[1], FLOOR + 0.799], &yaw(self.rink.turn.to_degrees())); } }
    fn draw_cage(&mut self, i: usize) { let w = self.w.hoop[i]; let c = &self.cages[i]; let o = [HOOP_X[i], 227.46]; let b = c.basket; let balls = c.balls; self.parts[w[0]].set([o[0] + b, o[1] + 0.624, FLOOR + 1.989], &yaw(0.0)); for k in 0..3 { let q = balls[k]; self.parts[w[1 + k]].set([o[0] + q.p[0], o[1] + q.p[1], FLOOR + q.p[2]], &spun([1.0, 0.0, 0.0], q.turn.to_degrees())); } }
    fn draw_crane(&mut self) {
        let c = self.crane.clone(); let o = CLAW; let [x, d, z] = c.at; let sw = body::both(&spun([0.0, 1.0, 0.0], c.swing[0]), &spun([1.0, 0.0, 0.0], -c.swing[1])); let w = &self.w; let (bridge, carriage, head, finger, prize, stick, release) = (w.bridge, w.carriage, w.head, w.finger, w.prize, w.stick, w.release);
        self.parts[bridge].set([o[0] + x, o[1], FLOOR + 1.907], &yaw(0.0)); self.parts[carriage].set([o[0] + x, o[1] + d, FLOOR + 1.832], &yaw(0.0)); let h = [o[0] + x, o[1] + d, FLOOR + z]; self.parts[head].set(h, &sw);
        for i in 0..3 { let (q, a) = claw::Crane::finger(i); let q = body::by(&sw, q); self.parts[finger[i]].set(body::add(h, q), &body::both(&sw, &body::both(&yaw(a), &spun([0.0, 1.0, 0.0], c.fingers)))); }
        for i in 0..9 { let p = c.prizes[i]; let see = p.p[2] > 0.0; self.parts[prize[i]].see(see); if see { let held = p.on == claw::On::Held; let at = if held { body::add(h, body::by(&sw, [0.0, 0.0, -claw::REACH])) } else { [o[0] + p.p[0], o[1] + p.p[1], FLOOR + p.p[2]] }; let m = if held { body::both(&sw, &yaw(p.turn)) } else { yaw(p.turn) }; self.parts[prize[i]].set(at, &m); } }
        let q = LOOSE[stick].2; self.parts[stick].set(q, &body::both(&spun([0.0, 1.0, 0.0], 15.0 * self.tilt[0]), &spun([1.0, 0.0, 0.0], -15.0 * self.tilt[1]))); let q = LOOSE[release].2; self.parts[release].set([q[0], q[1], q[2] - 0.007 * self.pushed], &yaw(0.0));
    }
    fn draw_floor(&mut self, i: usize) {
        let g = self.floors[i].clone(); for c in 0..4 { let k = self.w.pad[i][c]; let q = LOOSE[k].2; let down = if g.pads[c] < 0.16 { 0.010 } else { 0.0 }; self.parts[k].set([q[0], q[1], q[2] - down], &yaw([-180.0, -90.0, 90.0, 0.0][c])); }
        let mut used = [0usize; 4]; let mut list: Vec<(u8, f32)> = g.board().collect(); list.sort_by(|a, b| b.1.total_cmp(&a.1)); let turn = [90.0, 0.0, -180.0, -90.0];
        for (c, h) in list { let c = c as usize; let n = used[c]; if n > 2 { continue } used[c] += 1; let q = LOOSE[self.w.note[i][c]].2; let p = if n == 0 { &mut self.parts[self.w.note[i][c]] } else { &mut self.more[i * 8 + c * 2 + n - 1] }; p.see(true); p.set([q[0], q[1], FLOOR + 0.875 + 0.948 * h.min(1.05)], &body::both(&yaw(-90.0), &spun([0.0, 1.0, 0.0], turn[c]))); }
        for c in 0..4 { for n in used[c]..3 { let p = if n == 0 { &mut self.parts[self.w.note[i][c]] } else { &mut self.more[i * 8 + c * 2 + n - 1] }; p.see(false); } }
    }
    fn draw_race(&mut self, i: usize) { let w = self.w.race[i]; let (s, p) = (self.steer[i], self.pedals[i]); self.parts[w[0]].set(LOOSE[w[0]].2, &spun([0.0, -0.905, 0.425], 104.0 * s)); for k in 0..2 { let q = LOOSE[w[2 + k]].2; self.parts[w[2 + k]].set([q[0], q[1], q[2] - 0.029 * p[k]], &yaw(0.0)); } }
    // and a step of each game; what is to be heard comes back
    fn run_pin(&mut self, i: usize, dt: f32, flip: [bool; 2], pull: bool, nudge: f32) -> (Said, Vec<pinball::Heard>) { use pinball::Heard::*; let mut v = vec![]; self.pins[i].step(dt, flip, pull, nudge, |h| v.push(h)); let at = [-27.85, PIN_D[i], 5.45]; let k = self.any(3); let s = v.iter().filter_map(|h| Some(match h { Pull => ("pinball/pull", at, 0.5), Go(p) => ("pinball/release", at, 0.4 + 0.5 * p.min(1.0)), Flip(_) => ("pinball/flipper_up", at, 0.60), Drop(_) => ("pinball/flipper_down", at, 0.35), Bumper(_) => (["pinball/bumper_1", "pinball/bumper_2", "pinball/bumper_3"][k as usize], at, 0.80), Sling(_) => ("pinball/slingshot", at, 0.65), Wall(p) if *p > 0.25 => ("hockey/rail_1", at, 0.10 + 0.15 * p.min(1.0)), Post => ("pinball/target", at, 0.45), Lane(_) => ("pinball/rollover", at, 0.60), Drain => ("pinball/drain", at, 0.70), Extra => ("pinball/extra_ball", at, 0.80), Jackpot => ("pinball/jackpot", at, 0.95), Over => ("retro/game_over", at, 0.50), _ => return None })).collect(); self.draw_pin(i); (s, v) }
    fn run_rink(&mut self, dt: f32, hands: [Option<[f32; 2]>; 2]) -> (Said, Vec<hockey::Heard>) { use hockey::Heard::*; let mut v = vec![]; self.rink.step(dt, hands, |h| v.push(h)); let at = |p: [f32; 2]| [RINK[0] + p[0], RINK[1] + p[1], 5.3]; let k = self.any(2) as usize; let s = v.iter().filter_map(|h| Some(match h { Hit(p, q) => (if *p > 0.35 { "hockey/hard" } else { "hockey/soft" }, at(*q), 0.35 + 0.65 * p), Band(p, q) => (["hockey/rail_1", "hockey/rail_2"][k], at(*q), 0.20 + 0.60 * p), Goal(_) => ("hockey/goal_horn", at([0.0; 2]), 0.80), Won(_) => ("hockey/win", at([0.0; 2]), 0.80), Drop => ("hockey/soft", at([0.0; 2]), 0.30) })).collect(); self.draw_rink(); (s, v) }
    fn run_cage(&mut self, i: usize, dt: f32, aim: f32, press: bool, holds: V) -> (Said, Vec<hoops::Heard>) { use hoops::Heard::*; let mut v = vec![]; self.cages[i].step(dt, aim, press, holds, |h| v.push(h)); let at = [HOOP_X[i], 227.9, 6.2]; let k = self.any(3) as usize; let s = v.iter().map(|h| match h { Net(_) => (["hoops/swish_1", "hoops/swish_2", "hoops/swish_3"][k], at, 0.90), Rim(p) => (["hoops/rim_1", "hoops/rim_2", "hoops/rim_3"][k], at, 0.25 + 0.60 * p), Board(p) => (["hoops/board_1", "hoops/board_2"][k % 2], at, 0.25 + 0.55 * p), Floor(p) => ("hoops/wood", at, 0.15 + 0.45 * p), Throw => ("lanes/shoe", at, 0.15), Buzzer => ("hoops/buzzer", at, 0.75) }).collect(); self.draw_cage(i); (s, v) }
    fn run_crane(&mut self, dt: f32, stick: [f32; 2], down: bool) -> (Said, Vec<claw::Heard>) { use claw::Heard::*; let mut v = vec![]; self.crane.step(dt, stick, down, |h| v.push(h)); for a in 0..2 { self.tilt[a] += (stick[a] - self.tilt[a]) * (dt * 14.0).min(1.0); } self.pushed += ((down as u8 as f32) - self.pushed) * (dt * 24.0).min(1.0); let at = [CLAW[0], CLAW[1] - 0.1, 5.9]; let s = v.iter().filter_map(|h| Some(match h { Down => ("claw/drop", at, 0.70), Close => ("claw/grab", at, 0.80), Up => ("claw/lift", at, 0.60), Slip => ("claw/slip", at, 0.80), Win => ("claw/win", at, 1.0), Lose => ("claw/lose", at, 0.70), Thud => ("hockey/soft", at, 0.5), _ => return None })).collect(); self.draw_crane(); (s, v) }
    fn run_floor(&mut self, i: usize, dt: f32, pads: [bool; 4], now: Option<f32>, mine: bool) -> (Said, Vec<dance::Heard>) { use dance::{Heard::*, Word}; let mut v = vec![]; self.floors[i].step(dt, pads, now, |h| v.push(h)); let at = [-14.3, DECK[i][1], 5.6]; let s = if mine { v.iter().filter_map(|h| Some(match h { Step(Word::Perfect, _) => ("dance/perfect", at, 0.28), Step(Word::Good, _) => ("dance/good", at, 0.24), Step(Word::Miss, _) => ("dance/miss", at, 0.24), Cheer => ("dance/cheer", at, 0.70), Over => ("lanes/cheer_small", at, 0.60), _ => return None })).collect() } else { vec![] }; self.draw_floor(i); (s, v) }
    fn rest(&mut self) { for i in 0..3 { self.draw_pin(i); } self.draw_rink(); for i in 0..2 { self.draw_cage(i); self.draw_race(i); self.draw_floor(i); } self.draw_crane(); }
}
// ---- the others
const GUESTS: [u64; 14] = [0xD4CB29AF7A2C9401, 0x462CA4008CE9CB29, 0x05FE32FB3876D61D, 0x7059B405E39238C3, 0x9E64B8BEF9416991, 0x37E46824DE0001A9, 0xF383E91505DB5484, 0x14025792E77E3CF0, 0x91D8F38C82134E06, 0xC0234446BB032630, 0xF404154F7CFDECAE, 0x99639DB7E96597F0, 0x5E71AA00C46D8770, 0xFD8BE3600D59CC8B];
const HOUSE: [u64; 2] = [0xD1C2D92A76D4C40C, 0x15351206AFC0F40F];
fn looks(r: Role, i: usize, turn: u32, here: &[u64]) -> u64 { if r == Role::Staff { return HOUSE[turn as usize % 2] } let k = mix(i as u32 + 77, turn) as usize; (0..GUESTS.len()).map(|j| GUESTS[(k + j) % GUESTS.len()]).find(|m| !here.contains(m)).unwrap_or(GUESTS[k % GUESTS.len()]) }
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Change, Going, /** his hands are on a machine: a Figure leads him */ Away }
struct Soul { i: usize, role: Role, key: u64, id: Id, life: Life, since: Instant, rest: Instant, act: &'static str, turn: u32, alpha: i32, bad: u32, tries: u32, /** he has stepped back from his machine */ aside: bool }
impl Soul {
    fn new(i: usize, role: Role, turn: u32) -> Soul { Soul { i, role, key: 0, id: Id::default(), life: Life::None, since: ago(9000), rest: ago(9000), act: "", turn, alpha: 0, bad: 0, tries: 0, aside: false } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); } fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn end(&mut self) { erase(&mut self.id, true); let (b, a) = (self.bad, self.aside); *self = Soul::new(self.i, self.role, self.turn + 1); self.bad = b; self.aside = a; }
    fn spot(&self) -> (V, [f32; 2]) { match self.role { Role::Plays(w) if self.aside => aside(w), Role::Plays(What::Race(i)) => ([SEAT_X[i], 226.865, 4.905], [0.0, 1.0]), Role::Plays(What::Dance(i)) => (DECK[i], [1.0, 0.0]), r => stands(r) } }
    fn begin(&mut self) { self.act = if self.aside { ["stand_cheer_drink", "stand_drink", "stand_cheer"][self.turn as usize % 3] } else { does(self.role, self.turn) }; self.start(); }
    fn start(&mut self) { let (p, l) = self.spot(); let w = world(p); let Id(a, b) = self.id; call(FREEZE, &[a, b, 0]); call(CLEAR, &[a, b, 1, 0]); call(AT_SEAT, &[a, b, joaat(self.act), xy(w), f(w[2]), f(heading(l)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); }
    /// He goes back to his own while nobody looks, or steps aside.
    fn move_to(&mut self, aside: bool) { if self.aside == aside { return } self.aside = aside; if self.id != Id::default() && matches!(self.life, Life::Shown | Life::Away | Life::Change) { let (p, l) = self.spot(); let w = world([p[0], p[1], FLOOR + 1.0]); let Id(a, b) = self.id; call(CLEAR, &[a, b, 1, 0]); call(SET_POS, &[a, b, xy(w), f(w[2]), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading(l))]); self.tries = 0; self.begin(); self.go(Life::Change); } }
    fn at_it(&mut self) -> bool { yes(USING, &[self.id.0, self.id.1, joaat(self.act)]) }
    /// One step; true when somebody was asked for or made in this turn. `here`: the looks of the others.
    fn keep(&mut self, wanted: bool, here: &[u64]) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { self.id = Id::default(); self.end(); return false } if self.bad > 5 { return false } let Id(a, b) = self.id; let (p, l) = self.spot();
        match self.life {
            Life::None => { if !wanted || self.ms() < 200 || self.rest.elapsed().as_millis() < 5000 || !room::room(2) { return false } self.key = looks(self.role, self.i, self.turn, here); call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world([p[0], p[1], FLOOR]); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(l), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryArcade99"); self.rest = Instant::now(); self.go(Life::None); return true }
                self.id = e; call(DISPLAY, &[e.0, e.1, 0]); call(ALPHA, &[e.0, e.1, 0, 0]); call(BLOCK, &[e.0, e.1, 1]); call(TOUCH, &[e.0, e.1, 0, 0, 0]); self.begin(); self.go(Life::Coming); true }
            Life::Coming | Life::Change => { if self.at_it() && self.ms() > 600 { call(FREEZE, &[a, b, 1]); if self.life == Life::Coming { call(DISPLAY, &[a, b, 1]); } self.tries = 0; self.go(Life::Shown); } else if self.ms() > 7500 { log(&format!("{:?} does not begin {}", self.role, self.act)); self.turn += 1; self.tries += 1; if self.tries < 3 { self.begin(); self.go(self.life); } else { self.bad += 1; self.end(); } } false }
            Life::Shown | Life::Away => { if self.alpha < 255 { self.alpha = (self.alpha + 9).min(255); call(ALPHA, &[a, b, self.alpha as u64, 0]); } if !wanted && self.life == Life::Shown { self.go(Life::Going); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 600).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { self.end(); } false }
        }
    }
}
/// A guest at a machine: his hands do what the machine's own brain wants.
struct Duty { role: Role, w: What, fig: Option<Figure>, t: f32, seed: u32, want: [f32; 2], next: f32, tilt: [f32; 2], up: f32, gone: f32, c: V, wait: f32, press: bool }
impl Duty {
    fn new(role: Role, w: What, n: u32) -> Duty { Duty { role, w, fig: None, t: 0.0, seed: 900 + n * 77, want: [0.0; 2], next: 0.0, tilt: [0.0; 2], up: 0.0, gone: 0.0, c: [0.0, -1.10, 1.30], wait: 2.0 + n as f32, press: false } }
    fn chance(&mut self) -> f32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; (self.seed >> 8) as f32 / 16777216.0 }
    fn posed(&self) -> bool { self.fig.as_ref().is_some_and(|g| g.rest.is_some()) }
    fn stop(&mut self, who: Option<&mut Soul>) { if let Some(mut g) = self.fig.take() { g.end(); if let Some(q) = who { if q.life == Life::Away { q.begin(); q.go(Life::Change); } } } }
    /// His hands on it for this picture.
    fn hold(&mut self, m: &mut Machines, dt: f32, sound: f32) {
        self.t += dt; let Some(mut g) = self.fig.take() else { return }; if !g.ready() { self.fig = Some(g); return }
        match self.w {
            What::Pin(i) => { let (flip, pull) = if m.pins[i].over { m.over[i] += dt; if m.over[i] > 5.0 { m.over[i] = 0.0; m.pins[i].again(); } ([false; 2], false) } else { m.pins[i].guess() }; let s = m.run_pin(i, dt, flip, pull, 0.0).0; hear(&s, 0.32 * sound); g.act(&pin_hands(&g, m, i, self.t)); }
            What::Retro(i) => { self.next -= dt; if self.next < 0.0 { let (a, b) = (self.chance(), self.chance()); self.next = 0.18 + 0.7 * a; self.want = [[-1.0, 0.0, 1.0][(b * 2.999) as usize], 0.0]; let c = self.chance(); self.press = c < 0.55; } for a in 0..2 { self.tilt[a] += (self.want[a] - self.tilt[a]) * (dt * 13.0).min(1.0); } let p = if self.press { ((self.t * 21.0).sin() * 0.5 + 0.5) * 1.0 } else { 0.0 }; g.act(&retro_hands(&g, i, self.tilt, p, self.t)); }
            What::Race(i) => { self.next -= dt; if self.next < 0.0 { let (a, b) = (self.chance(), self.chance()); self.next = 0.5 + 1.1 * a; self.want = [(b - 0.5) * 1.1, if a > 0.82 { 1.0 } else { 0.0 }]; } for a in 0..2 { self.tilt[a] += (self.want[a] - self.tilt[a]) * (dt * 3.2).min(1.0); } m.steer[i] = self.tilt[0]; m.pedals[i] = [1.0 - self.tilt[1], self.tilt[1]]; m.draw_race(i); g.act(&race_hands(&g, i, m.steer[i], m.pedals[i])); }
            What::Hockey => { let i = if self.role == Role::Plays(What::Hockey) { 0 } else { 1 }; g.act(&rink_hands(&g, m, i)); }
            What::Hoops(i) => { let c = &m.cages[i]; if !c.playing { self.wait -= dt; if self.wait < 0.0 { self.wait = 7.0; m.cages[i].start(); } } let has = m.cages[i].hand().is_some(); let p = m.cages[i].power; if has && p.is_none() { self.next -= dt; if self.next < 0.0 { let a = self.chance(); self.next = 0.25 + 0.5 * a; self.press = true; let b = self.chance(); self.want = [hoops::RIGHT + (b - 0.5) * 0.30, 0.0]; } } if p.is_some_and(|p| p >= self.want[0]) { self.press = false; } if !has { self.press = false; } let aim = m.cages[i].basket * 0.8; let (s, a) = throw(&mut self.up, &mut self.gone, &mut self.c, m, i, dt, aim, self.press, &g); hear(&s, 0.30 * sound); g.act(&a); }
            _ => {}
        }
        self.fig = Some(g);
    }
}
fn pin_hands(g: &Figure, m: &Machines, i: usize, t: f32) -> body::Act { let d = PIN_D[i]; let q = &m.pins[i]; let k = |i: usize| q.turn[i] / pinball::SWING; hands::pins(g.mine([-27.414, d - 0.379, 5.381]), g.mine([-27.414, d + 0.379, 5.381]), [k(0), k(1)], q.pull, g.mine([-27.211, d - 0.284, 5.365]), (t * 0.9).sin() * 0.6 + if q.nudged > 0.45 { 2.5 } else { 0.0 }) }
fn retro_hands(g: &Figure, i: usize, tilt: [f32; 2], press: f32, t: f32) -> body::Act { let d = RETRO_D[i]; hands::stick(g.mine([-27.972, d + 0.204, 5.631]), tilt, g.mine([-27.972, d - 0.154, 5.541]), press, t) }
fn race_hands(g: &Figure, i: usize, steer: f32, p: [f32; 2]) -> body::Act { let x = SEAT_X[i]; hands::wheel([0.0, 0.05, -0.415], [g.mine([x - 0.201, 227.599, 5.311]), g.mine([x + 0.201, 227.599, 5.311])], steer * 104.0, p[0], p[1], [g.mine([x - 0.126, 227.786, 4.767]), g.mine([x + 0.126, 227.786, 4.767])]) }
fn rink_hands(g: &Figure, m: &Machines, i: usize) -> body::Act { let a = m.rink.men[i].at; let s = if i == 0 { 1.0 } else { -1.0 }; hands::mallet(g.mine([RINK[0] + a[0], RINK[1] + a[1], FLOOR + 0.866]), g.mine([RINK[0] + 0.34 * s, RINK[1] - 1.10 * s, FLOOR + 0.865]), 0.0) }
fn claw_hands(g: &Figure, m: &Machines) -> body::Act { let t = m.tilt; let mut a = hands::stick(g.mine([-19.211, 227.414, 5.500]), [-t[0], t[1]], g.mine([-19.563, 227.414, 5.409]), m.pushed, 0.0); a.eyes = Some([0.0, 8.0]); a }
/// A throw at the basket: hands and ball together. `up`, `gone`, `c`: how high the hands are, how long the ball has left them, where they are.
fn throw(up: &mut f32, gone: &mut f32, c: &mut V, m: &mut Machines, i: usize, dt: f32, aim: f32, press: bool, g: &Figure) -> (Said, body::Act) {
    let (low, high) = ([0.0, -1.115, 1.351], hoops::LAUNCH); let want = if press { 0.72 } else { 0.0 }; if *gone > 0.0 { *gone -= dt; } else { *up += (want - *up).clamp(-dt * 4.2, dt * 4.6); }
    let k = soft(*up); let holds = body::mixp(low, high, k); let (s, v) = m.run_cage(i, dt, aim, press, holds); if v.iter().any(|h| matches!(h, hoops::Heard::Throw)) { *gone = 0.30; *up = 1.0; }
    let ball = m.cages[i].balls.iter().find(|b| matches!(b.on, hoops::On::Hand(_))).map(|b| b.p); let to = match ball { Some(p) => p, None if *gone > 0.0 => [high[0], high[1] + 0.06, high[2] + 0.02], None => [0.0, -1.06, 1.12] }; let f_ = 1.0 - (-dt / if *gone > 0.0 { 0.03 } else { 0.055 }).exp(); *c = body::mixp(*c, to, f_); let o = [HOOP_X[i], 227.46, FLOOR]; let q = g.mine(body::add(o, *c)); (s, hands::ball(q, if *gone > 0.0 { 1.0 } else { k }, if *gone > 0.0 { 1.0 } else { 0.0 }))
}
fn hear(s: &Said, k: f32) { if k > 0.004 { for (n, at, v) in s { noise(n, *at, 11.0, v * k, false); } } }
// ---- his buttons
static KEYS: AtomicU32 = AtomicU32::new(0);
extern "C" fn typed(code: u32, _: u16, _: u8, _: i32, _: i32, _: i32, up: i32) { crate::hands::press(&KEYS, code, up); }
#[derive(Clone, Copy, Default, Debug)] struct Pads { lx: f32, ly: f32, rx: f32, ry: f32, lt: f32, rt: f32, a: bool, b: bool, x: bool, y: bool, lb: bool, rb: bool, up: bool, down: bool, left: bool, right: bool, view: bool, mouse: f32 }
struct Buttons { mouse: Option<f32>, was: Pads, now: Pads, order: Option<(Pads, Instant, f32)> }
impl Buttons {
    fn new() -> Buttons { KEYS.store(0, Release); let all = Pads { a: true, b: true, x: true, y: true, lb: true, rb: true, up: true, down: true, left: true, right: true, view: true, ..Pads::default() }; Buttons { mouse: None, was: all, now: all, order: None } }
    fn read(&mut self, view: bool) {
        self.was = self.now; let mut s = PadState::default(); if view { unsafe { getPadState(&mut s); } } let k = if view { KEYS.load(Acquire) } else { 0 }; use crate::hands as h; let on = |b: u32| k & b != 0; let ax = |v: i16| { let v = (v as f32 / 32767.0).clamp(-1.0, 1.0); if v.abs() < 0.16 { 0.0 } else { (v - 0.16 * v.signum()) / 0.84 } }; let two = |a: bool, b: bool| a as i32 as f32 - b as i32 as f32; let bit = |b: u16| s.buttons & b != 0;
        let mut m = Mouse { size: 24, ..Mouse::default() }; let seen = view && unsafe { getMouseState(&mut m) } != 0; let moved = match (seen, self.mouse) { (true, Some(x)) => (m.x - x).clamp(-0.2, 0.2), _ => 0.0 }; self.mouse = seen.then_some(m.x);
        self.now = Pads { lx: (ax(s.sticks[0]) + two(on(h::GO_RIGHT), on(h::GO_LEFT))).clamp(-1.0, 1.0), ly: (ax(s.sticks[1]) + two(on(h::GO_UP), on(h::GO_DOWN))).clamp(-1.0, 1.0), rx: (ax(s.sticks[2]) + two(on(h::SEE_RIGHT), on(h::SEE_LEFT))).clamp(-1.0, 1.0), ry: (ax(s.sticks[3]) + two(on(h::SEE_UP), on(h::SEE_DOWN))).clamp(-1.0, 1.0), lt: (s.left as f32 / 255.0).max(on(h::LT) as u8 as f32), rt: (s.right as f32 / 255.0).max(on(h::RT) as u8 as f32), a: bit(0x1000) || on(h::A), b: bit(0x2000) || on(h::B), x: bit(0x4000) || on(h::X), y: bit(0x8000) || on(h::Y), lb: bit(0x100) || on(h::LB), rb: bit(0x200) || on(h::RB), up: bit(1) || on(h::UP), down: bit(2) || on(h::DOWN), left: bit(4) || on(h::LEFT), right: bit(8) || on(h::RIGHT), view: bit(0x20) || on(h::VIEW), mouse: moved };
        if let Some((o, t, l)) = self.order { if t.elapsed().as_secs_f32() < l { let n = &mut self.now; n.lx += o.lx; n.ly += o.ly; n.lt = n.lt.max(o.lt); n.rt = n.rt.max(o.rt); n.a |= o.a; n.b |= o.b; n.x |= o.x; n.y |= o.y; n.lb |= o.lb; n.rb |= o.rb; n.up |= o.up; n.down |= o.down; n.left |= o.left; n.right |= o.right; n.view |= o.view; } else { self.order = None; } }
    }
    fn new_(&self, q: impl Fn(&Pads) -> bool) -> bool { q(&self.now) && !q(&self.was) }
    fn side(&self) -> i32 { self.new_(|p| p.right || p.lx > 0.6) as i32 - self.new_(|p| p.left || p.lx < -0.6) as i32 }
    fn across(&self) -> f32 { (self.now.lx + self.now.right as u8 as f32 - self.now.left as u8 as f32).clamp(-1.0, 1.0) }
    fn along(&self) -> f32 { (self.now.ly + self.now.up as u8 as f32 - self.now.down as u8 as f32).clamp(-1.0, 1.0) }
}
/// Controls the game must not hear while he plays.
const DEAF: [u64; 17] = [0x4D8FB4C1, 0xFDA83190, 0x8FD015D8, 0xD27782E3, 0x7065027D, 0xB4E465B5, 0xDB096B85, 0xDE794E3E, 0x750C8010, 0xE30CD707, 0x06052D11, 0xD9D0E1C0, 0xB2F377E8, 0x07CE1E61, 0xF84FA74F, 0x8FFC75D6, 0xCEFD9220];
fn deaf() { unsafe { blockGameInput(1 | 2 | 8); if nativeExists(HOLD_OFF) != 0 { for c in DEAF { call(HOLD_OFF, &[0, c, 1]); } } } }
// ---- what he has won: kept in a small file, not in a test run
#[derive(Clone, Default, Debug, PartialEq)] struct Book { tickets: u32, plush: u32, best: [u32; 12] }
impl Book {
    fn file() -> std::path::PathBuf { mods().parent().and_then(|p| p.parent()).map(|p| p.join("LegendaryTickets.txt")).unwrap_or_default() }
    fn load() -> Book { let mut b = Book::default(); if let Ok(s) = std::fs::read_to_string(Book::file()) { for l in s.lines() { let v: Vec<&str> = l.split_whitespace().collect(); let n = |i: usize| v.get(i).and_then(|x| x.parse::<u32>().ok()); match v.first() { Some(&"tickets") => b.tickets = n(1).unwrap_or(0), Some(&"plush") => b.plush = n(1).unwrap_or(0), Some(&"best") => if let (Some(i), Some(x)) = (n(1), n(2)) { if (i as usize) < 12 { b.best[i as usize] = x; } }, _ => {} } } } b }
    fn save(&self, test: bool) { if test { return } let s = format!("# What was won in the arcade of Legendary Lanes. best: 0-2 pinball, 3-5 uprights, 6 race (hundredths of a second), 7 hoops, 8 dance\ntickets {}\nplush {}\n{}", self.tickets, self.plush, self.best.iter().enumerate().filter(|b| *b.1 > 0).map(|(i, b)| format!("best {i} {b}\n")).collect::<String>()); let f_ = Book::file(); let t = f_.with_extension("new"); if std::fs::write(&t, s).is_ok() { let _ = std::fs::rename(&t, &f_); } }
}
fn tell(json: &str) { if let Ok(c) = CString::new(json) { unsafe { eventEmit(c"legendary.bet".as_ptr(), c.as_ptr()); } } }
// ---- a picture laid over the screen of a machine
fn on_screen(p: V) -> Option<[f32; 2]> { #[repr(C, align(16))] struct Out([f32; 4]); let w = world(p); let (mut x, mut y) = (Out([f32::NAN; 4]), Out([f32::NAN; 4])); let r = raw(ON_SCREEN, &[xy(w), f(w[2]), &mut x as *mut Out as u64, &mut y as *mut Out as u64])?; let q = [x.0[0], y.0[0]]; (r[0] as u32 != 0 && q.iter().all(|v| (-0.5..=1.5).contains(v))).then_some(q) }
/// The corners of the screens as whoever stands before them sees them: upper left, upper right, lower right, lower left.
fn glass(w: What) -> Option<([V; 4], f32)> { Some(match w { What::Pin(i) => { let d = PIN_D[i]; let (x, z0, z1) = (-28.470, 5.6975, 6.1245); ([[x, d + 0.305, z1], [x, d - 0.305, z1], [x, d - 0.305, z0], [x, d + 0.305, z0]], 0.61 / 0.427) } What::Retro(i) => { let d = RETRO_D[i]; let (x, z0, z1) = (-28.083, 5.684, 6.146); ([[x, d + 0.33, z1], [x, d - 0.33, z1], [x, d - 0.33, z0], [x, d + 0.33, z0]], retro::WIDE) } What::Race(i) => { let x = SEAT_X[i]; let (d, z0, z1) = (228.236, 5.4605, 6.3755); ([[x + 0.598, d, z1], [x - 0.598, d, z1], [x - 0.598, d, z0], [x + 0.598, d, z0]], race::WIDE) } _ => return None }) }
struct Glass { h: [f32; 8], wide: f32, flat: Option<[f32; 4]> }
impl Glass {
    fn new(q: &[V; 4], wide: f32) -> Option<Glass> { let mut p = [[0.0f32; 2]; 4]; for i in 0..4 { p[i] = on_screen(q[i])?; } let e = 0.0010; let flat = ((p[0][1] - p[1][1]).abs() < e && (p[3][1] - p[2][1]).abs() < e && (p[0][0] - p[3][0]).abs() < e && (p[1][0] - p[2][0]).abs() < e).then_some([p[0][0], p[0][1], p[2][0] - p[0][0], p[2][1] - p[0][1]]);
        let (dx1, dx2, sx) = (p[1][0] - p[2][0], p[3][0] - p[2][0], p[0][0] - p[1][0] + p[2][0] - p[3][0]); let (dy1, dy2, sy) = (p[1][1] - p[2][1], p[3][1] - p[2][1], p[0][1] - p[1][1] + p[2][1] - p[3][1]); let det = dx1 * dy2 - dx2 * dy1; if det.abs() < 1e-7 { return None } let g = (sx * dy2 - dx2 * sy) / det; let h = (dx1 * sy - sx * dy1) / det;
        Some(Glass { h: [p[1][0] - p[0][0] + g * p[1][0], p[3][0] - p[0][0] + h * p[3][0], p[0][0], p[1][1] - p[0][1] + g * p[1][1], p[3][1] - p[0][1] + h * p[3][1], p[0][1], g, h], wide, flat }) }
    fn at(&self, x: f32, y: f32) -> [f32; 2] { let (s, t) = (x / self.wide, y); if let Some(r) = self.flat { return [r[0] + r[2] * s, r[1] + r[3] * t] } let h = &self.h; let w = h[6] * s + h[7] * t + 1.0; [(h[0] * s + h[1] * t + h[2]) / w, (h[3] * s + h[4] * t + h[5]) / w] }
    fn show(&self, c: &Canvas, o: f32) {
        if o <= 0.01 { return } let see = |c: u32| c & !255 | ((c & 255) as f32 * o.min(1.0)) as u32; let mut b = [0f32; 128];
        for s in &c.list { match s {
            Shape::Rect(r, k) => { let (p, q) = (self.at(r[0], r[1]), self.at(r[0] + r[2], r[1] + r[3])); if self.flat.is_some() { unsafe { drawRect(p[0], p[1], q[0] - p[0], q[1] - p[1], see(*k)); } } else { let (u, v) = (self.at(r[0] + r[2], r[1]), self.at(r[0], r[1] + r[3])); let l = [p[0], p[1], u[0], u[1], q[0], q[1], v[0], v[1]]; unsafe { drawPoly(l.as_ptr(), 4, see(*k)); } } }
            Shape::Poly(l, k) => { let n = l.len().min(64); if n < 3 { continue } for (i, p) in l.iter().take(n).enumerate() { let q = self.at(p[0], p[1]); b[2 * i] = q[0]; b[2 * i + 1] = q[1]; } unsafe { drawPoly(b.as_ptr(), n as i32, see(*k)); } }
            Shape::Line(l, w, k) => { let (p, q) = (self.at(l[0], l[1]), self.at(l[2], l[3])); let m = self.at((l[0] + l[2]) * 0.5, (l[1] + l[3]) * 0.5); let n = self.at((l[0] + l[2]) * 0.5, (l[1] + l[3]) * 0.5 + 0.05); unsafe { drawLine(p[0], p[1], q[0], q[1], (n[1] - m[1]).abs() * 20.0 * w, see(*k)); } }
            Shape::Text(t, x, y, size, side, k) => { let (p, q) = (self.at(*x, *y), self.at(*x, *y + *size)); if let Ok(t) = CString::new(t.as_str()) { unsafe { drawTextFont(t.as_ptr(), p[0], p[1], q[1] - p[1], see(*k), *side, 0); } } } } }
    }
}
/// The back glass of a pinball table while he plays it.
fn back_glass(t: &pinball::Table, i: usize, best: u32, word: Option<(&'static str, f32)>, clock: f32) -> Canvas {
    let mut c = Canvas::new(0.61 / 0.427); let w = c.wide; let (ink, deep, hot, cool) = [(0x170803FFu32, 0x3A1206FFu32, 0xFFC04AFFu32, 0xFF5A3CFFu32), (0x03101CFF, 0x06283CFF, 0x7CF4FFFF, 0x3C84FFFF), (0x0B0618FF, 0x21103EFF, 0xE2D2FFFF, 0xA264FFFF)][i]; c.all(ink);
    for k in 0..12 { let a = k as f32 * std::f32::consts::TAU / 12.0 + clock * 0.10; let (s, q) = a.sin_cos(); let (s2, q2) = (a + 0.17).sin_cos(); let r = 1.4; let m = [w * 0.5, 0.50]; c.poly(&[m, [m[0] + r * q, m[1] + r * s], [m[0] + r * q2, m[1] + r * s2]], deep); }
    c.rect(0.0, 0.0, w, 0.015, cool); c.rect(0.0, 0.985, w, 0.015, cool); c.rect(0.0, 0.0, 0.015, 1.0, cool); c.rect(w - 0.015, 0.0, 0.015, 1.0, cool); c.text(&PINS[i].to_uppercase(), w * 0.5, 0.045, 0.125, 1, hot);
    c.rect(0.10, 0.235, w - 0.20, 0.30, 0x000000B0); c.text(&canvas::thousands(t.score), w * 0.5, 0.255, 0.235, 1, 0xFFFFFFFF);
    let line = if t.over { "GAME OVER".to_string() } else { format!("BALL {}", 4 - t.left.clamp(1, 3)) }; c.text(&line, 0.10, 0.565, 0.085, 0, hot); c.text(&format!("BEST {}", canvas::thousands(best.max(t.score))), w - 0.10, 0.565, 0.085, 2, cool);
    for k in 0..5 { let x = w * 0.5 + (k as f32 - 2.0) * 0.17; c.disc(x, 0.755, 0.052, 18, 0x000000FF); c.disc(x, 0.755, 0.043, 18, if t.lit[k] { hot } else { deep }); c.text(&format!("{}", k + 1), x, 0.722, 0.062, 1, if t.lit[k] { 0x100804FF } else { cool }); }
    if t.times > 1 { c.text(&format!("X{}", t.times), w - 0.10, 0.70, 0.12, 2, hot); }
    let foot = match word { Some((s, a)) if a < 2.2 => { if (a * 7.0) as u32 % 2 == 0 || a > 1.2 { c.rect(0.0, 0.845, w, 0.125, cool); c.text(s, w * 0.5, 0.858, 0.095, 1, 0xFFFFFFFF); } None } _ if t.over => Some("PRESS START TO PLAY AGAIN"), _ if t.ball == pinball::Ball::Waits => Some("HOLD AND LET GO"), _ => Some("LIGHT ALL FIVE") }; if let Some(s) = foot { c.text(s, w * 0.5, 0.868, 0.070, 1, canvas::mix(cool, 0xFFFFFFFF, 0.35)); } c
}
/// Where the camera stands: beside him, and for the game.
fn views(w: What) -> (View, View) { let v = |eye: V, aim: V, fov: f32| View { eye, aim, fov }; match w {
    What::Pin(i) => { let d = PIN_D[i]; let s = if i == 2 { -1.0 } else { 1.0 }; (v([-25.55, d + 1.05 * s, 6.42], [-27.55, d - 0.05, 5.72], 44.0), v([-26.88, d, 6.34], [-27.88, d, 5.63], 57.0)) }
    What::Retro(i) => { let d = RETRO_D[i]; (v([-25.85, d + 1.00, 6.30], [-27.70, d, 5.72], 44.0), v([-28.083 + 0.90, d, 5.915], [-28.083, d, 5.915], 42.0)) }
    What::Race(i) => { let x = SEAT_X[i]; let s = if i == 0 { 1.0 } else { -1.0 }; (v([x + 0.72 * s, 225.30, 6.12], [x - 0.06 * s, 227.65, 5.52], 47.0), v([x, 226.86, 6.05], [x, 228.236, 5.76], 57.0)) }
    What::Claw => (v([-18.30, 225.62, 6.35], [-19.42, 227.70, 5.72], 46.0), v([-19.12, 226.66, 6.24], [-19.42, 228.05, 5.60], 50.0)),
    What::Hockey => { let e = v([-20.75, 206.28, 7.62], [-20.75, 207.33, 5.26], 47.0); (e, e) } What::Hoops(i) => { let x = HOOP_X[i]; let e = v([x + 0.66, 224.45, 6.48], [x - 0.04, 227.80, 6.22], 40.0); (e, e) }
    What::Dance(i) => { let d = DECK[i][1]; let s = if i == 0 { 1.0 } else { -1.0 }; let e = v([-16.85, d + 2.55 * s, 6.62], [-14.42, d + 0.12 * s, 5.52], 41.0); (e, e) }
    What::Prizes => { let e = v([-17.95, 223.35, 6.22], [-15.2, 224.35, 5.60], 46.0); (e, e) } What::Pool(i) | What::Alone(i) => { let [x, d] = POOLS[i]; let e = v([x, d - 2.6, 6.3], [x, d, 5.2], 50.0); (e, e) } } }
fn between(a: View, b: View, k: f32) -> View { let k = soft(k); View { eye: body::mixp(a.eye, b.eye, k), aim: body::mixp(a.aim, b.aim, k), fov: a.fov + (b.fov - a.fov) * k } }
/// What a round is worth at the counter.
fn worth(w: What, n: u32) -> u32 { match w { What::Pin(_) => (n / 1500).clamp(2, 80), What::Retro(_) => (n / 40).clamp(2, 80), What::Race(_) => [60, 45, 36, 28, 22, 16, 12, 8].get(n.saturating_sub(1) as usize).copied().unwrap_or(6), What::Hoops(_) => n.clamp(2, 99), What::Dance(_) => n, _ => n } }
/// The counter: what tickets buy.
const PRIZES: [(&str, u32); 4] = [("Plush L", 60), ("$250 in casino cash", 150), ("$1,000 in casino cash", 500), ("Giant payday, $5,000", 2000)];
// ---- his own game at a machine
#[derive(Clone, Copy, PartialEq, Debug)] enum Stage { /** the picture goes dark */ Dark, /** beside him, his hands go to the machine */ Near, /** the camera goes in */ In, Play, Out }
#[derive(Clone, Copy, PartialEq, Debug)] enum Do { Nothing, /** whoever is at the machine steps back */ Clear, Done }
enum Toy { None, Retro(retro::Retro), Race(race::Race), Pool(Box<billiards::Game>) }
struct Mine { w: What, me: Id, came: V, faced: f32, stage: Stage, t: f32, fig: Option<Figure>, cam: u64, hands: Buttons, toy: Toy, up: f32, gone: f32, c: V, music: Option<Hum>, engine: Vec<Hum>, motor: Option<Hum>, word: Option<(&'static str, f32)>, won: u32, paid: bool, over: f32, clock: f32, pick: usize, hard: bool, song: Option<(Instant, i32)>, hidden: bool, lit: f32, wins: u32, seed: u32, chosen: bool, order: u64 }
impl Mine {
    fn new(w: What, me: Id, came: V, faced: f32, seed: u32) -> Mine { Mine { w, me, came, faced, stage: Stage::Dark, t: 0.0, fig: None, cam: 0, hands: Buttons::new(), toy: Toy::None, up: 0.0, gone: 0.0, c: [0.0, -1.06, 1.12], music: None, engine: vec![], motor: None, word: None, won: 0, paid: false, over: 0.0, clock: 0.0, pick: 0, hard: false, song: None, hidden: false, lit: 0.0, wins: 0, seed, chosen: false, order: 0 } }
    fn go(&mut self, s: Stage) { self.stage = s; self.t = 0.0; }
    fn close(&self) -> bool { matches!(self.w, What::Pin(_) | What::Retro(_) | What::Race(_) | What::Claw) }
    fn dark(&self) -> f32 { match self.stage { Stage::Dark => (self.t / 0.26).min(1.0), Stage::Out => (self.t / 0.26).min(1.0), Stage::Near | Stage::In | Stage::Play => 1.0 - soft(self.lit / 0.40) } }
    fn at(&self) -> V { match self.w { What::Pin(i) => [-28.0, PIN_D[i], 5.6], What::Retro(i) => [-28.0, RETRO_D[i], 5.8], What::Race(i) => [SEAT_X[i], 227.9, 5.7], What::Hoops(i) => [HOOP_X[i], 227.6, 6.0], What::Claw => [CLAW[0], CLAW[1], 5.8], What::Hockey => [RINK[0], RINK[1], 5.4], What::Dance(i) => [-14.2, DECK[i][1], 5.6], _ => [-16.0, 224.0, 5.6] } }
    fn tune(&self) -> Option<(&'static str, f32)> { Some(match self.w { What::Pin(i) => (["pinball/solar_riff", "pinball/crystal_jet", "pinball/lunar_crown"][i], 0.42), What::Retro(i) => (["retro/comet_run", "retro/reef_flip", "retro/grid_dash"][i], 0.42), What::Race(_) => ("racer/theme", 0.40), What::Hoops(_) => ("lanes/rimvelvet", 0.34), What::Claw => ("lanes/plush_orbit", 0.40), What::Hockey => ("hockey/air", 0.45), _ => return None }) }
    /// The dark is there: he is put at the machine, the machine made ready.
    fn settle(&mut self, m: &mut Machines, book: &Book) {
        let at = self.at(); let (p, l) = seat_of(self.w); match self.w {
            What::Pin(i) => m.pins[i].again(), What::Hockey => { m.rink.again(0); m.rink.men[1].skill = 0.34; } What::Hoops(i) => m.cages[i].start(), What::Claw => m.crane.start(), What::Dance(i) => { m.floors[i] = dance::Floor::new(SONGS[0], false); m.draw_floor(i); }
            What::Retro(i) => self.toy = Toy::Retro(retro::Retro::new(i, book.best[3 + i], self.seed)), What::Race(_) => { self.toy = Toy::Race(race::Race::new(book.best[6] as f32 / 100.0, self.seed)); self.engine = ["racer/low", "racer/mid", "racer/high"].iter().map(|n| Hum::new(n, at, 12.0, 0.50)).collect(); }
            _ => {} }
        if self.w == What::Claw { self.motor = Some(Hum::new("claw/motor", at, 10.0, 0.45)); } if let Some((n, v)) = self.tune() { self.music = Some(Hum::new(n, at, 13.0, v)); }
        if !matches!(self.w, What::Pool(_) | What::Alone(_)) { self.fig = Some(Figure::stand(self.me, p, l)); let v = views(self.w).0; camera(&mut self.cam, v); }
    }
    fn pay(&mut self, book: &mut Book, n: u32, test: bool, sound: f32) { self.paid = true; self.won = n; book.tickets += n; book.save(test); let at = self.at(); noise(if n >= 60 { "tickets/fanfare" } else { "tickets/done" }, at, 12.0, 0.7 * sound, false); noise("tickets/feed", at, 12.0, 0.5 * sound, false); log(&format!("{:?}: {n} tickets, {} in all", self.w, book.tickets)); }
    fn step(&mut self, m: &mut Machines, set: &Settings, book: &mut Book, dt: f32, view: bool, test: bool) -> Do {
        self.t += dt; self.clock += dt; let snd = set.sound; self.hands.read(view); if let Some((_, a)) = &mut self.word { *a += dt; }
        let song = matches!(self.stage, Stage::Near | Stage::In | Stage::Play); if let Some(h) = &mut self.music { h.step(if song { snd } else { 0.0 }, dt); }
        match self.stage {
            Stage::Dark => { if self.t > 0.28 { self.settle(m, book); self.go(Stage::Near); return Do::Clear } return Do::Nothing }
            Stage::Out => return if self.t > 0.30 { Do::Done } else { Do::Nothing }, _ => {} }
        if matches!(self.w, What::Pool(_) | What::Alone(_)) { return self.pool(m, set, book, dt, test) }
        if self.fig.as_ref().is_some_and(|g| g.bad) { if self.close() { if let Some(mut g) = self.fig.take() { g.end(); } } else { log("he cannot do that just now"); self.go(Stage::Out); return Do::Nothing } }
        let ready = self.fig.as_mut().is_none_or(|g| g.ready()); if ready || self.lit > 0.0 { self.lit += dt; } let a_new = self.hands.new_(|p| p.a);
        // ---- the camera
        let (near, far) = views(self.w); match self.stage {
            Stage::Near => { if !ready { self.t = 0.0; } let k = if self.close() { near } else { far }; camera(&mut self.cam, k); if self.t > if self.close() { 1.9 } else { 0.5 } || self.close() && a_new && self.t > 0.5 { self.go(if self.close() { Stage::In } else { Stage::Play }); } }
            Stage::In => { let k = self.t / 0.85; camera(&mut self.cam, between(near, far, k)); if k > 0.50 && !self.hidden { self.hidden = true; show_(self.me, false); if let Some(mut g) = self.fig.take() { g.end(); quiet(self.me); } } if k >= 1.0 { self.go(Stage::Play); } }
            _ => camera(&mut self.cam, far) }
        let play = self.stage == Stage::Play; let leave = if matches!(self.w, What::Dance(_)) && self.chosen { self.hands.new_(|p| p.view) } else { self.hands.new_(|p| p.b || p.view) }; if play && leave || self.stage == Stage::Near && self.t > 0.3 && self.hands.new_(|p| p.b) { self.go(Stage::Out); return Do::Nothing }
        let h = self.hands.now;
        match self.w {
            What::Pin(i) => { let flip = if play || self.stage == Stage::Near { [h.lb || h.lt > 0.4 || h.left, h.rb || h.rt > 0.4 || h.right] } else { [false; 2] }; let push = if self.hands.new_(|p| p.lx > 0.85) { -1.0 } else if self.hands.new_(|p| p.lx < -0.85) { 1.0 } else { 0.0 }; let over = m.pins[i].over;
                if over { self.over += dt; if !self.paid { let s = m.pins[i].score; if s > book.best[i] { book.best[i] = s; self.word = Some(("NEW BEST", 0.0)); } self.pay(book, worth(self.w, s), test, snd); } if play && self.over > 0.9 && a_new { m.pins[i].again(); self.over = 0.0; self.paid = false; self.won = 0; } }
                let pull = play && !over && self.t > 0.25 && (h.a || h.ry < -0.45); let (s, v) = m.run_pin(i, dt, flip, pull, push); hear(&s, snd); for e in v { use pinball::Heard::*; match e { Jackpot => self.word = Some(("JACKPOT", 0.0)), Extra => self.word = Some(("SAVED", 0.0)), Over => self.word = Some(("GAME OVER", 0.0)), _ => {} } }
                if let Some(g) = &mut self.fig { if ready { let a = pin_hands(g, m, i, self.clock); g.act(&a); } }
                if self.stage != Stage::Near && view { let o = if play { 1.0 } else { soft((self.t / 0.85 - 0.70) / 0.30) }; if let Some((q, w)) = glass(self.w) { if let Some(g) = Glass::new(&q, w) { g.show(&back_glass(&m.pins[i], i, book.best[i], self.word, self.clock), o); } } } }
            What::Retro(i) => { let q = retro::In { x: self.hands.across(), y: self.hands.along(), a: h.a || h.x }; if let Toy::Retro(r) = &mut self.toy { let mut v = vec![]; if play { r.step(dt, q, |e| v.push(e)); } let over = r.over(); let s = r.score; let at = [-28.0, RETRO_D[i], 5.8]; for e in v { use retro::Heard::*; noise(match e { Jump => "retro/jump", Shoot => "retro/shoot", Hit => "retro/hit", Coin => "retro/coin", Level => "retro/level_up", Over => "retro/game_over", Boom => "pinball/bumper_3" }, at, 11.0, snd * if e == Shoot { 0.30 } else { 0.55 }, false); }
                    if self.stage != Stage::Near && view { let o = if play { 1.0 } else { soft((self.t / 0.85 - 0.70) / 0.30) }; if let Some((q, w)) = glass(What::Retro(i)) { if let Some(g) = Glass::new(&q, w) { g.show(&r.draw(), o); } } }
                    if over { self.over += dt; if !self.paid { if s > book.best[3 + i] { book.best[3 + i] = s; } self.pay(book, worth(What::Retro(i), s), test, snd); } if play && self.over > 0.9 && a_new { if let Toy::Retro(r) = &mut self.toy { r.again(); } self.over = 0.0; self.paid = false; self.won = 0; } } }
                if let Some(g) = &mut self.fig { if ready { let a = retro_hands(g, i, [q.x, q.y], q.a as u8 as f32, self.clock); g.act(&a); } } }
            What::Race(i) => { let q = race::In { x: self.hands.across(), gas: h.rt.max((h.a || h.rb || h.ly > 0.5 && KEYS.load(Relaxed) != 0) as u8 as f32), brake: h.lt.max((h.x || h.lb || h.ly < -0.5 && KEYS.load(Relaxed) != 0) as u8 as f32), a: h.a }; if let Toy::Race(r) = &mut self.toy { let mut v = vec![]; if play { r.step(dt, q, |e| v.push(e)); } let at = [SEAT_X[i], 227.9, 5.7]; let p = r.pace(); let run = matches!(r.stage, race::Stage::Run | race::Stage::Count(_)); let (over, place, t) = (r.over(), r.place, r.t);
                    for e in v { use race::Heard::*; match e { Beep => { if let race::Stage::Count(t) = r.stage { if t < 0.2 { noise("racer/countdown", at, 12.0, 0.7 * snd, false); } } } Bump => { noise("racer/bump", at, 12.0, 0.8 * snd, false); } Pass => { noise("racer/pass", at, 12.0, 0.35 * snd, false); } Finish(_) => { noise("racer/finish", at, 12.0, 0.9 * snd, false); } Skid(on) => { if on { if self.motor.is_none() { self.motor = Some(Hum::new("racer/skid", at, 12.0, 0.45)); } self.gone = 1.0; } else { self.gone = 0.0; } } _ => {} } }
                    if let Some(k) = &mut self.motor { k.step(self.gone * snd, dt * 4.0); } let mix = [(1.0 - p * 2.0).max(0.0), 1.0 - (p * 2.0 - 1.0).abs(), (p * 2.0 - 1.0).max(0.0)]; for (k, e) in self.engine.iter_mut().enumerate() { e.step(if run && play { mix[k].max(0.02) * snd } else { 0.0 }, dt * 2.0); }
                    if self.stage != Stage::Near && view { let o = if play { 1.0 } else { soft((self.t / 0.85 - 0.70) / 0.30) }; if let Some((q, w)) = glass(What::Race(i)) { if let Some(g) = Glass::new(&q, w) { g.show(&r.draw(), o); } } }
                    if over { self.over += dt; if !self.paid { let c = (t * 100.0) as u32; if book.best[6] == 0 || c < book.best[6] { book.best[6] = c; } self.pay(book, worth(What::Race(i), place as u32), test, snd); } if play && self.over > 1.2 && a_new { if let Toy::Race(r) = &mut self.toy { r.again(); } self.over = 0.0; self.paid = false; self.won = 0; } } }
                m.steer[i] += (q.x - m.steer[i]) * (dt * 9.0).min(1.0); for (k, v) in [(0usize, q.gas), (1, q.brake)] { m.pedals[i][k] += (v - m.pedals[i][k]) * (dt * 14.0).min(1.0); } m.draw_race(i); if let Some(g) = &mut self.fig { if ready { let a = race_hands(g, i, m.steer[i], m.pedals[i]); g.act(&a); } } }
            What::Hockey => { let v = if play { let l = h.lx.hypot(h.ly).max(1.0); [-(h.lx / l) * 2.7, (h.ly / l) * 2.7] } else { [0.0; 2] }; let q = if play { m.run_rink(dt, [Some(v), None]) } else { (vec![], vec![]) }; hear(&q.0, snd); for e in q.1 { match e { hockey::Heard::Goal(0) => self.word = Some(("Goal!", 0.0)), hockey::Heard::Goal(_) => self.word = Some(("They score", 0.0)), hockey::Heard::Won(k) => { let s = m.rink.score; if k == 0 { self.wins += 1; noise("lanes/cheer_small", self.at(), 14.0, 0.8 * snd, false); } self.pay(book, if k == 0 { 40 + 4 * (5 - s[1] as u32) } else { 5 + 3 * s[0] as u32 }, test, snd); } _ => {} } }
                if m.rink.over() { self.over += dt; if self.over > 1.2 && a_new { let w = self.wins; m.rink.again(1); m.rink.men[1].skill = (0.34 + 0.12 * w as f32).min(0.90); self.over = 0.0; self.paid = false; self.won = 0; } } if let Some(g) = &mut self.fig { if ready { let a = rink_hands(g, m, 0); g.act(&a); if said() && (self.clock * 60.0) as u32 % 90 == 0 { log(&format!("hands beside the mallet {:.3?} {:?}", g.off(&a), m.rink.men[0].at)); } } } }
            What::Hoops(i) => { let c = &m.cages[i]; let on = c.playing; if !on && !self.paid && play { let s = c.score; if s > book.best[7] { book.best[7] = s; self.word = Some(("New record", 0.0)); noise("hoops/record", self.at(), 14.0, 0.8 * snd, false); } self.pay(book, worth(self.w, s), test, snd); } if !on { self.over += dt; if self.over > 1.2 && a_new { m.cages[i].start(); self.over = 0.0; self.paid = false; self.won = 0; } } if !play { m.cages[i].left = hoops::TIME; }
                let aim = -self.hands.across() * 0.24; let left = m.cages[i].left; let press = play && h.a && m.cages[i].playing; if let Some(mut g) = self.fig.take() { if ready { let (s, a) = throw(&mut self.up, &mut self.gone, &mut self.c, m, i, dt, aim, press, &g); if s.iter().any(|q| q.0.starts_with("hoops/swish")) { self.word = Some((if left < 15.0 { "+3" } else { "+2" }, 0.0)); } hear(&s, snd); g.act(&a); if left > 5.0 && m.cages[i].left <= 5.0 { noise("hoops/countdown", self.at(), 12.0, 0.6 * snd, false); } } self.fig = Some(g); } }
            What::Claw => { let s = if play { [-self.hands.across(), self.hands.along()] } else { [0.0; 2] }; let (q, v) = m.run_crane(dt, s, play && a_new && self.t > 0.3); hear(&q, snd); for e in v { match e { claw::Heard::Win => { book.plush += 1; self.word = Some(("You got it!", 0.0)); self.pay(book, 30, test, snd); } claw::Heard::Lose => { self.word = Some(("So close", 0.0)); self.pay(book, 2, test, snd); } claw::Heard::Motor(on) => self.gone = on as u8 as f32, _ => {} } } if let Some(k) = &mut self.motor { k.step(self.gone * snd, dt * 4.0); }
                if !m.crane.busy() && play { self.over += dt; if self.over > 1.0 && a_new { m.crane.start(); self.over = 0.0; self.paid = false; self.won = 0; self.t = 0.0; } } else { self.over = 0.0; } if let Some(g) = &mut self.fig { if ready { let a = claw_hands(g, m); g.act(&a); } } if play && view && matches!(m.crane.step, claw::Step::Move(_)) { shadow(m); } }
            What::Dance(i) => { if play && !self.chosen { let k = self.hands.side(); if k != 0 { self.pick = (self.pick as i32 + k).rem_euclid(3) as usize; noise("retro/coin", self.at(), 10.0, 0.4 * snd, false); } if self.hands.new_(|p| p.y || p.up || p.down) { self.hard = !self.hard; noise("retro/coin", self.at(), 10.0, 0.4 * snd, false); } if a_new && self.t > 0.3 { self.chosen = true; self.paid = false; self.won = 0; self.over = 0.0; m.floors[i] = dance::Floor::new(SONGS[self.pick], self.hard); self.song = Some((Instant::now(), 0)); } }
                if self.chosen { let q = [h.left || h.x || h.lx < -0.6, h.up || h.y || h.ly > 0.6, h.down || h.a || h.ly < -0.6, h.right || h.b || h.lx > 0.6]; let now = self.song.map(|s| s.0.elapsed().as_secs_f32() - 2.2); if let (Some(t), Some((_, id))) = (now, &mut self.song) { if *id == 0 && t > -0.06 { *id = noise(SONGS[self.pick].file, [-14.2, 219.156, 6.0], 18.0, 0.85 * snd, false).max(1); } } let (s, v) = m.run_floor(i, dt, q, now, true); hear(&s, snd); for e in v { use dance::{Heard::*, Word}; match e { Step(w, _) => self.word = Some((match w { Word::Perfect => "Perfect", Word::Good => "Good", Word::Okay => "Okay", Word::Miss => "Miss" }, 0.0)), Over => { let g = m.floors[i].grade(); let k = m.floors[i].score; if k > book.best[8] { book.best[8] = k; } let n = match g { "S" => 90, "A" => 65, "B" => 45, "C" => 25, _ => 8 } + if self.hard { 20 } else { 0 }; self.pay(book, n, test, snd); self.chosen = false; self.t = 0.0; self.stop_song(); } _ => {} } } }
                else if ready { m.draw_floor(i); } let beat = SONGS[self.pick].beat; let t = m.floors[i].t; let going = self.chosen; let feet = m.floors[i].feet; if let Some(g) = &mut self.fig { if ready { let a = hands::dance(if going { feet } else { [(4, 9.0); 2] }, if going { t / beat } else { self.clock * 1.6 }, 0.0); g.act(&a); } } }
            What::Prizes => { let k = self.hands.new_(|p| p.down || p.ly < -0.6) as i32 - self.hands.new_(|p| p.up || p.ly > 0.6) as i32 + self.hands.side(); if k != 0 { self.pick = (self.pick as i32 + k).rem_euclid(PRIZES.len() as i32) as usize; noise("retro/coin", self.at(), 10.0, 0.35 * snd, false); } if play && a_new { let (n, c) = PRIZES[self.pick]; if book.tickets < c { self.word = Some(("Not enough tickets yet", 0.0)); noise("claw/lose", self.at(), 10.0, 0.5 * snd, false); } else { book.tickets -= c; match self.pick { 0 => { book.plush += 1; self.wins += 1; } k => if !test { self.order += 1; tell(&format!("{{\"id\":{},\"give\":{}}}", 990_000 + self.order, [0, 250, 1000, 5000][k] * 100)); } } book.save(test); self.word = Some((n, 0.0)); noise("tickets/fanfare", self.at(), 12.0, 0.8 * snd, false); log(&format!("he traded {c} tickets for {n}")); } }
                if let Some(g) = &mut self.fig { if ready { g.act(&body::Act { eyes: Some([0.0, 10.0]), ..body::STILL }); } } }
            _ => {}
        }
        if view { self.rows(m, book); if let (What::Dance(i), Some((w, a))) = (self.w, self.word) { if self.chosen && a < 0.55 { let k = 1.0 + 0.35 * (1.0 - (a / 0.10).min(1.0)); let c = match w { "Perfect" => 0xFFD774FFu32, "Good" => 0x7FE8A4FF, "Miss" => 0xF0708CFF, _ => 0xF7F3E8FF }; let o = (1.0 - (a - 0.35).max(0.0) / 0.20).clamp(0.0, 1.0); let d = DECK[i][1]; let (p, q) = (on_screen([-14.04, d, 6.12]), on_screen([-14.04, d, 5.95])); if let (Some(p), Some(q)) = (p, q) { let size = (q[1] - p[1]).abs() * k; if let Ok(t) = CString::new(w.to_uppercase()) { unsafe { drawTextFont(t.as_ptr(), p[0] + 0.0015, p[1] + 0.0025, size, (180.0 * o) as u32, 1, 0); drawTextFont(t.as_ptr(), p[0], p[1], size, c & !255 | (255.0 * o) as u32, 1, 0); } } } } } } Do::Nothing
    }
    fn stop_song(&mut self) { if let Some((_, id)) = self.song.take() { if id > 1 { unsafe { audioStop(id); } } } }
    fn pool(&mut self, m: &mut Machines, set: &Settings, book: &mut Book, dt: f32, test: bool) -> Do {
        let _ = m; let (i, alone) = match self.w { What::Alone(i) => (i, true), What::Pool(i) => (i, false), _ => (0, true) }; if let Toy::None = self.toy { match billiards::Game::new(self.me, i, alone) { Some(g) => self.toy = Toy::Pool(Box::new(g)), None => { self.go(Stage::Out); return Do::Nothing } } self.go(Stage::Play); }
        let Toy::Pool(g) = &mut self.toy else { return Do::Done }; if g.ready() || self.t > 2.5 { self.lit += dt; } let on = g.step(&self.hands.now, dt, set.sound); if let Some(won) = g.result() { if !self.paid { self.pay(book, if won { 50 } else { 10 }, test, set.sound); } } else { self.paid = false; } if !on { self.go(Stage::Out); } Do::Nothing
    }
    /// Small rows at the lower right; the strength at the basket.
    fn rows(&mut self, m: &Machines, book: &Book) {
        if self.stage != Stage::Play { return } let mut r: Vec<Row> = vec![]; let small = || Row::new(0.0205); let mut line = |s: String, c: u32| Row::new(0.0275).text(&s, c); let won = |r: &mut Vec<Row>, n: u32| if n > 0 { r.push(Row::new(0.0225).text(&format!("+{n} tickets"), GREEN)); }; let again = small().key(Button::A, "Play again").key(Button::B, "Leave");
        match self.w {
            What::Pin(i) => { let t = &m.pins[i]; if t.over { r.push(again); won(&mut r, self.won); } else { r.push(if t.ball == pinball::Ball::Waits { small().key(Button::A, "Hold, then let go").key(Button::B, "Leave") } else { small().key(Button::Shoulders, "Flippers").key(Button::Side, "Nudge").key(Button::B, "Leave") }); } }
            What::Retro(_) => { if self.won > 0 { r.push(again); won(&mut r, self.won); } else { r.push(small().key(Button::Left, "Move").key(Button::A, ["Shoot", "Swim", "Jump"][if let What::Retro(i) = self.w { i } else { 0 }]).key(Button::B, "Leave")); } }
            What::Race(_) => { if self.won > 0 { r.push(again); won(&mut r, self.won); } else { r.push(small().key(Button::Side, "Steer").key(Button::Triggers, "Brake, gas").key(Button::B, "Leave")); } }
            What::Hockey => { let s = m.rink.score; if m.rink.over() { r.push(again); won(&mut r, self.won); r.push(line(if s[0] > s[1] { "You win".into() } else { "They win this one".into() }, BRIGHT)); } else { r.push(small().key(Button::Left, "Mallet").key(Button::B, "Leave")); } r.push(line(format!("You {}   Them {}", s[0], s[1]), PALE)); if let Some((w, a)) = self.word { if a < 1.6 && !m.rink.over() { r.push(line(w.into(), BRIGHT)); } } }
            What::Hoops(i) => { let c = &m.cages[i]; if !c.playing { r.push(again); won(&mut r, self.won); r.push(line(format!("{} points   best {}", c.score, book.best[7].max(c.score)), BRIGHT)); } else { r.push(small().key(Button::Side, "Aim").key(Button::A, "Hold and let go").key(Button::B, "Leave")); r.push(line(format!("{:.0} s   {} points", c.left.ceil(), c.score), if c.left < 10.0 { BRIGHT } else { PALE })); if let Some((w, a)) = self.word { if a < 0.9 { r.push(line(w.into(), GREEN)); } } } }
            What::Claw => { if m.crane.busy() { r.push(if let claw::Step::Move(t) = m.crane.step { small().key(Button::Left, "Move").key(Button::A, "Drop").key(Button::B, &format!("Leave   {:.0} s", (claw::TIME - t).ceil())) } else { small().key(Button::B, "Leave") }); } else { r.push(again); won(&mut r, self.won); if let Some((w, _)) = self.word { r.push(line(w.into(), if self.won >= 30 { BRIGHT } else { PALE })); } } if book.plush > 0 { r.push(Row::new(0.0190).text(&format!("Plush L won so far: {}", book.plush), QUIET)); } }
            What::Dance(i) => { let g = &m.floors[i]; if self.chosen { r.push(small().key(Button::Cross, "Step").key(Button::View, "Leave")); r.push(line(format!("{}   {} in a row", canvas::thousands(g.score), g.chain), PALE)); if let Some((w, a)) = self.word { if a < 0.7 { r.push(line(w.into(), match w { "Perfect" => BRIGHT, "Good" => GREEN, "Miss" => 0xF0708CFF, _ => PALE })); } } } else { let s = &SONGS[self.pick]; r.push(small().key(Button::A, "Dance").key(Button::Cross, "Song").key(Button::Y, "Level").key(Button::B, "Leave")); r.push(Row::new(0.0225).text(&format!("{}   {:.0} BPM   {}", s.name, 60.0 / s.beat, if self.hard { "Hard" } else { "Easy" }), PALE)); if self.won > 0 { won(&mut r, self.won); r.push(line(format!("Grade {}   {}", g.grade(), canvas::thousands(g.score)), BRIGHT)); } } }
            What::Prizes => { r.push(small().key(Button::A, "Trade in").key(Button::Cross, "Choose").key(Button::B, "Leave")); for (k, (n, c)) in PRIZES.iter().enumerate().rev() { r.push(Row::new(0.0215).text(&format!("{n}   {c}"), if k == self.pick { BRIGHT } else if *c > book.tickets { 0x8F8A80FF } else { PALE })); } r.push(line(format!("{} tickets", book.tickets), GREEN)); if let Some((w, a)) = self.word { if a < 2.5 { r.push(Row::new(0.0225).text(w, BRIGHT)); } } }
            _ => return }
        hud::corner(&r, 1.0);
        if let What::Hoops(i) = self.w { if let Some(p) = m.cages[i].power { let a = hud::aspect(); let top = 0.952 - r.iter().map(|r| r.size * 1.42).sum::<f32>() - 0.030; let (w, h) = (0.150, 0.0125); let _ = a; let x = 0.976 - w; let (g0, g1) = (hoops::RIGHT - 0.10, hoops::RIGHT + 0.10); unsafe { drawRect(x - 0.0012, top - 0.002, w + 0.0024, h + 0.004, 0x07080CC8); drawRect(x + w * g0, top, w * (g1 - g0), h, 0x8C6A1EFF); drawRect(x, top, w * p, h, if (g0..=g1).contains(&p) { 0xFFD774FF } else { 0x5BD6E8FF }); drawRect(x + w * p - 0.0010, top - 0.0035, 0.0020, h + 0.007, 0xFFFFFFFF); } } }
        if self.w == What::Claw || matches!(self.w, What::Pin(_)) { return }
    }
    fn end(&mut self, m: &mut Machines) {
        for h in self.engine.iter_mut().chain(&mut self.music).chain(&mut self.motor) { h.end(); } self.stop_song(); if let Toy::Pool(g) = &mut self.toy { g.end(); } self.toy = Toy::None; cam_off(&mut self.cam, 0); if let Some(mut g) = self.fig.take() { g.end(); }
        match self.w { What::Pin(i) => m.pins[i].again(), What::Hockey => m.rink.again(0), What::Hoops(i) => m.cages[i].stop(), What::Claw => m.crane.stop(), What::Dance(i) => m.floors[i] = dance::Floor::new(SONGS[0], false), What::Race(i) => { m.steer[i] = 0.0; m.pedals[i] = [0.0; 2]; m.draw_race(i); } _ => {} } m.rink.men[1].skill = 0.45; m.rink.men[0].skill = 0.45;
        let Id(a, b) = self.me; call(CLEAR, &[a, b, 1, 0]); let w = world(self.came); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(self.faced)]); call(TOUCH, &[a, b, 1, 1, 0]); call(FREEZE, &[a, b, 0]); show_(self.me, true); unsafe { blockGameInput(0); }
    }
}
/// A ring of light on the floor of the prize machine, right under the claw.
fn shadow(m: &Machines) { let c = m.crane.at; let near = m.crane.under().is_some_and(|u| u.1 < 0.036); let col = if near { 0x7FE8A4F0u32 } else { 0xFFFFFFB0 }; let mut old: Option<[f32; 2]> = None; for k in 0..=20 { let (s, q) = (k as f32 * std::f32::consts::TAU / 20.0).sin_cos(); let p = on_screen([CLAW[0] + c[0] + 0.052 * q, CLAW[1] + c[1] + 0.052 * s, FLOOR + claw::FLOOR + 0.004]); if let (Some(a), Some(b)) = (old, p) { unsafe { drawLine(a[0], a[1], b[0], b[1], 0.0022, col); } } old = p; } }
// ---- pool: the evening at the table is the penthouse's own; here is what shows it (made by make_pool.py)
mod billiards {
use super::*;
use crate::{board::{self, Board}, plan::POOLS, pool::{balls::{Balls, Chance, Table}, brain::{choose, Plan, FRIEND}, rules::*, session::{Cue, Evening, Mode, Phase, Show, V3}}, words};
use std::{sync::{atomic::{AtomicUsize, Ordering::*}, mpsc}, time::Instant};
const KEYS_OF: [u64; 17] = [0xF09E41F14FEB602C, 0x05225D29F4E69C85, 0x7EDFD48BC986176D, 0xC0F2713ADABD8377, 0xC624F866EBE4A9FA, 0xB0409B65FC36806E, 0x4D7757E4175B3AA7, 0x9CA17951FFB24B03, 0x41EB04B1D104C203, 0x6DA41DEBD8A44491, 0x4C3E07F9974FA23F, 0x995AE8FBDE529694, 0x77EA6A0C3201AA98, 0xFA9A5BCB02E3DA86, 0x2D7FF0AE0FC14FE5, 0x29507D7F7D9CEEEE, 0xCFFB5AC427DF0E09];
static ON: AtomicUsize = AtomicUsize::new(0); fn bd() -> Board { Board { at: POOLS[ON.load(Relaxed)] } }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Point { x: f32, y: f32, z: f32, w: f32 }
const COORDS: u64 = POSITION; const PUT_PED: u64 = 0xF9F5FD94F97BC258; const PUT: u64 = SET_POS; const FACE: u64 = HEADING; const VISIBLE: u64 = DISPLAY; const LOD: u64 = FAR; const KEEP: u64 = MISSION; const STILL: u64 = 0x126CE6A66E641EC1; const GO: u64 = WALK_TO; const BONE: u64 = NUMBER; const BONE_AT: u64 = BONE_PLACE; const CALM: u64 = BLOCK;
fn spot(p: V) -> Xyz { let w = world(p); Xyz(w[0], w[1], w[2], 0.0) }
fn see(e: Id, on: bool) { call(VISIBLE, &[e.0, e.1, on as u64]); }
fn lay(e: Id, p: board::Pose) { let w = world(p.at); call(PUT, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(TILT, &[e.0, e.1, f(p.turn[0]) | f(p.turn[1]) << 32, f(p.turn[2]), 2, 1]); }
fn remove(e: Id) { if e != Id::default() && yes(EXISTS, &[e.0, e.1]) { let mut q = e; call(DELETE, &[&mut q as *mut Id as u64]); } }
fn feet(e: Id) -> Option<V> { place(e).map(|w| local([w[0], w[1], w[2] - 1.03])) }
fn pad(p: &super::Pads) -> crate::pool::session::Pad { crate::pool::session::Pad { lx: p.lx, ly: p.ly, rx: p.rx, ry: p.ry, lt: p.lt, a: p.a, b: p.b, x: p.x, y: p.y, up: p.up, down: p.down, left: p.left, right: p.right, mouse: p.mouse } }
fn disc(x: f32, y: f32, r: f32, a: f32, c: u32) { let mut p = [0f32; 44]; for i in 0..22 { let (s, q) = (i as f32 * std::f32::consts::TAU / 22.0).sin_cos(); p[2 * i] = x + r * q / a; p[2 * i + 1] = y + r * s; } unsafe { drawPoly(p.as_ptr(), 22, c) } }
/// The rows of the pool table in the corner, as all others; the height over them comes back.
fn corner(r: &[words::Row], _: f32) -> f32 { use crate::{hud_rows as h, pool::session::Button as B}; let v: Vec<h::Row> = r.iter().map(|r| h::Row { size: r.size, bits: r.bits.iter().map(|(m, s)| (match m { words::Mark::Key(b) => h::Mark::Key(match b { B::A => h::Button::A, B::B => h::Button::B, B::X => h::Button::X, B::Y => h::Button::Y, B::Stick => h::Button::Left, B::Look => h::Button::Right, B::Cross => h::Button::Cross }), words::Mark::Text(c) => h::Mark::Text(*c), words::Mark::Gap(k) => h::Mark::Gap(*k) }, s.clone())).collect() }).collect(); hud::corner(&v, 1.0); 0.952 - r.iter().map(|r| r.size * 1.42).sum::<f32>() }
/// The cue lies on the cloth along the near cushion until somebody plays.
const LYING: Cue = Cue { tip: [0.60, 0.47, 0.7715], dir: [0.9985, 0.055, 0.0] };
pub struct Things { pub b: Board, id: [Id; 17], at: [Option<board::Pose>; 17], seen: [bool; 17], last: Instant, tries: u32 }
impl Things {
    pub fn new(b: Board) -> Things { Things { b, id: [Id::default(); 17], at: [None; 17], seen: [true; 17], last: Instant::now(), tries: 0 } }
    pub fn all(&self) -> bool { self.id.iter().all(|&e| e != Id::default()) }
    /// One more of them, at its place, a few times a second.
    pub fn bring(&mut self, t: &Table, b: &Balls) {
        if self.all() || self.tries > 120 || self.last.elapsed().as_millis() < 40 { return } self.last = Instant::now(); let Some(i) = self.id.iter().position(|&e| e == Id::default()) else { return };
        let p = if i < 16 { self.b.ball(t, &b.b[i]).unwrap_or(board::Pose { at: self.b.site([0.0, 0.0, 0.40]), turn: [0.0; 3] }) } else { self.b.cue(&LYING) };
        let mut e = Id::default(); self.tries += 1; if unsafe { spawnObject(KEYS_OF[i], spot(p.at), &mut e) } == 0 || e == Id::default() { return }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(LOD, &[e.0, e.1, 45]); call(KEEP, &[e.0, e.1, 1, 1]); lay(e, p); self.id[i] = e; self.at[i] = Some(p); self.seen[i] = true;
        
    }
    fn set(&mut self, i: usize, p: Option<board::Pose>) {
        let e = self.id[i]; if e == Id::default() { return }
        match p { Some(p) => { if self.at[i] != Some(p) { lay(e, p); self.at[i] = Some(p); } if !self.seen[i] { see(e, true); self.seen[i] = true; } } None => if self.seen[i] { see(e, false); self.seen[i] = false; } }
    }
    pub fn lay(&mut self, t: &Table, b: &Balls, c: Option<&Cue>) { for i in 0..16 { self.set(i, self.b.ball(t, &b.b[i])); } self.set(16, c.map(|c| self.b.cue(c))); }
    pub fn clear(&mut self) { for e in self.id { remove(e); } *self = Things::new(self.b); }
}
/// A man in a good suit (a_m_m_aa_corporate_formal_mixed_high_00).
const PRO: u64 = 0x37E46824DE0001A9;
struct Man { id: Id, post: Id, at: [f32; 2], goal: [f32; 2], way: Vec<[f32; 2]>, since: Instant, shown: bool, face: f32, turned: bool }
fn foot(p: [f32; 2], z: f32) -> V { bd().site([p[0], p[1], z]) }
/// A ball nobody sees over the table's middle, turned as the table is. People are sent to places told from it: sent to places of the world they do
/// not take a step (seen 22 Dec 2026), told from a thing they walk.
fn post() -> Id {
    let p = board::Pose { at: bd().site([0.0, 0.0, 1.0]), turn: [0.0, 0.0, board::YAW] }; let mut e = Id::default(); if unsafe { spawnObject(KEYS_OF[0], spot(p.at), &mut e) } == 0 || e == Id::default() { return Id::default() }
    call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(KEEP, &[e.0, e.1, 1, 1]); see(e, false); lay(e, p); e
}
/// A cue somebody holds beside him while he waits or walks: upright through his right hand, its foot a little behind the hand.
struct Held { id: Id, foot: Option<[f32; 2]>, seen: bool, bone: Option<i32>, tries: u32 }
impl Held {
    fn new() -> Held { Held { id: Id::default(), foot: None, seen: true, bone: None, tries: 0 } }
    fn step(&mut self, man: Id, on: bool, dt: f32) {
        if self.id == Id::default() { if !on || self.tries > 20 { return } self.tries += 1; let mut e = Id::default(); if unsafe { spawnObject(KEYS_OF[16], spot(bd().site([0.0, 0.0, 0.4])), &mut e) } == 0 || e == Id::default() { return } call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(KEEP, &[e.0, e.1, 1, 1]); see(e, false); self.seen = false; self.id = e; }
        if self.bone.is_none() { self.bone = raw(BONE, &[man.0, man.1, joaat("SKEL_R_HAND")]).map(|r| r[0] as u32 as i32).filter(|b| (0..4000).contains(b)); }
        let hand = if on { self.bone.and_then(|b| raw(BONE_AT, &[man.0, man.1, b as u32 as u64])).map(|r| { let p: Point = unsafe { std::mem::transmute(r) }; bd().local(local([p.x, p.y, p.z])) }).filter(|h| h.iter().all(|v| v.is_finite()) && (0.45..1.55).contains(&h[2])) } else { None };
        let Some(h) = hand else { if self.seen { see(self.id, false); self.seen = false; } self.foot = None; return };
        // the foot comes after the hand; standing it is a hand's width nearer the table
        let r = h[0].hypot(h[1]).max(0.1); let to = [h[0] - h[0] / r * 0.05, h[1] - h[1] / r * 0.05]; let k = 1.0 - (-dt * 7.0).exp();
        let q = match self.foot { Some(q) if (q[0] - to[0]).hypot(q[1] - to[1]) < 0.7 => [q[0] + (to[0] - q[0]) * k, q[1] + (to[1] - q[1]) * k], _ => to }; self.foot = Some(q);
        let up = [h[0] - q[0], h[1] - q[1], h[2] - 0.035]; let l = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2]).sqrt(); let d = up.map(|v| v / l);
        lay(self.id, bd().cue(&Cue { tip: [q[0] + d[0] * 1.4984, q[1] + d[1] * 1.4984, 0.035 + d[2] * 1.4984], dir: d })); if !self.seen { see(self.id, true); self.seen = true; }
    }
}
impl Man {
    fn new(p: [f32; 2], face: f32) -> Option<Man> {
        let mut e = Id::default(); if unsafe { spawnPed(PRO, spot(foot(p, 0.02)), board::heading(face), &mut e) } == 0 || e == Id::default() { log("the house pro did not come"); return None }
        call(KEEP, &[e.0, e.1, 1, 1]); call(CALM, &[e.0, e.1, 1]); let m = Man { id: e, post: post(), at: p, goal: p, way: vec![], since: Instant::now(), shown: true, face, turned: false }; m.place(p, face); Some(m)
    }
    fn place(&self, p: [f32; 2], face: f32) { let w = world(foot(p, 0.005)); call(CLEAR, &[self.id.0, self.id.1, 1, 0]); call(PUT_PED, &[self.id.0, self.id.1, xy(w), f(w[2]), 0, 0, 0, 0, f(-1.0)]); call(FACE, &[self.id.0, self.id.1, f(board::heading(face))]); call(STILL, &[self.id.0, self.id.1, u32::MAX as u64]); }
    fn here(&self) -> Option<[f32; 2]> { feet(self.id).map(|p| { let q = bd().local(p); [q[0], q[1]] }) }
    fn go(&self, p: [f32; 2]) { if self.post != Id::default() { call(GO, &[self.id.0, self.id.1, self.post.0, self.post.1, xy([p[0], p[1], 0.0]), f(0.0), f(1.0), 9000, 0]); } }
    /// Walks to where he should be; when nobody sees him he is simply there.
    fn step(&mut self, want: ([f32; 2], f32, bool), other: Option<[f32; 2]>) {
        let (p, face, seen) = want; let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        if !seen { if self.shown { see(self.id, false); self.shown = false; } self.at = p; self.goal = p; self.face = face; self.way.clear(); return }
        if !self.shown { self.place(p, face); see(self.id, true); self.shown = true; self.at = p; self.goal = p; self.face = face; self.way.clear(); self.turned = true; return }
        if far(p, self.goal) > 0.35 { let from = self.here().unwrap_or(self.at); self.goal = p; self.face = face; self.way = board::round(from, p, other); self.since = Instant::now(); self.turned = false; let q = self.way[0]; call(CLEAR, &[self.id.0, self.id.1, 1, 0]); self.go(q); return }
        if let Some(&q) = self.way.first() {
            let h = self.here().unwrap_or(q); let late = self.since.elapsed().as_secs_f32() > 6.0; let last = self.way.len() == 1;
            if far(h, q) < (if last { 0.22 } else { 0.45 }) || late { self.way.remove(0); self.at = h; self.since = Instant::now(); if let Some(&n) = self.way.first() { self.go(n); } else if late { log("he did not get to his place on foot"); self.place(self.goal, self.face); } }
        } else if !self.turned && self.since.elapsed().as_millis() > 250 { self.turned = true; if unsafe { nativeExists(TURN_TO) } != 0 { call(CLEAR, &[self.id.0, self.id.1, 1, 0]); call(TURN_TO, &[self.id.0, self.id.1, f(board::heading(self.face)), 1200]); } }
    }
    fn arrived(&self) -> bool { self.way.is_empty() }
}
fn screen(p: V) -> Option<[f32; 2]> { super::on_screen(p) }
fn paint(o: &Show, a: f32) {
    let mut line = |p: V, q: V, wide: f32, c: u32| if let (Some(u), Some(v)) = (screen(p), screen(q)) { unsafe { drawLine(u[0], u[1], v[0], v[1], wide, c) } };
    for l in &o.lines { line(bd().site(l.a), bd().site(l.b), l.wide * 1.25, l.color); }
    for (p, r, c) in &o.rings { let q = bd().ring(*p, *r); let s: Vec<Option<[f32; 2]>> = q.iter().map(|&v| screen(v)).collect(); for w in s.windows(2) { if let [Some(u), Some(v)] = w { unsafe { drawLine(u[0], u[1], v[0], v[1], 0.0020, *c) } } } }
    let top = corner(&words::rows(o), a);
    if o.power.is_some() || o.spin.is_some() {
        let y = top - 0.026; let mut right = 0.976f32;
        if let Some(t) = o.spin { let r = 0.019; let x = right - r / a; disc(x, y, r + 0.0022, a, 0x0A0D10B0); disc(x, y, r, a, 0xF4EFE2F0); disc(x + t[0] * r * 1.55 / a, y - t[1] * r * 1.55, 0.0044, a, 0xC9372EFF); right = x - (r + 0.014) / a; }
        if let Some(p) = o.power { let (w, h) = (0.120, 0.0095); let x = right - w; let c = if p > 0.88 { 0xE05A3CFF } else { 0xF3CC74FF }; unsafe { drawRect(x - 0.0014 / a, y - h * 0.5 - 0.0014, w + 0.0028 / a, h + 0.0028, 0x0A0D10C8); drawRect(x, y - h * 0.5, w, h, 0x3A3731D0); drawRect(x, y - h * 0.5, w * p, h, c); } }
    }
}
pub struct Game { things: Things, table: usize, blow: bool, e: Evening, cam: u64, me: Id, stood: Option<([f32; 2], bool)>, him: Option<Man>, idea: Option<mpsc::Receiver<Plan>>, plan: Option<Plan>, since: Instant, even: f32, owe: f32, pick: u64, last: Show, place: Option<([f32; 2], f32, bool)>, cues: [Held; 2] }
impl Game {
    pub fn new(me: Id, table: usize, alone: bool) -> Option<Game> {
        let mode = if alone { Mode::Alone } else { Mode::Versus }; ON.store(table, Relaxed);
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64); let e = Evening::new(mode, seed, FRIEND);
        let v = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA"), xy(world(bd().site([-1.6, 0.0, 1.6]))), f(crate::plan::FLOOR + 1.6), 0, 0, f(50.0), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if v == 0 || v == u32::MAX as u64 || !yes(CAM_IS, &[v]) { log("no camera to be had"); return None }
        call(CAM_SHOW, &[1, 0, 0, 1, 0, 0]); call(FREEZE, &[me.0, me.1, 1]); see(me, false);
        let him = if mode == Mode::Versus { Man::new([1.05, 1.70], -2.1) } else { None };
        Some(Game { things: Things::new(bd()), table, blow: false, e, cam: v, me, stood: None, him, idea: None, plan: None, since: Instant::now(), even: 1.0 / 60.0, owe: 0.0, pick: seed, last: Show::default(), place: None, cues: [Held::new(), Held::new()] })
    }
    /// False: he has got up from the table.
    pub fn step(&mut self, pads: &super::Pads, dt: f32, sound: f32) -> bool {
        // even steps: the pictures come at uneven moments, and what rolls by the clock would stumble with them
        self.even += (dt - self.even) * 0.12; self.owe += dt - self.even; let give = self.owe * 0.10; self.owe -= give; let step = (self.even + give).clamp(0.0, 0.10);
        let o = self.e.step(&pad(pads), step); if self.e.done { return false }
        if self.e.wants_thought() && self.idea.is_none() && self.plan.is_none() { let (tx, rx) = mpsc::channel(); let (t, b, m, k, s) = self.e.think_about(); self.idea = Some(rx); std::thread::spawn(move || { let mut c = Chance(s); let _ = tx.send(choose(&t, &b, &m, Side::Him, k, &mut c)); }); }
        if let Some(r) = &self.idea { if let Ok(p) = r.try_recv() { self.plan = Some(p); self.idea = None; } }
        // he shoots when he has thought, and when he has got there
        if let Some(p) = self.plan.take() { self.e.here = self.him.is_none(); self.e.thought(p); }
        if let Some(v) = o.view { let (e, a) = (world(bd().site(v.eye)), world(bd().site(v.aim))); call(CAM_PUT, &[self.cam, xy(e), f(e[2]), 0]); call(CAM_AIM, &[self.cam, xy(a), f(a[2])]); call(CAM_FOV, &[self.cam, f(v.fov)]); }
        for _ in 0..3 { self.things.bring(&self.e.t, &self.e.b); } self.things.lay(&self.e.t, &self.e.b, o.cue.as_ref());
        if let Some((p, face, seen)) = o.me {
            // he is put somewhere else only while nobody looks; what the eye follows stays where it is
            let mine = self.e.mode == Mode::Alone || self.e.m.turn == Side::Me; let old = self.stood;
            let shown = old.is_some_and(|s| s.1); let far = old.is_none_or(|(q, _)| (q[0] - p[0]).hypot(q[1] - p[1]) > 0.05);
            // when the other man needs my place I step aside, once
            let clash = !mine && self.him.as_ref().is_some_and(|h| old.is_some_and(|(q, _)| (h.goal[0] - q[0]).hypot(h.goal[1] - q[1]) < 0.75)); let p = if clash { [p[0], if p[1] > 0.0 { 2.15 } else { -2.15 }] } else { p };
            if mine && seen && !shown || clash || o.cut || old.is_none() || mine && !seen && far && self.since.elapsed().as_millis() > 300 { self.since = Instant::now(); let w = world(foot(p, 0.02)); call(PUT_PED, &[self.me.0, self.me.1, xy(w), f(w[2]), 0, 0, 0, 0, f(-1.0)]); call(FACE, &[self.me.0, self.me.1, f(board::heading(face))]); self.stood = Some((p, shown)); }
            let want = if mine { seen } else { true }; if want != shown || old.is_none() { see(self.me, want); let q = self.stood.map_or(p, |s| s.0); self.stood = Some((q, want)); }
        }
        self.place = o.him.or(self.place); let there = self.stood.map(|s| s.0); if let (Some(h), Some(w)) = (&mut self.him, self.place) { h.step(w, there); self.e.here = h.arrived() && matches!(self.e.phase, Phase::Think(_)) && o.him.is_some(); }
        // whoever is seen and does not shoot has his cue in his hand
        let mine = self.e.mode == Mode::Alone || self.e.m.turn == Side::Me; let shown = self.stood.is_some_and(|s| s.1); self.cues[0].step(self.me, shown && !(mine && o.cue.is_some()), dt);
        if let Some(h) = &self.him { self.cues[1].step(h.id, h.shown && (mine || o.cue.is_none()), dt); }
        for (n, at) in &o.noise { self.pick = self.pick.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); if let Some((file, loud, range)) = words::sound(*n, self.pick >> 33) { noise(&file, bd().site(*at), range, loud * sound, false); } }
        paint(&o, hud::aspect()); self.last = o; true
    }
    /// Every ball lies on the table.
    pub fn ready(&self) -> bool { self.things.all() }
    /// The rack is over: has he won it?
    pub fn result(&self) -> Option<bool> { self.e.m.over.map(|s| s == Side::Me) }
    pub fn end(&mut self) {
        self.things.clear();
        if yes(CAM_IS, &[self.cam]) { call(CAM_SHOW, &[0, 0, 0, 1, 0, 0]); call(CAM_END, &[self.cam, 0]); }
        call(FREEZE, &[self.me.0, self.me.1, 0]); see(self.me, true); if let Some(h) = self.him.take() { remove(h.id); remove(h.post); } for c in &self.cues { remove(c.id); }
    }
}
/// A table nobody plays at: the rack stands ready, the cue lies beside it.
pub struct Idle { things: Things, e: Evening, laid: bool }
impl Idle {
    pub fn new(i: usize) -> Idle { Idle { things: Things::new(Board { at: POOLS[i] }), e: Evening::new(Mode::Alone, 40 + i as u64, FRIEND), laid: false } }
    /// True when one more of them was asked for.
    pub fn keep(&mut self) -> bool { if self.things.all() { if !self.laid { self.laid = true; self.things.lay(&self.e.t, &self.e.b, Some(&LYING)); } return false } self.laid = false; self.things.bring(&self.e.t, &self.e.b); true }
    pub fn clear(&mut self) { if self.laid || self.things.id.iter().any(|e| *e != Id::default()) { self.things.clear(); self.laid = false; } }
}
}
// ---- the small prompts: 1 is the usual button, 3 the upper one
struct Prompts { have: Vec<(u8, String, i32)> }
impl Prompts {
    fn step(&mut self, want: &[(u8, String)]) -> u8 {
        let hit = self.have.iter().filter(|h| h.2 > 0 && unsafe { hudPromptPressed(h.2) } != 0).map(|h| h.0).next().unwrap_or(0);
        if self.have.len() != want.len() || self.have.iter().zip(want).any(|(h, w)| h.0 != w.0 || h.1 != w.1) { self.clear(); for (k, t) in want { let c = CString::new(t.as_str()).unwrap_or_default(); let id = unsafe { if *k == 3 { hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_Y") as u32) } else { hudPrompt(c.as_ptr()) } }; self.have.push((*k, t.clone(), id)); } }
        hit
    }
    fn clear(&mut self) { for h in self.have.drain(..) { if h.2 > 0 { unsafe { hudPromptDelete(h.2); } } } }
}
// ---- all of it
struct Arcade { still: Vec<Piece>, /** the sign over the hockey table, among those */ sign: usize, gifts: [Piece; 3], frames: Vec<Piece>, m: Machines, racks: [billiards::Idle; 2], souls: Vec<Soul>, duties: Vec<Duty>, prompts: Prompts, mine: Option<Mine>, hums: Vec<(What, Hum)>, rested: bool }
impl Arcade {
    fn new() -> Arcade {
        let mut still: Vec<Piece> = FIXED.iter().map(|q| Piece::turned(q.0, q.1, q.2, 90, true)).collect(); for t in POOLS { for (k, key) in TABLE.iter().enumerate() { still.push(Piece::turned(*key, [t[0], t[1], FLOOR], (if k == 0 { -20f32 } else { -110.0 }).to_radians(), 70, true)); } }
        for d in PIN_D { still.push(Piece::turned(BRASS, [-27.369, d, 5.365], (-20f32).to_radians(), 25, true)); }
        let sign = still.len(); still.push(Piece::turned(RINK_SIGN.0, RINK_SIGN.1, RINK_SIGN.2, 70, true)); let toy = LOOSE.iter().find(|q| q.0.starts_with("play_197_prize")).map_or(0, |q| q.1); let gifts = std::array::from_fn(|k| Piece::turned(toy, [-15.74, 224.10 + [0.0, 0.27, -0.27][k], FLOOR + 1.124], (-110f32 + [0.0, -9.0, 11.0][k]).to_radians(), 25, false));
        let souls: Vec<Soul> = roles().into_iter().enumerate().map(|(i, r)| Soul::new(i, r, 0)).collect(); let duties = souls.iter().filter_map(|q| match q.role { Role::Plays(w) if !matches!(w, What::Dance(_)) => Some((q.role, w)), Role::Stands(_, _, 9) => Some((q.role, What::Hockey)), _ => None }).enumerate().map(|(n, (r, w))| Duty::new(r, w, n as u32)).collect();
        let hum = |w: What, n: &'static str, at: V, r: f32, v: f32| (w, Hum::new(n, at, r, v)); let hums = vec![hum(What::Race(0), "lanes/velavolt", [-26.2, 227.8, 5.8], 8.0, 0.55), hum(What::Hoops(0), "lanes/rimvelvet", [-22.5, 227.6, 6.0], 8.0, 0.55), hum(What::Hockey, "lanes/glacerush", [-20.75, 207.3, 5.6], 7.5, 0.50), hum(What::Claw, "lanes/plush_orbit", [-19.43, 228.0, 5.8], 6.5, 0.55), hum(What::Dance(0), "lanes/beatweave", [-14.3, 219.156, 5.8], 9.0, 0.70), hum(What::Pin(0), "pinball/solar_riff", [-28.0, PIN_D[0], 5.8], 6.0, 0.28), hum(What::Retro(1), "retro/reef_flip", [-28.0, RETRO_D[1], 5.8], 6.0, 0.28)];
        Arcade { still, sign, gifts, frames: FRAMES.iter().enumerate().map(|(i, k)| Piece::turned(*k, BANK.0, BANK.1, 70, i == 0)).collect(), m: Machines::new(), racks: [billiards::Idle::new(0), billiards::Idle::new(1)], souls, duties, prompts: Prompts { have: vec![] }, mine: None, hums, rested: false }
    }
    fn standing(&self) -> usize { self.still.iter().chain(&self.frames).filter(|p| p.standing()).count() + self.m.standing() }
    fn clear(&mut self) { self.prompts.clear(); if let Some(mut g) = self.mine.take() { g.end(&mut self.m); } for (_, h) in &mut self.hums { h.end(); } for d in &mut self.duties { d.stop(None); } for q in &mut self.souls { q.end(); q.bad = 0; q.aside = false; } for r in &mut self.racks { r.clear(); } self.m.end(); for p in self.still.iter_mut().chain(&mut self.frames).chain(&mut self.gifts) { p.end(); } self.rested = false; }
}
/// Whose machine is whose: the one he plays at, and the guest's.
fn same(a: What, b: What) -> bool { a == b || matches!((a, b), (What::Pool(i), What::Alone(k)) | (What::Alone(i), What::Pool(k)) if i == k) }
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::ARCADE, 0); room::bends(room::J_ARCADE, 0); unsafe { keyboardHandlerUnregister(typed); if let Some(h) = ARCADE_.as_mut() { h.clear(); } } }
static mut ARCADE_: Option<Arcade> = None;
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); }
    let missing: Vec<u64> = NEEDED.iter().chain(&clip::CALLS).chain(&[TILT, BONE_PLACE, TURN_OF, ON_SCREEN, NUMBER, WALK_TO]).copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect(); if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    unsafe { keyboardHandlerRegister(typed); ARCADE_ = Some(Arcade::new()); } let h = unsafe { ARCADE_.as_mut().unwrap() }; log(&format!("ready: {} things that stay, {} loose parts, {} people", h.still.len(), h.m.parts.len(), h.souls.len())); let file = mods().join("LegendaryArcade99.txt");
    let mut set = Settings::default(); let mut looked = ago(9000); let mut told = Instant::now(); let mut seen = false; let mut done = String::new(); let mut last = Instant::now(); let mut wait = 1000; let mut turn = 0usize; let mut counted = -1; let mut after = ago(9000); let mut near = false; let mut seed = 7u32; let mut book = Book::load(); let mut auto = false; let mut bent = 0usize;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; SAY.store(set.say, Relaxed); log("settings read"); } }
        if !set.on { if h.standing() > 0 { h.clear(); } wait = 1000; continue }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body_)) = him else { wait = 300; continue }; let feet = [body_[0], body_[1], body_[2] - 1.03]; let d = if h.mine.is_some() { 0.0 } else { off(feet) };
        if d > 130.0 { if h.standing() > 0 { h.clear(); room::mine(room::ARCADE, 0); room::bends(room::J_ARCADE, 0); counted = -1; bent = 0; log("put away"); } wait = 600; continue } wait = 0; room::far(d);
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let open = open(hour); let e = evening(hour, minute); let in_ = inside(feet) || h.mine.is_some(); let view = unsafe { gameInView() } != 0 || seen;
        // the things
        let mut made = 0; for p in h.still.iter_mut().chain(&mut h.frames) { if made < 2 && p.keep() { made += 1; } } if d < 34.0 { made += h.m.keep(2 - made.min(2)); if !h.rested && h.m.parts.iter().all(|p| p.p.standing() || p.p.bad > 4) { h.rested = true; h.m.rest(); log("every loose part is at its place"); } } else if d > 46.0 && h.m.standing() > 0 { for u in &mut h.duties { u.stop(None); } h.m.end(); h.rested = false; }
        let taken = h.mine.as_ref().map(|g| g.w); for i in 0..2 { let busy = taken.is_some_and(|w| same(w, What::Pool(i))) && h.mine.as_ref().is_some_and(|g| g.stage != Stage::Dark); if busy || d > 32.0 { h.racks[i].clear(); } else if d < 26.0 && made < 2 { made += h.racks[i].keep() as usize; } }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_millis() as u64); let run = (now / 240) as usize % 4; for (i, p) in h.frames.iter_mut().enumerate() { p.show(i == run); }
        // the sign over the ice goes while he plays there; the plush he took stands on the counter until he leaves it
        let ice = h.mine.as_ref().is_some_and(|g| g.w == What::Hockey && !matches!(g.stage, Stage::Dark | Stage::Near)); let k = h.sign; h.still[k].show(!ice); let got = h.mine.as_ref().map_or(0, |g| if g.w == What::Prizes { g.wins as usize } else { 0 }); for (i, p) in h.gifts.iter_mut().enumerate() { if got > i { p.keep(); p.show(true); } else if p.standing() { p.show(false); } }
        if set.lamps > 0.0 && d < 60.0 { for l in &LAMPS { let w = world(l.0); let n = set.lamps * (3.2 + 2.6 * e) * if open { 1.0 } else { 0.25 }; call(LIGHT, &[xy(w), f(w[2]), l.1[0] as u64, l.1[1] as u64, l.1[2] as u64, f(l.2 * 1.2), f(n)]); } if in_ { for (x, dd, z, n) in FACES { let w = world([x, dd, FLOOR + z]); call(LIGHT, &[xy(w), f(w[2]), 255, 232, 222, f(4.2), f(n * set.lamps)]); } } }
        // over the cloths, in the crane, over the field of the table he plays at
        if set.lamps > 0.0 && d < 32.0 && open { let mut lamp = |p: V, c: [u64; 3], r: f32, n: f32| { let w = world(p); call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(r), f(n * set.lamps)]); }; for (i, t) in POOLS.iter().enumerate() { let n = if h.mine.as_ref().is_some_and(|g| same(g.w, What::Pool(i))) { 9.0 } else { 6.0 }; for s in [-0.68f32, 0.68] { lamp([t[0], t[1] + s, FLOOR + 2.10], [255, 238, 216], 2.9, n); } } lamp([CLAW[0], CLAW[1] - 0.12, FLOOR + 1.80], [255, 244, 236], 1.7, 5.0); lamp([RINK[0], RINK[1], FLOOR + 2.60], [226, 238, 255], 3.0, 5.0); if let Some(What::Pin(i)) = h.mine.as_ref().map(|g| g.w) { lamp([-27.80, PIN_D[i], FLOOR + 1.62], [255, 240, 226], 1.5, 3.6); } }
        // the others
        near = if near { d < 27.0 } else { d < 20.0 }; let mut busy = false; let here: Vec<u64> = h.souls.iter().filter(|q| q.life != Life::None).map(|q| q.key).collect();
        for k in 0..h.souls.len() { let i = (turn + k) % h.souls.len(); let q = &mut h.souls[i]; let want = near && open && i < set.guests; if q.life == Life::None && (busy || !want) { continue } if q.life == Life::Away && !want { q.go(Life::Going); } if q.keep(want, &here) { busy = true; } }
        let mut people = h.souls.iter().filter(|q| q.id != Id::default()).count() as i32; if h.mine.as_ref().is_some_and(|g| matches!(g.w, What::Pool(_)) && matches!(g.toy, Toy::Pool(_))) { people += 1; } if people != counted { counted = people; room::mine(room::ARCADE, people as usize); }
        // whose hands may be on a machine: the hook turns 64 joints at once for all of us; the nearest come first, his own opponent before all
        let own = if h.mine.as_ref().is_some_and(|g| g.fig.is_some()) { 21 } else { 0 }; let free = (64 - room::bent_by_others(room::J_ARCADE) - own).max(0) as usize; let mut list: Vec<(f32, usize)> = vec![];
        for (n, u) in h.duties.iter().enumerate() { let Some(q) = h.souls.iter().find(|q| q.role == u.role) else { continue }; let far_man = matches!(u.role, Role::Stands(..)); let his = taken == Some(What::Hockey) && far_man; if !(near && open) || !h.rested || q.aside || q.id == Id::default() || !matches!(q.life, Life::Shown | Life::Away) || q.alpha < 200 { continue } if taken.is_some_and(|w| same(w, u.w)) && !his { continue } let (p, _) = stands(u.role); let away = gap(p, if let Some(g) = &h.mine { seat_of(g.w).0 } else { feet }); if away > 21.0 { continue } list.push((if his { -9.0 } else { away - if u.fig.is_some() { 2.5 } else { 0.0 } }, n)); }
        list.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut on = vec![false; h.duties.len()]; let mut used = 0; for (_, n) in &list { let c = if matches!(h.duties[*n].w, What::Race(_)) { 20 } else { 14 }; if used + c <= free { used += c; on[*n] = true; } } let two = |on: &Vec<bool>, duties: &Vec<Duty>| duties.iter().enumerate().filter(|(n, u)| u.w == What::Hockey && on[*n]).count(); if taken != Some(What::Hockey) && two(&on, &h.duties) == 1 { for (n, u) in h.duties.iter().enumerate() { if u.w == What::Hockey { on[n] = false; } } }
        for n in 0..h.duties.len() { let u = &mut h.duties[n]; let Some(q) = h.souls.iter_mut().find(|q| q.role == u.role) else { continue }; if u.fig.is_some() && (!on[n] || q.life != Life::Away) { u.stop(Some(q)); } else if on[n] && u.fig.is_none() && q.life == Life::Shown { let (p, l) = stands(u.role); u.fig = Some(Figure::stand(q.id, p, l)); q.go(Life::Away); } if u.fig.as_ref().is_some_and(|g| g.bad) { u.stop(Some(q)); } u.hold(&mut h.m, dt.min(0.1), if taken.is_some() { set.sound * 0.4 } else { set.sound }); }
        if taken != Some(What::Hockey) && h.duties.iter().filter(|u| u.w == What::Hockey && u.posed()).count() == 2 { if h.m.rink.over() { if let hockey::Phase::Over(t, by) = h.m.rink.phase { if t > 5.0 { h.m.rink.again(1 - by); } } } let (s, _) = h.m.run_rink(dt.min(0.1), [None, None]); hear(&s, 0.35 * set.sound); }
        if near && open && h.rested { for i in 0..2 { if taken == Some(What::Dance(i)) { continue } let g = h.souls.iter().any(|q| q.role == Role::Plays(What::Dance(i)) && q.life == Life::Shown && !q.aside); if g { if h.m.floors[i].over { h.m.floors[i] = dance::Floor::new(SONGS[(now / 80_000) as usize % 3], false); } let p = h.m.floors[i].sure(0.05); h.m.run_floor(i, dt.min(0.1), p, None, false); } } }
        let sum: usize = h.duties.iter().map(|u| if u.fig.is_some() { if matches!(u.w, What::Race(_)) { 20 } else { 14 } } else { 0 }).sum::<usize>() + own as usize; if sum != bent { bent = sum; room::bends(room::J_ARCADE, sum); }
        let hush = match taken { Some(What::Dance(_)) => 0.03, Some(_) => 0.25, None => 1.0 }; for (w, a) in &mut h.hums { let r = gap(feet, a.at); let mine = taken.is_some_and(|t| match (t, *w) { (What::Race(_), What::Race(_)) | (What::Hoops(_), What::Hoops(_)) | (What::Dance(_), What::Dance(_)) => true, (a, b) => a == b }); a.step(if in_ && open && r < 10.0 && !mine { set.sound * hush } else { 0.0 }, dt); }
        // orders of a test run
        let mut ask: Option<What> = None; if seen && set.todo != done { done = set.todo.clone(); log(&format!("asked by the file: {done}")); let v: Vec<&str> = done.split_whitespace().collect(); let num = |i: usize| v.get(i).and_then(|x| x.parse::<f32>().ok()); let which = |i: usize| (num(i).unwrap_or(1.0) as usize).saturating_sub(1);
            match v.first() { Some(&"play") => { ask = match v.get(1) { Some(&"pin") => Some(What::Pin(which(2).min(2))), Some(&"retro") => Some(What::Retro(which(2).min(2))), Some(&"race") => Some(What::Race(which(2).min(1))), Some(&"hoops") => Some(What::Hoops(which(2).min(1))), Some(&"dance") => Some(What::Dance(which(2).min(1))), Some(&"claw") => Some(What::Claw), Some(&"hockey") => Some(What::Hockey), Some(&"prizes") => Some(What::Prizes), Some(&"pool") => Some(What::Pool(which(2).min(1))), Some(&"alone") => Some(What::Alone(which(2).min(1))), _ => None }; auto = v.contains(&"auto"); }
                Some(&"auto") => auto = v.get(1) != Some(&"off"), Some(&"tickets") => book.tickets = num(1).unwrap_or(0.0) as u32,
                Some(&"key") => if let Some(g) = &mut h.mine { let mut p = Pads::default(); let mut long = 0.12; for k in &v[1..] { match *k { "a" => p.a = true, "b" => p.b = true, "x" => p.x = true, "y" => p.y = true, "lb" => p.lb = true, "rb" => p.rb = true, "up" => p.up = true, "down" => p.down = true, "left" => p.left = true, "right" => p.right = true, "view" => p.view = true, "gas" => p.rt = 1.0, k => if let Some((q, n)) = k.split_once('=') { let n = n.parse().unwrap_or(0.0); match q { "lx" => p.lx = n, "ly" => p.ly = n, "t" => long = n, _ => {} } } } } auto = false; g.hands.order = Some((p, Instant::now(), long)); }, _ => {} } }
        let gone = yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) || yes(DEAD, &[me.0, me.1]);
        if let Some(mut g) = h.mine.take() {
            if gone || g.me != me || !yes(EXISTS, &[me.0, me.1]) { g.end(&mut h.m); for q in &mut h.souls { q.move_to(false); } after = Instant::now(); continue } let slow = dt.min(0.1) * if seen { set.pace } else { 1.0 }; if auto && g.stage == Stage::Play { let p = g.alone(&h.m); g.hands.order = Some((p, Instant::now(), 0.05)); }
            let what = g.step(&mut h.m, &set, &mut book, if view { slow } else { 0.0 }, view, seen); if g.stage != Stage::Dark { deaf(); }
            let k = g.dark(); if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k * 255.0) as u32) } }
            match what { Do::Clear => for q in &mut h.souls { if let Role::Plays(w) = q.role { if same(w, g.w) { for u in &mut h.duties { if u.role == q.role { if let Some(mut f_) = u.fig.take() { f_.end(); } } } q.move_to(true); } } }, Do::Done => { g.end(&mut h.m); for q in &mut h.souls { q.move_to(false); } after = Instant::now(); log(&format!("he leaves {:?}", g.w)); continue } Do::Nothing => {} } h.mine = Some(g);
        } else {
            let k = after.elapsed().as_secs_f32(); if k < 0.4 && view { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, ((1.0 - k / 0.4) * 255.0) as u32) } } let free = !gone && view && after.elapsed().as_millis() > 1200 && in_ && open && h.rested && !yes(ANY, &[me.0, me.1, 0]);
            let at = if free { asks(feet) } else { None }; let want: Vec<(u8, String)> = match at { Some(What::Pool(i)) => vec![(1, says(What::Pool(i))), (3, says(What::Alone(i)))], Some(What::Prizes) if book.tickets == 0 => vec![], Some(w) => vec![(1, says(w))], None => vec![] }; let hit = h.prompts.step(&want);
            let go = ask.or(match (hit, at) { (1, Some(w)) => Some(w), (3, Some(What::Pool(i))) => Some(What::Alone(i)), _ => None }); if let Some(w) = go { h.prompts.clear(); seed = seed.wrapping_mul(33).wrapping_add(now as u32 | 1); let came = if in_ { feet } else { let (p, l) = seat_of(w); [p[0] - l[0] * 0.5, p[1] - l[1] * 0.5, FLOOR] }; let l = seat_of(w).1; h.mine = Some(Mine::new(w, me, [came[0], came[1], FLOOR], heading(l), seed)); log(&format!("he plays {w:?}")); }
        }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); let s: Vec<String> = h.souls.iter().map(|q| format!("{:?}{}", q.life, if q.aside { "*" } else { "" })).collect(); log(&format!("{} pieces, people {people} {s:?}, joints {bent} (others {}), him {:.2} {:.2} {:.2}, posed {:?}, his {:?}, rink {:?}, pins {:?}", h.standing(), room::bent_by_others(room::J_ARCADE), feet[0], feet[1], feet[2], h.duties.iter().filter(|u| u.posed()).map(|u| u.w).collect::<Vec<_>>(), h.mine.as_ref().map(|g| (g.w, g.stage, g.t)), h.m.rink.score, h.m.pins.iter().map(|p| p.score).collect::<Vec<_>>())); }
    }
}
impl Mine {
    /// A test run watches the machine play itself.
    fn alone(&self, m: &Machines) -> Pads { let mut p = Pads::default(); match self.w { What::Pin(i) => { let (q, pull) = m.pins[i].guess(); p.lb = q[0]; p.rb = q[1]; p.a = pull || m.pins[i].over && (self.clock * 2.0) as u32 % 4 == 0; } What::Hoops(i) => { let c = &m.cages[i]; p.a = if c.playing { c.hand().is_some() && c.power.is_none_or(|q| q < hoops::RIGHT - 0.02) } else { false }; p.lx = -(c.basket * 0.8 / 0.24); } What::Dance(i) => if self.chosen { let q = m.floors[i].sure(0.02); p.left = q[0]; p.up = q[1]; p.down = q[2]; p.right = q[3]; } else { p.a = self.t > 1.0 && self.won == 0; },
        What::Race(_) => if let Toy::Race(r) = &self.toy { p.rt = 1.0; p.lx = (-r.x * 1.6).clamp(-1.0, 1.0); }, What::Retro(k) => if let Toy::Retro(r) = &self.toy { let _ = r; p.a = (self.clock * if k == 1 { 2.6 } else { 5.0 }) as u32 % 2 == 0; p.lx = (self.clock * 1.7).sin().signum() * ((self.clock * 0.9).sin() > -0.4) as u8 as f32; }, What::Claw => if let Some((i, d)) = m.crane.under() { let q = m.crane.prizes[i].p; let c = m.crane.at; if d < 0.012 { p.a = true; } else { p.lx = -((q[0] - c[0]) * 9.0).clamp(-1.0, 1.0); p.ly = ((q[1] - c[1]) * 9.0).clamp(-1.0, 1.0); } }, What::Hockey => { let b = m.rink.puck; let a = m.rink.men[0].at; let mine = b[1] < -0.05; let to = if mine { [b[0], b[1] - 0.10] } else { [b[0] * 0.5, -0.80] }; let v = [(to[0] - a[0]) * 7.0, (to[1] - a[1]) * 7.0]; let v = if mine && (b[0] - a[0]).abs() < 0.05 && b[1] - a[1] < 0.35 { [v[0], 1.0] } else { v }; p.lx = -v[0].clamp(-1.0, 1.0); p.ly = v[1].clamp(-1.0, 1.0); } _ => {} } p }
}
/// Light on faces where people stand and play: x, d, height, how much.
const FACES: [(f32, f32, f32, f32); 7] = [(-25.9, 212.2, 1.9, 5.0), (-25.9, 219.0, 1.9, 4.0), (-24.6, 225.2, 1.9, 5.0), (-20.6, 225.2, 1.9, 5.0), (-16.6, 219.2, 1.9, 5.0), (-20.75, 205.0, 1.9, 4.0), (-17.4, 224.2, 1.9, 4.0)];
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

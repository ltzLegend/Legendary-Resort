//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
use crate::{hud_rows::*, plan::*, room};
use std::{ffi::{c_char, c_void, CStr, CString}, sync::{atomic::{AtomicBool, AtomicU32, Ordering, Ordering::*}, Mutex}, time::{Duration, Instant}};
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
impl Id { pub fn valid(&self) -> bool { *self != Id::default() } }
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[repr(C)] #[derive(Clone, Copy, Default)] struct PadState { buttons: u16, left: u8, right: u8, sticks: [i16; 4] }
#[repr(C)] #[derive(Clone, Copy)] struct Who(u64, u64);
type Heard = extern "C" fn(*const c_char, *const c_char, *mut c_void); type Typed = extern "C" fn(u32, u16, u8, i32, i32, i32, i32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;   
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn drawPoly(p: *const f32, n: i32, c: u32); fn drawTextFont(s: *const c_char, x: f32, y: f32, size: f32, c: u32, align: i32, font: i32); fn getTextWidthFont(s: *const c_char, size: f32, font: i32) -> f32;
    fn createTextureFromPixels(px: *const u32, w: i32, h: i32) -> i32; fn drawImage(t: i32, x: f32, y: f32, w: f32, h: f32, o: f32); fn getPadState(out: *mut PadState) -> i32; fn blockGameInput(what: u32); fn keyboardHandlerRegister(h: Typed); fn keyboardHandlerUnregister(h: Typed);
    fn audioPlayAt(path: *const u16, at: Xyz, range: f32, volume: f32, again: i32) -> i32; fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32;
    fn eventEmit(name: *const c_char, json: *const c_char) -> i32; fn eventSubscribe(m: *mut c_void, name: *const c_char, h: Heard, ctx: *mut c_void) -> i32; fn eventUnsubscribe(id: i32) -> i32;
    fn outfitSave(p: Who) -> u32; fn outfitApply(p: Who, look: u32) -> i32; fn outfitRelease(look: u32);
}
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106; const ANY: u64 = 0x7F07AEBCA854B5CF;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE; const HOLD_OFF: u64 = 0xF863094301664992; const CLEAR: u64 = 0xE9500D321E10C3ED;
const TIE: u64 = 0x54F86920946442C7; const NUMBER: u64 = 0x3893EDB145357016;
const CAM: u64 = 0xD81D29F467466460; const CAM_AIM: u64 = 0xE3C5BF3D6B74C6CB; const CAM_SHOW: u64 = 0x1B6BD1B0CCD7EE98; const CAM_END: u64 = 0x2802AEBAB1981F49; const CAM_IS: u64 = 0x89B028FBEAC52BA8; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const CAM_PUT: u64 = 0x611B6219061182BE; const CAM_FOV: u64 = 0x77262BD6D89991A6;
const LIGHT: u64 = 0xF206D80B2D261FB3; const MINUTE: u64 = 0x47DC2440B1E9DDCE;
const NEEDED: [u64; 40] = [PLAYER, POSITION, IN_CAR, DEAD, HOUR, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, ANY, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, HOLD_OFF, CLEAR, TIE, NUMBER, CAM, CAM_AIM, CAM_SHOW, CAM_END, CAM_IS, ASPECT, CAM_PUT, CAM_FOV, LIGHT, MINUTE];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryBoutique95 {s}")) { unsafe { logLine(c.as_ptr()) } } }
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
#[path = "../../steakhouse/src/hud.rs"] mod hud;
mod worn { include!("../../floor/code/worn.rs"); }
mod merch { include!("../../floor/code/merch.rs"); }
mod closet { include!("closet.rs"); }
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let mut p = mods().join("Standing41D").join("sounds").join("shop"); for q in name.split('/') { p.push(q); } p.set_extension("wav"); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
/// A noise that goes on, louder or softer.
struct Hum { name: &'static str, at: V, range: f32, full: f32, id: i32, gain: f32, sent: f32 }
impl Hum { fn new(name: &'static str, at: V, range: f32, full: f32) -> Hum { Hum { name, at, range, full, id: 0, gain: 0.0, sent: -1.0 } }
    fn step(&mut self, want: f32, dt: f32) { let want = want * self.full; self.gain += (want - self.gain).clamp(-dt * 0.8, dt * 0.8); if self.gain > 0.005 && self.id <= 0 { self.id = noise(self.name, self.at, self.range, self.gain.max(0.01), true); self.sent = self.gain; } else if self.id > 0 { if self.gain <= 0.004 && want <= 0.0 { self.end(); } else if (self.gain - self.sent).abs() > 0.012 { self.sent = self.gain; unsafe { audioVolume(self.id, self.gain); } } } }
    fn end(&mut self) { if self.id > 0 { unsafe { audioStop(self.id); } } self.id = 0; self.gain = 0.0; self.sent = -1.0; } }
// ---- buttons
static KEYS: AtomicU32 = AtomicU32::new(0);
extern "C" fn typed(code: u32, _: u16, _: u8, _: i32, _: i32, _: i32, up: i32) { crate::hands::press(&KEYS, code, up); }
struct Buttons { was: u32, since: Instant, again: Instant, stick: [f32; 2] }
impl Buttons { fn new() -> Buttons { KEYS.store(0, Release); Buttons { was: 0xFFFF, since: Instant::now(), again: Instant::now(), stick: [0.0; 2] } }
    fn read(&mut self) -> Option<Key> { let mut s = PadState::default(); unsafe { getPadState(&mut s); } let a = |v: i16| { let v = v as f32 / 32767.0; if v.abs() < 0.18 { 0.0 } else { (v - 0.18 * v.signum()) / 0.82 } }; self.stick = [a(s.sticks[2]), a(s.sticks[3])];
        let mut now = s.buttons as u32 | crate::hands::choosing(KEYS.load(Acquire)); if now & 0x100 != 0 { now |= 4; } if now & 0x200 != 0 { now |= 8; } let now = now & 0x300C; let new = now & !self.was; if now != self.was { self.since = Instant::now(); self.again = Instant::now(); } self.was = now;
        let k = if new != 0 { new } else if now & 12 != 0 && self.since.elapsed().as_millis() > 430 && self.again.elapsed().as_millis() > 150 { self.again = Instant::now(); now & 12 } else { 0 };
        [(4, Key::Left), (8, Key::Right), (0x1000, Key::Yes), (0x2000, Key::Back)].iter().find(|q| k & q.0 != 0).map(|q| q.1) } }
const DEAF: [u64; 17] = [0x4D8FB4C1, 0xFDA83190, 0x8FD015D8, 0xD27782E3, 0x7065027D, 0xB4E465B5, 0xDB096B85, 0xDE794E3E, 0x750C8010, 0xE30CD707, 0x06052D11, 0xD9D0E1C0, 0xB2F377E8, 0x07CE1E61, 0xF84FA74F, 0x8FFC75D6, 0xCEFD9220];
fn deaf() { unsafe { blockGameInput(1 | 2 | 8); if nativeExists(HOLD_OFF) != 0 { for c in DEAF { call(HOLD_OFF, &[0, c, 1]); } } } }
/// In the shop nobody jumps or climbs (A at a rail made him climb the shelf and leave through the ceiling); at a rail A takes the thing.
static mut SHOP_PAD: Option<Buttons> = None;
fn taken(feet: V, rail: bool) -> bool {
    if gap(feet, [-57.9, 122.4, 4.47]) < 13.0 && (feet[2] - 4.47).abs() < 2.5 && unsafe { nativeExists(HOLD_OFF) } != 0 { for c in [0xD9D0E1C0u64, 0xCEFD9220] { call(HOLD_OFF, &[0, c, 1]); } }
    let p = unsafe { &mut *std::ptr::addr_of_mut!(SHOP_PAD) }; if !rail { *p = None; return false } matches!(p.get_or_insert_with(Buttons::new).read(), Some(Key::Yes))
}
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
// ---- words with the plugin that keeps the casino's money (LegendaryFloor41)
static MAIL: Mutex<Vec<(u32, bool, u64)>> = Mutex::new(Vec::new()); static EARS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
fn number(s: &str, k: &str) -> Option<u64> { let i = s.find(&format!("\"{k}\":"))? + k.len() + 3; let t: String = s[i..].chars().skip_while(|c| *c == ' ').take_while(|c| c.is_ascii_digit()).collect(); t.parse().ok() }
extern "C" fn heard(_: *const c_char, json: *const c_char, _: *mut c_void) { if json.is_null() { return } let Ok(j) = (unsafe { CStr::from_ptr(json) }.to_str()) else { return }; if let (Some(i), Some(ok), Some(s)) = (number(j, "id"), number(j, "ok"), number(j, "spare")) { if let Ok(mut m) = MAIL.lock() { if m.len() < 64 { m.push((i as u32, ok == 1, s)); } } } }
fn tell(json: &str) { if let Ok(c) = CString::new(json) { unsafe { eventEmit(c"legendary.bet".as_ptr(), c.as_ptr()); } } }
// ---- the camera
#[derive(Clone, Copy, PartialEq, Debug)] struct View { eye: V, aim: V, fov: f32 }
fn camera(cam: &mut u64, v: View) { let (e, a) = (world(v.eye), world(v.aim)); if *cam == 0 { let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(v.fov), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return } *cam = c; call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 0, 0, 1, 0, 0]); return } call(CAM_PUT, &[*cam, xy(e), f(e[2])]); call(CAM_AIM, &[*cam, xy(a), f(a[2])]); call(CAM_FOV, &[*cam, f(v.fov)]); }
fn cam_off(cam: &mut u64, ms: u64) { if *cam != 0 && yes(CAM_IS, &[*cam]) { call(CAM_SHOW, &[0, (ms > 0) as u64, ms, 1, 0, 0]); call(CAM_END, &[*cam, 0]); } *cam = 0; }
// ---- the others
const GUESTS: [u64; 14] = [0x37E46824DE0001A9, 0x05FE32FB3876D61D, 0xF383E91505DB5484, 0x14025792E77E3CF0, 0x91D8F38C82134E06, 0x7059B405E39238C3, 0xC0234446BB032630, 0x9E64B8BEF9416991, 0xF404154F7CFDECAE, 0x99639DB7E96597F0, 0xD4CB29AF7A2C9401, 0x5E71AA00C46D8770, 0x462CA4008CE9CB29, 0xFD8BE3600D59CC8B];
const HOUSE: [u64; 2] = [0x15351206AFC0F40F, 0xD1C2D92A76D4C40C];
fn looks(i: usize, turn: u32, here: &[u64]) -> u64 { match ROLES[i] { Role::Desk => HOUSE[0], Role::Bar => HOUSE[1], _ => { let k = mix(i as u32 + 11, turn) as usize; (0..GUESTS.len()).map(|j| GUESTS[(k + j) % GUESTS.len()]).find(|m| !here.contains(m)).unwrap_or(GUESTS[k % GUESTS.len()]) } } }
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Change, Going }
struct Soul { i: usize, key: u64, woman: bool, id: Id, life: Life, since: Instant, rest: Instant, act: &'static str, turn: u32, alpha: i32, bad: u32, tries: u32, put: V }
impl Soul {
    fn new(i: usize, turn: u32) -> Soul { Soul { i, key: 0, woman: false, id: Id::default(), life: Life::None, since: ago(9000), rest: ago(9000), act: "", turn, alpha: 0, bad: 0, tries: 0, put: [0.0; 3] } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); } fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn end(&mut self) { erase(&mut self.id, true); let b = self.bad; *self = Soul::new(self.i, self.turn + 1); self.bad = b; }
    fn begin(&mut self, s: &Settings, client: bool) { let (p, l) = stands(ROLES[self.i]); let w = world(p); let Id(a, b) = self.id; self.put = p; self.act = does(ROLES[self.i], self.turn); call(FREEZE, &[a, b, 0]); call(CLEAR, &[a, b, 1, 0]); call(AT_SEAT, &[a, b, joaat(self.act), xy(w), f(w[2]), f(heading(l)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); }
    fn at_it(&mut self) -> bool { yes(USING, &[self.id.0, self.id.1, joaat(self.act)]) }
    /// One step; true when somebody was asked for or made in this turn. `here`: the looks of the others.
    fn keep(&mut self, wanted: bool, client: bool, s: &Settings, here: &[u64]) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { self.id = Id::default(); self.end(); return false } if self.bad > 5 { return false } let Id(a, b) = self.id; let (p, l) = stands(ROLES[self.i]);
        match self.life {
            Life::None => { if !wanted || self.ms() < 200 || self.rest.elapsed().as_millis() < 5000 || !room::room(3) { return false } self.key = looks(self.i, self.turn, here); call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world([p[0], p[1], FLOOR]); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(l), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryBoutique95"); self.rest = Instant::now(); self.go(Life::None); return true }
                self.id = e; call(DISPLAY, &[e.0, e.1, 0]); call(ALPHA, &[e.0, e.1, 0, 0]); call(BLOCK, &[e.0, e.1, 1]); call(TOUCH, &[e.0, e.1, 0, 0, 0]); self.begin(s, client); self.go(Life::Coming); true }
            Life::Coming | Life::Change => { if self.at_it() && self.ms() > 600 { call(FREEZE, &[a, b, 1]); if self.life == Life::Coming { call(DISPLAY, &[a, b, 1]); } self.tries = 0; self.go(Life::Shown); } else if self.ms() > 7500 { log(&format!("{:?} does not begin {}", ROLES[self.i], self.act)); self.turn += 1; self.tries += 1; if self.tries < 3 { self.begin(s, client); self.go(self.life); } else { self.bad += 1; self.end(); } } false }
            Life::Shown => { if self.alpha < 255 { self.alpha = (self.alpha + 9).min(255); call(ALPHA, &[a, b, self.alpha as u64, 0]); } if !wanted { self.go(Life::Going); return false }
                if self.put != p || self.act != does(ROLES[self.i], self.turn) { self.begin(s, client); self.go(Life::Change); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 600).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { self.end(); } false }
        }
    }
}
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
// ---- his visit to a private room
/// The kinds a thing of the house does not go with: the game's hats; under the house's cap the hair would come through.
const HATS: u32 = 0x9925C067; const HAIR: u32 = 0x864B03AE;
/// The kinds that cover his chest, and the plain white shirt that goes with everything.
const TEES: u32 = 0xB7174333; const SHIRTS: u32 = 0x1B3E549C; const HOODIES: u32 = 0x70D4BE6A; const JACKETS: u32 = 0xB82D0DBA; const WHITE_TEE: u32 = 0x51630872;
struct Fitting { f: Fit, me: Id, came: V, faces: [f32; 2], look: u32, room: usize, cam: u64, hands: Buttons, on: Option<usize>, keep: bool, order: Option<(u32, Instant)>, started: Instant }
impl Fitting {
    fn new(rail: Rail, at: usize, me: Id, came: V, room: usize) -> Fitting { let me_ = Who(me.0, me.1); let look = unsafe { outfitSave(me_) }; Fitting { f: Fit::new(rail, at), me, came, faces: rail.at().1, look, room, cam: 0, hands: Buttons::new(), on: None, keep: false, order: None, started: Instant::now() } }
    fn stage(&self) -> (V, [f32; 2]) { let r = &ROOMS[self.room]; ([r.2[0] - r.3[0] * 0.10, r.2[1] - r.3[1] * 0.10, r.2[2]], [-r.3[0], -r.3[1]]) }
    fn view(&self) -> View { let (p, l) = self.stage(); let v = self.f.rail.view(); let left = [l[1], -l[0]]; let at = |k: f32, z: f32| [p[0] + l[0] * k + left[0] * v[4], p[1] + l[1] * k + left[1] * v[4], FLOOR + z]; View { eye: at(v[0], v[1]), aim: at(0.0, v[2]), fov: v[3] } }
    fn put(&self) { let (p, l) = self.stage(); let w = world(p); let Id(a, b) = self.me; call(CLEAR, &[a, b, 1, 0]); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading(l))]); }
    fn turn(&self) { let (_, l) = self.stage(); let (s, c) = self.f.turn.sin_cos(); call(HEADING, &[self.me.0, self.me.1, f(heading([l[0] * c - l[1] * s, l[0] * s + l[1] * c]))]); }
    /// The piece goes on (the curtain is shut meanwhile).
    fn wear(&mut self, i: usize, cap: &mut Cap, s: &Settings) {
        let it = &self.f.rail.goods()[i]; self.on = None; let him = Who(self.me.0, self.me.1); if self.look != 0 { unsafe { outfitApply(him, self.look); } for _ in 0..6 { unsafe { scriptWait(0) } } }
        let ok = if it.tied != 0 { worn::strip(self.me, &[HATS]); cap.on(self.me, it.tied, s) } else { if self.f.rail == Rail::Caps { cap.off(); } if it.id == merch::HOOD { merch::ours(); } if self.f.rail == Rail::Watches { self.sleeves(); } if self.f.rail == Rail::Suits { for &c in it.with.iter().filter(|&&c| c != 0) { worn::wear(self.me, c); } } let on = worn::wear_pack(self.me, it.id, it.pack); if self.f.rail == Rail::Jackets && it.with[0] != 0 && !worn::worn(self.me).iter().any(|p| p.1 == TEES || p.1 == SHIRTS) { worn::wear(self.me, it.with[0]); } on }; if !ok { log(&format!("\"{}\" ({:08X}) does not go on", it.name, it.id)); } self.on = Some(i);
    }
    /// Before the mirror a watch wants a bare wrist: what has long sleeves makes room for a shirt with short ones, until he goes out.
    fn sleeves(&self) { let long = [HOODIES, JACKETS, SHIRTS]; if worn::worn(self.me).iter().any(|p| long.contains(&p.1)) { worn::strip(self.me, &[HOODIES, JACKETS]); worn::wear(self.me, WHITE_TEE); } }
    fn leave(&mut self) { cam_off(&mut self.cam, 0); let Id(a, b) = self.me; let own = self.keep && self.f.rail == Rail::Watches; if (!self.keep || own) && self.look != 0 { unsafe { outfitApply(Who(a, b), self.look); } if own { for _ in 0..6 { unsafe { scriptWait(0) } } let it = self.f.item(); worn::wear_pack(self.me, it.id, it.pack); } } if self.look != 0 { unsafe { outfitRelease(self.look); } self.look = 0; } let w = world(self.came); call(CLEAR, &[a, b, 1, 0]); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading([-self.faces[0], -self.faces[1]]))]); call(FREEZE, &[a, b, 0]); unsafe { blockGameInput(0); } }
}
/// The house's own cap: a thing tied to his head, his until he takes another hat or puts it back.
struct Cap { id: Id, key: u64, who: Id }
impl Cap {
    fn off(&mut self) { erase(&mut self.id, false); self.key = 0; }
    fn on(&mut self, who: Id, key: u64, s: &Settings) -> bool {
        self.off(); for _ in 0..240 { if yes(LOADED, &[key]) { break } call(REQUEST, &[key, 0]); unsafe { scriptWait(0) } } let Some(w) = place(who) else { return false }; let mut e = Id::default(); if unsafe { spawnObject(key, Xyz(w[0], w[1], w[2] + 1.0, 0.), &mut e) } == 0 || e == Id::default() { return false }
        call(MISSION, &[e.0, e.1, 1, 1]); call(TOUCH, &[e.0, e.1, 0, 0, 0]); let n = raw(NUMBER, &[who.0, who.1, joaat("SKEL_Head")]).map_or(-1, |r| r[0] as i32); let o = s.cap; let (p, t) = ([o[0], o[1], o[2]], [o[3].to_radians(), o[4].to_radians(), o[5].to_radians()]);
        call(TIE, &[e.0, e.1, who.0, who.1, n as u32 as u64, xy(p), f(p[2]), xy(t), f(t[2]), 0, 0, 0, 0, 2, 1]); *self = Cap { id: e, key, who }; true
    }
}
// ---- what he owns, kept beside the wallet
/// Where his things are written down; a run that is only watched writes nothing there.
fn closet() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().and_then(|q| q.parent()).map(|s| s.join("LegendaryCloset.txt"))).unwrap_or_default() }
fn wears() -> bool { std::fs::read_to_string(closet()).unwrap_or_default().lines().any(|l| l.trim() == "# he wears the cap of the house") }
fn owned() -> Vec<String> { std::fs::read_to_string(closet()).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect() }
fn put_down(have: &[String], cap: bool) { if watched() { return } let away = unsafe { HOUSE_.as_ref() }.map_or(String::new(), |h| h.closet.lines()); if let Err(e) = std::fs::write(closet(), format!("# what he bought in the Legendary Boutique\n{}{away}{}\n", if cap { "# he wears the cap of the house\n" } else { "" }, have.join("\n"))) { log(&format!("the closet cannot be written: {e}")); } }
fn own_it(have: &mut Vec<String>, name: &str, keep: bool, cap: bool) { if have.iter().any(|h| h == name) { return } have.push(name.into()); if keep { put_down(have, cap); } }
// ---- all of it
struct House { still: Vec<Piece>, open: Vec<Piece>, shut: Vec<Piece>, souls: Vec<Soul>, prompts: Prompts, fit: Option<Fitting>, music: Hum, cap: Cap, have: Vec<String>, /** his wardrobe in the penthouse */ closet: closet::Closet }
impl House {
    fn new() -> House { House { still: FIXED.iter().map(|q| Piece::turned(q.0, q.1, q.2, 90, true))
            .chain(static_forms().map(|(key, at, yaw)| Piece::turned(key, at, yaw, 42, true)))
            .collect(), open: ROOMS.iter().map(|r| Piece::turned(CURTAIN[0], r.0, r.1, 60, true)).collect(), shut: ROOMS.iter().map(|r| Piece::turned(CURTAIN[1], r.0, r.1, 60, false)).collect(), souls: (0..ROLES.len()).map(|i| Soul::new(i, 0)).collect(), prompts: Prompts { have: vec![] }, fit: None, music: Hum::new("lounge", [-57.9, 122.4, 6.3], 15.0, 0.34), cap: Cap { id: Id::default(), key: 0, who: Id::default() }, have: owned(), closet: closet::Closet::new() } }
    fn pieces(&mut self) -> impl Iterator<Item = &mut Piece> { self.still.iter_mut().chain(&mut self.open).chain(&mut self.shut) }
    fn standing(&mut self) -> usize { self.pieces().filter(|p| p.standing()).count() }
    fn curtain(&mut self, r: usize, open: bool, sound: f32) { if self.open[r].want != open { noise(if open { "curtain_open" } else { "curtain_shut" }, ROOMS[r].0, 14.0, 0.8 * sound, false); } self.open[r].show(open); self.shut[r].show(!open); }
    fn clear(&mut self) { self.prompts.clear(); self.closet.end(); if let Some(mut r) = self.fit.take() { r.leave(); } self.music.end(); for s in &mut self.souls { s.end(); s.bad = 0; } for p in self.pieces() { p.end(); } }
}
fn row(b: &str, t: &str, r: Row) -> Row { if b == "+" { r.key(Button::Cross, t) } else { r.key(if b == "A" { Button::A } else { Button::B }, t) } }
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::SUITES, 0); if let Ok(mut e) = EARS.lock() { for i in e.drain(..) { unsafe { eventUnsubscribe(i); } } } unsafe { keyboardHandlerUnregister(typed); if let Some(h) = HOUSE_.as_mut() { h.cap.off(); h.clear(); } } }
static mut HOUSE_: Option<House> = None;
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); }
    let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect(); if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    if let Ok(mut e) = EARS.lock() { e.push(unsafe { eventSubscribe(MODULE, c"legendary.cash".as_ptr(), heard, std::ptr::null_mut()) }); } unsafe { keyboardHandlerRegister(typed); HOUSE_ = Some(House::new()); } let h = unsafe { HOUSE_.as_mut().unwrap() };
    log(&format!("ready: static runway, {} rails with {} pieces, he owns {}", RAILS.len(), RAILS.iter().map(|r| r.goods().len()).sum::<usize>(), h.have.len())); let file = mods().join("LegendaryBoutique95.txt");
    let mut set = Settings::default(); let mut stock = ago(9000); let mut dressed = false; let mut capped = false; let mut looked = ago(9000); let mut told = Instant::now(); let mut seen = false; let mut done = String::new(); let mut last = Instant::now(); let mut wait = 1000; let mut turn = 0usize; let mut counted = 0; let mut after = ago(9000); let mut serial = 95000u32; let mut lastat = [0usize; 8]; let mut near = false;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); seen = watched(); let text = std::fs::read_to_string(&file).unwrap_or_default(); if h.fit.is_none() { if let Some(t) = fill(&text) { log(&t); } } let s = Settings::read(&text); if s != set { set = s; log("settings read"); } }
        if !set.on { if h.standing() > 0 { h.clear(); } wait = 1000; continue }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03];
        if h.cap.id.valid() && (h.cap.who != me && h.fit.is_none()) { h.cap.off(); }
        let d = gap(feet, MIDDLE); let level = (feet[2] - FLOOR).abs(); if h.fit.is_none() && (d > 95.0 || level > 60.0) { if h.standing() > 0 { h.clear(); room::mine(room::SUITES, 0); counted = 0; log("put away"); } wait = 500; continue } wait = 0; room::far(d);
        // his wardrobe upstairs: what he bought here hangs in it
        { let House { closet, cap, have, fit, .. } = &mut *h; if fit.is_none() { let gone = yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) || yes(DEAD, &[me.0, me.1]); let may = (unsafe { gameInView() } != 0 || seen) && !yes(ANY, &[me.0, me.1, 0]); if closet.step(me, feet, dt, may, gone, seen, have, cap, &set) { continue } } }
        if d < 85.0 { let mut made = 0; for p in h.pieces() { if made < 2 && p.keep() { made += 1; } } }
        // the shop is open from the morning until long after midnight
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let open = !(3..9).contains(&hour); if set.lamps > 0.0 && d < 62.0 { let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let e = evening(hour, minute); for l in &LAMPS { let w = world(l.0); let n = set.lamps * (l.4 * 10.0 * e + l.3 * 5.0 * (1.0 - e)) * if open { 1.0 } else { 0.35 } * if inside(feet) { 1.0 } else { 2.2 }; if n > 0.01 { call(LIGHT, &[xy(w), f(w[2]), l.1[0] as u64, l.1[1] as u64, l.1[2] as u64, f(l.2 * 1.25), f(n)]); } } } near = if near { d < 42.0 && level < 5.0 } else { d < 34.0 && level < 3.0 }; let mut busy = false; let mut people = 0; let looks: Vec<u64> = h.souls.iter().filter(|q| q.life != Life::None).map(|q| q.key).collect();
        for k in 0..h.souls.len() { let i = (turn + k) % h.souls.len(); let q = &mut h.souls[i]; let want = near && open && i < set.guests; if q.life == Life::None && (busy || !want) { continue } if q.keep(want, false, &set, &looks) { busy = true; } } for q in &h.souls { people += (q.id != Id::default()) as i32; } if people != counted { counted = people; room::mine(room::SUITES, people as usize); }
        h.music.step(if near && open { set.sound * if inside(feet) { 1.0 } else { 0.45 } } else { 0.0 }, dt);
        let mut ask = None; let mut key = None; if seen && set.todo != done { done = set.todo.clone(); log(&format!("asked by the file: {done}")); let v: Vec<&str> = done.split_whitespace().collect(); match v.first() { Some(&"try") => { let n = v.get(1).copied().unwrap_or(""); ask = RAILS.iter().copied().find(|r| format!("{r:?}").eq_ignore_ascii_case(n)).map(|r| (r, v.get(2).and_then(|x| x.parse::<usize>().ok()).unwrap_or(0))); } Some(&"key") => key = [("left", Key::Left), ("right", Key::Right), ("yes", Key::Yes), ("back", Key::Back)].iter().find(|q| Some(&q.0) == v.get(1)).map(|q| q.1), _ => {} } }
        if near && h.fit.is_none() && stock.elapsed().as_millis() > 4000 { stock = Instant::now(); if let Some(t) = without(|i| worn::can(me, i)) { log(&t); } }
        // the cap he left the shop with is on his head again after a new start, and stays off when it came off
        if h.fit.is_none() { let on = h.cap.id.valid(); if !dressed && looked.elapsed().as_millis() < 200 && !set.free { dressed = true; if wears() { let key = RAILS.iter().flat_map(|r| r.goods()).find(|i| i.tied != 0).map_or(0, |i| i.tied); if key != 0 && h.cap.on(me, key, &set) { capped = true; log("he has his cap on"); } } } else if dressed && on != capped { capped = on; if !set.free { put_down(&h.have, on); } } }
        let gone = yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) || yes(DEAD, &[me.0, me.1]); let view = unsafe { gameInView() } != 0 || seen;
        for (id, ok, _) in MAIL.lock().map(|mut m| m.drain(..).collect::<Vec<_>>()).unwrap_or_default() { if let Some(r) = h.fit.as_mut() { if r.order.is_some_and(|o| o.0 == id) { r.order = None; r.f.answer(ok); let it = r.f.item(); log(&format!("{}: {}", it.name, if ok { "paid" } else { "not paid" })); if ok { own_it(&mut h.have, it.name, !set.free, h.cap.id.valid()); noise("register", [-57.3, 112.6, 5.5], 26.0, 0.8 * set.sound, false); } } } }
        if let Some(mut r) = h.fit.take() {
            // two lamps of the private room: one over the mirror, one lower from the side, so that he sees what he wears
            if set.lamps > 0.0 { let (p, l) = r.stage(); let left = [l[1], -l[0]]; for (k, a, z, c, reach, n) in [(1.55f32, -0.35f32, 2.20f32, [255u64, 232, 205], 4.6f32, 52.0f32), (1.30, 0.80, 1.25, [214, 226, 255], 3.4, 15.0)] { let w = world([p[0] + l[0] * k + left[0] * a, p[1] + l[1] * k + left[1] * a, FLOOR + z]); call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(reach), f(n * set.lamps)]); } }
            if gone || r.me != me { r.leave(); after = Instant::now(); let n = r.room; h.curtain(n, true, 0.0); continue }
            if r.order.is_some_and(|o| o.1.elapsed().as_millis() > 2500) { r.order = None; r.f.answer(false); log("nobody at the till answered"); }
            let k = key.or(if view { r.hands.read() } else { None }); let stick = if view { r.hands.stick[0] } else { 0.0 }; let mine = h.have.iter().any(|n| n == r.f.item().name); let ready = r.on == Some(r.f.at); let n = r.room; let was = r.f.step;
            match r.f.tick(if view { dt.min(0.1) } else { 0.0 }, ready, mine, k, stick) {
                Do::Enter => { r.put(); let v = r.view(); camera(&mut r.cam, v); h.curtain(n, false, set.sound); let at = r.f.at; h.fit = Some(r); let mut r = h.fit.take().unwrap(); r.wear(at, &mut h.cap, &set); r.put(); h.fit = Some(r); log("he is in a private room"); continue }
                Do::Wear(i) => { r.wear(i, &mut h.cap, &set); }
                Do::Curtain(o) => h.curtain(n, o, set.sound),
                Do::Pay(i) => { let it = &r.f.rail.goods()[i]; if set.free { r.f.answer(true); own_it(&mut h.have, it.name, !set.free, h.cap.id.valid()); } else { serial += 1; r.order = Some((serial, Instant::now())); tell(&format!("{{\"id\":{serial},\"take\":{}}}", it.price as u64 * 100)); } }
                Do::Leave => { r.keep = k == Some(Key::Yes) || r.keep; if !r.keep && h.cap.id.valid() && r.f.rail == Rail::Caps { h.cap.off(); } r.leave(); h.curtain(n, true, 0.0); log(&format!("he leaves the private room, keeps it on: {}", r.keep)); }
                Do::Done => { after = Instant::now(); continue }
                Do::Nothing => {}
            }
            if was == Step::Shown && r.f.step == Step::Away { r.keep = k == Some(Key::Yes); lastat[RAILS.iter().position(|q| *q == r.f.rail).unwrap_or(0)] = r.f.at; }
            if !matches!(r.f.step, Step::Back | Step::Dark) { deaf(); if r.f.step == Step::Shown { r.turn(); } let v = r.view(); camera(&mut r.cam, v); let mine = h.have.iter().any(|n| n == r.f.item().name); let (keys, name, line) = r.f.rows(mine); if matches!(r.f.step, Step::Shown | Step::Opening) { let mut top = Row::new(0.0205); for (b, t) in &keys { top = row(b, t, top); } let mut rows = vec![]; if !keys.is_empty() { rows.push(top); } rows.push(Row::new(0.0205).text(&line, if mine { GREEN } else { PALE })); rows.push(Row::new(0.0330).text(&name, BRIGHT)); hud::corner(&rows, 1.0); } }
            let k = r.f.dark(); if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k * 255.0) as u32) } } h.fit = Some(r);
        } else {
            let free = !gone && view && after.elapsed().as_millis() > 900 && !yes(ANY, &[me.0, me.1, 0]); let u = if free && open { asks(feet) } else { None };
            let want: Vec<(u8, String)> = u.map(|u| (1, format!("Try on   {}", u.say()))).into_iter().collect(); let hit = (h.prompts.step(&want) == 1) | taken(feet, u.is_some()); if let Some((r, i)) = ask.or(if hit { u.map(|u| (u, lastat[RAILS.iter().position(|q| *q == u).unwrap_or(0)])) } else { None }) { h.prompts.clear(); let place = (0..3).min_by(|&a, &b| gap(feet, ROOMS[a].0).total_cmp(&gap(feet, ROOMS[b].0))).unwrap_or(1); h.fit = Some(Fitting::new(r, i, me, feet, place)); }
        }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); let n = h.standing(); let s: Vec<String> = h.souls.iter().map(|q| format!("{:?}", q.life)).collect(); log(&format!("{n} pieces, people {people} {s:?}, him {:.2} {:.2} {:.2}, room {:?}", feet[0], feet[1], feet[2], h.fit.as_ref().map(|r| (r.f.rail, r.f.at, r.f.step)))); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

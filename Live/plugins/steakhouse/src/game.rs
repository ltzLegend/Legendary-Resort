//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
use crate::{dine::{self, Ask, Dinner, Do, Key, Sort, Way, CARD}, hud_rows::*, plan::*};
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
#[link(name = "kernel32")] extern "system" { fn GetCurrentProcess() -> *mut c_void; fn ReadProcessMemory(p: *mut c_void, a: *const c_void, b: *mut c_void, n: usize, r: *mut usize) -> i32; }
#[path = "hud.rs"] mod hud; #[path = "radio.rs"] mod radio; #[path = "../../common/room.rs"] mod room;
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106; const ANY: u64 = 0x7F07AEBCA854B5CF;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE;
const CAM: u64 = 0xD81D29F467466460; const CAM_AIM: u64 = 0xE3C5BF3D6B74C6CB; const CAM_SHOW: u64 = 0x1B6BD1B0CCD7EE98; const CAM_END: u64 = 0x2802AEBAB1981F49; const CAM_IS: u64 = 0x89B028FBEAC52BA8; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const HOLD_OFF: u64 = 0xF863094301664992;
const ON_SCREEN: u64 = 0x3374F13934AF2850;
const NEEDED: [u64; 33] = [ON_SCREEN, PLAYER, POSITION, IN_CAR, DEAD, HOUR, MINUTE, LIGHT, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, CAM, CAM_AIM, CAM_SHOW, CAM_END, CAM_IS];
const TURN_OFF: u64 = 0xE762788D92177600; const SPEAKER: u64 = 0xB3B0050FD90F3E6D; const KIND_: u32 = 0xAB09F043; const JAZZ: [u32; 2] = [0x9AA7EDD0, 0x73867254];
const CLEAR: u64 = 0xE9500D321E10C3ED; const CAM_PUT: u64 = 0x611B6219061182BE; const CAM_FOV: u64 = 0x77262BD6D89991A6; const TIE: u64 = 0x54F86920946442C7; const NUMBER: u64 = 0x3893EDB145357016;
const WALK: u64 = 0xB0E190742894A84B; const TURN: u64 = 0xF53C7A8EE2256CF5; const STILL: u64 = 0x126CE6A66E641EC1;
const C_ASK: u64 = 0xCDE06B4B579D5D52; const C_HAVE: u64 = 0xFF64BF35D8009017; const C_PLAY: u64 = 0xB818030E885E113A; const C_IS: u64 = 0x593B6EB7211B62A3; const C_AT: u64 = 0x61D7758C9D8ADFC7;
const MORE: [u64; 13] = [CLEAR, CAM_PUT, CAM_FOV, TIE, NUMBER, WALK, TURN, STILL, C_ASK, C_HAVE, C_PLAY, C_IS, C_AT];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryHeadliner89 {s}")) { unsafe { logLine(c.as_ptr()) } } }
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
// ---- words with the plugin that keeps the casino's money (LegendaryFloor41)
static MAIL: Mutex<Vec<(u32, bool, u64)>> = Mutex::new(Vec::new()); static EARS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
fn number(s: &str, k: &str) -> Option<u64> { let i = s.find(&format!("\"{k}\":"))? + k.len() + 3; let t: String = s[i..].chars().skip_while(|c| *c == ' ').take_while(|c| c.is_ascii_digit()).collect(); t.parse().ok() }
extern "C" fn heard(_: *const c_char, json: *const c_char, _: *mut c_void) { if json.is_null() { return } let Ok(j) = (unsafe { CStr::from_ptr(json) }.to_str()) else { return }; if let (Some(i), Some(ok), Some(s)) = (number(j, "id"), number(j, "ok"), number(j, "spare")) { if let Ok(mut m) = MAIL.lock() { if m.len() < 64 { m.push((i as u32, ok == 1, s)); } } } }
fn tell(json: &str) { if let Ok(c) = CString::new(json) { unsafe { eventEmit(c"legendary.bet".as_ptr(), c.as_ptr()); } } }
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let p = mods().join("Standing41D").join("sounds").join("steak").join(format!("{name}.wav")); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
/// A noise that goes on, louder or softer.
struct Hum { name: &'static str, at: V, range: f32, id: i32, gain: f32, sent: f32 }
impl Hum { fn new(name: &'static str, at: V, range: f32) -> Hum { Hum { name, at, range, id: 0, gain: 0.0, sent: -1.0 } }
    fn step(&mut self, want: f32, dt: f32) { self.gain += (want - self.gain).clamp(-dt * 0.8, dt * 0.8); if self.gain > 0.005 && self.id <= 0 { self.id = noise(self.name, self.at, self.range, self.gain.max(0.01), true); self.sent = self.gain; } else if self.id > 0 { if self.gain <= 0.004 && want <= 0.0 { self.end(); } else if (self.gain - self.sent).abs() > 0.012 { self.sent = self.gain; unsafe { audioVolume(self.id, self.gain); } } } }
    fn end(&mut self) { if self.id > 0 { unsafe { audioStop(self.id); } } self.id = 0; self.gain = 0.0; self.sent = -1.0; } }
// ---- buttons
static KEYS: AtomicU32 = AtomicU32::new(0);
extern "C" fn typed(code: u32, _: u16, _: u8, _: i32, _: i32, _: i32, up: i32) { crate::hands::press(&KEYS, code, up); }
struct Buttons { was: u32, since: Instant, again: Instant, stick: [f32; 2] }
impl Buttons { fn new() -> Buttons { KEYS.store(0, Release); Buttons { was: 0xFFFF, since: Instant::now(), again: Instant::now(), stick: [0.0; 2] } }
    fn read(&mut self) -> Option<Key> { let mut s = PadState::default(); unsafe { getPadState(&mut s); } let a = |v: i16| { let v = v as f32 / 32767.0; if v.abs() < 0.18 { 0.0 } else { (v - 0.18 * v.signum()) / 0.82 } }; self.stick = [a(s.sticks[2]), a(s.sticks[3])];
        let now = (s.buttons as u32 | crate::hands::choosing(KEYS.load(Acquire))) & 0x7003; let new = now & !self.was; if now != self.was { self.since = Instant::now(); self.again = Instant::now(); } self.was = now;
        let k = if new != 0 { new } else if now & 3 != 0 && self.since.elapsed().as_millis() > 430 && self.again.elapsed().as_millis() > 150 { self.again = Instant::now(); now & 3 } else { 0 };
        [(1, Key::Up), (2, Key::Down), (0x1000, Key::Yes), (0x2000, Key::Back), (0x4000, Key::View)].iter().find(|q| k & q.0 != 0).map(|q| q.1) } }
const DEAF: [u64; 17] = [0x4D8FB4C1, 0xFDA83190, 0x8FD015D8, 0xD27782E3, 0x7065027D, 0xB4E465B5, 0xDB096B85, 0xDE794E3E, 0x750C8010, 0xE30CD707, 0x06052D11, 0xD9D0E1C0, 0xB2F377E8, 0x07CE1E61, 0xF84FA74F, 0x8FFC75D6, 0xCEFD9220];
fn deaf() { unsafe { blockGameInput(1 | 2 | 8); if nativeExists(HOLD_OFF) != 0 { for c in DEAF { call(HOLD_OFF, &[0, c, 1]); } } } }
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
    fn show(&mut self, on: bool) { self.want = on; if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn standing(&self) -> bool { self.id != Id::default() }
    fn end(&mut self) { erase(&mut self.id, false); self.bad = 0; self.since = ago(1000); }
}
/// Ties a thing to a hand: right or left; ahead, aside, up, then turned.
fn tie(thing: Id, who: Id, hand: &str, o: [f32; 6]) { let n = raw(NUMBER, &[who.0, who.1, joaat(hand) as u64]).map_or(-1, |r| r[0] as i32); let (p, t) = ([o[0], o[1], o[2]], [o[3].to_radians(), o[4].to_radians(), o[5].to_radians()]); call(TOUCH, &[thing.0, thing.1, 0, 0, 0]); call(TIE, &[thing.0, thing.1, who.0, who.1, n as u32 as u64, xy(p), f(p[2]), xy(t), f(t[2]), 0, 0, 0, 0, 2]); }
fn hold(key: u64, who: Id, hand: &str, o: [f32; 6]) -> Id { let Some(w) = place(who) else { return Id::default() }; let mut e = Id::default(); if key == 0 || unsafe { spawnObject(key, Xyz(w[0], w[1], w[2] - 0.8, 0.), &mut e) } == 0 { return Id::default() } call(MISSION, &[e.0, e.1, 1, 1]); tie(e, who, hand, o); e }
// ---- one of the game's own clips on somebody: the last flag leaves the legs as the clip has them (without it the game lifts a seated man by 38 cm)
fn ready(folder: u32) -> bool { call(C_ASK, &[folder as u64]); yes(C_HAVE, &[folder as u64]) }
fn play(e: Id, folder: u32, clip: u32, again: bool, from: f32, into: f32) {
    #[repr(C, align(16))] struct Block([u8; 0x100]); let mut b = Block([0; 0x100]); let mut put = |at: usize, v: &[u8]| b.0[8 + at..8 + at + v.len()].copy_from_slice(v);
    put(0, &folder.to_le_bytes()); put(4, &clip.to_le_bytes()); put(8, &from.to_le_bytes()); put(12, &1f32.to_le_bytes()); put(16, &1f32.to_le_bytes()); put(24, &into.to_le_bytes()); put(28, &0.3f32.to_le_bytes()); put(32, &(-1i32).to_le_bytes()); put(48, &(if again { 1u64 } else { 2 }).to_le_bytes()); put(64, &1u64.to_le_bytes()); put(72, &(-1f32).to_le_bytes());
    call(C_PLAY, &[e.0, e.1, b.0.as_ptr() as u64]);
}
fn playing(e: Id, folder: u32, clip: u32) -> bool { yes(C_IS, &[e.0, e.1, folder as u64, clip as u64, 3]) }
fn phase(e: Id, folder: u32, clip: u32) -> f32 { raw(C_AT, &[e.0, e.1, folder as u64, clip as u64]).map_or(0.0, |r| f32::from_bits(r[0] as u32)) }
// ---- at the piano: a clip that sits with both hands before him, and the hands led along the keys
const IK: u64 = 0x903113263CD8863E; const AT_KEYS: &str = "ambient@scenarios@sit@chair@atdesk@computer@male_a@average@base"; const AT_PIANO: usize = 99;
fn on_keys(e: Id, t: f32, beat: f32, seed: u32) { if unsafe { nativeExists(IK) } == 0 { return } let (p, l) = PIANIST[0]; let h = crate::piano::hands(t, beat, seed); for (part, q) in [(4u64, h[0]), (3, h[1])] { let w = world(go(p, l, 0.25, q[0], 0.026 + q[1])); call(IK, &[e.0, e.1, part, 0, 0, 0, xy(w), f(w[2]), 0, 0, 0]); } }
fn take_bench(e: Id) { let (p, l) = PIANIST[0]; let w = world(p); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(heading(l))]); call(FREEZE, &[e.0, e.1, 1]); play(e, joaat(AT_KEYS), joaat("base"), true, 0.0, 0.0); }
// ---- people
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Going }
struct Guest { key: u64, id: Id, life: Life, since: Instant, act: u32, turn: u32, until: f32, alpha: i32, bad: u32, rest: Instant }
const STAND: f32 = 1.045;
const GUESTS: [u64; 14] = [0x37E46824DE0001A9, 0x05FE32FB3876D61D, 0xF383E91505DB5484, 0x14025792E77E3CF0, 0x91D8F38C82134E06, 0x7059B405E39238C3, 0xC0234446BB032630, 0x9E64B8BEF9416991, 0xF404154F7CFDECAE, 0x99639DB7E96597F0, 0xD4CB29AF7A2C9401, 0x5E71AA00C46D8770, 0x462CA4008CE9CB29, 0xFD8BE3600D59CC8B];
const COOKS: [u64; 2] = [0x1E811153D56958CB, 0x0C9465AE960722CF]; const WAITERS: [u64; 3] = [0x15351206AFC0F40F, 0xD1C2D92A76D4C40C, 0x1E75BC06FE09AE9E];
fn looks(i: usize, n: usize) -> u64 { match who(i).2 { Does::Chef => COOKS[(i + n) % 2], Does::Barman => 0xF1A4A15A3C5F920C, Does::Hostess => 0x7EB8DC9C85E14433, Does::Pianist => 0x37E46824DE0001A9, _ => GUESTS[(i * 5 + n) % GUESTS.len()] } }
struct Scene<'a> { visit: u32, him: V, set: &'a Settings }
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), life: Life::None, since: ago(9000), act: 0, turn: 0, until: 0., alpha: 0, bad: 0, rest: ago(9000) } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn spot(&self, i: usize, s: &Settings) -> (V, [f32; 2], Does) { let (p, l, d) = who(i); let m = match d { Does::Sit(Kind::Booth) => s.booth, Does::Sit(Kind::Chair) | Does::Pianist => s.chair, Does::Sit(_) => s.bar, _ => [0.0; 2] }; (go(p, l, m[1], 0.0, m[0]), l, d) }
    fn begin(&mut self, i: usize, name: &str, s: &Settings) { let (at, look, does) = self.spot(i, s); let Id(a, b) = self.id; self.act = joaat(name); let w = world(at);
        if sits(does) { call(AT_SEAT, &[a, b, self.act as u64, xy(w), f(w[2]), f(heading(look)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } else { call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); } }
    fn put(&self, p: V, up: f32, look: [f32; 2]) { let w = world(p); let Id(a, b) = self.id; call(SET_POS, &[a, b, xy(w), f(w[2] + up), 1, 0, 1, f(0.)]); call(HEADING, &[a, b, f(heading(look))]); }
    fn keep(&mut self, i: usize, wanted: bool, s: &Scene) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { *self = Guest { turn: self.turn + 1, bad: self.bad, ..Guest::new() }; return false }
        if self.bad > 6 { return false } let (at, look, does) = self.spot(i, s.set); let sit = sits(does); let Id(a, b) = self.id;
        match self.life {
            Life::None => { let staff = !matches!(does, Does::Sit(_)); if !wanted || self.ms() < 250 || self.rest.elapsed().as_millis() < 6000 || !room::room(if staff { 0 } else { 4 }) { return false } self.key = looks(i, s.visit as usize * 3 + self.bad as usize); call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                if !room::room(0) { call(RELEASE, &[self.key]); self.rest = Instant::now(); self.go(Life::None); return false }
                let w = world(at); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(look), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryHeadliner89"); self.rest = Instant::now(); self.go(Life::None); return true }      // the game is full: again a little later
                self.id = e; let Id(a, b) = e; call(DISPLAY, &[a, b, 0]); call(ALPHA, &[a, b, 0, 0]); call(BLOCK, &[a, b, 1]); if !sit { self.put(at, STAND, look); } self.alpha = 0; if does != Does::Pianist { self.begin(i, act(i, self.turn), s.set); } self.until = stay(i, self.turn); self.go(Life::Coming); true }
            Life::Coming if does == Does::Pianist => { if ready(joaat(AT_KEYS)) && self.ms() > 250 { take_bench(self.id); call(DISPLAY, &[a, b, 1]); self.alpha = if gap(s.him, at) < 26.0 { 0 } else { 254 }; self.go(Life::Shown); } else if self.ms() > 9000 { log("the pianist does not sit down"); self.bad += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Coming => { if yes(USING, &[a, b, self.act as u64]) && self.ms() > 700 { if !sit { let z = place(self.id).map_or(1.0, |p| p[2] - at[2]); self.put(at, if (z - 1.0).abs() < 0.3 { z } else { 1.0 }, look); call(FREEZE, &[a, b, 1]); } call(DISPLAY, &[a, b, 1]); self.alpha = if gap(s.him, at) < 26.0 { 0 } else { 254 }; self.go(Life::Shown); }
                else if self.ms() > 6500 { log(&format!("guest {i} does not begin {}", act(i, self.turn))); self.bad += 1; self.turn += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Shown => { if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 800).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); } if !wanted { self.go(Life::Going); return false }
                if self.ms() as f32 > self.until * 1000.0 { let was = act(i, self.turn); self.turn += 1; self.until = stay(i, self.turn); if act(i, self.turn) != was { self.begin(i, act(i, self.turn), s.set); } self.since = ago(1000); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 700).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { erase(&mut self.id, true); let (t, b) = (self.turn, self.bad); *self = Guest { turn: t, bad: b, ..Guest::new() }; } false }
        }
    }
}
/// A waiter: he walks his way from the pass between the tables and back, a tray in his hand; when something waits at the pass for his table he turns, takes it and carries it over.
#[derive(Clone, Copy, PartialEq, Debug)] enum Errand { Round, Fetch(usize), Carry(usize), Give(usize) }
include!("../../common/walk.rs");
static mut POST: Option<Post> = None; fn post() -> &'static mut Post { unsafe { POST.get_or_insert_with(|| Post::new([ROUTES[1][0][0], ROUTES[1][0][1], ROUTES[1][0][2] + 0.6])) } }
struct Waiter { r: usize, key: u64, id: Id, tray: Id, load: Id, life: Life, since: Instant, rest: Instant, mark: usize, back: bool, pause: f32, sent: Instant, goal: Option<V>, was: V, moved: Instant, errand: Errand, alpha: i32 }
const TRAY: u64 = 0x5F3A4875AC05227E; const PACE: f32 = 1.0;
impl Waiter {
    fn new(r: usize) -> Waiter { Waiter { r, key: WAITERS[r % 3], id: Id::default(), tray: Id::default(), load: Id::default(), life: Life::None, since: ago(9000), rest: ago(9000), mark: 0, back: false, pause: 0.0, sent: ago(9000), goal: None, was: [0.0; 3], moved: Instant::now(), errand: Errand::Round, alpha: 0 } }
    fn end(&mut self) { erase(&mut self.load, false); erase(&mut self.tray, false); erase(&mut self.id, true); *self = Waiter::new(self.r); }
    fn feet(&self) -> Option<V> { place(self.id).map(|w| { let p = local(w); [p[0], p[1], p[2] - 1.03] }) }
    fn stop(&mut self) { if self.goal.is_some() { call(STILL, &[self.id.0, self.id.1, 60000]); self.goal = None; } }
    fn to(&mut self, p: V) -> bool { let Some(at) = self.feet() else { return false }; let g = gap(at, p); if g < 0.24 { return true }
        if gap(at, self.was) > 0.25 { self.was = at; self.moved = Instant::now(); }
        if self.moved.elapsed().as_millis() > 5000 { let w = world(p); call(SET_POS, &[self.id.0, self.id.1, xy(w), f(w[2] + 1.0), 1, 0, 1, f(0.0)]); self.moved = Instant::now(); return true }      // something is in his way
        if self.goal != Some(p) || self.sent.elapsed().as_millis() > 8000 || self.moved.elapsed().as_millis() > 2000 && self.sent.elapsed().as_millis() > 1600 { if post().send(self.id, p, if self.errand == Errand::Round { PACE } else { 1.25 }, 9000) { self.goal = Some(p); } self.sent = Instant::now(); } false }
    /// Some(card): it stands on his table now.
    fn step(&mut self, wanted: bool, dt: f32, seat: Option<usize>, ready: Option<(usize, bool)>, s: &Settings, him: V) -> Option<usize> {
        let way = ROUTES[self.r]; let Id(a, b) = self.id; if self.id != Id::default() && !ours(self.id, self.key) { self.id = Id::default(); self.end(); return None }
        match self.life {
            Life::None => { if wanted && self.rest.elapsed().as_millis() > 5000 && room::room(0) && have(self.key) && have(TRAY) { let p = way[0]; let w = world(p); let look = { let q = way[1]; let l = gap(p, q).max(0.1); [(q[0] - p[0]) / l, (q[1] - p[1]) / l] }; let mut e = Id::default(); if unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(look), &mut e) } == 0 || e == Id::default() { room::refused("LegendaryHeadliner89 waiter"); self.rest = Instant::now(); return None }
                self.id = e; call(ALPHA, &[e.0, e.1, 0, 0]); call(BLOCK, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[e.0, e.1, f(heading(look))]); self.tray = hold(TRAY, e, "SKEL_L_Hand", s.tray); if self.tray != Id::default() { call(ALPHA, &[self.tray.0, self.tray.1, 0, 0]); } self.life = Life::Shown; self.since = Instant::now(); self.mark = 1; self.was = p; self.moved = Instant::now(); self.alpha = 0; } return None }
            Life::Going => { let k = 255 - (self.since.elapsed().as_millis() as i32 * 255 / 700).min(255); if k <= 0 { self.end(); } else { call(ALPHA, &[a, b, k as u64, 0]); if self.tray != Id::default() { call(ALPHA, &[self.tray.0, self.tray.1, k as u64, 0]); } } return None }
            _ => {} }
        if self.alpha < 255 { self.alpha = (self.since.elapsed().as_millis() as i32 * 255 / 700).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); if self.tray != Id::default() { call(ALPHA, &[self.tray.0, self.tray.1, self.alpha as u64, 0]); } } if !wanted && self.errand == Errand::Round { self.life = Life::Going; self.since = Instant::now(); return None }
        if let (Errand::Round, Some((c, _)), Some(_)) = (self.errand, ready, seat) { self.errand = Errand::Fetch(c); self.pause = 0.0; self.back = true; self.mark = self.mark.saturating_sub(!self.back as usize); }
        if self.pause > 0.0 { self.pause -= dt; if self.pause > 0.0 { return None } }
        let stop = seat.and_then(server).filter(|q| q.0 == self.r);
        match self.errand {
            Errand::Round => { let p = way[self.mark.min(way.len() - 1)]; if gap(p, him) < 0.8 { self.stop(); self.moved = Instant::now(); return None } if self.to(p) { let end = if self.back { self.mark == 0 } else { self.mark + 1 >= way.len() }; let k = mix(self.mark as u32 + self.r as u32 * 31, (self.since.elapsed().as_secs() / 20) as u32) % 5; if end { self.back = !self.back; } if end || k < 2 { self.stop(); self.pause = if end { 5.0 } else { 2.0 + k as f32 }; self.moved = Instant::now(); } self.mark = if self.back { self.mark.saturating_sub(1) } else { (self.mark + 1).min(way.len() - 1) }; } }
            Errand::Fetch(c) => { let k = CARD[c].plate[0]; have(k); if ready.map(|r| r.0) != Some(c) { self.errand = Errand::Round; self.back = false; return None } if self.to(way[self.mark]) { if self.mark > 0 { self.mark -= 1; } else if !ready.is_some_and(|r| r.1) { self.stop(); self.moved = Instant::now(); } else { self.stop(); self.pause = 1.1; self.moved = Instant::now(); if have(k) { let w = world(way[0]); let mut e = Id::default(); if unsafe { spawnObject(k, Xyz(w[0], w[1], w[2] + 0.2, 0.), &mut e) } != 0 && self.tray != Id::default() { call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(MISSION, &[e.0, e.1, 1, 1]); call(TIE, &[e.0, e.1, self.tray.0, self.tray.1, u32::MAX as u64, 0, f(0.025), 0, 0, 0, 0, 0, 0, 2]); self.load = e; } } self.errand = Errand::Carry(c); self.mark = 1; self.back = false; } } }
            Errand::Carry(c) => { let Some((_, leg, p)) = stop else { erase(&mut self.load, false); self.errand = Errand::Round; return Some(c) }; let last = self.mark > leg; let q = if last { p } else { way[self.mark] }; if self.to(q) { if last { self.stop(); self.pause = 1.5; self.moved = Instant::now(); if let Some(s) = seat { let w = world(SEATS[s].4); call(TURN, &[a, b, xy(w), f(w[2]), 2600]); } self.errand = Errand::Give(c); } else { self.mark += 1; } } }
            Errand::Give(c) => { erase(&mut self.load, false); self.errand = Errand::Round; self.pause = 1.6; self.moved = Instant::now(); self.back = true; self.mark = stop.map_or(0, |s| s.1); return Some(c) }
        } None
    }
}
// ---- fire on the grills, candles, the sparkler: the game's own flames
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_SET: u64 = 0x4F05327FC98B0C76; const FX_END: u64 = 0x863676D6BA6A670A;
struct Fire { id: Vec<i32>, asked: Instant, able: bool, was: [f32; 3], spark: (i32, Instant) }
impl Fire {
    fn new() -> Fire { Fire { id: vec![0; FLAMES.len()], asked: ago(5000), able: [FX_ASK, FX_IN, FX_USE, FX_START, FX_SET, FX_END].iter().all(|&n| unsafe { nativeExists(n) } != 0), was: [0.0; 3], spark: (0, Instant::now()) } }
    fn off(id: &mut i32) { if *id != 0 { call(FX_END, &[*id as u32 as u64, 0]); *id = 0; } }
    fn light(name: &str, at: V, big: f32) -> i32 { let w = world(at); call(FX_USE, &[joaat("ent_core_amb") as u64]); raw(FX_START, &[joaat(name) as u64, xy(w), f(w[2]), 0, 0, f(big), 0, 0, 0, 0, 0]).map_or(0, |r| r[0] as u32 as i32) }
    fn keep(&mut self, d: f32, s: &Settings) {
        if !self.able { return } let now = [s.flame, s.wide, s.candle]; if self.was != now { for i in &mut self.id { Fire::off(i); } self.was = now; } let pack = joaat("ent_core_amb") as u64; let near = d < 34.0; if near && !yes(FX_IN, &[pack]) { if self.asked.elapsed().as_millis() > 800 { self.asked = Instant::now(); call(FX_ASK, &[pack]); } return }
        for (i, (at, grill)) in FLAMES.iter().enumerate() { let big = if *grill { s.flame } else { s.candle }; let on = near && big > 0.0 && (*grill || d < 14.0); if !on { Fire::off(&mut self.id[i]); } else if self.id[i] == 0 { let id = Fire::light("ent_amb_fire_int_fireplace", *at, big); self.id[i] = id; if id != 0 { for (n, v) in [("width", if *grill { s.wide } else { 0.01 }), ("embercount", if *grill { 0.15 } else { 0.0 })] { call(FX_SET, &[id as u32 as u64, joaat(n) as u64, f(v), 0]); } } } }
        if self.spark.0 != 0 && self.spark.1.elapsed().as_millis() > 14500 { Fire::off(&mut self.spark.0); }
    }
    fn sparkle(&mut self, at: V) { Fire::off(&mut self.spark.0); if self.able && yes(FX_IN, &[joaat("ent_core_amb") as u64]) { self.spark = (Fire::light("ent_amb_fire_sparkler", at, 0.55), Instant::now()); } }
    fn end(&mut self) { for i in &mut self.id { Fire::off(i); } Fire::off(&mut self.spark.0); }
}
// ---- the camera while he sits
fn camera(cam: &mut u64, v: View) { let (e, a) = (world(v.eye), world(v.aim)); if *cam == 0 { let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(v.fov), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return } *cam = c; call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 0, 0, 1, 0, 0]); return } call(CAM_PUT, &[*cam, xy(e), f(e[2])]); call(CAM_AIM, &[*cam, xy(a), f(a[2])]); call(CAM_FOV, &[*cam, f(v.fov)]); }
fn cam_off(cam: &mut u64, ms: u64) { if *cam != 0 && yes(CAM_IS, &[*cam]) { call(CAM_SHOW, &[0, (ms > 0) as u64, ms, 1, 0, 0]); call(CAM_END, &[*cam, 0]); } *cam = 0; }
// ---- he at the piano
struct Concert { me: Id, came: V, cam: u64, stage: Stage, since: Instant, was: View, view: usize, blend: f32, swing: [f32; 2], hands: Buttons, song: usize, t: f32, placed: bool }
impl Concert {
    fn new(me: Id, came: V) -> Concert { Concert { me, came, cam: 0, stage: Stage::Sit, since: Instant::now(), was: AT_PIANO_VIEWS[0], view: 0, blend: 1.0, swing: [0.0; 2], hands: Buttons::new(), song: 0, t: 0.0, placed: false } }
    fn look(&self) -> View { turned(between(self.was, AT_PIANO_VIEWS[self.view], self.blend), self.swing) }
    fn camera(&mut self) { let v = self.look(); camera(&mut self.cam, v); }
    fn step(&mut self, dt: f32, key: Option<Key>) -> bool { self.t += dt; self.blend = (self.blend + dt / 0.9).min(1.0); if self.blend >= 1.0 { self.was = AT_PIANO_VIEWS[self.view]; }
        let st = self.hands.stick; self.swing[0] = (self.swing[0] + st[0] * dt * 1.7).clamp(-1.5, 1.5); self.swing[1] = (self.swing[1] - st[1] * dt * 1.0).clamp(-0.5, 0.7); let n = crate::piano::SONGS.len();
        match key { Some(Key::Back) => return true, Some(Key::View) => { self.was = self.look(); self.swing = [0.0; 2]; self.blend = 0.0; self.view = (self.view + 1) % AT_PIANO_VIEWS.len(); } Some(Key::Yes) | Some(Key::Down) => self.song = (self.song + 1) % n, Some(Key::Up) => self.song = (self.song + n - 1) % n, None => {} } false }
    fn rows(&self) -> Vec<Row> { vec![Row::new(0.0205).key(Button::A, "Next song").key(Button::B, "Leave").key(Button::X, "View"), Row::new(0.0330).text(crate::piano::SONGS[self.song].0, BRIGHT), Row::new(0.0205).text(if self.t < 9.0 { "The house band is yours" } else if self.t < 40.0 { "The room is listening" } else { "They love you" }, QUIET)] }
    fn end(&mut self) { cam_off(&mut self.cam, 0); let Id(a, b) = self.me; if self.placed { call(CLEAR, &[a, b, 1, 0]); let w = world(self.came); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); } call(FREEZE, &[a, b, 0]); unsafe { blockGameInput(0); } }
}
// ---- he at his table
const AT_TABLE: &str = "ambient@scenarios@sit@chair@attable@"; const AT_BAR: &str = "ambient@scenarios@sit@barstool@withback@atbar@";
/// A clip that brings something to his mouth: folder, name, where it begins, where the bite is gone, where it ends.
#[derive(Clone, Copy)] struct Move { folder: u32, clip: u32, from: f32, gone: f32, until: f32 }
fn moves(bar: bool, drink: bool, burger: bool, n: usize) -> Move { let base = if bar { AT_BAR } else { AT_TABLE }; let j = |s: &str| joaat(&format!("{base}{s}"));
    if drink { let k = n % 2; return Move { folder: j("drink@male_a@average@idles@idle_prop"), clip: joaat(["idle_g", "idle_h"][k]), from: if bar { 0.0 } else { [0.24, 0.33][k] }, gone: if bar { 0.45 } else { [0.40, 0.58][k] }, until: if bar { 0.96 } else { [0.53, 0.74][k] } } }
    let food = if bar { "eat@handheldfood@male_a@average@idles@idle_prop" } else { "eat@handheldfood@sandwich@male_a@average@idles@idle_prop" }; let k = n % 2; let name = ["idle_j", "idle_i"][k]; let name = if burger { format!("{name}_burger") } else { name.into() };
    Move { folder: j(food), clip: joaat(&name), from: [0.10, 0.14][k], gone: [0.32, 0.42][k], until: [0.70, 0.80][k] } }
struct Act { m: Move, card: usize, n: usize, since: Instant, on: bool, held: Id, after: u64, gone: bool, fork: bool }
#[derive(Clone, Copy, PartialEq, Debug)] enum Stage { Sit, Dine, Rise }
struct Meal { seat: usize, me: Id, came: V, cam: u64, stage: Stage, since: Instant, was: View, view: usize, blend: f32, swing: [f32; 2], d: Dinner, hands: Buttons, plates: [Option<Piece>; 3], old: Vec<(Piece, Instant)>, base: (u32, u32), act: Option<Act>, menu: Id, count: usize, placed: bool, order: Option<(u32, Instant, Do)>, over: bool }
impl Meal {
    fn new(seat: usize, me: Id, came: V) -> Meal { let v = views(seat)[0]; Meal { seat, me, came, cam: 0, stage: Stage::Sit, since: Instant::now(), was: v, view: 0, blend: 1.0, swing: [0.0; 2], d: Dinner::default(), hands: Buttons::new(), plates: [None, None, None], old: vec![], base: (0, 0), act: None, menu: Id::default(), count: 0, placed: false, order: None, over: false } }
    fn bar(&self) -> bool { matches!(SEATS[self.seat].0, Kind::Bar | Kind::Chef) }
    fn rest(&self) -> (u32, u32) { let b = joaat("base"); if self.bar() { (joaat(&format!("{AT_BAR}waiting@male_a@average@base")), b) } else if self.reading() { (joaat(&format!("{AT_TABLE}read@menu@male_a@average@base")), b) } else { (joaat(&format!("{AT_TABLE}male_a@average@base")), b) } }
    /// He holds the menu until he has ordered for the first time.
    fn reading(&self) -> bool { !self.bar() && self.d.spent == 0 }
    fn root(&self, s: &Settings) -> V { let q = &SEATS[self.seat]; let m = if self.bar() { s.stool } else { s.sit }; go(q.2, q.3, m[1], 0.0, m[0]) }
    fn set_down(&mut self, s: &Settings) { let p = world(self.root(s)); let Id(a, b) = self.me; call(CLEAR, &[a, b, 1, 0]); call(FREEZE, &[a, b, 1]); call(SET_POS, &[a, b, xy(p), f(p[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[a, b, f(heading(SEATS[self.seat].3))]); self.placed = true; }
    fn camera(&mut self) { let v = self.look(); camera(&mut self.cam, v); }
    fn look(&self) -> View { turned(between(self.was, views(self.seat)[self.view], self.blend), self.swing) }
    fn empty_hands(&mut self) { if let Some(a) = self.act.as_mut() { erase(&mut a.held, false); } self.act = None; erase(&mut self.menu, false); }
    /// Everything back as it was; he stands where he came from.
    fn end(&mut self) { self.empty_hands(); for p in self.plates.iter_mut().flatten() { p.end(); } for (p, _) in &mut self.old { p.end(); } self.old.clear(); cam_off(&mut self.cam, 0); let Id(a, b) = self.me; if self.placed { call(CLEAR, &[a, b, 1, 0]); let w = world(self.came); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); } call(FREEZE, &[a, b, 0]); unsafe { blockGameInput(0); } self.over = true; }
    fn set_plate(&mut self, k: usize, key: Option<u64>) { let at = [dish_at(self.seat), sweet_at(self.seat), drink_at(self.seat)][k]; let turn = SEATS[self.seat].5; if self.plates[k].as_ref().map(|p| p.key) == key { return } if let Some(p) = self.plates[k].take() { self.old.push((p, Instant::now())); } if let Some(key) = key { self.plates[k] = Some(Piece::new(key, at, turn, 40)); } }
    /// The dinner's own time: hands, plates, words. `None` while he sits on.
    fn step(&mut self, dt: f32, key: Option<Key>, s: &Settings, fire: &mut Fire) -> Option<Ask> {
        self.blend = (self.blend + dt / 0.75).min(1.0); if self.blend >= 1.0 { self.was = views(self.seat)[self.view]; }
        let st = self.hands.stick; self.swing[0] = (self.swing[0] + st[0] * dt * 1.7).clamp(-1.5, 1.5); self.swing[1] = (self.swing[1] - st[1] * dt * 1.0).clamp(-0.5, 0.7);
        // plates: the new one first, then the old one goes
        let v = [self.d.dish, self.d.sweet, self.d.drink]; for k in 0..3 { let q = v[k].and_then(Dinner::plate); self.set_plate(k, q); } for p in self.plates.iter_mut().flatten() { p.keep(); } let up = self.plates.iter().flatten().all(|p| p.standing()); self.old.retain_mut(|(p, t)| { if up || t.elapsed().as_millis() > 900 { p.end(); false } else { true } });
        let sip = self.act.as_ref().is_some_and(|a| a.on && CARD[a.card].sort == Sort::Drink); if let Some(p) = self.plates[2].as_mut() { p.show(!sip); }
        let me = self.me;
        // what his hands do
        if let Some(a) = self.act.as_mut() {
            let c = &CARD[a.card]; if !a.on { let first = if c.sort == Sort::Drink { c.plate[0] } else { bite(a.card, a.n).0 }; let ok = ready(a.m.folder) & have(first) & (a.after == 0 || have(a.after)); if ok || a.since.elapsed().as_millis() > 2500 {
                a.on = true; a.since = Instant::now(); play(me, a.m.folder, a.m.clip, false, a.m.from, 0.35); let (o, hand) = match (c.sort, a.card) { (Sort::Drink, _) => (s.glass, "PH_R_Hand"), (_, 3) => (s.burger, "PH_R_Hand"), (_, 2) => (s.sticks, "PH_R_Hand"), _ => (s.fork, "PH_R_Hand") }; a.held = hold(first, me, hand, o); if c.sort != Sort::Drink { noise(["fork_1", "fork_2", "fork_3", "fork_4"][a.n % 4], dish_at(self.seat), 9.0, 0.75 * s.sound, false); } } }
            else { let t = phase(me, a.m.folder, a.m.clip); let live = playing(me, a.m.folder, a.m.clip) || a.since.elapsed().as_millis() < 500;
                if !a.gone && (t >= a.m.gone || !live) { a.gone = true; if c.sort == Sort::Drink { noise(["glass_1", "glass_2"][a.n % 2], drink_at(self.seat), 8.0, 0.45 * s.sound, false); } else if a.after != 0 { erase(&mut a.held, false); let (o, hand) = match a.card { 3 => (s.burger, "PH_R_Hand"), 2 => (s.sticks, "PH_R_Hand"), _ => (s.fork, "PH_R_Hand") }; a.held = hold(a.after, me, hand, o); } let k = a.card; self.d.less(k); }
                if a.gone && (t >= a.m.until || !live) { erase(&mut a.held, false); self.act = None; self.base = (0, 0); } }
        }
        self.d.busy = self.act.is_some();
        if self.act.is_none() { let r = self.rest(); if self.base != r && ready(r.0) { play(me, r.0, r.1, true, 0.0, if self.base.0 == 0 && self.stage == Stage::Sit { 0.0 } else { 0.45 }); self.base = r; } }
        let read = self.reading() && self.act.is_none() && self.base == self.rest(); if read && self.menu == Id::default() && have(H_MENU) { self.menu = hold(H_MENU, me, "PH_R_Hand", s.menu); if self.menu != Id::default() { noise("menu", dish_at(self.seat), 8.0, 0.5 * s.sound, false); } } else if !read && self.menu != Id::default() { erase(&mut self.menu, false); noise("menu", dish_at(self.seat), 8.0, 0.4 * s.sound, false); }
        if self.d.step(dt) { noise("bell", if self.bar() { dish_at(self.seat) } else { ROUTES[server(self.seat).map_or(0, |q| q.0)][0] }, 26.0, 0.7 * s.sound, false); } let _ = fire;
        match key.and_then(|k| self.d.key(k)) { Some(Ask::View) => { self.was = turned(between(self.was, views(self.seat)[self.view], self.blend), self.swing); self.swing = [0.0; 2]; self.blend = 0.0; self.view = (self.view + 1) % 3; None }
            Some(Ask::Eat(c)) => { self.count += 1; let left = if CARD[c].sort == Sort::Sweet { self.d.sweet } else { self.d.dish }.map_or(4, |q| q.left); let n = (dine::BITES - left.min(dine::BITES)) as usize; self.act = Some(Act { m: moves(self.bar(), false, c == 3, self.count), card: c, n, since: Instant::now(), on: false, held: Id::default(), after: bite(c, n).1, gone: false, fork: true }); None }
            Some(Ask::Drink(c)) => { self.count += 1; self.act = Some(Act { m: moves(self.bar(), true, false, self.count), card: c, n: self.count, since: Instant::now(), on: false, held: Id::default(), after: 0, gone: false, fork: false }); None } o => o }
    }
    fn served(&mut self, card: usize, s: &Settings, fire: &mut Fire) { self.d.served(card); let at = [dish_at, sweet_at, drink_at][CARD[card].sort as usize](self.seat); noise(if CARD[card].sort == Sort::Drink { "glass_1" } else { "plate" }, at, 10.0, 0.8 * s.sound, false); if CARD[card].sort == Sort::Sweet { fire.sparkle([at[0], at[1], at[2] + WICK]); noise("sparkler", at, 10.0, 0.6 * s.sound, false); } log(&format!("served: {}", CARD[card].name)); }
    fn rows(&self) -> Vec<Row> { let (main, verb) = self.d.line(); let (st, c) = self.d.status(); let mut keys = Row::new(0.0205); if !verb.is_empty() { keys = keys.key(Button::A, &verb); } keys = keys.key(Button::B, "Leave").key(Button::X, "View").key(Button::Cross, "Choose"); let mut v = vec![keys]; if !main.is_empty() { v.push(Row::new(0.0330).text(&main, if self.d.busy || self.d.paying { QUIET } else { BRIGHT })); } v.push(Row::new(0.0205).text(&st, c)); v }
}
/// What is in his hand for a bite of this dish, and what is left of it when the bite is gone.
fn bite(card: usize, n: usize) -> (u64, u64) { match card { 0 => (H_FORK_STEAK, H_FORK), 1 => (H_FORK_LOBSTER, H_FORK), 2 => (H_STICKS_SUSHI, H_STICKS), 3 => if n < 2 { (H_BURGER, H_BURGER_HALF) } else { (H_BURGER_HALF, H_BURGER_HALF) }, _ => (H_FORK_SWEET, H_FORK) } }

struct Room { gate: Vec<Piece>, lay: Vec<(usize, Piece)>, voice: Piece, tuned: bool, tried: Instant, vol: f32, sent: f32, guests: Vec<Guest>, waiters: Vec<Waiter>, list: Vec<usize>, visit: u32, near: bool, fire: Fire, hum: Hum, grill: Hum, ask: (i32, usize), meal: Option<Meal>, concert: Option<Concert>, song: usize }
impl Room {
    fn new() -> Room { Room { gate: MARQUEE.iter().map(|&k| Piece::new(k, GATE.0, GATE.1, 175)).collect(), lay: HIS.iter().filter(|h| h.1 > 0).map(|&(s, w)| (s, Piece::new(if w == 1 { MENU } else { NAPKIN }, SEATS[s].4, SEATS[s].5, 34))).collect(), voice: Piece::new(SPEAKER, PIANO, 0.0, 40), tuned: false, tried: ago(9000), vol: 0.0, sent: -1.0, guests: (0..PEOPLE).map(|_| Guest::new()).collect(), waiters: (0..ROUTES.len()).map(Waiter::new).collect(), list: vec![], visit: 0, near: false, fire: Fire::new(), hum: Hum::new("room_loop", MIDDLE, 26.0), grill: Hum::new("grill_loop", GRILL, 16.0), ask: (0, 0), meal: None, concert: None, song: 0 } }
    fn people(&self) -> usize { self.guests.iter().filter(|g| g.id != Id::default()).count() + self.waiters.iter().filter(|w| w.id != Id::default()).count() }
    fn hush(&mut self) { if self.ask.0 > 0 { unsafe { hudPromptDelete(self.ask.0); } } self.ask = (0, 0); }
    fn clear(&mut self) { post().end(); self.hush(); if let Some(mut m) = self.meal.take() { m.end(); } if let Some(mut c) = self.concert.take() { c.end(); } self.fire.end(); self.hum.end(); self.grill.end(); if self.voice.standing() { call(TURN_OFF, &[self.voice.id.0, self.voice.id.1]); } self.voice.end(); self.tuned = false; self.sent = -1.0; self.vol = 0.0; for p in self.gate.iter_mut().chain(self.lay.iter_mut().map(|l| &mut l.1)) { p.end(); } for g in &mut self.guests { erase(&mut g.id, true); *g = Guest::new(); } for w in &mut self.waiters { w.end(); } self.near = false; }
}
static mut ROOM: Option<Room> = None;
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::STEAK, 0); if let Ok(mut e) = EARS.lock() { for i in e.drain(..) { unsafe { eventUnsubscribe(i); } } } unsafe { keyboardHandlerUnregister(typed); if let Some(r) = ROOM.as_mut() { r.clear(); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().chain(&MORE).copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let sings = radio::NEEDED.iter().all(|&n| unsafe { nativeExists(n) } != 0); let file = mods().join("LegendaryHeadliner89.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.todo.clone(); let mut seen = watched();
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64); let mut serial = 890_000_000 + (seed % 90_000) as u32 * 100;
    if let Ok(mut e) = EARS.lock() { e.push(unsafe { eventSubscribe(MODULE, c"legendary.cash".as_ptr(), heard, std::ptr::null_mut()) }); } unsafe { keyboardHandlerRegister(typed); ROOM = Some(Room::new()); } let q = unsafe { ROOM.as_mut().unwrap() }; log(&format!("ready: {PEOPLE} places, {} for him, {} on the card, music {sings}", HIS.len(), CARD.len()));
    let (mut last, mut looked, mut told, mut clock, mut turn, mut wait) = (Instant::now(), Instant::now(), Instant::now(), 0.0f32, 0usize, 400u32); let mut fade = 0.0f32; let mut rest = ago(5000);
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); room::mine(room::STEAK, q.people()); seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; log("settings read"); } }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let sitting = q.meal.as_ref().is_some_and(|m| m.placed) || q.concert.as_ref().is_some_and(|c| c.placed); let feet = if sitting { [body[0], body[1], FLOOR] } else { [body[0], body[1], body[2] - 1.03] };
        let far = gap(feet, MIDDLE); if !set.on || far > 185.0 || feet[2] > 60.0 { if q.people() > 0 || q.gate.iter().any(|p| p.standing()) { q.clear(); q.visit += 1; log("put away"); } wait = 400; continue } wait = 0;
        let d = off(feet); let is_in = d <= 0.01; let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let night = dark(hour, minute); let tube = flicker(clock);
        let mut made = false; for p in &mut q.gate { if !made { made = p.keep(); } } if q.gate.iter().all(|p| p.standing()) { let k = tube as usize; q.gate[k].show(true); q.gate[1 - k].show(false); } else { q.gate[1].show(false); }
        // what lies at his places, unless he has been served there
        for (s, p) in &mut q.lay { if d < 32.0 { if !made { made = p.keep(); } let used = q.meal.as_ref().is_some_and(|m| m.seat == *s && m.placed && (m.d.dish.is_some() || p.key == MENU)); p.show(!used); } else if d > 40.0 && p.standing() { p.end(); } }
        // the people: some behind the windows as he comes along, all when he is at the door
        room::far(d); let come = d < 24.0 || q.near && d < 34.0; if come && !q.near || q.near && turn % 600 == 0 { q.list = list(q.visit, if night > 0.5 { set.night } else { set.day }); } if !come && q.near { q.visit += 1; } q.near = come; let most = if !q.near { 0 } else if d < 11.0 { q.list.len() } else { 6 };
        { let s = Scene { visit: q.visit, him: feet, set: &set }; for k in 0..q.list.len() { if made { break } let i = q.list[k]; made |= q.guests[i].keep(i, k < most && !(q.concert.is_some() && who(i).2 == Does::Pianist), &s); } for i in 0..PEOPLE { if q.guests[i].life != Life::None && !q.list.contains(&i) { q.guests[i].keep(i, false, &s); } } }
        if matches!(q.guests[4].life, Life::Shown | Life::Going) { on_keys(q.guests[4].id, clock, 0.44, q.visit); }
        // the waiters
        let table = q.meal.as_ref().filter(|m| m.stage == Stage::Dine).map(|m| m.seat); let his = table.and_then(server).map(|s| s.0); let at_pass = q.meal.as_ref().and_then(|m| m.d.coming.first().map(|c| (c.card, c.way == Way::Pass))); let mut brought = None; let few = if night > 0.5 { set.waiters } else { set.waiters.min(2) };
        const FIRST: [usize; 3] = [2, 1, 0]; if q.near { post().keep(); } for (k, &r) in FIRST.iter().enumerate() { let go_ = q.near && d < 16.0 && (k < few || his == Some(r)); let mine_ = his == Some(r); if q.waiters[r].life == Life::None && (made || !go_) { continue } let c = q.waiters[r].step(go_, dt, if mine_ { table } else { None }, if mine_ { at_pass } else { None }, &set, feet); if c.is_some() { brought = c; } }
        q.fire.keep(d, &set);
        // noises and the piano
        let loud = if is_in { 1.0 } else if d < 12.0 { 0.40 * (1.0 - d / 12.0) } else { 0.0 }; q.hum.step(loud * 0.42 * set.sound * if night > 0.5 { 1.0 } else { 0.6 }, dt); q.grill.step(if is_in { 0.5 * set.sound } else { 0.0 }, dt);
        if sings { if d < 22.0 { if !made { made = q.voice.keep(); } q.voice.show(false); } let song = q.concert.as_ref().filter(|c| c.placed).map_or(0, |c| c.song); if song != q.song { q.song = song; if q.tuned { call(TURN_OFF, &[q.voice.id.0, q.voice.id.1]); q.tuned = false; q.tried = ago(9000); } } let v = (loud * set.music * if q.concert.is_some() { 1.2 } else { 1.0 }).min(1.0); q.vol += (v - q.vol).clamp(-dt / 0.9, dt / 0.9); if q.voice.standing() { if !q.tuned && q.vol > 0.01 && q.tried.elapsed().as_millis() > 900 { q.tried = Instant::now(); if radio::tune(q.voice.id, crate::piano::SONGS[q.song].2) && radio::play(q.voice.id, KIND_, q.vol) { q.tuned = true; q.sent = q.vol; log("the piano plays"); } } else if q.tuned && ((q.vol - q.sent).abs() > 0.012 || (q.vol <= 0.0) != (q.sent <= 0.0)) { q.sent = q.vol; radio::volume(q.voice.id, q.vol); } if d > 60.0 { call(TURN_OFF, &[q.voice.id.0, q.voice.id.1]); q.voice.end(); q.tuned = false; } } else { q.tuned = false; } }
        // lamps
        if set.lamps > 0.0 && d < 60.0 { let p0 = set.lamps * (set.power * night + set.power_day * (1.0 - night)); for i in 0..LAMPS.len() { let l = LAMPS[i]; let out = l.0 == "Marquee"; let n = if out { set.lamps * 260.0 * night } else { p0 }; if n <= 0.01 { continue } let w = world(l.1); call(LIGHT, &[xy(w), f(w[2]), l.2[0] as u64, l.2[1] as u64, l.2[2] as u64, f(l.3 * 1.3), f(lamp(i, clock, tube) * n)]); }
            if d < 16.0 { for (i, (at, grill)) in FLAMES.iter().enumerate() { if !grill { let w = world([at[0], at[1], at[2] + 0.30]); call(LIGHT, &[xy(w), f(w[2]), 255, 168, 92, f(2.3), f(candle(i, clock) * set.glow * p0)]); } } if let Some(m) = q.meal.as_ref().filter(|m| m.placed) { let s = &SEATS[m.seat]; let w = world(go(s.4, s.3, 0.30, 0.25, 0.85)); call(LIGHT, &[xy(w), f(w[2]), 255, 202, 142, f(2.7), f(set.table * p0)]); } } }
        // the money
        let answers: Vec<(u32, bool, u64)> = MAIL.lock().map(|mut m| m.drain(..).collect()).unwrap_or_default(); if let Some(m) = q.meal.as_mut() { for (id, ok, _) in answers { if let Some((i, _, what)) = m.order { if i == id { m.order = None; m.d.paid(what, ok); log(&format!("{what:?}: {}", if ok { "paid" } else { "not paid" })); } } } if m.order.is_some_and(|o| o.1.elapsed().as_millis() > 2500) { let w = m.order.take().unwrap().2; m.d.paid(w, false); m.d.say("The cashier is away. Try again", BRIGHT); log("no word from the cashier"); } }
        // he
        let foot = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !yes(DEAD, &[me.0, me.1]); let view_ = unsafe { gameInView() } != 0 || seen; let mut key = None; let mut sit = None;
        if seen && set.todo != done { done = set.todo.clone(); let w: Vec<&str> = done.split_whitespace().collect(); log(&format!("asked by the file: {done}")); match w.first() { Some(&"sit") => sit = w.get(1).and_then(|v| v.parse::<usize>().ok()).filter(|&s| s < SEATS.len() || s == AT_PIANO), Some(&"key") => key = [("up", Key::Up), ("down", Key::Down), ("yes", Key::Yes), ("back", Key::Back), ("view", Key::View)].iter().find(|k| w.get(1) == Some(&k.0)).map(|k| k.1), Some(&"take") => if let (Some(m), Some(c)) = (q.meal.as_mut(), w.get(1).and_then(|v| v.parse::<usize>().ok()).filter(|&c| c < CARD.len())) { m.d.now = Some(Do::Order(c)); key = Some(Key::Yes); }, _ => {} } }
        if q.meal.is_none() && q.concert.is_none() {
            let near_ = if foot && is_in && view_ && rest.elapsed().as_millis() > 900 && !yes(ANY, &[me.0, me.1, 0]) { HIS.iter().map(|h| (h.0, gap(SEATS[h.0].2, feet))).chain([(AT_PIANO, gap(PIANIST[0].0, feet))]).filter(|h| h.1 < 1.35).min_by(|a, b| a.1.total_cmp(&b.1)).map(|h| h.0) } else { None };
            match near_ { Some(s) => { if q.ask.0 == 0 { let t = if s == AT_PIANO { c"Play the piano" } else { match SEATS[s].0 { Kind::Bar => c"Have a drink", Kind::Chef => c"Sit at the fire", _ => c"Have dinner" } }; q.ask = (unsafe { hudPrompt(t.as_ptr()) }, s); } if q.ask.1 != s && (q.ask.1 == AT_PIANO) != (s == AT_PIANO) { q.hush(); continue } q.ask.1 = s; if unsafe { hudPromptPressed(q.ask.0) } != 0 { sit = Some(s); } } None => if q.ask.0 != 0 { q.hush(); } }
            if let (Some(s), true) = (sit, foot) { q.hush(); log(&format!("he sits down at {s}")); if s == AT_PIANO { q.concert = Some(Concert::new(me, feet)); } else { q.meal = Some(Meal::new(s, me, feet)); } }
        }
        let mut over = false;
        if let Some(m) = q.meal.as_mut() {
            deaf(); if !foot || m.me != me { m.stage = Stage::Rise; m.since = ago(400); }
            match m.stage {
                Stage::Sit => { let r = m.rest(); let ok = ready(r.0); if !m.placed { fade = (fade + dt / 0.28).min(1.0); if fade >= 1.0 && (ok || m.since.elapsed().as_millis() > 3000) { m.set_down(&set); m.camera(); play(me, r.0, r.1, true, 0.0, 0.0); m.base = r; m.since = Instant::now(); m.hands = Buttons::new(); if m.bar() { m.d.now = Some(Do::Order(if SEATS[m.seat].0 == Kind::Bar { 5 } else { 0 })); } m.d.say(match SEATS[m.seat].0 { Kind::Bar => "What can I make you?", _ => "Good evening. What may I bring you?" }, 0xF3CC74FF); } } else { m.camera(); if m.since.elapsed().as_millis() > 260 { m.stage = Stage::Dine; m.since = Instant::now(); } } }
                Stage::Dine => { fade = (fade - dt / 0.45).max(0.0); let k = key.or(if view_ { m.hands.read() } else { None }); let a = m.step(dt, k, &set, &mut q.fire);
                    match a { Some(Ask::Pay(w, dollars)) => { serial += 1; m.order = Some((serial, Instant::now(), w)); tell(&format!("{{\"id\":{serial},\"take\":{}}}", dollars * 100)); } Some(Ask::Leave) => { let back: u32 = m.d.coming.iter().map(|c| CARD[c.card].price).sum(); if back > 0 { serial += 1; tell(&format!("{{\"id\":{serial},\"give\":{}}}", back * 100)); } m.stage = Stage::Rise; m.since = Instant::now(); log(&format!("he gets up, {} dollars", m.d.spent - back.min(m.d.spent))); } _ => {} }
                    // over the counter, or when no waiter comes
                    let counter = m.bar(); if let Some(c) = brought.or(m.d.coming.iter().find(|c| c.way == Way::Pass && (counter && c.age > CARD[c.card].ready + 1.3 || c.age > CARD[c.card].ready + 30.0)).map(|c| c.card)) { if m.d.coming.iter().any(|w| w.card == c) { m.served(c, &set, &mut q.fire); } }
                    m.camera(); if view_ && fade < 0.6 { hud::corner(&m.rows(), 1.0 - fade); } }
                Stage::Rise => { fade = (fade + dt / 0.28).min(1.0); if fade < 1.0 { m.camera(); } else { m.end(); over = true; } }
            }
        } else if let Some(c) = q.concert.as_mut() {
            deaf(); if !foot || c.me != me { c.stage = Stage::Rise; c.since = ago(400); } let beat = crate::piano::SONGS[c.song].1; if c.placed { on_keys(me, c.t, beat, 3); }
            match c.stage {
                Stage::Sit => { let ok = ready(joaat(AT_KEYS)) && q.guests[4].id == Id::default(); if !c.placed { fade = (fade + dt / 0.28).min(1.0); if fade >= 1.0 && (ok || c.since.elapsed().as_millis() > 3000) { call(CLEAR, &[me.0, me.1, 1, 0]); take_bench(me); c.placed = true; c.camera(); c.since = Instant::now(); c.hands = Buttons::new(); } } else { c.camera(); if c.since.elapsed().as_millis() > 260 { c.stage = Stage::Dine; c.since = Instant::now(); } } }
                Stage::Dine => { fade = (fade - dt / 0.45).max(0.0); let k = key.or(if view_ { c.hands.read() } else { None }); if c.step(dt, k) { c.stage = Stage::Rise; c.since = Instant::now(); if c.t > 12.0 { noise("../final/clap_2", MIDDLE, 30.0, 0.75 * set.sound, false); } log(&format!("he leaves the piano after {:.0} s", c.t)); } c.camera(); if view_ && fade < 0.6 { hud::corner(&c.rows(), 1.0 - fade); } }
                Stage::Rise => { fade = (fade + dt / 0.28).min(1.0); if fade < 1.0 { c.camera(); } else { c.end(); over = true; } }
            }
        } else if fade > 0.0 { fade = (fade - dt / 0.45).max(0.0); }
        if over { q.meal = None; q.concert = None; rest = Instant::now(); } if fade > 0.0 { let k = fade * fade * (3.0 - 2.0 * fade); unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (255.0 * k) as u32); } }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); let m = q.meal.as_ref().map(|m| format!("seat {} {:?}, coming {:?}, dish {:?}, drink {:?}, act {:?}", m.seat, m.stage, m.d.coming, m.d.dish, m.d.drink, m.act.as_ref().map(|a| (a.on, a.gone, phase(me, a.m.folder, a.m.clip))))).unwrap_or_default(); log(&format!("{} people of {}, waiters {:?}, he is {d:.1} m off, night {night:.2}, volume {:.2}. {m}", q.people(), q.list.len(), q.waiters.iter().map(|w| (w.errand, w.mark)).collect::<Vec<_>>(), q.vol)); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

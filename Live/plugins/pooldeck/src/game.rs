//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
use crate::{dine::{Ask, Dinner, Do, Key, Sort, Way, CARD}, hud_rows::*, plan::*};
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
#[path = "hud.rs"] mod hud; #[path = "../../common/room.rs"] mod room;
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
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryOasis91 {s}")) { unsafe { logLine(c.as_ptr()) } } }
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
fn noise(name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let p = mods().join("Standing41D").join("sounds").join("oasis").join(format!("{name}.wav")); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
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
        if self.key != 0x50002D33A334500C { call(TOUCH, &[e.0, e.1, 0, 0, 0]); } /* the stone pit is solid */ call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(self.turn)]); call(FAR, &[e.0, e.1, self.far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); call(DISPLAY, &[e.0, e.1, self.want as u64]); self.id = e; self.shown = self.want; true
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
// ---- guests: a clip that sits, now and then another one, a glass in the hand of who drinks
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Going }
struct Soul { role: Role, id: Id, glass: Id, life: Life, since: Instant, rest: Instant, alpha: i32, f: u32, c: u32, base: bool, until: f32, n: u32, bad: u8, put: V }
impl Soul {
    fn new(role: Role) -> Soul { Soul { role, id: Id::default(), glass: Id::default(), life: Life::None, since: ago(9000), rest: ago(9000), alpha: 0, f: 0, c: 0, base: true, until: 0.0, n: 0, bad: 0, put: [0.0; 3] } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn end(&mut self) { erase(&mut self.glass, false); erase(&mut self.id, true); let r = self.role; *self = Soul { bad: self.bad, n: self.n, ..Soul::new(r) }; }
    fn keep(&mut self, wanted: bool, him: V, s: &Settings, salt: u32) -> bool {
        if self.id != Id::default() && !ours(self.id, self.role.key) { self.id = Id::default(); self.end(); return false } if self.bad > 3 { return false }
        let (at, look) = spot(&self.role, s); let m = &MANNERS[self.role.manner]; let w = world(at); let Id(a, b) = self.id; let fold = |e: &str| joaat(&folder(self.role.manner, self.role.woman, e));
        match self.life {
            Life::None => { if !wanted || self.rest.elapsed().as_millis() < 6000 || !room::room(4) { return false } call(REQUEST, &[self.role.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.role.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.role.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false } if !room::room(0) { self.rest = Instant::now(); self.go(Life::None); return false }
                let mut e = Id::default(); let ok = unsafe { spawnPed(self.role.key, Xyz(w[0], w[1], DECK + 0.05, 0.), heading(look), &mut e) }; call(RELEASE, &[self.role.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryOasis91"); self.rest = Instant::now(); self.go(Life::None); return true }
                self.id = e; call(DISPLAY, &[e.0, e.1, 0]); call(ALPHA, &[e.0, e.1, 0, 0]); call(BLOCK, &[e.0, e.1, 1]); self.go(Life::Coming); true }
            Life::Coming => { let sip = !m.sip.is_empty(); let f0 = fold("base"); if ready(f0) & (!sip || have(crate::dine::COCKTAIL_1)) && self.ms() > 250 { call(SET_POS, &[a, b, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[a, b, f(heading(look))]); call(FREEZE, &[a, b, 1]); self.put = at; play(self.id, f0, joaat("base"), true, (mix(salt, self.n) % 90) as f32 / 100.0, 0.0); self.f = f0; self.c = joaat("base"); self.base = true;
                    if sip { self.glass = hold(if salt % 2 == 0 { crate::dine::COCKTAIL_1 } else { crate::dine::COCKTAIL_2 }, self.id, "PH_R_Hand", s.glass); if self.glass != Id::default() { call(ALPHA, &[self.glass.0, self.glass.1, 0, 0]); } } call(DISPLAY, &[a, b, 1]); self.alpha = if gap(him, at) < 30.0 { 0 } else { 254 }; self.until = 3.0 + (mix(salt, 3) % 60) as f32 / 10.0; self.go(Life::Shown); } else if self.ms() > 9000 { log(&format!("{:?} does not sit down", self.role.at)); self.bad += 1; self.end(); } false }
            Life::Shown => { if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 800).clamp(1, 255); for e in [self.id, self.glass] { if e != Id::default() { call(ALPHA, &[e.0, e.1, self.alpha as u64, 0]); } } } if !wanted { self.go(Life::Going); return false } if self.put != at { self.put = at; call(SET_POS, &[a, b, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); }
                let t = self.ms() as f32 / 1000.0; if self.base { if t > self.until { let r = mix(salt ^ self.n.wrapping_mul(77), self.n) % 20; let (e, l): (&str, Vec<&str>) = if r < 5 && !m.sip.is_empty() { ("idles@idle_prop", m.sip.to_vec()) } else if r < 14 { ("idles@idle_lo", m.idle[0].split('|').collect()) } else { ("idles@idle_med", m.idle[1].split('|').collect()) };
                        let k = fold(e); if ready(k) { let c = joaat(l[mix(self.n, salt ^ 5) as usize % l.len()]); play(self.id, k, c, false, 0.0, 0.45); self.f = k; self.c = c; self.base = false; self.n = self.n.wrapping_add(1); self.alpha = 255; self.since = ago(900); } else if t > self.until + 8.0 { self.n = self.n.wrapping_add(1); self.until = t + 2.0; } } }
                else if t > 1.6 && (phase(self.id, self.f, self.c) > 0.965 || !playing(self.id, self.f, self.c)) { let k = fold("base"); if ready(k) { play(self.id, k, joaat("base"), true, 0.0, 0.5); self.f = k; self.c = joaat("base"); self.base = true; self.since = ago(900); self.until = 0.9 + 3.5 + (mix(self.n, salt) % 70) as f32 / 10.0; } } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 700).min(255); if k > 0 { for e in [self.id, self.glass] { if e != Id::default() { call(ALPHA, &[e.0, e.1, k as u64, 0]); } } } else { self.end(); } false }
        }
    }
}
// ---- the fires: the game's own flame, small
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_SET: u64 = 0x4F05327FC98B0C76; const FX_END: u64 = 0x863676D6BA6A670A;
struct Fires { id: [i32; 8], asked: Instant, able: bool, was: [f32; 2] }
impl Fires { fn new() -> Fires { Fires { id: [0; 8], asked: ago(5000), able: [FX_ASK, FX_IN, FX_USE, FX_START, FX_SET, FX_END].iter().all(|&n| unsafe { nativeExists(n) } != 0), was: [0.0; 2] } }
    fn off(&mut self, i: usize) { if self.id[i] != 0 { call(FX_END, &[self.id[i] as u32 as u64, 0]); self.id[i] = 0; } }
    fn keep(&mut self, him: V, burn: bool, s: &Settings) { if !self.able { return } if self.was != [s.flame, s.wide] { for i in 0..8 { self.off(i); } self.was = [s.flame, s.wide]; } let pack = joaat("ent_core_amb") as u64; let any = burn && FIRES.iter().any(|p| gap(*p, him) < 60.0);
        if any && !yes(FX_IN, &[pack]) { if self.asked.elapsed().as_millis() > 800 { self.asked = Instant::now(); call(FX_ASK, &[pack]); } return }
        for i in 0..8 { let g = gap(FIRES[i], him); if burn && g < 60.0 && s.flame > 0.0 { if self.id[i] == 0 { let w = world(FIRES[i]); call(FX_USE, &[pack]); let id = raw(FX_START, &[joaat("ent_amb_fire_int_fireplace") as u64, xy(w), f(w[2]), 0, 0, f(s.flame), 0, 0, 0, 0, 0]).map_or(0, |r| r[0] as u32 as i32); self.id[i] = id; if id != 0 { for (n, v) in [("width", s.wide), ("embercount", 0.12)] { call(FX_SET, &[id as u32 as u64, joaat(n) as u64, f(v), 0]); } } } } else if g > 66.0 || !burn { self.off(i); } } } }
// ---- the camera while he sits
fn camera(cam: &mut u64, v: View) { let (e, a) = (world(v.eye), world(v.aim)); if *cam == 0 { let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(v.fov), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return } *cam = c; call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 0, 0, 1, 0, 0]); return } call(CAM_PUT, &[*cam, xy(e), f(e[2])]); call(CAM_AIM, &[*cam, xy(a), f(a[2])]); call(CAM_FOV, &[*cam, f(v.fov)]); }
fn cam_off(cam: &mut u64, ms: u64) { if *cam != 0 && yes(CAM_IS, &[*cam]) { call(CAM_SHOW, &[0, (ms > 0) as u64, ms, 1, 0, 0]); call(CAM_END, &[*cam, 0]); } *cam = 0; }
// ---- he at a fire
#[derive(Clone, Copy, PartialEq, Debug)] enum Stage { Sit, Stay, Rise }
struct Repose { seat: usize, me: Id, came: V, cam: u64, stage: Stage, since: Instant, was: View, view: usize, blend: f32, swing: [f32; 2], d: Dinner, hands: Buttons, glass: Id, of: usize, base: (u32, u32), act: Option<(u32, u32, Instant, bool)>, count: usize, placed: bool, order: Option<(u32, Instant, Do)> }
impl Repose {
    fn new(seat: usize, me: Id, came: V) -> Repose { Repose { seat, me, came, cam: 0, stage: Stage::Sit, since: Instant::now(), was: views(seat)[0], view: 0, blend: 1.0, swing: [0.0; 2], d: Dinner::default(), hands: Buttons::new(), glass: Id::default(), of: 0, base: (0, 0), act: None, count: 0, placed: false, order: None } }
    fn drinks(&self) -> bool { self.d.drink.is_some_and(|q| q.left > 0) || self.act.is_some() }
    fn manner(&self) -> usize { match (self.seat % 2, self.drinks()) { (0, false) => LEFT, (0, true) => LEFT_SIP, (_, false) => RIGHT, _ => RIGHT_SIP } }
    fn rest(&self) -> (u32, u32) { (joaat(&folder(self.manner(), false, "base")), joaat("base")) }
    fn look(&self) -> View { turned(between(self.was, views(self.seat)[self.view], self.blend), self.swing) }
    fn camera(&mut self) { let v = self.look(); camera(&mut self.cam, v); }
    fn set_down(&mut self, s: &Settings) { let (p, l) = SEATS[self.seat]; let w = world(go(p, l, s.back, 0.0, s.bed)); let Id(a, b) = self.me; call(CLEAR, &[a, b, 1, 0]); call(FREEZE, &[a, b, 1]); call(SET_POS, &[a, b, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[a, b, f(heading(l))]); self.placed = true; }
    fn end(&mut self) { erase(&mut self.glass, false); cam_off(&mut self.cam, 0); let Id(a, b) = self.me; if self.placed { call(CLEAR, &[a, b, 1, 0]); let w = world(self.came); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); } call(FREEZE, &[a, b, 0]); unsafe { blockGameInput(0); } }
    fn step(&mut self, dt: f32, key: Option<Key>, s: &Settings) -> Option<Ask> {
        self.blend = (self.blend + dt / 0.8).min(1.0); if self.blend >= 1.0 { self.was = views(self.seat)[self.view]; } let st = self.hands.stick; self.swing[0] = (self.swing[0] + st[0] * dt * 1.7).clamp(-2.6, 2.6); self.swing[1] = (self.swing[1] - st[1] * dt * 1.0).clamp(-0.4, 0.8); let me = self.me; let at = FIRES[self.seat / 2];
        if let Some((k, c, t0, gone)) = self.act { let t = phase(me, k, c); let live = playing(me, k, c) || t0.elapsed().as_millis() < 600; if !gone && (t > 0.42 || !live) { if let Some(a) = self.act.as_mut() { a.3 = true; } noise("sip", at, 8.0, 0.5 * s.sound, false); let n = self.of; self.d.less(n); } if gone && (t > 0.94 || !live) { self.act = None; self.base = (0, 0); } }
        self.d.busy = self.act.is_some(); let some = self.drinks(); if some && self.glass == Id::default() { let k = CARD[self.d.drink.map_or(0, |q| q.card)].plate[0]; if have(k) { self.glass = hold(k, me, "PH_R_Hand", s.glass); } } else if !some && self.glass != Id::default() { erase(&mut self.glass, false); }
        if self.act.is_none() { let r = self.rest(); if self.base != r && ready(r.0) { play(me, r.0, r.1, true, 0.0, if self.base.0 == 0 && self.stage == Stage::Sit { 0.0 } else { 0.5 }); self.base = r; } }
        if self.d.step(dt) { noise("ice", at, 9.0, 0.6 * s.sound, false); }
        match key.and_then(|k| self.d.key(k)) { Some(Ask::View) => { self.was = self.look(); self.swing = [0.0; 2]; self.blend = 0.0; self.view = (self.view + 1) % 3; None }
            Some(Ask::Drink(c)) => { let m = &MANNERS[if self.seat % 2 == 0 { LEFT_SIP } else { RIGHT_SIP }]; let k = joaat(&folder(if self.seat % 2 == 0 { LEFT_SIP } else { RIGHT_SIP }, false, "idles@idle_prop")); if ready(k) { let n = joaat(m.sip[self.count % m.sip.len()]); self.count += 1; self.of = c; play(me, k, n, false, 0.0, 0.4); self.act = Some((k, n, Instant::now(), false)); } None } Some(Ask::Eat(_)) => None, o => o }
    }
    fn rows(&self) -> Vec<Row> { let (main, verb) = self.d.line(); let (st, c) = self.d.status(); let mut keys = Row::new(0.0205); if !verb.is_empty() { keys = keys.key(Button::A, &verb); } keys = keys.key(Button::B, "Leave").key(Button::X, "View").key(Button::Cross, "Choose"); let mut v = vec![keys]; if !main.is_empty() { v.push(Row::new(0.0330).text(&main, if self.d.busy || self.d.paying { QUIET } else { BRIGHT })); } v.push(Row::new(0.0205).text(&st, c)); v }
}
/// Something that has a simpler form from afar.
struct Pair { near: Piece, far: Option<Piece>, close: bool, reach: f32 }
impl Pair { fn new(p: &(u64, u64, V, f32, u32)) -> Pair { Pair { near: Piece::new(p.0, p.2, p.3, p.4), far: (p.1 != 0).then(|| Piece::new(p.1, p.2, p.3, p.4)), close: true, reach: p.4 as f32 } }
    fn keep(&mut self, g: f32, made: &mut bool) { if g > self.reach + 30.0 { self.end(); return } if g > self.reach + 8.0 { return } self.close = self.far.is_none() || g < if self.close { 85.0 } else { 78.0 }; let Pair { near, far, close, .. } = self; let (a, b) = if *close { (Some(near), far.as_mut()) } else { (far.as_mut(), Some(near)) }; let Some(a) = a else { return }; if !*made { *made = a.keep(); } if a.standing() { a.show(true); if let Some(b) = b { b.show(false); } } }
    fn end(&mut self) { if self.near.standing() { self.near.end(); } if let Some(f) = self.far.as_mut() { if f.standing() { f.end(); } } }
    fn standing(&self) -> usize { self.near.standing() as usize + self.far.as_ref().is_some_and(|f| f.standing()) as usize } }
fn dist(a: V, b: V) -> f32 { (gap(a, b).powi(2) + (a[2] - b[2]).powi(2)).sqrt() }
struct Deck { things: Vec<Pair>, lines: Vec<[Piece; 6]>, near: [bool; 3], crest: Vec<[Piece; 3]>, lamps: Vec<Piece>, souls: Vec<Soul>, /** on the loungers in the pools, and for which visit they were chosen */ sun: Vec<Soul>, sunned: Option<u32>, visit: u32, here: bool, fires: Fires, crackle: Hum, lap: Hum, ask: (i32, usize), rest: Option<Repose> }
impl Deck {
    fn new() -> Deck { Deck { things: PIECES.iter().map(Pair::new).collect(), lines: LINES.iter().map(|l| std::array::from_fn(|k| Piece::new(if k < 3 { l.1[k] } else { l.2[k - 3] }, l.0, FLAT, 330))).collect(), near: [true; 3], crest: CRESTS.iter().map(|c| std::array::from_fn(|k| Piece::new(c.1[k], c.0, FLAT, 360))).collect(), lamps: LANTERNS.iter().map(|l| Piece::new(l.0, l.1, l.2, 120)).collect(), souls: vec![], sun: vec![], sunned: None, visit: 0, here: false, fires: Fires::new(), crackle: Hum::new("fire", FIRES[0], 11.0), lap: Hum::new("water", MIDDLE, 30.0), ask: (0, 0), rest: None } }
    fn hush(&mut self) { if self.ask.0 > 0 { unsafe { hudPromptDelete(self.ask.0); } } self.ask = (0, 0); }
    fn clear(&mut self) { self.hush(); if let Some(mut r) = self.rest.take() { r.end(); } for i in 0..8 { self.fires.off(i); } self.crackle.end(); self.lap.end(); for s in self.souls.iter_mut().chain(&mut self.sun) { s.end(); } self.souls.clear(); self.sun.clear(); self.sunned = None; self.here = false; for p in &mut self.things { p.end(); } for p in self.lines.iter_mut().flatten().chain(self.crest.iter_mut().flatten()).chain(&mut self.lamps) { if p.standing() { p.end(); } } }
    fn standing(&self) -> usize { self.things.iter().map(|p| p.standing()).sum::<usize>() + self.lines.iter().flatten().chain(self.crest.iter().flatten()).chain(&self.lamps).filter(|p| p.standing()).count() }
}
static mut DECK_: Option<Deck> = None;
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::DECK, 0); if let Ok(mut e) = EARS.lock() { for i in e.drain(..) { unsafe { eventUnsubscribe(i); } } } unsafe { keyboardHandlerUnregister(typed); if let Some(r) = DECK_.as_mut() { r.clear(); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().chain(&MORE).copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let file = mods().join("LegendaryOasis91.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.todo.clone(); let mut seen = watched(); let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64); let mut serial = 910_000_000 + (seed % 90_000) as u32 * 100;
    if let Ok(mut e) = EARS.lock() { e.push(unsafe { eventSubscribe(MODULE, c"legendary.cash".as_ptr(), heard, std::ptr::null_mut()) }); } unsafe { keyboardHandlerRegister(typed); DECK_ = Some(Deck::new()); } let q = unsafe { DECK_.as_mut().unwrap() }; q.visit = seed as u32 % 1000; log(&format!("ready: {} pieces, {} lanterns, {} fires, {} places on the rims", PIECES.len(), LANTERNS.len(), FIRES.len(), RIM.len()));
    let (mut last, mut looked, mut told, mut clock, mut turn, mut wait, mut fade, mut rest) = (Instant::now(), Instant::now(), Instant::now(), 0.0f32, 0usize, 400u32, 0.0f32, ago(9000));
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); room::mine(room::DECK, q.souls.iter().chain(&q.sun).filter(|s| s.id != Id::default()).count()); seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; log("settings read"); } }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let sitting = q.rest.as_ref().is_some_and(|m| m.placed); let feet = if sitting { [body[0], body[1], DECK] } else { [body[0], body[1], body[2] - 1.03] };
        let away = gap(feet, MIDDLE); if !set.on || away > 420.0 { if q.standing() > 0 { q.clear(); q.visit += 1; log("put away"); } wait = 500; continue } wait = 0;
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let night = dark(hour, minute);
        // what stands: one new thing a turn
        let mut made = false; for p in &mut q.things { let g = dist(p.near.at, feet); p.keep(g, &mut made); }
        for i in 0..3 { let g = dist(LINES[i].0, feet); if g > 340.0 { for p in &mut q.lines[i] { if p.standing() { p.end(); } } continue } q.near[i] = g < if q.near[i] { 85.0 } else { 78.0 }; let o = if q.near[i] { 0 } else { 3 }; for k in 0..3 { if !made { made = q.lines[i][o + k].keep(); } } let c = o + colour(i, clock, night, set.every); if q.lines[i][c].standing() { for (k, p) in q.lines[i].iter_mut().enumerate() { p.show(k == c); } } }
        for i in 0..2 { let k = set.crest[(night > 0.4) as usize] - 1; if dist(CRESTS[i].0, feet) > 370.0 { for p in &mut q.crest[i] { if p.standing() { p.end(); } } continue } if !made { made = q.crest[i][k].keep(); } if q.crest[i][k].standing() { for (j, p) in q.crest[i].iter_mut().enumerate() { p.show(j == k); } } }
        for (i, p) in q.lamps.iter_mut().enumerate() { let g = dist(p.at, feet); if g > 150.0 { if p.standing() { p.end(); } continue } if g < 128.0 && !made { made = p.keep(); } if p.standing() && g < 45.0 && (turn + i) % 3 == 0 { let (z, a) = bob(i, clock); let w = world(p.at); call(SET_POS, &[p.id.0, p.id.1, xy(w), f(w[2] + z), 0, 0, 0, f(-1.0)]); call(HEADING, &[p.id.0, p.id.1, f(p.turn + a)]); } }
        // the guests
        room::far(away - 24.0); let low = feet[2] < 9.0; // from the passage to the casino and from the casino nobody sees the pools: the house needs their places there (31 December 2026: it may own 120 people, and the gaming floor alone has a hundred)
        let walled = (feet[0] > 45.6 || feet[0] > 16.0 && feet[1] < 17.5) && feet[1] < 26.6 && (6.4..14.8).contains(&feet[2]);
        let near = !walled && away < if q.here { 84.0 } else { 72.0 } && (low || away < 60.0); if near && !q.here { q.visit = q.visit.wrapping_add(1); let g = if night > 0.5 { [set.guests[0], set.guests[1]] } else { [set.guests[2], set.guests[3]] }; if q.souls.iter().all(|s| s.life == Life::None) { q.souls = cast(q.visit, g[0], g[1]).into_iter().map(Soul::new).collect(); } } q.here = near;
        // the loungers on the shelves: whoever is near one of the pools sees them taken, from seven in the morning to eleven at night. Those right before him come first, then the guests at the fires, then the rest
        if q.sunned != Some(q.visit) && q.sun.iter().all(|s| s.life == Life::None) { q.sun = sunning(q.visit).into_iter().map(Soul::new).collect(); q.sunned = Some(q.visit); }
        let mut order: Vec<(f32, usize)> = q.sun.iter().enumerate().map(|(i, s)| (gap(post(&s.role).0, feet), i)).collect(); order.sort_by(|a, b| a.0.total_cmp(&b.0)); let close = order.iter().filter(|o| o.0 < 30.0).count();
        for (n, (g, i)) in order.into_iter().enumerate() {
            if n == close { for (i, s) in q.souls.iter_mut().enumerate() { if made && !matches!(s.life, Life::Shown | Life::Coming | Life::Going) { continue } made |= s.keep(near, feet, &set, i as u32 * 13 + q.visit); } }
            let s = &mut q.sun[i]; if s.life == Life::None && g > 60.0 { continue } let want = low && !walled && post(&s.role).1.contains(&hour) && g < if s.life == Life::None { 48.0 } else { 60.0 }; if made && !matches!(s.life, Life::Shown | Life::Coming | Life::Going) { continue } made |= s.keep(want, feet, &set, i as u32 * 17 + q.visit + 400);
        }
        // the fires, the noises, the light
        let burn = night > 0.15; q.fires.keep(feet, burn, &set); let (n, g) = (0..8).map(|i| (i, gap(FIRES[i], feet))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap(); if q.crackle.at != FIRES[n] && g < 14.0 { q.crackle.end(); q.crackle.at = FIRES[n]; } let party = gap([-10.1, 57.0, 4.45], q.crackle.at) < 20.0 || gap([-10.1, 57.0, 4.45], feet) < 18.0; q.crackle.step(if burn && g < 6.5 && low && !party { 0.34 * set.sound * (1.0 - g / 6.5).clamp(0.0, 1.0).sqrt() } else { 0.0 }, dt); // small and only close by; never against the DJ let wet = RIM.iter().map(|r| gap(r.0, feet)).fold(99.0, f32::min); q.lap.at = [feet[0], feet[1], DECK]; q.lap.step(if wet < 14.0 && low { 0.16 * set.sound * (1.0 - wet / 14.0) } else { 0.0 }, dt);
        if set.lamps > 0.0 && night > 0.02 { for i in 0..8 { if gap(FIRES[i], feet) < 60.0 { let w = world([FIRES[i][0], FIRES[i][1], FIRES[i][2] + 0.34]); call(LIGHT, &[xy(w), f(w[2]), 255, 164, 84, f(4.2), f(flicker(i, clock) * set.fire * set.lamps * night)]); } }
            if set.canopy > 0.0 { for b in 0..8 { let (p, l) = SEATS[2 * b]; let q = SEATS[2 * b + 1].0; let m = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0, p[2]]; if gap(m, feet) < 45.0 { let w = world(go(m, l, 0.25, 0.0, 1.72)); call(LIGHT, &[xy(w), f(w[2]), 255, 196, 128, f(3.0), f(set.canopy * set.lamps * night)]); } } }
            for p in PARASOLS { if gap(p, feet) < 55.0 { let w = world(p); call(LIGHT, &[xy(w), f(w[2]), 255, 204, 140, f(4.6), f(set.canopy * 2.2 * set.lamps * night)]); } }
            for p in STEPS { if gap(p, feet) < 70.0 { let w = world(p); call(LIGHT, &[xy(w), f(w[2]), 130, 232, 255, f(7.5), f(set.water * 0.8 * set.lamps * night)]); } }
            for (l, c, r) in [([-20.7f32, 102.0, 3.95f32], [255u64, 226, 176], 9.0f32), ([20.0, 75.3, 3.95], [255, 226, 176], 8.0)] { if gap(l, feet) < 120.0 { let w = world(l); call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(r), f(set.water * set.lamps * night)]); } }
            for l in LAMPS.iter().filter(|l| l.0 == "Shallows") { if gap(l.1, feet) < 80.0 { let w = world(l.1); let c = [[110u32, 226, 255], [255, 206, 128], [70, 120, 255]][colour(if l.1[0] < 0.0 { 0 } else { 2 }, clock, night, set.every)]; call(LIGHT, &[xy(w), f(w[2]), c[0] as u64, c[1] as u64, c[2] as u64, f(l.3), f(set.water * 0.8 * set.lamps * night)]); } } }
        // the money
        let answers: Vec<(u32, bool, u64)> = MAIL.lock().map(|mut m| m.drain(..).collect()).unwrap_or_default(); if let Some(m) = q.rest.as_mut() { for (id, ok, _) in answers { if let Some((i, _, what)) = m.order { if i == id { m.order = None; m.d.paid(what, ok); log(&format!("{what:?}: {}", if ok { "paid" } else { "not paid" })); } } } if m.order.is_some_and(|o| o.1.elapsed().as_millis() > 2500) { let w = m.order.take().unwrap().2; m.d.paid(w, false); m.d.say("The bar is busy. Try again", BRIGHT); } }
        // he
        let foot = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !yes(DEAD, &[me.0, me.1]); let view_ = unsafe { gameInView() } != 0 || seen; let mut key = None; let mut sit = None;
        if seen && set.todo != done { done = set.todo.clone(); let w: Vec<&str> = done.split_whitespace().collect(); log(&format!("asked by the file: {done}")); match w.first() { Some(&"sit") => sit = w.get(1).and_then(|v| v.parse::<usize>().ok()).filter(|&s| s < SEATS.len()), Some(&"key") => key = [("up", Key::Up), ("down", Key::Down), ("yes", Key::Yes), ("back", Key::Back), ("view", Key::View)].iter().find(|k| w.get(1) == Some(&k.0)).map(|k| k.1), _ => {} } }
        if q.rest.is_none() {
            let s = if foot && view_ && (feet[2] - DECK).abs() < 0.8 && rest.elapsed().as_millis() > 900 && !yes(ANY, &[me.0, me.1, 0]) { (0..SEATS.len()).filter(|&s| seat_of_his(s)).map(|s| (s, gap(SEATS[s].0, feet))).filter(|h| h.1 < 1.45).min_by(|a, b| a.1.total_cmp(&b.1)).map(|h| h.0) } else { None };
            match s { Some(s) => { if q.ask.0 == 0 { q.ask = (unsafe { hudPrompt(if night > 0.15 { c"Relax by the fire" } else { c"Relax by the pool" }.as_ptr()) }, s); } q.ask.1 = s; if unsafe { hudPromptPressed(q.ask.0) } != 0 { sit = Some(s); } } None => if q.ask.0 != 0 { q.hush(); } }
            if let (Some(s), true) = (sit, foot) { q.hush(); log(&format!("he sits down at {s}")); q.rest = Some(Repose::new(s, me, feet)); }
        }
        let mut over = false;
        if let Some(m) = q.rest.as_mut() {
            deaf(); if !foot || m.me != me { m.stage = Stage::Rise; m.since = ago(400); }
            match m.stage {
                Stage::Sit => { let r = m.rest(); let ok = ready(r.0); if !m.placed { fade = (fade + dt / 0.28).min(1.0); if fade >= 1.0 && (ok || m.since.elapsed().as_millis() > 3000) { m.set_down(&set); m.camera(); play(me, r.0, r.1, true, 0.0, 0.0); m.base = r; m.since = Instant::now(); m.hands = Buttons::new(); m.d.say("Welcome. What are you drinking?", 0xF3CC74FF); } } else { m.camera(); if m.since.elapsed().as_millis() > 260 { m.stage = Stage::Stay; m.since = Instant::now(); } } }
                Stage::Stay => { fade = (fade - dt / 0.45).max(0.0); let k = key.or(if view_ { m.hands.read() } else { None }); match m.step(dt, k, &set) { Some(Ask::Pay(w, dollars)) => { serial += 1; m.order = Some((serial, Instant::now(), w)); tell(&format!("{{\"id\":{serial},\"take\":{}}}", dollars * 100)); }
                        Some(Ask::Leave) => { let back: u32 = m.d.coming.iter().map(|c| CARD[c.card].price).sum(); if back > 0 { serial += 1; tell(&format!("{{\"id\":{serial},\"give\":{}}}", back * 100)); } m.stage = Stage::Rise; m.since = Instant::now(); log(&format!("he gets up, {} dollars", m.d.spent - back.min(m.d.spent))); } _ => {} }
                    if let Some(c) = m.d.coming.iter().find(|c| c.way == Way::Pass && c.age > CARD[c.card].ready + 0.9).map(|c| c.card) { m.d.served(c); } m.camera(); if view_ && fade < 0.6 { hud::corner(&m.rows(), 1.0 - fade); } }
                Stage::Rise => { fade = (fade + dt / 0.28).min(1.0); if fade < 1.0 { m.camera(); } else { m.end(); over = true; } }
            }
        } else if fade > 0.0 { fade = (fade - dt / 0.45).max(0.0); }
        if over { q.rest = None; rest = Instant::now(); } if fade > 0.0 { let k = fade * fade * (3.0 - 2.0 * fade); unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (255.0 * k) as u32); } }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); log(&format!("{} pieces, {} guests of {}, he is {away:.0} m off, night {night:.2}, near {:?}, rims {:?}; {}", q.standing(), q.souls.iter().filter(|s| s.life == Life::Shown).count(), q.souls.len(), q.near, (0..3).map(|i| colour(i, clock, night, set.every)).collect::<Vec<_>>(), q.rest.as_ref().map(|m| format!("seat {} {:?}, drink {:?}", m.seat, m.stage, m.d.drink)).unwrap_or_default())); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

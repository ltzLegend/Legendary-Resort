//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::{desk::{self, Desk, Key, Order}, hud_rows::*, plan::*, sport::*};
use std::{ffi::{c_char, c_void, CStr, CString}, sync::{atomic::{AtomicBool, AtomicU32, Ordering::*}, Mutex}, time::{Duration, Instant}};
#[path = "../../common/room.rs"] mod room;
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
}
#[path = "hud.rs"] mod hud;
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106; const ANY: u64 = 0x7F07AEBCA854B5CF;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE;
const CAM: u64 = 0xD81D29F467466460; const CAM_AIM: u64 = 0xE3C5BF3D6B74C6CB; const CAM_SHOW: u64 = 0x1B6BD1B0CCD7EE98; const CAM_END: u64 = 0x2802AEBAB1981F49; const CAM_IS: u64 = 0x89B028FBEAC52BA8; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const HOLD_OFF: u64 = 0xF863094301664992;
const ON_SCREEN: u64 = 0x3374F13934AF2850;
const NEEDED: [u64; 33] = [ON_SCREEN, PLAYER, POSITION, IN_CAR, DEAD, HOUR, MINUTE, LIGHT, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, CAM, CAM_AIM, CAM_SHOW, CAM_END, CAM_IS];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryBoard88 {s}")) { unsafe { logLine(c.as_ptr()) } } }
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
/// His tickets lie beside the casino's wallet, one folder above the copy of the game.
fn drawer() -> Option<std::path::PathBuf> { beside().parent().map(|p| p.join("LegendaryTickets.txt")) }
/// A test run of mine: only then the settings may give orders, and his drawer stays shut (LegendaryWatch.txt begins with "on").
fn watched() -> bool { std::fs::read_to_string(mods().join("LegendaryWatch.txt")).is_ok_and(|s| s.trim_start().starts_with("on")) }
include!("faces.in");
// ---- words with the plugin that keeps the casino's money (LegendaryFloor41)
static MAIL: Mutex<Vec<(u32, bool, u64)>> = Mutex::new(Vec::new()); static ENGAGED: AtomicBool = AtomicBool::new(false); static EARS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
fn number(s: &str, k: &str) -> Option<u64> { let i = s.find(&format!("\"{k}\":"))? + k.len() + 3; let t: String = s[i..].chars().skip_while(|c| *c == ' ').take_while(|c| c.is_ascii_digit()).collect(); t.parse().ok() }
extern "C" fn heard(name: *const c_char, json: *const c_char, _: *mut c_void) { if name.is_null() || json.is_null() { return } let (Ok(n), Ok(j)) = (unsafe { CStr::from_ptr(name) }.to_str(), unsafe { CStr::from_ptr(json) }.to_str()) else { return };
    if n == "legendary.cash" { if let (Some(i), Some(ok), Some(s)) = (number(j, "id"), number(j, "ok"), number(j, "spare")) { if let Ok(mut m) = MAIL.lock() { if m.len() < 64 { m.push((i as u32, ok == 1, s)); } } } } else if n == "legendary.engaged" { ENGAGED.store(number(j, "on") == Some(1), Release); } }
fn tell(json: &str) { if let Ok(c) = CString::new(json) { unsafe { eventEmit(c"legendary.bet".as_ptr(), c.as_ptr()); } } }
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let p = mods().join("Standing41D").join("sounds").join("board").join(format!("{name}.wav")); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
const SCREEN: V = [-59.31, 59.50, 7.40];
// ---- buttons
static KEYS: AtomicU32 = AtomicU32::new(0);
extern "C" fn typed(code: u32, _: u16, _: u8, _: i32, _: i32, _: i32, up: i32) { crate::hands::press(&KEYS, code, up); }
struct Buttons { was: u32, since: Instant, again: Instant }
impl Buttons { fn read(&mut self) -> Option<Key> { let mut s = PadState::default(); unsafe { getPadState(&mut s); } let now = (s.buttons as u32 | crate::hands::choosing(KEYS.load(Acquire))) & 0x330F; let new = now & !self.was; if now != self.was { self.since = Instant::now(); self.again = Instant::now(); } self.was = now;
        let k = if new != 0 { new } else if now & 0x30F != 0 && self.since.elapsed().as_millis() > 430 && self.again.elapsed().as_millis() > 130 { self.again = Instant::now(); now & 0x30F } else { 0 };
        [(1, Key::Up), (2, Key::Down), (4, Key::Left), (8, Key::Right), (0x100, Key::Less), (0x200, Key::More), (0x1000, Key::Yes), (0x2000, Key::Back)].iter().find(|q| k & q.0 != 0).map(|q| q.1) } }
const DEAF: [u64; 17] = [0x4D8FB4C1, 0xFDA83190, 0x8FD015D8, 0xD27782E3, 0x7065027D, 0xB4E465B5, 0xDB096B85, 0xDE794E3E, 0x750C8010, 0xE30CD707, 0x06052D11, 0xD9D0E1C0, 0xB2F377E8, 0x07CE1E61, 0xF84FA74F, 0x8FFC75D6, 0xCEFD9220];
fn deaf() { unsafe { blockGameInput(1 | 2 | 8); if nativeExists(HOLD_OFF) != 0 { for c in DEAF { call(HOLD_OFF, &[0, c, 1]); } } } }
/// A thing of the room that this plugin keeps: pictures, odds, ticker, figures.
struct Piece { key: u64, at: V, turn: f32, id: Id, since: Instant, shown: bool, bad: u8 }
impl Piece {
    fn new(key: u64, at: V, turn: f32) -> Piece { Piece { key, at, turn, id: Id::default(), since: ago(1000), shown: true, bad: 0 } }
    fn keep(&mut self) -> bool {
        if self.key == 0 || self.bad > 4 || self.since.elapsed().as_millis() < 120 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(self.at); let mut e = Id::default(); self.since = Instant::now(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(self.turn)]); call(FAR, &[e.0, e.1, 110]); call(MISSION, &[e.0, e.1, 1, 1]); call(DISPLAY, &[e.0, e.1, 0]); self.id = e; self.shown = false; true
    }
    fn show(&mut self, on: bool) { if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn standing(&self) -> bool { self.id != Id::default() }
}
/// One of several in the same place is seen; the old one stays until the new one is there.
fn only(set: &mut [Piece], k: Option<usize>) { match k { None => for p in set { p.show(false); }, Some(k) if set.get(k).is_some_and(|p| p.standing()) => for (i, p) in set.iter_mut().enumerate() { p.show(i == k); }, _ => {} } }
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Going }
struct Guest { key: u64, id: Id, life: Life, since: Instant, act: u32, turn: u32, until: f32, alpha: i32, bad: u32 }
const STAND: f32 = 1.045;
struct Scene<'a> { visit: u32, him: V, set: &'a Settings, /** somebody has scored: the people on their feet cheer */ cheer: bool }
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), life: Life::None, since: ago(9000), act: 0, turn: 0, until: 0., alpha: 0, bad: 0 } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn spot(&self, i: usize, s: &Settings) -> (V, [f32; 2], Does) { let (mut p, l, d) = who(i); let m = match d { Does::Recliner => s.recliner, Does::Stool => s.stool, _ => [0.0; 2] }; p[2] += m[0]; p[0] += l[0] * m[1]; p[1] += l[1] * m[1]; (p, l, d) }
    fn begin(&mut self, i: usize, name: &str, s: &Settings) { let (at, look, does) = self.spot(i, s); let Id(a, b) = self.id; self.act = joaat(name); let w = world(at);
        if matches!(does, Does::Recliner | Does::Stool) { call(AT_SEAT, &[a, b, self.act as u64, xy(w), f(w[2]), f(heading(look)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } else { call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); } }
    /// Something for a few seconds, then he goes on as before.
    fn briefly(&mut self, i: usize, name: &str, secs: f32, s: &Settings) { if self.life == Life::Shown { self.begin(i, name, s); self.until = secs; self.since = ago(1000); } }
    fn put(&self, p: V, up: f32, look: [f32; 2]) { let w = world(p); let Id(a, b) = self.id; call(SET_POS, &[a, b, xy(w), f(w[2] + up), 1, 0, 1, f(0.)]); call(HEADING, &[a, b, f(heading(look))]); }
    fn keep(&mut self, i: usize, wanted: bool, s: &Scene) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { *self = Guest { turn: self.turn + 1, bad: self.bad, ..Guest::new() }; return false }
        if self.bad > 6 { return false } let (at, look, does) = self.spot(i, s.set); let sits = matches!(does, Does::Recliner | Does::Stool); let Id(a, b) = self.id;
        match self.life {
            Life::None => { if !wanted || self.ms() < 250 || !room::room(0) { return false } let n = i + s.visit as usize + self.bad as usize; self.key = match does { Does::Clerk | Does::Barman => STAFF[n % 2], Does::Door => BOUNCER[0], _ => FANS[(i * 5 + s.visit as usize * 3 + self.bad as usize) % FANS.len()] }; call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world(at); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(look), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryBoard88"); self.go(Life::None); return true }
                self.id = e; let Id(a, b) = e; call(DISPLAY, &[a, b, 0]); call(ALPHA, &[a, b, 0, 0]); call(BLOCK, &[a, b, 1]); if !sits { self.put(at, STAND, look); } self.alpha = 0; self.begin(i, act(i, self.turn), s.set); self.until = stay(i, self.turn); self.go(Life::Coming); true }
            Life::Coming => { if yes(USING, &[a, b, self.act as u64]) && self.ms() > 700 { if !sits { let z = place(self.id).map_or(1.0, |p| p[2] - at[2]); self.put(at, if (z - 1.0).abs() < 0.3 { z } else { 1.0 }, look); call(FREEZE, &[a, b, 1]); } call(DISPLAY, &[a, b, 1]); self.alpha = if (s.him[0] - at[0]).hypot(s.him[1] - at[1]) < 26.0 { 0 } else { 254 }; self.go(Life::Shown); }
                else if self.ms() > 6500 { log(&format!("guest {i} does not begin {}", act(i, self.turn))); self.bad += 1; self.turn += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Shown => { if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 800).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); } if !wanted { self.go(Life::Going); return false }
                if s.cheer && does == Does::Guest && mix(i as u32, self.since.elapsed().as_millis() as u32 / 700) % 3 != 0 { self.briefly(i, if act(i, self.turn).contains("drink") { "stand_cheer_drink" } else { "stand_cheer" }, 4.6 + (i % 4) as f32 * 0.5, s.set); return false }
                if self.ms() as f32 > self.until * 1000.0 { self.turn += if matches!(does, Does::Clerk | Does::Barman) { 0 } else { 1 }; self.until = stay(i, self.turn); self.begin(i, act(i, self.turn), s.set); self.since = ago(1000); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 700).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { erase(&mut self.id, true); let (t, b) = (self.turn, self.bad); *self = Guest { turn: t, bad: b, ..Guest::new() }; } false }
        }
    }
}
struct Room { main: Vec<Piece>, /** what moves on it: 28 frames for each sport */ reel: Vec<Piece>, /** when the reel began */ from: f32, odds: Vec<Piece>, ticker: Vec<Piece>, digits: Vec<Vec<Piece>>, guests: Vec<Guest>, list: Vec<usize>, visit: u32, near: bool, asks: Vec<(u8, i32, String)>, murmur: i32, gain: f32, sent: f32 }
impl Room {
    fn new() -> Room { let set = |k: &[u64], at: V, h: f32| k.iter().map(|&k| Piece::new(k, at, h)).collect::<Vec<_>>(); Room { main: set(&MAIN.0, MAIN.1, MAIN.2), reel: set(&REEL, MAIN.1, MAIN.2), from: 0.0, odds: set(&ODDS.0, ODDS.1, ODDS.2), ticker: set(&TICKER.0, TICKER.1, TICKER.2), digits: SLOTS.iter().map(|s| set(&DIGIT, s.0, s.1)).collect(), guests: (0..PEOPLE).map(|_| Guest::new()).collect(), list: vec![], visit: 0, near: false, asks: vec![], murmur: 0, gain: 0.0, sent: -1.0 } }
    fn all(&mut self) -> impl Iterator<Item = &mut Piece> { self.main.iter_mut().chain(&mut self.reel).chain(&mut self.odds).chain(&mut self.ticker).chain(self.digits.iter_mut().flatten()) }
    fn people(&self) -> usize { self.guests.iter().filter(|g| g.id != Id::default()).count() }
    fn hush(&mut self) { for (_, id, _) in self.asks.drain(..) { if id > 0 { unsafe { hudPromptDelete(id); } } } }
    fn quiet(&mut self) { if self.murmur > 0 { unsafe { audioStop(self.murmur); } } self.murmur = 0; self.gain = 0.0; self.sent = -1.0; }
    fn clear(&mut self) { self.hush(); self.quiet(); for p in self.all() { erase(&mut p.id, false); p.bad = 0; } for g in &mut self.guests { erase(&mut g.id, true); *g = Guest::new(); } }
    fn ask(&mut self, want: &[(u8, String)]) -> Option<u8> {
        let hit = self.asks.iter().find(|a| unsafe { hudPromptPressed(a.1) } != 0).map(|a| a.0);
        if !self.asks.iter().map(|a| (a.0, a.2.as_str())).eq(want.iter().map(|w| (w.0, w.1.as_str()))) { self.hush(); for (n, t) in want { let c = CString::new(t.as_str()).unwrap_or_default(); let id = unsafe { if *n == 1 { hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_X")) } else { hudPrompt(c.as_ptr()) } }; self.asks.push((*n, id, t.clone())); } } hit
    }
}
/// He stands at a window and bets: the camera, his feet held.
struct Seat { d: Desk, cam: u64, me: Id, hands: Buttons, since: Instant }
impl Seat {
    fn new(k: usize, b: &Book, me: Id, last: Option<(usize, usize, usize)>) -> Option<Seat> { let (e, a, fov) = view(k); let (e, a) = (world(e), world(a)); let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(fov), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return None }
        call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 1, 650, 1, 0, 0]); let (_, l, _) = desk(k); call(FREEZE, &[me.0, me.1, 1]); call(HEADING, &[me.0, me.1, f(heading(l))]); KEYS.store(0, Release); Some(Seat { d: Desk::new(k, b, last), cam: c, me, hands: Buttons { was: 0xFFFF, since: Instant::now(), again: Instant::now() }, since: Instant::now() }) }
    fn end(&self) { if yes(CAM_IS, &[self.cam]) { call(CAM_SHOW, &[0, 1, 500, 1, 0, 0]); call(CAM_END, &[self.cam, 0]); } call(FREEZE, &[self.me.0, self.me.1, 0]); }
}
static mut ROOM: Option<Room> = None; static mut SEAT: Option<Seat> = None;
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::BOARD, 0); if let Ok(mut e) = EARS.lock() { for i in e.drain(..) { unsafe { eventUnsubscribe(i); } } } unsafe { keyboardHandlerUnregister(typed); if let Some(s) = SEAT.take() { s.end(); } if let Some(r) = ROOM.as_mut() { r.clear(); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let file = mods().join("LegendaryBoard88.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.todo.clone(); let mut seen = watched();
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64); let mut book = Book::new(seed); let mut kept = String::new(); if !seen { if let Some(s) = drawer().and_then(|p| std::fs::read_to_string(p).ok()) { book.load(&s); kept = book.keep(); } }
    if let Ok(mut e) = EARS.lock() { for n in [c"legendary.cash", c"legendary.engaged"] { e.push(unsafe { eventSubscribe(MODULE, n.as_ptr(), heard, std::ptr::null_mut()) }); } } unsafe { keyboardHandlerRegister(typed); ROOM = Some(Room::new()); } let q = unsafe { ROOM.as_mut().unwrap() }; log(&format!("ready: 24 fixtures, {PEOPLE} places, {} tickets in his pocket", book.tickets.len()));
    let (mut last, mut looked, mut told, mut clock, mut turn, mut wait, mut glow) = (Instant::now(), Instant::now(), Instant::now(), 0.0f32, 0usize, 400u32, 0.0f32); let mut spare: Option<u64> = None; let mut serial = (seed % 100_000) as u32 * 10; let mut order: Option<(u32, Instant, Order)> = None; let mut pays: Option<(u32, Instant, u64)> = None; let mut choice: Option<(usize, usize, usize)> = None; let mut rest = ago(5000);
    let mut toast: Vec<(Vec<Row>, f32)> = vec![]; let mut dice = Dice(seed | 1); let mut mine = false; let mut cheers = 0u32; let mut hall = true;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.5); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1); glow = (glow - dt * 1.3).max(0.0);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); room::mine(room::BOARD, q.people()); seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; log("settings read"); } if !seen { let k = book.keep(); if k != kept { if let Some(p) = drawer() { if std::fs::write(p, &k).is_ok() { kept = k; } } } } }
        let who_ = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = who_ else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03]; let far = (feet[0] - DOOR[0]).hypot(feet[1] - DOOR[1]); let d = off(feet); let is_in = inside(feet);
        // the games go on wherever he is
        let mut news = vec![]; let was = book.live.game; let settled = book.step(dt, &mut news); if book.live.game != was { mine = false; }
        for t in &settled { log(&format!("ticket {}: {:?} on B{:02}, {} to {}: {:?}", t.no, t.pick, t.game + 1, book.live.a, book.live.b, t.fate)); toast.push((desk::ended(t, &book.live), 0.0)); }
        if !mine && book.tickets.iter().any(|t| t.fate == Fate::Open && t.game == book.live.game) { mine = true; toast.push((desk::begins(&book.live), 0.0)); }
        // the money: what was asked for, what comes back
        let answers: Vec<(u32, bool, u64)> = MAIL.lock().map(|mut m| m.drain(..).collect()).unwrap_or_default();
        for (id, ok, has) in answers { spare = Some(has); if let Some((i, _, Order::Bet { game, pick, cents })) = order { if i == id { order = None; let mut words = ("The cashier says no".to_string(), BRIGHT); if ok { match book.bet(game, pick, cents) { Some(n) => { words = (format!("Ticket {n} is yours. Good luck!"), GREEN); let p = unsafe { SEAT.as_ref() }.map_or(desk(0).0, |s| desk(s.d.k).0); noise("ticket", [p[0], p[1], FLOOR + 1.1], 9.0, 0.7 * set.sound, false); log(&format!("ticket {n}: {:?} on B{:02}, {}", pick, game + 1, dollars(cents)));
                        if let Some(c) = unsafe { SEAT.as_ref() }.and_then(|s| desk(s.d.k).2) { q.guests[18 + c].briefly(18 + c, "prop_cashregister_shopkeeper_registeropen_calm", 5.0, &set); } } None => { serial += 1; tell(&format!("{{\"id\":{serial},\"give\":{cents}}}")); words.0 = "That game has started. Your money is back".into(); } } }
                    if let Some(s) = unsafe { SEAT.as_mut() } { s.d.wait = false; s.d.say(&words.0, words.1); } } }
            if let Some((i, _, cents)) = pays { if i == id { pays = None; if ok { book.paid(); noise("paid", [feet[0], feet[1], FLOOR + 1.1], 9.0, 0.8 * set.sound, false); toast.push((vec![Row::new(0.0205).text("The Board, with compliments", QUIET), Row::new(0.0340).text(&format!("{} paid out", dollars(cents)), GREEN)], 0.0)); log(&format!("paid {}", dollars(cents))); if let Some(c) = near_desk(feet).and_then(|k| desk(k).2) { q.guests[18 + c].briefly(18 + c, "prop_cashregister_shopkeeper_registeropen_calm", 5.0, &set); } } } } }
        if order.is_some_and(|o| o.1.elapsed().as_millis() > 2500) { order = None; log("no word from the cashier"); if let Some(s) = unsafe { SEAT.as_mut() } { s.d.wait = false; s.d.say("The cashier is away. Try again", BRIGHT); } } if pays.is_some_and(|o| o.1.elapsed().as_millis() > 2500) { pays = None; log("no word from the cashier"); }
        // the noise of it, only for whoever is about
        let mut cheer = false; let loud = if is_in { 1.0 } else if d < 11.0 { 0.35 * (1.0 - d / 11.0) } else { 0.0 } * set.sound; let sport = GAMES[book.live.game].sport; let own = settled.first().map(|t| t.fate != Fate::Lost);
        let scored = news.iter().any(|n| matches!(n, News::Score(..))); for n in &news { let mut roar = |k: f32| { cheers += 1; noise(["cheer_1", "cheer_2", "cheer_3"][cheers as usize % 3], SCREEN, 34.0, k * loud, false); }; match *n {
            News::Begins => { noise("call", SCREEN, 34.0, 0.55 * loud, false); } News::Pause | News::Goes => if sport != Sport::Baseball { noise("whistle", SCREEN, 30.0, 0.30 * loud, false); },
            News::Score(_, p) => match sport { Sport::Football => { glow = 1.0; cheer = p > 3 || dice.unit() < 0.5; roar(if p > 3 { 0.85 } else { 0.5 }); } Sport::Hockey => { glow = 1.0; cheer = true; noise("horn", SCREEN, 34.0, 0.55 * loud, false); roar(0.8); } Sport::Baseball => { glow = 0.8; cheer = p > 1; roar(if p > 1 { 0.8 } else { 0.45 }); } Sport::Basketball => { glow = glow.max(0.35); if p == 3 && dice.unit() < 0.30 { cheer = dice.unit() < 0.4; roar(0.40); } } },
            News::Over => { noise(if matches!(sport, Sport::Basketball | Sport::Hockey) { "horn" } else { "whistle" }, SCREEN, 34.0, 0.55 * loud, false); if own == Some(false) { noise("groan", SCREEN, 34.0, 0.8 * loud, false); } else { glow = 1.0; cheer = true; roar(if own == Some(true) { 1.0 } else { 0.7 }); } } } }
        // the things of the room stand as long as the room itself is seen through its door
        if !set.on || far > 135.0 || far > 118.0 && !q.main[0].standing() { if q.main.iter().any(|p| p.standing()) || q.people() > 0 { q.clear(); q.visit += 1; log("put away"); } if let Some(s) = unsafe { SEAT.take() } { s.end(); } wait = if toast.is_empty() { 250 } else { 0 }; }
        else { wait = 0;
            let mut made = false; let l = &book.live; let (a, b, p) = (l.a, l.b, l.period); let quiet = l.phase == Phase::Final && l.left() == 0.0; let blank = l.phase == Phase::Soon; let part = |v: u32, k: u32| { let t = 10u32.pow(k); (v >= t || k == 0).then_some((v / t % 10) as usize) };
            let show: [Option<usize>; 7] = if blank { [None, None, Some(0), None, None, None, Some(0)] } else { [part(a, 2), part(a, 1), part(a, 0), Some(p.min(9) as usize), part(b, 2), part(b, 1), part(b, 0)] };
            for i in 0..6 { if !made { made |= q.main[i].keep(); } } for i in 0..4 { if !made { made |= q.odds[i].keep(); } if !made { made |= q.ticker[i].keep(); } } if d < 60.0 { for k in 0..7 { if let Some(n) = show[k] { if !made { made |= q.digits[k][n].keep(); } let next = (n + 1) % 10; if !made && k % 3 != 0 { made |= q.digits[k][next].keep(); } } } } for k in 0..7 { for n in 0..10 { if Some(n) != show[k] && q.digits[k][n].standing() && turn % 97 == n { q.digits[k][n].keep(); } } }
            only(&mut q.main, Some(sport.picture())); let s0 = sport.picture() * FRAMES; if d < 60.0 { for i in s0..s0 + FRAMES { if !made { made |= q.reel[i].keep(); } } } if scored { q.from = clock - AT_THE_GOAL; } let on = q.reel[s0..s0 + FRAMES].iter().all(|p| p.standing()).then(|| s0 + frame(clock - q.from)); only(&mut q.reel, on); let page = unsafe { SEAT.as_ref() }.map_or((clock / 9.0) as usize % 4, |s| s.d.page()); only(&mut q.odds, Some(page)); only(&mut q.ticker, Some((clock / 7.0) as usize % 4)); for k in 0..7 { only(&mut q.digits[k], show[k]); } let _ = quiet;
            let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let t = hour as f32 + minute as f32 / 60.0; let night = if t > 12.0 { ((t - 18.6) / 1.2).clamp(0., 1.) } else { (7.0 - t).clamp(0., 1.) };
            // the people: the first of them as he comes along the deck, everybody when he is at the door
            room::far(d); let come = d < 46.0 || q.near && d < 60.0; if come && !q.near || q.near && turn % 240 == 0 { q.list = list(q.visit, if night > 0.5 { set.night } else { set.day }); } q.near = come; let most = if !q.near { 0 } else if d < 15.0 || d < 24.0 && q.people() > GLIMPSE { q.list.len() } else { GLIMPSE };
            { let s = Scene { visit: q.visit, him: feet, set: &set, cheer }; for k in 0..q.list.len() { if made { break } let i = q.list[k]; made |= q.guests[i].keep(i, k < most, &s); } for i in 0..PEOPLE { if q.guests[i].life != Life::None && !q.list.contains(&i) { q.guests[i].keep(i, false, &s); } } if cheer && made { for i in 0..PEOPLE { let g = &mut q.guests[i]; if g.life == Life::Shown { g.keep(i, q.list.contains(&i), &s); } } } }
            // murmur of the crowd
            q.gain += (loud * 0.42 - q.gain).clamp(-dt * 0.5, dt * 0.5); if q.gain > 0.005 && q.murmur <= 0 { q.murmur = noise("crowd_loop", SCREEN, 36.0, q.gain.max(0.01), true); q.sent = q.gain; } else if q.murmur > 0 { if q.gain <= 0.004 && loud == 0.0 { q.quiet(); } else if (q.gain - q.sent).abs() > 0.01 { q.sent = q.gain; unsafe { audioVolume(q.murmur, q.gain); } } }
            // lamps
            if set.lamps > 0.0 && d < 55.0 { let p0 = set.lamps * (set.power * night + set.power_day * (1.0 - night)); for i in 0..LAMPS.len() { if set.only >= 0 && set.only as usize != i { continue } let l = light(i, sport.picture(), clock, glow); let w = world(l.at); call(LIGHT, &[xy(w), f(w[2]), l.rgb[0] as u64, l.rgb[1] as u64, l.rgb[2] as u64, f(l.reach), f(l.power * p0)]); } if set.only < 0 && night > 0.02 { for (s, t, z, c, reach, share) in OUTSIDE { let w = world(at(s, t, z)); call(LIGHT, &[xy(w), f(w[2]), c[0] as u64, c[1] as u64, c[2] as u64, f(reach), f(set.lamps * set.power * night * share)]); } } }
            // at a window or at the machine
            let foot = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !yes(DEAD, &[me.0, me.1]); let view_ = unsafe { gameInView() } != 0 || seen; let at_ = if foot && is_in { near_desk(feet) } else { None };
            let mut hit = None; if unsafe { SEAT.is_none() } { let mut want = vec![]; if at_.is_some() && view_ && rest.elapsed().as_millis() > 700 && pays.is_none() && !yes(ANY, &[me.0, me.1, 0]) { want.push((0u8, "Place a bet".to_string())); if book.owed() > 0 { want.push((1, format!("Cash your tickets   {}", dollars(book.owed())))); } } hit = q.ask(&want); } else { q.hush(); }
            let mut key = None; if seen && set.todo != done { done = set.todo.clone(); let w: Vec<&str> = done.split_whitespace().collect(); let n: Vec<usize> = w.iter().skip(1).filter_map(|v| v.parse().ok()).collect(); log(&format!("asked by the file: {done}")); match w.first() { Some(&"desk") => hit = Some(0), Some(&"cash") => hit = Some(1), Some(&"key") => key = [("up", Key::Up), ("down", Key::Down), ("left", Key::Left), ("right", Key::Right), ("less", Key::Less), ("more", Key::More), ("yes", Key::Yes), ("back", Key::Back)].iter().find(|k| w.get(1) == Some(&k.0)).map(|k| k.1), Some(&"bet") if n.len() == 3 && order.is_none() => { serial += 1; let cents = STAKES[n[2] % 9] * 100; order = Some((serial, Instant::now(), Order::Bet { game: n[0] % 24, pick: PICKS[n[1] % 6], cents })); tell(&format!("{{\"id\":{serial},\"take\":{cents}}}")); } Some(&"skip") => book.live.hurry = true, _ => {} } }
            if hit == Some(1) && book.owed() > 0 { serial += 1; let c = book.owed(); pays = Some((serial, Instant::now(), c)); tell(&format!("{{\"id\":{serial},\"give\":{c}}}")); rest = Instant::now(); q.hush(); }
            if hit == Some(0) { q.hush(); serial += 1; tell(&format!("{{\"id\":{serial},\"ask\":1}}")); unsafe { SEAT = Seat::new(at_.unwrap_or(0), &book, me, choice); } }
            let mut leave = false; if let Some(s) = unsafe { SEAT.as_mut() } { deaf(); let k = key.or(if view_ { s.hands.read() } else { None }); match s.d.step(k, &book, spare, dt) { Some(Order::Done) => leave = true, Some(o @ Order::Bet { cents, .. }) => { serial += 1; order = Some((serial, Instant::now(), o)); tell(&format!("{{\"id\":{serial},\"take\":{cents}}}")); } None => {} } choice = Some((s.d.game, s.d.pick, s.d.stake)); if !foot || !is_in || s.me != me { leave = true; } if !leave { if desk(s.d.k).2.is_some() && s.since.elapsed().as_millis() > 650 && q.odds[s.d.page()].shown { hud::mark(s.d.game, s.d.pick, clock); } hud::corner(&s.d.rows(&book, spare), 1.0); } }
            if leave { if let Some(s) = unsafe { SEAT.take() } { s.end(); } rest = Instant::now(); }
        }
        // a word in the corner, when nothing else stands there
        let free = unsafe { SEAT.is_none() } && !ENGAGED.load(Acquire) && q.asks.is_empty(); if free != hall { hall = free; } if let Some((rows, t)) = toast.first_mut() { if free { *t += dt; let o = (*t / 0.35).min(1.0).min((8.0 - *t) / 0.6); if *t >= 8.0 { toast.remove(0); } else { hud::corner(rows, o); wait = 0; } } }
        if toast.len() > 6 { toast.remove(1); }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); let l = &book.live; log(&format!("B{:02} {:?} {:?} {} to {} period {}, next B{:02}, {} tickets, owed {}, {} people of {}, pictures {}, he is {d:.1} m off, spare {spare:?}", l.game + 1, GAMES[l.game].sport, l.phase, l.a, l.b, l.period, book.next() + 1, book.tickets.len(), dollars(book.owed()), q.people(), q.list.len(), q.main.iter().filter(|p| p.standing()).count())); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

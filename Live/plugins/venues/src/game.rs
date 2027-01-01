//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::{ear, hud_rows::*, plan::{self, *}, show::{joaat, Clock, STYLES}};
use std::{ffi::{c_char, c_void, CStr, CString}, sync::{atomic::{AtomicBool, Ordering::*}, Mutex}, time::{Duration, Instant}};
#[path = "../../common/room.rs"] mod room; #[path = "../../vault/src/hud.rs"] mod hud;
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn eventEmit(name: *const c_char, json: *const c_char) -> i32; fn eventSubscribe(m: *mut c_void, name: *const c_char, f: extern "C" fn(*const c_char, *const c_char, *mut c_void), ctx: *mut c_void) -> i32; fn eventUnsubscribe(id: i32);
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn getGameImage(size: *mut u64) -> *const u8; fn audioPlayAt(path: *const u16, at: Xyz, range: f32, volume: f32, again: i32) -> i32;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32; fn spawnVehicle(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32;    
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn drawPoly(p: *const f32, n: i32, c: u32); fn drawTextFont(s: *const c_char, x: f32, y: f32, size: f32, c: u32, align: i32, font: i32); fn getTextWidthFont(s: *const c_char, size: f32, font: i32) -> f32;
    fn createTextureFromPixels(px: *const u32, w: i32, h: i32) -> i32; fn drawImage(t: i32, x: f32, y: f32, w: f32, h: f32, o: f32); fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32;
}
#[link(name = "kernel32")] extern "system" { fn GetCurrentProcess() -> *mut c_void; fn ReadProcessMemory(p: *mut c_void, a: *const c_void, b: *mut c_void, n: usize, r: *mut usize) -> i32; }
#[path = "../../skybar/src/radio.rs"] mod radio;
#[path = "../../skybar/src/decks.rs"] mod decks;
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE;
const CAR_DELETE: u64 = 0x73B58F071DF56F62; const LET_GO: u64 = 0xBE729DC69D64058B; const DIRT: u64 = 0x116EA2F58A73CB9F; const DOORS: u64 = 0xF8A2AA2669087595; const HIS_CAR: u64 = 0x12C6863A44A5C057; const STOLEN: u64 = 0x200DA36593CD037E; const SIZE: u64 = 0x2FAB58182347222A; const ENGINE: u64 = 0x3465D18749B305EB; const KEEP_ON: u64 = 0x17C5DC7CEAB64580; const LIGHTS: u64 = 0x6AD351829D60F5F1; const SEAT_HIM: u64 = 0x61E3F9C208A4F29D; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const TIE: u64 = 0x54F86920946442C7; const BONE: u64 = 0x3893EDB145357016;
const TURN_OFF: u64 = 0xE762788D92177600;
const NEEDED: [u64; 33] = [PLAYER, POSITION, IN_CAR, DEAD, HOUR, MINUTE, LIGHT, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, TURN_OFF, CAR_DELETE, LET_GO, HIS_CAR, STOLEN, SIZE];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryVenues114 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn erase(e: &mut Id, how: u64) { if *e != Id::default() { let mut c = *e; call(how, &[&mut c as *mut Id as u64]); } *e = Id::default(); }
fn ago(ms: u64) -> Instant { Instant::now().checked_sub(Duration::from_millis(ms)).unwrap_or_else(Instant::now) }
fn mods() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))).unwrap_or_default() }
/// A test run of mine: only then the settings may give orders (LegendaryWatch.txt begins with "on").
fn watched() -> bool { std::fs::read_to_string(mods().join("LegendaryWatch.txt")).is_ok_and(|s| s.trim_start().starts_with("on")) }
fn have(key: u64) -> bool { if yes(LOADED, &[key]) { return true } call(REQUEST, &[key, 0]); false }
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let mut p = mods().join("Standing41D").join("sounds"); for q in format!("{name}.wav").split('/') { p = p.join(q); } let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
/// A noise that goes on, louder or softer.
struct Hum { name: &'static str, at: V, range: f32, id: i32, gain: f32, sent: f32 }
impl Hum { fn new(name: &'static str, at: V, range: f32) -> Hum { Hum { name, at, range, id: 0, gain: 0.0, sent: -1.0 } }
    fn step(&mut self, want: f32, dt: f32) { self.gain += (want - self.gain).clamp(-dt * 0.4, dt * 0.4); if self.gain > 0.005 && self.id <= 0 { self.id = noise(self.name, self.at, self.range, self.gain.max(0.01), true); self.sent = self.gain; } else if self.id > 0 { if self.gain <= 0.004 && want <= 0.0 { self.end(); } else if (self.gain - self.sent).abs() > 0.012 { self.sent = self.gain; unsafe { audioVolume(self.id, self.gain); } } } }
    fn end(&mut self) { if self.id > 0 { unsafe { audioStop(self.id); } } self.id = 0; self.gain = 0.0; self.sent = -1.0; } }
// ---- words with the plugin that keeps the casino's money (LegendaryFloor41)
static MAIL: Mutex<Vec<(u32, bool, u64)>> = Mutex::new(Vec::new()); static EARS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
fn number_of(s: &str, k: &str) -> Option<u64> { let i = s.find(&format!("\"{k}\":"))? + k.len() + 3; let t: String = s[i..].chars().skip_while(|c| *c == ' ').take_while(|c| c.is_ascii_digit()).collect(); t.parse().ok() }
extern "C" fn heard(_: *const c_char, json: *const c_char, _: *mut c_void) { if json.is_null() { return } let Ok(j) = (unsafe { CStr::from_ptr(json) }.to_str()) else { return }; if let (Some(i), Some(ok), Some(s)) = (number_of(j, "id"), number_of(j, "ok"), number_of(j, "spare")) { if let Ok(mut m) = MAIL.lock() { if m.len() < 64 { m.push((i as u32, ok == 1, s)); } } } }
fn tell(json: &str) { if let Ok(c) = CString::new(json) { unsafe { eventEmit(c"legendary.bet".as_ptr(), c.as_ptr()); } } }
impl Id { pub fn valid(self) -> bool { self != Id::default() } }
mod worn { include!("../../floor/code/worn.rs"); }
/// Dresses, and what may lie over one; the bride's own: ivory, down to the floor.
const DRESSES: u32 = 0xE067789F; const OVER: [u32; 4] = [0xB82D0DBA, 0x485EE834, 0x70D4BE6A, 0x9925C067]; const GOWN: u32 = 0xF68DA49F;
include!("faces.in"); include!("meter.rs"); include!("wheel.rs");
// ---- one person
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Going }
struct Guest { key: u64, id: Id, life: Life, since: Instant, act: u32, turn: u32, until: f32, alpha: i32, bad: u32, held: bool, up: bool, decks: decks::Decks, more: [Id; 2] }
const STAND: f32 = 1.045;
#[derive(Clone, Copy)] struct Scene<'a> { visit: u32, night: bool, him: V, style: usize, drop: bool, set: &'a Settings }
/// Which of the game's ways at the desk goes with a style: techno, latin, hip-hop.
fn way(style: usize) -> usize { [0, 0, 0, 1, 2][style % 5] }
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), life: Life::None, since: ago(9000), act: 0, turn: 0, until: 0., alpha: 0, bad: 0, held: false, up: false, decks: decks::Decks::new(), more: [Id::default(); 2] } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn spot(i: usize, s: &Settings) -> (V, [f32; 2], Does) { let p = PEOPLE[i]; let mut at = p.at; if let Some(k) = MOVES.iter().position(|m| m.1 == p.does) { let m = s.shift[k]; at = [at[0] + p.look[0] * m[1], at[1] + p.look[1] * m[1], at[2] + m[0]]; } (at, p.look, p.does) }
    fn begin(&mut self, i: usize, name: &str, s: &Settings) {
        let (at, look, does) = Guest::spot(i, s); let Id(a, b) = self.id; self.act = joaat(name); let w = world(at);
        if does.sits() { call(AT_SEAT, &[a, b, self.act as u64, xy(w), f(w[2]), f(heading(look)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } else { call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); }
    }
    fn put(&self, p: V, up: f32, look: [f32; 2]) { let w = world(p); let Id(a, b) = self.id; call(SET_POS, &[a, b, xy(w), f(w[2] + up), 1, 0, 1, f(0.)]); call(HEADING, &[a, b, f(heading(look))]); }
    fn end(&mut self) { for m in &mut self.more { erase(m, DELETE); } erase(&mut self.id, DELETE_PED); }
    /// One step; true when the game made a person.
    fn keep(&mut self, i: usize, wanted: bool, s: &Scene) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { for m in &mut self.more { erase(m, DELETE); } *self = Guest { turn: self.turn + 1, bad: self.bad, ..Guest::new() }; return false }
        if self.bad > 6 { return false } let (at, look, does) = Guest::spot(i, s.set); let sits = does.sits(); let plays = does == Does::Decks && self.bad % 3 != 2; let Id(a, b) = self.id;
        match self.life {
            Life::None => { if !wanted || self.ms() < 250 || !room::room(0) { return false } let k = mix(s.visit, i as u32 * 3 + 1) as usize + self.bad as usize; let (key, woman) = face(does, i, k, s.night); self.key = key;
                if does == Does::Decks { self.decks = decks::Decks::of(woman); } call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => {
                if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false }
                if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { log(&format!("the model of place {i} does not come: {:016X}", self.key)); self.bad += 1; self.go(Life::None); } return false }
                let w = world(at); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(look), &mut e) }; call(RELEASE, &[self.key]);
                if ok == 0 || e == Id::default() { room::refused("LegendaryVenues114"); self.go(Life::None); return true }
                self.id = e; let Id(a, b) = e; call(DISPLAY, &[a, b, 0]); call(ALPHA, &[a, b, 0, 0]); call(BLOCK, &[a, b, 1]); if !sits { self.put(at, STAND, look); } self.alpha = 0; self.held = false; if !plays { let n = act(i, self.turn, s.night); self.begin(i, n, s.set); self.until = stay(i, self.turn); } self.go(Life::Coming); true }
            Life::Coming if plays => {
                if !self.held { if self.ms() > 900 { let z = place(self.id).map_or(1.03, |p| p[2] - at[2]); let z = if (z - 1.03).abs() < 0.2 { z } else { 1.03 }; call(FREEZE, &[a, b, 1]); self.put(at, z, look); self.held = true; } return false }
                if self.decks.keep(self.id, way(s.style)) { self.appear(s, at); } else if self.ms() > 9000 { log("the DJ's clips do not come"); self.bad += 1; self.end(); self.go(Life::None); } false }
            // the bride: one who came in a dress, so that the gown takes its place; the jacket goes
            Life::Coming if does == Does::Bride && !self.held => {
                let w = worn::worn(self.id); if w.len() < 8 { if self.ms() > 4000 { self.end(); self.go(Life::None); } return false }
                if !w.iter().any(|p| p.1 == DRESSES) { self.turn += 1; self.end(); let t = self.turn; self.go(Life::None); if t > 60 { self.bad = 9; log("no bride to be had"); } return false }
                self.held = true; worn::strip(self.id, &OVER); let ok = worn::wear(self.id, GOWN); log(&format!("the bride is dressed: {ok}, the {}. one", self.turn + 1)); self.since = Instant::now(); false }
            Life::Coming => {
                if yes(USING, &[a, b, self.act as u64]) && self.ms() > 700 { if !sits { let z = place(self.id).map_or(1.0, |p| p[2] - at[2]); self.put(at, if (z - 1.0).abs() < 0.3 { z } else { 1.0 }, look); call(FREEZE, &[a, b, 1]); } self.appear(s, at); }
                else if self.ms() > 6500 { log(&format!("guest {i} does not begin {}", act(i, self.turn, s.night))); self.bad += 1; self.turn += 1; self.end(); self.go(Life::None); } false }
            Life::Shown => {
                if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 800).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); }
                if !wanted { self.go(Life::Going); return false } if does == Does::Bride { self.bridal(s.set); } if plays { self.decks.keep(self.id, way(s.style)); return false }
                if does == Does::Dance { if s.drop && !self.up { self.up = true; self.begin(i, ["stand_dance_techno_handsinair_max", "stand_cheer"][(i + self.turn as usize) % 2], s.set); self.until = 5.5; self.since = ago(1000); return false } if !s.drop { self.up = false; } }
                if self.ms() as f32 > self.until * 1000.0 { self.turn += 1; self.until = stay(i, self.turn); let n = act(i, self.turn, s.night); self.begin(i, n, s.set); self.since = ago(1000); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 700).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { self.end(); let (t, b) = (self.turn, self.bad); *self = Guest { turn: t, bad: b, ..Guest::new() }; } false }
        }
    }
    /// The bride's veil and her flowers: things of our own, tied to the head and to the right hand.
    fn bridal(&mut self, s: &Settings) {
        for (k, (key, bone)) in [(VEIL, "SKEL_Head"), (BOUQUET, "SKEL_R_Hand")].into_iter().enumerate() {
            if self.more[k] != Id::default() || !have(key) { continue } let Id(a, b) = self.id; let Some(n) = raw(BONE, &[a, b, joaat(bone) as u64]).map(|r| r[0] as u32 as i32).filter(|n| *n >= 0) else { continue }; let Some(w) = place(self.id) else { continue }; let mut e = Id::default();
            if unsafe { spawnObject(key, Xyz(w[0], w[1], w[2] + 1.0, 0.0), &mut e) } == 0 || e == Id::default() { continue } let m = s.bridal[k]; call(TOUCH, &[e.0, e.1, 0, 0, 0]);
            call(TIE, &[e.0, e.1, a, b, n as u32 as u64, f(m[0]) | f(m[1]) << 32, f(m[2]), f(m[3].to_radians()) | f(m[4].to_radians()) << 32, f(m[5].to_radians()), 0, 0, 0, 0, 2, 1]); self.more[k] = e;
        }
    }
    fn appear(&mut self, s: &Scene, at: V) { let Id(a, b) = self.id; call(DISPLAY, &[a, b, 1]); self.alpha = if gap(s.him, at) < 26.0 { 0 } else { 254 }; self.go(Life::Shown); }
}
// ---- a thing of ours: a loudspeaker, the turning table, a cloud of confetti
struct Piece { key: u64, id: Id, since: Instant, bad: u8 }
impl Piece {
    fn new(key: u64) -> Piece { Piece { key, id: Id::default(), since: ago(1000), bad: 0 } }
    fn standing(&self) -> bool { self.id != Id::default() }
    /// One step of its life; true when the game made something.
    fn keep(&mut self, at: V, turn: f32, far: u32) -> bool {
        if self.key == 0 || self.bad > 4 || self.since.elapsed().as_millis() < 120 { return false }
        if self.standing() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } return false } self.since = Instant::now();
        if !have(self.key) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } return false }
        let w = world(at); let mut e = Id::default(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(FAR, &[e.0, e.1, far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); self.id = e; self.put(at, turn); true
    }
    fn put(&self, at: V, turn: f32) { if !self.standing() { return } let w = world(at); let Id(a, b) = self.id; call(SET_POS, &[a, b, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); let t = turn.to_radians(); call(HEADING, &[a, b, f(heading([t.sin(), -t.cos()]))]); }
    fn off(&mut self) { erase(&mut self.id, DELETE); self.bad = 0; }
}
// ---- the car on the podium
/// Cars that fit on the table; another one on every visit.
const RIDES: [(&str, u64); 4] = [("the Furia", 0x53A3F4AE497E0C3B), ("the Itali RSX", 0xFC18EF4CCE88602D), ("the Paragon", 0xD97CB42A0C5CC67D), ("the Windsor", 0xE35F4C932B2E9C3F)];
#[derive(Clone, Copy, PartialEq, Debug)] enum Draw { Idle, Paying(u32), Rolling, Lost, Won, Out }
struct Podium { table: Piece, car: Id, which: usize, mid: V, tried: Instant, draw: Draw, since: Instant, ticket: u32, tick: u32, sparks: Vec<(Piece, V, f32, f32)>, day: u32 }
impl Podium {
    fn new() -> Podium { Podium { table: Piece::new(TABLE), car: Id::default(), which: 0, mid: [0.0; 3], tried: ago(9000), draw: Draw::Idle, since: Instant::now(), ticket: 0, tick: 0, sparks: vec![], day: 0 } }
    fn t(&self) -> f32 { self.since.elapsed().as_secs_f32() }
    fn go(&mut self, d: Draw) { self.draw = d; self.since = Instant::now(); }
    /// The middle of the car over the ground, and how far its tyres hang under its own middle.
    fn measure(key: u64) -> V { #[repr(C, align(16))] #[derive(Default)] struct Out([f32; 4]); let (mut lo, mut hi) = (Out::default(), Out::default()); call(SIZE, &[key, &mut lo as *mut Out as u64, &mut hi as *mut Out as u64]); log(&format!("the car measures {:.2?} to {:.2?}", &lo.0[..3], &hi.0[..3])); [(lo.0[0] + hi.0[0]) / 2.0, (lo.0[1] + hi.0[1]) / 2.0, -lo.0[2].clamp(-2.0, 0.0)] }
    fn stand(&self, turn: f32, s: &Settings) { if self.car == Id::default() { return } let t = turn.to_radians(); let h = heading([t.sin(), -t.cos()]); let p = world(PODIUM); let (c, q) = (h.cos(), h.sin()); let (mx, my) = (self.mid[0] + s.car[1], self.mid[1] + s.car[2]);
        let w = [p[0] - (mx * c - my * q), p[1] - (mx * q + my * c), PODIUM[2] + 0.325 + self.mid[2] + s.car[0]]; let Id(a, b) = self.car; call(SET_POS, &[a, b, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[a, b, f(h)]); }
    fn keep(&mut self, turn: f32, s: &Settings) -> bool {
        if self.table.keep(PODIUM, turn, 112) { return true } let (name, key) = RIDES[self.which % RIDES.len()];
        if self.car == Id::default() { if self.tried.elapsed().as_millis() < 1500 { return false } if !have(key) { if !yes(VALID, &[key]) { log(&format!("the game does not know {name}")); self.which += 1; self.tried = Instant::now(); } return false } self.tried = Instant::now(); self.mid = Podium::measure(key);
            let w = world(PODIUM); let mut e = Id::default(); if unsafe { spawnVehicle(key, Xyz(w[0], w[1], w[2] + 1.0, 0.0), 0.0, &mut e) } == 0 || e == Id::default() { return true } let Id(a, b) = e; call(MISSION, &[a, b, 1, 1]); call(FREEZE, &[a, b, 1]); call(DIRT, &[a, b, 0]); call(DOORS, &[a, b, 2]); call(ENGINE, &[a, b, 0, 1, 1]); self.car = e; self.stand(turn, s); log(&format!("{name} stands on the podium")); return true }
        if self.tried.elapsed().as_millis() > 2500 { self.tried = Instant::now(); if !ours(self.car, key) { self.car = Id::default(); } } false
    }
    fn turn(&self, turn: f32, s: &Settings) { self.table.put(PODIUM, turn); self.stand(turn, s); }
    /// Four clouds go up, one after the other.
    fn burst(&mut self) { for (k, (at, wait)) in MOUTHS.iter().enumerate() { self.sparks.push((Piece::new(CONFETTI[k % CONFETTI.len()]), *at, *wait, 90.0 * k as f32)); } }
    fn clear(&mut self) { self.table.off(); if self.car != Id::default() { if yes(EXISTS, &[self.car.0, self.car.1]) { erase(&mut self.car, CAR_DELETE); } self.car = Id::default(); } for p in &mut self.sparks { p.0.off(); } self.sparks.clear(); if !matches!(self.draw, Draw::Out) { self.draw = Draw::Idle; } }
}
/// Petals over the couple.
struct Petals { all: Vec<(Piece, V, f32)>, since: Instant }
// ---- the whole
const VOICES: [V; 2] = [[86.35, 106.45, 5.70], [89.15, 106.45, 5.70]];
struct House { guests: Vec<Guest>, lists: [Vec<usize>; 2], near: [bool; 2], visit: u32, set: [Piece; 2], clock: Clock, style: Option<usize>, told: Option<usize>, tried: Instant, sent: f32, gain: f32, asks: Vec<(u8, i32, String)>, podium: Podium, petals: Petals, bells: Instant, organ: Hum, day: u32, meter: Meter, signs: Signs }
impl House {
    fn new() -> House { House { guests: (0..PEOPLE.len()).map(|_| Guest::new()).collect(), lists: [vec![], vec![]], near: [false; 2], visit: 0, set: [Piece::new(SPEAKER), Piece::new(SPEAKER)], clock: Clock::new(), style: None, told: None, tried: ago(5000), sent: -1.0, gain: 0.0, asks: vec![], podium: Podium::new(), petals: Petals { all: vec![], since: ago(60000) }, bells: Instant::now(), organ: Hum::new("chapel/organ", [-66.4, 159.8, 6.4], 30.0), day: 0, meter: Meter::new(), signs: Signs::new() } }
    fn people(&self) -> usize { self.guests.iter().filter(|g| g.id != Id::default()).count() }
    fn hush(&mut self) { for (_, id, _) in self.asks.drain(..) { if id > 0 { unsafe { hudPromptDelete(id); } } } }
    /// The lines at the lower right: 0 on A, 1 on Y. The one that was pressed.
    fn ask(&mut self, want: &[(u8, String)]) -> Option<u8> {
        let hit = self.asks.iter().find(|a| unsafe { hudPromptPressed(a.1) } != 0).map(|a| a.0);
        if !self.asks.iter().map(|a| (a.0, a.2.as_str())).eq(want.iter().map(|w| (w.0, w.1.as_str()))) { self.hush(); for (n, t) in want { let c = CString::new(t.as_str()).unwrap_or_default(); let id = unsafe { if *n == 1 { hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_Y")) } else { hudPrompt(c.as_ptr()) } }; self.asks.push((*n, id, t.clone())); } } hit
    }
    fn hush_music(&mut self) { for p in &mut self.set { if p.standing() { call(TURN_OFF, &[p.id.0, p.id.1]); p.off(); } } self.told = None; self.sent = -1.0; self.gain = 0.0; }
    fn leave(&mut self, v: usize) { for i in 0..PEOPLE.len() { if PEOPLE[i].venue == v { self.guests[i].end(); self.guests[i] = Guest::new(); } } self.near[v] = false; if v == YACHT { self.hush_music(); self.style = None; } else { self.organ.end(); for p in &mut self.petals.all { p.0.off(); } self.petals.all.clear(); } self.visit += 1; }
    fn throw(&mut self, snd: f32) { if self.petals.since.elapsed().as_secs() < 12 { return } self.petals.since = Instant::now(); for (k, at) in [[-64.55, 159.80, 5.6], [-62.6, 159.55, 5.4], [-61.2, 160.1, 5.3]].into_iter().enumerate() { self.petals.all.push((Piece::new(PETALS[k % PETALS.len()]), at, 0.22 * k as f32)); } noise("chapel/bells", [-62.5, 159.8, 7.6], 34.0, 0.8 * snd, false); }
}
static mut HOUSE: Option<House> = None;
/// What the DJ on board plays by itself: neither what the pool nor what the Sky Bar plays at that hour.
fn usual(h: u32) -> usize { if (9..=18).contains(&h) { 1 } else { 3 } }
/// Small rows at the lower right, the last one lowest.
fn rows(l: &[(&str, u32)]) { let v: Vec<Row> = l.iter().rev().map(|(t, c)| Row::new(0.0245).text(t, *c)).collect(); hud::corner(&v, 1.0); }
extern "C" fn unload() { STOP.store(true, Release); ear::stop(); if let Ok(mut e) = EARS.lock() { for i in e.drain(..) { unsafe { eventUnsubscribe(i); } } } unsafe { if let Some(c) = HOUSE.as_mut() { c.hush(); c.leave(YACHT); c.leave(CHAPEL); c.podium.clear(); c.meter.clear(); c.signs.clear(); room::mine(room::VENUES, 0); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let sings = radio::NEEDED.iter().all(|&n| unsafe { nativeExists(n) } != 0); let file = mods().join("LegendaryVenues114.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.todo.clone(); let mut seen = watched();
    unsafe { HOUSE = Some(House::new()); for (name, ear) in [(c"legendary.cash", heard as extern "C" fn(*const c_char, *const c_char, *mut c_void)), (c"legendary.progressive", metered), (c"legendary.wheelboard", wheeled)] { let i = eventSubscribe(MODULE, name.as_ptr(), ear, std::ptr::null_mut()); if i > 0 { if let Ok(mut e) = EARS.lock() { e.push(i); } } } } let q = unsafe { HOUSE.as_mut().unwrap() }; ear::start(); log(&format!("ready: {} places, music {sings}", PEOPLE.len()));
    let (mut last, mut looked, mut told, mut clock, mut turn, mut wait, mut serial) = (Instant::now(), Instant::now(), Instant::now(), 0.0f32, 0usize, 400u32, 11_400_000u32);
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 72000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); room::mine(room::VENUES, q.people()); seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { if s.speaker != set.speaker { q.told = None; } set = s; log("settings read"); } }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03];
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let night = dark(hour, minute); let foot = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !yes(DEAD, &[me.0, me.1]);
        let order = if seen && set.todo != done { done = set.todo.clone(); done.clone() } else { String::new() }; let mut made = false; let mut asks: Vec<(u8, String)> = vec![];
        let d = [off(YACHT, feet), off(CHAPEL, feet)]; let here = feet[2] > 6.3 && feet[2] < 13.0; let dp = if here { gap(feet, PODIUM) } else { 999.0 };
        for v in 0..2 { if q.near[v] && (d[v] > GO[v] || !set.on[v]) { q.leave(v); log(["the yacht is put away", "the chapel is put away"][v]); } }
        // ---- the podium in the casino
        if set.on[2] && dp < 62.0 {
            let a = turned(clock); made |= q.podium.keep(a, &set); if dp < 45.0 || turn % 6 == 0 { q.podium.turn(a, &set); }
            let p0 = set.lamps * set.podium; if p0 > 0.0 && dp < 45.0 { let win = matches!(q.podium.draw, Draw::Won); for (k, l) in PRIZE_LAMPS.iter().enumerate() { let w = world(l.0); let b = if win { 0.6 + 1.2 * (0.5 + 0.5 * (clock * 9.0 + k as f32 * 1.57).sin()) } else { 1.0 }; call(LIGHT, &[xy(w), f(w[2]), l.1[0] as u64, l.1[1] as u64, l.1[2] as u64, f(l.2), f(p0 * b)]); } }
            let snd = set.sound; let mut k = 0; while k < q.podium.sparks.len() { let t = q.podium.t() - q.podium.sparks[k].2; let far = q.podium.sparks[k].1; let base = q.podium.sparks[k].3; let (up, _, seen_) = flight(t.max(0.0)); let at = [far[0] + (PODIUM[0] - far[0]) * 0.28, far[1] + (PODIUM[1] - far[1]) * 0.28, far[2] + up - 0.4]; let s = &mut q.podium.sparks[k].0;
                if t > FLIGHT { s.off(); q.podium.sparks.remove(k); continue } if t >= 0.0 { if !s.standing() { made |= s.keep(at, base, 80); } s.put(at, base + 26.0 * t); if s.standing() { call(ALPHA, &[s.id.0, s.id.1, (255.0 * seen_) as u64, 0]); } } k += 1; }
            let ropes = foot && at_ropes(feet) && unsafe { gameInView() } != 0; let win = number(q.day); let name = RIDES[q.podium.which % RIDES.len()].0;
            match q.podium.draw {
                Draw::Idle => if ropes && q.podium.car != Id::default() { asks.push((0, format!("Win {name}: take a ticket for ${}", set.price))); }
                Draw::Paying(id) => { let r = MAIL.lock().ok().and_then(|mut m| m.iter().position(|x| x.0 == id).map(|i| m.remove(i))); match r { Some((_, true, _)) => { q.podium.ticket = 1 + mix(clock.to_bits(), id ^ turn as u32) % TICKETS; if order.starts_with("lucky") || done.starts_with("lucky") { q.podium.ticket = win; } q.podium.tick = 0; q.podium.go(Draw::Rolling); } Some(_) => { log("no money for a ticket"); q.podium.go(Draw::Lost); q.podium.ticket = 0; } None => if q.podium.t() > 3.0 { q.podium.go(Draw::Idle); } } }
                Draw::Rolling => { let n = shown(q.podium.t(), q.podium.ticket); if n != q.podium.tick { q.podium.tick = n; noise("prize/tick", PODIUM, 9.0, 0.35 * snd, false); } if q.podium.t() > ROLL + 0.5 { if q.podium.ticket == win { log("he has won the car"); q.podium.go(Draw::Won); q.podium.burst(); noise("prize/win", [PODIUM[0], PODIUM[1], 9.5], 40.0, 0.9 * snd, false); } else { q.podium.go(Draw::Lost); } } }
                Draw::Lost => if q.podium.t() > 5.0 { q.podium.go(Draw::Idle); }
                Draw::Won => if q.podium.t() > 2.0 { if foot && dp < 9.0 { asks.push((0, format!("Drive {name} out"))); } if q.podium.t() > 60.0 { q.podium.go(Draw::Idle); q.podium.which += 1; q.podium.clear(); } }
                Draw::Out => {}
            }
        } else if q.podium.table.standing() || q.podium.car != Id::default() { if !matches!(q.podium.draw, Draw::Out) { q.podium.clear(); q.podium.which += 1; q.day = q.day.wrapping_add(1); } }
        // ---- the progressives on the tall screens
        let dm = if here { Meter::far(feet) } else { 999.0 };
        if set.meter && dm < 24.0 {
            // for tests: "do jackpot 9 2 …" (table, which meter)
            if let Some(o) = order.strip_prefix("jackpot") { let n: Vec<u64> = o.split_whitespace().filter_map(|w| w.parse().ok()).collect(); let (at, what) = (n.first().copied().unwrap_or(16) as u8, n.get(1).copied().unwrap_or(0) as u8); if let Ok(mut m) = METERED.lock() { if m.cents[0] == 0 { m.cents = [2_541_862, 1_240_673, 561_820, 279_455]; } let c = m.cents[[0, 0, 1, 2, 3][what.min(4) as usize]]; if at == 16 { m.lit = 0b101001; } else { m.table = at; m.eyes = 0b00100; } m.won = Some((if what == 1 { c / 10 } else { c }, what, at)); } }
            if !made { made |= q.meter.step(feet, &set, clock); }
        } else if q.meter.standing() && (dm > 30.0 || !set.meter) { q.meter.clear(); }
        // ---- the number boards at the roulette tables
        let dw = if here { Signs::far(feet) } else { 999.0 }; if dw < 21.0 { if !made { made |= q.signs.step(feet); } } else if dw > 30.0 && q.signs.standing() { q.signs.clear(); }
        // ---- he drives it out: dark, the car before the doors, he at the wheel
        if q.podium.draw == Draw::Out { let t = q.podium.t(); let a = if t < 0.6 { t / 0.6 } else if t < 2.6 { 1.0 } else { 1.0 - (t - 2.6) / 0.8 }; unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (a.clamp(0.0, 1.0) * 255.0) as u32); }
            if t > 0.7 && q.podium.tick == 0 { q.podium.tick = 1; let key = RIDES[q.podium.which % RIDES.len()].1; let w = world(FRONT.0); let mut e = std::mem::take(&mut q.podium.car); let same = ours(e, key); /* the very car from the podium, with its paint; a new one only if that is gone */ if !same { e = Id::default(); } q.podium.clear(); if same || have(key) && unsafe { spawnVehicle(key, Xyz(w[0], w[1], w[2] + 0.4, 0.0), heading(FRONT.1), &mut e) } != 0 && e != Id::default() { let Id(a, b) = e; call(MISSION, &[a, b, 1, 1]); call(FREEZE, &[a, b, 0]); call(SET_POS, &[a, b, xy(w), f(w[2] + 0.4), 0, 0, 0, f(-1.0)]); call(HEADING, &[a, b, f(heading(FRONT.1))]); call(DIRT, &[a, b, 0]); call(DOORS, &[a, b, 1]); call(HIS_CAR, &[a, b, 1]); call(STOLEN, &[a, b, 0]); /* the locks and the tracker of newer cars (see LegendaryVault92) */ call(0xE0EF4FFB6A7C23C7, &[a, b, 0]); call(0xEF7185CF3B34C7C6, &[a, b, 0]); for part in [0x8BC8_BE8Du64, 0x3A40_2C7E, 0xBCD8_A25F, 0x6CFD_DD3E, 0x2147_F71C, 0x8C57_0222] { call(0xBAF45734DD937C4E, &[a, b, part]); } call(KEEP_ON, &[a, b, 1]); call(LIGHTS, &[a, b, 2]); call(ENGINE, &[a, b, 1, 1, 0]); call(SEAT_HIM, &[me.0, me.1, a, b, -1i32 as u32 as u64]); let mut c = e; call(LET_GO, &[&mut c as *mut Id as u64]); log("he drives it out"); } else { log("the car did not come"); } q.podium.since = ago(700); }
            if t > 3.4 { q.podium.go(Draw::Idle); q.podium.which += 1; } wait = 0; continue }
        // ---- the yacht and the chapel
        for v in 0..2 {
            if !set.on[v] || d[v] > if q.near[v] { GO[v] } else { COME[v] } { continue } let n = night > 0.5; if !q.near[v] { q.near[v] = true; q.lists[v] = list(v, q.visit, n); log(["he comes to the yacht", "he comes to the chapel"][v]); } else if turn % 240 == 0 { q.lists[v] = list(v, q.visit, n); }
            room::far(d[v]); let st = q.style.unwrap_or(usual(hour)); let s = Scene { visit: q.visit, night: n, him: feet, style: st, drop: drop(q.clock.beat), set: &set };
            for k in 0..q.lists[v].len() { if made { break } let i = q.lists[v][k]; made |= q.guests[i].keep(i, true, &s); } for i in 0..PEOPLE.len() { if PEOPLE[i].venue == v && q.guests[i].life != Life::None && !q.lists[v].contains(&i) { q.guests[i].keep(i, false, &s); } }
        }
        if q.near[YACHT] {
            let on = aboard(feet); let st = q.style.unwrap_or(usual(hour)); for i in 0..2 { if made { break } made |= q.set[i].keep(VOICES[i], 0.0, 40); if q.set[i].standing() { call(DISPLAY, &[q.set[i].id.0, q.set[i].id.1, 0]); } }
            let ears = set.listen && set.music > 0.0 && on; ear::STYLE.store(st, Release); ear::WANTED.store(ears, Release); q.clock.step(dt, if ears { ear::pulse() } else { None });
            let far = gap(feet, VOICES[0]); let loud = if on { 1.0 } else { 0.6 * ((42.0 - far) / 30.0).clamp(0.0, 1.0) }; q.gain += (loud - q.gain).clamp(-dt / 0.9, dt / 0.9); let v = q.gain * set.music; let both = q.set.iter().all(|p| p.standing()); if !both { q.told = None; }
            if sings && both { if q.told != Some(st) && v > 0.01 && q.tried.elapsed().as_millis() > 900 { q.tried = Instant::now(); let mut ok = true; for p in &q.set { ok &= radio::tune(p.id, [STYLES[st].1, STYLES[st].2]) && radio::play(p.id, set.speaker, v); } if ok { log(&format!("the DJ on board plays {}", STYLES[st].0)); q.told = Some(st); q.sent = v; } } else if q.told.is_some() && (v - q.sent).abs() > 0.02 { for p in &q.set { radio::volume(p.id, v); } q.sent = v; } }
            let p0 = set.lamps * (set.yacht[1] * night + set.yacht[0] * (1.0 - night)); if p0 > 0.0 { let kick = q.clock.kick(); for i in 0..YACHT_LAMPS.len() + MOVERS { if i >= YACHT_LAMPS.len() && !on { break } let l = plan::light(i, q.clock.beat, clock, kick); let w = world(l.at); call(LIGHT, &[xy(w), f(w[2]), l.rgb[0] as u64, l.rgb[1] as u64, l.rgb[2] as u64, f(l.reach), f(l.power * p0)]); } }
            if foot && on && (feet[0] - 87.75).abs() < 1.3 && (106.9..=108.3).contains(&feet[1]) && feet[2] < 5.5 && sings && set.music > 0.0 && unsafe { gameInView() } != 0 { asks.push((0, format!("Ask the DJ for {}", STYLES[(st + 1) % STYLES.len()].0))); }
        } else { ear::WANTED.store(false, Release); }
        if q.near[CHAPEL] {
            let p0 = set.lamps * (set.chapel[1] * night + set.chapel[0] * (1.0 - night)); if p0 > 0.0 { for l in &CHAPEL_LAMPS { let w = world(l.0); call(LIGHT, &[xy(w), f(w[2]), l.1[0] as u64, l.1[1] as u64, l.1[2] as u64, f(l.2), f(p0)]); } }
            q.organ.step(if d[CHAPEL] < 32.0 { 0.55 * set.sound * set.music } else { 0.0 }, dt);
            // every other minute the couple gets its petals, and whenever he throws some
            if q.bells.elapsed().as_secs() > 118 && d[CHAPEL] < 26.0 { q.bells = Instant::now(); q.throw(set.sound); } let mut k = 0; let since = q.petals.since.elapsed().as_secs_f32();
            while k < q.petals.all.len() { let (at, after) = (q.petals.all[k].1, q.petals.all[k].2); let t = since - after; let (up, _, seen_) = flight(t.max(0.0)); let p = [at[0], at[1], at[2] + 0.55 * up]; let s = &mut q.petals.all[k].0; if t > FLIGHT { s.off(); q.petals.all.remove(k); continue } if t >= 0.0 { if !s.standing() { made |= s.keep(p, 120.0 * k as f32, 60); } s.put(p, 120.0 * k as f32 + 18.0 * t); if s.standing() { call(ALPHA, &[s.id.0, s.id.1, (255.0 * seen_) as u64, 0]); } } k += 1; }
            if foot && (-64.2..=-58.6).contains(&feet[0]) && (159.0..=160.7).contains(&feet[1]) && q.petals.since.elapsed().as_secs() >= 12 && unsafe { gameInView() } != 0 { asks.push((0, "Throw rose petals".into())); }
        }
        // ---- what he presses, or a test orders
        let hit = q.ask(&asks); let hit = match order.split_whitespace().next() { Some("ticket") | Some("lucky") => { if q.podium.draw == Draw::Idle { serial += 1; q.podium.go(Draw::Paying(serial)); tell(&format!("{{\"id\":{serial},\"take\":{}}}", set.price * 100)); } None } Some("petals") => { q.petals.since = ago(20000); q.throw(set.sound); None } Some("out") => { q.podium.tick = 0; q.podium.go(Draw::Out); None } Some("next") => { q.podium.which += 1; q.podium.clear(); None } Some("press") => Some(0), _ => hit };
        if hit == Some(0) { if dp < 9.0 && q.podium.draw == Draw::Idle { serial += 1; q.podium.go(Draw::Paying(serial)); tell(&format!("{{\"id\":{serial},\"take\":{}}}", set.price * 100)); } else if dp < 9.0 && q.podium.draw == Draw::Won { q.podium.tick = 0; q.hush(); q.podium.go(Draw::Out); } else if aboard(feet) { let st = q.style.unwrap_or(usual(hour)); q.style = Some((st + 1) % STYLES.len()); q.told = None; q.tried = ago(5000); q.hush(); } else if q.near[CHAPEL] { q.throw(set.sound); q.hush(); } }
        // ---- the words of the draw, small, at the lower right
        if dp < 14.0 { let win = number(q.day); match q.podium.draw { Draw::Rolling => { let n = shown(q.podium.t(), q.podium.ticket); rows(&[(&format!("The ride goes to number  {win:02}"), QUIET), (&format!("Your ticket  {n:02}"), if q.podium.t() > ROLL && n == win { GREEN } else { PALE })]); }
            Draw::Lost => if q.podium.ticket == 0 { rows(&[("Not enough money for a ticket", RED)]) } else { rows(&[(&format!("The ride goes to number  {win:02}     Your ticket  {:02}", q.podium.ticket), PALE), ("Not this time.  One ticket in forty wins", QUIET)]) }, Draw::Won => if q.podium.t() < 14.0 { rows(&[(&format!("Number  {win:02}"), GREEN), ("The ride is yours", BRIGHT)]) }, _ => {} } }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); log(&format!("{} people, lists {} {}, shown {}, yacht {:.1} chapel {:.1} podium {:.1} {:?}, beat {} every {:.3}, night {night:.2}, he is at {:.2} {:.2} {:.2}", q.people(), q.lists[0].len(), q.lists[1].len(), q.guests.iter().filter(|g| g.life == Life::Shown).count(), d[0], d[1], dp, q.podium.draw, q.clock.beat, q.clock.every, feet[0], feet[1], feet[2])); }
        wait = if q.near[0] || q.near[1] || dp < 62.0 || !q.asks.is_empty() { 0 } else { 350 };
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

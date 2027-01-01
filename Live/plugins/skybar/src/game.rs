//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::{ear, plan::{self, *}, show::{self, dark, joaat, Clock, STYLES}};
use std::{ffi::{c_char, c_void, CString}, sync::atomic::{AtomicBool, Ordering::*}, time::{Duration, Instant}};
#[path = "../../common/room.rs"] mod room;
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn eventEmit(name: *const c_char, json: *const c_char) -> i32; fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn getGameImage(size: *mut u64) -> *const u8;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32; fn spawnVehicle(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32;    
}
#[link(name = "kernel32")] extern "system" { fn GetCurrentProcess() -> *mut c_void; fn ReadProcessMemory(p: *mut c_void, a: *const c_void, b: *mut c_void, n: usize, r: *mut usize) -> i32; }
#[path = "radio.rs"] mod radio;
#[path = "decks.rs"] mod decks;
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE; const NOW: u64 = 0x834CDF67555CB075; const ACTIVE: u64 = 0x7D37D33C55ECA06B; const PLAYING: u64 = 0x593B6EB7211B62A3;
const CAR_DELETE: u64 = 0x73B58F071DF56F62; const LET_GO: u64 = 0xBE729DC69D64058B; const DIRT: u64 = 0x116EA2F58A73CB9F; const DOORS: u64 = 0xF8A2AA2669087595; const HIS_CAR: u64 = 0x12C6863A44A5C057; const STOLEN: u64 = 0x200DA36593CD037E; const IN_THIS: u64 = 0xD86446245C11B5F8; const SIZE: u64 = 0x2FAB58182347222A; const FX_SET: u64 = 0x4F05327FC98B0C76;
const NEEDED: [u64; 30] = [PLAYER, POSITION, IN_CAR, DEAD, HOUR, MINUTE, LIGHT, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, NOW, PLAYING, TURN_OFF];
const TURN_OFF: u64 = 0xE762788D92177600; const SPEAKER: u64 = 0xB3B0050FD90F3E6D;
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_END: u64 = 0x863676D6BA6A670A;
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendarySky107 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn erase(e: &mut Id, person: bool) { if *e != Id::default() { let mut c = *e; call(if person { DELETE_PED } else { DELETE }, &[&mut c as *mut Id as u64]); } *e = Id::default(); }
fn ago(ms: u64) -> Instant { Instant::now().checked_sub(Duration::from_millis(ms)).unwrap_or_else(Instant::now) }
fn mods() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))).unwrap_or_default() }
/// A test run of mine: only then the settings may give orders (LegendaryWatch.txt begins with "on").
fn watched() -> bool { std::fs::read_to_string(mods().join("LegendaryWatch.txt")).is_ok_and(|s| s.trim_start().starts_with("on")) }
include!("faces.in");
/// A thing of the room that this plugin keeps: rings, floors, pictures, loudspeakers.
struct Piece { key: u64, at: V, far: u32, id: Id, since: Instant, shown: bool, bad: u8, put: f32 }
impl Piece {
    fn new(key: u64, at: V, far: u32) -> Piece { Piece { key, at, far, id: Id::default(), since: ago(1000), shown: true, bad: 0, put: 0.0 } }
    /// One step of its life; true when the game made something (once a turn is enough).
    fn keep(&mut self) -> bool {
        if self.key == 0 || self.bad > 4 || self.since.elapsed().as_millis() < 120 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(self.at); let mut e = Id::default(); self.since = Instant::now(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(heading([0.0, -1.0]))]); call(FAR, &[e.0, e.1, self.far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); self.id = e; self.shown = true; self.put = 0.0; true
    }
    fn show(&mut self, on: bool) { if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    /// Hangs so much higher than its place.
    fn lift(&mut self, up: f32) { if self.id != Id::default() && (self.put - up).abs() > 0.0004 { let w = world([self.at[0], self.at[1], self.at[2] + up]); call(SET_POS, &[self.id.0, self.id.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); self.put = up; } }
    fn standing(&self) -> bool { self.id != Id::default() }
}
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Going }
struct Guest { key: u64, id: Id, life: Life, since: Instant, act: u32, turn: u32, until: f32, alpha: i32, bad: u32, up: bool, held: bool, /** the DJ stands beside the desk, because he is at it himself */ beside: bool, /** so often in a row his body did nothing of what he was told, and when that was looked at last */ stiff: u8, seen: Instant, decks: decks::Decks }
const STAND: f32 = 1.045;
/// Where the DJ dances while he plays himself: at the end of the desk, turned a little to him.
const BESIDE: (V, [f32; 2]) = ([-58.75, 91.05, FLOOR], [-0.35, 0.94]);
/// Which of the game's ways at the desk goes with a style: techno, latin, hip-hop.
fn way(style: usize) -> usize { [0, 0, 0, 1, 2][style % 5] }
fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
struct Scene<'a> { visit: u32, night: bool, him: V, style: usize, drop: bool, at_desk: bool, /** he is still in the lift on his way up */ riding: bool, set: &'a Settings }
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), life: Life::None, since: ago(9000), act: 0, turn: 0, until: 0., alpha: 0, bad: 0, up: false, held: false, beside: false, stiff: 0, seen: ago(9000), decks: decks::Decks::new() } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn plays(&self, does: Does) -> bool { static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); does == Does::Decks && self.bad % 3 != 2 && *A.get_or_init(|| decks::NEEDED.iter().all(|&n| unsafe { nativeExists(n) } != 0)) }
    /// His place, moved by what the settings say.
    fn spot(&self, i: usize, s: &Settings) -> (V, [f32; 2], Does) { let (mut p, l, d) = who(i); let m = match d { Does::Pit => s.pit, Does::Stool => s.stool, Does::Bed => s.bed, Does::Edge => s.edge, Does::Rail => s.rail, Does::Decks => [s.dj[1], s.dj[0]], _ => [0.0; 2] }; p[2] += m[0]; p[0] += l[0] * m[1]; p[1] += l[1] * m[1]; (p, l, d) }
    fn begin(&mut self, i: usize, name: &str, s: &Settings) {
        let (at, look, does) = self.spot(i, s); let Id(a, b) = self.id; self.act = joaat(name); let w = world(at);
        if does.sits() { call(AT_SEAT, &[a, b, self.act as u64, xy(w), f(w[2]), f(heading(look)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } else { call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); }
    }
    /// The doors open: whoever was made during the ride begins now.
    fn landed(&mut self, i: usize, s: &Scene) { if self.id == Id::default() || !matches!(self.life, Life::Coming | Life::Shown) { return } let does = self.spot(i, s.set).2; if self.plays(does) { self.decks = decks::Decks::of(self.key == DJS[0]); } else { self.again(i, s); } }
    /// From the start: what he does is told to him anew, on a body that does nothing.
    fn again(&mut self, i: usize, s: &Scene) { let Id(a, b) = self.id; self.stiff = 0; self.seen = Instant::now(); call(NOW, &[a, b, 1, 1]); self.begin(i, act(i, self.turn, s.night), s.set); }
    fn put(&self, p: V, up: f32, look: [f32; 2]) { let w = world(p); let Id(a, b) = self.id; call(SET_POS, &[a, b, xy(w), f(w[2] + up), 1, 0, 1, f(0.)]); call(HEADING, &[a, b, f(heading(look))]); }
    /// One step; true when the game made a person.
    fn keep(&mut self, i: usize, wanted: bool, s: &Scene) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { *self = Guest { turn: self.turn + 1, bad: self.bad, ..Guest::new() }; return false }
        if self.bad > 6 { return false } let (at, look, does) = self.spot(i, s.set); let sits = does.sits(); let plays = self.plays(does); let Id(a, b) = self.id;
        match self.life {
            Life::None => { if !wanted || self.ms() < 250 || !room::room(0) { return false } let k = plan::mix(s.visit, i as u32) as usize + self.bad as usize; let mut woman = false;
                self.key = match does { Does::Barman => STAFF[(i + s.visit as usize) % 2], Does::Decks => { let n = (s.visit as usize + 1 + (k > 9_000_000_000) as usize) % 2; woman = n == 0; DJS[n] }, Does::Dance | Does::Drink | Does::Edge => CROWD[(i * 5 + s.visit as usize * 3 + self.bad as usize) % CROWD.len()], _ => TABLES[(i * 3 + s.visit as usize + self.bad as usize) % TABLES.len()] };
                if does == Does::Decks { self.decks = decks::Decks::of(woman); } call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => {
                if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false }
                if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world(at); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(look), &mut e) }; call(RELEASE, &[self.key]);
                if ok == 0 || e == Id::default() { room::refused("LegendarySky107"); self.go(Life::None); return true }
                self.id = e; let Id(a, b) = e; call(DISPLAY, &[a, b, 0]); call(ALPHA, &[a, b, 0, 0]); call(BLOCK, &[a, b, 1]); if !sits { self.put(at, STAND, look); } self.alpha = 0; self.held = false; self.beside = false; if !plays { let n = act(i, self.turn, s.night); self.begin(i, n, s.set); self.until = stay(i, self.turn); } self.go(Life::Coming); true }
            Life::Coming if plays => {
                if !self.held { if self.ms() > 900 { let z = place(self.id).map_or(1.03, |p| p[2] - at[2]); let z = if (z - 1.03).abs() < 0.2 { z } else { 1.03 }; call(FREEZE, &[a, b, 1]); self.put(at, z, look); self.held = true; } return false }
                if self.decks.keep(self.id, way(s.style)) { self.appear(s, at); } else if self.ms() > 9000 { log("the DJ's clips do not come"); self.bad += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Coming => {
                if yes(USING, &[a, b, self.act as u64]) && self.ms() > 700 { if !sits { let z = place(self.id).map_or(1.0, |p| p[2] - at[2]); self.put(at, if (z - 1.0).abs() < 0.3 { z } else { 1.0 }, look); call(FREEZE, &[a, b, 1]); } self.appear(s, at); }
                else if self.ms() > 6500 { log(&format!("guest {i} does not begin {}", act(i, self.turn, s.night))); self.bad += 1; self.turn += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Shown => {
                // Begun while he was still down in the lift, the game gives them the pose but not the movement, and it stays so (seen on film, 29 December 2026): once more, then
                if !plays && !s.riding && self.seen.elapsed().as_millis() > 450 { self.seen = Instant::now(); if yes(ACTIVE, &[a, b, 0]) { self.stiff = 0; } else { self.stiff += 1; if self.stiff > 2 { self.again(i, s); } } }
                if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 800).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); }
                if !wanted && !s.at_desk { self.go(Life::Going); return false }
                if plays {
                    // he takes over: his own screen is dark for that moment, and the DJ is beside the desk when it comes back
                    if s.at_desk != self.beside { self.beside = s.at_desk; call(NOW, &[a, b, 1, 1]); if self.beside { self.put(BESIDE.0, 1.0, BESIDE.1); self.act = joaat("stand_dance_techno_handsinair_med"); call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); } else { self.put(at, 1.03, look); self.decks = decks::Decks::of(self.key == DJS[0]); } log(if self.beside { "he is at the turntables, the DJ steps aside" } else { "the DJ is back at the desk" }); }
                    if !self.beside { self.decks.keep(self.id, way(s.style)); } return false }
                if does == Does::Dance { if s.drop && !self.up && (i + s.visit as usize) % 4 != 3 { self.up = true; self.begin(i, UP[(i + self.turn as usize) % 3], s.set); self.until = 5.0 + (i % 5) as f32 * 0.5; self.since = ago(1000); return false } if !s.drop { self.up = false; } }
                if self.ms() as f32 > self.until * 1000.0 { self.turn += 1; self.until = stay(i, self.turn); let n = act(i, self.turn, s.night); self.begin(i, n, s.set); self.since = ago(1000); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 700).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { erase(&mut self.id, true); let (t, b) = (self.turn, self.bad); *self = Guest { turn: t, bad: b, ..Guest::new() }; } false }
        }
    }
    fn appear(&mut self, s: &Scene, at: V) { let Id(a, b) = self.id; call(DISPLAY, &[a, b, 1]); self.alpha = if gap(s.him, at) < 26.0 { 0 } else { 254 }; self.go(Life::Shown); }
}

/// Sparks beside the desk in the big moments, white jets with them; the flames of the fire bowl.
const FIRE: [(&str, V, f32); 4] = [("ent_amb_fire_sparkler", [-62.85, 92.05, 31.30], 1.7), ("ent_amb_fire_sparkler", [-58.90, 92.05, 31.30], 1.7), ("ent_amb_steam_jet", [-62.85, 92.10, 31.28], 3.4), ("ent_amb_steam_jet", [-58.90, 92.10, 31.28], 3.4)];
const BOWL: V = [-63.46, 110.78, 31.596];
struct Fire { id: [i32; 4], flame: [i32; 4], big: f32, asked: Instant, able: bool }
impl Fire {
    fn new() -> Fire { Fire { id: [0; 4], flame: [0; 4], big: 0.0, asked: ago(5000), able: [FX_ASK, FX_IN, FX_USE, FX_START, FX_END, FX_SET].iter().all(|&n| unsafe { nativeExists(n) } != 0) } }
    fn off(id: &mut i32) { if *id != 0 { call(FX_END, &[*id as u32 as u64, 0]); *id = 0; } }
    fn keep(&mut self, sparks: bool, jets: bool, near: bool, flame: f32) {
        if !self.able { return } let pack = joaat("ent_core_amb") as u64; if (self.big - flame).abs() > 0.001 { for k in 0..4 { Fire::off(&mut self.flame[k]); } self.big = flame; }
        if near && !yes(FX_IN, &[pack]) { if self.asked.elapsed().as_millis() > 800 { self.asked = Instant::now(); call(FX_ASK, &[pack]); } return }
        for i in 0..4 { let on = near && if i < 2 { sparks } else { jets }; if on && self.id[i] == 0 { let w = world(FIRE[i].1); call(FX_USE, &[pack]); self.id[i] = raw(FX_START, &[joaat(FIRE[i].0) as u64, xy(w), f(w[2]), 0, 0, f(FIRE[i].2), 0, 0, 0, 0, 0]).map_or(0, |r| r[0] as i32); } if !on { Fire::off(&mut self.id[i]); } }
        for k in 0..4 { if !near || flame <= 0.0 { Fire::off(&mut self.flame[k]); continue } if self.flame[k] != 0 { continue } let a = k as f32 * 1.5708 + 0.6; let w = world([BOWL[0] + 0.10 * a.cos(), BOWL[1] + 0.10 * a.sin(), BOWL[2] - 0.03]); call(FX_USE, &[pack]);
            let id = raw(FX_START, &[joaat("ent_amb_fire_int_fireplace") as u64, xy(w), f(w[2]), 0, 0, f(flame * [0.95, 0.80, 0.90, 0.76][k]), 0, 0, 0, 0, 0]).map_or(0, |r| r[0] as u32 as i32); self.flame[k] = id; if id != 0 { for (n, v) in [("width", 0.55f32), ("embercount", 0.12)] { call(FX_SET, &[id as u32 as u64, joaat(n) as u64, f(v), 0]); } } }
    }
}
// ---- the helicopter on the casino's roof
const BIRDS: [(&str, u64); 3] = [("swift", 0x82DB2B6C2C21A79A), ("volatus", 0xD1AC77F0E14DBC67), ("supervolito", 0x1B71D2901009EB57)];
struct Copter { id: Id, now: Bird, tried: Instant, next: usize, held: bool, low: f32 }
impl Copter {
    fn new() -> Copter { Copter { id: Id::default(), now: Bird::None, tried: ago(60000), next: 0, held: false, low: 0.0 } }
    /// How far the machine's lowest point hangs under its middle.
    fn depth(key: u64) -> f32 { #[repr(C, align(16))] #[derive(Default)] struct Out([f32; 4]); let (mut lo, mut hi) = (Out::default(), Out::default()); call(SIZE, &[key, &mut lo as *mut Out as u64, &mut hi as *mut Out as u64]); log(&format!("the helicopter measures {:.2?} to {:.2?}", &lo.0[..3], &hi.0[..3])); -lo.0[2].clamp(-6.0, -0.2) }
    fn away(&mut self) { if self.id != Id::default() && yes(EXISTS, &[self.id.0, self.id.1]) { let mut c = self.id; call(CAR_DELETE, &[&mut c as *mut Id as u64]); } self.id = Id::default(); self.now = Bird::None; self.held = false; }
    fn keep(&mut self, me: Id, him: V, on: bool) {
        if !on { if self.now == Bird::Parked { self.away(); } return } let far = gap(him, PAD); if self.now == Bird::None && far > 160.0 { return }
        let at = if self.id != Id::default() && yes(EXISTS, &[self.id.0, self.id.1]) { place(self.id).map(local) } else { None }; let aboard = at.is_some() && yes(IN_THIS, &[me.0, me.1, self.id.0, self.id.1, 0, 0, 0]);
        if self.now == Bird::Parked && self.held && (aboard || at.is_some() && gap(him, PAD) < 7.5 && (him[2] - PAD[2]).abs() < 3.0) { self.held = false; call(FREEZE, &[self.id.0, self.id.1, 0]); }
        let (next, order) = bird(self.now, far, at.map(|p| gap(p, PAD) + (p[2] - PAD[2] - self.low).abs()), aboard);
        match order { Order::Nothing => { if self.now == Bird::Parked && next == Bird::Gone { log("the helicopter is on its way"); call(HIS_CAR, &[self.id.0, self.id.1, 1]); call(STOLEN, &[self.id.0, self.id.1, 0]); } if next == Bird::None { self.id = Id::default(); } self.now = next; }
            Order::Delete => { self.away(); } Order::Forget => { let mut c = self.id; call(LET_GO, &[&mut c as *mut Id as u64]); self.id = Id::default(); self.now = Bird::None; }
            Order::Make => { if self.tried.elapsed().as_millis() < 6000 { return } let (name, key) = BIRDS[self.next % BIRDS.len()]; if !yes(LOADED, &[key]) { if !yes(VALID, &[key]) { log(&format!("the game does not know {name}")); self.next += 1; self.tried = Instant::now(); return } call(REQUEST, &[key, 0]); return } self.tried = Instant::now(); self.low = Copter::depth(key); let w = world([PAD[0], PAD[1], PAD[2] + self.low + 0.02]); let mut e = Id::default(); let ok = unsafe { spawnVehicle(key, Xyz(w[0], w[1], w[2], 0.), heading([0.0, 1.0]), &mut e) }; call(RELEASE, &[key]); if ok == 0 || e == Id::default() { log("no helicopter to be had"); return }
                call(MISSION, &[e.0, e.1, 1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(heading([0.0, 1.0]))]); call(FREEZE, &[e.0, e.1, 1]); call(DIRT, &[e.0, e.1, 0]); call(DOORS, &[e.0, e.1, 1]); call(HIS_CAR, &[e.0, e.1, 1]); call(STOLEN, &[e.0, e.1, 0]); self.id = e; self.held = true; self.now = Bird::Parked; log(&format!("the {name} stands on the pad")); }
        }
    }
}
// ---- the bar
const VOICES: [V; 2] = [[-62.75, 91.75, 32.60], [-59.05, 91.75, 32.60]]; const WINDSOCK: u64 = 0xCEC8A325C0B0015F;
struct Bar { set: Vec<Piece>, sock: Piece, blown: Instant, copter: Copter, guests: Vec<Guest>, list: Vec<usize>, visit: u32, clock: Clock, style: Option<usize>, told: Option<usize>, tried: Instant, sent: f32, asks: Vec<(u8, i32, String)>, dropped: Instant, fire: Fire, gain: f32, near: bool }
impl Bar {
    fn new() -> Bar { Bar { set: VOICES.iter().map(|&at| Piece::new(SPEAKER, at, 40)).collect(), sock: Piece::new(WINDSOCK, SOCK, 420), blown: Instant::now(), copter: Copter::new(), guests: (0..PEOPLE).map(|_| Guest::new()).collect(), list: vec![], visit: 0, clock: Clock::new(), style: None, told: None, tried: ago(5000), sent: -1.0, asks: vec![], dropped: ago(60000), fire: Fire::new(), gain: 0.0, near: false } }
    fn people(&self) -> usize { self.guests.iter().filter(|g| g.id != Id::default()).count() }
    fn hush(&mut self) { for (_, id, _) in self.asks.drain(..) { if id > 0 { unsafe { hudPromptDelete(id); } } } }
    /// The lines at the lower right: 0 on A, 1 on Y. The one that was pressed.
    fn ask(&mut self, want: &[(u8, String)]) -> Option<u8> {
        let hit = self.asks.iter().find(|a| unsafe { hudPromptPressed(a.1) } != 0).map(|a| a.0);
        if !self.asks.iter().map(|a| (a.0, a.2.as_str())).eq(want.iter().map(|w| (w.0, w.1.as_str()))) { self.hush(); for (n, t) in want { let c = CString::new(t.as_str()).unwrap_or_default(); let id = unsafe { if *n == 1 { hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_Y")) } else { hudPrompt(c.as_ptr()) } }; self.asks.push((*n, id, t.clone())); } } hit
    }
    fn clear(&mut self) { self.fire.keep(false, false, false, 0.0); self.hush(); for p in &mut self.set { if p.standing() { call(TURN_OFF, &[p.id.0, p.id.1]); } } for p in &mut self.set { erase(&mut p.id, false); p.bad = 0; } for g in &mut self.guests { erase(&mut g.id, true); *g = Guest::new(); } self.told = None; self.sent = -1.0; self.gain = 0.0; }
}
static mut BAR: Option<Bar> = None;
/// What the DJ up here plays by itself: neither what the one at the pool nor what the club plays at that hour.
fn usual(h: u32) -> usize { if (10..=17).contains(&h) { 3 } else { 2 } }
/// Is he at the turntables himself? His places play the same clips.
fn at_desk(me: Id, p: V, was: bool) -> bool {
    if gap([p[0], p[1], 0.0], [DJ_AT[0], DJ_AT[1], 0.0]) > 0.55 || (p[2] - FLOOR - 1.0).abs() > 0.6 { return false } if was { return true }
    ["techno", "latin", "hiphop"].iter().any(|w| yes(PLAYING, &[me.0, me.1, joaat(&format!("ambient@scenarios@prop@djbooth@{w}@male_a@average@base")) as u64, joaat("base") as u64, 3]))
}
extern "C" fn unload() { STOP.store(true, Release); ear::stop(); unsafe { if let Some(c) = BAR.as_mut() { if c.near { room::mine(room::SUITES, 0); } c.clear(); erase(&mut c.sock.id, false); if c.copter.now == Bird::Parked { c.copter.away(); } } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().chain(&[CAR_DELETE, LET_GO, DIRT, DOORS, HIS_CAR, STOLEN, IN_THIS, SIZE]).copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let sings = radio::NEEDED.iter().all(|&n| unsafe { nativeExists(n) } != 0); let file = mods().join("LegendarySky107.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.todo.clone(); let mut seen = watched();
    unsafe { BAR = Some(Bar::new()); } let q = unsafe { BAR.as_mut().unwrap() }; ear::start(); log(&format!("ready: {PEOPLE} places, music {sings}"));
    let (mut last, mut looked, mut told, mut clock, mut turn, mut wait, mut mine) = (Instant::now(), Instant::now(), Instant::now(), 0.0f32, 0usize, 400u32, false); let mut riding = false;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); if q.near { room::mine(room::SUITES, q.people()); } seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { if s.speaker != set.speaker { q.told = None; } set = s; log("settings read"); } }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue };
        // on his way up in the lift: the bar fills while he rides
        let ride = crate::bound::bound(); let landed = riding && ride.is_none(); riding = ride.is_some(); let body = ride.map_or(body, local); let feet = [body[0], body[1], body[2] - 1.03];
        // the pad on the other roof: the windsock and the machine
        let pad = gap(feet, PAD); if set.on { if pad < 420.0 { if q.sock.keep() {} if q.sock.standing() && q.blown.elapsed().as_millis() > 40 && pad < 160.0 { q.blown = Instant::now(); let a = wind(clock).to_radians(); let Id(a0, b0) = q.sock.id; call(HEADING, &[a0, b0, f(heading([a.sin(), a.cos()]))]); } } else if pad > 460.0 && q.sock.standing() { erase(&mut q.sock.id, false); } q.copter.keep(me, feet, set.copter); }
        if set.on && pad < 170.0 && set.lamps > 0.0 { let (h, m) = (raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24), raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60)); let p0 = set.lamps * set.power * dark(h, m); if p0 > 0.0 { for l in &PAD_LAMPS { let w = world(l.0); call(LIGHT, &[xy(w), f(w[2]), l.1[0] as u64, l.1[1] as u64, l.1[2] as u64, f(l.2), f(l.3 * p0)]); } } }
        let d = off(feet); let is_in = inside(feet);
        if !set.on || d > 60.0 { if q.near || q.people() > 0 || q.set.iter().any(|p| p.standing()) { q.clear(); q.visit += 1; q.style = None; q.near = false; room::mine(room::SUITES, 0); log("put away"); } ear::WANTED.store(false, Release); wait = if pad < 170.0 { 0 } else { 400 }; continue } wait = 0;
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let night = dark(hour, minute); let st = q.style.unwrap_or(usual(hour));
        let mut made = false; for i in 0..q.set.len() { if made { break } made |= q.set[i].keep(); q.set[i].show(false); }
        let ears = set.listen && set.music > 0.0 && (is_in || set.say); ear::STYLE.store(st, Release); ear::WANTED.store(ears, Release); q.clock.step(dt, if ears { ear::pulse() } else { None });
        // music: two loudspeakers beside the desk
        let loud = if is_in { 1.0 } else { 0.0 }; q.gain += (loud - q.gain).clamp(-dt / 0.9, dt / 0.9); let v = q.gain * set.music; let both = q.set.iter().all(|p| p.standing()); if !both { q.told = None; }
        if sings && both { if q.told != Some(st) && v > 0.01 && q.tried.elapsed().as_millis() > 900 { q.tried = Instant::now(); let mut ok = true; for p in &q.set { ok &= radio::tune(p.id, [STYLES[st].1, STYLES[st].2]) && radio::play(p.id, set.speaker, v); } if ok { log(&format!("the DJ plays {}", STYLES[st].0)); q.told = Some(st); q.sent = v; } } else if q.told.is_some() && ((v - q.sent).abs() > 0.012 || (v <= 0.0) != (q.sent <= 0.0)) { q.sent = v; for p in &q.set { radio::volume(p.id, v); } } }
        // the people
        room::far(d); let crowd = if night > 0.5 { set.night } else { set.day }; if !q.near { q.near = true; q.list = list(q.visit, crowd); } else if turn % 240 == 0 { q.list = list(q.visit, crowd); }
        mine = at_desk(me, body, mine);
        { let s = Scene { visit: q.visit, night: night > 0.5, him: feet, style: st, drop: drop(q.clock.beat), at_desk: false, riding, set: &set };
          if landed { for i in 0..PEOPLE { q.guests[i].landed(i, &s); } } let n = q.list.len(); for k in 0..n { if made { break } let i = q.list[k]; made |= q.guests[i].keep(i, true, &Scene { at_desk: i == DJ && mine, ..s }); } for i in 0..PEOPLE { if q.guests[i].life != Life::None && !q.list.contains(&i) { q.guests[i].keep(i, false, &Scene { ..s }); } } }
        q.fire.keep(is_in && night > 0.3 && drop(q.clock.beat), is_in && jets(q.clock.beat), true, set.flame);
        if set.lamps > 0.0 { let kick = q.clock.kick(); let p0 = set.lamps * (set.power * night + set.power_day * (1.0 - night)); if p0 > 0.0 { for i in 0..LAMPS.len() + MOVERS { let l = light(i, q.clock.beat, clock, kick); let w = world(l.at); call(LIGHT, &[xy(w), f(w[2]), l.rgb[0] as u64, l.rgb[1] as u64, l.rgb[2] as u64, f(l.reach), f(l.power * p0)]); } for (n, l) in DESK_LAMPS.iter().enumerate() { let w = world(l.0); let k = if n == 0 { 1.0 } else { 0.55 + 0.75 * kick }; call(LIGHT, &[xy(w), f(w[2]), l.1[0] as u64, l.1[1] as u64, l.1[2] as u64, f(l.2), f(l.3 * k * p0)]); } } }
        // he asks the DJ for another style, in front of the desk or at the desk itself
        let foot = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !yes(DEAD, &[me.0, me.1]); let front = (feet[0] - DESK[0]).abs() < 1.4 && (92.2..=93.9).contains(&feet[1]); let want = foot && is_in && front && !mine && sings && set.music > 0.0 && unsafe { gameInView() } != 0;
        let next = STYLES[(st + 1) % STYLES.len()].0; let asks: Vec<(u8, String)> = if mine && sings && set.music > 0.0 { let mut l = vec![(1, format!("Next: {next}"))]; if q.dropped.elapsed().as_secs() > 9 { l.insert(0, (0, "Drop the beat".into())); } l } else if want { vec![(0, format!("Ask the DJ for {next}"))] } else { vec![] };
        let hit = q.ask(&asks); let hit = if seen && set.todo != done { done = set.todo.clone(); match done.split_whitespace().next() { Some("drop") => Some(9), Some("next") => Some(8), _ => hit } } else { hit };
        match hit { Some(0) if mine => { q.dropped = Instant::now(); q.clock.beat = (q.clock.beat / 64 + 1) * 64; q.clock.since = 0.0; } Some(9) => { q.clock.beat = (q.clock.beat / 64 + 1) * 64; q.clock.since = 0.0; } Some(_) => { q.style = Some((st + 1) % STYLES.len()); q.told = None; q.tried = ago(5000); q.hush(); } None => {} }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); log(&format!("{} people of {}, {} shown, beat {} every {:.3} s, hears {}, night {night:.2}, copter {:?}, he is at {:.2} {:.2} {:.2}", q.people(), q.list.len(), q.guests.iter().filter(|g| g.life == Life::Shown).count(), q.clock.beat, q.clock.every, ear::HEARS.load(Acquire), q.copter.now, feet[0], feet[1], feet[2])); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

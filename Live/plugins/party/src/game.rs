//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h.
use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
use crate::{ear, show::{self, *}};
use std::{ffi::{c_char, c_void, CString}, path::PathBuf, sync::atomic::{AtomicBool, Ordering::*}, time::Instant};
#[path = "../../common/room.rs"] mod room;
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn getGameImage(size: *mut u64) -> *const u8;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;   
}
#[link(name = "kernel32")] extern "system" { fn GetCurrentProcess() -> *mut c_void; fn ReadProcessMemory(p: *mut c_void, a: *const c_void, b: *mut c_void, n: usize, r: *mut usize) -> i32; }
#[path = "radio.rs"] mod radio; #[path = "house.rs"] mod house;
#[path = "decks.rs"] mod decks;
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const ROT: u64 = 0x0121BBE16337CEB2; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const SCENARIO: u64 = 0xEDD6EAB0ADB4ABC9; const USING: u64 = 0xA837DD93CB2953EE; const NEAREST: u64 = 0xC094893CA71D1F0D; const ANY: u64 = 0x7F07AEBCA854B5CF; const HIDE: u64 = 0x65554E822EC9F6F5;
const NEEDED: [u64; 28] = [PLAYER, POSITION, IN_CAR, DEAD, HOUR, MINUTE, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, SET_POS, HEADING, ROT, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, SCENARIO, USING, NEAREST, HIDE];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryParty82 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn erase(e: &mut Id, person: bool) { if *e != Id::default() { let mut c = *e; call(if person { DELETE_PED } else { DELETE }, &[&mut c as *mut Id as u64]); } *e = Id::default(); }
const OWN: &[(&str, u64)] = include!("../keys.in");
fn own(n: &str) -> u64 { OWN.iter().find(|k| k.0.strip_prefix("82_") == Some(n)).map_or_else(|| { log(&format!("no model is called {n}")); 0 }, |k| k.1) }
/// A thing of the stage. `turn`: the way its front looks, degrees left of the crowd's direction; `tilt`: nose down.
struct Piece { key: u64, at: V, turn: f32, tilt: f32, solid: bool, far: u32, id: Id, since: Instant, shown: bool, bad: u8 }
const DESK: u64 = 0x32908EF15D022ED9;
fn pieces() -> Vec<Piece> {
    let p = |key: u64, at: V, turn: f32, tilt: f32, solid: bool, far: u32| Piece { key, at, turn, tilt, solid, far, id: Id::default(), since: Instant::now(), shown: true, bad: 0 };
    let mut v = vec![p(own("stage"), [0.; 3], 0., 0., false, 420), p(own("rig"), [0.; 3], 0., 0., false, 420)];
    for k in ["wall", "wday"] { for i in 1..=16 { v.push(p(own(&format!("{k}_{i:02}")), [0.; 3], 0., 0., false, 420)); } } for i in 1..=4 { v.push(p(own(&format!("floor_{i}")), [0.; 3], 0., 0., false, 200)); }
    v.extend(include!("things.in")); let (at, turn) = home(); for i in 1..=WAVES { v.push(p(own(&format!("wing_{i:02}")), at, turn, 0., false, 1400)); } v
}
const WALL: usize = 2; const FLOOR: usize = 34; const THINGS: usize = 38; const WING: usize = 50; const WAVES: usize = 16;
impl Piece {
    /// One step of its life; true when the game made something (once a turn is enough).
    fn keep(&mut self) -> bool {
        if self.key == 0 || self.bad > 4 || self.since.elapsed().as_millis() < 120 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(site(self.at)); let mut e = Id::default(); self.since = Instant::now();
        if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        let a = yaw(self.turn); if !self.solid { call(TOUCH, &[e.0, e.1, 0, 0, 0]); } call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]);
        if self.tilt != 0.0 { call(ROT, &[e.0, e.1, f(self.tilt.to_radians()), f(a), 2, 1]); } else { call(HEADING, &[e.0, e.1, f(a)]); }
        call(FAR, &[e.0, e.1, self.far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); self.id = e; self.shown = true; true
    }
    fn show(&mut self, on: bool) { if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn standing(&self) -> bool { self.id != Id::default() }
}
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Standing, Dancing, Shown, Going }
struct Guest { key: u64, id: Id, life: Life, since: Instant, act: u32, turn: u32, until: f32, alpha: i32, held: bool, bad: u32, up: bool, decks: decks::Decks }
/// Ravers, bathers and party people of the game.
const PEOPLE: [u64; 14] = [0xB197486AB760EB5D, 0x2EBA96A1A9CA9C32, 0x6711F5ABD530E273, 0xAC4BAF73C30F4990, 0xB197486AB760EB5D, 0xE81F045CEE8719B0, 0x2EBA96A1A9CA9C32, 0xAD10AAE9DA5F8EBE, 0x713815A915DB4A0A, 0x2EBA96A1A9CA9C32, 0x21B70666A2511C22, 0xA6FFE863FF226DFF, 0xB197486AB760EB5D, 0xE431F192B66BE61B];
const DJS: [u64; 3] = include!("djs.in");
const STAND: f32 = 1.045;
/// Which of the game's ways at the desk goes with a style: techno, latin, hip-hop.
fn way(style: usize) -> usize { [0, 0, 0, 1, 2][style % 5] }
fn decks_able() -> bool { static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *A.get_or_init(|| decks::NEEDED.iter().all(|&n| unsafe { nativeExists(n) } != 0)) }
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), life: Life::None, since: Instant::now(), act: 0, turn: 0, until: 0., alpha: 0, held: false, bad: 0, up: false, decks: decks::Decks::new() } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn dance(&mut self, act: u32) { let Id(a, b) = self.id; self.act = act; call(SCENARIO, &[a, b, act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); }
    /// One step; true when the game made a person.
    fn keep(&mut self, i: usize, wanted: bool, visit: u32, night: bool, him: V, style: usize, drop: bool, shift: [f32; 2]) -> bool {
        let dj = i == GUESTS; let plays = dj && self.bad % 3 != 2 && decks_able(); let (at, look) = if dj { (DJ_AT, 0.0) } else { let (p, l) = spot(i); (p, 180.0 + l) };
        if self.id != Id::default() && !ours(self.id, self.key) { *self = Guest { turn: self.turn + 1, bad: self.bad, ..Guest::new() }; return false }
        match self.life {
            Life::None => { if !wanted || self.ms() < 400 + 260 * i as u128 % 1900 || !room::room(0) { return false } self.key = if dj { DJS[(visit as usize + self.bad as usize) % DJS.len()] } else { PEOPLE[(i * 5 + visit as usize * 3 + self.bad as usize) % PEOPLE.len()] }; call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => {
                if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false }
                if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world(site(at)); let mut e = Id::default(); let y = yaw(look); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), y, &mut e) }; call(RELEASE, &[self.key]);
                if ok == 0 || e == Id::default() { room::refused("LegendaryParty82"); self.go(Life::None); return true }
                self.id = e; let Id(a, b) = e; call(DISPLAY, &[a, b, 0]); call(ALPHA, &[a, b, 0, 0]); call(BLOCK, &[a, b, 1]); call(SET_POS, &[a, b, xy(w), f(w[2] + STAND), 0, 0, 1, f(0.)]); call(HEADING, &[a, b, f(y)]); call(FREEZE, &[a, b, 1]); self.alpha = 0; self.held = true; self.go(Life::Standing); true
            }
            Life::Standing => { if self.ms() < 350 { return false } let Id(a, b) = self.id; call(FREEZE, &[a, b, 0]); self.held = false; if plays { self.go(Life::Dancing); return false }
                let s = if dj { joaat("stand_dance_techno_low") } else { steps(i, self.turn + visit, night) }; self.dance(s);
                self.until = stay(i, self.turn); self.go(Life::Dancing); false }
            Life::Dancing => { let Id(a, b) = self.id;
                // the DJ: as soon as he stands on the boards he is held at his desk, and the game's own clips move him
                if plays { let w = world(site([at[0], at[1] + shift[0], at[2]])); if !self.held { if self.ms() > 900 { let z = place(self.id).map_or(w[2] + 1.03, |p| p[2]); let z = if (z - w[2] - 1.03).abs() < 0.2 { z } else { w[2] + 1.03 }; call(FREEZE, &[a, b, 1]); call(TOUCH, &[a, b, 0, 0, 0]); call(SET_POS, &[a, b, xy(w), f(z + shift[1]), 0, 0, 1, f(0.)]); call(HEADING, &[a, b, f(yaw(look))]); self.held = true; } return false }
                    if self.decks.keep(self.id, way(style)) { call(DISPLAY, &[a, b, 1]); self.alpha = if gap(him, w) < 13.0 { 0 } else { 1 }; self.go(Life::Shown); } else if self.ms() > 9000 { log("the DJ's clips do not come"); self.bad += 1; erase(&mut self.id, true); self.go(Life::None); } return false }
                let up = if self.act == 0 { yes(ANY, &[a, b, 0]) } else { yes(USING, &[a, b, self.act as u64]) }; let w = world(site(at)); let off = place(self.id).map_or(9.0, |p| gap(p, w).max((p[2] - w[2] - 1.0).abs()));
                if self.ms() > 900 && up && (off < 0.5 || dj && off < 1.3) { if !dj { call(SET_POS, &[a, b, xy(w), f(place(self.id).map_or(w[2] + 1.0, |p| p[2])), 1, 0, 1, f(0.)]); call(HEADING, &[a, b, f(yaw(look))]); } call(FREEZE, &[a, b, 1]); self.held = true; call(DISPLAY, &[a, b, 1]); let near = gap(him, w) < 13.0; self.alpha = if near { 0 } else { 1 }; self.go(Life::Shown); }
                else if self.ms() > 7000 { log(&format!("guest {i} does not dance: activity {:08X} {up} {off:.2} m off", self.act)); self.bad += 1; self.turn += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Shown => { let Id(a, b) = self.id; if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 900).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); return false }
                if !wanted { self.go(Life::Going); return false }
                // the big moment: most of them throw their hands up, then dance on
                if !dj && drop && !self.up && (i + visit as usize) % 4 != 3 { self.up = true; self.dance(joaat(["stand_dance_techno_handsinair_max", "stand_cheer", "stand_dance_techno_max"][(i + self.turn as usize) % 3])); self.until = 7.0 + (i % 5) as f32 * 0.6; self.since = Instant::now() - std::time::Duration::from_millis(1000); return false }
                if !drop { self.up = false; }
                if plays { self.decks.keep(self.id, way(style)); }
                if !dj && self.ms() as f32 > self.until * 1000.0 { self.turn += 1; self.until = stay(i, self.turn); self.dance(steps(i, self.turn + visit, night)); self.since = Instant::now() - std::time::Duration::from_millis(1000); } false }
            Life::Going => { let Id(a, b) = self.id; let k = 255 - (self.ms() as i32 * 255 / 900).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { erase(&mut self.id, true); self.go(Life::None); } false }
        }
    }
}
const DESK_AT: V = [0.0, 0.46, BOARDS]; const DJ_AT: V = [0.0, -0.34, BOARDS]; const VOICE: [usize; 2] = [THINGS, THINGS + 1];
fn mods() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))).unwrap_or_default() }
static mut PARTY: Option<Party> = None;
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_END: u64 = 0x863676D6BA6A670A;
/// Fountains of sparks and white jets at the edge of the boards: (which, place, size).
const FIRE: [(&str, V, f32); 6] = [("ent_amb_fire_sparkler", [-2.32, 2.40, 0.95], 3.0), ("ent_amb_fire_sparkler", [2.32, 2.40, 0.95], 3.0), ("ent_amb_steam_jet", [-1.90, 2.36, 0.94], 6.0), ("ent_amb_steam_jet", [1.90, 2.36, 0.94], 6.0), ("ent_amb_steam_vent", [-1.90, 2.30, 0.92], 3.0), ("ent_amb_steam_vent", [1.90, 2.30, 0.92], 3.0)];
struct Fire { id: [i32; 6], asked: Instant, able: bool }
impl Fire {
    fn new() -> Fire { Fire { id: [0; 6], asked: Instant::now(), able: [FX_ASK, FX_IN, FX_USE, FX_START, FX_END].iter().all(|&n| unsafe { nativeExists(n) } != 0) } }
    fn put(&mut self, i: usize, on: bool, pack: u64) {
        if on && self.id[i] == 0 { let w = world(site(FIRE[i].1)); call(FX_USE, &[pack]); let r = raw(FX_START, &[joaat(FIRE[i].0) as u64, xy(w), f(w[2]), 0, 0, f(FIRE[i].2), 0, 0, 0, 0, 0]); self.id[i] = r.map_or(0, |r| r[0] as i32); }
        if !on && self.id[i] != 0 { call(FX_END, &[self.id[i] as u32 as u64, 0]); self.id[i] = 0; }
    }
    fn keep(&mut self, sparks: bool, jets: bool, near: bool) {
        if !self.able { return } let pack = joaat("ent_core_amb") as u64;
        if near && !yes(FX_IN, &[pack]) { if self.asked.elapsed().as_millis() > 800 { self.asked = Instant::now(); call(FX_ASK, &[pack]); } return }
        for i in 0..6 { self.put(i, if i < 2 { sparks } else { jets }, pack); }
    }
}
struct Party { set: Vec<Piece>, guests: Vec<Guest>, visit: u32, clock: Clock, style: Option<usize>, told: Option<(usize, bool)>, tuned: Instant, prompt: i32, hidden: bool, played: bool, fire: Fire, /** since when he is here */ came: Option<Instant> }
impl Party {
    fn new() -> Party { Party { set: pieces(), guests: (0..=GUESTS).map(|_| Guest::new()).collect(), visit: 0, clock: Clock::new(), style: None, told: None, tuned: Instant::now(), prompt: 0, hidden: false, played: false, fire: Fire::new(), came: None } }
    fn clear(&mut self) { self.fire.keep(false, false, false); for p in &mut self.set { erase(&mut p.id, false); p.bad = 0; } for g in &mut self.guests { erase(&mut g.id, true); *g = Guest::new(); } if self.prompt > 0 { unsafe { hudPromptDelete(self.prompt); } self.prompt = 0; } self.told = None; self.hidden = false; self.came = None; }
    fn people(&self) -> usize { self.guests.iter().filter(|g| g.id != Id::default()).count() }
}
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::PARTY, 0); ear::stop(); house::clear(); unsafe { if let Some(p) = PARTY.as_mut() { p.clear(); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let lamps = unsafe { nativeExists(LIGHT) } != 0; let sings = radio::NEEDED.iter().all(|&n| unsafe { nativeExists(n) } != 0); let file = mods().join("LegendaryParty82.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default());
    unsafe { PARTY = Some(Party::new()); } let q = unsafe { PARTY.as_mut().unwrap() }; ear::start(); log(&format!("ready: {} pieces, music {sings}", q.set.len()));
    let (mut last, mut looked, mut clock, mut turn, mut told, mut wait) = (Instant::now(), Instant::now(), 0.0f32, 0usize, Instant::now(), 250u32); let (mut spent, mut most_ms, mut turns) = (0.0f64, 0.0f64, 0u32);
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1500 { looked = Instant::now(); room::mine(room::PARTY, q.people()); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { if s.speaker != set.speaker || s.music != set.music { q.told = None; } set = s; log("settings read"); } }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), w))); let Some((me, at)) = him else { wait = 250; continue }; let clock_hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); house::NOW.store(q.style.unwrap_or(show::style(clock_hour)), Release); house::LOUD.store(set.house.to_bits(), Release); house::KIND.store(set.speaker, Release); house::SAY.store(set.say, Release); house::ALLOWED.store(set.on && sings, Release); let here = world(site([GLASS[0], GLASS[1], 0.0])); let hall = walled(local(at)); let rests = clubbing(local(at)); let far = if hall { 9999.0 } else { gap(at, here) };
        if !set.on || far > 430.0 || (at[0] == 0.0 && at[1] == 0.0) { if q.set.iter().any(|p| p.standing()) || q.people() > 0 { q.clear(); q.visit += 1; log("put away"); } ear::WANTED.store(false, Release); wait = 300; continue }
        if far > 360.0 && !q.set[0].standing() { wait = 300; continue } wait = 0;
        // the lounger, the parasol and the map's own things on that spot
        if !q.hidden { q.hidden = true; let w = world([-9.23, 51.54, DECK]); call(HIDE, &[xy(w), f(w[2]), f(3.0), 0xC2BE06C6D584A9DA, 1]); let w = world([-10.0, 52.2, DECK]); call(HIDE, &[xy(w), f(w[2]), f(2.6), 0x13DBAA34BC5F8E55, 1]); }
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let night = dark(hour, minute);
        // the pieces, one after the other
        for k in 0..q.set.len() { let i = (turn + k) % q.set.len(); if q.set[i].keep() { break } }
        // the beat
        let ears = set.listen && set.music > 0.0 && !rests && (far < 95.0 || set.say); ear::WANTED.store(ears, Release); q.clock.step(dt, if ears { ear::pulse() } else { None });
        let (w, t) = (if set.hold >= 0 { set.hold as usize % 16 } else { picture(q.clock.half()) }, tiles(q.clock.beat)); let w16 = if show::sunny(hour, minute) { w + 16 } else { w }; for i in 0..32 { q.set[WALL + i].show(i == w16); } for i in 0..4 { q.set[FLOOR + i].show(i == t); }
        // the hotel wing's balconies: a wave of light runs along them after dark, two metres on every half beat
        let g = q.clock.half() as usize % WAVES; for i in 0..WAVES { q.set[WING + i].show(night > 0.35 && i == g); }
        // music: the two loudspeakers
        let st = q.style.unwrap_or(show::style(hour)); ear::STYLE.store(st, Release); let both = VOICE.iter().all(|&i| q.set[i].standing()); if !both { q.told = None; }
        if sings && set.music > 0.0 && !rests && both && q.told != Some((st, true)) && q.tuned.elapsed().as_millis() > 900 { q.tuned = Instant::now(); let mut ok = true; for &i in &VOICE { let e = q.set[i].id; let a = radio::tune(e, [STYLES[st].1, STYLES[st].2]); let b = radio::play(e, set.speaker, set.music); ok &= a && b; } if ok || !q.played { log(&format!("the DJ plays {}: {ok}", STYLES[st].0)); } q.played = true; if ok { q.told = Some((st, true)); } else { q.tuned = Instant::now() + std::time::Duration::from_secs(0); q.told = Some((st, true)); } }
        if sings && (set.music <= 0.0 || rests) && both && q.told != Some((st, false)) { for &i in &VOICE { radio::volume(q.set[i].id, 0.0); } q.told = Some((st, false)); }
        // the people
        // (whoever comes into the lobby sees the people of the lobby first: the game makes them one after the other)
        room::far(far - 22.0); let since = q.came.get_or_insert_with(Instant::now).elapsed().as_secs(); let first = since < 25 && indoors(local(at));
        let most = if night > 0.5 { set.night } else { set.day }; // (in the passage to the casino and on its floor nobody sees the pool: its dancers make room for the people of the tables, who are then there before he is)
        let l = local(at); let walled = (l[0] > 45.6 || l[0] > 16.0 && l[1] < 17.5) && l[1] < 26.6 && (6.4..14.8).contains(&l[2]);
        let close = far < 125.0 && !rests && !walled; let stay = far < 160.0 && !rests && !walled; let n = q.guests.len();
        for k in 0..n { let i = (turn + k) % n; let there = q.guests[i].life != Life::None; let wanted = (there || !first) && q.set[0].standing() && q.set[1].standing() && (close || stay && there) && (i == GUESTS && q.set[THINGS + 2].standing() || i < most); if q.guests[i].keep(i, wanted, q.visit, night > 0.5, at, st, drop(q.clock.beat), set.dj) { break } }
        // sparks and jets
        let show = q.set[0].standing() && far < 140.0 && !rests; q.fire.keep(show && drop(q.clock.beat), show && jets(q.clock.beat), show);
        // lamps
        if lamps && !rests && night > 0.02 && set.lamps > 0.0 && far < 150.0 && q.set[1].standing() { let kick = q.clock.kick(); for i in 0..LAMPS { let l = lamp(i, q.clock.beat, clock, kick); let p = world(site(l.at)); call(LIGHT, &[xy(p), f(p[2]), l.rgb[0] as u64, l.rgb[1] as u64, l.rgb[2] as u64, f(l.reach), f(l.power * night * set.lamps * set.power)]); } }
        // he asks the DJ for another style
        let foot = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !yes(DEAD, &[me.0, me.1]); let ask = world(site([0.0, 3.25, 0.0])); let want = foot && set.music > 0.0 && sings && gap(at, ask) < 1.9 && (at[2] - DECK - 1.0).abs() < 1.2 && unsafe { gameInView() } != 0;
        if q.prompt > 0 && unsafe { hudPromptPressed(q.prompt) } != 0 { q.style = Some((st + 1) % STYLES.len()); q.told = None; q.tuned = Instant::now() - std::time::Duration::from_secs(2); unsafe { hudPromptDelete(q.prompt); } q.prompt = 0; }
        if want && q.prompt <= 0 { let s = q.style.unwrap_or(show::style(hour)); if let Ok(c) = CString::new(format!("Ask the DJ for {}", STYLES[(s + 1) % STYLES.len()].0)) { q.prompt = unsafe { hudPrompt(c.as_ptr()) }; } } else if !want && q.prompt > 0 { unsafe { hudPromptDelete(q.prompt); } q.prompt = 0; }
        if q.style.is_some() && far > 200.0 { q.style = None; }
        let ms = last.elapsed().as_secs_f64() * 1000.0; spent += ms; most_ms = most_ms.max(ms); turns += 1;
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); log(&format!("{} of {} pieces, {} people, {} dancing, beat {} every {:.3} s, hears {} {:.3?} level {:.4}, wall {w}, he is {far:.0} m away, a turn {:.3} ms, most {:.2}", q.set.iter().filter(|p| p.standing()).count(), q.set.len(), q.people(), q.guests.iter().filter(|g| g.life == Life::Shown).count(), q.clock.beat, q.clock.every, ear::HEARS.load(Acquire), ear::pulse(), f32::from_bits(ear::LEVEL.load(Relaxed)), spent / turns.max(1) as f64, most_ms)); spent = 0.0; most_ms = 0.0; turns = 0; }
    }
}

#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); scriptRegister(module, house::entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::floor::{self, *};
use std::{ffi::{c_char, c_void, CString}, sync::atomic::{AtomicBool, Ordering::*}, time::Instant};
#[path = "../../common/room.rs"] mod room;
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn getGameImage(size: *mut u64) -> *const u8; fn audioPlay(path: *const u16, volume: f32, again: i32) -> i32;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;    
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn drawText(text: *const c_char, x: f32, y: f32, size: f32, rgba: u32, align: i32);
}
#[link(name = "kernel32")] extern "system" { fn GetCurrentProcess() -> *mut c_void; fn ReadProcessMemory(p: *mut c_void, a: *const c_void, b: *mut c_void, n: usize, r: *mut usize) -> i32; }
#[path = "radio.rs"] mod radio;
#[path = "decks.rs"] mod decks;
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE; const PUT_PED: u64 = 0xF9F5FD94F97BC258; const CLOCK_ADD: u64 = 0x88FE2CC95483DAE3; const HEALTH_MOST: u64 = 0x92E8F3C3EA28A89F; const HEALTH: u64 = 0x742054EA53D89812; const ANY: u64 = 0x7F07AEBCA854B5CF; const NOW: u64 = 0x834CDF67555CB075;
const NEEDED: [u64; 27] = [PLAYER, POSITION, IN_CAR, DEAD, HOUR, MINUTE, LIGHT, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, USING, PUT_PED];
const TURN_OFF: u64 = 0xE762788D92177600; const SPEAKER: u64 = 0xB3B0050FD90F3E6D; const SPEAKER_KIND: u32 = 0xAB09F043;
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendarySuites85 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn joaat(s: &str) -> u32 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) }
fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn erase(e: &mut Id, person: bool) { if *e != Id::default() { let mut c = *e; call(if person { DELETE_PED } else { DELETE }, &[&mut c as *mut Id as u64]); } *e = Id::default(); }
const OWN: &[(&str, u64)] = include!("../keys.in");
fn own(n: &str) -> u64 { OWN.iter().find(|k| k.0 == n).map_or(0, |k| k.1) }
fn mods() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))).unwrap_or_default() }
/// One of the house's sounds; without the file it stays quiet.
fn sound(name: &str, volume: f32) { use std::os::windows::ffi::OsStrExt; let p = mods().join("Standing41D").join("sounds").join("home").join(name); let w: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect(); unsafe { audioPlay(w.as_ptr(), volume, 0); } }
/// A test followed through the window's picture while another program lies over it (LegendaryWatch.txt begins with "on").
fn watched() -> bool { std::fs::read_to_string(mods().join("LegendaryWatch.txt")).is_ok_and(|s| s.trim_start().starts_with("on")) }
/// A thing of the floor that this plugin keeps: the doors, the four floors that dance, the loudspeakers.
struct Piece { key: u64, at: V, look: f32, far: u32, id: Id, since: Instant, shown: bool, bad: u8 }
impl Piece {
    fn new(key: u64, at: V, look: f32) -> Piece { Piece { key, at, look, far: 70, id: Id::default(), since: Instant::now() - std::time::Duration::from_secs(1), shown: true, bad: 0 } }
    /// One step of its life; true when the game made something (once a turn is enough).
    fn keep(&mut self) -> bool {
        if self.key == 0 || self.bad > 4 || self.since.elapsed().as_millis() < 120 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(self.at); let mut e = Id::default(); self.since = Instant::now(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(self.look)]); call(FAR, &[e.0, e.1, self.far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); self.id = e; self.shown = true; true
    }
    fn show(&mut self, on: bool) { if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn turn(&mut self, look: f32) { if self.id != Id::default() && self.look != look { call(HEADING, &[self.id.0, self.id.1, f(look)]); } self.look = look; }
    fn standing(&self) -> bool { self.id != Id::default() }
}
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Here }
struct Guest { key: u64, id: Id, life: Life, since: Instant, act: u32, turn: u32, until: f32, bad: u32, held: bool, decks: decks::Decks }
/// Party people and evening dress, turn about.
const PEOPLE: [u64; 13] = [0xB197486AB760EB5D, 0x7059B405E39238C3, 0x2EBA96A1A9CA9C32, 0x2F494440329FBCE4, 0xE81F045CEE8719B0, 0x14025792E77E3CF0, 0xAD10AAE9DA5F8EBE, 0xF383E91505DB5484, 0xA6FFE863FF226DFF, 0x37E46824DE0001A9, 0xE431F192B66BE61B, 0x9E64B8BEF9416991, 0x2EBA96A1A9CA9C32];
const DJS: [u64; 3] = include!("djs.in");
/// The house's people in vest and white shirt, and a guest in evening dress.
/// The mirror ball of the game: it hangs over the floor of 602 and turns, faster at the party.
const BALL: u64 = 0xBB5247785075F925;
const CREW_KEYS: [u64; 4] = [0xF1A4A15A3C5F920C, 0xAC97ADEDD3E53F90, 0x7059B405E39238C3, 0x14025792E77E3CF0];
const STAND: f32 = 1.045;
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), life: Life::None, since: Instant::now(), act: 0, turn: 0, until: 0., bad: 0, held: false, decks: decks::Decks::new() } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn begin(&mut self, i: usize) { if self.plays(i) { return }
        let (at, look, does) = guest(i); let Id(a, b) = self.id; self.act = joaat(act(i, self.turn)); let w = world(at);
        if does == Does::Sit { call(AT_SEAT, &[a, b, self.act as u64, xy(w), f(w[2]), f(heading(look)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } else { call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); }
        self.until = stay(i, self.turn);
    }
    /// The DJ is moved by the game's own clips of a DJ (decks.rs); after two mishaps he only dances.
    fn plays(&self, i: usize) -> bool { static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); guest(i).2 == Does::Decks && self.bad % 3 != 2 && *A.get_or_init(|| decks::NEEDED.iter().all(|&n| unsafe { nativeExists(n) } != 0)) }
    /// One step; true when the game made a person.
    fn keep(&mut self, i: usize, visit: u32, shift: [f32; 2]) -> bool {
        let (at, look, does) = guest(i); if self.id != Id::default() && !ours(self.id, self.key) { *self = Guest { turn: self.turn + 1, bad: self.bad + 1, ..Guest::new() }; return false }
        if self.bad > 4 { return false }
        match self.life {
            Life::None => { if self.since.elapsed().as_millis() < 60 * i as u128 || !room::room(0) { return false } self.key = if does == Does::Crew { CREW_KEYS[if i == 16 { 2 + (visit as usize + self.bad as usize) % 2 } else { (i + self.bad as usize) % 2 }] } else if does == Does::Decks { DJS[(visit as usize + self.bad as usize) % DJS.len()] } else { PEOPLE[(i * 5 + visit as usize * 3 + self.bad as usize * 2) % PEOPLE.len()] }; call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => {
                if !yes(LOADED, &[self.key]) { if self.since.elapsed().as_millis() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world(at); let mut e = Id::default(); let y = heading(look); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), y, &mut e) }; call(RELEASE, &[self.key]);
                if ok == 0 || e == Id::default() { room::refused("LegendarySuites85"); self.go(Life::None); return true }
                self.id = e; let Id(a, b) = e; call(BLOCK, &[a, b, 1]); if does != Does::Sit { call(SET_POS, &[a, b, xy(w), f(w[2] + STAND), 0, 0, 1, f(0.)]); call(HEADING, &[a, b, f(y)]); } self.begin(i); self.go(Life::Coming); true }
            Life::Coming if self.plays(i) => { let Id(a, b) = self.id; let w = world([at[0], at[1] + shift[0], at[2]]);
                if !self.held { if self.since.elapsed().as_millis() > 900 { let z = place(self.id).map_or(w[2] + 1.03, |p| p[2]); let z = if (z - w[2] - 1.03).abs() < 0.2 { z } else { w[2] + 1.03 }; call(FREEZE, &[a, b, 1]); call(TOUCH, &[a, b, 0, 0, 0]); call(SET_POS, &[a, b, xy(w), f(z + shift[1]), 0, 0, 1, f(0.)]); call(HEADING, &[a, b, f(heading(look))]); self.held = true; } return false }
                if self.decks.keep(self.id, 0) { self.go(Life::Here); } else if self.since.elapsed().as_millis() > 9000 { log("the DJ's clips do not come"); self.bad += 1; erase(&mut self.id, true); self.held = false; self.go(Life::None); } false }
            Life::Coming => { let Id(a, b) = self.id; if yes(USING, &[a, b, self.act as u64]) && self.since.elapsed().as_millis() > 500 { if does != Does::Sit { call(FREEZE, &[a, b, 1]); } self.go(Life::Here); } else if self.since.elapsed().as_millis() > 6000 { log(&format!("guest {i} does not begin {}", act(i, self.turn))); self.bad += 1; self.turn += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Here if self.plays(i) => { self.decks.keep(self.id, 0); false }
            Life::Here => { if self.since.elapsed().as_secs_f32() > self.until && does != Does::Decks && does != Does::Crew { self.turn += 1; self.begin(i); self.since = Instant::now(); } false }
        }
    }
}
/// The soft music of the floor: one loudspeaker in every room, each with a station of its own; in 602 it is the party's when there is one.
struct Voice { set: Piece, told: Option<[u32; 2]>, sent: f32, tried: Instant }
const JAZZ: [u32; 2] = [0x9AA7EDD0, 0x73867254]; const SLOW: [u32; 2] = [0x73867254, 0x9AA7EDD0]; const FINE: [u32; 2] = [0x55AC405C, 0x9AA7EDD0]; const HIPHOP: [u32; 2] = [0xD1394ACD, 0xA7E557A1]; const HITS: [u32; 2] = [0xC2FAF71C, 0x8F9989F8];
impl Voice {
    fn new(k: usize) -> Voice { let a = match k { 3 => [-65.82, 99.5, FL + 2.45], 1 => at(1, 5.35, 0.5, 1.2), _ => at(k, 5.3, 0.4, 1.0) }; Voice { set: Piece::new(SPEAKER, a, 0.0), told: None, sent: -1., tried: Instant::now() - std::time::Duration::from_secs(9) } }
    fn step(&mut self, want: [u32; 2], v: f32) -> bool {
        if !self.set.standing() { let made = self.set.keep(); if self.set.standing() { self.set.show(false); self.told = None; self.sent = -1.; } return made } self.set.keep();
        if self.told != Some(want) && self.tried.elapsed().as_millis() > 900 { self.tried = Instant::now(); if radio::tune(self.set.id, want) && radio::play(self.set.id, SPEAKER_KIND, v) { self.told = Some(want); self.sent = v; } }
        else if (v - self.sent).abs() > 0.006 || (v == 0.) != (self.sent == 0.) { self.sent = v; radio::volume(self.set.id, v); } false
    }
    fn end(&mut self) { if self.set.standing() { call(TURN_OFF, &[self.set.id.0, self.set.id.1]); erase(&mut self.set.id, false); } self.told = None; }
}
#[derive(Clone, Copy, PartialEq, Debug)] enum Dark { No, /** going dark for: 0..2 sleep in that suite, 10 the party begins, 11 it ends */ Out(usize, f32), Hold(usize, f32), In(usize, f32) }
/// What LegendarySuites85.txt says. "do" lines are for my tests only, while a run is watched.
#[derive(Clone, PartialEq, Debug)] struct Settings { on: bool, lamps: f32, day: f32, night: f32, music: f32, say: bool, todo: String, /** the DJ: so much nearer to the desk, so much higher (m) */ dj: [f32; 2], lamp: Vec<(String, [f32; 3])> }
impl Settings { fn read(s: &str) -> Settings {
    let mut o = Settings { on: true, lamps: 1.0, day: 1.0, night: 1.0, music: 0.5, say: false, todo: String::new(), dj: [0.0; 2], lamp: vec![] };
    for l in s.lines() { let l = l.split('#').next().unwrap_or(""); let w: Vec<&str> = l.split_whitespace().collect(); if w.len() < 2 { continue } let n = w[1].parse::<f32>().ok().filter(|v| v.is_finite());
        match (w[0], n) { ("on", Some(v)) => o.on = v != 0., ("lamps", Some(v)) => o.lamps = v.clamp(0., 5.), ("day", Some(v)) => o.day = v.clamp(0., 9.), ("night", Some(v)) => o.night = v.clamp(0., 9.), ("music", Some(v)) => o.music = v.clamp(0., 1.), ("say", Some(v)) => o.say = v != 0., ("dj", Some(v)) => o.dj = [v.clamp(-1., 1.), w.get(2).and_then(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).unwrap_or(0.).clamp(-0.5, 0.5)], ("do", _) => o.todo = w[1..].join(" "),
            ("lamp", _) if w.len() == 5 => { let v: Vec<f32> = w[2..].iter().filter_map(|x| x.parse().ok()).collect(); if v.len() == 3 && v.iter().all(|x| x.is_finite() && *x >= 0.) { o.lamp.push((w[1].into(), [v[0], v[1], v[2]])); } } _ => {} } }
    o } }
struct House { doors: Vec<Piece>, swing: [Door; 3], floors: Vec<Piece>, ball: Piece, voices: Vec<Voice>, guests: Vec<Guest>, crew: Vec<Guest>, party: bool, visit: u32, scene: [bool; 3], shade: [f32; 3], gain: [f32; 4], dark: Dark, asks: Vec<(u8, i32, String)>, line: Option<(CString, CString)> }
static mut HOUSE: Option<House> = None;
impl House {
    fn new() -> House { let site = heading(0.0); House { doors: (0..3).map(|k| Piece::new(own("door"), hinge(k), site)).collect(), swing: [Door::default(); 3], floors: (1..=4).map(|i| Piece::new(own(&format!("dance_{i}")), at(1, 6.97, 3.45, 0.0), site)).collect(), ball: Piece::new(BALL, at(1, 6.97, 3.45, 2.78), 0.0), voices: (0..4).map(Voice::new).collect(), guests: vec![], crew: (0..CREW).map(|_| Guest::new()).collect(), party: false, visit: 0, scene: [false; 3], shade: [0.0; 3], gain: [0.0; 4], dark: Dark::No, asks: vec![], line: None } }
    fn mute(&mut self) { for (_, id, _) in self.asks.drain(..) { if id > 0 { unsafe { hudPromptDelete(id); } } } }
    fn home(&mut self) { for g in &mut self.guests { erase(&mut g.id, true); } self.guests.clear(); self.party = false; }
    fn clear(&mut self) { self.mute(); self.home(); for g in &mut self.crew { erase(&mut g.id, true); *g = Guest::new(); } for p in self.doors.iter_mut().chain(&mut self.floors).chain(std::iter::once(&mut self.ball)) { erase(&mut p.id, false); p.bad = 0; } for v in &mut self.voices { v.end(); } self.swing = [Door::default(); 3]; self.scene = [false; 3]; self.gain = [0.; 4]; self.dark = Dark::No; }
    fn ask(&mut self, want: &[(u8, String)]) -> Option<u8> {
        let hit = self.asks.iter().find(|a| unsafe { hudPromptPressed(a.1) } != 0).map(|a| a.0);
        if !self.asks.iter().map(|a| (a.0, a.2.as_str())).eq(want.iter().map(|w| (w.0, w.1.as_str()))) { self.mute(); for (n, s) in want { let c = CString::new(s.as_str()).unwrap_or_default(); let id = unsafe { if *n >= 20 { hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_X")) } else { hudPrompt(c.as_ptr()) } }; self.asks.push((*n, id, s.clone())); } } hit
    }
}
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::SUITES, 0); unsafe { if let Some(h) = HOUSE.as_mut() { h.clear(); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let sings = radio::NEEDED.iter().all(|&n| unsafe { nativeExists(n) } != 0); let file = mods().join("LegendarySuites85.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.todo.clone();
    unsafe { HOUSE = Some(House::new()); } let h = unsafe { HOUSE.as_mut().unwrap() }; log(&format!("ready: 3 suites, {} lamps, music {sings}", LAMPS.len()));
    let (mut last, mut looked, mut clock, mut wait, mut turn, mut told, mut rest, mut seen) = (Instant::now(), Instant::now(), 0.0f32, 400u32, 0usize, Instant::now(), Instant::now(), watched()); let mut held: Option<Id> = None;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.1); last = Instant::now(); clock = (clock + dt) % 10000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1200 { looked = Instant::now(); room::mine(room::SUITES, h.guests.iter().filter(|g| g.id != Id::default()).count()); seen = watched(); set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), w))); let Some((me, w)) = him else { wait = 300; continue }; let body = local(crate::bound::bound().unwrap_or(w)); let feet = [body[0], body[1], body[2] - 1.03];
        let here = whereis(feet); let close = set.on && (feet[0] + 61.0).hypot(feet[1] - 99.5) < 40.0 && feet[2] > 21.0 && feet[2] < 32.0;
        let night = floor::dark(raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24), raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60));
        if here == Where::Away && h.dark == Dark::No { if h.party || h.guests.iter().any(|g| g.id != Id::default()) { h.home(); } if !close || feet[2] > 26.0 { if h.doors.iter().any(|p| p.standing()) || h.voices.iter().any(|v| v.set.standing()) { h.clear(); log("put away"); } h.mute(); if let Some(e) = held.take() { call(FREEZE, &[e.0, e.1, 0]); }
                // from the pools the three suites are seen lit at night, two lamps each
                let seen_from = set.on && set.lamps > 0.0 && night > 0.05 && feet[1] > 33.0 && feet[0] > -53.3 && feet[2] < 14.0 && (feet[0] + 56.0).hypot(feet[1] - 99.5) < 210.0;
                if seen_from { for l in LAMPS.iter().filter(|l| l.room < 3 && matches!(l.kind, Kind::Middle | Kind::Wall)) { let w = world(l.at); call(LIGHT, &[xy(w), f(w[2]), l.rgb[0] as u64, l.rgb[1] as u64, l.rgb[2] as u64, f(l.reach), f(l.night * set.night * night * set.lamps * 1.4)]); } }
                wait = if seen_from { 0 } else { 400 }; continue } }
        wait = 0; let mut made = false; let foot = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !yes(DEAD, &[me.0, me.1]);
        // the doors
        for k in 0..3 { let d = door_at(k); let far = (feet[0] - d[0]).hypot(feet[1] - d[1]) + if here == Where::Away { 50.0 } else { 0.0 }; match h.swing[k].step(dt, far) { Said::Opens => sound("suite_door_open.wav", 0.5), Said::Shuts => sound("suite_door_close.wav", 0.4), Said::Nothing => {} } if !made { made |= h.doors[k].keep(); } let y = heading(0.0) + h.swing[k].turn(); h.doors[k].turn(y); }
        for i in 0..4 { if !made { made |= h.floors[i].keep(); } } let (b, _) = beat(clock); let lit = if h.party { tiles(b) } else { (clock / 6.0) as usize % 4 }; for i in 0..4 { h.floors[i].show(i == lit); }
        if !made { made |= h.ball.keep(); } let y = h.ball.look + dt * if h.party { 1.1 } else { 0.35 }; let y = if y > std::f32::consts::PI { y - std::f32::consts::TAU } else { y }; h.ball.turn(y);
        // who sees which lamps: his own room, and the next one through an open door
        for r in 0..4 { let door = |k: usize| h.swing[k].a > 0.02 && (feet[0] - door_at(k)[0]).hypot(feet[1] - door_at(k)[1]) < 5.5; let on = match (here, r) { (Where::Hall, 3) => true, (Where::Hall, k) => door(k), (Where::Suite(k), 3) => door(k), (Where::Suite(k), r) => k == r, _ => false }; h.gain[r] = (h.gain[r] + if on { dt } else { -dt } / 0.45).clamp(0.0, 1.0); }
        for k in 0..3 { let on = h.scene[k] || k == 1 && h.party; h.shade[k] = (h.shade[k] + if on { dt } else { -dt } / 1.3).clamp(0.0, 1.0); }
        if set.lamps > 0.0 { for l in LAMPS { let g = h.gain[l.room]; if g < 0.02 { continue } let (mut day, mut dark_, mut reach) = (l.day, l.night, l.reach); if let Some(q) = set.lamp.iter().find(|q| q.0 == l.name || q.0.strip_suffix('*').is_some_and(|p| l.name.starts_with(p))) { day = q.1[0]; dark_ = q.1[1]; reach = q.1[2]; }
                let (k, c) = if l.room < 3 { scene(l, h.shade[l.room], clock) } else { (1.0, l.rgb) }; let p = (day * set.day * (1.0 - night) + dark_ * set.night * night) * k * g * set.lamps; if p > 0.05 { let w = world(l.at); call(LIGHT, &[xy(w), f(w[2]), c[0] as u64, c[1] as u64, c[2] as u64, f(reach), f(p)]); } }
            if h.party && h.gain[1] > 0.02 { for i in 0..SHOW { let (p, c, r, k) = show(i, clock); let w = world(p); call(LIGHT, &[xy(w), f(w[2]), c[0] as u64, c[1] as u64, c[2] as u64, f(r), f(k * (90.0 * night + 900.0 * (1.0 - night)) * set.lamps * h.gain[1])]); } } }
        // music
        if sings && set.music > 0.0 { let near = |k: usize| match here { Where::Suite(r) => if r == k { 1.0 } else if k == 3 { 0.12 * h.swing[r].a } else { 0.0 }, Where::Hall => if k == 3 { 1.0 } else { 0.10 + 0.5 * h.swing[k].a }, _ => 0.0 };
            for k in 0..4 { let (s, v) = match k { 0 => (SLOW, 0.42), 1 if h.party => (HITS, 1.0), 1 => (HIPHOP, 0.36), 2 => (FINE, 0.42), _ => (JAZZ, 0.30) }; let v = if k < 3 && !(k == 1 && h.party) && here == Where::Hall { 0.0 } else { v * near(k) } * set.music; if !made { made |= h.voices[k].step(s, v); } } }
        // the party's guests, one after the other
        if h.party || h.dark == Dark::Hold(10, 0.0) || matches!(h.dark, Dark::Hold(10, _)) { let n = h.guests.len(); let v = h.visit; for j in 0..n { let i = (turn + j) % n; if made { break } made |= h.guests[i].keep(i, v, set.dj); } }
        if here != Where::Away { let v = h.visit; for j in 0..CREW { if made { break } made |= h.crew[j].keep(GUESTS + j, v, [0.0; 2]); } }
        // what he may ask for
        let view = unsafe { gameInView() } != 0 || seen; let mut want: Vec<(u8, String)> = vec![]; let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60);
        if view && foot && h.dark == Dark::No && rest.elapsed().as_millis() > 700 { if let Some(k) = by_switch(feet) { want.push((k as u8, match (k, h.scene[k], h.party) { (0, false, _) => "Turn on the stars", (0, true, _) | (2, true, _) => "Lights up", (1, _, false) => "Start the after-party", (1, _, true) => "Send everybody home", _ => "Candlelight" }.into())); }
            if let Some(k) = by_bed(feet) { if !(k == 1 && h.party) && !yes(ANY, &[me.0, me.1, 0]) { want.push((20 + k as u8, if sleep(hour, minute).2 { "Sleep until morning" } else { "Sleep until the evening" }.into())); } } }
        let mut hit = h.ask(&want); if seen && set.todo != done { done = set.todo.clone(); let w: Vec<&str> = done.split_whitespace().collect(); hit = match w.as_slice() { ["scene", k] | ["switch", k] => k.parse().ok(), ["sleep", k] => k.parse::<u8>().ok().map(|k| 20 + k), _ => hit }; log(&format!("asked by the file: {done} {hit:?}")); }
        if let (Some(n), Dark::No) = (hit, h.dark) { h.mute(); rest = Instant::now(); match n { 1 => h.dark = Dark::Out(if h.party { 11 } else { 10 }, 0.0), 0 | 2 => { let k = n as usize; h.scene[k] = !h.scene[k]; sound("screen_on.wav", 0.25); } 20..=22 => h.dark = Dark::Out(n as usize - 20, 0.0), _ => {} } }
        // the dark moments: he sleeps, the party comes up, everybody goes
        let mut black = 0.0f32; match h.dark {
            Dark::No => {}
            Dark::Out(n, t) => { black = (t / 0.7).min(1.0); h.dark = Dark::Out(n, t + dt); if t >= 0.75 { h.dark = Dark::Hold(n, 0.0); call(FREEZE, &[me.0, me.1, 1]); held = Some(me); match n {
                10 => { h.visit += 1; h.guests = (0..GUESTS).map(|_| Guest::new()).collect(); h.line = Some((c("Word gets around..."), c("SUITE 602   -   AFTERGLOW"))); }
                11 => { h.home(); h.line = Some((c("Good night, everybody"), c("SUITE 602   -   AFTERGLOW"))); }
                k => { let (a, b, dark) = sleep(hour, minute); call(CLOCK_ADD, &[a as u64, b as u64, 0]); let most = raw(HEALTH_MOST, &[me.0, me.1, 0]).map_or(0, |r| r[0] as u32); if most > 0 { call(HEALTH, &[me.0, me.1, most as u64, 0, 0, 0, 0]); }
                    call(NOW, &[me.0, me.1, 1, 1]); let p = at(k, WAKE[0], WAKE[1], 0.0); let w = world(p); call(PUT_PED, &[me.0, me.1, xy(w), f(w[2]), 0, 0, 0, 0, f(-1.0)]); call(HEADING, &[me.0, me.1, f(heading(toward([0., 0.], [1., 0.])))]);
                    h.line = Some(if dark { (c("Good morning, Legend"), c("8:00   -   THE POOLS ARE OPEN")) } else { (c("Good evening, Legend"), c("8:00 PM   -   THE NIGHT IS YOURS")) }); log(&format!("he sleeps {a}:{b:02} in {}", 601 + k)); } } } }
            Dark::Hold(n, t) => { black = 1.0; h.dark = Dark::Hold(n, t + dt); let ready = n != 10 || h.guests.iter().filter(|g| g.life == Life::Here).count() + 2 >= GUESTS || t > 9.0; if t > if n < 10 { 2.8 } else { 1.8 } && ready { if n == 10 { h.party = true; log(&format!("the party is on: {} guests", h.guests.iter().filter(|g| g.life == Life::Here).count())); } h.dark = Dark::In(n, 0.0); if let Some(e) = held.take() { call(FREEZE, &[e.0, e.1, 0]); } } }
            Dark::In(n, t) => { black = 1.0 - (t / 1.1).min(1.0); h.dark = if t > 1.1 { rest = Instant::now(); h.line = None; Dark::No } else { Dark::In(n, t + dt) }; } }
        if black > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (black * 255.0) as u32); if let Some((a, b)) = &h.line { let fade = match h.dark { Dark::Hold(_, t) => (t / 0.5).min(1.0), Dark::In(_, t) => 1.0 - (t / 0.4).min(1.0), _ => 0.0 }; let k = (fade * 255.0) as u32; if k > 0 { drawText(a.as_ptr(), 0.5, 0.440, 0.046, 0xF4CE8900 | k, 1); drawRect(0.43, 0.512, 0.14, 0.0015, 0xCEA76800 | k); drawText(b.as_ptr(), 0.5, 0.528, 0.015, 0xCDB07A00 | k, 1); } } } }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); log(&format!("{here:?} feet {:.2} {:.2} {:.2} doors {:?} gains {:.1?} shades {:.1?} party {} guests {} dark {:?}", feet[0], feet[1], feet[2], h.swing.map(|d| (d.a * 100.0) as i32), h.gain, h.shade, h.party, h.guests.iter().filter(|g| g.life == Life::Here).count(), h.dark)); }
    }
}
fn c(s: &str) -> CString { CString::new(s).unwrap_or_default() }
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

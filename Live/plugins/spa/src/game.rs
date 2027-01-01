//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::{plan::*, room};
use std::{ffi::{c_char, c_void, CString}, sync::atomic::{AtomicBool, Ordering::*}, time::{Duration, Instant}};
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;    
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn audioPlayAt(path: *const u16, at: Xyz, range: f32, volume: f32, again: i32) -> i32; fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32;
}
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106; const ANY: u64 = 0x7F07AEBCA854B5CF;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE; const HOLD_OFF: u64 = 0xF863094301664992; const CLEAR: u64 = 0xE9500D321E10C3ED;
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_SET: u64 = 0x4F05327FC98B0C76; const FX_END: u64 = 0x863676D6BA6A670A;
const TIE: u64 = 0x54F86920946442C7; const NUMBER: u64 = 0x3893EDB145357016; const JUICE: u64 = 0xE9646B9731CEE5CC;
const WET_ON: u64 = 0xF84ACFE64AB7A1B6; const WET_TO: u64 = 0x2DA8E55FBB349BB8; const WET_BY: u64 = 0x8F175D3406300A44;
const NEEDED: [u64; 34] = [PLAYER, POSITION, IN_CAR, DEAD, HOUR, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, ANY, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, CLEAR, FX_ASK, FX_IN, FX_USE, FX_START, FX_SET, FX_END, HOLD_OFF];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendarySpa94 {s}")) { unsafe { logLine(c.as_ptr()) } } }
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
mod clip { include!("clip.rs"); }
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let mut p = mods().join("Standing41D").join("sounds"); for q in name.split('/') { p.push(q); } p.set_extension("wav"); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
/// A noise that goes on, louder or softer.
struct Hum { name: &'static str, at: V, range: f32, full: f32, id: i32, gain: f32, sent: f32 }
impl Hum { fn new(name: &'static str, at: V, range: f32, full: f32) -> Hum { Hum { name, at, range, full, id: 0, gain: 0.0, sent: -1.0 } }
    fn step(&mut self, want: f32, dt: f32) { let want = want * self.full; self.gain += (want - self.gain).clamp(-dt * 0.8, dt * 0.8); if self.gain > 0.005 && self.id <= 0 { self.id = noise(self.name, self.at, self.range, self.gain.max(0.01), true); self.sent = self.gain; } else if self.id > 0 { if self.gain <= 0.004 && want <= 0.0 { self.end(); } else if (self.gain - self.sent).abs() > 0.012 { self.sent = self.gain; unsafe { audioVolume(self.id, self.gain); } } } }
    fn end(&mut self) { if self.id > 0 { unsafe { audioStop(self.id); } } self.id = 0; self.gain = 0.0; self.sent = -1.0; } }
// ---- buttons that must not move him while he rests; the camera stays his
const DEAF: [u64; 17] = [0x4D8FB4C1, 0xFDA83190, 0x8FD015D8, 0xD27782E3, 0x7065027D, 0xB4E465B5, 0xDB096B85, 0xDE794E3E, 0x750C8010, 0xE30CD707, 0x06052D11, 0xD9D0E1C0, 0xB2F377E8, 0x07CE1E61, 0xF84FA74F, 0x8FFC75D6, 0xCEFD9220];
fn deaf() { for c in DEAF { call(HOLD_OFF, &[0, c, 1]); } }
// ---- things
struct Piece { key: u64, at: V, far: u32, id: Id, since: Instant, shown: bool, want: bool, bad: u8 }
impl Piece {
    fn new(key: u64, at: V, far: u32, want: bool) -> Piece { Piece { key, at, far, id: Id::default(), since: ago(1000), shown: want, want, bad: 0 } }
    fn keep(&mut self) -> bool {
        if self.bad > 4 || self.since.elapsed().as_millis() < 90 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } else if !self.shown { call(DISPLAY, &[self.id.0, self.id.1, 0]); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(self.at); let mut e = Id::default(); self.since = Instant::now(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f((-20f32).to_radians())]); call(FAR, &[e.0, e.1, self.far as u64]); call(MISSION, &[e.0, e.1, 1, 1]); call(DISPLAY, &[e.0, e.1, self.want as u64]); self.id = e; self.shown = self.want; true
    }
    fn show(&mut self, on: bool) { self.want = on; if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn put(&self, at: V) { if self.id != Id::default() { let w = world(at); call(SET_POS, &[self.id.0, self.id.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); } }
    fn standing(&self) -> bool { self.id != Id::default() }
    fn end(&mut self) { erase(&mut self.id, false); self.bad = 0; self.since = ago(1000); }
}
// ---- water and steam
struct Fx { id: [i32; JETS.len()], sent: [f32; JETS.len()], since: [Instant; JETS.len()], asked: Instant, ready: bool, was: [f32; 2] }
impl Fx {
    fn new() -> Fx { Fx { id: [0; JETS.len()], sent: [-1.0; JETS.len()], since: [ago(9000); JETS.len()], asked: ago(9000), ready: false, was: [0.0; 2] } }
    fn off(&mut self, i: usize) { if self.id[i] != 0 { call(FX_END, &[self.id[i] as u32 as u64, 0]); self.id[i] = 0; self.sent[i] = -1.0; self.since[i] = Instant::now(); } }
    fn clear(&mut self) { for i in 0..JETS.len() { self.off(i); } }
    fn step(&mut self, w: &Flow, s: &Settings) {
        if w.here <= 0.0 && self.id.iter().all(|&i| i == 0) { self.ready = false; return }
        if !self.ready { let packs = ["ent_core_amb", "scr_water"]; if self.asked.elapsed().as_millis() > 700 { self.asked = Instant::now(); for p in packs { call(FX_ASK, &[joaat(p)]); } } if !packs.iter().all(|p| yes(FX_IN, &[joaat(p)])) { return } self.ready = true; log("water and steam are in"); }
        if self.was != [s.drop, s.spread] { self.was = [s.drop, s.spread]; for i in 0..JETS.len() { if matches!(JETS[i].part, Part::Rain(_)) { self.off(i); } } }
        let mut begun = 0;
        for (i, j) in JETS.iter().enumerate() {
            let l = w.of(j.part, s); let rain = matches!(j.part, Part::Rain(_)); if l <= 0.004 { self.off(i); continue }
            if self.id[i] == 0 { if begun >= 3 || self.since[i].elapsed().as_millis() < 150 { continue } begun += 1; let p = world(j.at); call(FX_USE, &[joaat(j.pack)]);
                self.id[i] = raw(FX_START, &[joaat(j.name), xy(p), f(p[2]), xy(j.turn), f(j.turn[2]), f(if rain { s.drop } else { j.scale }), 0, 0, 0, 0, 0]).map_or(0, |r| r[0] as u32 as i32); if self.id[i] == 0 { self.since[i] = Instant::now(); continue }
                for (n, v) in j.set { call(FX_SET, &[self.id[i] as u32 as u64, joaat(n), f(*v), 0]); } if rain { for (n, v) in [("spread", s.spread), ("count", 1.0)] { call(FX_SET, &[self.id[i] as u32 as u64, joaat(n), f(v), 0]); } } }
            let v = l * j.flow.1; if (v - self.sent[i]).abs() > 0.012 { call(FX_SET, &[self.id[i] as u32 as u64, joaat(j.flow.0), f(v), 0]); self.sent[i] = v; }
        }
    }
}
/// Wet skin, up to that height above his feet.
fn wet(e: Id, height: f32, k: f32) { if k <= 0.0 { return } for (n, a) in [(WET_ON, None), (WET_TO, Some(height * k)), (WET_BY, Some(k))] { if unsafe { nativeExists(n) } != 0 { match a { None => call(n, &[e.0, e.1]), Some(v) => call(n, &[e.0, e.1, f(v)]) } } } }
// ---- he washes: the game's own recordings of people under the showers of its beaches
const RINSE: &str = "ambient@scenarios@prop@beachshower@wash@male_a@average@base"; const RINSE_A: &str = "ambient@scenarios@prop@beachshower@wash@male_a@average@idles@idle_lo"; const RINSE_B: &str = "ambient@scenarios@prop@beachshower@wash@male_a@average@idles@idle_med";
const ROUND: [(&str, &str); 8] = [(RINSE, "base"), (RINSE_A, "idle_a"), (RINSE_B, "idle_d"), (RINSE, "base"), (RINSE_A, "idle_b"), (RINSE_B, "idle_e"), (RINSE_A, "idle_c"), (RINSE_B, "idle_f")];
/// He drinks his juice, she rubs his back: the same way.
const SIP: &str = "ambient@scenarios@stand@drink@male_a@average@base"; const SIP_A: &str = "ambient@scenarios@stand@drink@male_a@average@idles@idle_prop"; const SIP_B: &str = "ambient@scenarios@stand@drink@male_a@average@idles@idle_lo";
const SIPS: [(&str, &str); 8] = [(SIP, "base"), (SIP_A, "idle_i"), (SIP_B, "idle_a"), (SIP_A, "idle_k"), (SIP, "base"), (SIP_A, "idle_j"), (SIP_B, "idle_c"), (SIP_A, "idle_l")];
const RUB: &str = "ambient@scenarios@stand@workbench@clean@carpart@male_a@average@base"; const RUB_A: &str = "ambient@scenarios@stand@workbench@clean@carpart@male_a@average@idles@idle_lo"; const RUB_B: &str = "ambient@scenarios@stand@workbench@clean@carpart@male_a@average@idles@idle_med";
const RUBS: [(&str, &str); 8] = [(RUB, "base"), (RUB_A, "idle_a"), (RUB_B, "idle_d"), (RUB, "base"), (RUB_A, "idle_b"), (RUB_B, "idle_e"), (RUB_A, "idle_c"), (RUB_B, "idle_f")];
/// Recordings one after the other, without an end.
#[derive(Clone, Copy)] struct Round { of: &'static [(&'static str, &'static str)], n: usize, since: Instant, on: bool }
impl Round {
    fn new(of: &'static [(&'static str, &'static str)]) -> Round { Round { of, n: 0, since: Instant::now(), on: false } }
    fn is(&self, e: Id) -> bool { let (d, c) = self.of[self.n]; self.on && clip::playing(e, joaat(d), joaat(c)) }
    fn step(&mut self, e: Id) { let (d, c) = self.of[self.n]; let (d, c) = (joaat(d), joaat(c)); if !self.on { if clip::ready(d) { clip::play(e, d, c, clip::How { flags: 0, into: 0.3, out: 0.4, ..clip::How::default() }); self.on = true; self.since = Instant::now(); } return } if self.since.elapsed().as_millis() > 900 && (!clip::playing(e, d, c) || clip::at(e, d, c) > 0.96) { self.n = (self.n + 1) % self.of.len(); self.on = false; } }
}
fn have(key: u64) -> bool { if yes(LOADED, &[key]) { true } else { call(REQUEST, &[key, 0]); false } }
/// A thing in somebody's right hand.
fn hold(key: u64, who: Id) -> Id { let Some(w) = place(who) else { return Id::default() }; let mut e = Id::default(); if unsafe { spawnObject(key, Xyz(w[0], w[1], w[2] - 0.8, 0.), &mut e) } == 0 || e == Id::default() { return Id::default() } call(MISSION, &[e.0, e.1, 1, 1]); call(TOUCH, &[e.0, e.1, 0, 0, 0]); let n = raw(NUMBER, &[who.0, who.1, joaat("PH_R_Hand")]).map_or(-1, |r| r[0] as i32); call(TIE, &[e.0, e.1, who.0, who.1, n as u32 as u64, 0, 0, 0, 0, 0, 0, 0, 0, 2]); e }
// ---- him, where he rests
struct Rest { stay: Stay, me: Id, round: Round, glass: Id, still: bool }
impl Rest {
    fn new(of: Use, me: Id) -> Rest { if of == Use::Juice { have(JUICE); } Rest { stay: Stay::new(of), me, round: Round::new(if of == Use::Juice { &SIPS } else { &ROUND }), glass: Id::default(), still: false } }
    fn busy(&self) -> bool { if matches!(self.stay.of, Use::Rain(_) | Use::Juice) { self.round.is(self.me) } else { yes(USING, &[self.me.0, self.me.1, joaat(self.stay.of.act())]) } }
    fn begin(&mut self, s: &Settings) {
        let Id(a, b) = self.me; let (p, l) = self.stay.of.spot(s); let w = world(p); call(CLEAR, &[a, b, 1, 0]); call(FREEZE, &[a, b, 0]); self.still = false;
        match self.stay.of { Use::Rain(_) => { call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading(l))]); self.round = Round::new(&ROUND); }
            Use::Juice => { call(HEADING, &[a, b, f(heading(l))]); self.round = Round::new(&SIPS); }
            u => { call(TOUCH, &[a, b, 0, 0, 0]); call(AT_SEAT, &[a, b, joaat(u.act()), xy(w), f(w[2]), f(heading(l)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } }
    }
    fn hold(&mut self) { if !self.still && !matches!(self.stay.of, Use::Rain(_) | Use::Juice) && self.stay.t > 0.5 { self.still = true; call(FREEZE, &[self.me.0, self.me.1, 1]); } if matches!(self.stay.of, Use::Rain(_) | Use::Juice) { self.round.step(self.me); } if self.stay.of == Use::Juice && !self.still && self.stay.t > 0.35 && have(JUICE) { self.still = true; self.glass = hold(JUICE, self.me); if self.glass == Id::default() { log("no glass"); } } }
    fn leave(&mut self) { let Id(a, b) = self.me; let u = self.stay.of; erase(&mut self.glass, false); call(CLEAR, &[a, b, u.moved() as u64, 0]); call(FREEZE, &[a, b, 0]); call(TOUCH, &[a, b, 1, 1, 0]); if u.moved() { let (p, l) = u.out(); let w = world(p); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading(l))]); } }
}
// ---- the others
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Change, Going }
struct Soul { i: usize, key: u64, woman: bool, id: Id, life: Life, since: Instant, rest: Instant, act: &'static str, turn: u32, alpha: i32, bad: u32, tries: u32, put: V, round: Round }
impl Soul {
    fn new(i: usize, turn: u32) -> Soul { Soul { i, key: 0, woman: false, id: Id::default(), life: Life::None, since: ago(9000), rest: ago(9000), act: "", turn, alpha: 0, bad: 0, tries: 0, put: [0.0; 3], round: Round::new(&RUBS) } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); } fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn end(&mut self) { erase(&mut self.id, true); let b = self.bad; *self = Soul::new(self.i, self.turn + 1); self.bad = b; }
    fn begin(&mut self, s: &Settings, client: bool) { let (p, l) = stands(ROLES[self.i], s, client); let w = world(p); let Id(a, b) = self.id; self.put = p; self.act = does(ROLES[self.i], self.woman, self.turn, client); call(FREEZE, &[a, b, 0]); call(CLEAR, &[a, b, 1, 0]); if self.act == KNEAD { call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading(l))]); self.round = Round::new(&RUBS); return } call(AT_SEAT, &[a, b, joaat(self.act), xy(w), f(w[2]), f(heading(l)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); }
    fn at_it(&mut self) -> bool { if self.act == KNEAD { self.round.step(self.id); self.round.is(self.id) } else { yes(USING, &[self.id.0, self.id.1, joaat(self.act)]) } }
    /// One step; true when somebody was asked for or made in this turn. `here`: the looks of the others.
    fn keep(&mut self, wanted: bool, client: bool, s: &Settings, here: &[u64]) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { self.id = Id::default(); self.end(); return false } if self.bad > 5 { return false } let Id(a, b) = self.id; let (p, l) = stands(ROLES[self.i], s, client);
        match self.life {
            Life::None => { if !wanted || self.ms() < 200 || self.rest.elapsed().as_millis() < 5000 || !room::room(3) { return false } (self.key, self.woman) = looks(self.i, self.turn, here); call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world([p[0], p[1], FLOOR]); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(l), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendarySpa94"); self.rest = Instant::now(); self.go(Life::None); return true }
                self.id = e; call(DISPLAY, &[e.0, e.1, 0]); call(ALPHA, &[e.0, e.1, 0, 0]); call(BLOCK, &[e.0, e.1, 1]); call(TOUCH, &[e.0, e.1, 0, 0, 0]); self.begin(s, client); self.go(Life::Coming); true }
            Life::Coming | Life::Change => { if self.at_it() && self.ms() > 600 { call(FREEZE, &[a, b, 1]); if self.life == Life::Coming { call(DISPLAY, &[a, b, 1]); } self.tries = 0; self.go(Life::Shown); } else if self.ms() > 7500 { log(&format!("{:?} does not begin {}", ROLES[self.i], self.act)); self.turn += 1; self.tries += 1; if self.tries < 3 { self.begin(s, client); self.go(self.life); } else { self.bad += 1; self.end(); } } false }
            Life::Shown => { if self.alpha < 255 { self.alpha = (self.alpha + 9).min(255); call(ALPHA, &[a, b, self.alpha as u64, 0]); } if self.act == KNEAD { self.round.step(self.id); } if !wanted { self.go(Life::Going); return false }
                if self.put != p || self.act != does(ROLES[self.i], self.woman, self.turn, client) { self.begin(s, client); self.go(Life::Change); } false }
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
        if self.have.len() != want.len() || self.have.iter().zip(want).any(|(h, w)| h.0 != w.0 || h.1 != w.1) { self.clear(); for (k, t) in want { let c = CString::new(t.as_str()).unwrap_or_default(); let id = unsafe { if *k == 2 { hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_B") as u32) } else { hudPrompt(c.as_ptr()) } }; self.have.push((*k, t.clone(), id)); } }
        hit
    }
    fn clear(&mut self) { for h in self.have.drain(..) { if h.2 > 0 { unsafe { hudPromptDelete(h.2); } } } }
}
// ---- all of it
struct House { still: Vec<Piece>, pairs: Vec<[Piece; 2]>, leds: Vec<Piece>, souls: Vec<Soul>, fx: Fx, flow: Flow, hums: Vec<Hum>, prompts: Prompts, rest: Option<Rest>, visits: u32 }
impl House {
    fn new() -> House {
        let p = |k: u64, at: V, want: bool| Piece::new(k, at, 70, want); let hum = |n, at, r, v| Hum::new(n, at, r, v);
        House { still: FIXED.iter().map(|q| p(q.0, q.1, true)).collect(), pairs: PAIRS.iter().map(|q| [p(q.0[0], q.1, false), p(q.0[1], q.1, false)]).collect(), leds: LEDS.iter().map(|q| p(q.0, q.1, true)).collect(), souls: (0..ROLES.len()).map(|i| Soul::new(i, 0)).collect(), fx: Fx::new(), flow: Flow::default(),
            hums: vec![hum("home/spa_loop", [13.37, 3.40, 7.70], 9.0, 0.45), hum("spa/curtain", [20.24, 7.60, 7.70], 9.0, 0.42), hum("spa/steam", [22.60, 3.30, 7.50], 5.5, 0.40), hum("spa/embers", STONES, 4.5, 0.35), hum("home/shower_loop", [RAIN[0][0], RAIN[0][1], 7.9], 9.0, 0.75), hum("home/shower_loop", [RAIN[1][0], RAIN[1][1], 7.9], 9.0, 0.75), hum("home/shower_loop", [RAIN[2][0], RAIN[2][1], 7.9], 9.0, 0.75)],
            prompts: Prompts { have: vec![] }, rest: None, visits: 0 }
    }
    fn pieces(&mut self) -> impl Iterator<Item = &mut Piece> { self.still.iter_mut().chain(self.pairs.iter_mut().flatten()).chain(&mut self.leds) }
    fn standing(&mut self) -> usize { self.pieces().filter(|p| p.standing()).count() }
    fn clear(&mut self) { self.prompts.clear(); if let Some(mut r) = self.rest.take() { r.leave(); } self.fx.clear(); for h in &mut self.hums { h.end(); } for s in &mut self.souls { s.end(); s.bad = 0; } for p in self.pieces() { p.end(); } self.flow = Flow::default(); }
}
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::SUITES, 0); }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); }
    let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect(); if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    log("ready: warm water, steam, three showers, a sauna, warm beds, a massage, a juice"); let file = mods().join("LegendarySpa94.txt");
    let mut set = Settings::default(); let mut looked = ago(9000); let mut told = Instant::now(); let mut seen = false; let mut done = String::new(); let mut last = Instant::now(); let mut clock = 0f32; let mut wait = 1000; let mut h = House::new(); let mut turn = 0usize; let mut counted = 0; let mut after = ago(9000); let mut here = false;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; log("settings read"); } }
        if !set.on { if h.standing() > 0 { h.clear(); } wait = 1000; continue }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03];
        let d = gap(feet, MIDDLE); let level = (feet[2] - FLOOR).abs(); if d > 75.0 || level > 9.0 { if h.standing() > 0 { h.clear(); room::mine(room::SUITES, 0); counted = 0; log("put away"); } wait = 500; continue } wait = 0; room::far(d);
        if d < 60.0 { let mut made = 0; for p in h.pieces() { if made < 2 && p.keep() { made += 1; } } }
        // what goes round: the water, the curtain behind the desk, the ice; the rain only where it rains
        h.flow.step(Some(feet), h.rest.as_ref().and_then(|r| match r.stay.of { Use::Rain(i) if r.stay.step == Step::In => Some(i), _ => None }), dt); let ms = (clock * 1000.0) as u64;
        for i in 0..h.pairs.len() { let (_, at, each, late) = PAIRS[i]; let k = ((ms + late as u64) / each as u64 % 2) as usize; let rain = (2..5).contains(&i); let on = if i == 0 { true } else if rain { set.lines && h.flow.rain[i - 2] > 0.25 } else { d < 30.0 }; let k = if i == 0 { 0 } else { k }; if h.pairs[i][k].shown != on || h.pairs[i][1 - k].shown { h.pairs[i][k].show(on); h.pairs[i][1 - k].show(false); }
            if i == 0 && d < 20.0 { h.pairs[0][0].put([at[0] + 0.010 * (clock * 0.62).sin(), at[1] + 0.008 * (clock * 0.47).cos(), at[2] + 0.0035 * (clock * 1.15).sin()]); } }
        let w = h.flow; h.fx.step(&w, &set); let n = set.sound * w.here; for (q, v) in h.hums.iter_mut().zip([n, n, n, n, w.rain[0] * n, w.rain[1] * n, w.rain[2] * n]) { q.step(v, dt); }
        // those who rest here, and the two who work
        let near = d < 34.0 && level < 3.0; if near != here { here = near; if near { h.visits += 1; } } let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let open = (7..24).contains(&hour) || hour == 0; let his = h.rest.as_ref().map(|r| r.stay.of); let client = his == Some(Use::Table); let mut busy = false; let mut people = 0; let looks: Vec<u64> = h.souls.iter().filter(|q| q.life != Life::None).map(|q| q.key).collect();
        for k in 0..h.souls.len() { let i = (turn + k) % h.souls.len(); let q = &mut h.souls[i]; let free = !matches!(ROLES[i], Role::Guest(u) if his == Some(u)); let want = near && open && free && i < set.guests; if q.life == Life::None && (busy || !want) { continue } if q.keep(want, client, &set, &looks) { busy = true; } } for q in &h.souls { people += (q.id != Id::default()) as i32; } if people != counted { counted = people; room::mine(room::SUITES, people as usize); }
        // him
        let mut hit = 0u8; let mut asked = None; if seen && set.todo != done { done = set.todo.clone(); log(&format!("asked by the file: {done}")); let v: Vec<&str> = done.split_whitespace().collect(); if let Some(u) = order(&v) { asked = Some(u); hit = 1; } else if v.first() == Some(&"up") { hit = 2; } else if v.first() == Some(&"stones") { hit = 1; } }
        let gone = yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) || yes(DEAD, &[me.0, me.1]); let view = unsafe { gameInView() } != 0 || seen;
        if let Some(mut r) = h.rest.take() {
            if gone || r.me != me { r.leave(); after = Instant::now(); continue }
            let cedar = matches!(r.stay.of, Use::Cedar(_)); let mut want = vec![]; if r.stay.step == Step::In && r.stay.t > 1.0 { if cedar && h.flow.burst < 0.35 { want.push((1, "Water on the stones".to_string())); } want.push((2, r.stay.of.done().to_string())); }
            let k = h.prompts.step(&want); if k != 0 { hit = k; } if hit == 1 && cedar && h.flow.burst < 0.35 { h.flow.pour(); noise("spa/sizzle", STONES, 9.0, 0.9 * set.sound, false); }
            if r.stay.step == Step::In { r.hold(); } let b = r.busy();
            match r.stay.tick(if view { dt.min(0.1) } else { 0.0 }, b, hit == 2) {
                Do::Enter => { r.begin(&set); let (p, _) = r.stay.of.spot(&set); match r.stay.of { Use::Pool(_) => { noise("spa/splash", p, 12.0, 0.7 * set.sound, false); } Use::Cold => { noise("spa/plunge", p, 12.0, 0.9 * set.sound, false); } Use::Rain(_) => { noise("home/shower_on", p, 10.0, 0.8 * set.sound, false); } Use::Juice => { noise("home/pour_1", p, 8.0, 0.7 * set.sound, false); } _ => {} } log(&format!("he uses {:?}", r.stay.of)); }
                Do::Again => { log(&format!("asked once more for {}", r.stay.of.act())); r.begin(&set); }
                Do::Leave => { log(&format!("he has had enough of {:?}, at it {b}", r.stay.of)); r.leave(); if matches!(r.stay.of, Use::Rain(_)) { noise("home/shower_off", r.stay.of.spot(&set).0, 10.0, 0.7 * set.sound, false); } if matches!(r.stay.of, Use::Juice) { noise("home/glass_1", ORDER, 8.0, 0.7 * set.sound, false); } }
                Do::Done => { after = Instant::now(); h.prompts.clear(); continue }
                Do::Nothing => {}
            }
            deaf(); wet(me, r.stay.of.wet(), r.stay.wet); let k = r.stay.dark(); if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k * 255.0) as u32) } } h.rest = Some(r);
        } else {
            let free = !gone && view && after.elapsed().as_millis() > 900 && !yes(ANY, &[me.0, me.1, 0]); let taken = |u: Use| h.souls.iter().any(|q| ROLES[q.i] == Role::Guest(u) && q.id != Id::default()); let u = if free { asks(feet, taken) } else { None };
            let want: Vec<(u8, String)> = u.map(|u| (1, u.say())).into_iter().collect(); if h.prompts.step(&want) == 1 { hit = 1; } if hit == 1 { if let Some(u) = asked.or(u) { h.prompts.clear(); h.rest = Some(Rest::new(u, me)); } }
            // the rain wets him also when he only stands in it
            for i in 0..3 { if w.rain[i] > 0.6 && (feet[0] - RAIN[i][0]).abs() < 0.5 && (10.6..11.6).contains(&feet[1]) { wet(me, 2.0, w.veil[i].max(0.35)); } }
        }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); let n = h.standing(); let fx = h.fx.id.iter().filter(|&&i| i != 0).count(); let s: Vec<String> = h.souls.iter().map(|q| format!("{:?}", q.life)).collect(); log(&format!("{n} pieces, {fx} jets, people {people} {s:?}, him {:.2} {:.2} {:.2}, rain {:?}, rest {:?}", feet[0], feet[1], feet[2], w.rain, h.rest.as_ref().map(|r| (r.stay.of, r.stay.step)))); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

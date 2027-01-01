//! LegendaryValet57: the drive before the grand entrance comes alive.
//!
//! Four fine cars of the game stand along the kerb under the canopy, two on each side of the carpet. They are there while the
//! player is within reach of the resort and go when he has left. Whoever gets into one may keep it: it is then the game's own
//! car again. At the valet's stand the small prompt in the corner offers to have a car brought round: the picture goes dark for a
//! moment, and a sports car waits before the doors with its engine running. The next call brings another model.
//! The plugin makes and removes only its own cars and changes no file.
#![no_std]
#![allow(non_snake_case)]
#[cfg(test)]
extern crate std;
use core::ffi::CStr;

const fn at(x: f32, d: f32, z: f32) -> Spot { Spot { x: -116.05 + 0.9396926 * x - 0.3420201 * d, y: 3119.125 - 0.3420201 * x - 0.9396926 * d, z } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot { pub x: f32, pub y: f32, pub z: f32 }
impl Spot { pub fn d2(self, o: Spot) -> f32 { (self.x - o.x) * (self.x - o.x) + (self.y - o.y) * (self.y - o.y) } }
/// Along the kerb, the building on the driver's right.
pub const ALONG: f32 = 4.363_323;
/// Its nose toward the house, as the cars on show stand in the marked bays of the court.
pub const TO_HOUSE: f32 = 2.792_527;
pub struct Bay { pub key: u64, pub at: Spot, pub way: f32 }
const LANE: f32 = -27.95;
pub const BAYS: [Bay; 12] = [
    Bay { key: 0xE35F_4C93_2B2E_9C3F, at: at(-14.5, LANE, 2.75), way: ALONG },  // windsor2, the open limousine
    Bay { key: 0x53A3_F4AE_497E_0C3B, at: at(-6.2, LANE, 2.75), way: ALONG },   // furia; the kerb's brass posts stand at x -16, -8, 0, 8 and 16: none before a driver's door (24 Dec 2026)
    Bay { key: 0xD97C_B42A_0C5C_C67D, at: at(5.8, LANE, 2.75), way: ALONG },    // paragon
    Bay { key: 0xDFED_AFE6_AF05_44CA, at: at(14.2, LANE, 2.75), way: ALONG },   // jubilee
    Bay { key: 0x9132_B1FA_6B15_6C7C, at: at(-42.5, -61.45, 3.10), way: TO_HOUSE },  // emerus, on show in the court (ARRIVAL-131); two of the seven marked bays there stay free for him
    Bay { key: 0xC5DF_EB18_0225_A12A, at: at(-38.9, -61.45, 3.01), way: TO_HOUSE },  // tempesta, on show in the court (ARRIVAL-131); two of the seven marked bays there stay free for him
    Bay { key: 0xE2DB_600C_92AC_9F01, at: at(-31.7, -61.45, 2.92), way: TO_HOUSE },  // zorrusso, on show in the court (ARRIVAL-131); two of the seven marked bays there stay free for him
    Bay { key: 0xF061_C096_18DF_81F2, at: at(-28.1, -61.45, 2.88), way: TO_HOUSE },  // comet7, on show in the court (ARRIVAL-131); two of the seven marked bays there stay free for him
    Bay { key: 0x4892_BE1F_9E76_DE37, at: at(-20.9, -61.45, 2.87), way: TO_HOUSE },  // banshee (the old coquette comes full of rust), on show in the court (ARRIVAL-131); two of the seven marked bays there stay free for him
    Bay { key: 0x910B_1F81_91B0_BE04, at: at(42.9, -40.85, 2.70), way: TO_HOUSE },   // jugular, a guest's car in the marked bays along the east drive
    Bay { key: 0xA018_97A6_CC17_886A, at: at(50.7, -40.85, 2.82), way: TO_HOUSE },   // toros, another one
    Bay { key: 0x973E_6181_F0D8_79DD, at: at(58.5, -40.85, 2.89), way: TO_HOUSE },   // tailgater2, a third
];
/// What the valet brings, one after the other: thrax, carbonizzare, infernus2, italirsx, coquette4, cheetah2, neon, schafter3.
pub const CALLS: [u64; 8] = [0x9861_6824_B640_027A, 0xAB50_F481_7420_4E80, 0x5416_13F9_417C_82BA, 0xFC18_EF4C_CE88_602D, 0x96F7_9E5E_3405_B7E9, 0xA7F6_AF9F_0637_077C, 0xE37C_F089_BDAF_E9F0, 0x503D_4B61_78ED_53FF];
pub const FRONT: Spot = at(-1.0, -31.4, 2.75);
/// Where he stands to speak with the valet, and how near.
pub const STAND: Spot = at(10.6, -25.25, 3.25);
pub const NEAR: f32 = 1.45;
pub const SITE: Spot = at(0.0, -28.0, 2.2);
pub const COME: f32 = 210.0;
pub const GO: f32 = 270.0;
/// Nearer than this a car may only appear where he does not look.
pub const PLAIN: f32 = 34.0;
/// A car that has been moved so far from its place is no longer the valet's.
pub const MOVED: f32 = 5.0;
pub const REFILL_MS: u32 = 180_000;
pub const OUT_MS: u32 = 350;
pub const DARK_MS: u32 = 1900;
pub const IN_MS: u32 = 600;
/// The game keeps a yard here, with road cones in it: one stood right inside the hall's open doors. Its cones are hidden from the
/// drive to the lobby.
pub const CONES: [u64; 9] = [0x3505FBFE0F42198F, 0x237A65B4760FE9FA, 0x036B1E8365AF9B3C, 0x084267254367D7AE, 0x123D45DDEF8C729E, 0x31AC414DE423DF90, 0xB4AD1980B0424D18, 0x6F3F4E2D25651FF1, 0x29E8FD2101CA5D3A];
pub const CONES_AT: Spot = at(0.0, -16.0, 3.0);
pub const CONES_R: f32 = 34.0;
/// One of the yard's street lamps stood in the casino, right before the wall behind the poker tables (seen 23 Dec 2026).
pub const LAMP: u64 = 0xF667188EF9B85261;
pub const LAMP_AT: Spot = at(90.7, 25.5, 7.0);
pub const LAMP_R: f32 = 8.0;
pub const WORDS: [&CStr; 2] = [c"Have a car brought round", c"Have another car brought round"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do { Nothing, Bring(usize), ClearAll }
/// Which bays are filled, and when an empty one may be filled again.
pub struct Plan { pub up: [bool; BAYS.len()], again: [u32; BAYS.len()], wait: [bool; BAYS.len()] }
impl Plan {
    pub const fn new() -> Self { Plan { up: [false; BAYS.len()], again: [0; BAYS.len()], wait: [false; BAYS.len()] } }
    /// `seen(i)`: he could see the bay now.
    pub fn step(&mut self, eye: Option<Spot>, now: u32, seen: impl Fn(usize) -> bool) -> Do {
        let Some(p) = eye else { return Do::Nothing };
        let away = p.d2(SITE);
        if away > GO * GO { self.wait = [false; BAYS.len()]; return if self.up.iter().any(|&u| u) { Do::ClearAll } else { Do::Nothing }; }
        if away > COME * COME { return Do::Nothing; }
        for i in 0..BAYS.len() {
            if self.up[i] || self.wait[i] && now.wrapping_sub(self.again[i]) > 0x8000_0000 { continue; }
            let r = p.d2(BAYS[i].at);
            if r > PLAIN * PLAIN || r > 7.0 * 7.0 && !seen(i) { return Do::Bring(i); }
        }
        Do::Nothing
    }
    pub fn brought(&mut self, i: usize, ok: bool, now: u32) { self.up[i] = ok; if !ok { self.later(i, now, 15_000); } }
    /// Taken or gone: the bay stays empty for a while.
    pub fn later(&mut self, i: usize, now: u32, ms: u32) { self.up[i] = false; self.wait[i] = true; self.again[i] = now.wrapping_add(ms); }
    pub fn cleared(&mut self) { *self = Plan::new(); }
}
/// The moment in the dark while the car is fetched.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step { Idle, Dark(u8), Fetch, Done }
pub struct Fetch { since: Option<u32>, fetched: bool }
impl Fetch {
    pub const fn new() -> Self { Fetch { since: None, fetched: false } }
    pub fn busy(&self) -> bool { self.since.is_some() }
    pub fn begin(&mut self, now: u32) { if self.since.is_none() { self.since = Some(now); self.fetched = false; } }
    pub fn step(&mut self, now: u32) -> Step {
        let Some(s) = self.since else { return Step::Idle };
        let t = now.wrapping_sub(s);
        if t < OUT_MS { return Step::Dark((255 * t / OUT_MS) as u8); }
        if !self.fetched { self.fetched = true; return Step::Fetch; }
        if t < OUT_MS + DARK_MS { return Step::Dark(255); }
        let k = t - OUT_MS - DARK_MS;
        if k < IN_MS { return Step::Dark((255 * (IN_MS - k) / IN_MS) as u8); }
        self.since = None;
        Step::Done
    }
}
pub fn at_stand(p: Spot) -> bool { p.d2(STAND) < NEAR * NEAR && (p.z - STAND.z).abs() < 1.2 }

#[cfg(not(test))] #[path = "../common/ask.rs"] mod ask;
#[cfg(not(test))]
mod game {
    use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
    use super::*;
    use core::ffi::{c_char, c_void};
    use core::sync::atomic::{AtomicBool, Ordering::*};
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point { x: f32, y: f32, z: f32, w: f32 }
    #[repr(C, align(16))]
    #[derive(Clone, Copy)]
    struct Car([u64; 2]);
    const NONE: [u64; 2] = [0, 0];
    #[link(name = "ViceHook", kind = "raw-dylib")]
    extern "C" {
        fn scriptRegister(module: *mut c_void, entry: extern "C" fn());
        fn scriptUnregister(module: *mut c_void);
        fn scriptWait(ms: u32);
        fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
        fn getGameVersion() -> u32;
        fn getHookVersion() -> u32;
        fn eventEmit(name: *const c_char, json: *const c_char) -> i32;
        fn logLine(line: *const c_char);
 
        fn drawRect(x: f32, y: f32, w: f32, h: f32, rgba: u32);
        fn drawText(text: *const c_char, x: f32, y: f32, size: f32, rgba: u32, align: i32);
        fn spawnVehicle(key: u64, p: Point, heading: f32, out: *mut Car) -> i32;
        fn nativeExists(id: u64) -> i32;
        fn nativeInit(id: u64);
        fn nativePush64(value: u64);
        fn nativeCall() -> *const u64;
    }
    const PLAYER_PED_ID: u64 = 0x6471F11FF69D8A77;
    const GET_ENTITY_COORDS: u64 = 0x6C660BB25792A0F9;
    const GET_GAME_TIMER: u64 = 0x582C0998B0981713;
    const IS_PED_IN_ANY_VEHICLE: u64 = 0xE2DA35F466854298;
    const IS_PED_IN_VEHICLE: u64 = 0xD86446245C11B5F8;
    const IS_ENTITY_DEAD: u64 = 0x18AFB44582A4E077;
    const EXISTS: u64 = 0xD1F0E9882BD42914;
    const MISSION: u64 = 0xF7D1A79123E63D77;
    const DELETE_VEHICLE: u64 = 0x73B58F071DF56F62;
    const LET_GO: u64 = 0xBE729DC69D64058B;
    const ON_GROUND: u64 = 0xFE1F80AD8D9CCCDA;
    const DIRT: u64 = 0x116EA2F58A73CB9F;
    const ENGINE: u64 = 0x3465D18749B305EB;
    const DOORS: u64 = 0xF8A2AA2669087595;
    const HIS: u64 = 0x12C6863A44A5C057;
    const STOLEN: u64 = 0x200DA36593CD037E;
    const SPHERE: u64 = 0x05D67639D16BE4A0;
    const MODEL_HIDE: u64 = 0x65554E822EC9F6F5; // CREATE_MODEL_HIDE_EXCLUDING_SCRIPT_OBJECTS
    const MODEL_SHOW: u64 = 0x8909DEC5C0C7567A; // REMOVE_MODEL_HIDE
    const NATIVES: [u64; 17] = [PLAYER_PED_ID, GET_ENTITY_COORDS, GET_GAME_TIMER, IS_PED_IN_ANY_VEHICLE, IS_PED_IN_VEHICLE, IS_ENTITY_DEAD, EXISTS, MISSION, DELETE_VEHICLE, LET_GO, ON_GROUND, DIRT, ENGINE, DOORS, HIS, STOLEN, SPHERE];
    static mut MODULE: *mut c_void = core::ptr::null_mut();
    static STOP: AtomicBool = AtomicBool::new(false);
    fn log(s: &CStr) { unsafe { logLine(s.as_ptr()) } }
    fn cells<const K: usize>(id: u64, args: &[u64]) -> Option<[u64; K]> {
        unsafe { nativeInit(id); for &a in args { nativePush64(a); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; K]>().read_unaligned()) } }
    }
    fn yes(id: u64, args: &[u64]) -> bool { cells::<1>(id, args).map_or(false, |[r]| r & 0xFF != 0) }
    fn place(e: [u64; 2]) -> Option<Spot> {
        cells::<2>(GET_ENTITY_COORDS, &[e[0], e[1], 0]).map(|v| { let p: Point = unsafe { core::mem::transmute(v) }; Spot { x: p.x, y: p.y, z: p.z } }).filter(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
    }
    fn seen(s: Spot) -> bool { let v: [u64; 2] = unsafe { core::mem::transmute(Point { x: s.x, y: s.y, z: s.z + 0.2, w: 0.0 }) }; !cells::<1>(SPHERE, &[v[0], v[1], 2.9f32.to_bits() as u64]).map_or(false, |[r]| r & 0xFF == 0) }
    /// May wait for frames while the model comes.
    fn make(key: u64, s: Spot, way: f32) -> [u64; 2] {
        let mut c = Car(NONE);
        let ok = unsafe { spawnVehicle(key, Point { x: s.x, y: s.y, z: s.z, w: 0.0 }, way, &mut c) };
        let e = c.0;
        if ok == 0 || e == NONE { return NONE; }
        cells::<1>(MISSION, &[e[0], e[1], 1, 1]);
        cells::<1>(ON_GROUND, &[e[0], e[1], 1, 0, 0]);
        cells::<1>(DIRT, &[e[0], e[1], 0]);
        cells::<1>(DOORS, &[e[0], e[1], 1]);
        his(e);
        e
    }
    fn delete(e: [u64; 2]) { if e != NONE && yes(EXISTS, &e) { let mut c = Car(e); cells::<1>(DELETE_VEHICLE, &[core::ptr::addr_of_mut!(c) as u64]); } }
    fn let_go(e: [u64; 2]) { if e != NONE && yes(EXISTS, &e) { let mut c = Car(e); cells::<1>(LET_GO, &[core::ptr::addr_of_mut!(c) as u64]); } }
    fn his(e: [u64; 2]) { cells::<1>(HIS, &[e[0], e[1], 1]); cells::<1>(STOLEN, &[e[0], e[1], 0]); keyless(e); }
    /// Newer cars come with two locks ("Clone Key", "security features that you can't bypass yet") and with a tracker that brings the police after a minute, wherever he drives (seen 24 Dec 2026): both go. A tracker is a part like a rim; the game may fit it a moment after the car has come, so this is asked more than once.
    fn keyless(e: [u64; 2]) { cells::<1>(0xE0EF_4FFB_6A7C_23C7, &[e[0], e[1], 0]); cells::<1>(0xEF71_85CF_3B34_C7C6, &[e[0], e[1], 0]); for part in [0x8BC8_BE8Du64, 0x3A40_2C7E, 0xBCD8_A25F, 0x6CFD_DD3E, 0x2147_F71C, 0x8C57_0222] { cells::<1>(0xBAF4_5734_DD93_7C4E, &[e[0], e[1], part]); } }
    fn cones(gone: bool) {
        let v: [u64; 2] = unsafe { core::mem::transmute(Point { x: CONES_AT.x, y: CONES_AT.y, z: CONES_AT.z, w: 0.0 }) };
        let id = if gone { MODEL_HIDE } else { MODEL_SHOW };
        if unsafe { nativeExists(id) } == 0 { return; }
        for k in CONES { cells::<1>(id, &[v[0], v[1], CONES_R.to_bits() as u64, k, gone as u64]); }
        let v: [u64; 2] = unsafe { core::mem::transmute(Point { x: LAMP_AT.x, y: LAMP_AT.y, z: LAMP_AT.z, w: 0.0 }) };
        cells::<1>(id, &[v[0], v[1], LAMP_R.to_bits() as u64, LAMP, gone as u64]);
    }
    extern "C" fn unload() { STOP.store(true, Release); }
    extern "C" fn entry() {
        unsafe {
            unloadHandlerRegister(MODULE, unload);
            if getGameVersion() != 1794606036 || getHookVersion() < 0x001000 || NATIVES.iter().any(|&n| nativeExists(n) == 0) { log(c"LegendaryValet57 inactive: needs game build 1.0.2.1 and ViceHook 0.16.0 or later"); return; }
        }
        log(c"LegendaryValet57 ready: four cars at the kerb, the valet brings one on request");
        let mut plan = Plan::new();
        let mut cars = [NONE; BAYS.len()];
        let mut warm = [false; BAYS.len()];
        let mut called = NONE;
        let mut next = 0usize;
        let mut fetch = Fetch::new();
        let mut prompt: Option<(usize, i32)> = None;
        let mut looked = 0u32;
        let mut swept = false;
        loop {
            let me = cells::<2>(PLAYER_PED_ID, &[]).unwrap_or(NONE);
            let p = if me == NONE { None } else { place(me) };
            let close = p.is_some_and(|p| p.d2(STAND) < 12.0 * 12.0);
            unsafe { scriptWait(if fetch.busy() || prompt.is_some() { 0 } else if close { 60 } else if p.is_some_and(|p| p.d2(SITE) < GO * GO) { 220 } else { 900 }); }
            if STOP.load(Acquire) {
                if let Some((_, id)) = prompt { unsafe { hudPromptDelete(id); } }
                for e in cars { delete(e); }
                if swept { cones(false); }
                let_go(called);
                return;
            }
            let now = cells::<1>(GET_GAME_TIMER, &[]).map_or(0, |[t]| t as u32);
            if !swept && p.is_some_and(|p| p.d2(SITE) < GO * GO) { swept = true; cones(true); }
            // ---- the call
            let speak = p.is_some_and(at_stand) && !fetch.busy() && !yes(IS_PED_IN_ANY_VEHICLE, &[me[0], me[1], 0, 0, 0]) && !yes(IS_ENTITY_DEAD, &me);
            if let Some((_, id)) = prompt { if unsafe { hudPromptPressed(id) } != 0 { fetch.begin(now); unsafe { eventEmit(c"legendary.valet".as_ptr(), c"{\"called\":1}".as_ptr()); } } }
            let want = if speak && !fetch.busy() { Some((called != NONE) as usize) } else { None };
            if prompt.map(|(w, _)| w) != want {
                if let Some((_, id)) = prompt.take() { unsafe { hudPromptDelete(id); } }
                if let Some(w) = want { let id = unsafe { hudPrompt(WORDS[w].as_ptr()) }; if id > 0 { prompt = Some((w, id)); } }
            }
            match fetch.step(now) {
                Step::Dark(a) => unsafe {
                    drawRect(0.0, 0.0, 1.0, 1.0, a.max(1) as u32);
                    if a == 255 { drawRect(0.42, 0.470, 0.16, 0.0015, 0xCEA768FF); drawText(c"YOUR CAR IS BEING BROUGHT ROUND".as_ptr(), 0.5, 0.485, 0.020, 0xF4CE89FF, 1); drawRect(0.42, 0.522, 0.16, 0.0015, 0xCEA768FF); drawText(c"LEGENDARY VALET".as_ptr(), 0.5, 0.534, 0.013, 0xA88A5AFF, 1); }
                },
                Step::Fetch => {
                    unsafe { drawRect(0.0, 0.0, 1.0, 1.0, 0x0000_00FF); }
                    // one that still stands before the doors goes back; one he has driven off is his
                    if called != NONE { if place(called).is_some_and(|q| q.d2(FRONT) < 6.0 * 6.0) { delete(called) } else { let_go(called) } }
                    called = make(CALLS[next % CALLS.len()], FRONT, ALONG);
                    next += 1;
                    if called != NONE { his(called); cells::<1>(ENGINE, &[called[0], called[1], 1, 1, 0]); log(c"LegendaryValet57 a car stands before the doors"); } else { log(c"LegendaryValet57 the game refused the car"); }
                }
                Step::Idle | Step::Done => {}
            }
            if fetch.busy() || now.wrapping_sub(looked) < 200 { continue; }
            looked = now;
            // ---- the cars at the kerb
            for i in 0..BAYS.len() {
                let e = cars[i];
                if e == NONE { continue; }
                if !yes(EXISTS, &e) { cars[i] = NONE; plan.later(i, now, REFILL_MS); continue; }
                // The finest cars keep their engine off for him early in the story ("security features that you can't bypass yet", seen
                // 24 Dec 2026), but not when it runs already: the valet starts it as he comes up to the car, and turns it off again.
                let near = p.is_some_and(|p| p.d2(BAYS[i].at) < if warm[i] { 6.5 * 6.5 } else { 3.6 * 3.6 });
                if near != warm[i] { warm[i] = near; if near { keyless(e); } cells::<1>(ENGINE, &[e[0], e[1], near as u64, 1, 0]); }
                let took = yes(IS_PED_IN_VEHICLE, &[me[0], me[1], e[0], e[1], 0, 0, 0]);
                if took || place(e).is_some_and(|q| q.d2(BAYS[i].at) > MOVED * MOVED) { if took { his(e); } let_go(e); cars[i] = NONE; plan.later(i, now, REFILL_MS); log(c"LegendaryValet57 a car has left its bay"); }
            }
            if called != NONE && (!yes(EXISTS, &called) || place(called).is_some_and(|q| q.d2(FRONT) > 60.0 * 60.0)) { let_go(called); called = NONE; }
            match plan.step(p, now, |i| seen(BAYS[i].at)) {
                Do::Nothing => {}
                Do::Bring(i) => { let e = make(BAYS[i].key, BAYS[i].at, BAYS[i].way); cars[i] = e; warm[i] = false; plan.brought(i, e != NONE, now); log(if e != NONE { c"LegendaryValet57 a car is in its bay" } else { c"LegendaryValet57 a bay stays empty for now" }); }
                Do::ClearAll => { for e in cars.iter_mut() { delete(*e); *e = NONE; } plan.cleared(); }
            }
        }
    }
    #[no_mangle]
    pub extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
        unsafe { match reason { 1 => { MODULE = module; scriptRegister(module, entry) } 0 => scriptUnregister(module), _ => {} } }
        1
    }
    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! { loop { unsafe { scriptWait(60_000); } } }
    #[no_mangle]
    pub static _fltused: i32 = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::*;
    fn from(d: f32) -> Option<Spot> { Some(at(0.0, -28.0 - d, 2.2)) }
    fn fill(p: &mut Plan, eye: Option<Spot>, now: u32) -> usize { let mut n = 0; while let Do::Bring(i) = p.step(eye, now, |_| true) { p.brought(i, true, now); n += 1; } n }
    #[test] fn four_cars_come_from_afar_and_go_when_he_has_left() {
        let mut p = Plan::new(); assert_eq!(p.step(None, 5, |_| false), Do::Nothing); assert_eq!(fill(&mut p, from(300.0), 10), 0); assert_eq!(fill(&mut p, from(150.0), 10), BAYS.len()); assert_eq!(fill(&mut p, from(150.0), 20), 0);
        assert_eq!(p.step(from(240.0), 30, |_| true), Do::Nothing); assert_eq!(p.step(from(280.0), 40, |_| true), Do::ClearAll); p.cleared(); assert_eq!(p.step(from(280.0), 50, |_| true), Do::Nothing);
    }
    #[test] fn none_appears_before_his_eyes() {
        let mut p = Plan::new(); let here = Some(at(0.0, -24.0, 3.3)); assert!(matches!(p.step(here, 1, |_| true), Do::Bring(i) if i >= 4)); for i in 4..BAYS.len() { p.brought(i, true, 1); }      // the cars on show stand far enough off
        assert_eq!(p.step(here, 1, |_| true), Do::Nothing); assert_eq!(p.step(here, 1, |i| i == 2), Do::Bring(0)); p.brought(0, true, 1); p.brought(1, true, 1); assert_eq!(p.step(here, 2, |i| i == 2), Do::Bring(3));
        let beside = Some(BAYS[2].at); p.brought(3, true, 1); assert_eq!(p.step(beside, 2, |_| false), Do::Nothing);
    }
    #[test] fn a_taken_car_is_replaced_later() {
        let mut p = Plan::new(); fill(&mut p, from(100.0), 1000); p.later(1, 1000, REFILL_MS); assert_eq!(p.step(from(100.0), 60_000, |_| false), Do::Nothing); assert_eq!(p.step(from(100.0), 1001 + REFILL_MS, |_| false), Do::Bring(1));
        let mut q = Plan::new(); for i in 4..BAYS.len() { q.brought(i, true, 0); } q.brought(0, false, u32::MAX - 5000); q.brought(1, true, 0); q.brought(2, true, 0); q.brought(3, true, 0); assert_eq!(q.step(from(100.0), u32::MAX, |_| false), Do::Nothing); assert_eq!(q.step(from(100.0), 10_001, |_| false), Do::Bring(0));
    }
    #[test] fn the_dark_moment() {
        let mut f = Fetch::new(); assert_eq!(f.step(5), Step::Idle); f.begin(1000); assert!(f.busy()); assert_eq!(f.step(1000), Step::Dark(0)); assert!(matches!(f.step(1300), Step::Dark(a) if a > 200)); assert_eq!(f.step(1360), Step::Fetch); assert_eq!(f.step(1361), Step::Dark(255));
        assert_eq!(f.step(1000 + OUT_MS + DARK_MS - 1), Step::Dark(255)); assert!(matches!(f.step(1000 + OUT_MS + DARK_MS + IN_MS / 2), Step::Dark(a) if a > 100 && a < 150)); assert_eq!(f.step(1000 + OUT_MS + DARK_MS + IN_MS), Step::Done); assert!(!f.busy());
        // a long hitch while the car is made does not lose the car
        f.begin(9000); f.step(9100); assert_eq!(f.step(14_000), Step::Fetch); assert_eq!(f.step(14_016), Step::Done);
    }
    #[test] fn places_do_not_touch() {
        for (i, a) in BAYS.iter().enumerate() { assert!(a.at.d2(FRONT) > 5.6 * 5.6, "{i}"); for b in &BAYS[..i] { assert!(a.at.d2(b.at) > 3.4 * 3.4, "{i}"); } }
        assert!(at_stand(STAND)); assert!(!at_stand(FRONT)); let mut k = CALLS.to_vec(); k.extend(BAYS.iter().map(|b| b.key)); let n = k.len(); k.sort(); k.dedup(); assert_eq!(k.len(), n);
    }
}

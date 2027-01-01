//! LegendaryCabinets49: the resort's 192 slot cabinets and the Amethyst Crown carousel (Marquee-Cabinets-49).
//!
//! The cabinets are models of our own, and the game shows the pictures of such models only on script objects (see
//! LegendaryArt41). So each one is put up as a still, untouchable object when the player comes near, the nearest first, and
//! taken away when he is far. The map's own collision stays as it is; the old stand-in bodies are cut out of the map's models.
#![no_std]
#![allow(non_snake_case)]
#[cfg(test)]
extern crate std;

pub struct Item { pub name: &'static [u8], pub model: usize, pub x: f32, pub y: f32, pub z: f32, pub heading: f32 }
include!("items.rs");
pub const N: usize = ITEMS.len();
pub const M: usize = MODELS.len();
/// How near (metres) the player has to be to a piece for it to come, and how far for it to go; how far it is seen.
pub const COME: f32 = 95.0;
pub const GO: f32 = 125.0;
pub const LOD: u32 = 90;
/// The models are asked for from here on, so that they are in memory when he comes in.
pub const ASK: f32 = 220.0;
/// The player has to have been near this long before the first piece: the game is busy reading the area in.
pub const SETTLE_MS: u32 = 1500;
pub const RETRY_MS: u32 = 5000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do { Nothing, Place(usize), Remove(usize) }

/// What to do next. All decisions are here, so they can be tested without the game.
pub struct Plan { near_since: Option<u32>, pub up: [bool; N], tries: [u8; N], next_try: [u32; N] }
fn d2(i: usize, p: [f32; 3]) -> f32 { let t = &ITEMS[i]; let (a, b, c) = (t.x - p[0], t.y - p[1], t.z - p[2]); a * a + b * b + c * c }
/// How far (squared) the nearest piece is.
pub fn nearest(p: [f32; 3]) -> f32 { (0..N).map(|i| d2(i, p)).fold(f32::MAX, f32::min) }
impl Plan {
    pub const fn new() -> Self { Plan { near_since: None, up: [false; N], tries: [0; N], next_try: [0; N] } }
    pub fn count(&self) -> usize { self.up.iter().filter(|&&u| u).count() }
    /// `pos`: where the player is, None when the game gives none. `in_memory`: whether a model is there already.
    pub fn step(&mut self, pos: Option<[f32; 3]>, in_memory: &dyn Fn(usize) -> bool, now: u32) -> Do {
        let Some(p) = pos else { return Do::Nothing };
        for i in 0..N { if self.up[i] && d2(i, p) > GO * GO { return Do::Remove(i); } }
        let mut best = (COME * COME, N);
        for i in 0..N {
            if self.up[i] || (self.tries[i] != 0 && now.wrapping_sub(self.next_try[i]) >= 0x8000_0000) { continue; }
            let d = d2(i, p);
            if d < best.0 && in_memory(ITEMS[i].model) { best = (d, i); }
        }
        if best.1 == N { if nearest(p) > GO * GO { self.near_since = None; } return Do::Nothing; }
        let since = *self.near_since.get_or_insert(now);
        if now.wrapping_sub(since) < SETTLE_MS { return Do::Nothing; }
        Do::Place(best.1)
    }
    pub fn placed(&mut self, i: usize, ok: bool, now: u32) {
        self.up[i] = ok;
        self.tries[i] = if ok { 0 } else { (self.tries[i] + 1).min(6) };
        self.next_try[i] = now.wrapping_add(RETRY_MS * self.tries[i] as u32);
    }
    pub fn removed(&mut self, i: usize) { self.up[i] = false; self.tries[i] = 0; }
}

/// One line for ViceHook.log.
pub struct Line { b: [u8; 200], n: usize }
impl Line {
    pub const fn new() -> Self { Line { b: [0; 200], n: 0 } }
    pub fn text(mut self, s: &[u8]) -> Self { for &c in s { if self.n < 199 { self.b[self.n] = c; self.n += 1; } } self }
    pub fn num(self, mut v: u32) -> Self {
        let mut d = [0u8; 10]; let mut k = 10;
        loop { k -= 1; d[k] = b'0' + (v % 10) as u8; v /= 10; if v == 0 { break; } }
        self.text(&d[k..])
    }
    pub fn ptr(&self) -> *const core::ffi::c_char { self.b.as_ptr().cast() }
    pub fn bytes(&self) -> &[u8] { &self.b[..self.n] }
}

#[cfg(not(test))]
mod game {
    use super::*;
    use core::ffi::{c_char, c_void};
    use core::sync::atomic::{AtomicBool, Ordering};

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Point { x: f32, y: f32, z: f32, w: f32 }
    type Entity = [u64; 2];
    const NONE: Entity = [0, 0];

    #[link(name = "ViceHook", kind = "raw-dylib")]
    extern "C" {
        fn scriptRegister(module: *mut c_void, entry: extern "C" fn());
        fn scriptUnregister(module: *mut c_void);
        fn scriptWait(ms: u32);
        fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
        fn getGameVersion() -> u32;
        fn getHookVersion() -> u32;
        fn getHookFeature(name: *const c_char) -> i32;
        fn logLine(line: *const c_char);
        fn nativeExists(id: u64) -> i32;
        fn nativeInit(id: u64);
        fn nativePush64(value: u64);
        fn nativeCall() -> *const u64;
        fn spawnObject(model: u64, pos: Point, out: *mut Entity) -> i32;
        fn worldGetAll(kind: i32, out: *mut Entity, cap: i32) -> i32;
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    extern "system" { fn QueryPerformanceCounter(t: *mut i64) -> i32; fn QueryPerformanceFrequency(t: *mut i64) -> i32; }

    // Ids from ViceHook's sdk/inc/natives.h.
    const PLAYER_PED_ID: u64 = 0x6471F11FF69D8A77;
    const GET_ENTITY_COORDS: u64 = 0x6C660BB25792A0F9;
    const GET_GAME_TIMER: u64 = 0x582C0998B0981713;
    const DOES_ENTITY_EXIST: u64 = 0xD1F0E9882BD42914;
    const GET_ENTITY_MODEL: u64 = 0x6DEF2C9A2589560C;
    const DELETE_ENTITY: u64 = 0x42E65B68B32C7387;
    const SET_ENTITY_COORDS_NO_OFFSET: u64 = 0x53E25C7ADC65CCAE;
    const SET_ENTITY_HEADING: u64 = 0xBA3B9AE430D463F9;
    const FREEZE_ENTITY_POSITION: u64 = 0x294E68AB82610485;
    const SET_ENTITY_COLLISION: u64 = 0xF6BAC47309907DF6;
    const SET_ENTITY_LOD_DIST: u64 = 0x58378840A04BF80F;
    const SET_ENTITY_AS_MISSION_ENTITY: u64 = 0xF7D1A79123E63D77;
    const IS_MODEL_IN_CDIMAGE: u64 = 0x8E930071290C4928;
    const IS_MODEL_VALID: u64 = 0xF848F103C6D37271;
    const REQUEST_MODEL: u64 = 0x9DB903CF05D701C5;
    const HAS_MODEL_LOADED: u64 = 0x622A2E49ED7C4747;
    const LET_GO: u64 = 0xD742B065B5269106; // SET_MODEL_AS_NO_LONGER_NEEDED
    const NATIVES: [u64; 17] = [LET_GO, REQUEST_MODEL, HAS_MODEL_LOADED, IS_MODEL_IN_CDIMAGE, IS_MODEL_VALID, PLAYER_PED_ID, GET_ENTITY_COORDS, GET_GAME_TIMER, DOES_ENTITY_EXIST, GET_ENTITY_MODEL, DELETE_ENTITY,
        SET_ENTITY_COORDS_NO_OFFSET, SET_ENTITY_HEADING, FREEZE_ENTITY_POSITION, SET_ENTITY_COLLISION, SET_ENTITY_LOD_DIST, SET_ENTITY_AS_MISSION_ENTITY];
    const GAME_BUILD: u32 = 1794606036; // Xbox Series 1.0.2.1
    const HOOK_MIN: u32 = 0x001000; // ViceHook 0.16.0
    const WORLD_OBJECTS: i32 = 2;
    /// A turn stops putting up cabinets after this long.
    const TURN_US: i64 = 2500;

    static mut MODULE: *mut c_void = core::ptr::null_mut();
    static STOP: AtomicBool = AtomicBool::new(false);
    static mut SWEEP: [Entity; 8192] = [NONE; 8192];

    fn log(l: Line) { unsafe { logLine(l.ptr()) } }
    fn micros() -> i64 { let (mut t, mut f) = (0i64, 0i64); unsafe { QueryPerformanceCounter(&mut t); QueryPerformanceFrequency(&mut f); } if f > 0 { (t / f) * 1_000_000 + (t % f) * 1_000_000 / f } else { 0 } }
    unsafe fn send(id: u64, args: &[u64]) -> *const u64 { nativeInit(id); for &a in args { nativePush64(a); } nativeCall() }
    fn cells<const K: usize>(id: u64, args: &[u64]) -> Option<[u64; K]> {
        unsafe { let p = send(id, args); if p.is_null() { None } else { Some(p.cast::<[u64; K]>().read_unaligned()) } }
    }
    fn yes(id: u64, args: &[u64]) -> bool { cells::<1>(id, args).map_or(false, |[r]| r & 0xFF != 0) }
    fn timer() -> u32 { cells::<1>(GET_GAME_TIMER, &[]).map_or(0, |[t]| t as u32) }
    fn coords(e: Entity) -> Option<[f32; 3]> {
        if e == NONE { return None; }
        let v = cells::<2>(GET_ENTITY_COORDS, &[e[0], e[1], 0])?;
        let p: Point = unsafe { core::mem::transmute(v) };
        if p.x.is_finite() && p.y.is_finite() && p.z.is_finite() { Some([p.x, p.y, p.z]) } else { None }
    }
    fn player() -> Option<[f32; 3]> { coords(cells::<2>(PLAYER_PED_ID, &[])?) }
    fn delete(e: Entity) { let mut e = e; unsafe { send(DELETE_ENTITY, &[core::ptr::addr_of_mut!(e) as u64]); } }
    fn place(i: usize) -> Entity {
        let t = &ITEMS[i];
        let at = Point { x: t.x, y: t.y, z: t.z, w: 0.0 };
        let mut e = NONE;
        unsafe {
            if spawnObject(MODELS[t.model], at, &mut e) == 0 || e == NONE { return NONE; }
            let v: [u64; 2] = core::mem::transmute(at);
            send(SET_ENTITY_COLLISION, &[e[0], e[1], 0, 0, 0]);
            send(FREEZE_ENTITY_POSITION, &[e[0], e[1], 1]);
            send(SET_ENTITY_COORDS_NO_OFFSET, &[e[0], e[1], v[0], v[1], 0, 0, 0, (-1.0f32).to_bits() as u64]);
            send(SET_ENTITY_HEADING, &[e[0], e[1], t.heading.to_bits() as u64]);
            send(SET_ENTITY_LOD_DIST, &[e[0], e[1], LOD as u64]);
            send(SET_ENTITY_AS_MISSION_ENTITY, &[e[0], e[1], 1, 1]);
        }
        e
    }
    /// Pieces an earlier load of this plugin left behind: our models, exactly on one of the places.
    fn sweep() -> u32 {
        let all = unsafe { &mut *core::ptr::addr_of_mut!(SWEEP) };
        let n = unsafe { worldGetAll(WORLD_OBJECTS, all.as_mut_ptr(), all.len() as i32) };
        let mut gone = 0;
        for &e in all.iter().take(n.max(0) as usize) {
            let Some(p) = coords(e) else { continue };
            // two machines back to back share one place
            let here = |t: &&Item| (t.x - p[0]) * (t.x - p[0]) + (t.y - p[1]) * (t.y - p[1]) + (t.z - p[2]) * (t.z - p[2]) < 0.03 * 0.03;
            if !ITEMS.iter().any(|t| here(&t)) { continue; }
            let Some([k]) = cells::<1>(GET_ENTITY_MODEL, &[e[0], e[1]]) else { continue };
            if ITEMS.iter().any(|t| here(&t) && MODELS[t.model] == k) { delete(e); gone += 1; }
        }
        gone
    }
    fn ready() -> bool {
        unsafe {
            if getGameVersion() != GAME_BUILD || getHookVersion() < HOOK_MIN { log(Line::new().text(b"LegendaryCabinets49 inactive: needs game build 1.0.2.1 and ViceHook 0.16.0 or later")); return false; }
            if NATIVES.iter().any(|&n| nativeExists(n) == 0) { log(Line::new().text(b"LegendaryCabinets49 inactive: a game function it needs is missing")); return false; }
            for _ in 0..60 {
                if getHookFeature(b"spawnObject\0".as_ptr().cast()) == 1 && getHookFeature(b"worldGetAll\0".as_ptr().cast()) == 1 { return true; }
                scriptWait(1000);
            }
        }
        log(Line::new().text(b"LegendaryCabinets49 inactive: objects can't be made in this game"));
        false
    }

    static mut PLAN: Plan = Plan::new();
    extern "C" fn unload() { STOP.store(true, Ordering::Relaxed); }
    extern "C" fn entry() {
        unsafe { unloadHandlerRegister(MODULE, unload); }
        if !ready() { return; }
        log(Line::new().text(b"LegendaryCabinets49 ready: ").num(N as u32).text(b" pieces, ").num(M as u32).text(b" models"));
        let plan = unsafe { &mut *core::ptr::addr_of_mut!(PLAN) };
        *plan = Plan::new();
        let mut e = [NONE; N];
        let (mut have, mut asked) = ([false; M], false);
        let (mut swept, mut turn, mut told, mut began, mut worst) = (false, 0usize, 0usize, 0u32, 0i64);
        loop {
            unsafe { scriptWait(if asked && plan.count() < N { 0 } else { 250 }); }
            if STOP.load(Ordering::Relaxed) {
                for x in e { if x != NONE { delete(x); } }
                if asked { for k in MODELS { unsafe { send(LET_GO, &[k]); } } }
                return;
            }
            let now = timer();
            let pos = player();
            let Some(p) = pos else { continue };
            let near = nearest(p);
            if near < ASK * ASK && have != [true; M] {
                asked = true;
                for (i, &k) in MODELS.iter().enumerate() {
                    if have[i] { continue; }
                    if yes(HAS_MODEL_LOADED, &[k]) { have[i] = true; }
                    else if yes(IS_MODEL_IN_CDIMAGE, &[k]) && yes(IS_MODEL_VALID, &[k]) { unsafe { send(REQUEST_MODEL, &[k, 0]); } }
                }
            }
            if asked && near > (ASK + 60.0) * (ASK + 60.0) && plan.count() == 0 {
                asked = false; have = [false; M]; told = 0;
                for k in MODELS { unsafe { send(LET_GO, &[k]); } }
            }
            // one piece a turn is checked, so nothing here costs a frame anything
            turn = (turn + 1) % N;
            if plan.up[turn] && !yes(DOES_ENTITY_EXIST, &[e[turn][0], e[turn][1]]) { e[turn] = NONE; plan.placed(turn, false, now); log(Line::new().text(b"LegendaryCabinets49 the game removed ").text(ITEMS[turn].name)); }
            let start = micros();
            for _ in 0..8 {
                match plan.step(pos, &|m| have[m], now) {
                    Do::Nothing => break,
                    Do::Remove(i) => { delete(e[i]); e[i] = NONE; plan.removed(i); told = 0; }
                    Do::Place(i) => {
                        if !swept { swept = true; let n = sweep(); if n > 0 { log(Line::new().text(b"LegendaryCabinets49 removed ").num(n).text(b" pieces of an earlier load")); } break; }
                        if told == 0 { told = 1; began = now; }
                        e[i] = place(i);
                        plan.placed(i, e[i] != NONE, now);
                        if e[i] == NONE { log(Line::new().text(b"LegendaryCabinets49 not placed: ").text(ITEMS[i].name)); }
                        if plan.count() == N && told < 2 { told = 2; log(Line::new().text(b"LegendaryCabinets49 all ").num(N as u32).text(b" pieces up in ").num(now.wrapping_sub(began)).text(b" ms, longest turn ").num(worst.max(micros() - start) as u32).text(b" us")); }
                    }
                }
                if micros() - start > TURN_US { break; }
            }
            worst = worst.max(micros() - start);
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
    const CASINO: [f32; 3] = [-55.0, 3095.0, 8.0];
    fn away(d: f32) -> [f32; 3] { [CASINO[0] - d, CASINO[1], 8.0] }
    fn run(p: &mut Plan, pos: [f32; 3], now: &mut u32, turns: usize, there: &dyn Fn(usize) -> bool) -> Vec<Do> {
        let mut v = Vec::new();
        for _ in 0..turns { *now = now.wrapping_add(16); let d = p.step(Some(pos), there, *now); match d { Do::Place(i) => p.placed(i, true, *now), Do::Remove(i) => p.removed(i), Do::Nothing => continue } v.push(d); }
        v
    }
    #[test] fn the_table_is_sane() {
        assert_eq!((N, M), (202, 59)); // three of them in the penthouse
        for (i, a) in ITEMS.iter().enumerate() {
            assert!(a.model < M && a.heading >= 0.0 && a.heading < 6.2832 && ((a.z - 7.03).abs() < 0.01 || (a.z - 12.03).abs() < 0.01 || a.name.starts_with(b"00P") && (a.z - 26.787).abs() < 0.001), "{}", i);
            for b in &ITEMS[..i] { let q = (a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2); let turn = (a.heading - b.heading).abs(); assert!(q > 0.6 * 0.6 || turn > 0.5, "{:?} {:?}", std::str::from_utf8(a.name), std::str::from_utf8(b.name)); }
        }
        for k in 0..M { assert!(MODELS[k] != 0 && !MODELS[..k].contains(&MODELS[k]) && ITEMS.iter().any(|t| t.model == k)); }
    }
    #[test] fn nearest_first_and_each_once() {
        let mut p = Plan::new(); let mut now = u32::MAX - 700; let v = run(&mut p, CASINO, &mut now, 600, &|_| true); const D: usize = N - 3; assert_eq!(v.len(), D); assert_eq!(p.count(), D); // all but the three upstairs
        let mut last = 0.0; for d in v { let Do::Place(i) = d else { panic!() }; let q = d2(i, CASINO); assert!(q >= last); last = q; }
        assert!(run(&mut p, CASINO, &mut now, 50, &|_| true).is_empty());
        // he walks about inside: nothing comes or goes
        for q in [[-75.0, 3110.0, 8.0], [-25.0, 3070.0, 8.0], [-50.0, 3095.0, 13.0]] { assert!(run(&mut p, q, &mut now, 300, &|_| true).is_empty()); }
        let v = run(&mut p, away(900.0), &mut now, 600, &|_| true); assert_eq!((v.len(), p.count()), (D, 0));
        assert_eq!(run(&mut p, CASINO, &mut now, 600, &|_| true).len(), D);
        // up in the penthouse his own three come first, and those of the casino go or stay as the way is long
        let up = [-207.0, 3051.0, 27.8]; let v = run(&mut p, up, &mut now, 900, &|_| true); assert!((D..N).all(|i| p.up[i]), "{:?}", v.len()); let first: Vec<_> = v.iter().filter(|d| matches!(d, Do::Place(_))).take(3).collect(); assert!(first.iter().all(|d| matches!(d, Do::Place(i) if *i >= D)));
    }
    #[test] fn waits_for_the_models_and_for_the_player() {
        let mut p = Plan::new(); let mut now = 0; assert!(run(&mut p, away(400.0), &mut now, 300, &|_| true).is_empty()); assert!(run(&mut p, CASINO, &mut now, 300, &|_| false).is_empty());
        let v = run(&mut p, CASINO, &mut now, 400, &|m| m == 3); assert!(!v.is_empty() && v.iter().all(|d| matches!(d, Do::Place(i) if ITEMS[*i].model == 3)));
        assert_eq!(p.step(None, &|_| true, now), Do::Nothing);
    }
    #[test] fn a_refused_piece_waits_longer_each_time() {
        let mut p = Plan::new(); let mut now = 10; let mut at = Vec::new(); let first = (0..N).min_by(|&a, &b| d2(a, CASINO).total_cmp(&d2(b, CASINO))).unwrap();
        for _ in 0..12000 { now += 16; if let Do::Place(i) = p.step(Some(CASINO), &|_| true, now) { if i == first { at.push(now); p.placed(i, false, now); } else { p.placed(i, true, now); } } }
        let gaps: Vec<u32> = at.windows(2).map(|w| w[1] - w[0]).collect(); assert!(gaps.len() > 4 && gaps[0] >= RETRY_MS && gaps[1] >= 2 * RETRY_MS && *gaps.last().unwrap() >= 5 * RETRY_MS, "{:?}", gaps); assert_eq!(p.count(), N - 4);
    }
}

//! The part that talks to the game (calls as in the resort's other plugins).
use crate::plan::*;
use std::{ffi::{c_char, c_void, CString}, sync::atomic::{AtomicBool, Ordering::*}, time::Instant};
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] struct Id(u64, u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn());
    fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;
}
const PLAYER: u64 = 0x6471F11FF69D8A77;
const POSITION: u64 = 0x6C660BB25792A0F9;
const EXISTS: u64 = 0xD1F0E9882BD42914;
const MODEL: u64 = 0x6DEF2C9A2589560C;
const REQUEST: u64 = 0x9DB903CF05D701C5;
const LOADED: u64 = 0x622A2E49ED7C4747;
const VALID: u64 = 0xF848F103C6D37271;
const SET_POS: u64 = 0x53E25C7ADC65CCAE;
const HEADING: u64 = 0xBA3B9AE430D463F9;
const FREEZE: u64 = 0x294E68AB82610485;
const TOUCH: u64 = 0xF6BAC47309907DF6;
const FAR: u64 = 0x58378840A04BF80F;
const MISSION: u64 = 0xF7D1A79123E63D77;
const DELETE: u64 = 0x42E65B68B32C7387;
const NEEDED: [u64; 14] = [PLAYER, POSITION, EXISTS, MODEL, REQUEST, LOADED, VALID, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DELETE]; const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false); static mut DOOR: Id = Id(0, 0);
fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryRotor41 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn place(e: Id) -> Option<[f32; 3]> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == KEY) }
fn off() { unsafe { if ours(DOOR) { let mut c = DOOR; call(DELETE, &[&mut c as *mut Id as u64]); } DOOR = Id::default(); } }
extern "C" fn unload() { STOP.store(true, Release); off(); }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect(); if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log("inactive: another game build, or calls are missing"); return }
    log("ready: the door gives way"); let (mut a, mut last, mut looked, mut bad) = (0.4f32, Instant::now(), Instant::now(), 0u32);
    loop {
        if STOP.load(Acquire) { return }
        let me = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1]))); let Some(p) = me else { unsafe { scriptWait(300); } continue };
        let (dx, dy, dz) = (p[0] - AT[0], p[1] - AT[1], p[2] - AT[2]); let r = dx.hypot(dy); let door = unsafe { DOOR };
        if r > 130.0 { if door != Id::default() && r > 150.0 { off(); } unsafe { scriptWait(500); } last = Instant::now(); continue }
        if door == Id::default() {
            if bad > 40 { unsafe { scriptWait(3000); } bad = 0; continue }
            if !yes(LOADED, &[KEY]) { if yes(VALID, &[KEY]) { call(REQUEST, &[KEY, 0]); } else { bad += 1; } unsafe { scriptWait(150); } continue }
            let mut e = Id::default(); if unsafe { spawnObject(KEY, Xyz(AT[0], AT[1], AT[2], 0.0), &mut e) } == 0 || e == Id::default() { bad += 1; unsafe { scriptWait(300); } continue }
            call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(FAR, &[e.0, e.1, 160]); call(MISSION, &[e.0, e.1, 1, 1]); call(SET_POS, &[e.0, e.1, f(AT[0]) | f(AT[1]) << 32, f(AT[2]), 0, 0, 0, f(-1.0)]); unsafe { DOOR = e; } log("stands"); continue
        }
        if looked.elapsed().as_secs() >= 2 { looked = Instant::now(); if !ours(door) { unsafe { DOOR = Id::default(); } continue } }
        let dt = last.elapsed().as_secs_f32(); last = Instant::now(); a = turn(a, dt, (dz.abs() < 2.6).then(|| (dy.atan2(dx), r))); call(HEADING, &[door.0, door.1, f(a)]); unsafe { scriptWait(if r < 60.0 { 0 } else { 60 }); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

//! The part that talks to the game (calls as in the resort's other plugins).
use crate::plan::*;
use std::{ffi::{c_char, c_void, CString}, sync::atomic::{AtomicBool, Ordering::*}, time::Instant};
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] struct Id(u64, u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn());
    fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;
}
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const DELETE: u64 = 0x42E65B68B32C7387;
const NEEDED: [u64; 15] = [PLAYER, POSITION, EXISTS, MODEL, REQUEST, LOADED, VALID, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, DELETE]; const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false); static mut SETS: [Id; N] = [Id(0, 0); N];
fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryTelly138 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn place(e: Id) -> Option<[f32; 3]> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn world(p: [f32; 3]) -> [f32; 3] { let (c, s) = (0.9396926, 0.3420201); [-116.05 + c * p[0] - s * p[1], 3119.125 - s * p[0] - c * p[1], p[2]] }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn show(e: Id, on: bool) { if e != Id::default() { call(DISPLAY, &[e.0, e.1, on as u64]); } }
fn off() { for i in 0..N { unsafe { if ours(SETS[i], KEYS[i]) { let mut c = SETS[i]; call(DELETE, &[&mut c as *mut Id as u64]); } SETS[i] = Id::default(); } } }
extern "C" fn unload() { STOP.store(true, Release); off(); }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing = NEEDED.iter().filter(|&&n| unsafe { nativeExists(n) } == 0).count(); if unsafe { getGameVersion() } != BUILD || missing > 0 { log("inactive: another game build, or calls are missing"); return }
    log(&format!("ready: {PARTS} parts of {FRAMES} frames")); let at = world(AT); let (mut since, mut now, mut bad, mut look, mut told) = (Instant::now(), usize::MAX, 0u32, 0usize, false);
    loop {
        if STOP.load(Acquire) { return }
        let Some(p) = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1]))) else { unsafe { scriptWait(400); } continue };
        let d = (p[0] - at[0]).hypot(p[1] - at[1]); let any = unsafe { SETS.iter().any(|e| *e != Id::default()) };
        if d > GO || (p[2] - at[2]).abs() > 14.0 { if any { off(); now = usize::MAX; told = false; log("switched off"); } unsafe { scriptWait(500); } continue }
        if d > COME && !any { unsafe { scriptWait(400); } continue }
        // a few new frames at a time, the first part first; one that got lost comes again
        let mut made = 0; if bad < 200 { for i in 0..N { if made >= 3 { break } if unsafe { SETS[i] } != Id::default() { continue }
            if !yes(LOADED, &[KEYS[i]]) { if yes(VALID, &[KEYS[i]]) { call(REQUEST, &[KEYS[i], 0]); } else { bad += 1; } made += 1; continue }
            let mut e = Id::default(); if unsafe { spawnObject(KEYS[i], Xyz(at[0], at[1], at[2], 0.0), &mut e) } == 0 || e == Id::default() { bad += 1; made += 1; continue }
            show(e, false); call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(FAR, &[e.0, e.1, 95]); call(MISSION, &[e.0, e.1, 1, 1]); call(SET_POS, &[e.0, e.1, f(at[0]) | f(at[1]) << 32, f(at[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(HEAD)]); unsafe { SETS[i] = e; } made += 1; } }
        look = (look + 1) % N; unsafe { if look != now && SETS[look] != Id::default() && !ours(SETS[look], KEYS[look]) { SETS[look] = Id::default(); } }
        let up = unsafe { SETS.iter().take_while(|e| **e != Id::default()).count() }; if up == N && !told { told = true; log(&format!("all {N} frames are there")); }
        if now == usize::MAX { if up < FRAMES { unsafe { scriptWait(30); } continue } since = Instant::now(); }
        let mut i = on_air(since.elapsed().as_secs_f32()); if unsafe { SETS[i] } == Id::default() { i %= FRAMES; }
        if i != now && unsafe { SETS[i] } != Id::default() { show(unsafe { SETS[i] }, true); if now != usize::MAX { show(unsafe { SETS[now] }, false); } now = i; }
        unsafe { scriptWait(if made > 0 { 20 } else { 0 }); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

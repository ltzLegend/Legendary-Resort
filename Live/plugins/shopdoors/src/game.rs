//! The part that talks to the game (calls as in the resort's other plugins).
use crate::plan::*;
use std::{ffi::{c_char, c_void, CString}, sync::atomic::{AtomicBool, Ordering::*}, time::Instant};
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] struct Id(u64, u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn());
    fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32; fn audioPlayAt(path: *const u16, at: Xyz, range: f32, volume: f32, again: i32) -> i32;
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
const TAKEN: u64 = 0xBC7CEFEA7DA35C12;
const NEEDED: [u64; 15] = [PLAYER, POSITION, EXISTS, MODEL, REQUEST, LOADED, VALID, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DELETE, TAKEN]; const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false); static mut LEAVES: [[Id; 2]; DOORS.len()] = [[Id(0, 0); 2]; DOORS.len()];
fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryShopDoors136 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn place(e: Id) -> Option<[f32; 3]> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn off(d: usize) { for k in 0..2 { unsafe { if ours(LEAVES[d][k], DOORS[d].leaves[k].key) { let mut c = LEAVES[d][k]; call(DELETE, &[&mut c as *mut Id as u64]); } LEAVES[d][k] = Id::default(); } } }
fn noise(name: &str, at: [f32; 3], volume: f32) { use std::os::windows::ffi::OsStrExt; let Some(p) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("mods").join("Standing41D").join("sounds").join("shop").join(format!("{name}.wav")))) else { return }; if !p.is_file() { return } let w: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect(); unsafe { audioPlayAt(w.as_ptr(), Xyz(at[0], at[1], at[2] + 1.2, 0.0), 12.0, volume, 0); } }
extern "C" fn unload() { STOP.store(true, Release); for d in 0..DOORS.len() { off(d); } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect(); if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log("inactive: another game build, or calls are missing"); return }
    log(&format!("ready: {} stores", DOORS.len())); let n = DOORS.len(); let (mut t, mut want, mut seen, mut bad, mut last) = (vec![0.0f32; n], vec![false; n], vec![Instant::now(); n], vec![0u32; n], Instant::now()); let mut shown = vec![-1.0f32; n];
    loop {
        if STOP.load(Acquire) { return }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).map(|e| Id(e[0], e[1])); let Some((me, p)) = him.and_then(|m| place(m).map(|p| (m, p))) else { unsafe { scriptWait(300); } continue };
        let dt = last.elapsed().as_secs_f32(); last = Instant::now(); let mut busy = false; let mut near = false;
        for d in 0..n {
            let q = &DOORS[d]; let gap = (p[0] - q.at[0]).hypot(p[1] - q.at[1]); let up = p[2] - 1.0 - q.at[2]; let stands = unsafe { LEAVES[d][0] != Id::default() || LEAVES[d][1] != Id::default() };
            if gap > GO || up.abs() > 9.0 { if stands { off(d); t[d] = 0.0; want[d] = false; shown[d] = -1.0; } continue } if gap > COME && !stands { continue } near = true;
            for k in 0..2 { let l = &q.leaves[k]; let e = unsafe { LEAVES[d][k] }; if e != Id::default() { continue } if bad[d] > 60 { continue }
                if !yes(LOADED, &[l.key]) { if yes(VALID, &[l.key]) { call(REQUEST, &[l.key, 0]); } else { bad[d] += 1; } busy = true; continue }
                let mut e = Id::default(); if unsafe { spawnObject(l.key, Xyz(l.at[0], l.at[1], l.at[2], 0.0), &mut e) } == 0 || e == Id::default() { bad[d] += 1; busy = true; continue }
                call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(FAR, &[e.0, e.1, 60]); call(MISSION, &[e.0, e.1, 1, 1]); call(SET_POS, &[e.0, e.1, f(l.at[0]) | f(l.at[1]) << 32, f(l.at[2]), 0, 0, 0, f(-1.0)]); unsafe { LEAVES[d][k] = e; } shown[d] = -1.0; }
            if seen[d].elapsed().as_millis() > 380 { seen[d] = Instant::now(); for k in 0..2 { unsafe { if LEAVES[d][k] != Id::default() && !ours(LEAVES[d][k], q.leaves[k].key) { LEAVES[d][k] = Id::default(); shown[d] = -1.0; } } }
                let other = gap < 24.0 && yes(TAKEN, &[f(q.at[0]) | f(q.at[1]) << 32, f(q.at[2] + 0.9), f(1.35), 0, 0, 1, 0, 0, me.0, me.1, 0]); let now = asks(gap, up, want[d]) || other;
                if now != want[d] { want[d] = now; if now && t[d] < 0.3 { noise("glass_open", q.at, 0.45); } else if !now && t[d] > 0.7 { noise("glass_close", q.at, 0.40); } } }
            t[d] = step(t[d], want[d], dt); if t[d] != shown[d] { shown[d] = t[d]; for k in 0..2 { let e = unsafe { LEAVES[d][k] }; if e != Id::default() { call(HEADING, &[e.0, e.1, f(heading(&q.leaves[k], t[d]))]); } } }
        }
        unsafe { scriptWait(if near { if busy { 60 } else { 0 } } else { 450 }); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

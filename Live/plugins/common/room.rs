//! Room for one more person? The game lets all plugins of the build together own 120 people (seen on 23 December 2026: the store itself holds 600 and was a quarter full). A request
//! beyond that is not refused at once: the plugin stands still for 300 frames, and with it its lamps, its music and its prompts. So every plugin writes down how many it has where the
//! others can read it (the environment of the program, which all plugins share), asks before, and after a refusal nobody is asked for during the next while.
use std::{ffi::{c_char, CStr, CString}, sync::{atomic::{AtomicI32, Ordering::Relaxed}, Mutex}, time::Instant};
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" { fn poolCapacity(kind: i32, used: *mut i32, max: *mut i32) -> i32; fn logLine(s: *const c_char); }
#[link(name = "kernel32", kind = "raw-dylib")] extern "system" { fn SetEnvironmentVariableA(name: *const c_char, value: *const c_char) -> i32; fn GetEnvironmentVariableA(name: *const c_char, to: *mut u8, room: u32) -> u32; }
/// Who writes down people. A place is a number for good.
pub const FLOOR: usize = 0; pub const VENUES: usize = 13; pub const COMPANY: usize = 1; pub const PARTY: usize = 2; pub const SUITES: usize = 3; pub const CLUB: usize = 4; pub const BOARD: usize = 5; pub const FINAL: usize = 6; pub const PROMENADE: usize = 7; pub const STEAK: usize = 8; pub const DECK: usize = 9; pub const WALKERS: usize = 10; pub const POOLBAR: usize = 11; pub const ARCADE: usize = 12; pub const PLACES: usize = 14;
const NAMES: [&CStr; 15] = [c"LEGENDARY_P0", c"LEGENDARY_P1", c"LEGENDARY_P2", c"LEGENDARY_P3", c"LEGENDARY_P4", c"LEGENDARY_P5", c"LEGENDARY_P6", c"LEGENDARY_P7", c"LEGENDARY_P8", c"LEGENDARY_P9", c"LEGENDARY_P10", c"LEGENDARY_P11", c"LEGENDARY_P12", c"LEGENDARY_P13", c"LEGENDARY_P14"];
/// The game's own limit, less a few who are never written down (the pool table's professional, a guest who is just leaving).
const MOST: i32 = 120 - 5;
static LAST: Mutex<Option<(Instant, i32)>> = Mutex::new(None); static SAID: Mutex<i32> = Mutex::new(-1);
pub fn mine(who: usize, n: usize) { if let Ok(mut s) = SAID.lock() { if *s == n as i32 { return } *s = n as i32; } if let Ok(v) = CString::new(n.to_string()) { unsafe { SetEnvironmentVariableA(NAMES[who].as_ptr(), v.as_ptr()); } } }
pub fn each() -> [i32; 15] { std::array::from_fn(|i| { let mut b = [0u8; 12]; let n = unsafe { GetEnvironmentVariableA(NAMES[i].as_ptr(), b.as_mut_ptr(), 12) } as usize; if n == 0 || n > 11 { return 0 } std::str::from_utf8(&b[..n]).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0) }) }
static SPARE: AtomicI32 = AtomicI32::new(0);
/// How far he is from this place, in metres. The place where he is comes first; one he only passes leaves room for the next.
pub fn far(d: f32) { SPARE.store(if d < 12.0 { 0 } else if d < 26.0 { 20 } else if d < 60.0 { 32 } else { 44 }, Relaxed); }
/// May one more be asked for? `spare`: places left to others that matter more just now.
pub fn room(spare: i32) -> bool { let spare = spare.max(SPARE.load(Relaxed)); if let Ok(q) = LAST.lock() { if let Some((t, wait)) = *q { if t.elapsed().as_secs() < wait as u64 { return false } } } each().iter().sum::<i32>() + spare < MOST }
/// The game did not make him: who has how many, and a rest (longer each time, at most two minutes).
pub fn refused(who: &str) { let mut wait = 25; if let Ok(mut q) = LAST.lock() { if let Some((t, w)) = *q { if t.elapsed().as_secs() < w as u64 * 3 { wait = (w * 2).min(120); } } *q = Some((Instant::now(), wait)); }
    let (mut u, mut m) = (-1, -1); unsafe { poolCapacity(0, &mut u, &mut m); } let e = each(); if let Ok(c) = CString::new(format!("{who}: no room for one more; written down {} ({e:?}), in the store {u} of {m}; next try in {wait} s", e.iter().sum::<i32>())) { unsafe { logLine(c.as_ptr()) } } }

/// The hook turns 64 joints at once for all plugins together. Whoever wants some writes down how many, and sees how many the others have.
const BENT: [&CStr; 3] = [c"LEGENDARY_J_LANES", c"LEGENDARY_J_ARCADE", c"LEGENDARY_J_OTHER"]; pub const J_LANES: usize = 0; pub const J_ARCADE: usize = 1;
static BENDS: Mutex<i32> = Mutex::new(-1);
pub fn bends(who: usize, n: usize) { if let Ok(mut s) = BENDS.lock() { if *s == n as i32 { return } *s = n as i32; } if let Ok(v) = CString::new(n.to_string()) { unsafe { SetEnvironmentVariableA(BENT[who].as_ptr(), v.as_ptr()); } } }
pub fn bent_by_others(me: usize) -> i32 { (0..3).filter(|&i| i != me).map(|i| { let mut b = [0u8; 12]; let n = unsafe { GetEnvironmentVariableA(BENT[i].as_ptr(), b.as_mut_ptr(), 12) } as usize; if n == 0 || n > 11 { return 0 } std::str::from_utf8(&b[..n]).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0) }).sum() }

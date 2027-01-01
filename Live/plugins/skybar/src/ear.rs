//! Listens to what this PC plays (the default output looped back, never a microphone; nothing is kept) and counts the drum beats, so that the
//! stage's lamps and pictures move with the music that is really playing.
use crate::show::{span, Ear, TEMPO};
use std::{ffi::c_void, sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::*}, time::{Duration, Instant}};
type P = *mut c_void;
#[repr(C)] struct Guid(u32, u16, u16, [u8; 8]);
const ENUMERATOR: Guid = Guid(0xBCDE0395, 0xE52F, 0x467C, [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E]); const I_ENUMERATOR: Guid = Guid(0xA95664D2, 0x9614, 0x4F35, [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6]);
const I_CLIENT: Guid = Guid(0x1CB9AD4C, 0xDBFA, 0x4C32, [0xB1, 0x78, 0xC2, 0xF5, 0x68, 0xA7, 0x03, 0xB2]); const I_CAPTURE: Guid = Guid(0xC8ADBD64, 0xE71E, 0x48A0, [0xA4, 0xDE, 0x18, 0x5C, 0x39, 0x5C, 0xD3, 0x17]);
#[link(name = "ole32", kind = "raw-dylib")] extern "system" { fn CoInitializeEx(r: P, f: u32) -> i32; fn CoCreateInstance(c: *const Guid, o: P, x: u32, i: *const Guid, out: *mut P) -> i32; fn CoTaskMemFree(p: P); fn CoUninitialize(); }
unsafe fn v(o: P, n: usize) -> usize { *(*(o as *const *const usize)).add(n) }
macro_rules! com { ($o:expr, $n:expr, ($($t:ty),*), $($a:expr),*) => { std::mem::transmute::<usize, extern "system" fn(P $(, $t)*) -> i32>(v($o, $n))($o $(, $a)*) } }
struct Own(P); impl Drop for Own { fn drop(&mut self) { if !self.0.is_null() { unsafe { com!(self.0, 2, (), ); } } } }
/// The pulse: milliseconds*1000 between beats (0 = none), and when the last beat was, in microseconds since the plugin began to listen.
pub static PULSE: AtomicU64 = AtomicU64::new(0); pub static HEARS: AtomicBool = AtomicBool::new(false); pub static WANTED: AtomicBool = AtomicBool::new(false); /** listens for the log line of the house's music too, only while the plugin tells about itself */ pub static ALSO: AtomicBool = AtomicBool::new(false); pub static LEVEL: AtomicU32 = AtomicU32::new(0); /** which of the styles plays */ pub static STYLE: AtomicUsize = AtomicUsize::new(99);
static STOP: AtomicBool = AtomicBool::new(false); static ALIVE: AtomicUsize = AtomicUsize::new(0);
static BEGAN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new(); fn now() -> u64 { BEGAN.get_or_init(Instant::now).elapsed().as_micros() as u64 }
/// (seconds between beats, seconds since the last one), as of now
pub fn pulse() -> Option<(f32, f32)> { if !HEARS.load(Acquire) { return None } let v = PULSE.load(Acquire); let (p, t) = ((v >> 40) as f32 / 1e6, v & 0xFF_FFFF_FFFF); let age = now().saturating_sub(t) as f32 / 1e6; (p > 0.2 && age < 4.0).then_some((p, age)) }
fn done() -> bool { STOP.load(Acquire) || !(WANTED.load(Acquire) || ALSO.load(Acquire)) }
unsafe fn listen() -> Option<()> {
    let null = std::ptr::null_mut(); let mut e = Own(null); if CoCreateInstance(&ENUMERATOR, null, 23, &I_ENUMERATOR, &mut e.0) < 0 { return None }
    let mut d = Own(null); if com!(e.0, 4, (i32, i32, *mut P), 0, 0, &mut d.0) < 0 { return None } let mut c = Own(null); if com!(d.0, 3, (*const Guid, u32, P, *mut P), &I_CLIENT, 23, null, &mut c.0) < 0 { return None }
    let mut f: *mut u8 = std::ptr::null_mut(); if com!(c.0, 8, (*mut *mut u8), &mut f) < 0 { return None } let u2 = |o: usize| (f.add(o) as *const u16).read_unaligned(); let (tag, ch, bits, rate) = (u2(0), u2(2) as usize, u2(14), (f.add(4) as *const u32).read_unaligned());
    let float = (tag == 3 || tag == 0xFFFE && (f.add(24) as *const u32).read_unaligned() == 3) && bits == 32 && ch > 0; let h = if float { com!(c.0, 3, (i32, u32, i64, i64, *const u8, P), 0, 0x20000, 2_000_000, 0, f, null) } else { -1 }; CoTaskMemFree(f as P); if h < 0 { return None }
    let mut k = Own(null); if com!(c.0, 14, (*const Guid, *mut P), &I_CAPTURE, &mut k.0) < 0 { return None } if com!(c.0, 10, (), ) < 0 { return None }
    let mut ear = Ear::new(rate as f32); let mut count = 0u32; let mut style = 99;
    while !done() {
        std::thread::sleep(Duration::from_millis(8));
        let s = STYLE.load(Acquire); if s != style { style = s; ear.span = if s < TEMPO.len() { span(s) } else { (36.0, 72.0) }; ear.pulse = None; }
        loop {
            let (mut p, mut n, mut fl): (*const f32, u32, u32) = (std::ptr::null(), 0, 0); if com!(k.0, 5, (*mut u32), &mut n) < 0 { com!(c.0, 11, (), ); return None } if n == 0 { break }
            if com!(k.0, 3, (*mut *const f32, *mut u32, *mut u32, *mut u64, *mut u64), &mut p, &mut n, &mut fl, std::ptr::null_mut(), std::ptr::null_mut()) < 0 { break }
            for i in 0..n as usize { let x = if fl & 2 != 0 { 0.0 } else { let mut s = 0.0; for a in 0..ch.min(2) { s += *p.add(i * ch + a) } s / ch.min(2) as f32 }; if ear.hear(x) { match ear.pulse { Some((p, age)) => { count += 1; let t = now().saturating_sub((age * 1e6) as u64 + 12_000) & 0xFFFF_FFFF_FF; PULSE.store(((p * 1e6) as u64) << 40 | t, Release); if count > 1 { HEARS.store(true, Release); } } None => { count = 0; HEARS.store(false, Release); } } } }
            LEVEL.store(ear.level.to_bits(), Relaxed); com!(k.0, 4, (u32), n);
        }
    }
    com!(c.0, 11, (), ); Some(())
}
pub fn start() { if ALIVE.fetch_add(1, AcqRel) > 0 { ALIVE.fetch_sub(1, AcqRel); return } STOP.store(false, Release); std::thread::spawn(|| { unsafe { CoInitializeEx(std::ptr::null_mut(), 0); } let mut rest = 0; loop { if STOP.load(Acquire) { break } if rest > 0 || !(WANTED.load(Acquire) || ALSO.load(Acquire)) { rest = (rest - 1).max(0); std::thread::sleep(Duration::from_millis(50)); continue } HEARS.store(false, Release); if unsafe { listen() }.is_none() { rest = 100 } HEARS.store(false, Release); } unsafe { CoUninitialize(); } ALIVE.fetch_sub(1, AcqRel); }); }
/// Before the plugin's code goes away the listener must be out of it.
pub fn stop() { STOP.store(true, Release); let t = std::time::Instant::now(); while ALIVE.load(Acquire) > 0 && t.elapsed().as_secs() < 4 { std::thread::sleep(Duration::from_millis(5)) } }

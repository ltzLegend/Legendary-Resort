//! The part that talks to the game (calls as in the resort's other plugins).
use crate::book::{self, Frames};
use std::{collections::HashMap, ffi::{c_char, c_void, CString}, fs, io::Write, path::{Path, PathBuf}, sync::atomic::{AtomicBool, Ordering::*}, time::{Duration, Instant}};
#[repr(C)] #[derive(Default)] struct Clock { year: u16, month: u16, weekday: u16, day: u16, hour: u16, minute: u16, second: u16, ms: u16 }
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" { fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; }
#[link(name = "kernel32", kind = "raw-dylib")] extern "system" { fn GetLocalTime(t: *mut Clock); }
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryLoad139 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn yes(id: u64, k: u64) -> bool { raw(id, &[k]).is_some_and(|r| r[0] & 0xFF != 0) }
fn clock() -> Clock { let mut c = Clock::default(); unsafe { GetLocalTime(&mut c) } c }
fn time() -> String { let c = clock(); format!("{:02}:{:02}:{:02}.{}", c.hour, c.minute, c.second, c.ms / 100) }
/// Every file under the folder: its name without the ending, and its size.
fn sizes(dir: &Path, deep: u32, out: &mut HashMap<String, (u64, String)>) { if deep == 0 { return } let Ok(l) = fs::read_dir(dir) else { return }; for e in l.flatten() { let p = e.path(); if p.is_dir() { sizes(&p, deep - 1, out) } else if let (Some(n), Some(x), Ok(m)) = (p.file_stem(), p.extension(), e.metadata()) { let k = n.to_string_lossy().to_lowercase(); let x = x.to_string_lossy().to_lowercase(); let better = out.get(&k).is_none_or(|o| o.0 < m.len()); if better { out.insert(k, (m.len(), x)); } } } }
struct Piece { name: String, key: u64, bytes: u64, on: bool }
extern "C" fn unload() { STOP.store(true, Release); }
struct Book { file: Option<fs::File>, path: PathBuf, held: String, lines: u32 }
impl Book {
    fn new(dir: &Path) -> Book { let path = dir.join("LegendaryLoading.log"); let _ = fs::rename(&path, dir.join("LegendaryLoading-before.log")); Book { file: fs::File::create(&path).ok(), path, held: String::new(), lines: 0 } }
    fn say(&mut self, s: &str) { if self.lines < 60_000 { self.lines += 1; self.held.push_str(s); self.held.push_str("\r\n"); } }
    fn flush(&mut self) { if !self.held.is_empty() { if let Some(f) = &mut self.file { let _ = f.write_all(self.held.as_bytes()); let _ = f.flush(); } self.held.clear(); } }
}
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } if unsafe { getGameVersion() } != BUILD || [PLAYER, POSITION, LOADED, VALID].iter().any(|&n| unsafe { nativeExists(n) } == 0) { log("inactive: another game build"); return }
    let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))) else { return }; if fs::read_to_string(dir.join("LegendaryLoad139.txt")).is_ok_and(|s| s.trim_start().starts_with("off")) { log("switched off in LegendaryLoad139.txt"); return }
    // where he is; the world is there once he stands somewhere
    let me = || raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| raw(POSITION, &[e[0], e[1], 0])).map(|r| { let w = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; let (c, s) = (0.9396926f32, 0.3420201f32); let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [c * x - s * y, -s * x - c * y, w[2]] });
    while me().is_none() { if STOP.load(Acquire) { return } unsafe { scriptWait(500) } }
    let d = dir.clone(); let walk = std::thread::spawn(move || { let mut m = HashMap::new(); sizes(&d.join("loose"), 7, &mut m); m }); while !walk.is_finished() { if STOP.load(Acquire) { return } unsafe { scriptWait(50) } } let on_disk = walk.join().unwrap_or_default();
    // every file of ours by its name; the models among them are known to the game by a number made from it
    let mut pieces: Vec<Piece> = vec![]; let (mut whole, mut n) = (0u64, 0usize); let mut kinds: HashMap<String, (u32, u64)> = HashMap::new(); let mut names: Vec<_> = on_disk.into_iter().collect(); names.sort();
    for (i, (name, (bytes, kind))) in names.into_iter().enumerate() { n += 1; whole += bytes; let e = kinds.entry(kind.clone()).or_default(); e.0 += 1; e.1 += bytes; if kind != "zdr" { continue } if i % 400 == 0 { if STOP.load(Acquire) { return } unsafe { scriptWait(0) } } let k = book::key(&name); if yes(VALID, k) { pieces.push(Piece { name, key: k, bytes, on: false }); } }
    let mut b = Book::new(&dir); let c = clock();
    b.say(&format!("LEGENDARY RESORT - what it loads, and how fast the picture runs.   Started {:02}.{:02}.{} {:02}:{:02}", c.day, c.month, c.year, c.hour, c.minute)); let mut k: Vec<_> = kinds.into_iter().collect(); k.sort_by_key(|q| std::cmp::Reverse(q.1.1));
    b.say(&format!("{} files of ours, {:.0} MB on the disk: {}", n, whole as f64 / 1048576.0, k.iter().map(|(x, (n, s))| format!("{n} .{x} {:.0} MB", *s as f64 / 1048576.0)).collect::<Vec<_>>().join(", "))); b.say(&format!("{} of them are models that are followed here. Frame rates are the game's own frames, without frame generation.", pieces.len())); b.say("");
    b.say(&format!("{:<13}{:<10}{:<58}{:>11}   {:<18}{:>8}", "time", "what", "name", "size", "where he is", "frames")); b.flush(); log(&format!("{} models followed, {} files", pieces.len(), n));
    let mut all: Vec<(&'static str, Frames)> = vec![]; let mut now = Frames::default(); let mut t = Instant::now(); let mut shown = Instant::now(); let mut table = Instant::now(); let mut at = 0usize; let mut place = "Away"; let mut fps = 0.0f32; let (mut there, mut held) = (0u64, 0u32); let mut looked = Instant::now();
    loop {
        if STOP.load(Acquire) { break } let ms = t.elapsed().as_secs_f32() * 1000.0; t = Instant::now(); if ms < 3000.0 { now.add(ms); fps = if fps <= 0.0 { 1000.0 / ms.max(1.0) } else { fps + (1000.0 / ms.max(1.0) - fps) * 0.04 }; }
        if looked.elapsed().as_millis() > 400 { looked = Instant::now(); let p = me().map_or("Away", book::place); if p != place { keep(&mut all, place, &mut now, &mut b, false); place = p; } }
        // a fifteenth of the models a frame: each is looked at four times a second at 60 frames
        let part = pieces.len().div_ceil(15); for _ in 0..part { if pieces.is_empty() { break } at = (at + 1) % pieces.len(); let q = &mut pieces[at]; let on = yes(LOADED, q.key); if on != q.on { q.on = on; if on { there += q.bytes; held += 1; } else { there = there.saturating_sub(q.bytes); held = held.saturating_sub(1); } b.say(&book::row(&time(), if on { "loaded" } else { "let go" }, &q.name, q.bytes, place, fps)); } }
        if shown.elapsed().as_secs() >= 10 { shown = Instant::now(); keep(&mut all, place, &mut now, &mut b, true); b.say(&format!("{:<13}{:<10}{:<58}{:>11}   {place:<18}", time(), "in all", format!("{held} models of ours loaded"), format!("{:.0} MB", there as f64 / 1048576.0))); b.flush(); }
        if table.elapsed().as_secs() >= 120 { table = Instant::now(); let text = book::table(&all).join("\r\n"); let _ = fs::write(dir.join("LegendaryLoading-places.txt"), format!("LEGENDARY RESORT - frame rates by place, {}\r\n(the game's own frames, without frame generation)\r\n\r\n{text}\r\n", time())); }
        unsafe { scriptWait(0) }
    }
    keep(&mut all, place, &mut now, &mut b, true); b.say(""); for l in book::table(&all) { b.say(&l); } b.flush();
}
/// What was measured goes to its place; a row when there is something to tell.
fn keep(all: &mut Vec<(&'static str, Frames)>, place: &'static str, now: &mut Frames, b: &mut Book, say: bool) { if say || now.seconds() > 4.0 { if let Some(r) = book::frames(&time(), place, now) { b.say(&r); } } match all.iter_mut().find(|q| q.0 == place) { Some(q) => q.1.take(now), None => all.push((place, now.clone())) } *now = Frames::default(); }
#[no_mangle] extern "system" fn DllMain(m: *mut c_void, why: u32, _: *mut c_void) -> i32 { if why == 1 { unsafe { MODULE = m; scriptRegister(m, entry); } } else if why == 0 { STOP.store(true, Release); unsafe { scriptUnregister(m); } } 1 }

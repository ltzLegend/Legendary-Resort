//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::plan::*;
use std::{ffi::{c_char, c_void, CStr, CString}, sync::{atomic::{AtomicBool, Ordering::*}, Mutex}, time::Instant};
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] struct Id(u64, u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn eventSubscribe(m: *mut c_void, name: *const c_char, f: extern "C" fn(*const c_char, *const c_char, *mut c_void), ctx: *mut c_void) -> i32; fn eventUnsubscribe(id: i32) -> i32; fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn());
    fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn audioPlayAt(path: *const u16, at: Xyz, range: f32, volume: f32, again: i32) -> i32; fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32;
    fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32; fn blockGameInput(what: u32);
}
#[link(name = "kernel32", kind = "raw-dylib")] extern "system" { fn SetEnvironmentVariableA(name: *const c_char, value: *const c_char) -> i32; }
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const LIGHT: u64 = 0xF206D80B2D261FB3; const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const DELETE: u64 = 0x42E65B68B32C7387;
const CAM: u64 = 0xD81D29F467466460; const CAM_AIM: u64 = 0xE3C5BF3D6B74C6CB; const CAM_SHOW: u64 = 0x1B6BD1B0CCD7EE98; const CAM_END: u64 = 0x2802AEBAB1981F49; const CAM_IS: u64 = 0x89B028FBEAC52BA8; const CAM_POS: u64 = 0x611B6219061182BE; const CAM_FOV: u64 = 0x77262BD6D89991A6;
const NEEDED: [u64; 23] = [PLAYER, POSITION, LIGHT, EXISTS, MODEL, REQUEST, LOADED, VALID, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, DELETE, CAM, CAM_AIM, CAM_SHOW, CAM_END, CAM_IS, PLAYER, POSITION];
const FIXED_KEYS: [u64; 4] = [0xBA787E6A4E70E698, 0x4D5D3F0A25C4DF70, 0x920264FC88EC0877, 0xD3D6341A3EFF766A]; const LEAF_KEYS: [u64; 2] = [0x806B362F2C82CB47, 0xCAAC052B1DACB5C3];
const SHOW: [u64; 5] = [0x6FFB269F62E13583, 0x2234CF011A645991, 0x60618855E708D29B, 0xF736B49B7DFABC31, 0x9EB1E1298D450265]; const LIT: [u64; 5] = [0xC4FD09476C1B3714, 0xA8BC556D218B2C85, 0x5A9C59FFFB09A3FE, 0xAD34F3A4514A4794, 0x59609A0EE2305855]; const DIM: [u64; 5] = [0xA58D1044DF0ABCDD, 0x5DE3AEC240584D61, 0xF09897CF6F4D62F4, 0x073A06B35B75ABE7, 0xDCD270B7C26D78CF];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false); static CALLED: Mutex<Option<(usize, Instant)>> = Mutex::new(None); static EARS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryLift114 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn joaat(s: &str) -> u32 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) }
fn mods() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))).unwrap_or_default() }
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(name: &str, volume: f32, again: bool) -> i32 { let p = mods().join("Standing41D").join("sounds").join("lift").join(format!("{name}.wav")); let w = world(inside([0.0, -0.6, 1.6])); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), 14.0, volume, again as i32) } }
/// Tells the doors plugin whether the cabin is ready; without it the ride is the dark one.
fn ready(on: bool) { static WAS: Mutex<Option<bool>> = Mutex::new(None); if let Ok(mut w) = WAS.lock() { if *w == Some(on) { return } *w = Some(on); } unsafe { SetEnvironmentVariableA(c"LEGENDARY_CABIN".as_ptr(), if on { c"1".as_ptr() } else { c"0".as_ptr() }); } }
/// `{"to":3}` from the doors plugin: he has pressed, and the picture is dark.
extern "C" fn called(_: *const c_char, json: *const c_char, _: *mut c_void) { if json.is_null() { return } let Ok(j) = (unsafe { CStr::from_ptr(json) }.to_str()) else { return }; let n: String = j.split("\"to\":").nth(1).unwrap_or("").chars().skip_while(|c| *c == ' ').take_while(|c| c.is_ascii_digit()).collect(); if let (Ok(to), Ok(mut c)) = (n.parse(), CALLED.lock()) { *c = Some((to, Instant::now())); } }
/// One piece of the cabin.
struct Piece { key: u64, at: V, id: Id, since: Instant, bad: u8, shown: bool }
impl Piece {
    fn new(key: u64, at: V) -> Piece { Piece { key, at, id: Id::default(), since: Instant::now(), bad: 0, shown: true } }
    fn put(&self, at: V) { let w = world(inside(at)); call(SET_POS, &[self.id.0, self.id.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[self.id.0, self.id.1, f(heading([0.0, -1.0]))]); }
    /// One step toward standing there; true when the game made it just now.
    fn keep(&mut self) -> bool {
        if self.id != Id::default() || self.bad > 4 { return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad = 9; log(&format!("the game does not know the piece {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } return false }
        let w = world(inside(self.at)); let mut e = Id::default(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.0), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(FAR, &[e.0, e.1, 24]); call(MISSION, &[e.0, e.1, 1, 1]); self.id = e; self.shown = true; self.show(false); self.put(self.at); true
    }
    fn show(&mut self, on: bool) { if self.id != Id::default() && self.shown != on { self.shown = on; call(DISPLAY, &[self.id.0, self.id.1, on as u64]); } }
    fn off(&mut self) { if self.id != Id::default() { let mut c = self.id; call(DELETE, &[&mut c as *mut Id as u64]); } self.id = Id::default(); self.bad = 0; }
}
struct Cabin { all: Vec<Piece>, cam: u64, hum: i32 }
const LEAF: usize = 4; const SIGNS: usize = 6; const LITS: usize = 11; const DIMS: usize = 16;
impl Cabin {
    fn new() -> Cabin { let mut all = vec![]; for (k, p) in FIXED.iter().enumerate() { all.push(Piece::new(FIXED_KEYS[k], p.1)); } for (k, p) in LEAVES.iter().enumerate() { all.push(Piece::new(LEAF_KEYS[k], p.1)); } for k in SHOW { all.push(Piece::new(k, SIGN)); }
        for l in [LIT, DIM] { for (n, k) in l.into_iter().enumerate() { all.push(Piece::new(k, [BUTTON[0], BUTTON[1], BUTTON[2] + STEP * n as f32])); } } Cabin { all, cam: 0, hum: 0 } }
    fn whole(&self) -> bool { self.all.iter().all(|p| p.id != Id::default()) }
    fn check(&mut self) { for p in &mut self.all { if p.id != Id::default() && !ours(p.id, p.key) { p.id = Id::default(); } } }
    fn off(&mut self) { self.end(); for p in &mut self.all { p.off(); } }
    /// Its roof is higher than the lobby's floor above it (a black slab beside the desk, 24 Dec 2026): it is seen during a ride only, by him inside it.
    fn seen(&mut self, on: bool) { for (i, p) in self.all.iter_mut().enumerate() { if !on || i < SIGNS { p.show(on); } } }
    fn end(&mut self) { if self.cam != 0 && yes(CAM_IS, &[self.cam]) { call(CAM_SHOW, &[0, 0, 0, 1, 0, 0]); call(CAM_END, &[self.cam, 0]); } self.cam = 0; if self.hum > 0 { unsafe { audioStop(self.hum); } } self.hum = 0; }
    fn dress(&mut self, to: usize, t: f32) {
        let goal = *way(to).last().unwrap_or(&0); let now = shows(to, t); for k in 0..5 { self.all[SIGNS + k].show(k == now); self.all[LITS + k].show(k == goal); self.all[DIMS + k].show(k != goal); }
        let o = open(t); for (k, l) in LEAVES.iter().enumerate() { self.all[LEAF + k].put([l.1[0] + l.2 * o, l.1[1], l.1[2]]); }
    }
    fn look(&mut self, t: f32) {
        let v = view(t); let up = shake(t); let (e, a) = (world(inside([v.eye[0], v.eye[1], v.eye[2] + up])), world(inside([v.aim[0], v.aim[1], v.aim[2] + up])));
        if self.cam == 0 { let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(v.fov), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return } self.cam = c; call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 0, 0, 1, 0, 0]); return }
        call(CAM_POS, &[self.cam, xy(e), f(e[2])]); call(CAM_AIM, &[self.cam, xy(a), f(a[2])]); call(CAM_FOV, &[self.cam, f(v.fov)]);
    }
}
/// LegendaryLift114.txt: the strength of the cabin's lamps, how loud it is.
fn settings() -> [f32; 2] { let mut s = [70.0, 1.0]; if let Ok(t) = std::fs::read_to_string(mods().join("LegendaryLift114.txt")) { for l in t.lines() { let w: Vec<&str> = l.split('#').next().unwrap_or("").split_whitespace().collect(); if let [k, v, ..] = w[..] { if let Ok(n) = v.parse::<f32>() { match k { "power" => s[0] = n.clamp(0.0, 5000.0), "sound" => s[1] = n.clamp(0.0, 1.0), _ => {} } } } } } s }
static mut CABIN_: Option<Cabin> = None;
extern "C" fn unload() { STOP.store(true, Release); ready(false); if let Ok(mut e) = EARS.lock() { for i in e.drain(..) { unsafe { eventUnsubscribe(i); } } } unsafe { if let Some(c) = CABIN_.as_mut() { c.off(); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } ready(false); let missing: Vec<u64> = NEEDED.iter().chain(&[CAM_POS, CAM_FOV]).copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect(); if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    unsafe { CABIN_ = Some(Cabin::new()); let i = eventSubscribe(MODULE, c"legendary.lift".as_ptr(), called, std::ptr::null_mut()); if i > 0 { if let Ok(mut e) = EARS.lock() { e.push(i); } } } let q = unsafe { CABIN_.as_mut().unwrap() }; log("ready: the private lift");
    let (mut ride, mut placed, mut rang, mut opened, mut looked): (Option<(usize, Instant)>, bool, bool, bool, Instant) = (None, false, false, false, Instant::now()); let mut set = settings(); let mut within = false;
    loop {
        unsafe { scriptWait(0); } if STOP.load(Acquire) { return } if let Ok(mut c) = CALLED.lock() { if let Some(r) = c.take() { ride = Some(r); placed = false; rang = false; opened = false; } }
        let me = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).map(|e| Id(e[0], e[1])); let Some(me) = me else { unsafe { scriptWait(300); } continue };
        // he came in and has not chosen yet: the doors stand open, the display shows where he is
        if let Some((to, since)) = ride.filter(|r| (50..55).contains(&r.0)) {
            if since.elapsed().as_secs() > 60 || !q.whole() { q.end(); q.seen(false); ride = None; within = false; log("nobody chose a floor"); continue }
            if !placed { placed = true; within = true; q.seen(true); let w = world(inside(HE.0)); call(FREEZE, &[me.0, me.1, 1]); call(SET_POS, &[me.0, me.1, xy(w), f(w[2] + 1.03), 0, 0, 0, f(-1.0)]); call(HEADING, &[me.0, me.1, f(heading(HE.1))]); noise("open", 0.45 * set[1], false); log("he is in the cabin and may choose"); }
            q.dress(20 + (to - 50) * 6, 0.0); q.look(0.0); for (at, rgb, reach) in LAMPS { let w = world(inside(at)); call(LIGHT, &[xy(w), f(w[2]), rgb[0] as u64, rgb[1] as u64, rgb[2] as u64, f(reach), f(set[0])]); } continue
        }
        if let Some((to, since)) = ride {
            let t = since.elapsed().as_secs_f32(); if t >= RIDE || !q.whole() { q.end(); q.seen(false); ride = None; log("the ride is over"); continue }
            if !placed { placed = true; q.seen(true); if !within { let w = world(inside(HE.0)); call(FREEZE, &[me.0, me.1, 1]); call(SET_POS, &[me.0, me.1, xy(w), f(w[2] + 1.03), 0, 0, 0, f(-1.0)]); call(HEADING, &[me.0, me.1, f(heading(HE.1))]); } within = false; noise("close", 0.55 * set[1], false); log(&format!("he rides to {to}")); }
            unsafe { blockGameInput(1 | 2 | 8); } q.dress(to, t); q.look(t); for (at, rgb, reach) in LAMPS { let w = world(inside(at)); call(LIGHT, &[xy(w), f(w[2]), rgb[0] as u64, rgb[1] as u64, rgb[2] as u64, f(reach), f(set[0])]); }
            if q.hum <= 0 && t > FROM && t < TILL { q.hum = noise("motor", 0.32 * set[1], true); } if q.hum > 0 && t > TILL { unsafe { audioStop(q.hum); } q.hum = 0; } if !rang && t > TILL + 0.05 { rang = true; noise("ding", 0.50 * set[1], false); } if !opened && t > 4.95 { opened = true; noise("open", 0.50 * set[1], false); } continue
        }
        // he comes near one of the six doors: the cabin is put together out of sight
        let d = place(me).map(local).map_or(9999.0, near); if d < 16.0 { let mut made = false; for p in &mut q.all { if made { break } made = p.keep(); } if looked.elapsed().as_secs() >= 3 { looked = Instant::now(); q.check(); set = settings(); } ready(q.whole()); unsafe { scriptWait(if q.whole() { 120 } else { 30 }); } }
        else { if d > 40.0 && q.all.iter().any(|p| p.id != Id::default()) { q.off(); ready(false); } unsafe { scriptWait(300); } }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

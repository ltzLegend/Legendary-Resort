//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h; the effects were seen working by console on 22 Dec 2026.
use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
use crate::show::{self, *};
use std::{ffi::{c_char, c_void, CString}, os::windows::ffi::OsStrExt, path::PathBuf, sync::atomic::{AtomicBool, Ordering::*}, time::Instant};
#[repr(C)] #[derive(Clone, Copy, Default)] struct Point { x: f32, y: f32, z: f32, w: f32 }
#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    fn scriptRegister(module: *mut c_void, entry: extern "C" fn()); fn scriptUnregister(module: *mut c_void); fn scriptWait(ms: u32);
    fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
    fn getGameVersion() -> u32; fn logLine(line: *const c_char); fn gameInView() -> i32;
   
    fn audioPlayAt(path: *const u16, at: Point, range: f32, volume: f32, again: i32) -> i32; fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64;
}
const PLAYER: u64 = 0x6471F11FF69D8A77; const COORDS: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOLD_OFF: u64 = 0xF863094301664992;
const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_SET: u64 = 0x4F05327FC98B0C76; const FX_END: u64 = 0x863676D6BA6A670A; const FX_IS: u64 = 0x9E1770D5622A500A; const FX_FAR: u64 = 0x25F5285564FB2B8E;
const NEEDED: [u64; 12] = [PLAYER, COORDS, HOUR, MINUTE, FX_ASK, FX_IN, FX_USE, FX_START, FX_SET, FX_END, FX_IS, FX_FAR];
const GAME_BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
fn log(s: &str) { if let Ok(c) = CString::new(s) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn joaat(s: &str) -> u64 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) as u64 }
/// Site metres to the world and back.
fn world(p: V) -> V { let (c, s) = (0.9396926f32, 0.3420201f32); [-116.05 + c * p[0] - s * p[1], 3119.125 - s * p[0] - c * p[1], p[2]] }
fn site(w: V) -> V { let (c, s) = (0.9396926f32, 0.3420201f32); let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [c * x - s * y, -s * x - c * y, w[2]] }
fn mods() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))).unwrap_or_default() }

const PACK: &str = "ent_core_amb"; const BIG: &str = "ent_amb_fountain_jet"; const SMALL: &str = "ent_amb_fountain_jet_thin";
/// A group of nozzles: effects that come and go together with the player's distance.
struct Jets { name: &'static str, at: Vec<V>, size: Vec<f32>, tap: Vec<f32>, far: f32, id: Vec<i32>, now: Vec<f32>, told: Vec<f32>, looked: Instant, turn: usize }
impl Jets {
    fn new(name: &'static str, at: Vec<V>, size: Vec<f32>, tap: Vec<f32>, far: f32) -> Jets { let n = at.len(); Jets { name, at, size, tap, far, id: vec![0; n], now: vec![0.0; n], told: vec![-1.0; n], looked: Instant::now(), turn: 0 } }
    fn clear(&mut self) { for i in 0..self.id.len() { if self.id[i] != 0 { call(FX_END, &[self.id[i] as u32 as u64, 0]); self.id[i] = 0; } self.now[i] = 0.0; self.told[i] = -1.0; } }
    fn on(&self) -> usize { self.id.iter().filter(|&&i| i != 0).count() }
    fn step(&mut self, dt: f32, want: impl Fn(usize) -> f32) {
        // one nozzle's effect is looked after in every picture: a lost one comes back
        self.turn = (self.turn + 1) % self.id.len().max(1); let t = self.turn; if self.id[t] != 0 && self.looked.elapsed().as_millis() > 500 && !yes(FX_IS, &[self.id[t] as u32 as u64]) { self.id[t] = 0; self.told[t] = -1.0; }
        let mut begun = 0;
        for i in 0..self.id.len() {
            self.now[i] = follow(self.now[i], want(i), dt);
            if self.id[i] == 0 {
                if begun >= 2 { continue } begun += 1; let w = world(self.at[i]); call(FX_USE, &[joaat(PACK)]);
                self.id[i] = raw(FX_START, &[joaat(self.name), xy(w), f(w[2]), 0, 0, f(self.size[i]), 0, 0, 0, 0, 0]).map_or(0, |r| r[0] as u32 as i32); if self.id[i] == 0 { continue }
                call(FX_FAR, &[self.id[i] as u32 as u64, f(self.far)]); self.now[i] = 0.0; self.told[i] = -1.0; self.looked = Instant::now();
            }
            if (self.now[i] - self.told[i]).abs() > 0.004 { call(FX_SET, &[self.id[i] as u32 as u64, joaat("pressure"), f(self.now[i] * self.tap[i]), 0]); self.told[i] = self.now[i]; }
        }
    }
}
/// The water's voice: a murmur always, a roar that follows the show, a few bursts when the tall one shoots.
struct Voice { dir: PathBuf, id: [i32; 2], loud: [f32; 2], shot: Instant }
const VOICES: [(&str, f32); 2] = [("fountain_murmur", 70.0), ("fountain_roar", 210.0)];
impl Voice {
    fn new() -> Voice { Voice { dir: mods().join(r"Standing41D\sounds\pool"), id: [0; 2], loud: [0.0; 2], shot: Instant::now() } }
    fn path(&self, n: &str) -> Option<Vec<u16>> { let p = self.dir.join(format!("{n}.wav")); p.is_file().then(|| p.as_os_str().encode_wide().chain([0]).collect()) }
    fn at(z: f32) -> Point { let w = world([HUB[0], HUB[1] + REACH, z]); Point { x: w[0], y: w[1], z: w[2], w: 0.0 } }
    fn step(&mut self, want: [f32; 2]) {
        for i in 0..2 {
            if want[i] <= 0.001 { if self.id[i] > 0 { unsafe { audioStop(self.id[i]); } self.id[i] = 0; } continue }
            if self.id[i] <= 0 { let Some(p) = self.path(VOICES[i].0) else { continue }; self.id[i] = unsafe { audioPlayAt(p.as_ptr(), Voice::at(WATER + 1.0), VOICES[i].1, want[i], 1) }.max(0); self.loud[i] = want[i]; }
            else if (self.loud[i] - want[i]).abs() > 0.012 { unsafe { audioVolume(self.id[i], want[i]); } self.loud[i] = want[i]; }
        }
    }
    fn burst(&mut self, k: usize, loud: f32) { if self.shot.elapsed().as_millis() < 700 { return } self.shot = Instant::now(); if let Some(p) = self.path(["fountain_rise_1", "fountain_rise_2", "fountain_rise_3"][k % 3]) { unsafe { audioPlayAt(p.as_ptr(), Voice::at(WATER + 6.0), 210.0, loud, 0); } } }
    fn quiet(&mut self) { self.step([0.0; 2]); }
}
/// Where he stands (site metres, his feet) and whether he is on foot and well.
fn me() -> Option<(V, bool)> {
    let e = raw(PLAYER, &[])?; if e == [0, 0] { return None } let r = raw(COORDS, &[e[0], e[1], 0])?; let p: Point = unsafe { std::mem::transmute(r) };
    if !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()) || p.x == 0.0 && p.y == 0.0 { return None }
    Some((site([p.x, p.y, p.z - 1.03]), !yes(IN_CAR, &[e[0], e[1], 0, 0, 0]) && !yes(DEAD, &[e[0], e[1]])))
}
extern "C" fn unload() { STOP.store(true, Release); }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); }
    let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != GAME_BUILD || !missing.is_empty() { log(&format!("LegendaryFountains68 inactive: another game build, or calls are missing {missing:X?}")); return }
    let lamps = unsafe { nativeExists(LIGHT) } != 0; let file = mods().join("LegendaryFountains68.txt"); let read = || Settings::read(&std::fs::read_to_string(&file).unwrap_or_default());
    let mut set = read(); let mut asked = set.now; let mut watch = Watch::new(&set.hours); let mut voice = Voice::new();
    let mut lagoon = Jets::new(BIG, (0..JETS).map(|i| nozzle(i).at).collect(), (0..JETS).map(|i| nozzle(i).size).collect(), (0..JETS).map(|i| nozzle(i).tap).collect(), 420.0); let mut gates = Jets::new(SMALL, (0..GATE_JETS).map(thin).collect(), vec![0.5; GATE_JETS], vec![1.0; GATE_JETS], 160.0);
    let nozzles: Vec<Nozzle> = (0..JETS).map(nozzle).collect(); let mut prompt = 0i32; let mut last = Instant::now(); let mut clock = 0.0f32; let mut looked = Instant::now(); let mut ready = false; let mut asked_pack: Option<Instant> = None; let mut playing = false; let mut tall = 0.0f32; let mut heard = 0.0f32; let mut seen = false;
    log(&format!("LegendaryFountains68 ready: {JETS} jets on the lagoon, {GATE_JETS} at the gates, shows at {:?}", set.hours));
    let mut wait = 200;
    loop {
        unsafe { scriptWait(wait); }
        let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 100000.0;
        if STOP.load(Acquire) { if prompt > 0 { unsafe { hudPromptDelete(prompt); } } lagoon.clear(); gates.clear(); voice.quiet(); return }
        if looked.elapsed().as_millis() > 1500 { looked = Instant::now(); let s = read(); if s != set { if s.now != set.now && s.now != asked { asked = s.now; watch.since = None; watch.ask(); } if s.hours != set.hours { watch.hours = s.hours.clone(); } set = s; } }
        let who = me(); let here = who.map(|w| w.0); let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60);
        let near = here.map(|p| show::gap(p, [HUB[0], HUB[1] + REACH, 0.0])).unwrap_or(9e9); let gate = here.map(|p| show::gap(p, [-66.0, -87.0, 0.0])).unwrap_or(9e9);
        let (big, small) = (near < set.reach, gate < 130.0);
        let t = watch.step(hour, if big { dt } else { 0.0 });
        if !big && t.is_some() { watch.since = None; }
        if !big { lagoon.clear(); voice.quiet(); } if !small { gates.clear(); }
        if !big && !small { if prompt > 0 { unsafe { hudPromptDelete(prompt); } prompt = 0; } wait = 250; continue } wait = 0;
        if !ready { if asked_pack.is_none_or(|t| t.elapsed().as_millis() > 1500) { call(FX_ASK, &[joaat(PACK)]); asked_pack = Some(Instant::now()); } if !yes(FX_IN, &[joaat(PACK)]) { continue } ready = true; }
        if big {
            lagoon.step(dt, |i| set.strength * match t { Some(t) => show::show(&nozzles[i], t), None => idle(&nozzles[i], clock) });
            if !seen && lagoon.on() == JETS { seen = true; log("LegendaryFountains68 the lagoon's jets are running"); }
            if t.is_some() != playing { playing = t.is_some(); log(if playing { "LegendaryFountains68 the show begins" } else { "LegendaryFountains68 the show is over" }); }
            let night = dark(hour, minute); if lamps && night > 0.02 && set.light > 0.0 { for (i, n) in nozzles.iter().enumerate() { if !lit(i) { continue }
                let p = lagoon.now[i]; let (c, k) = show::light(n, t, clock, p); let w = world([n.at[0], n.at[1], WATER + 0.8 + 5.0 * p * p]); call(LIGHT, &[xy(w), f(w[2]), c[0] as u64, c[1] as u64, c[2] as u64, f(set.range * (0.6 + 0.6 * p)), f(set.light * k * night)]); } }
            heard = follow(heard, here.map_or(0.0, show::through), dt * 0.8); let volume = set.volume * heard; let roar = show::roar(&lagoon.now); voice.step([volume * 0.5, if t.is_some() { volume * (roar * 1.6).min(1.0) } else { 0.0 }]);
            let now = lagoon.now[JETS - 1]; if t.is_some() && now > 0.86 && tall <= 0.86 { if volume > 0.02 { voice.burst((clock * 3.0) as usize, volume); } } tall = now;
        }
        if small { gates.step(dt, |i| set.gate * (0.94 + 0.06 * (clock * 0.9 + i as f32 * 1.7).sin())); }
        let want = t.is_none() && unsafe { gameInView() } != 0 && who.is_some_and(|w| w.1 && at_start(w.0));
        if prompt > 0 && unsafe { hudPromptPressed(prompt) } != 0 { watch.ask(); }
        if want && prompt <= 0 { if let Ok(c) = CString::new("Start the fountain show") { prompt = unsafe { hudPrompt(c.as_ptr()) }; } } else if !want && prompt > 0 { unsafe { hudPromptDelete(prompt); } prompt = 0; }
        if want && unsafe { nativeExists(HOLD_OFF) } != 0 { for c in [0xDB096B85u64, 0xDE794E3E] { call(HOLD_OFF, &[0, c, 1]); } }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

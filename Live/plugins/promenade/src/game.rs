//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
use crate::plan::*;
use std::{ffi::{c_char, c_void, CStr, CString}, sync::{atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*}, Mutex}, time::{Duration, Instant}};
#[path = "../../common/room.rs"] mod room;
#[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Id(pub u64, pub u64);
#[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
#[repr(C)] #[derive(Clone, Copy, Default)] struct PadState { buttons: u16, left: u8, right: u8, sticks: [i16; 4] }
type Heard = extern "C" fn(*const c_char, *const c_char, *mut c_void); type Typed = extern "C" fn(u32, u16, u8, i32, i32, i32, i32);
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char); fn gameInView() -> i32;
    fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64;
    fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32; fn spawnObject(model: u64, at: Xyz, out: *mut Id) -> i32;    
    fn drawRect(x: f32, y: f32, w: f32, h: f32, c: u32); fn drawPoly(p: *const f32, n: i32, c: u32); fn drawTextFont(s: *const c_char, x: f32, y: f32, size: f32, c: u32, align: i32, font: i32); fn getTextWidthFont(s: *const c_char, size: f32, font: i32) -> f32;
    fn createTextureFromPixels(px: *const u32, w: i32, h: i32) -> i32; fn drawImage(t: i32, x: f32, y: f32, w: f32, h: f32, o: f32); fn getPadState(out: *mut PadState) -> i32; fn blockGameInput(what: u32); fn keyboardHandlerRegister(h: Typed); fn keyboardHandlerUnregister(h: Typed);
    fn audioPlayAt(path: *const u16, at: Xyz, range: f32, volume: f32, again: i32) -> i32; fn audioStop(id: i32) -> i32; fn audioVolume(id: i32, v: f32) -> i32;
    fn eventEmit(name: *const c_char, json: *const c_char) -> i32; fn eventSubscribe(m: *mut c_void, name: *const c_char, h: Heard, ctx: *mut c_void) -> i32; fn eventUnsubscribe(id: i32) -> i32;
}
const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const IN_CAR: u64 = 0xE2DA35F466854298; const DEAD: u64 = 0x18AFB44582A4E077; const HOUR: u64 = 0x3D4E6E6637D30DF7; const MINUTE: u64 = 0x47DC2440B1E9DDCE; const LIGHT: u64 = 0xF206D80B2D261FB3;
const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5; const LOADED: u64 = 0x622A2E49ED7C4747; const VALID: u64 = 0xF848F103C6D37271; const RELEASE: u64 = 0xD742B065B5269106; const ANY: u64 = 0x7F07AEBCA854B5CF;
const SET_POS: u64 = 0x53E25C7ADC65CCAE; const HEADING: u64 = 0xBA3B9AE430D463F9; const FREEZE: u64 = 0x294E68AB82610485; const TOUCH: u64 = 0xF6BAC47309907DF6; const FAR: u64 = 0x58378840A04BF80F; const MISSION: u64 = 0xF7D1A79123E63D77; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4;
const DELETE_PED: u64 = 0x066C9A3A33F10EBF; const DELETE: u64 = 0x42E65B68B32C7387; const BLOCK: u64 = 0x9268240B607556B2; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const USING: u64 = 0xA837DD93CB2953EE;
const CAM: u64 = 0xD81D29F467466460; const CAM_AIM: u64 = 0xE3C5BF3D6B74C6CB; const CAM_SHOW: u64 = 0x1B6BD1B0CCD7EE98; const CAM_END: u64 = 0x2802AEBAB1981F49; const CAM_IS: u64 = 0x89B028FBEAC52BA8; const ASPECT: u64 = 0xF9F0FE6C20641BA6; const HOLD_OFF: u64 = 0xF863094301664992;
const ON_SCREEN: u64 = 0x3374F13934AF2850;
const NEEDED: [u64; 32] = [PLAYER, POSITION, IN_CAR, DEAD, HOUR, MINUTE, LIGHT, EXISTS, MODEL, REQUEST, LOADED, VALID, RELEASE, SET_POS, HEADING, FREEZE, TOUCH, FAR, MISSION, DISPLAY, ALPHA, DELETE_PED, DELETE, BLOCK, IN_PLACE, AT_SEAT, USING, CAM, CAM_AIM, CAM_SHOW, CAM_END, CAM_IS];
const BUILD: u32 = 1794606036;
static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryPromenade88 {s}")) { unsafe { logLine(c.as_ptr()) } } }
fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
fn call(id: u64, a: &[u64]) { raw(id, a); }
fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
fn f(v: f32) -> u64 { v.to_bits() as u64 }
fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
fn joaat(s: &str) -> u32 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) }
fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
fn ours(e: Id, key: u64) -> bool { e != Id::default() && yes(EXISTS, &[e.0, e.1]) && raw(MODEL, &[e.0, e.1]).is_some_and(|m| m[0] == key) }
fn erase(e: &mut Id, person: bool) { if *e != Id::default() { let mut c = *e; call(if person { DELETE_PED } else { DELETE }, &[&mut c as *mut Id as u64]); } *e = Id::default(); }
fn ago(ms: u64) -> Instant { Instant::now().checked_sub(Duration::from_millis(ms)).unwrap_or_else(Instant::now) }
fn beside() -> std::path::PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.to_path_buf())).unwrap_or_default() }
fn mods() -> std::path::PathBuf { beside().join("mods") }
/// A test run of mine: only then the settings may give orders, and his drawer stays shut (LegendaryWatch.txt begins with "on").
fn watched() -> bool { std::fs::read_to_string(mods().join("LegendaryWatch.txt")).is_ok_and(|s| s.trim_start().starts_with("on")) }
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(folder: &str, name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let p = mods().join("Standing41D").join("sounds").join(folder).join(format!("{name}.wav")); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
/// A thing of the promenade that this plugin keeps because it changes: the arches, the page under the marquee, the letters.
struct Piece { key: u64, at: V, turn: f32, id: Id, since: Instant, shown: bool, bad: u8 }
impl Piece {
    fn new(key: u64, at: V, turn: f32) -> Piece { Piece { key, at, turn, id: Id::default(), since: ago(1000), shown: true, bad: 0 } }
    fn keep(&mut self) -> bool {
        if self.key == 0 || self.bad > 4 || self.since.elapsed().as_millis() < 100 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(self.at); let mut e = Id::default(); self.since = Instant::now(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); self.id = e; self.set(); call(FAR, &[e.0, e.1, 175]); call(MISSION, &[e.0, e.1, 1, 1]); call(DISPLAY, &[e.0, e.1, 0]); self.shown = false; true
    }
    fn set(&self) { let e = self.id; let w = world(self.at); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(self.turn)]); }
    fn go(&mut self, at: V, turn: f32) { if self.at != at || self.turn != turn { self.at = at; self.turn = turn; if self.standing() { self.set(); } } }
    fn show(&mut self, on: bool) { if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn standing(&self) -> bool { self.id != Id::default() }
    fn end(&mut self) { erase(&mut self.id, false); self.bad = 0; }
}
/// One of several in the same place is seen; the old one stays until the new one is there.
fn only(set: &mut [Piece], k: Option<usize>) { match k { None => for p in set { p.show(false); }, Some(k) if set.get(k).is_some_and(|p| p.standing()) => for (i, p) in set.iter_mut().enumerate() { p.show(i == k); }, _ => {} } }
// ---- what the club tells: every beat of the music that plays there (LegendaryClub86)
static BEAT: AtomicU32 = AtomicU32::new(0); static EAR: AtomicU32 = AtomicU32::new(0);
extern "C" fn heard(_: *const c_char, json: *const c_char, _: *mut c_void) { if json.is_null() { return } let Ok(j) = (unsafe { CStr::from_ptr(json) }.to_str()) else { return }; if j.contains("\"beat\"") { BEAT.fetch_add(1, AcqRel); } }

// ---- people
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Going }
struct Guest { key: u64, id: Id, life: Life, since: Instant, act: u32, turn: u32, until: f32, alpha: i32, bad: u32 }
const STAND: f32 = 1.045;
/// The evening's guests, and the two at the list: a man in black, a lady.
const LOOKS: [u64; 12] = [0x2F494440329FBCE4, 0x7059B405E39238C3, 0x14025792E77E3CF0, 0xF383E91505DB5484, 0x91D8F38C82134E06, 0x9E64B8BEF9416991, 0xF404154F7CFDECAE, 0xD4CB29AF7A2C9401, 0x5E71AA00C46D8770, 0x462CA4008CE9CB29, 0xFD8BE3600D59CC8B, 0x7CA631FEDD1F9B70];
fn looks(i: usize, n: usize) -> u64 { match who(i).2 { Does::Host => [0x2F494440329FBCE4, 0x89A3BC354DEDF6D7][i % 2], _ => LOOKS[(i * 5 + n) % LOOKS.len()] } }
struct Scene<'a> { visit: u32, him: V, set: &'a Settings }
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), life: Life::None, since: ago(9000), act: 0, turn: 0, until: 0., alpha: 0, bad: 0 } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn spot(&self, i: usize, s: &Settings) -> (V, [f32; 2], Does) { let (mut p, l, d) = who(i); if sits(d) { p[2] += s.cushion; p[0] += l[0] * s.back; p[1] += l[1] * s.back; } (p, l, d) }
    fn begin(&mut self, i: usize, name: &str, s: &Settings) { let (at, look, does) = self.spot(i, s); let Id(a, b) = self.id; self.act = joaat(name); let w = world(at);
        if sits(does) { call(AT_SEAT, &[a, b, self.act as u64, xy(w), f(w[2]), f(heading(look)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } else { call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); } }
    fn put(&self, p: V, up: f32, look: [f32; 2]) { let w = world(p); let Id(a, b) = self.id; call(SET_POS, &[a, b, xy(w), f(w[2] + up), 1, 0, 1, f(0.)]); call(HEADING, &[a, b, f(heading(look))]); }
    fn keep(&mut self, i: usize, wanted: bool, s: &Scene) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { *self = Guest { turn: self.turn + 1, bad: self.bad, ..Guest::new() }; return false }
        if self.bad > 6 { return false } let (at, look, does) = self.spot(i, s.set); let sit = sits(does); let Id(a, b) = self.id;
        match self.life {
            Life::None => { if !wanted || self.ms() < 250 || !room::room(0) { return false } self.key = looks(i, s.visit as usize * 3 + self.bad as usize); call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world(at); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(look), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryPromenade88"); self.go(Life::None); return true }
                self.id = e; let Id(a, b) = e; call(DISPLAY, &[a, b, 0]); call(ALPHA, &[a, b, 0, 0]); call(BLOCK, &[a, b, 1]); if !sit { self.put(at, STAND, look); } self.alpha = 0; self.begin(i, act(i, self.turn), s.set); self.until = stay(i, self.turn); self.go(Life::Coming); true }
            Life::Coming => { if yes(USING, &[a, b, self.act as u64]) && self.ms() > 700 { if !sit { let z = place(self.id).map_or(1.0, |p| p[2] - at[2]); self.put(at, if (z - 1.0).abs() < 0.3 { z } else { 1.0 }, look); call(FREEZE, &[a, b, 1]); } call(DISPLAY, &[a, b, 1]); self.alpha = if gap(s.him, at) < 26.0 { 0 } else { 254 }; self.go(Life::Shown); }
                else if self.ms() > 6500 { log(&format!("guest {i} does not begin {}", act(i, self.turn))); self.bad += 1; self.turn += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Shown => { if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 800).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); } if !wanted { self.go(Life::Going); return false }
                if self.ms() as f32 > self.until * 1000.0 { let was = act(i, self.turn); self.turn += 1; self.until = stay(i, self.turn); if act(i, self.turn) != was { self.begin(i, act(i, self.turn), s.set); } self.since = ago(1000); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 700).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { erase(&mut self.id, true); let (t, b) = (self.turn, self.bad); *self = Guest { turn: t, bad: b, ..Guest::new() }; } false }
        }
    }
}

// ---- the fire in the bowls: the game's own flames, two in the small ones, four in the large
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_SET: u64 = 0x4F05327FC98B0C76; const FX_END: u64 = 0x863676D6BA6A670A;
struct Fire { id: Vec<i32>, asked: Instant, able: bool, big: f32, wide: f32 }
impl Fire {
    fn new() -> Fire { Fire { id: vec![0; FLAMES.len() * 4], asked: ago(5000), able: [FX_ASK, FX_IN, FX_USE, FX_START, FX_SET, FX_END].iter().all(|&n| unsafe { nativeExists(n) } != 0), big: 0.0, wide: 0.0 } }
    fn out(&mut self, k: usize) { if self.id[k] != 0 { call(FX_END, &[self.id[k] as u32 as u64, 0]); self.id[k] = 0; } }
    fn keep(&mut self, him: V, s: &Settings) {
        if !self.able { return } if (self.big, self.wide) != (s.flame, s.wide) { for k in 0..self.id.len() { self.out(k); } self.big = s.flame; self.wide = s.wide; }
        let pack = joaat("ent_core_amb") as u64; let near = s.flame > 0.0 && FLAMES.iter().any(|b| gap(b.0, him) < 50.0); if near && !yes(FX_IN, &[pack]) { if self.asked.elapsed().as_millis() > 800 { self.asked = Instant::now(); call(FX_ASK, &[pack]); } return }
        for (i, (at, r)) in FLAMES.iter().enumerate() { let on = near && gap(*at, him) < 55.0; let n = if *r > 0.3 { 4 } else { 2 };
            for k in 0..4 { let j = i * 4 + k; if !on || k >= n { self.out(j); continue } if self.id[j] != 0 { continue }
                let a = k as f32 / n as f32 * 6.2832 + i as f32; let w = world([at[0] + 0.55 * r * a.cos(), at[1] + 0.55 * r * a.sin(), at[2] - 0.03]); let big = s.flame * if *r > 0.3 { [0.95, 0.80, 0.90, 0.76][k] } else { [0.72, 0.62, 0.7, 0.6][k] };
                call(FX_USE, &[pack]); let id = raw(FX_START, &[joaat("ent_amb_fire_int_fireplace") as u64, xy(w), f(w[2]), 0, 0, f(big), 0, 0, 0, 0, 0]).map_or(0, |r| r[0] as u32 as i32); self.id[j] = id; if id != 0 { for (n, v) in [("width", s.wide), ("embercount", 0.10)] { call(FX_SET, &[id as u32 as u64, joaat(n) as u64, f(v), 0]); } } } }
    }
    fn end(&mut self) { for k in 0..self.id.len() { self.out(k); } }
}

// ---- his picture before the letters: three seconds to pose while the camera comes in, a flash, the world stands still behind a postcard's edge, and the picture is kept
const CLEAR: u64 = 0xE9500D321E10C3ED; const CAM_PUT: u64 = 0x611B6219061182BE; const PACE: u64 = 0xAF7AB7A9697D509F;
#[link(name = "ViceHook", kind = "raw-dylib")] unsafe extern "C" { fn captureScreen(path: *const c_char, overlay: i32) -> i32; fn captureScreenState(id: i32) -> i32; }
struct Shot { cam: u64, me: Id, since: Instant, clicked: bool, slow: bool, saved: i32, name: String }
impl Shot {
    fn eye(k: f32) -> V { let (a, b) = (PHOTO.2, LETTERS.0); let r = 0.90 - 0.18 * k; [b[0] + (a[0] - b[0]) * r, b[1] + (a[1] - b[1]) * r, a[2] - 0.08] }
    fn new(me: Id) -> Option<Shot> {
        let e = world(Shot::eye(0.0)); let a = world([LETTERS.0[0], LETTERS.0[1], LETTERS.0[2] + 1.42]); let c = raw(CAM, &[joaat("DEFAULT_SCRIPTED_CAMERA") as u64, xy(e), f(e[2]), 0, 0, f(54.0), 1, 2]).map_or(0, |r| r[0] as u32 as u64); if c == 0 || c == u32::MAX as u64 || !yes(CAM_IS, &[c]) { log("no camera to be had"); return None }
        call(CAM_AIM, &[c, xy(a), f(a[2])]); call(CAM_SHOW, &[1, 1, 600, 1, 0, 0]); let w = world(PHOTO.0); let Id(p, q) = me; call(SET_POS, &[p, q, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.)]); call(HEADING, &[p, q, f(heading(PHOTO.1))]); call(IN_PLACE, &[p, q, joaat("stand_cheer") as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]);
        Some(Shot { cam: c, me, since: Instant::now(), clicked: false, slow: false, saved: 0, name: String::new() }) }
    fn pace(&mut self, slow: bool) { if slow != self.slow { self.slow = slow; if unsafe { nativeExists(PACE) } != 0 { call(PACE, &[f(if slow { 0.02 } else { 1.0 })]); } } }
    /// the next free name in the folder of his pictures, beside the game's own folder
    fn file() -> Option<std::path::PathBuf> { let d = mods().parent()?.parent()?.join("Pictures"); std::fs::create_dir_all(&d).ok()?; (1..10000).map(|n| d.join(format!("Legendary {n:03}.png"))).find(|p| !p.exists()) }
    /// true: it is over
    fn step(&mut self) -> bool {
        let t = self.since.elapsed().as_secs_f32(); unsafe { blockGameInput(1 | 2 | 8); }
        if t < CLICK { let k = (t / CLICK).clamp(0.0, 1.0); let e = world(Shot::eye(k * k * (3.0 - 2.0 * k))); call(CAM_PUT, &[self.cam, xy(e), f(e[2])]);
            if t > 0.6 { let n = CString::new(format!("Smile!  {}", (CLICK - t).ceil() as i32)).unwrap_or_default(); unsafe { drawTextFont(n.as_ptr(), 0.978, 0.945, 0.026, 0xFFFFFFE6, 2, 3); } } return false }
        if !self.clicked { self.clicked = true; noise("prom", "shutter", PHOTO.2, 20.0, 0.9, false); if let Some(p) = Shot::file() { if let Ok(c) = CString::new(p.to_string_lossy().as_ref()) { self.saved = unsafe { captureScreen(c.as_ptr(), 0) }; self.name = p.file_name().map_or(String::new(), |n| n.to_string_lossy().into()); log(&format!("picture {} asked: {}", self.name, self.saved)); } } }
        if t > CLICK + 0.12 { self.pace(t < OVER - 0.25); }
        if self.saved > 0 { let s = unsafe { captureScreenState(self.saved) }; if s != 0 { log(&format!("picture {}: {}", self.name, if s == 1 { "kept" } else { "not kept" })); self.saved = 0; } }
        postcard((t - CLICK - 0.15) / 0.35, (OVER - t) / 0.3); let k = (1.0 - (t - CLICK) / 0.55).clamp(0.0, 1.0); if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, 0xFFFFFF00 | (245.0 * k * k) as u32); } } t > OVER }
    fn end(&mut self) { self.pace(false); if yes(CAM_IS, &[self.cam]) { call(CAM_SHOW, &[0, 1, 700, 1, 0, 0]); call(CAM_END, &[self.cam, 0]); } call(CLEAR, &[self.me.0, self.me.1, 0, 0]); unsafe { blockGameInput(0); } }
}
const CLICK: f32 = 3.2; const OVER: f32 = 6.6;
/// The white edge of a postcard with a thin gold line inside, and the house's name below.
fn postcard(come: f32, go: f32) {
    let k = come.clamp(0.0, 1.0).min(go.clamp(0.0, 1.0)); if k <= 0.0 { return } let a = (255.0 * k) as u32; let (w, g, ink) = (0xF7F2E600 | a, 0xC79A3E00 | a, 0x1B142600 | a); let (x, y, b) = (0.021, 0.037, 0.125);
    unsafe { drawRect(0.0, 0.0, 1.0, y, w); drawRect(0.0, 1.0 - b, 1.0, b, w); drawRect(0.0, y, x, 1.0 - b - y, w); drawRect(1.0 - x, y, x, 1.0 - b - y, w);
        let (p, q) = (0.0022, 0.0039); drawRect(x, y, 1.0 - 2.0 * x, q, g); drawRect(x, 1.0 - b - q, 1.0 - 2.0 * x, q, g); drawRect(x, y, p, 1.0 - b - y, g); drawRect(1.0 - x - p, y, p, 1.0 - b - y, g);
        drawTextFont(c"LEGENDARY".as_ptr(), x + 0.004, 1.0 - b + 0.024, 0.062, ink, 0, 5); drawTextFont(c"RESORT  &  CASINO".as_ptr(), 1.0 - x - 0.004, 1.0 - b + 0.030, 0.026, g, 2, 3); drawTextFont(c"Wish you were here".as_ptr(), 1.0 - x - 0.004, 1.0 - b + 0.064, 0.030, ink, 2, 5); }
}

struct Walk { arches: Vec<Piece>, pages: Vec<Piece>, names: Vec<Piece>, guests: Vec<Guest>, list: Vec<usize>, visit: u32, near: bool, fire: Fire, ask: i32, shot: Option<Shot>, order: Vec<usize> }
impl Walk {
    fn new() -> Walk { let set = |k: &[u64], o: (V, f32)| k.iter().map(|&k| Piece::new(k, o.0, o.1)).collect::<Vec<_>>(); Walk { arches: set(&ARCHES, GATE), pages: set(&PAGES, BOARD), names: set(&NAMES, LETTERS), guests: (0..PEOPLE).map(|_| Guest::new()).collect(), list: vec![], visit: 0, near: false, fire: Fire::new(), ask: 0, shot: None, order: vec![] } }
    fn people(&self) -> usize { self.guests.iter().filter(|g| g.id != Id::default()).count() }
    fn hush(&mut self) { if self.ask > 0 { unsafe { hudPromptDelete(self.ask); } } self.ask = 0; }
    fn clear(&mut self) { self.hush(); if let Some(mut s) = self.shot.take() { s.end(); } self.fire.end(); for p in self.arches.iter_mut().chain(&mut self.pages).chain(&mut self.names) { p.end(); } for g in &mut self.guests { erase(&mut g.id, true); *g = Guest::new(); } }
}
static mut WALK: Option<Walk> = None;
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::PROMENADE, 0); let e = EAR.swap(0, AcqRel); if e != 0 { unsafe { eventUnsubscribe(e as i32); } } unsafe { if let Some(r) = WALK.as_mut() { r.clear(); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let file = mods().join("LegendaryPromenade88.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default());
    let e = unsafe { eventSubscribe(MODULE, c"legendary.beat".as_ptr(), heard, std::ptr::null_mut()) }; if e > 0 { EAR.store(e as u32, Release); } unsafe { WALK = Some(Walk::new()); } let q = unsafe { WALK.as_mut().unwrap() }; log(&format!("ready: {PEOPLE} places, {} lamps, hears the club {}", LAMPS.len(), e > 0));
    let (mut last, mut looked, mut told, mut sorted, mut clock, mut turn, mut wait) = (Instant::now(), Instant::now(), Instant::now(), ago(9000), 0.0f32, 0usize, 400u32); let (mut beat, mut beat_at) = (0u32, ago(9000));
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.5); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); room::mine(room::PROMENADE, q.people()); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; log("settings read"); } }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03]; let d = off(feet);
        // seen from the balconies and the terrace as well
        let far = gap(feet, [-42.0, 82.0, 0.0]); if !set.on || far > 185.0 || feet[2] > 60.0 { if q.people() > 0 || q.arches.iter().any(|p| p.standing()) { q.clear(); q.visit += 1; log("put away"); } wait = 400; continue } wait = 0;
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let night = dark(hour, minute);
        let b = BEAT.load(Acquire); if b != beat { beat = b; beat_at = Instant::now(); } let pulse = beat_at.elapsed().as_secs_f32();
        let mut made = false; for p in q.arches.iter_mut().chain(&mut q.pages).chain(&mut q.names) { if !made { made = p.keep(); } }
        only(&mut q.arches, Some((pulse < PULSE && d < 90.0) as usize)); only(&mut q.pages, Some(page(clock))); only(&mut q.names, Some(letters(clock, night > 0.3 || q.shot.is_some())));
        // the people: as he comes along the deck
        room::far(d); let come = d < 45.0 || q.near && d < 60.0; if come && (!q.near || turn % 600 == 0) { q.list = list(q.visit, night > 0.5, set.queue, set.lounge); } if !come && q.near { q.visit += 1; } q.near = come; let at_letters = gap(feet, PHOTO.0) < 6.5 && d < 60.0;
        { let s = Scene { visit: q.visit, him: feet, set: &set }; for k in 0..q.list.len() { if made { break } let i = q.list[k]; let mine = matches!(who(i).2, Does::Pose | Does::Shoot) && at_letters; made |= q.guests[i].keep(i, q.near && !mine, &s); } for i in 0..PEOPLE { if q.guests[i].life != Life::None && !q.list.contains(&i) { q.guests[i].keep(i, false, &s); } } }
        q.fire.keep(feet, &set);
        // his picture: the place before the letters
        if let Some(s) = q.shot.as_mut() { if s.step() || yes(DEAD, &[me.0, me.1]) { let mut s = q.shot.take().unwrap(); s.end(); } }
        else { let free = gap(feet, PHOTO.0) < 1.5 && (feet[2] - PHOTO.0[2]).abs() < 0.8 && !yes(IN_CAR, &[me.0, me.1, 0]) && !yes(DEAD, &[me.0, me.1]) && unsafe { gameInView() } != 0;
            if free && q.ask == 0 { q.ask = unsafe { hudPrompt(c"Take a picture".as_ptr()) }; } else if !free && q.ask != 0 { q.hush(); } if q.ask > 0 && unsafe { hudPromptPressed(q.ask) } != 0 { q.hush(); q.shot = Shot::new(me); } }
        // the lamps nearest to him; the fire burns by day as well, faintly
        if set.lamps > 0.0 { if sorted.elapsed().as_millis() > 400 { sorted = Instant::now(); let mut o: Vec<usize> = (0..LAMPS.len()).filter(|&i| gap(LAMPS[i].1, feet) < 55.0).collect(); o.sort_by(|&a, &b| (gap(LAMPS[a].1, feet) / LAMPS[a].3).total_cmp(&(gap(LAMPS[b].1, feet) / LAMPS[b].3))); o.truncate(24); q.order = o; }
            for &i in &q.order { let l = LAMPS[i]; let n = if l.0.starts_with("bowl") { night.max(0.12) } else { night }; if n <= 0.02 { continue } let w = world(l.1); call(LIGHT, &[xy(w), f(w[2]), l.2[0] as u64, l.2[1] as u64, l.2[2] as u64, f(l.3 * 1.35), f(lamp(i, clock, pulse) * n * set.lamps * set.power)]); } }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); log(&format!("{} people of {}, pieces {}, flames {}, lamps {}, beat {beat}, he is {d:.1} m off, night {night:.2}", q.people(), q.list.len(), q.arches.iter().chain(&q.pages).chain(&q.names).filter(|p| p.standing()).count(), q.fire.id.iter().filter(|i| **i != 0).count(), q.order.len())); }
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

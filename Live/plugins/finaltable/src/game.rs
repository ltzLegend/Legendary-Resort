//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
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
pub fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryFinal87 {s}")) { unsafe { logLine(c.as_ptr()) } } }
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
// ---- what the casino floor tells (LegendaryFloor41, final41.rs)
static MAIL: Mutex<Vec<Option<Table>>> = Mutex::new(Vec::new()); static HIS: AtomicU32 = AtomicU32::new(0); static EARS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
extern "C" fn heard(name: *const c_char, json: *const c_char, _: *mut c_void) { if name.is_null() || json.is_null() { return } let (Ok(n), Ok(j)) = (unsafe { CStr::from_ptr(name) }.to_str(), unsafe { CStr::from_ptr(json) }.to_str()) else { return };
    if n == "legendary.final" { if let Ok(mut m) = MAIL.lock() { if m.len() < 64 { m.push(hear(j)); } } } else if n == "legendary.bracelet" { HIS.store(1 + (number(j, "his") == Some(1)) as u32, Release); } }
// ---- noises
fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
fn noise(folder: &str, name: &str, at: V, range: f32, volume: f32, again: bool) -> i32 { if volume <= 0.0 { return 0 } let p = mods().join("Standing41D").join("sounds").join(folder).join(format!("{name}.wav")); let w = world(at); unsafe { audioPlayAt(wide(&p).as_ptr(), Xyz(w[0], w[1], w[2], 0.0), range, volume.min(1.0), again as i32) } }
/// A thing of the stage that this plugin keeps: pictures, figures, cards, rings, the bracelet.
struct Piece { key: u64, at: V, turn: f32, id: Id, since: Instant, shown: bool, bad: u8 }
impl Piece {
    fn new(key: u64, at: V) -> Piece { Piece { key, at, turn: TURN, id: Id::default(), since: ago(1000), shown: true, bad: 0 } }
    fn keep(&mut self) -> bool {
        if self.key == 0 || self.bad > 4 || self.since.elapsed().as_millis() < 100 { return false }
        if self.id != Id::default() { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } return false }
        if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad += 1; log(&format!("the game does not know the model {:016X}", self.key)); } else { call(REQUEST, &[self.key, 0]); } self.since = Instant::now(); return false }
        let w = world(self.at); let mut e = Id::default(); self.since = Instant::now(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return true }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); self.id = e; self.set(); call(FAR, &[e.0, e.1, 90]); call(MISSION, &[e.0, e.1, 1, 1]); call(DISPLAY, &[e.0, e.1, 0]); self.shown = false; true
    }
    fn set(&self) { let e = self.id; let w = world(self.at); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(self.turn)]); }
    fn go(&mut self, at: V, turn: f32) { if self.at != at || self.turn != turn { self.at = at; self.turn = turn; if self.standing() { self.set(); } } }
    fn show(&mut self, on: bool) { if self.id != Id::default() && self.shown != on { call(DISPLAY, &[self.id.0, self.id.1, on as u64]); self.shown = on; } }
    fn standing(&self) -> bool { self.id != Id::default() }
    fn end(&mut self) { erase(&mut self.id, false); self.bad = 0; }
}
/// One of several in the same place is seen; the old one stays until the new one is there.
fn only(set: &mut [Piece], k: Option<usize>) { match k { None => for p in set { p.show(false); }, Some(k) if set.get(k).is_some_and(|p| p.standing()) => for (i, p) in set.iter_mut().enumerate() { p.show(i == k); }, _ => {} } }
/// Places on the screen that change together, a number or a row of cards: the next ones are made out of sight and all of them turned at once.
struct Row { at: Vec<V>, now: Vec<Option<Piece>>, next: Vec<Option<Piece>>, want: Vec<Option<u64>>, since: Instant }
impl Row {
    fn new(at: &[V]) -> Row { Row { at: at.to_vec(), now: at.iter().map(|_| None).collect(), next: at.iter().map(|_| None).collect(), want: vec![None; at.len()], since: ago(1000) } }
    fn set(&mut self, w: &[Option<u64>]) { if self.want[..] != *w { self.want = w.to_vec(); self.since = Instant::now(); } }
    fn is(p: &Option<Piece>, k: Option<u64>) -> bool { p.as_ref().map(|p| p.key) == k }
    /// One step of the work; true if something was made. A number that still runs is waited for.
    fn step(&mut self, rest: u128) -> bool {
        if self.since.elapsed().as_millis() < rest { return false } let mut ready = true;
        for i in 0..self.at.len() {
            let w = self.want[i]; if Self::is(&self.now[i], w) { if let Some(p) = &mut self.now[i] { if p.keep() { return true } ready &= p.standing(); } continue }
            if !Self::is(&self.next[i], w) { if let Some(mut p) = self.next[i].take() { p.end(); } self.next[i] = w.map(|k| Piece::new(k, self.at[i])); }
            if let Some(p) = &mut self.next[i] { if p.keep() { return true } if p.bad > 4 { continue } ready &= p.standing(); }
        }
        if !ready { return false }
        for i in 0..self.at.len() { let w = self.want[i]; if Self::is(&self.now[i], w) { if let Some(p) = &mut self.now[i] { p.show(true); } if let Some(mut p) = self.next[i].take() { p.end(); } continue } if let Some(mut p) = self.now[i].take() { p.end(); } self.now[i] = self.next[i].take(); if let Some(p) = &mut self.now[i] { p.show(true); } }
        false
    }
    fn end(&mut self) { for p in self.now.iter_mut().chain(&mut self.next) { if let Some(mut p) = p.take() { p.end(); } } for w in &mut self.want { *w = None; } }
    fn count(&self) -> usize { self.now.iter().flatten().filter(|p| p.standing()).count() }
}
/// An amount: nine figures and two commas.
fn amount(digit: &[V; 9], comma: &[V; 2]) -> Row { let mut a = digit.to_vec(); a.extend(comma); Row::new(&a) }
fn spell(n: Option<u64>) -> Vec<Option<u64>> { match n { None => vec![None; 11], Some(n) => { let (d, c) = figures(n); d.iter().map(|d| d.map(|d| DIGIT[d])).chain(c.iter().map(|&c| c.then_some(SIGNS[1]))).collect() } } }

// ---- people
#[derive(Clone, Copy, PartialEq, Debug)] enum Life { None, Loading, Coming, Shown, Going }
struct Guest { key: u64, id: Id, life: Life, since: Instant, act: u32, turn: u32, until: f32, alpha: i32, bad: u32, moved: Instant }
const STAND: f32 = 1.045;
/// The evening's guests (a woman or a man), the two at the desk, the crew in black, the lady who leads through the evening.
const AUDIENCE: [(u64, bool); 12] = [(0x2F494440329FBCE4, true), (0x7059B405E39238C3, false), (0x14025792E77E3CF0, true), (0xF383E91505DB5484, false), (0x91D8F38C82134E06, false), (0x9E64B8BEF9416991, true), (0xF404154F7CFDECAE, false), (0xD4CB29AF7A2C9401, true), (0x5E71AA00C46D8770, false), (0x462CA4008CE9CB29, true), (0xFD8BE3600D59CC8B, false), (0x7CA631FEDD1F9B70, true)];
const DESK: [(u64, bool); 2] = [(0x37E46824DE0001A9, false), (0x05FE32FB3876D61D, true)]; const CREW: [(u64, bool); 3] = [(0x89A3BC354DEDF6D7, false), (0x89A3BC354DEDF6D7, false), (0x45670CEA19FC6EFF, true)]; const LADY: (u64, bool) = (0x2F494440329FBCE4, true);
fn looks(i: usize, n: usize) -> (u64, bool) { match who(i).2 { Does::Talk => DESK[i - 28], Does::Film => CREW[i - 30], Does::Runner => CREW[2], Does::Host => LADY, _ => AUDIENCE[(i * 5 + n) % AUDIENCE.len()] } }
/// What a seated person's hands say, over the way he sits: joy, sorrow, talk; first the men's, then the women's (the clips are those of the casino floor's cheers.rs).
type Clip = (&'static str, &'static str); const M: &str = "gameplay@gestures@amb@male@neutral@sitting"; const MC: &str = "gameplay@gestures@amb@male@common@sitting"; const W: &str = "gameplay@gestures@amb@female@neutral@sitting"; const WC: &str = "gameplay@gestures@amb@female@common@sitting"; const WS: &str = "gameplay@gestures@amb@female@common@silent@sitting";
const GLAD: [&[Clip]; 2] = [&[(M, "mnu_pos_cheer_fronthigh_lr_001"), (M, "mnu_pos_cheer_fronthigh_r_003"), (MC, "m_pos_cheer_frontmid_lr_002"), (M, "mnu_pos_cheer_fronthigh_lr_003"), (MC, "m_pos_cheer_frontmid_lr_004"), (M, "mnu_pos_cheer_fronthigh_r_006")], &[(WC, "f_cheer_punct_fronthigh_lr_001"), (WC, "f_cheer_punct_fronthigh_r_002"), (WS, "f_pos_cheer_fronthigh_lr_002"), (WC, "f_cheer_punct_frontmid_r_001"), (WS, "f_pos_cheer_frontmid_lr_001")]];
const SORRY: [&[Clip]; 2] = [&[(M, "mnu_frust_dismiss_fronthigh_lr_001"), (M, "mnu_frustr_openarms_sidemid_lr_002"), (M, "mnu_frust_dismiss_frontmid_r_001")], &[(W, "fnu_frust_dismiss_frontmid_lr_001"), (WS, "f_desp_shrug_sidemid_lr_001"), (W, "fnu_con_shrug_sidemid_lr_003")]];
const TALK: [&[Clip]; 2] = [&[(M, "neut_neutr_punct_frontmid_lr_001"), (M, "mnu_con_punct_frontmid_lr_003"), (M, "neut_con_punct_sidemid_lr_002"), (M, "neut_neutr_punct_frontmid_r_003"), (M, "neut_con_punct_frontmid_lr_004")], &[(W, "neut_neu_punct_frontmid_r_005"), (W, "fnu_con_punct_frontmid_lr_002"), (W, "fnu_pos_punct_frontmid_lr_001"), (W, "fnu_con_punct_frontmid_lr_003")]];
const CLIP_ASK: u64 = 0xCDE06B4B579D5D52; const CLIP_IN: u64 = 0xFF64BF35D8009017; const CLIP_PLAY: u64 = 0xB818030E885E113A;
fn gesture(id: Id, c: Clip) -> bool {
    if [CLIP_ASK, CLIP_IN, CLIP_PLAY].iter().any(|&n| unsafe { nativeExists(n) } == 0) { return true } let (d, k) = (joaat(c.0), joaat(c.1)); if !yes(CLIP_IN, &[d as u64]) { call(CLIP_ASK, &[d as u64]); return false }
    #[repr(C, align(16))] struct Block([u8; 0x100]); let mut b = Block([0; 0x100]); let mut put = |at: usize, v: [u8; 4]| b.0[at..at + 4].copy_from_slice(&v);
    put(0x08, d.to_le_bytes()); put(0x0C, k.to_le_bytes()); put(0x14, 1f32.to_le_bytes()); put(0x18, 1f32.to_le_bytes()); put(0x20, 0.28f32.to_le_bytes()); put(0x24, 0.40f32.to_le_bytes()); put(0x28, (-1i32).to_le_bytes()); put(0x40, 1u32.to_le_bytes()); put(0x48, 0x8000u32.to_le_bytes()); put(0x50, (-1f32).to_le_bytes());
    call(CLIP_PLAY, &[id.0, id.1, b.0.as_ptr() as u64]); true
}
#[derive(Clone, Copy, PartialEq, Debug)] enum Feel { Glad, Sorry }
struct Scene<'a> { visit: u32, him: V, set: &'a Settings, tense: bool, /** what has just happened, and how long ago (ms) */ feel: Option<(Feel, u32)> }
impl Guest {
    fn new() -> Guest { Guest { key: 0, id: Id::default(), life: Life::None, since: ago(9000), act: 0, turn: 0, until: 0., alpha: 0, bad: 0, moved: ago(60000) } }
    fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
    fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
    fn spot(&self, i: usize, s: &Settings) -> (V, [f32; 2], Does) { let (mut p, l, d) = who(i); if sits(d) { p[2] += if d == Does::Talk { s.desk } else { s.cushion }; p[0] += l[0] * s.back; p[1] += l[1] * s.back; } (p, l, d) }
    fn begin(&mut self, i: usize, name: &str, s: &Settings) { let (at, look, does) = self.spot(i, s); let Id(a, b) = self.id; self.act = joaat(name); let w = world(at);
        if sits(does) { call(AT_SEAT, &[a, b, self.act as u64, xy(w), f(w[2]), f(heading(look)), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } else { call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 0, 0, f(-1.0), 0]); } }
    fn put(&self, p: V, up: f32, look: [f32; 2]) { let w = world(p); let Id(a, b) = self.id; call(SET_POS, &[a, b, xy(w), f(w[2] + up), 1, 0, 1, f(0.)]); call(HEADING, &[a, b, f(heading(look))]); }
    fn keep(&mut self, i: usize, wanted: bool, s: &Scene) -> bool {
        if self.id != Id::default() && !ours(self.id, self.key) { *self = Guest { turn: self.turn + 1, bad: self.bad, ..Guest::new() }; return false }
        if self.bad > 6 { return false } let (at, look, does) = self.spot(i, s.set); let sit = sits(does); let Id(a, b) = self.id; let n = s.visit as usize * 3 + self.bad as usize; let woman = looks(i, n).1 as usize;
        match self.life {
            Life::None => { if !wanted || self.ms() < 250 || !room::room(0) { return false } self.key = looks(i, n).0; call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
            Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::None); return false } if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.bad += 1; self.go(Life::None); } return false }
                let w = world(at); let mut e = Id::default(); let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], w[2] + 0.045, 0.), heading(look), &mut e) }; call(RELEASE, &[self.key]); if ok == 0 || e == Id::default() { room::refused("LegendaryFinal87"); self.go(Life::None); return true }
                self.id = e; let Id(a, b) = e; call(DISPLAY, &[a, b, 0]); call(ALPHA, &[a, b, 0, 0]); call(BLOCK, &[a, b, 1]); if !sit { self.put(at, STAND, look); } self.alpha = 0; self.begin(i, act(i, self.turn, s.tense), s.set); self.until = stay(i, self.turn); self.go(Life::Coming); true }
            Life::Coming => { if yes(USING, &[a, b, self.act as u64]) && self.ms() > 700 { if !sit { let z = place(self.id).map_or(1.0, |p| p[2] - at[2]); self.put(at, if (z - 1.0).abs() < 0.3 { z } else { 1.0 }, look); call(FREEZE, &[a, b, 1]); } call(DISPLAY, &[a, b, 1]); self.alpha = if (s.him[0] - at[0]).hypot(s.him[1] - at[1]) < 26.0 { 0 } else { 254 }; self.go(Life::Shown); }
                else if self.ms() > 6500 { log(&format!("guest {i} does not begin {}", act(i, self.turn, s.tense))); self.bad += 1; self.turn += 1; erase(&mut self.id, true); self.go(Life::None); } false }
            Life::Shown => { if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 800).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); } if !wanted { self.go(Life::Going); return false }
                let dice = mix(i as u32 * 13 + self.turn, s.visit); let free = self.moved.elapsed().as_millis() > 5200;
                if let Some((how, ms)) = s.feel { if free && ms > dice % 900 && ms < 3500 { match (does, how) {
                    (Does::Stand, Feel::Glad) if dice % 5 != 0 => { let n = if act(i, self.turn, s.tense).contains("drink") { "stand_cheer_drink" } else { "stand_cheer" }; self.begin(i, n, s.set); self.until = 4.6 + (i % 4) as f32 * 0.5; self.since = ago(1000); self.moved = Instant::now(); return false }
                    (Does::Watch, _) => { let l = if how == Feel::Glad { GLAD } else { SORRY }[woman]; if gesture(self.id, l[(dice as usize / 7) % l.len()]) { self.moved = Instant::now(); } return false } _ => {} } } }
                // the two at the desk talk with their hands
                if does == Does::Talk && self.moved.elapsed().as_millis() > 2600 + (dice % 2600) as u128 { let k = TALK[woman]; if gesture(self.id, k[mix(self.ms() as u32, dice) as usize % k.len()]) { self.moved = Instant::now(); } return false }
                if self.ms() as f32 > self.until * 1000.0 { self.turn += 1; self.until = stay(i, self.turn); self.begin(i, act(i, self.turn, s.tense), s.set); self.since = ago(1000); } false }
            Life::Going => { let k = 255 - (self.ms() as i32 * 255 / 700).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { erase(&mut self.id, true); let (t, b) = (self.turn, self.bad); *self = Guest { turn: t, bad: b, ..Guest::new() }; } false }
        }
    }
}

// ---- sparks at the four corners of the stage, and gold paper that comes down
const FX_ASK: u64 = 0x43F2B1700D4DCAC4; const FX_IN: u64 = 0x6EC70A299A448D0D; const FX_USE: u64 = 0x3DCB22ED5EF24F80; const FX_START: u64 = 0x98DF1D7AC33CD18C; const FX_END: u64 = 0x863676D6BA6A670A;
const FIRE: [(V, f32); 6] = [([97.35, 0.95, 7.36], 1.7), ([103.45, 0.95, 7.36], 1.7), ([96.60, -3.60, 7.36], 1.9), ([104.20, -3.60, 7.36], 1.9), ([96.35, -5.20, 7.10], 1.6), ([104.45, -5.20, 7.10], 1.6)];
struct Fire { id: [i32; 6], asked: Instant, able: bool }
impl Fire {
    fn new() -> Fire { Fire { id: [0; 6], asked: ago(5000), able: [FX_ASK, FX_IN, FX_USE, FX_START, FX_END].iter().all(|&n| unsafe { nativeExists(n) } != 0) } }
    fn keep(&mut self, on: bool, near: bool) {
        if !self.able { return } let pack = joaat("ent_core_amb") as u64; if near && !yes(FX_IN, &[pack]) { if self.asked.elapsed().as_millis() > 800 { self.asked = Instant::now(); call(FX_ASK, &[pack]); } return }
        for i in 0..6 { if on && self.id[i] == 0 { let w = world(FIRE[i].0); call(FX_USE, &[pack]); let r = raw(FX_START, &[joaat("ent_amb_fire_sparkler") as u64, xy(w), f(w[2]), 0, 0, f(FIRE[i].1), 0, 0, 0, 0, 0]); self.id[i] = r.map_or(0, |r| r[0] as i32); } if !on && self.id[i] != 0 { call(FX_END, &[self.id[i] as u32 as u64, 0]); self.id[i] = 0; } }
    }
}
fn on_screen(p: V) -> Option<[f32; 2]> { #[repr(C, align(16))] struct Out([f32; 4]); let w = world(p); let (mut x, mut y) = (Out([f32::NAN; 4]), Out([f32::NAN; 4])); let r = raw(ON_SCREEN, &[xy(w), f(w[2]), &mut x as *mut _ as u64, &mut y as *mut _ as u64])?; if r[0] & 0xFF == 0 || !x.0[0].is_finite() || !y.0[0].is_finite() { return None } Some([x.0[0], y.0[0]]) }
/// `t`: seconds since it began. Every flake has its own way down, its own colour and its own turning.
fn paper(t: f32) -> (u32, u32) {
    let mut n = (0, 0); if unsafe { nativeExists(ON_SCREEN) } == 0 || t > 17.0 { return n }
    const TINT: [u32; 6] = [0xFFD166FF, 0xF6F1DEFF, 0xFFB627FF, 0xB07CFFFF, 0xFFE9A8FF, 0x5DA9FFFF];
    for k in 0..150u32 {
        let h = mix(k, 87); let a = |s: u32| ((h >> s) & 255) as f32 / 255.0; let start = 0.3 + 6.5 * a(0); let q = t - start; if q < 0.0 { continue } let fall = 0.72 + 0.5 * a(8); let z = 12.4 - fall * q; if z < 7.36 { continue }
        let p: V = [97.2 + 6.4 * a(16) + 0.28 * (q * (1.6 + a(4)) + 6.0 * a(20)).sin(), -4.6 + 6.0 * a(24) + 0.24 * (q * 1.9 + 9.0 * a(12)).cos(), z];
        n.0 += 1; let Some(c) = on_screen(p) else { continue }; let Some(u) = on_screen([p[0], p[1], p[2] + 0.055]) else { continue }; let s = (u[1] - c[1]).abs().clamp(0.0006, 0.02);
        let (turn, tip) = (q * (3.0 + 4.0 * a(10)) + 6.0 * a(2), (q * (4.0 + 5.0 * a(18))).cos().abs().max(0.12)); let (sn, cs) = turn.sin_cos(); let r = 9.0 / 16.0; let e = |x: f32, y: f32| [c[0] + (x * cs - y * tip * sn) * s * r, c[1] + (x * sn + y * tip * cs) * s];
        let v = [e(-1.0, -0.6), e(1.0, -0.6), e(1.0, 0.6), e(-1.0, 0.6)]; let o = ((z - 7.36) / 0.5).min(1.0) * (q / 0.2).min(1.0); let c = TINT[k as usize % 6] & !255 | (235.0 * o) as u32;
        unsafe { drawPoly([v[0][0], v[0][1], v[1][0], v[1][1], v[2][0], v[2][1], v[3][0], v[3][1]].as_ptr(), 4, c); } n.1 += 1;
    } n
}

struct Stage { show: Vec<Piece>, rings: [Vec<Piece>; 2], cards: Row, pot: Row, you: Row, champ: Row, prize: Piece, guests: Vec<Guest>, list: Vec<usize>, visit: u32, near: bool, busy: bool, murmur: i32, gain: f32, sent: f32, heart: i32, beat: f32, fire: Fire }
impl Stage {
    fn new() -> Stage { let at: Vec<V> = YOU_CARDS.iter().chain(&CHAMP_CARDS).chain(&BOARD_CARDS).copied().collect();
        Stage { show: SHOW.iter().map(|&k| Piece::new(k, SCREEN)).collect(), rings: [HALO_CALM, HALO_ALLIN].map(|h| vec![Piece::new(h[0], RING_1), Piece::new(h[1], RING_2)]), cards: Row::new(&at), pot: amount(&POT_DIGIT, &POT_COMMA), you: amount(&YOU_DIGIT, &YOU_COMMA), champ: amount(&CHAMP_DIGIT, &CHAMP_COMMA), prize: Piece::new(BRACELET[0], PRIZE), guests: (0..PEOPLE).map(|_| Guest::new()).collect(), list: vec![], visit: 0, near: false, busy: false, murmur: 0, gain: 0.0, sent: -1.0, heart: 0, beat: 0.0, fire: Fire::new() } }
    fn people(&self) -> usize { self.guests.iter().filter(|g| g.id != Id::default()).count() }
    fn quiet(&mut self) { for n in [self.murmur, self.heart] { if n > 0 { unsafe { audioStop(n); } } } self.murmur = 0; self.heart = 0; self.gain = 0.0; self.beat = 0.0; self.sent = -1.0; }
    fn clear(&mut self) { self.quiet(); self.fire.keep(false, false); for p in self.show.iter_mut().chain(self.rings.iter_mut().flatten()) { p.end(); } self.prize.end(); for r in [&mut self.cards, &mut self.pot, &mut self.you, &mut self.champ] { r.end(); } for g in &mut self.guests { erase(&mut g.id, true); *g = Guest::new(); } }
}
static mut STAGE_: Option<Stage> = None;
extern "C" fn unload() { STOP.store(true, Release); room::mine(room::FINAL, 0); if let Ok(mut e) = EARS.lock() { for i in e.drain(..) { unsafe { eventUnsubscribe(i); } } } unsafe { if let Some(r) = STAGE_.as_mut() { r.clear(); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let file = mods().join("LegendaryFinal87.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.show.clone(); let mut seen = watched();
    if let Ok(mut e) = EARS.lock() { for n in [c"legendary.final", c"legendary.bracelet"] { e.push(unsafe { eventSubscribe(MODULE, n.as_ptr(), heard, std::ptr::null_mut()) }); } } unsafe { STAGE_ = Some(Stage::new()); } let q = unsafe { STAGE_.as_mut().unwrap() }; log(&format!("ready: {PEOPLE} places on and around the stage"));
    let (mut last, mut looked, mut told, mut clock, mut turn, mut wait) = (Instant::now(), Instant::now(), Instant::now(), 0.0f32, 0usize, 400u32);
    let mut table: Option<Table> = None; let mut heard_at = ago(60000); let mut mood = Mood::default(); let mut feel: Option<(Feel, Instant)> = None; let mut won: Option<Instant> = None; let mut claps = 0usize; let mut free = 0u32;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.5); last = Instant::now(); clock = (clock + dt) % 100000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); room::mine(room::FINAL, q.people()); seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; log("settings read"); } }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((_, body)) = him else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03]; let d = off(feet); let far = (feet[0] - STAGE[0]).hypot(feet[1] - STAGE[1]).max((feet[2] - STAGE[2]).abs() * 3.0);
        // what the floor has told since the last picture
        let news: Vec<Option<Table>> = MAIL.lock().map(|mut m| m.drain(..).collect()).unwrap_or_default(); let loud = if d < 14.0 { 1.0 } else if d < 34.0 { 1.0 - (d - 14.0) / 20.0 } else { 0.0 } * set.sound; let heart_of = [STAGE[0], STAGE[1], 9.0]; let hall = [STAGE[0], 4.0, 8.6];
        let mut news: Vec<Option<Table>> = news; if seen && set.show != done { done = set.show.clone(); let t = demo(&done); log(&format!("asked by the file: {done}")); if let Some(t) = t { news.push(t); free = 60_000; } else { free = 0; } }
        for n in news { heard_at = Instant::now(); let was = table; table = n; let Some(t) = n else { won = None; continue }; let o = was.unwrap_or_default(); let mut clap = |k: f32| { claps += 1; noise("final", ["clap_1", "clap_2", "clap_3"][claps % 3], hall, 30.0, k * loud, false); };
            if t.allin && !o.allin { noise("final", "allin", heart_of, 34.0, 0.85 * loud, false); noise("final", "gasp", hall, 30.0, 0.55 * loud, false); }
            let (a, b) = (o.board.iter().filter(|c| **c != 0).count(), t.board.iter().filter(|c| **c != 0).count()); if b > a && t.phase == 2 { if t.allin { noise("final", "gasp", hall, 30.0, 0.62 * loud, false); feel = Some((if b == 5 { Feel::Glad } else { Feel::Sorry }, Instant::now())); } }
            if t.phase >= 3 && o.phase < 3 { let his = t.won & 1 != 0; let large = t.pot >= 14 * t.big.max(1); let fell = t.fell & !1 != 0; let champ = t.fell >> CHAMP & 1 != 0;
                if t.phase == 4 && t.place == 1 { won = Some(Instant::now()); noise("final", "champion", heart_of, 60.0, 0.95 * set.sound, false); noise("final", "joy", hall, 50.0, 0.9 * set.sound, false); feel = Some((Feel::Glad, Instant::now())); }
                else if t.phase == 4 { noise("board", "groan", hall, 30.0, 0.7 * loud, false); clap(0.6); feel = Some((Feel::Sorry, Instant::now())); }
                else if his && (large || fell) { clap(if fell { 0.95 } else { 0.7 }); if fell { claps += 1; noise("board", ["cheer_1", "cheer_2", "cheer_3"][claps % 3], hall, 32.0, if champ { 0.95 } else { 0.7 } * loud, false); } feel = Some((Feel::Glad, Instant::now())); }
                else if fell { noise("final", "gasp", hall, 30.0, 0.6 * loud, false); clap(0.6); feel = Some((if champ { Feel::Sorry } else { Feel::Glad }, Instant::now())); } else if his || large { clap(0.42); } }
        }
        if table.is_some() && heard_at.elapsed().as_millis() as u32 > free.max(6000) { table = None; } let t = table.as_ref(); let gold = won.map(|w| w.elapsed().as_secs_f32()).filter(|s| *s < 27.0); if gold.is_none() { won = None; }
        let toward = |v: &mut f32, to: f32, by: f32| *v += (to - *v).clamp(-dt * by, dt * by); toward(&mut mood.on, t.is_some_and(|t| t.phase > 0 || t.hand > 0) as u32 as f32, 0.7); toward(&mut mood.red, t.is_some_and(|t| t.allin && t.phase < 3) as u32 as f32, 1.6); toward(&mut mood.gold, gold.is_some_and(|s| s < 24.0) as u32 as f32, 1.0); toward(&mut mood.glow, feel.is_some_and(|w| w.0 == Feel::Glad && w.1.elapsed().as_millis() < 2200) as u32 as f32, 1.4);
        if !set.on || far > 95.0 || far > 80.0 && !q.show[0].standing() { if q.show.iter().any(|p| p.standing()) || q.people() > 0 { q.clear(); q.visit += 1; log("put away"); } wait = 250; continue } wait = 0;
        // the things of the stage, one made in a picture
        let mut made = false; for p in q.show.iter_mut().chain(q.rings.iter_mut().flatten()).chain([&mut q.prize]) { if !made { made = p.keep(); } }
        let look = if gold.is_some() { 3 } else { picture(t) }; only(&mut q.show, Some(look)); let red = mood.red > 0.5 && q.rings[1].iter().all(|p| p.standing()); let hang = rings(clock, mood.red);
        for (k, set_) in q.rings.iter_mut().enumerate() { for (i, p) in set_.iter_mut().enumerate() { let base = [RING_1, RING_2][i]; p.show((k == 1) == red); if p.shown { p.go([base[0], base[1], base[2] + hang[i]], TURN + clock * [0.10, -0.07][i] * (1.0 + 2.5 * mood.red)); } } }
        match gold { Some(s) => { let (at, turn, on) = bracelet(s); q.prize.go(at, turn); q.prize.show(on); } None => { q.prize.go(PRIZE, TURN); q.prize.show(HIS.load(Acquire) != 2); } }
        let live = t.filter(|_| look == 1 || look == 2); let c = live.map_or([None; 9], cards); q.cards.set(&c); q.pot.set(&spell(live.map(|t| t.pot))); q.you.set(&spell(live.map(|t| t.stack[0]))); q.champ.set(&spell(live.map(|t| t.stack[CHAMP])));
        if !made && d < 45.0 { made = q.cards.step(0) || q.pot.step(140) || q.you.step(140) || q.champ.step(140); }
        // the people: the crew and a few guests while he is about, a full house when he plays
        let play = t.is_some(); room::far(d); let come = d < 40.0 || q.near && d < 55.0; if come && !q.near || q.near && (play != q.busy || turn % 900 == 0) { q.list = if play { list(q.visit, set.seated, set.standing) } else { list(q.visit, set.idle_seated, set.idle_standing) }; q.busy = play; } if !come && q.near { q.visit += 1; } q.near = come;
        let tense = mood.red > 0.3; { let s = Scene { visit: q.visit, him: feet, set: &set, tense, feel: feel.map(|w| (w.0, w.1.elapsed().as_millis() as u32)) }; for k in 0..q.list.len() { if made { break } let i = q.list[k]; made |= q.guests[i].keep(i, q.near, &s); } for i in 0..PEOPLE { if q.guests[i].life != Life::None && !q.list.contains(&i) { q.guests[i].keep(i, false, &s); } } }
        // the hall murmurs, louder when it is full; the heart beats while everything is in the middle
        let want = loud * if gold.is_some() { 0.0 } else if tense { 0.10 } else if play { 0.30 } else { 0.12 }; q.gain += (want - q.gain).clamp(-dt * 0.4, dt * 0.4); if q.gain > 0.005 && q.murmur <= 0 { q.murmur = noise("board", "crowd_loop", hall, 34.0, q.gain.max(0.01), true); q.sent = q.gain; } else if q.murmur > 0 { if q.gain <= 0.004 && loud == 0.0 { unsafe { audioStop(q.murmur); } q.murmur = 0; } else if (q.gain - q.sent).abs() > 0.01 { q.sent = q.gain; unsafe { audioVolume(q.murmur, q.gain); } } }
        let pulse = loud * 0.75 * mood.red; if pulse > 0.02 && q.heart <= 0 { q.heart = noise("final", "heart", heart_of, 30.0, pulse, true); q.beat = pulse; } else if q.heart > 0 { if pulse <= 0.01 { unsafe { audioStop(q.heart); } q.heart = 0; } else if (pulse - q.beat).abs() > 0.02 { q.beat = pulse; unsafe { audioVolume(q.heart, pulse); } } }
        if set.lamps > 0.0 && d < 50.0 { for i in 0..LAMPS.len() { let l = light(i, clock, mood); let w = world(l.at); call(LIGHT, &[xy(w), f(w[2]), l.rgb[0] as u64, l.rgb[1] as u64, l.rgb[2] as u64, f(l.reach), f(l.power * set.lamps * set.power)]); } }
        q.fire.keep(gold.is_some_and(|s| (0.4..15.0).contains(&s)), d < 30.0); if let Some(s) = gold { if d < 30.0 { let n = paper(s); if s as u32 % 3 == 2 && (s - dt) as u32 % 3 != 2 { log(&format!("champion since {s:.1} s: {} flakes in the air, {} in the picture", n.0, n.1)); } } }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); log(&format!("{table:?}; {} people of {}, pictures {}, rings {}, figures {} {} {} {}, bracelet {}, he is {d:.1} m off", q.people(), q.list.len(), q.show.iter().filter(|p| p.standing()).count(), q.rings.iter().flatten().filter(|p| p.standing()).count(), q.cards.count(), q.pot.count(), q.you.count(), q.champ.count(), HIS.load(Acquire))); }
    }
}
/// Pictures for a test of the stage without a game: calm, play, allin, champion, out.
fn demo(s: &str) -> Option<Option<Table>> {
    let t = Table { phase: 2, hand: 7, left: 4, pot: 2_450_000, small: 50_000, big: 100_000, stack: [3_150_000, 0, 1_200_000, 4_400_000, 800_000, 0], you: [0x11, 0x1D], champ: [0, 0], board: [0x0C, 0x1B, 0x16, 0, 0], ..Table::default() };
    Some(match s.split_whitespace().next()? { "calm" => None, "play" => Some(t), "allin" => Some(Table { allin: true, board: [0x0C, 0x1B, 0x16, 0x3A, 0], pot: 9_800_000, ..t }), "river" => Some(Table { allin: true, board: [0x0C, 0x1B, 0x16, 0x3A, 0x01], champ: [0x2D, 0x0D], pot: 9_800_000, ..t }), "win" => Some(Table { phase: 3, won: 1, fell: 1 << 4, board: [0x0C, 0x1B, 0x16, 0x3A, 0x01], champ: [0x2D, 0x0D], pot: 9_800_000, ..t }), "champion" => Some(Table { phase: 4, place: 1, won: 1, fell: 1 << 3, prize: 20_000, ..t }), "out" => Some(Table { phase: 4, place: 4, won: 8, fell: 1, ..t }), _ => return None })
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

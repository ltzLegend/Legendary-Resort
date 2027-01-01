// Hold L beside somebody ("I'd like to be able to greet all bartenders and other npcs but the usual hold L for interaction and being able to choose to buy a drink", 24 Dec 2026):
// two small lines, "Say hello" and, before whoever stands behind a counter, "Buy a drink". He raises a hand, the other one too; the people of the house say a word (sounds\voice).
use super::*;
const CLOSEST: u64 = 0x58807E9B3CC54789; const HAS: u64 = 0x686575CC36EAAA0C; const HUMAN: u64 = 0x566D8862467FF9E2; const AIM: &str = "INPUT_AIM";
const CALLS: [u64; 4] = [CLOSEST, HAS, HUMAN, CAMERA];
/// What the people of the house say: men by turns, women, and whoever has poured him a drink.
const MEN: [&str; 5] = ["host_welcome", "m1_luck", "host_evening", "m2_luck_all", "host_welcome_back"]; const WOMEN: [&str; 2] = ["f2_luck", "f1_luck"]; const POURED: [&str; 3] = ["m1_thank_you", "m2_thank_you", "m3_thank_you"];
#[repr(C)] #[derive(Clone, Copy, Default)] struct PadState { buttons: u16, left: u8, right: u8, sticks: [i16; 4] }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Mouse { size: u32, x: f32, y: f32, inside: i32, buttons: u32, wheel: i32 }
/// The right button of the mouse is the left trigger of whoever plays at the keyboard.
fn right_button() -> bool { let mut m = Mouse { size: 24, ..Mouse::default() }; crate::hands::typing() && unsafe { getMouseState(&mut m) } != 0 && m.buttons & 2 != 0 }
#[link(name = "ViceHook", kind = "raw-dylib")] extern "C" { fn getPadState(out: *mut PadState) -> i32; fn getMouseState(out: *mut Mouse) -> i32; fn audioPlayAt(path: *const u16, at: Point, range: f32, volume: f32, again: i32) -> i32; }
#[derive(Default)] pub struct Talk { pub who: Option<Id>, pub seat: Option<usize>, held: f32, seen: Option<Instant>, due: Option<(Instant, Id)>, back: Option<(Instant, Id)>, last: Option<Instant>, n: u32, men: u32, women: u32, /** the one he greeted stands behind a bar: he belongs to the house as well */ bar: bool, there: Option<bool> }
impl Talk {
    /// Looks who stands before him while he holds the trigger; gives the answer when it is due.
    pub fn step(&mut self, e: Id, p: V, may: bool, dt: f32, list: &[Now], grip: bool) {
        let there = *self.there.get_or_insert_with(|| CALLS.iter().all(|&n| unsafe { nativeExists(n) } != 0)); if !there { return }
        let mut s = PadState::default(); unsafe { getPadState(&mut s); } let down = may && (s.left > 100 || grip || right_button()); self.held = if down { self.held + dt } else { 0.0 };
        if self.held < 0.16 { self.who = None; self.seat = None; self.seen = None; }
        else if self.seen.is_none_or(|t| t.elapsed().as_millis() > 260) { self.seen = Some(Instant::now()); let w = before(e, p); self.seat = w.and_then(|(_, q)| counter(q, p, list)); self.who = w.map(|w| w.0); if let Some(w) = self.who { for g in [e, w] { clip::ready(joaat(sign(g, 0).0)); } } }
        if self.who.is_some() && unsafe { nativeExists(HOLD_OFF) } != 0 { call(HOLD_OFF, &[0, joaat(AIM), 1]); }
        if let Some((t, w)) = self.back { if t.elapsed().as_millis() > 850 { self.back = None; wave(w, self.n / 2); } }
        if let Some((t, w)) = self.due { if t.elapsed().as_millis() > 700 { self.due = None; let a = if !house(w) && !self.bar { "" } else if man(w) { self.men += 1; MEN[(self.men - 1) as usize % MEN.len()] } else { self.women += 1; WOMEN[self.women as usize % WOMEN.len()] }; if !a.is_empty() { let k = word(w, a); log(&format!("LegendaryMoves78 the answer: {a} {k}")); } } }
    }
    /// Whoever pours it says thank you.
    pub fn poured(&mut self) { if let Some(w) = self.who { self.n = self.n.wrapping_add(1); if man(w) { word(w, POURED[self.n as usize % 3]); } } }
    /// He sits and asks for another one: whoever stands behind the bar before him lifts a hand and says a word.
    pub fn again(&mut self, e: Id, p: V) { if self.there != Some(true) { return } self.n = self.n.wrapping_add(1); let w = before(e, p).map(|w| w.0); if let Some(w) = w.filter(|&w| house(w)) { wave(w, self.n); if man(w) { word(w, POURED[self.n as usize % 3]); } log("LegendaryMoves78 he orders another one"); } else { log(&format!("LegendaryMoves78 he orders another one, nobody of the house before him ({})", w.is_some())); } }
    pub fn quiet(&self) -> bool { self.last.is_none_or(|t| t.elapsed().as_millis() > 2600) }
    pub fn hello(&mut self, e: Id) { let Some(w) = self.who else { return }; self.last = Some(Instant::now()); self.bar = self.seat.is_some(); self.n = self.n.wrapping_add(1); self.due = Some((Instant::now(), w)); self.back = self.due; let g = wave(e, self.n); log(&format!("LegendaryMoves78 he says hello: {g}, house {} bar {} man {}", house(w), self.bar, man(w))); }
}
/// The nearest person in front of him, the way he stands or the way the camera behind him looks: who, and where on the site.
fn before(e: Id, p: V) -> Option<(Id, V)> {
    let mut ways: Vec<(f32, f32)> = vec![];
    if let (Some(l), Some(r)) = (bone(e, "SKEL_L_UpperArm"), bone(e, "SKEL_R_UpperArm")) { let (x, d) = (r[0] - l[0], r[1] - l[1]); let n = x.hypot(d); if n > 0.05 { ways.push((d / n, -x / n)); } }
    if let Some(r) = raw(CAMERA, &[]) { let c = site([f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]); let (dx, dd) = (p[0] - c[0], p[1] - c[1]); let l = dx.hypot(dd); if (0.2..12.0).contains(&l) { ways.push((dx / l, dd / l)); } }
    let mut best: Option<(f32, Id, V)> = None;
    for (fx, fd) in ways { for r in [0.9f32, 1.8, 2.8] { for a in [0.0f32, -0.55, 0.55] {
        let (s, k) = a.sin_cos(); let q = [p[0] + r * (fx * k - fd * s), p[1] + r * (fx * s + fd * k), p[2] + 0.9]; let w = world(q); let mut o = [Id::default(); 2];
        raw(CLOSEST, &[xy(w), f(w[2]), f(1.15), 1, 1, o.as_mut_ptr() as u64, 1, 1, 1, u64::MAX]); let o = o[0]; if o == Id::default() || o == e || !yes(HUMAN, &[o.0, o.1]) { continue }
        let Some(t) = raw(COORDS, &[o.0, o.1, 0]) else { continue }; let t: Point = unsafe { std::mem::transmute(t) }; let t = site([t.x, t.y, t.z - 1.0]); let (x, d) = (t[0] - p[0], t[1] - p[1]); let far = x.hypot(d); if !(0.2..3.5).contains(&far) || (t[2] - p[2]).abs() > 1.2 || (x * fx + d * fd) / far < 0.45 { continue }
        if best.is_none_or(|b| far < b.0) { best = Some((far, o, t)); }
    } } }
    best.map(|b| (b.1, b.2))
}
/// A free place at the counter behind which this person stands.
fn counter(q: V, p: V, list: &[Now]) -> Option<usize> {
    list.iter().enumerate().filter(|(i, _)| PLACES[*i].ask.starts_with("Have a drink")).filter_map(|(i, u)| { let (s, c) = u.look.sin_cos(); let (x, d) = (q[0] - u.at[0], q[1] - u.at[1]); let (ahead, aside) = (-x * s - d * c, x * c - d * s); let near = (p[0] - u.near[0]).hypot(p[1] - u.near[1]); ((0.7..3.4).contains(&ahead) && aside.abs() < 3.2 && (q[2] - u.near[2]).abs() < 1.2 && near < 6.5).then_some((i, near)) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
}
/// Somebody of the house: his voice has the lines of a clerk (dealers, bartenders, bellmen).
fn house(w: Id) -> bool { yes(HAS, &[w.0, w.1, joaat("CLERK_WELCOME"), 0]) }
fn man(w: Id) -> bool { let known = unsafe { nativeExists(MAN) } != 0; !known || yes(MAN, &[w.0, w.1]) }
/// A noise of the house at a place of the site.
pub fn sound(folder: &str, name: &str, at: V) -> bool {
    use std::os::windows::ffi::OsStrExt; let Some(p) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("mods").join("Standing41D").join("sounds").join(folder).join(format!("{name}.wav")))) else { return false }; if !p.is_file() { return false }
    let q: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect(); let h = world(at); unsafe { audioPlayAt(q.as_ptr(), Point { x: h[0], y: h[1], z: h[2], w: 0.0 }, 14.0, 0.8, 0) > 0 }
}
/// A word from where his mouth is.
fn word(w: Id, name: &str) -> bool {
    use std::os::windows::ffi::OsStrExt; let Some(p) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("mods").join("Standing41D").join("sounds").join("voice").join(format!("{name}.wav")))) else { return false }; if !p.is_file() { return false }
    let q: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect(); let h = world(bone(w, "SKEL_Head").unwrap_or_default()); unsafe { audioPlayAt(q.as_ptr(), Point { x: h[0], y: h[1], z: h[2], w: 0.0 }, 9.0, 0.95, 0) > 0 }
}
const MAN: u64 = 0x8B7745B99260A055;
/// The hand (or the chin) that says hello, from the game's own gestures: men and women, standing and sitting.
fn sign(w: Id, n: u32) -> (&'static str, &'static str) {
    let man = man(w); let low = bone(w, "SKEL_Head").zip(bone(w, "SKEL_L_Foot")).is_some_and(|(h, f)| h[2] - f[2] < 1.28);
    let k = n as usize % 3; let c = if man { ["neut_greet_frontmid_r_001", "neut_neutr_greet_fronthigh_r_001", "neut_greet_frontmid_r_001"][k] } else { ["f_pos_greet_frontmid_r_001", "f_pos_greet_frontmid_r_004", "f_pos_greet_frontmid_r_009"][k] };
    (match (man, low) { (true, false) => "gameplay@gestures@amb@male@neutral@standing", (true, true) => "gameplay@gestures@amb@male@neutral@sitting", (false, false) => "gameplay@gestures@amb@female@common@standing", _ => "gameplay@gestures@amb@female@common@sitting" }, c)
}
fn wave(w: Id, n: u32) -> bool { let (d, c) = sign(w, n); let (d, c) = (joaat(d), joaat(c)); if !clip::ready(d) { return false } clip::play(w, d, c, clip::How { flags: clip::UPPER | clip::BESIDE, into: 0.22, out: 0.35, ..clip::How::default() }); true }

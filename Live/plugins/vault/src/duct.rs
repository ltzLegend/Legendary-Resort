//! The vent in the game: the duct, the fan, the eyes and the line as things that stand there, how he crawls, and from where one sees him.  The rules are in vent.rs.
use super::*;
/// Everything of the vent that does not belong to the vault's own room.
pub struct Shaft { /** the grille outside */ pub leaf: Piece, ducts: [Piece; 2], fan: Piece, plain: Piece, rotor: Piece, laid: Piece, /** green and red: on the slope, in the vault */ lens: [Piece; 4], cable: Piece, hook: Piece, /** how far the two leaves are open */ pub open: [f32; 2], told: [f32; 2], spin: f32, rate: f32, pub hum: Hum, last: u8 }
/// Looking the way of the duct's first piece, and the way a grille in the vault's wall is set.
fn west() -> f32 { heading([-1.0, 0.0]) } fn east() -> f32 { heading([1.0, 0.0]) }
/// What belongs to the wall of the vault and has to be there with it: the frame, the leaf, the last third of the duct behind it, the box of the eye.
pub fn in_wall() -> Vec<Piece> { vec![Piece::new(FRAME, FRAME_INSIDE, east(), 60), Piece::new(LEAF, PIN_INSIDE, east(), 60), Piece::new(DUCTS[2].0, DUCTS[2].1, turn(0.0), 60), Piece::new(EYE_BOX.0, EYE_BOX.1, west(), 60)] }
fn lean(p: &mut Piece, a: [f32; 3]) { if p.standing() && !p.want_solid { p.want_solid = true; call(ROT, &[p.id.0, p.id.1, xy([a[0], a[1], 0.0]), f(a[2]), 2, 1]); } }
impl Shaft {
    pub fn new() -> Shaft { let p = |k: u64, at: V, t: f32| Piece::new(k, at, t, 60); let s = heading([0.0, 1.0]);
        Shaft { leaf: p(LEAF, PIN_OUTSIDE, west()), ducts: [p(DUCTS[0].0, DUCTS[0].1, turn(0.0)), p(DUCTS[1].0, DUCTS[1].1, turn(0.0))], fan: p(FAN_METRE.0, FAN_METRE.1, west()), plain: p(PLAIN_METRE, FAN_METRE.1, west()), rotor: p(ROTOR.0, ROTOR.1, west()), laid: p(ROTOR.0, ROTOR_LAID, west()), lens: [p(LENS[0], EYE_SLOPE, s), p(LENS[1], EYE_SLOPE, s), p(LENS[0], EYE_VAULT, west()), p(LENS[1], EYE_VAULT, west())], cable: p(CABLE.0, CABLE.1, turn(0.0)), hook: p(HOOK, [EAST, LINE, ROPE], west()), open: [0.0; 2], told: [0.0; 2], spin: 0.0, rate: 1.0, hum: Hum::new("fan", ROTOR.1, 13.0), last: 0 } }
    fn all(&mut self) -> Vec<&mut Piece> { let mut v = vec![&mut self.leaf, &mut self.fan, &mut self.plain, &mut self.rotor, &mut self.laid, &mut self.cable, &mut self.hook]; v.extend(self.ducts.iter_mut()); v.extend(self.lens.iter_mut()); v }
    pub fn end(&mut self) { for p in self.all() { p.end(); } self.hum.end(); self.open = [0.0; 2]; self.told = [0.0; 2]; self.rate = 1.0; self.last = 0; }
    /// He may come near: `vent` when he is in there, `pulls` when he opens the grille to get in, `wall`: the leaf in the vault, which stands with the room.
    pub fn keep(&mut self, him: V, vent: Option<&Vent>, pulls: bool, wall: Option<&Piece>, t: f32, dt: f32, dark: bool, sound: f32) {
        let far = gap(him, [IN, SIDE, 0.0]); let inside = vent.is_some(); if !inside && far > 62.0 { if self.leaf.standing() || self.ducts[0].standing() { self.end(); } return }
        // the grille outside and what one sees behind its slats; the rest once he is in
        let by = him[0] > 110.5 && him[2] < 9.0; let mut made = self.leaf.keep(); if inside || pulls || by && far < 26.0 { for p in [&mut self.ducts[0], &mut self.fan, &mut self.rotor] { made = made || p.keep(); } } if inside { for p in [&mut self.ducts[1], &mut self.plain, &mut self.laid, &mut self.cable, &mut self.hook].into_iter().chain(self.lens.iter_mut()) { made = made || p.keep(); } }
        let out = vent.is_some_and(|v| v.air.is_some()); let work = vent.and_then(|v| v.work); self.fan.show(!out); self.rotor.show(!out); self.plain.show(out); self.laid.show(out); lean(&mut self.laid, [std::f32::consts::FRAC_PI_2 - 0.10, 0.0, west() + 0.7]);
        // the fan runs, and runs down when he is at it
        let slow = matches!(work, Some((Work::Fan, _))) || dark; self.rate += (if slow { 0.0 } else { 1.0 } - self.rate).clamp(-dt / 1.5, dt / 2.5); if !out && self.rotor.standing() && self.rate > 0.002 { self.spin = (self.spin + self.rate * 11.0 * dt).rem_euclid(std::f32::consts::TAU); let e = self.rotor.id; call(ROT, &[e.0, e.1, xy([0.0, self.spin, 0.0]), f(west()), 2, 1]); } self.hum.at = ROTOR.1; self.hum.step(if out || !(inside || by && far < 30.0) { 0.0 } else { 0.42 * self.rate * sound }, dt * 3.0);
        // the leaves: a pull, and they swing
        let want = [(inside || pulls) as u8 as f32, vent.is_some_and(|v| v.open) as u8 as f32]; for i in 0..2 { self.open[i] += (want[i] - self.open[i]).clamp(-dt / 0.9, dt / 0.9); let a = ease(self.open[i]) * 88f32.to_radians(); let p = if i == 0 { Some(&self.leaf) } else { wall }; if let Some(p) = p.filter(|p| p.standing()) { if (a - self.told[i]).abs() > 0.002 { self.told[i] = a; call(HEADING, &[p.id.0, p.id.1, f(p.turn - a)]); } } }
        let Some(v) = vent else { return };
        // the eyes: green asleep, red awake, to and fro before it wakes
        for (i, second) in [false, true].into_iter().enumerate() { let (e, k) = gaze(second, t); let red = !dark && match e { Eye::Asleep => false, Eye::Blinks => (k * 6.0).fract() < 0.5, Eye::Awake => true }; let at = if second { EYE_VAULT } else { EYE_SLOPE }; let a = if second { [0.0, 0.0, west()] } else { [TILT, 0.0, heading([0.0, 1.0])] }; for (j, p) in self.lens[2 * i..2 * i + 2].iter_mut().enumerate() { p.show(!dark && (j == 1) == red); lean(p, a); }
            if !dark && (second == (v.s > LONG - 3.0)) { let w = if second { world([at[0] + 0.35, at[1], at[2] - 0.05]) } else { world([at[0] + 0.05, at[1] - 0.32, at[2] - 0.12]) }; let (c, r, p): ([u64; 3], f32, f32) = if red { ([255, 34, 18], if second { 8.5 } else { 4.6 }, 1.0) } else { ([70, 255, 120], 2.4, 0.30) }; call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(r), f(p * POWER)]); }
            if second == (v.s > LONG - 3.0) { let n = if dark { 0 } else { e as u8 + 1 }; if n != self.last { if n == 2 && seen_by(v.s) == Some(second) { noise("blink", at, 16.0, 0.6 * sound, false); } self.last = n; } } }
        let line = v.hooked || matches!(work, Some((Work::Hook, k)) if k > 0.95); self.cable.show(line); self.hook.show(v.hooked); if v.hooked && self.hook.standing() { let w = world(hook(v.s.max(LONG - 0.35))); let e = self.hook.id; call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); }
    }
    /// All of it stands: nothing is missing when the picture comes back.
    pub fn stands(&self) -> bool { self.leaf.standing() && self.ducts.iter().all(|p| p.standing()) && self.fan.standing() && self.plain.standing() }
}
/// How bright his lamp is, for the game's own way of lighting.
const POWER: f32 = 150.0;
/// The lamps in the duct: the one on his head, the night outside, the light behind the fan and behind the side grille, the gold of the vault at the end.
pub fn lamps(v: &Vent, power: f32, dark: bool) { let mut lamp = |p: V, c: [u64; 3], r: f32, k: f32| { let w = world(p); call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(r), f(k * power * POWER / 420.0)]); }; let on = |s: f32, up: f32| { let (p, _, _) = at(s); [p[0], p[1], p[2] + up] };
    if !v.hangs() { lamp(on(v.s + HEAD + 0.55, 0.44), [255, 236, 208], 5.4, 0.62); lamp(on(v.s + HEAD + 2.4, 0.34), [255, 236, 208], 6.0, 0.46); lamp(on(v.s - 0.9, 0.46), [255, 226, 190], 2.8, 0.20); } else { lamp(on(v.s + HEAD + 0.5, 0.05), [255, 236, 208], 4.6, 0.55); }
    if v.s < 5.0 { lamp([IN + 0.10, SIDE, LOW + 0.45], [176, 200, 255], 3.0, 0.55); } if v.s < 11.5 { lamp([FAN_METRE.1[0] - 1.6, SIDE, LOW + 0.55], [150, 190, 255], 3.2, if dark { 0.1 } else { 0.55 }); lamp([105.9, SIDE - 0.85, LOW + 0.45], [255, 150, 70], 2.2, 0.35); } if v.s > LONG - 11.0 { lamp([OUT + 0.55, LINE, HIGH + 0.45], [255, 214, 146], 3.8, if v.open { 0.70 } else { 0.40 }); } }
/// His body in there: which of the four poses he is in, and whether the game has been told to leave him where he is put.
#[derive(Default)] pub struct Crawler { held: bool, pose: Option<(usize, u32, u32)>, looked: Option<Instant> }
impl Crawler {
    pub fn held(&self) -> bool { self.held }
    pub fn show(&mut self, me: Id, v: &Vent, poses: &[Pose; 4], seen: bool) {
        let Id(a, b) = me; if !self.held { self.held = true; call(FREEZE, &[a, b, 1]); call(TOUCH, &[a, b, 0, 0, 0]); self.pose = None; log("he is in the vent"); }
        let want = if v.s > LONG - 0.15 && v.hooked { 3 } else if v.v > 0.06 { 1 } else if v.v < -0.06 { 2 } else { 0 }; for p in poses { call(C_ASK, &[joaat(&p.folder) as u64]); }
        let p = &poses[want]; let (d, c) = (joaat(&p.folder), joaat(&p.clip)); let check = self.looked.is_none_or(|t| t.elapsed().as_millis() > 400); let lost = check && self.pose.is_some_and(|q| !playing(me, q.1, q.2)); if check { self.looked = Some(Instant::now()); }
        if self.pose.is_none_or(|q| q.0 != want) || lost { if ready(d) { /* the one on the line is made from his hips, the others from a metre over the ground: no mixing of the two */ play(me, d, c, true, 0.0, if self.pose.is_none_or(|q| (q.0 == 3) != (want == 3)) { 0.0 } else { 0.30 }); if seen { log(&format!("pose {want}{}", if lost { ", once more" } else { "" })); } self.pose = Some((want, d, c)); } else if seen && check { log(&format!("no clips for pose {want}: {}", p.folder)); } }
        let (q, l, tilt) = body(v.s); let (far, down, bow) = v.bow(); let tilt = tilt - bow; let q = [q[0] + l[0] * (p.ahead + far), q[1] + l[1] * (p.ahead + far), q[2] + p.up - down]; let w = world(q);
        // with its first switch off this command also ends whatever he is doing: put on his way sixty times a second he stood upright, his head in the duct's ceiling (filmed 31 December 2026)
        call(SET_POS, &[a, b, xy(w), f(w[2]), 1, 1, 0, f(-1.0)]); call(ROT, &[a, b, xy([tilt + p.lean.to_radians(), 0.0, 0.0]), f(heading(l)), 2, 1]);
    }
    /// He is his own master again; where he stands is told by whoever calls this.
    pub fn release(&mut self, me: Id) { if !self.held { return } self.held = false; self.pose = None; let Id(a, b) = me; call(CLEAR, &[a, b, 1, 0]); let h = stance(me).map_or(0.0, |s| heading(s.1)); call(ROT, &[a, b, 0, f(h), 2, 1]); call(TOUCH, &[a, b, 1, 1, 0]); call(FREEZE, &[a, b, 0]); log("he is out of the vent"); }
}
/// Forward or back, from the stick, the cross or the keys; and what was pressed new: 1 the view.
#[derive(Default)] pub struct Push { was: u32 }
impl Push { pub fn read(&mut self) -> (f32, bool) { let mut s = PadState::default(); unsafe { getPadState(&mut s); } let k = s.buttons as u32 | KEYS.load(Acquire); let y = s.sticks[1] as f32 / 32767.0; let y = if y.abs() < 0.20 { 0.0 } else { (y - 0.20 * y.signum()) / 0.80 }; let on = |b: u32| (k & b != 0) as u8 as f32; let cross = (on(crate::hands::UP | crate::hands::GO_UP) - on(crate::hands::DOWN | crate::hands::GO_DOWN)).clamp(-1.0, 1.0); let new = k & !self.was; self.was = k; (if cross != 0.0 { cross } else { y }, new & crate::hands::VIEW != 0) } }
/// What the corner says while he is in there; the lowest line comes first.
pub fn lines(r: &Run, v: &Vent, t: f32, say: bool) -> Vec<Row> {
    let mut o = vec![]; let bar = |k: f32| { let n = (k * 20.0).clamp(0.0, 20.0) as usize; Row::new(0.020).text(&"|".repeat(n), BRIGHT).text(&"|".repeat(20 - n), 0xFFFFFF30) }; let j = &r.job;
    if let Some((w, k)) = v.work { o.push(bar(k / w.time())); } if let Stage::Grab(w, k) = &r.stage { o.push(bar(k / Job::time(*w))); }
    if j.bag > 0 { o.push(Row::new(0.0215).text("Bag  ", QUIET).text(&format!("{} of {}", j.bag, BAG_ROOM), if j.bag > 90 { BRIGHT } else { PALE }).text("     ", QUIET).text(&money(j.value), GREEN)); }
    if let Some(l) = j.left() { let s = l.ceil() as u32; o.push(Row::new(0.0215).text("Doors lock in  ", QUIET).text(&format!("{}:{:02}", s / 60, s % 60), if s < 16 { RED } else { PALE })); } else if let Some(l) = v.left().filter(|l| *l < 150.0) { let s = l.ceil() as u32; o.push(Row::new(0.0215).text("They miss the fan in  ", QUIET).text(&format!("{}:{:02}", s / 60, s % 60), if s < 31 { RED } else { PALE })); }
    if j.loud.is_some() { o.push(Row::new(0.0245).text("ALARM", RED).text("     Back out, fast", PALE)); }
    else if j.edge.dark > 0.0 { o.push(Row::new(0.0215).text("In the dark  ", QUIET).text(&format!("{:.0} s", j.edge.dark.ceil()), GREEN)); }
    else if let Some(second) = seen_by(v.s) { o.push(match gaze(second, t).0 { Eye::Awake => Row::new(0.0265).text("Do not move", RED), Eye::Blinks => Row::new(0.0265).text("Hold still", BRIGHT), Eye::Asleep => Row::new(0.0245).text("Now", GREEN) }); }
    else if !say && v.work.is_none() { let s = if j.value > 0 { "Back the way you came" } else if v.air.is_none() { if v.s < 1.2 { "" } else { "A fan ahead" } } else if v.s > EYE_AT - 8.0 && v.s < EYE_AT { "An eye on the slope. When it is red, do not move" } else { "" }; if !s.is_empty() { o.push(Row::new(0.0215).text(s, PALE)); } }
    if j.t < 14.0 { o.push(Row::new(0.0215).key(Button::Ahead, "Crawl").key(Button::View, "View")); } o
}

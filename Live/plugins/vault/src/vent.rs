//! The third way in ("gotta have a vent that you can crawl through into the vault": a wish from the owner's channel, 30 Dec 2026).  An air intake in the plinth at the quiet east side, a duct through the
//! empty level under the casino, a fan in it, an eye that sees whoever moves, a grille high in the wall of deposit boxes, and from there a line under the ceiling: the floor of the vault is wired at
//! night.  The models and the way are made by models/vent150/vent150.py.  No game in here.
use crate::plan::{ease, V};
include!("vent.in");
/// How far his head is before the middle of his body; how fast he crawls, slides along the line, and does both when the alarm goes (metres a second).
pub const HEAD: f32 = 0.72; pub const CRAWL: f32 = 0.80; pub const SLIDE: f32 = 0.62; pub const FLEE: f32 = 1.45;
/// Where he stops (his middle, metres from the wall outside): before the fan, before the grille in the vault, over the gold, before the case.
pub const AT_FAN: f32 = FAN - HEAD - 0.14; pub const AT_GRILLE: f32 = LONG - HEAD - 0.12; pub const AT_GOLD: f32 = LONG + OUT - 88.45; pub const AT_CASE: f32 = LONG + OUT - 86.55;
/// The eyes: so long they sleep, blink before they wake, and are awake; the second one is not in step with the first.
pub const SLEEP: f32 = 3.7; pub const BLINK: f32 = 0.7; pub const AWAKE: f32 = 2.6; pub const TURN: f32 = SLEEP + BLINK + AWAKE;
/// Whoever moves faster than this is seen; so long after it has woken up nothing counts, and so long it needs to make him out.
pub const STILL: f32 = 0.07; pub const GRACE: f32 = 0.25; pub const SURE: f32 = 0.42;
/// So long after he has reached for the stone the glass gives way (seconds).
pub const CUT: f32 = 1.0;
/// So long until somebody looks why there is no air.
pub const AIR: f32 = 210.0;
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Eye { Asleep, Blinks, Awake }
/// What the eye does now, and since when.
pub fn gaze(second: bool, t: f32) -> (Eye, f32) { let p = (t + if second { 2.9 } else { 0.0 }).rem_euclid(TURN); if p < SLEEP { (Eye::Asleep, p) } else if p < SLEEP + BLINK { (Eye::Blinks, p - SLEEP) } else { (Eye::Awake, p - SLEEP - BLINK) } }
/// Which eye looks at him where he is: none, the one on the slope, the one in the vault.
pub fn seen_by(s: f32) -> Option<bool> { if s > EYE_AT - 4.2 && s < EYE_AT - HEAD + 0.35 { Some(false) } else if s > LONG - 0.30 { Some(true) } else { None } }

fn arc(s: f32, r: f32, a: f32) -> (f32, f32) { let k = (s / r).clamp(0.0, a); (r * k.sin(), r * (1.0 - k.cos())) }
/// A bend in the level: 0.2 straight, a quarter of a circle, 0.2 straight: how far ahead, how far aside, and how far it has turned.
fn bend(s: f32) -> (f32, f32, f32) { const R: f32 = 0.8; let q = std::f32::consts::FRAC_PI_2; let k = ((s - 0.2) / R).clamp(0.0, q); let (y, x) = arc((s - 0.2).max(0.0), R, q); (s.min(0.2) + y, x + (s - 0.2 - R * q).max(0.0), k) }
/// The way through the duct: the middle of its floor `s` metres from the wall outside, which way it goes there (x, d) and how steeply (radians).  Before the wall and behind the grille it goes on straight.
pub fn at(s: f32) -> (V, [f32; 2], f32) {
    let low = LOW + WALL; let high = HIGH + WALL;
    if s <= FIRST { return ([IN - s, SIDE, low], [-1.0, 0.0], 0.0) }
    let x1 = IN - FIRST; let s1 = s - FIRST;
    if s1 <= BEND { let (a, b, k) = bend(s1); return ([x1 - a, SIDE + b, low], [-k.cos(), k.sin()], 0.0) }
    let (x2, d2) = (x1 - 1.0, SIDE + 1.0); let s2 = s1 - BEND; let r = 1.0 / TILT;
    if s2 <= SLOPE {
        let (h, z, p) = if s2 <= 1.0 { let k = s2 * TILT; (r * k.sin(), r * (1.0 - k.cos()), k) } else if s2 <= SLOPE - 1.0 { let m = s2 - 1.0; (r * TILT.sin() + m * TILT.cos(), r * (1.0 - TILT.cos()) + m * TILT.sin(), TILT) } else { let k = (SLOPE - s2) * TILT; (RUN - r * k.sin(), HIGH - LOW - r * (1.0 - k.cos()), k) };
        return ([x2, d2 + h, low + z], [0.0, 1.0], p) }
    let s3 = s2 - SLOPE; let d3 = d2 + RUN;
    if s3 <= BEND { let (a, b, k) = bend(s3); return ([x2 - b, d3 + a, high], [-k.sin(), k.cos()], 0.0) }
    ([x2 - 1.0 - (s3 - BEND), LINE, high], [-1.0, 0.0], 0.0)
}
/// Where his body is: on the floor of the duct; on the line he hangs a hand higher.  Before a bend his body already lies the way his head goes.
pub fn body(s: f32) -> (V, [f32; 2], f32) {
    if s > LONG - 0.6 { let (mut p, l, _) = at(s); p[2] += HANG * ease((s - LONG + 0.6) / 1.2); return (p, l, 0.0) }
    let (p, l, t) = at(s); let (a, b) = (at(s - 0.42).0, at(s + 0.42).0); let (u, v, w) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]); let g = u.hypot(v); if s < 0.42 || g < 0.05 { return (p, l, t) } (p, [u / g, v / g], (w / g).atan())
}
/// The hook's place on the line over him.
pub fn hook(s: f32) -> V { let (p, _, _) = at(s); let m = (WEST + EAST) / 2.0; let k = (p[0] - m) / ((EAST - WEST) / 2.0); [p[0], LINE, ROPE - 0.030 * (1.0 - k * k)] }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Work { Fan, Grille, Hook }
impl Work { pub fn time(self) -> f32 { match self { Work::Fan => 4.6, Work::Grille => 2.4, Work::Hook => 2.2 } } }
#[derive(Clone, PartialEq, Debug)] pub struct Vent { /** how far in he is, how fast he goes */ pub s: f32, pub v: f32, /** the fan is out, since when; the grille in the vault is open; he hangs on the line */ pub air: Option<f32>, pub open: bool, pub hooked: bool, /** what his hands are at */ pub work: Option<(Work, f32)>, /** from where one sees him: in the duct with his eyes, from before him, from behind; on the line from the room, with his eyes, from below */ pub view: u8, /** metres crawled since the last knock on the metal */ pub knock: f32, /** so long an eye has seen him move */ pub hot: f32, /** how far he has bent to what he takes on the line, 0 to 1, and whether it lies deep below him */ pub dip: f32, pub deep: bool }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Felt { /** a knee or a hand on the metal */ Knock, /** the eye saw him move */ Seen, Done(Work), /** somebody comes to look after the fan */ Air }
impl Vent {
    pub fn new() -> Vent { Vent { s: 0.10, v: 0.0, air: None, open: false, hooked: false, work: None, view: 0, knock: 0.0, hot: 0.0, dip: 0.0, deep: false } }
    /// On the line his hands have to get to the thing: `Some(deep)` while he takes something, the big stone before him or gold and plaques below him.
    pub fn bend(&mut self, dt: f32, takes: Option<bool>) { let takes = takes.filter(|_| self.hangs()); if let Some(d) = takes { if self.dip == 0.0 { self.deep = d; } } self.dip = (self.dip + if takes.is_some() { dt / 1.2 } else { -dt / 1.3 }).clamp(0.0, 1.0); }
    /// What that does to his body: ahead, down (metres), nose down (radians).
    pub fn bow(&self) -> (f32, f32, f32) { let k = ease(self.dip); if self.deep { (0.05 * k, 0.35 * k, 0.70 * k) } else { (0.42 * k, 0.06 * k, 0.46 * k) } }
    /// How far he can go now.
    pub fn end(&self) -> f32 { if self.air.is_none() { AT_FAN } else if !self.open || !self.hooked { AT_GRILLE } else { AT_CASE } }
    /// What there is to do for his hands where he is.
    pub fn offer(&self) -> Option<Work> { if self.work.is_some() { return None } if self.air.is_none() { return (self.s > AT_FAN - 0.25).then_some(Work::Fan) } if self.s < AT_GRILLE - 0.25 || self.s > LONG { return None } if !self.open { Some(Work::Grille) } else if !self.hooked { Some(Work::Hook) } else { None } }
    pub fn out(&self) -> bool { self.s < 0.45 && self.work.is_none() }
    /// `push`: the stick, forward is more than nothing; `busy`: his hands are at the loot.
    pub fn step(&mut self, dt: f32, t: f32, push: f32, busy: bool, loud: bool) -> Option<Felt> {
        if let Some(a) = &mut self.air { let was = *a; *a += dt; if was <= AIR && *a > AIR && !loud { return Some(Felt::Air) } }
        if let Some((w, k)) = self.work { self.v = 0.0; let k = k + dt; if k >= w.time() { self.work = None; match w { Work::Fan => self.air = Some(0.0), Work::Grille => self.open = true, Work::Hook => self.hooked = true } return Some(Felt::Done(w)) } self.work = Some((w, k)); return None }
        let top = if loud { FLEE } else if self.s > LONG { SLIDE } else { CRAWL }; let want = if busy { 0.0 } else { push.clamp(-1.0, 1.0) * top }; let k = if want.abs() < self.v.abs() || want * self.v < 0.0 { 5.0 } else { 2.4 }; self.v += (want - self.v).clamp(-k * dt, k * dt);
        let (lo, hi) = (0.0, self.end()); let was = self.s; self.s = (self.s + self.v * dt).clamp(lo, hi.max(was.min(hi))); if self.s <= lo && self.v < 0.0 || self.s >= hi && self.v > 0.0 { self.v = 0.0; }
        let looks = !loud && seen_by(self.s).is_some_and(|second| matches!(gaze(second, t), (Eye::Awake, since) if since > GRACE)); if !looks { self.hot = 0.0; } else if self.v.abs() > STILL { self.hot += dt; if self.hot > SURE { return Some(Felt::Seen) } }
        self.knock += (self.s - was).abs(); if self.knock > 0.52 && self.s < LONG { self.knock = 0.0; return Some(Felt::Knock) } None
    }
    /// He is out of the duct, on the line.
    pub fn hangs(&self) -> bool { self.hooked && self.s > LONG + 0.30 }
    /// Seconds until they come to look after the fan.
    pub fn left(&self) -> Option<f32> { self.air.map(|a| (AIR - a).max(0.0)) }
}
/// The closed level round the duct: nobody can get out of there on foot.
pub fn shut_away(p: V) -> bool { (3.9..6.6).contains(&p[2]) && (92.6..110.6).contains(&p[0]) && (-2.0..26.5).contains(&p[1]) }
/// From where one sees him: the place, what it looks at, how wide.
pub fn view(v: &Vent) -> (V, V, f32) {
    let on = |s: f32, up: f32, aside: f32| { let (p, l, _) = at(s); [p[0] - l[1] * aside, p[1] + l[0] * aside, p[2] + up] }; let step = (v.s * 7.0).sin(); let eyes = (on(v.s + HEAD + 0.10, 0.37 + 0.010 * step, 0.014 * (v.s * 3.5).sin()), on(v.s + HEAD + 1.75, 0.33, 0.0), 64.0f32);
    if v.hangs() { let x = OUT - (v.s - LONG); let (a, d, t) = v.bow(); return match v.view { 1 => (on(v.s + HEAD + 0.04 + a - 0.25 * t, 0.30 - d - 0.70 * t, 0.0), on(v.s + HEAD + 0.95 + a - 0.50 * t, -0.42 - d - 0.60 * t, 0.0), 68.0), 2 => ([x - 1.05, LINE + 1.05, HIGH - 0.72], [x - 0.35, LINE, HIGH + 0.26], 60.0), _ => ([84.30, 26.55, 5.20], [x - 0.10 - 0.35 * ease((v.s - LONG) / 3.0), LINE, 5.98], 50.0) } }
    let free = if v.air.is_none() { FAN } else if !v.open { LONG } else { LONG + 2.0 }; let before = v.s + HEAD + 1.30;
    match v.view { 1 if before < free - 0.10 => (on(before, 0.40, 0.0), on(v.s + HEAD - 0.15, 0.24, 0.0), 58.0), 1 | 2 if v.s > 1.55 => (on(v.s - 1.45, 0.56, 0.0), on(v.s + HEAD + 0.5, 0.20, 0.0), 62.0), _ => eyes }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn far(a: V, b: V) -> f32 { ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() }
    #[test] fn the_way_is_one_piece() {
        assert!(far(at(0.0).0, [IN, SIDE, LOW + WALL]) < 1e-3); let e = at(LONG); assert!(far(e.0, [OUT, LINE, HIGH + WALL]) < 0.004, "{e:?}"); let mut was = at(-1.0); let mut s = -1.0; while s < LONG + 5.0 { s += 0.01; let p = at(s); let g = far(p.0, was.0); assert!((g - 0.01).abs() < 0.0012, "{s} {g}");
            assert!((p.1[0].hypot(p.1[1]) - 1.0).abs() < 1e-3); assert!((p.1[0] - was.1[0]).hypot(p.1[1] - was.1[1]) < 0.02, "{s}"); assert!((p.2 - was.2).abs() < 0.004, "{s}"); let (u, v) = (p.0[0] - was.0[0], p.0[1] - was.0[1]); let h = u.hypot(v); assert!((u * p.1[0] + v * p.1[1]) / h > 0.999, "{s}"); assert!(((p.0[2] - was.0[2]).atan2(h) - p.2).abs() < 0.02, "{s}"); was = p; } }
    #[test] fn his_body_follows() { let mut was = body(0.0); let mut s = 0.0; while s < AT_CASE { s += 0.01; let b = body(s); assert!(far(b.0, was.0) < 0.014, "{s}"); assert!((b.1[0] - was.1[0]).hypot(b.1[1] - was.1[1]) < 0.03, "{s} {:?} {:?}", b.1, was.1); assert!((b.2 - was.2).abs() < 0.012, "{s}"); was = b; } assert!((body(LONG + 1.0).0[2] - at(LONG + 1.0).0[2] - HANG).abs() < 1e-4); }
    #[test] fn the_closed_level() { assert!(shut_away(at(9.0).0) && shut_away(at(18.0).0) && !shut_away([112.3, 14.7, 4.45]) && !shut_away([100.0, 14.0, 7.03]) && !shut_away([89.9, 14.0, 4.45])); }
    #[test] fn the_places_lie_in_order() { assert!(0.45 < AT_FAN - 0.25 && AT_FAN + HEAD < FAN && FAN + 1.0 < EYE_AT - 4.2 && EYE_AT - HEAD + 0.35 < AT_GRILLE - 0.25 && AT_GRILLE < LONG && LONG < AT_GOLD && AT_GOLD < AT_CASE); let h = hook(AT_CASE); assert!((h[0] - 86.55).abs() < 0.01 && h[2] > 6.45 && h[2] < 6.51, "{h:?}"); }
    #[test] fn the_eye_warns_before_it_looks() { let mut t = 0.0; let mut n = [0; 3]; let mut was = gaze(false, 0.0).0; while t < TURN * 40.0 { t += 0.01; let e = gaze(false, t).0; n[e as usize] += 1; if e != was { assert!(matches!((was, e), (Eye::Asleep, Eye::Blinks) | (Eye::Blinks, Eye::Awake) | (Eye::Awake, Eye::Asleep))); } was = e; } assert!(n[2] > n[1] && n[0] > n[2]); }
    /// Somebody who stops when the light blinks and goes on when it is green gets in and out again, and in good time.
    fn play(careful: bool) -> (f32, Vec<Felt>, Vent) { let mut v = Vent::new(); let (mut t, dt) = (0.0f32, 1.0 / 60.0); let mut log = vec![]; let mut back = false; let mut grab = 0.0;
        while t < 400.0 { t += dt; if v.offer().is_some() && !back { v.work = v.offer().map(|w| (w, 0.0)); } let busy = !back && v.s >= AT_CASE - 0.01; if busy { grab += dt; if grab > 6.2 { back = true; } }
            let push = if careful && seen_by(v.s).is_some_and(|e| gaze(e, t).0 != Eye::Asleep) { 0.0 } else if back { -1.0 } else { 1.0 }; if let Some(f) = v.step(dt, t, push, busy && !back, false) { if f != Felt::Knock { log.push(f); } if f == Felt::Seen || f == Felt::Air { break } } if back && v.out() { break } } (t, log, v) }
    #[test] fn a_careful_man_comes_and_goes() { let (t, log, v) = play(true); assert_eq!(log, vec![Felt::Done(Work::Fan), Felt::Done(Work::Grille), Felt::Done(Work::Hook)], "{t}"); assert!(v.out() && (90.0..190.0).contains(&t), "{t}"); assert!(v.left().unwrap() > 45.0, "{:?}", v.left()); }
    #[test] fn a_hasty_one_is_seen() { let (_, log, v) = play(false); assert_eq!(*log.last().unwrap(), Felt::Seen); assert!(seen_by(v.s).is_some()); }
    #[test] fn they_miss_the_air() { let mut v = Vent::new(); v.s = AT_FAN; v.work = Some((Work::Fan, 0.0)); let mut n = 0; for k in 0..30000 { if v.step(0.01, k as f32 * 0.01, 0.0, false, false) == Some(Felt::Air) { n += 1; assert!(v.left() == Some(0.0)); } } assert_eq!(n, 1); }
    #[test] fn nothing_goes_through_a_shut_grille() { let mut v = Vent::new(); for k in 0..4000 { v.step(0.01, k as f32 * 0.01, 1.0, false, true); } assert!((v.s - AT_FAN).abs() < 1e-3); v.air = Some(0.0); for k in 0..4000 { v.step(0.01, k as f32 * 0.01, 1.0, false, true); } assert!((v.s - AT_GRILLE).abs() < 1e-3); v.open = true; for k in 0..400 { v.step(0.01, k as f32 * 0.01, 1.0, false, true); } assert!((v.s - AT_GRILLE).abs() < 1e-3); v.hooked = true; for k in 0..4000 { v.step(0.01, k as f32 * 0.01, 1.0, false, true); } assert!((v.s - AT_CASE).abs() < 1e-3); for k in 0..9000 { v.step(0.01, k as f32 * 0.01, -1.0, false, true); } assert!(v.s == 0.0 && v.out()); }
    /// He bends, he comes up again, and only on the line; his hands (a metre before his hips and half a metre over them in that pose) get to the stone and to the gold, his feet stay under the ceiling.
    #[test] fn he_bends_to_what_he_takes() { let mut v = Vent::new(); v.s = 3.0; for _ in 0..300 { v.bend(0.01, Some(false)); } assert_eq!(v.dip, 0.0); v.air = Some(0.0); v.open = true; v.hooked = true;
        for (deep, s, want, tall) in [(false, AT_CASE, [85.0, 5.85], 6.05), (true, AT_GOLD, [87.45, 5.30], 5.55)] { v.s = s; for _ in 0..130 { v.bend(0.01, Some(deep)); } assert_eq!(v.dip, 1.0); let (a, d, t) = v.bow(); let (p, _, _) = body(v.s); let (x, z) = (p[0] - a, p[2] + 0.07 - d); let hand = [x - (1.0 * t.cos() + 0.5 * t.sin()), z + 0.5 * t.cos() - 1.0 * t.sin()]; let feet = z + 0.4 * t.cos() + 1.0 * t.sin(); assert!((hand[0] - want[0]).abs() < 0.32 && hand[1] > want[1] && hand[1] < tall, "{deep} {hand:?}"); assert!(feet < 6.80, "{feet}"); for _ in 0..140 { v.bend(0.01, None); } assert_eq!(v.dip, 0.0); } }
    /// The camera stays inside the duct, and in the vault inside the room; it never jumps while he only crawls on.
    #[test] fn one_always_sees_something() { for view_ in 0..3u8 { let mut v = Vent::new(); v.view = view_; v.air = Some(0.0); v.open = true; v.hooked = true; let mut was: Option<(V, V, f32)> = None; while v.s < AT_CASE { v.s += 0.01; let c = view(&v); assert!(far(c.0, c.1) > 0.5, "{view_} {}", v.s);
        if !v.hangs() { let near = (0..4000).map(|k| at(k as f32 * 0.01 - 2.0)).map(|p| { let q = c.0; let (dx, dy, dz) = (q[0] - p.0[0], q[1] - p.0[1], q[2] - p.0[2]); if (dx * p.1[0] + dy * p.1[1]).abs() > 0.03 { 9.0 } else { (dx.hypot(dy) / 0.43).max((dz - 0.35).abs() / 0.33) } }).fold(9.0f32, f32::min); assert!(near < 1.0, "{view_} {} {near} {c:?}", v.s); } else { assert!(c.0[0] > 79.6 && c.0[0] < 90.6 && c.0[1] > 18.3 && c.0[1] < 27.7 && c.0[2] > 4.6 && c.0[2] < 6.55, "{c:?}"); }
        if let Some(w) = was { let jump = far(w.0, c.0); let cut = (v.s - LONG - 0.30).abs() < 0.02 || view_ == 2 && (v.s - 1.55).abs() < 0.02 || view_ == 1; assert!(jump < 0.06 || cut, "{view_} {} {jump}", v.s); } was = Some(c); } } }
    /// With the alarm on he gets from the case to the wall outside before the doors lock.
    #[test] fn he_can_flee() { let mut v = Vent::new(); v.air = Some(0.0); v.open = true; v.hooked = true; v.s = AT_CASE; let mut t = 0.0; while !v.out() { t += 0.01; v.step(0.01, t, -1.0, false, true); assert!(t < 60.0); } assert!(t < crate::plan::LOUD - 12.0, "{t}"); }
}

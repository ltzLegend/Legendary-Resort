//! TEE-127, golf on the lagoon: six bays on the west bank, seven rings, a floating chip and the island with its cup. How a ball flies, what it hits, what that pays. No game in here.
use crate::plan::*;
pub const BAYS_N: usize = 6;
/// The ball on the tee of a bay.
pub fn tee(bay: usize) -> V { [-32.75, 137.238 - 3.6 * bay as f32, 4.575] }
/// A ball struck from a tee: the way it goes in the plan (degrees from +x toward +d) and how far it carries.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Shot { pub from: V, pub turn: f32, pub carry: f32 }
pub const NEAR: f32 = 18.0; pub const FAR_: f32 = 104.0;
/// So far a stroke of this strength carries.
pub fn carry(power: f32) -> f32 { NEAR + (FAR_ - NEAR) * power.clamp(0.0, 1.0).powf(1.15) }
/// The strength that carries so far.
pub fn power(carry: f32) -> f32 { ((carry - NEAR) / (FAR_ - NEAR)).clamp(0.0, 1.0).powf(1.0 / 1.15) }
impl Shot {
    pub fn along(&self) -> [f32; 2] { let (s, c) = self.turn.to_radians().sin_cos(); [c, s] }
    pub fn falls(&self) -> V { let a = self.along(); [self.from[0] + a[0] * self.carry, self.from[1] + a[1] * self.carry, 4.36] }
    /// The height over the straight line at its highest; high enough for the roofs of the huts on the water.
    fn rise(&self) -> f32 { 0.28 * self.carry + 1.5 }
    pub fn time(&self) -> f32 { 2.0 * (2.0 * self.rise() / 9.81).sqrt() * 0.92 }
    /// Where the ball is after `t` seconds.
    pub fn at(&self, t: f32) -> V { let u = (t / self.time()).clamp(0.0, 1.0); let e = self.falls(); [self.from[0] + (e[0] - self.from[0]) * u, self.from[1] + (e[1] - self.from[1]) * u, self.from[2] + (e[2] - self.from[2]) * u + 4.0 * self.rise() * u * (1.0 - u)] }
}
/// What came of a stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Hit { Ring(usize), Chip, Green, Ace, Water, Land }
/// What it pays, in dollars. A bucket of ten balls costs $100.
pub const BUCKET: u64 = 100; pub const BALLS_N: u32 = 10; const PAYS: [u64; 7] = [10, 15, 25, 35, 50, 75, 100];
pub fn pays(h: Hit) -> u64 { match h { Hit::Ring(k) => PAYS[k], Hit::Chip => 200, Hit::Green => 100, Hit::Ace => 10_000, _ => 0 } }
pub fn called(h: Hit) -> String { match h { Hit::Ring(k) => format!("Ring {}", k + 1), Hit::Chip => "The Legendary chip".into(), Hit::Green => "On the green".into(), Hit::Ace => "Hole in one".into(), Hit::Water => "Splash".into(), Hit::Land => "Out of bounds".into() } }
/// The lagoon, roughly: what falls elsewhere is lost on the deck behind it.
pub fn wet(p: V) -> bool { (-38.0..=103.0).contains(&p[0]) && (62.0..=172.0).contains(&p[1]) && !((2.0..86.0).contains(&p[0]) && p[1] < 122.0 - 0.0012 * (p[0] - 34.0).powi(2) * 4.0) }
pub fn hit(p: V) -> Hit {
    let (m, r) = TARGETS[8]; let g = gap(p, m); if g < 0.30 { return Hit::Ace } if g <= r { return Hit::Green } let (m, r) = TARGETS[7]; if gap(p, m) <= r { return Hit::Chip }
    for k in 0..7 { let (m, r) = TARGETS[k]; if gap(p, m) <= r { return Hit::Ring(k) } } if wet(p) { Hit::Water } else { Hit::Land }
}
/// The target one looks at from a tee: the one nearest to this direction, if any is within a few degrees; how far it is and how much it is off.
pub fn looked_at(bay: usize, turn: f32) -> Option<(usize, f32, f32)> { let f = tee(bay); (0..9).filter_map(|k| { let m = TARGETS[k].0; let a = (m[1] - f[1]).atan2(m[0] - f[0]).to_degrees(); let off = a - turn; let far = gap(m, f); let half = (TARGETS[k].1 / far).atan().to_degrees(); (off.abs() < half + 0.8).then_some((k, far, off)) }).min_by(|a, b| a.2.abs().total_cmp(&b.2.abs())) }
pub const SWING: [f32; 2] = [-24.0, 68.0];
/// The needle: up and down, a little faster near the top.
pub fn needle(t: f32) -> f32 { let k = (t / 1.55) % 2.0; let x = if k < 1.0 { k } else { 2.0 - k }; x.powf(1.12) }
/// Nobody strikes the same twice: a little in the way, a little in the length.
pub fn scatter(n: u32) -> (f32, f32) { let a = (mix(n, 71) % 2001) as f32 / 1000.0 - 1.0; let b = (mix(n, 113) % 2001) as f32 / 1000.0 - 1.0; (0.55 * a * a.abs(), 1.0 + 0.014 * b) }
/// How the guests strike: mostly at a ring, not always well.
pub fn guest(n: u32, bay: usize) -> Shot { let k = [0, 1, 2, 7, 3, 1, 4, 0, 2, 8, 5][(mix(n, 5 + bay as u32) % 11) as usize]; let f = tee(bay); let m = TARGETS[k].0; let a = (mix(n, 41) % 2001) as f32 / 1000.0 - 1.0; let b = (mix(n, 43) % 2001) as f32 / 1000.0 - 1.0; Shot { from: f, turn: (m[1] - f[1]).atan2(m[0] - f[0]).to_degrees() + 5.5 * a * a.abs(), carry: gap(m, f) * (1.0 + 0.13 * b * b.abs()) } }
#[cfg(test)] mod tests { use super::*;
    fn at(bay: usize, k: usize) -> Shot { let f = tee(bay); let m = TARGETS[k].0; Shot { from: f, turn: (m[1] - f[1]).atan2(m[0] - f[0]).to_degrees(), carry: gap(m, f) } }
    #[test] fn every_target_can_be_hit_from_every_bay() { for b in 0..BAYS_N { for k in 0..9 { let s = at(b, k); let h = hit(s.falls()); let want = match k { 7 => Hit::Chip, 8 => Hit::Ace, _ => Hit::Ring(k) }; assert_eq!(h, want, "bay {b} target {k}"); assert!((SWING[0]..=SWING[1]).contains(&s.turn), "bay {b} target {k}: {:.1}", s.turn); assert!((NEAR..FAR_).contains(&s.carry) && (carry(power(s.carry)) - s.carry).abs() < 0.05); let l = looked_at(b, s.turn).unwrap(); assert!(l.2.abs() < 0.01 || l.0 != k); } } }
    #[test] fn the_ball_goes_over_the_huts() { // the round bar at (-17.6, 122), roof 9.4; the hut at (-21.7, 133.1), roof 8.6
        let mut low = 99.0f32; for b in 0..BAYS_N { for k in 0..9 { let s = at(b, k); let mut t = 0.0; while t < s.time() { let p = s.at(t); for (c, r, z) in [([-17.6, 122.0, 0.0], 4.6, 9.4), ([-21.7, 133.1, 0.0], 3.2, 8.6)] { if gap(p, c) < r { low = low.min(p[2] - z); } } t += 0.02; } } } println!("least height over a roof {low:.2} m"); assert!(low > -0.4); }
    #[test] fn a_flight_ends_on_the_water() { let s = at(2, 4); assert!((2.4..5.2).contains(&s.time()), "{}", s.time()); assert_eq!(s.at(0.0), s.from); let e = s.at(s.time()); assert!(gap(e, s.falls()) < 1e-3 && (e[2] - 4.36).abs() < 1e-3); }
    #[test] fn what_misses_is_a_splash() { assert_eq!(hit([25.0, 140.0, 4.3]), Hit::Water); assert_eq!(hit([25.0, 100.0, 4.3]), Hit::Land); assert_eq!(hit([60.0, 185.0, 4.3]), Hit::Land); }
    #[test] fn the_house_keeps_a_little() { // somebody who aims well and stops the needle within five hundredths
        let mut paid = 0u64; let n = 4000u32; for i in 0..n { let k = [2, 3, 4, 6, 7][(mix(i, 1) % 5) as usize]; let b = (i % 6) as usize; let f = tee(b); let m = TARGETS[k].0; let miss = ((mix(i, 9) % 2001) as f32 / 1000.0 - 1.0) * 0.075; let (a, l) = scatter(i); let s = Shot { from: f, turn: (m[1] - f[1]).atan2(m[0] - f[0]).to_degrees() + a + ((mix(i, 17) % 2001) as f32 / 1000.0 - 1.0) * 1.6, carry: carry(power(gap(m, f)) + miss) * l }; paid += pays(hit(s.falls())); } let per = paid as f32 / n as f32 * BALLS_N as f32; println!("a bucket for ${BUCKET} pays a practised hand ${per:.0} on average"); assert!((60.0..900.0).contains(&per)); }
    #[test] fn the_needle_goes_up_and_down() { let mut top = 0.0f32; for i in 0..700 { let v = needle(i as f32 * 0.01); assert!((0.0..=1.0).contains(&v)); top = top.max(v); } assert!(top > 0.99 && needle(0.0) == 0.0); }
}

// ---- the putting green on the terrace of his penthouse: free, as long as he likes (he asked for it on 24 Dec 2026)
pub const CUP: [f32; 2] = [-54.95, 109.10]; pub const TURF: f32 = 26.845; const TURF_X: [f32; 2] = [-55.40, -53.78]; const TURF_D: [f32; 2] = [106.76, 109.44]; const DRAG: f32 = 0.85;
/// Four places for the ball, one after the other.
pub const SPOTS: [[f32; 2]; 4] = [[-54.80, 107.05], [-55.08, 107.30], [-54.62, 107.20], [-54.92, 107.62]];
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Putt { In, Short(u32), Past(u32) }
/// A ball that rolls: from where, which way (degrees from +x toward +d), how fast at first; where it stops, and whether the cup takes it.
#[derive(Clone, Copy, Debug)] pub struct Roll { pub from: [f32; 2], dir: [f32; 2], v: f32, pub stop: f32, pub end: Putt }
pub fn to_cup(k: usize) -> (f32, f32) { let s = SPOTS[k]; let (x, d) = (CUP[0] - s[0], CUP[1] - s[1]); (d.atan2(x).to_degrees(), x.hypot(d)) }
/// The speed for a strength of the needle, and the strength that just reaches so far.
pub fn speed(p: f32) -> f32 { 0.75 + 1.75 * p.clamp(0.0, 1.0) }
pub fn enough(far: f32) -> f32 { (((2.0 * DRAG * (far + 0.10)).sqrt() - 0.75) / 1.75).clamp(0.0, 1.0) }
impl Roll {
    pub fn new(k: usize, turn: f32, p: f32) -> Roll {
        let from = SPOTS[k]; let (s, c) = turn.to_radians().sin_cos(); let v = speed(p); let full = v * v / (2.0 * DRAG); let (x, d) = (CUP[0] - from[0], CUP[1] - from[1]); let along = x * c + d * s; let miss = (x * s - d * c).abs();
        let at_cup = v * v - 2.0 * DRAG * along; let fast = at_cup.max(0.0).sqrt(); if along > 0.0 && at_cup > 0.0 && fast < 1.7 && miss < 0.060 - 0.020 * fast { return Roll { from, dir: [c, s], v, stop: along, end: Putt::In } }
        let wall = |p: f32, v: f32, r: [f32; 2]| if v > 1e-4 { (r[1] - p) / v } else if v < -1e-4 { (r[0] - p) / v } else { 99.0 }; let stop = full.min(wall(from[0], c, TURF_X)).min(wall(from[1], s, TURF_D)).max(0.0); let e = [from[0] + c * stop, from[1] + s * stop]; let cm = ((e[0] - CUP[0]).hypot(e[1] - CUP[1]) * 100.0).round() as u32;
        Roll { from, dir: [c, s], v, stop, end: if stop < along { Putt::Short(cm) } else { Putt::Past(cm) } }
    }
    /// Where it is after t seconds, and whether it still rolls.
    pub fn at(&self, t: f32) -> ([f32; 2], bool) { let top = self.v / DRAG; let u = t.min(top); let s = self.v * u - 0.5 * DRAG * u * u; let on = s < self.stop - 1e-3 && t < top; let s = s.min(self.stop); ([self.from[0] + self.dir[0] * s, self.from[1] + self.dir[1] * s], on) }
}
pub fn putt_says(p: Putt) -> String { match p { Putt::In => "In the cup".into(), Putt::Short(cm) => format!("{cm} cm short"), Putt::Past(cm) => format!("{cm} cm past") } }

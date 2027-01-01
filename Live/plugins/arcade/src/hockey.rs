//! Air hockey: a puck on a cushion of air, two mallets, first to five. Metres in the table's frame: x across, y along it; 0 in the middle, man 0 at the end where y is negative. No game in here.
pub type V2 = [f32; 2];
/// How far the puck's middle gets, the half width of a goal for it, how close it comes to a mallet's middle.
pub const WIDE: f32 = 0.553; pub const LONG: f32 = 1.046; pub const GOAL: f32 = 0.166; pub const TOUCH: f32 = 0.148; pub const SIDE: f32 = 0.51; pub const BACK: f32 = 0.993; pub const FRONT: f32 = 0.27;
pub const TO: u8 = 5; const STEP: f32 = 1.0 / 480.0; const FAST: f32 = 5.6;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Heard { Band(f32, V2), Hit(f32, V2), Goal(usize), Won(usize), Drop }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Phase { /** the puck lies ready for this man */ Serve(f32, usize), Play, Scored(f32, usize), Over(f32, usize) }
#[derive(Clone, Copy, Debug)] pub struct Man { pub at: V2, pub v: V2, /** 0 a beginner … 1 hard to beat */ pub skill: f32, wait: f32, want: V2, fast: f32, aim: f32, off: f32 }
#[derive(Clone, Debug)] pub struct Rink { pub puck: V2, pub v: V2, /** how far it has turned, radians */ pub turn: f32, spin: f32, pub men: [Man; 2], pub score: [u8; 2], pub phase: Phase, still: f32, seed: u32, left: f32 }
fn hyp(a: V2) -> f32 { a[0].hypot(a[1]) }
/// Where the puck's middle crosses the line y = `line` on its way, the bands counted.
pub fn meets(p: V2, v: V2, line: f32) -> Option<(f32, f32)> { if v[1].abs() < 0.05 { return None } let t = (line - p[1]) / v[1]; if t < 0.0 { return None } let mut x = p[0] + v[0] * t; for _ in 0..6 { if x > WIDE { x = 2.0 * WIDE - x } else if x < -WIDE { x = -2.0 * WIDE - x } else { break } } Some((x.clamp(-WIDE, WIDE), t)) }
impl Rink {
    pub fn new(seed: u32, skill: [f32; 2]) -> Rink { let m = |i: usize| Man { at: [0.0, if i == 0 { -0.80 } else { 0.80 }], v: [0.0; 2], skill: skill[i], wait: 0.0, want: [0.0, 0.0], fast: 1.0, aim: 0.0, off: 0.0 }; Rink { puck: [0.0, -0.30], v: [0.0; 2], turn: 0.0, spin: 0.0, men: [m(0), m(1)], score: [0; 2], phase: Phase::Serve(0.8, 0), still: 0.0, seed: seed | 1, left: 0.0 } }
    fn chance(&mut self) -> f32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; (self.seed >> 8) as f32 / 16777216.0 }
    fn side(i: usize) -> f32 { if i == 0 { 1.0 } else { -1.0 } }
    pub fn over(&self) -> bool { matches!(self.phase, Phase::Over(..)) }
    pub fn again(&mut self, first: usize) { let k = [self.men[0].skill, self.men[1].skill]; let s = self.seed; let at = [self.men[0].at, self.men[1].at]; *self = Rink::new(s, k); self.men[0].at = at[0]; self.men[1].at = at[1]; self.serve(first); }
    fn serve(&mut self, to: usize) { self.phase = Phase::Serve(0.7, to); self.puck = [0.0, -0.30 * Self::side(to)]; self.v = [0.0; 2]; self.still = 0.0; }
    /// What man `i` wants his mallet to do now, when nobody holds the stick: where to, and how fast.
    fn think(&mut self, i: usize, dt: f32) -> V2 {
        let s = Self::side(i); let own = |p: V2| [p[0] * s, p[1] * s]; let (p, v) = (own(self.puck), own(self.v)); let at = own(self.men[i].at); let k = self.men[i].skill; self.men[i].wait -= dt;
        if self.men[i].wait <= 0.0 { self.men[i].wait = 0.24 - 0.17 * k + 0.06 * self.chance(); let (a, b) = (self.chance(), self.chance()); self.men[i].off = (a - 0.5) * (0.46 - 0.36 * k); if b < 0.30 { let c = self.chance(); let him = own(self.men[1 - i].at)[0]; self.men[i].aim = match (c * 6.0) as u32 { 0 => -1.10, 1 => 1.10, _ => if him > 0.0 { -0.115 } else { 0.115 } }; }
            let off = self.men[i].off; let playing = matches!(self.phase, Phase::Play) || matches!(self.phase, Phase::Serve(t, to) if to == i && t < 0.1); let (want, fast) = if !playing { ([0.0, -0.80], 0.8) }
                // it comes: he stands where it will cross
                else if v[1] < -0.35 && p[1] > -0.86 && p[1] < 0.10 + 0.75 * k { let (x, t) = meets(p, v, -0.82).unwrap_or((p[0], 1.0)); ([(x + off).clamp(-0.34, 0.34), -0.82], (((x - at[0]).abs() / t.max(0.05)) * 1.5).clamp(0.35, 0.35 + 1.25 * k)) }
                // it lies in his half: behind it, then through it toward the goal or by the band
                else if p[1] < -0.06 && v[1] < 1.1 { let goal = [self.men[i].aim * if self.men[i].aim.abs() > 1.0 { 1.0 } else { 1.0 }, LONG]; let d = [goal[0] - p[0], goal[1] - p[1]]; let l = hyp(d); let d = [d[0] / l, d[1] / l]; let behind = [p[0] - d[0] * 0.24, (p[1] - d[1] * 0.24).max(-BACK)]; let r = [p[0] - at[0], p[1] - at[1]]; let along = r[0] * d[0] + r[1] * d[1]; let beside = (r[0] * d[1] - r[1] * d[0]).abs();
                    if along > 0.10 && beside < 0.055 + 0.03 * (1.0 - k) { ([p[0] + d[0] * 0.34 + off * 0.25, p[1] + d[1] * 0.34], 2.3 + 1.8 * k) } else if along < 0.05 && r[0].abs() < 0.17 { ([at[0] + if r[0] > 0.0 { -0.3 } else { 0.3 }, -BACK], 1.6 + 0.8 * k) } else { (behind, 1.6 + 1.2 * k) } }
                else { ([(p[0] * 0.50 + off).clamp(-0.30, 0.30), -0.80], 0.45 + 0.6 * k) }; self.men[i].want = [want[0] * s, want[1] * s]; self.men[i].fast = fast; }
        let m = &self.men[i]; let d = [m.want[0] - m.at[0], m.want[1] - m.at[1]]; let l = hyp(d); if l < 0.004 { return [0.0; 2] } let q = m.fast.min(l * 14.0); [d[0] / l * q, d[1] / l * q]
    }
    /// `dt` seconds later. `hands`: how fast each mallet is asked to go, None: that man thinks for himself.
    pub fn step(&mut self, dt: f32, hands: [Option<V2>; 2], mut hear: impl FnMut(Heard)) {
        self.left = (self.left + dt).min(0.1);
        while self.left >= STEP { self.left -= STEP; let t = STEP;
            for i in 0..2 { let want = match hands[i] { Some(v) => { let l = hyp(v); if l > 2.9 { [v[0] / l * 2.9, v[1] / l * 2.9] } else { v } } None => self.think(i, t) }; let m = &mut self.men[i]; let k = 1.0 - (-t / 0.030f32).exp(); for a in 0..2 { m.v[a] += (want[a] - m.v[a]) * k; }
                let was = m.at; let s = Self::side(i); let y = (m.at[1] + m.v[1] * t) * s; m.at = [(m.at[0] + m.v[0] * t).clamp(-SIDE, SIDE), y.clamp(-BACK, -FRONT) * s]; m.v = [(m.at[0] - was[0]) / t, (m.at[1] - was[1]) / t]; }
            match self.phase {
                Phase::Serve(w, to) => { if w > 0.0 { self.phase = Phase::Serve(w - t, to); } else { hear(Heard::Drop); self.phase = Phase::Play; } }
                Phase::Scored(w, by) => { if w > 0.0 { self.phase = Phase::Scored(w - t, by); } else { self.serve(1 - by); } }
                Phase::Over(w, by) => self.phase = Phase::Over(w + t, by), Phase::Play => {} }
            if !matches!(self.phase, Phase::Play | Phase::Over(..)) { continue }
            let slow = (-0.20 * t).exp(); self.v = [self.v[0] * slow, self.v[1] * slow]; self.puck = [self.puck[0] + self.v[0] * t, self.puck[1] + self.v[1] * t]; self.turn += self.spin * t; self.spin *= (-0.5 * t).exp();
            for i in 0..2 { let m = self.men[i]; let d = [self.puck[0] - m.at[0], self.puck[1] - m.at[1]]; let l = hyp(d); if l < TOUCH { let n = if l > 1e-4 { [d[0] / l, d[1] / l] } else { [0.0, Self::side(i)] }; let r = [self.v[0] - m.v[0], self.v[1] - m.v[1]]; let into = r[0] * n[0] + r[1] * n[1]; if into < 0.0 { let q = -(1.0 + 0.86) * into; self.v = [self.v[0] + n[0] * q, self.v[1] + n[1] * q]; let side = r[0] * -n[1] + r[1] * n[0]; self.spin = (self.spin + side * 5.0).clamp(-24.0, 24.0); if -into > 0.12 { hear(Heard::Hit((-into / 4.0).min(1.0), self.puck)); } }
                self.puck = [m.at[0] + n[0] * TOUCH, m.at[1] + n[1] * TOUCH];
                // squeezed against a band the mallet gives way
                let q = [self.puck[0].clamp(-WIDE, WIDE), if self.puck[0].abs() < GOAL { self.puck[1] } else { self.puck[1].clamp(-LONG, LONG) }]; if q != self.puck { self.puck = q; let d = [q[0] - m.at[0], q[1] - m.at[1]]; let l = hyp(d).max(1e-4); if l < TOUCH { let s = Self::side(i); let a = [q[0] - d[0] / l * TOUCH, q[1] - d[1] / l * TOUCH]; self.men[i].at = [a[0].clamp(-SIDE, SIDE), (a[1] * s).clamp(-BACK, -FRONT) * s]; } } } }
            let l = hyp(self.v); if l > FAST { self.v = [self.v[0] * FAST / l, self.v[1] * FAST / l]; }
            if self.puck[0].abs() > WIDE { let h = self.v[0].abs(); self.puck[0] = self.puck[0].clamp(-WIDE, WIDE); if self.v[0] * self.puck[0] > 0.0 { self.v[0] *= -0.88; self.spin += self.v[1] * 2.0 * self.puck[0].signum(); if h > 0.1 { hear(Heard::Band((h / 4.0).min(1.0), self.puck)); } } }
            if self.puck[1].abs() > LONG { if self.puck[0].abs() < GOAL { if self.puck[1].abs() > LONG + 0.075 && self.phase == Phase::Play { let by = if self.puck[1] > 0.0 { 0 } else { 1 }; self.score[by] += 1; hear(Heard::Goal(by)); if self.score[by] >= TO { hear(Heard::Won(by)); self.phase = Phase::Over(0.0, by); } else { self.phase = Phase::Scored(1.3, by); } self.v = [0.0; 2]; self.puck = [self.puck[0], (LONG + 0.09) * self.puck[1].signum()]; } }
                else { let h = self.v[1].abs(); self.puck[1] = self.puck[1].clamp(-LONG, LONG); if self.v[1] * self.puck[1] > 0.0 { self.v[1] *= -0.88; if h > 0.1 { hear(Heard::Band((h / 4.0).min(1.0), self.puck)); } } } }
            // what is over the edge of a goal falls in
            if self.puck[1].abs() > LONG && self.phase == Phase::Play { self.v[1] += self.puck[1].signum() * 3.0 * t; }
            // it lies where nobody gets at it, or nobody wants it
            if self.phase == Phase::Play { let mid = self.puck[1].abs() < 0.135; if hyp(self.v) < 0.05 { self.still += t; if self.still > if mid { 1.6 } else { 7.0 } { let to = if mid { if self.chance() < 0.5 { 1 } else { 0 } } else if self.puck[1] > 0.0 { 0 } else { 1 }; self.serve(to); } } else { self.still = 0.0; } }
        }
    }
    /// The puck is to be seen.
    pub fn there(&self) -> bool { match self.phase { Phase::Scored(w, _) => w > 1.15, Phase::Over(w, _) => w < 0.15, _ => true } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn whole_matches() { let (mut won, mut long, mut hits) = ([0; 2], vec![], 0); for s in 0..24u32 { let mut r = Rink::new(s * 77 + 5, [0.45, 0.45]); let mut t = 0.0; while !r.over() && t < 900.0 { r.step(1.0 / 60.0, [None, None], |h| if let Heard::Hit(..) = h { hits += 1; }); t += 1.0 / 60.0; assert!(r.puck.iter().chain(&r.v).all(|v| v.is_finite()) && r.puck[0].abs() <= WIDE + 1e-3 && r.puck[1].abs() < LONG + 0.12, "{:?}", r.puck); for i in 0..2 { let d = [r.puck[0] - r.men[i].at[0], r.puck[1] - r.men[i].at[1]]; assert!(hyp(d) > TOUCH - 0.035 || !r.there(), "in the mallet {d:?}"); assert!(r.men[i].at[0].abs() <= SIDE + 1e-4 && (FRONT - 1e-4..=BACK + 1e-4).contains(&(r.men[i].at[1] * -Rink::side(i)))); } }
        assert!(r.over(), "no end: {:?} after {t}", r.score); if let Phase::Over(_, w) = r.phase { won[w] += 1; } long.push(t); } let m = long.iter().sum::<f32>() / 24.0; println!("won {won:?}, a match lasts {m:.0} s, {hits} hits"); assert!((25.0..420.0).contains(&m) && won[0] > 4 && won[1] > 4); }
    #[test] fn the_better_man_wins() { let mut w = 0; for s in 0..20u32 { let mut r = Rink::new(s * 31 + 3, [0.1, 0.9]); let mut t = 0.0; while !r.over() && t < 1200.0 { r.step(1.0 / 60.0, [None, None], |_| {}); t += 1.0 / 60.0; } if matches!(r.phase, Phase::Over(_, 1)) { w += 1; } } println!("the better one won {w} of 20"); assert!(w >= 14); }
    #[test] fn a_hand_that_only_holds() { let mut r = Rink::new(9, [0.0, 0.5]); let mut t = 0.0; while !r.over() && t < 1200.0 { r.step(1.0 / 60.0, [Some([0.0, 0.0]), None], |_| {}); t += 1.0 / 60.0; } assert!(matches!(r.phase, Phase::Over(_, 1)), "{:?} {:?}", r.phase, r.score); r.again(0); assert_eq!(r.score, [0, 0]); }
    #[test] fn the_bands_are_counted() { let (x, _) = meets([0.0, 0.0], [1.0, -1.0], -0.8).unwrap(); assert!((x - (2.0 * WIDE - 0.8)).abs() < 1e-4); assert!(meets([0.0, 0.0], [0.0, 1.0], -0.8).is_none()); }
}

#[cfg(test)] mod rate { use super::*; #[test] fn goals() { for (a, b) in [(0.2f32, 0.2f32), (0.45, 0.45), (0.7, 0.7), (0.45, 0.65), (0.9, 0.9)] { let mut g = [0u32; 2]; let mut t = 0.0f32; for s in 0..12u32 { let mut r = Rink::new(s * 13 + 1, [a, b]); let mut q = 0.0; while !r.over() && q < 600.0 { r.step(1.0 / 60.0, [None, None], |_| {}); q += 1.0 / 60.0; } g[0] += r.score[0] as u32; g[1] += r.score[1] as u32; t += q; } println!("skill {a} {b}: a goal every {:.0} s, {g:?}, a match {:.0} s", t / (g[0] + g[1]) as f32, t / 12.0); } } }

//! A pinball table: a steel ball on a sloping field, two flippers, three bumpers, two slings, a lane on the right with a spring. Metres in the table's frame: u away from the player
//! (0 where the ball is lost), v to his left, 0 the middle. No game in here.
pub type V2 = [f32; 2];
pub const R: f32 = 0.014; const STEP: f32 = 1.0 / 1200.0; const SLOPE: f32 = 0.80; pub const LANE: V2 = [0.069, -0.284];
/// The flippers: hinge, how they lie (direction of the tip), and how far they swing. Left, right.
pub const HINGE: [V2; 2] = [[0.211, 0.155], [0.211, -0.122]]; pub const LONG: f32 = 0.119; pub const LIES: [f32; 2] = [-112.0, 112.0]; pub const SWING: f32 = 51.0;
pub const BUMPERS: [V2; 3] = [[0.781, 0.119], [0.915, -0.069], [0.604, -0.112]]; pub const BUMP: f32 = 0.051;
const POSTS: [V2; 2] = [[0.475, -0.182], [0.475, 0.182]]; const SLINGS: [[V2; 2]; 2] = [[[0.485, 0.238], [0.349, 0.176]], [[0.485, -0.213], [0.349, -0.157]]];
/// The arch over the field, its feet, and the rails that lead what comes down the sides back to the flippers (they are drawn on the glass-smooth floor only).
const ARCH: [V2; 13] = [[0.875, 0.232], [0.922, 0.225], [0.967, 0.203], [1.004, 0.169], [1.033, 0.124], [1.052, 0.073], [1.058, 0.017], [1.052, -0.039], [1.033, -0.091], [1.004, -0.135], [0.967, -0.169], [0.922, -0.191], [0.875, -0.198]];
/// The side of the lane, and two brass rails of our own (arc99.py makes them) that bring back into the field what comes down the sides.
pub const RAILS: [[V2; 2]; 2] = [[[0.672, 0.304], [0.588, 0.222]], [[0.612, -0.250], [0.552, -0.203]]];
const WALLS: [([V2; 2], f32); 3] = [([[-0.02, -0.254], [0.901, -0.254]], 0.0055), (RAILS[0], 0.003), (RAILS[1], 0.003)];
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Heard { Pull, Go(f32), Flip(usize), Drop(usize), Bumper(usize), Sling(usize), Wall(f32), Post, Lane(usize), Drain, Extra, Jackpot, Over }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Ball { /** in the lane, on the spring */ Waits, /** up the lane and over the arch: how far, how fast */ Way(f32, f32), Free, /** gone, a moment before the next one comes */ Gone(f32) }
#[derive(Clone, Debug)] pub struct Table { pub p: V2, pub v: V2, pub ball: Ball, pub turn: [f32; 2], w: [f32; 2], pub pull: f32, pub score: u32, pub left: u32, pub over: bool, pub flash: [f32; 3], pub hits: u32, /** the five lights before the flippers */ pub lit: [bool; 5], pub times: u32, left_over: f32, was: [bool; 2], seed: u32, still: f32, pub age: f32, saved: bool, pub nudged: f32 }
fn sub(a: V2, b: V2) -> V2 { [a[0] - b[0], a[1] - b[1]] } fn dot(a: V2, b: V2) -> f32 { a[0] * b[0] + a[1] * b[1] } fn len(a: V2) -> f32 { a[0].hypot(a[1]) }
/// The way from the lane over the top of the field: up, round the corner, down the left side.
const WAY: [V2; 13] = [[0.069, -0.284], [0.80, -0.284], [0.915, -0.281], [0.985, -0.262], [1.035, -0.215], [1.064, -0.150], [1.076, -0.070], [1.079, 0.017], [1.070, 0.100], [1.043, 0.175], [0.998, 0.236], [0.940, 0.268], [0.875, 0.272]];
fn way_len() -> f32 { WAY.windows(2).map(|w| len(sub(w[1], w[0]))).sum() }
fn on_way(s: f32) -> (V2, V2) { let mut s = s.max(0.0); for w in WAY.windows(2) { let d = sub(w[1], w[0]); let l = len(d); if s <= l { return ([w[0][0] + d[0] * s / l, w[0][1] + d[1] * s / l], [d[0] / l, d[1] / l]) } s -= l; } let d = sub(WAY[12], WAY[11]); let l = len(d); (WAY[12], [d[0] / l, d[1] / l]) }
/// Where a flipper points now.
pub fn tip(i: usize, turn: f32) -> V2 { let a = (LIES[i] + if i == 0 { turn } else { -turn }).to_radians(); [a.cos(), a.sin()] }
impl Table {
    pub fn new(seed: u32) -> Table { Table { p: LANE, v: [0.0; 2], ball: Ball::Waits, turn: [0.0; 2], w: [0.0; 2], pull: 0.0, score: 0, left: 3, over: false, flash: [0.0; 3], hits: 0, lit: [false; 5], times: 1, left_over: 0.0, was: [false; 2], seed: seed | 1, still: 0.0, age: 0.0, saved: false, nudged: 0.0 } }
    pub fn again(&mut self) { let s = self.seed; *self = Table::new(s.wrapping_mul(33) + 7); }
    fn chance(&mut self) -> f32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; (self.seed >> 8) as f32 / 16777216.0 }
    fn gain(&mut self, n: u32) { self.score += n * self.times; }
    /// `flip`: left and right button held; `pull`: the plunger held; `nudge`: a push of the hip (-1, 0, 1)
    pub fn step(&mut self, dt: f32, flip: [bool; 2], pull: bool, nudge: f32, mut hear: impl FnMut(Heard)) {
        let dt = dt.min(0.1); for f in &mut self.flash { *f = (*f - dt * 4.0).max(0.0); } self.age += dt; self.nudged = (self.nudged - dt).max(0.0); if nudge != 0.0 && self.nudged <= 0.0 && self.ball == Ball::Free { self.nudged = 0.7; self.v[1] += nudge * 0.22; self.v[0] += 0.10; }
        for i in 0..2 { if flip[i] != self.was[i] { hear(if flip[i] { Heard::Flip(i) } else { Heard::Drop(i) }); self.was[i] = flip[i]; } }
        match self.ball {
            Ball::Waits if !self.over => { if pull { if self.pull == 0.0 { hear(Heard::Pull); } self.pull = (self.pull + dt / 1.1).min(1.0); } else if self.pull > 0.0 { let k = self.pull; self.pull = 0.0; if k > 0.06 { hear(Heard::Go(k)); self.ball = Ball::Way(0.0, 0.85 + 1.25 * k); self.age = 0.0; } } self.p = [LANE[0] - 0.045 * self.pull, LANE[1]]; }
            Ball::Gone(t) => { let t = t - dt; self.ball = Ball::Gone(t); if t <= 0.0 { if self.left == 0 { if !self.over { self.over = true; hear(Heard::Over); } self.ball = Ball::Waits; } else { self.ball = Ball::Waits; } self.p = LANE; self.v = [0.0; 2]; } } _ => {} }
        self.left_over = (self.left_over + dt).min(0.1); while self.left_over >= STEP { self.left_over -= STEP; self.tick(flip, &mut hear); }
    }
    fn tick(&mut self, flip: [bool; 2], hear: &mut impl FnMut(Heard)) {
        let t = STEP; for i in 0..2 { let was = self.turn[i]; self.turn[i] = if flip[i] { (self.turn[i] + SWING / 0.069 * t).min(SWING) } else { (self.turn[i] - SWING / 0.108 * t).max(0.0) }; self.w[i] = ((self.turn[i] - was) / t).to_radians() * if i == 0 { 1.0 } else { -1.0 }; }
        match self.ball {
            Ball::Way(s, v) => { let (p, d) = on_way(s); let v = v - SLOPE * d[0] * t - v * 0.10 * t; let s = s + v * t; let whole = way_len(); if s <= 0.0 { self.ball = Ball::Waits; self.p = LANE; return } if s >= whole { self.ball = Ball::Free; self.p = p; self.v = [d[0] * v, d[1] * v]; hear(Heard::Lane(5)); return }
                // too slow over the top: it drops off the arch into the field
                let (p, d) = on_way(s); self.p = p; self.ball = Ball::Way(s, v); if s > 1.08 && v < 0.42 && p[1] > -0.16 { self.ball = Ball::Free; self.p = [1.030 - 0.9 * p[1] * p[1], p[1].clamp(-0.12, 0.15)]; self.v = [-0.20, d[1] * v * 0.8]; } if s > 0.9 { self.age += 0.0; } }
            Ball::Free => {
                self.v[0] -= SLOPE * t; let k = (-0.11 * t).exp(); self.v = [self.v[0] * k, self.v[1] * k]; let l = len(self.v); if l > 3.4 { self.v = [self.v[0] * 3.4 / l, self.v[1] * 3.4 / l]; } let was = self.p; self.p = [self.p[0] + self.v[0] * t, self.p[1] + self.v[1] * t];
                for i in 0..3 { let d = sub(self.p, BUMPERS[i]); let l = len(d); if l < BUMP + R { let n = if l > 1e-5 { [d[0] / l, d[1] / l] } else { [1.0, 0.0] }; let into = dot(self.v, n); let out = (into.abs() * 0.80).max(0.0) + 1.25; self.v = [self.v[0] - n[0] * into + n[0] * out, self.v[1] - n[1] * into + n[1] * out]; let c = (self.chance() - 0.5) * 0.12; self.v[1] += c; self.p = [BUMPERS[i][0] + n[0] * (BUMP + R), BUMPERS[i][1] + n[1] * (BUMP + R)]; self.flash[i] = 1.0; self.hits += 1; self.gain(100); hear(Heard::Bumper(i)); if self.hits % 25 == 0 { self.gain(2500); hear(Heard::Jackpot); } } }
                for q in POSTS { if self.round(q, 0.016, 0.55) > 0.15 { hear(Heard::Post); self.gain(10); } }
                for i in 0..2 { let [a, b] = SLINGS[i]; if let Some((n, into)) = self.bar(a, b, 0.011) { if into > 0.30 && self.p[1].abs() < a[1].abs() { let k = 1.25; self.v = [self.v[0] + n[0] * k, self.v[1] + n[1] * k]; self.gain(50); hear(Heard::Sling(i)); } } }
                for w in ARCH.windows(2) { if let Some((_, into)) = self.bar(w[0], w[1], 0.005) { if into > 0.25 { hear(Heard::Wall((into / 2.5).min(1.0))); } } }
                if self.p[1].abs() > 0.300 { let h = self.v[1].abs(); self.p[1] = self.p[1].clamp(-0.300, 0.300); if self.v[1] * self.p[1] > 0.0 { self.v[1] *= -0.5; if h > 0.25 { hear(Heard::Wall((h / 2.5).min(1.0))); } } } if self.p[0] > 1.081 { self.p[0] = 1.081; let h = self.v[0]; if h > 0.0 { self.v[0] *= -0.5; if h > 0.25 { hear(Heard::Wall((h / 2.5).min(1.0))); } } }
                for (w, thick) in WALLS { if let Some((_, into)) = self.bar(w[0], w[1], thick) { if into > 0.25 { hear(Heard::Wall((into / 2.5).min(1.0))); } } }
                for i in 0..2 { self.flipper(i); }
                // the five lights: whoever rolls over all of them has everything twice, thrice …
                if was[0] > 0.30 && self.p[0] <= 0.30 && self.p[1].abs() < 0.16 { let n = (((self.p[1] + 0.16) / 0.32 * 5.0) as usize).min(4); if !self.lit[n] { self.lit[n] = true; self.gain(250); hear(Heard::Lane(n)); if self.lit.iter().all(|b| *b) { self.lit = [false; 5]; self.times = (self.times + 1).min(6); self.gain(5000); hear(Heard::Jackpot); } } }
                // back in the lane
                if self.p[1] < -0.252 && self.p[0] < 0.10 { self.ball = Ball::Waits; self.p = LANE; self.v = [0.0; 2]; return }
                if len(self.v) < 0.02 { self.still += t; if self.still > 1.5 { self.still = 0.0; let c = self.chance(); self.v = [0.35, c - 0.5]; } } else { self.still = 0.0; }
                if self.p[0] < -0.005 { let early = self.age < 10.0 && !self.saved; if early { self.saved = true; self.age = 99.0; hear(Heard::Extra); } else { self.left -= 1; self.saved = false; hear(Heard::Drain); } self.ball = Ball::Gone(if early { 0.7 } else { 1.1 }); } }
            _ => {} }
    }
    fn round(&mut self, c: V2, r: f32, e: f32) -> f32 { let d = sub(self.p, c); let l = len(d); if l >= r + R || l < 1e-5 { return 0.0 } let n = [d[0] / l, d[1] / l]; let into = -dot(self.v, n); self.p = [c[0] + n[0] * (r + R), c[1] + n[1] * (r + R)]; if into > 0.0 { self.v = [self.v[0] + n[0] * into * (1.0 + e), self.v[1] + n[1] * into * (1.0 + e)]; } into.max(0.0) }
    /// A bar from a to b, so thick: which way it pushed, how hard the ball came.
    fn bar(&mut self, a: V2, b: V2, thick: f32) -> Option<(V2, f32)> { let e = sub(b, a); let k = (dot(sub(self.p, a), e) / dot(e, e)).clamp(0.0, 1.0); let c = [a[0] + e[0] * k, a[1] + e[1] * k]; let d = sub(self.p, c); let l = len(d); let r = if thick == 0.0 { 0.002 } else { thick + R }; if l >= r || l < 1e-6 { return None } let n = [d[0] / l, d[1] / l]; let into = -dot(self.v, n); self.p = [c[0] + n[0] * r, c[1] + n[1] * r]; if into > 0.0 { self.v = [self.v[0] + n[0] * into * 1.58, self.v[1] + n[1] * into * 1.58]; } Some((n, into.max(0.0))) }
    fn flipper(&mut self, i: usize) { let a = HINGE[i]; let q = tip(i, self.turn[i]); let r = sub(self.p, a); let k = dot(r, q).clamp(0.0, LONG); let c = [a[0] + q[0] * k, a[1] + q[1] * k]; let d = sub(self.p, c); let l = len(d); let thick = 0.013 - 0.006 * k / LONG; if l >= thick + R || l < 1e-6 { return } let n = [d[0] / l, d[1] / l]; let w = self.w[i]; let s = [-w * q[1] * k, w * q[0] * k]; let rel = sub(self.v, s); let into = -dot(rel, n); self.p = [c[0] + n[0] * (thick + R), c[1] + n[1] * (thick + R)]; if into > 0.0 { let e = if w != 0.0 { 1.38 } else { 1.30 }; self.v = [self.v[0] + n[0] * into * e, self.v[1] + n[1] * into * e]; } }
    /// What a guest does with the buttons.
    pub fn guess(&self) -> ([bool; 2], bool) { let near = |i: usize| { if self.turn[i] > 1.0 { return self.turn[i] < SWING - 1.0 && self.was[i] } if self.ball != Ball::Free { return false } let s = if i == 0 { -1.0 } else { 1.0 }; let at = [self.p[0] + self.v[0] * 0.030, self.p[1] + self.v[1] * 0.030]; let r = sub(at, HINGE[i]); let q = tip(i, 0.0); let along = dot(r, q); let over = r[0] - q[0] * along / 1.0; let _ = s; self.v[0] < 0.15 && along > 0.030 && along < LONG + 0.014 && over < 0.052 && over > -0.02 }; ([near(0), near(1)], self.ball == Ball::Waits && self.pull < 0.90) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn whole_games() { let mut o = vec![]; for s in 0..30u32 { let mut t = Table::new(s * 7919 + 11); let mut n = 0u32; let mut kinds = [0u32; 6]; while !t.over && n < 60 * 1200 { let (f, p) = t.guess(); t.step(1.0 / 60.0, f, p, 0.0, |h| match h { Heard::Bumper(_) => kinds[0] += 1, Heard::Sling(_) => kinds[1] += 1, Heard::Drain => kinds[2] += 1, Heard::Extra => kinds[3] += 1, Heard::Jackpot => kinds[4] += 1, Heard::Go(_) => kinds[5] += 1, _ => {} }); n += 1; assert!(t.p.iter().chain(&t.v).all(|v| v.is_finite()) && t.p[1].abs() < 0.32 && t.p[0] < 1.10, "{:?} {:?}", t.p, t.ball); } assert!(t.over, "no end {:?} {:?} {:?}", t.p, t.v, t.ball); o.push((t.score, n / 60, kinds)); }
        o.sort(); println!("lowest {:?}, middle {:?}, best {:?}", o[0], o[15], o[29]); assert!(o[15].0 > 1500 && (25..400).contains(&o[15].1), "{:?}", o[15]); }
    #[test] fn a_weak_pull_comes_back() { let mut t = Table::new(5); for _ in 0..8 { t.step(1.0 / 60.0, [false; 2], true, 0.0, |_| {}); } let mut left = false; for _ in 0..400 { t.step(1.0 / 60.0, [false; 2], false, 0.0, |_| {}); left |= t.ball == Ball::Free; } assert!(!left && t.ball == Ball::Waits && t.left == 3, "{:?}", t.ball); }
    #[test] fn a_flip_sends_it_up() { let mut best = 0.0f32; for k in 0..40 { let mut t = Table::new(3); t.ball = Ball::Free; t.p = [0.30, 0.075 + 0.001 * k as f32]; t.v = [-0.3, 0.0]; let mut top = 0.0f32; for n in 0..200 { let f = t.p[0] < 0.225 && n < 100; t.step(1.0 / 60.0, [f, false], false, 0.0, |_| {}); if t.ball != Ball::Free { break } top = top.max(t.p[0]); } best = best.max(top); } println!("a flip sends it to {best:.2} m"); assert!(best > 0.75); }
    #[test] fn nobody_plays() { let mut t = Table::new(9); let mut n = 0; while !t.over && n < 60 * 600 { let p = t.ball == Ball::Waits && t.pull < 0.8; t.step(1.0 / 60.0, [false; 2], p, 0.0, |_| {}); n += 1; } assert!(t.over && n < 60 * 200, "{n}"); t.again(); assert!(!t.over && t.score == 0 && t.left == 3); }
}

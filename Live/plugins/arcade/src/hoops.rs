//! Basketball against the clock: three balls, a sloping floor that brings them back, a basket that starts to wander. Metres in the cabinet's frame: x across, d toward the board, z over
//! the floor. No game in here.
pub type P = [f32; 3];
pub const R: f32 = 0.109; pub const HOOP: P = [0.0, 0.624, 1.989]; const RING: f32 = 0.215; const TUBE: f32 = 0.009; const BOARD: f32 = 0.914; const SIDE: f32 = 0.53; pub const LAUNCH: P = [0.0, -1.024, 1.717]; pub const SWING: f32 = 0.198; pub const ROUND: f32 = 3.92;
/// Where the three balls lie.
pub const HOME: [f32; 3] = [-0.355, 0.0, 0.355]; pub const LIE: [f32; 2] = [-0.936, 0.922];
pub const TIME: f32 = 45.0; const G: f32 = 9.81; const STEP: f32 = 1.0 / 480.0; const TILT: f32 = 0.2618;
/// How fast a ball leaves the hands at 60 degrees for the strength 0..1, and the strength that is just right.
pub fn speed(p: f32) -> f32 { 2.84 + 3.42 * p } pub const RIGHT: f32 = 0.50;
fn floor(d: f32) -> f32 { 0.764 + (d + 1.0885) * TILT }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum On { /** at the front, in this place */ Home(usize), /** in his hands; how far it has come there */ Hand(f32), Air, /** the last bit of the way to its place */ Back(f32, usize) }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Ball { pub p: P, pub v: P, /** turning about the axis across the cabinet */ pub turn: f32, pub w: f32, pub on: On, through: bool, from: P, counted: bool, age: f32 }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Heard { Rim(f32), Board(f32), Net(u32), Floor(f32), Throw, Buzzer }
#[derive(Clone, Debug)] pub struct Cage { pub balls: [Ball; 3], pub basket: f32, pub score: u32, pub left: f32, pub made: u32, pub thrown: u32, pub playing: bool, clock: f32, spare: f32, /** strength while he holds, 0..1 */ pub power: Option<f32>, held: f32, wait: f32 }
impl Cage {
    pub fn new() -> Cage { Cage { balls: std::array::from_fn(|i| Ball { p: [HOME[i], LIE[0], LIE[1]], v: [0.0; 3], turn: 0.0, w: 0.0, on: On::Home(i), through: false, from: [0.0; 3], counted: false, age: 0.0 }), basket: 0.0, score: 0, left: TIME, made: 0, thrown: 0, playing: false, clock: 0.0, spare: 0.0, power: None, held: 0.0, wait: 0.0 } }
    pub fn start(&mut self) { self.score = 0; self.made = 0; self.thrown = 0; self.left = TIME; self.playing = true; self.clock = 0.0; self.power = None; self.wait = 0.2; }
    pub fn stop(&mut self) { self.playing = false; self.power = None; for b in &mut self.balls { if let On::Hand(_) = b.on { b.on = On::Air; b.v = [0.0, 0.3, 0.0]; b.counted = true; } } }
    /// The ball he has in his hands.
    pub fn hand(&self) -> Option<usize> { self.balls.iter().position(|b| matches!(b.on, On::Hand(k) if k >= 1.0)) }
    pub fn worth(&self) -> u32 { if self.left < 15.0 { 3 } else { 2 } }
    /// `aim`: how far beside the middle he throws, metres; `press`: he holds the button. `holds` says where the hands are.
    pub fn step(&mut self, dt: f32, aim: f32, press: bool, holds: P, mut hear: impl FnMut(Heard)) {
        let dt = dt.min(0.1);
        if self.playing { self.left -= dt; self.clock += dt; if self.left <= 0.0 { self.left = 0.0; self.playing = false; self.power = None; hear(Heard::Buzzer); } }
        let k = ((TIME - 25.0 - self.left) / 2.0 + 0.0).max(0.0); let wander = if self.playing && self.left < 25.0 { ((25.0 - self.left) / 2.0).min(1.0) } else { 0.0 }; let _ = k; let want = SWING * wander * ((25.0 - self.left) * std::f32::consts::TAU / ROUND).sin(); self.basket += (want - self.basket).clamp(-0.6 * dt, 0.6 * dt);
        // the next ball comes to his hands
        self.wait -= dt; if self.playing && self.wait <= 0.0 && !self.balls.iter().any(|b| matches!(b.on, On::Hand(_))) { if let Some(b) = self.balls.iter_mut().filter(|b| matches!(b.on, On::Home(_))).min_by(|a, b| a.p[0].abs().total_cmp(&b.p[0].abs())) { b.on = On::Hand(0.0); b.from = b.p; } }
        for b in &mut self.balls { if let On::Hand(k) = b.on { let k = (k + dt / 0.22).min(1.0); b.on = On::Hand(k); let s = k * k * (3.0 - 2.0 * k); b.p = std::array::from_fn(|i| b.from[i] + (holds[i] - b.from[i]) * s); b.v = [0.0; 3]; } }
        if !self.playing { for b in &mut self.balls { if let On::Hand(_) = b.on { b.on = On::Air; b.v = [0.0, 0.3, 0.0]; b.counted = true; } } }
        // his strength runs up and down while he holds
        match (self.hand(), press && self.playing) { (Some(_), true) => { self.held += dt; let t = (self.held / 0.62) % 2.0; self.power = Some(if t > 1.0 { 2.0 - t } else { t }); }
            (Some(i), false) => if let Some(p) = self.power.take() { let v = speed(steady(p)); let b = &mut self.balls[i]; let (s, c) = 60f32.to_radians().sin_cos(); let t = 0.735; b.p = [holds[0], LAUNCH[1], LAUNCH[2]]; b.v = [(aim - holds[0]) / t, v * c, v * s]; b.w = -7.5; b.on = On::Air; b.through = false; b.counted = false; b.age = 0.0; self.thrown += 1; self.held = 0.0; self.wait = 0.26; hear(Heard::Throw); },
            _ => { self.power = None; self.held = 0.0; } }
        self.spare = (self.spare + dt).min(0.1); while self.spare >= STEP { self.spare -= STEP; self.fly(&mut hear); }
    }
    fn fly(&mut self, hear: &mut impl FnMut(Heard)) {
        let t = STEP; let hoop = [self.basket, HOOP[1], HOOP[2]]; let worth = self.worth(); let mut made = 0; let taken: Vec<usize> = self.balls.iter().filter_map(|b| match b.on { On::Home(i) | On::Back(_, i) => Some(i), _ => None }).collect(); let mut taken = taken;
        for n in 0..3 { let b = &mut self.balls[n]; match b.on {
            On::Air => { b.age += t; let was = b.p; b.v[2] -= G * t; for i in 0..3 { b.p[i] += b.v[i] * t; } b.turn += b.w * t;
                // the ring
                let q = [b.p[0] - hoop[0], b.p[1] - hoop[1], b.p[2] - hoop[2]]; let r = q[0].hypot(q[1]); if r > 1e-4 { let c = [q[0] / r * RING, q[1] / r * RING, 0.0]; let d = [q[0] - c[0], q[1] - c[1], q[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); if l < R + TUBE && l > 1e-4 { let e = [d[0] / l, d[1] / l, d[2] / l]; let into = b.v[0] * e[0] + b.v[1] * e[1] + b.v[2] * e[2]; if into < 0.0 { for i in 0..3 { b.v[i] -= 1.52 * into * e[i]; } if into < -0.35 { hear(Heard::Rim((-into / 4.0).min(1.0))); } } for i in 0..3 { b.p[i] += e[i] * (R + TUBE - l); } } }
                // through it
                if was[2] >= hoop[2] && b.p[2] < hoop[2] && b.v[2] < 0.0 && (b.p[0] - hoop[0]).hypot(b.p[1] - hoop[1]) < 0.112 && !b.through { b.through = true; b.v = [b.v[0] * 0.25, b.v[1] * 0.25, b.v[2] * 0.55]; if self.left > 0.0 && !b.counted { made += 1; } b.counted = true; }
                // board, nets, floor
                if b.p[1] > BOARD { b.p[1] = BOARD; if b.v[1] > 0.0 { if b.v[1] > 0.3 { hear(Heard::Board((b.v[1] / 4.0).min(1.0))); } b.v[1] *= -0.80; } }
                if b.p[0].abs() > SIDE { b.p[0] = b.p[0].clamp(-SIDE, SIDE); if b.v[0] * b.p[0] > 0.0 { b.v[0] *= -0.35; } } if b.p[2] > 2.72 { b.p[2] = 2.72; b.v = [b.v[0] * 0.6, b.v[1] * 0.45, b.v[2].min(0.0) * 0.5]; }
                let z = floor(b.p[1]) + R * 1.0337; if b.p[2] < z { b.p[2] = z; let e = [0.0, -0.2533, 0.9674]; let into = b.v[1] * e[1] + b.v[2] * e[2]; if into < 0.0 { let k = if into < -0.7 { 1.52 } else { 1.0 }; b.v[1] -= k * into * e[1]; b.v[2] -= k * into * e[2]; if into < -0.5 { hear(Heard::Floor((-into / 4.0).min(1.0))); } } let s = (-0.35 * t).exp(); b.v[0] *= (-1.2 * t).exp(); b.v[1] *= s; b.w = b.v[1] / R; }
                if b.p[1] < LIE[0] - 0.02 && b.v[1] < 0.0 && b.p[2] < z + 0.03 || b.p[1] < -1.2 { b.p[1] = b.p[1].max(-1.2); let x = b.p[0]; if let Some(i) = (0..3).filter(|i| !taken.contains(i)).min_by(|&i, &j| (HOME[i] - x).abs().total_cmp(&(HOME[j] - x).abs())) { b.on = On::Back(0.0, i); b.from = b.p; taken.push(i); } else { b.v[1] = 0.2; } }
                if b.age > 9.0 { if let Some(i) = (0..3).find(|i| !taken.contains(i)) { b.on = On::Back(0.0, i); b.from = b.p; taken.push(i); } } }
            On::Back(k, i) => { let k = k + t / 0.16; let h = [HOME[i], LIE[0], LIE[1]]; if k >= 1.0 { b.p = h; b.on = On::Home(i); b.v = [0.0; 3]; b.w = 0.0; } else { b.p = std::array::from_fn(|q| b.from[q] + (h[q] - b.from[q]) * k); b.on = On::Back(k, i); } }
            _ => {} } }
        // two in the air touch each other
        for i in 0..3 { for j in i + 1..3 { let (a, b) = (self.balls[i], self.balls[j]); if a.on != On::Air || b.on != On::Air { continue } let d = [b.p[0] - a.p[0], b.p[1] - a.p[1], b.p[2] - a.p[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); if l > 2.0 * R || l < 1e-4 { continue } let e = [d[0] / l, d[1] / l, d[2] / l]; let into = (0..3).map(|k| (b.v[k] - a.v[k]) * e[k]).sum::<f32>(); let push = (2.0 * R - l) * 0.5; for k in 0..3 { self.balls[i].p[k] -= e[k] * push; self.balls[j].p[k] += e[k] * push; if into < 0.0 { self.balls[i].v[k] += 0.8 * into * e[k]; self.balls[j].v[k] -= 0.8 * into * e[k]; } } } }
        if made > 0 { self.made += made; self.score += made * worth; hear(Heard::Net(worth)); }
    }
}
/// Near the right strength the machine is kind.
pub fn steady(p: f32) -> f32 { let d = p - RIGHT; if d.abs() < 0.10 { RIGHT + d * 0.25 } else { RIGHT + d.signum() * (0.025 + (d.abs() - 0.10) * 1.0) } }
#[cfg(test)] mod tests { use super::*;
    fn shot(p: f32, aim: f32, basket: f32) -> (bool, Vec<Heard>) { let mut c = Cage::new(); c.start(); c.left = 40.0; let mut h = vec![]; for _ in 0..60 { c.step(1.0 / 60.0, 0.0, false, LAUNCH, |_| {}); } assert!(c.hand().is_some()); c.basket = basket; c.power = Some(p); let mut n = 0; c.step(1.0 / 60.0, aim, false, LAUNCH, |e| h.push(e)); while n < 240 { c.basket = basket; c.step(1.0 / 60.0, aim, false, LAUNCH, |e| h.push(e)); n += 1; } (c.made > 0, h) }
    #[test] fn a_good_shot_goes_in() { let mut o = String::new(); let mut n = 0; for i in 0..=50 { let p = i as f32 * 0.02; let g = shot(p, 0.0, 0.0).0; o.push(if g { '#' } else { '.' }); if (p - RIGHT).abs() < 0.085 { assert!(g, "{p}"); } n += g as i32; } println!("{o}"); assert!((9..30).contains(&n)); assert!(!shot(RIGHT, 0.24, 0.0).0 && shot(RIGHT, 0.15, 0.15).0); }
    #[test] fn a_round() { let mut c = Cage::new(); c.start(); let mut t = 0.0; let mut s = 7u32; let mut hold = 0.0; let mut nets = 0; while c.left > 0.0 { s = s.wrapping_mul(1664525).wrapping_add(1013904223); let press = if c.hand().is_some() { if hold == 0.0 { hold = 0.31 + ((s >> 20) as f32 / 4096.0 - 0.5) * 0.10; } true } else { hold = 0.0; false } && c.power.is_none_or(|p| p < hold / 0.62); let aim = c.basket + 0.10 * ((t * 1.6f32).cos()) * if c.left < 23.0 { 1.0 } else { 0.0 }; c.step(1.0 / 60.0, aim, press, LAUNCH, |e| if let Heard::Net(_) = e { nets += 1; }); t += 1.0 / 60.0; for b in &c.balls { assert!(b.p.iter().all(|v| v.is_finite()) && b.p[2] > 0.70 && b.p[2] < 2.8 && b.p[1] > -1.3 && b.p[1] < 0.95, "{b:?}"); } } println!("{} thrown, {} in, {} points", c.thrown, c.made, c.score); assert!(c.thrown > 22 && c.made > 8 && nets == c.made); for _ in 0..700 { c.step(1.0 / 60.0, 0.0, false, LAUNCH, |_| {}); } assert!(c.balls.iter().all(|b| matches!(b.on, On::Home(_))), "{:?}", c.balls); let mut p: Vec<usize> = c.balls.iter().map(|b| if let On::Home(i) = b.on { i } else { 9 }).collect(); p.sort(); assert_eq!(p, [0, 1, 2]); }
}

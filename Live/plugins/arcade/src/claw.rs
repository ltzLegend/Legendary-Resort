//! The prize crane: a bridge, a carriage, a head with three fingers, nine little L to catch. Metres in the cabinet's frame: x across, d away from the player, z over the floor. No game in here.
pub type P = [f32; 3];
pub const HOME: P = [0.16, -0.11, 1.571]; pub const X: [f32; 2] = [-0.376, 0.376]; pub const D: [f32; 2] = [-0.383, 0.342]; pub const LOW: f32 = 1.117; pub const REACH: f32 = 0.258; pub const CHUTE: [f32; 2] = [-0.247, -0.383];
pub const OPEN: f32 = -16.0; pub const SHUT: f32 = 4.0; pub const TIME: f32 = 18.0; const FAST: f32 = 0.34; pub const FLOOR: f32 = 0.859;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Step { /** nobody plays */ Rest, Move(f32), Lower, Grab(f32), Lift, Carry, Drop(f32), Won(f32), Lost(f32) }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum On { Pile, Held, Falls, /** in the drawer below */ Won }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Prize { pub p: P, pub turn: f32, pub on: On, v: f32 }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Heard { Motor(bool), Down, Close, Up, Slip, Win, Lose, Thud }
#[derive(Clone, Debug)] pub struct Crane { pub at: P, pub fingers: f32, pub step: Step, pub prizes: [Prize; 9], pub won: u32, seed: u32, /** where it lets go on the way, if its hold is poor */ slip: Option<f32>, moving: bool, /** how much of the way it has swung: x, d */ pub swing: [f32; 2], sv: [f32; 2], was: [f32; 2] }
fn toward(a: f32, b: f32, by: f32) -> f32 { a + (b - a).clamp(-by, by) }
impl Crane {
    pub fn new(seed: u32) -> Crane { let mut c = Crane { at: HOME, fingers: OPEN, step: Step::Rest, prizes: [Prize { p: [0.0; 3], turn: 0.0, on: On::Pile, v: 0.0 }; 9], won: 0, seed: seed | 1, slip: None, moving: false, swing: [0.0; 2], sv: [0.0; 2], was: [HOME[0], HOME[1]] }; c.fill(); c }
    fn chance(&mut self) -> f32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; (self.seed >> 8) as f32 / 16777216.0 }
    pub fn fill(&mut self) { for i in 0..9 { let (a, b, c) = (self.chance(), self.chance(), self.chance()); self.prizes[i] = Prize { p: [(i / 3) as f32 * 0.356 - 0.356 + (a - 0.5) * 0.05, (i % 3) as f32 * 0.2385 - 0.135 + (b - 0.5) * 0.03, FLOOR], turn: (c - 0.5) * 70.0, on: On::Pile, v: 0.0 }; } }
    pub fn start(&mut self) { if !self.prizes.iter().any(|p| p.on == On::Pile) { self.fill(); } self.step = Step::Move(0.0); self.slip = None; }
    pub fn stop(&mut self) { if matches!(self.step, Step::Move(_) | Step::Won(_) | Step::Lost(_)) { self.step = Step::Rest; } }
    pub fn busy(&self) -> bool { !matches!(self.step, Step::Rest | Step::Won(_) | Step::Lost(_)) }
    /// The one under the claw: which, how far beside its middle.
    pub fn under(&self) -> Option<(usize, f32)> { self.prizes.iter().enumerate().filter(|p| p.1.on == On::Pile).map(|(i, p)| (i, (p.p[0] - self.at[0]).hypot(p.p[1] - self.at[1]))).min_by(|a, b| a.1.total_cmp(&b.1)) }
    /// `stick`: across and away, -1 to 1; `down`: the button.
    pub fn step(&mut self, dt: f32, stick: [f32; 2], down: bool, mut hear: impl FnMut(Heard)) {
        let dt = dt.min(0.1); let moved = |s: &mut Crane, on: bool, hear: &mut dyn FnMut(Heard)| if s.moving != on { s.moving = on; hear(Heard::Motor(on)); };
        match self.step {
            Step::Rest => { self.at = [toward(self.at[0], HOME[0], 0.2 * dt), toward(self.at[1], HOME[1], 0.2 * dt), toward(self.at[2], HOME[2], 0.4 * dt)]; self.fingers = toward(self.fingers, OPEN, 60.0 * dt); moved(self, false, &mut hear); }
            Step::Move(t) => { let on = stick[0].abs() + stick[1].abs() > 0.05; self.at[0] = (self.at[0] + stick[0] * FAST * dt).clamp(X[0], X[1]); self.at[1] = (self.at[1] + stick[1] * FAST * dt).clamp(D[0], D[1]); moved(self, on, &mut hear); self.fingers = toward(self.fingers, OPEN, 80.0 * dt); let t = t + dt; self.step = if down || t > TIME { moved(self, false, &mut hear); hear(Heard::Down); Step::Lower } else { Step::Move(t) }; }
            Step::Lower => { self.at[2] = toward(self.at[2], LOW, dt * (HOME[2] - LOW) / 0.95); if self.at[2] <= LOW { hear(Heard::Close); self.step = Step::Grab(0.0); } }
            Step::Grab(t) => { let t = t + dt; self.fingers = OPEN + (SHUT - OPEN) * (t / 0.42).min(1.0); if t < 0.55 { self.step = Step::Grab(t); } else {
                self.slip = None; if let Some((i, d)) = self.under() { let c = self.chance(); let l = self.chance(); if d < 0.082 { self.prizes[i].on = On::Held; if d > 0.036 && c < (d - 0.036) / 0.046 * 0.9 { self.slip = Some(0.15 + 0.75 * l); } } } hear(Heard::Up); self.step = Step::Lift; } }
            Step::Lift => { self.at[2] = toward(self.at[2], HOME[2], dt * (HOME[2] - LOW) / 1.05); let k = (self.at[2] - LOW) / (HOME[2] - LOW) * 0.4; self.maybe(k, &mut hear); if self.at[2] >= HOME[2] { self.was = [self.at[0], self.at[1]]; hear(Heard::Motor(true)); self.moving = true; self.step = Step::Carry; } }
            Step::Carry => { let whole = (self.was[0] - CHUTE[0]).hypot(self.was[1] - CHUTE[1]).max(0.05); let left = (self.at[0] - CHUTE[0]).hypot(self.at[1] - CHUTE[1]); let by = 0.42 * dt; if left <= by { self.at[0] = CHUTE[0]; self.at[1] = CHUTE[1]; moved(self, false, &mut hear); self.step = Step::Drop(0.0); } else { for a in 0..2 { self.at[a] += (CHUTE[a] - self.at[a]) / left * by; } self.maybe(0.4 + 0.6 * (1.0 - left / whole), &mut hear); } }
            Step::Drop(t) => { let t = t + dt; self.fingers = toward(self.fingers, OPEN, 90.0 * dt); if t > 0.12 { if let Some(p) = self.prizes.iter_mut().find(|p| p.on == On::Held) { p.on = On::Falls; p.v = 0.0; } } let gone = self.prizes.iter().any(|p| p.on == On::Falls); self.step = Step::Drop(t); if t > 0.75 && !gone { if self.moving { self.moving = false; } if self.prizes.iter().any(|p| p.on == On::Won && p.v < 0.0) { for p in &mut self.prizes { if p.on == On::Won { p.v = 1.0; } } self.won += 1; hear(Heard::Win); self.step = Step::Won(0.0); } else { hear(Heard::Lose); self.step = Step::Lost(0.0); } } }
            Step::Won(t) => { self.step = Step::Won(t + dt); self.home(dt); } Step::Lost(t) => { self.step = Step::Lost(t + dt); self.home(dt); } }
        // it swings a little when the bridge starts and stops
        let g = [if matches!(self.step, Step::Move(_)) { stick[0] * 5.0 } else { 0.0 }, if matches!(self.step, Step::Move(_)) { stick[1] * 5.0 } else { 0.0 }]; for a in 0..2 { self.sv[a] += (-self.swing[a] * 42.0 - self.sv[a] * 2.6 - g[a] * 9.0) * dt; self.swing[a] = (self.swing[a] + self.sv[a] * dt).clamp(-7.0, 7.0); }
        let at = self.at; for p in &mut self.prizes { match p.on {
            On::Held => { p.p = [at[0], at[1], at[2] - REACH]; }
            On::Falls => { p.v += 9.81 * dt; p.p[2] -= p.v * dt; let chute = (p.p[0] - CHUTE[0]).abs() < 0.09 && (p.p[1] - CHUTE[1]).abs() < 0.09; if chute { if p.p[2] < 0.33 { p.p = [CHUTE[0], CHUTE[1], 0.33]; p.on = On::Won; p.v = -1.0; hear(Heard::Thud); } } else if p.p[2] <= FLOOR { p.p[2] = FLOOR; p.on = On::Pile; p.v = 0.0; hear(Heard::Thud); } } _ => {} } }
        // what has been won is taken out before the next one falls there
        if matches!(self.step, Step::Move(_)) { for p in &mut self.prizes { if p.on == On::Won { p.p[2] = -5.0; } } }
    }
    fn home(&mut self, dt: f32) { self.at[0] = toward(self.at[0], HOME[0], 0.3 * dt); self.at[1] = toward(self.at[1], HOME[1], 0.3 * dt); }
    fn maybe(&mut self, k: f32, hear: &mut dyn FnMut(Heard)) { if self.slip.is_some_and(|s| k >= s) { self.slip = None; if let Some(p) = self.prizes.iter_mut().find(|p| p.on == On::Held) { p.on = On::Falls; p.v = 0.0; hear(Heard::Slip); } } }
    /// Where the three fingers hang: (offset from the head, how far they are turned about the upright).
    pub fn finger(i: usize) -> (P, f32) { let a = (i as f32 * 120.0).to_radians(); ([0.047 * a.cos(), 0.047 * a.sin(), -0.024], i as f32 * 120.0) }
}
#[cfg(test)] mod tests { use super::*;
    fn play(c: &mut Crane, off: f32) -> bool { c.start(); let w = c.won; let (i, _) = c.prizes.iter().enumerate().filter(|p| p.1.on == On::Pile).map(|(i, _)| (i, 0)).next().unwrap(); let to = [c.prizes[i].p[0] + off, c.prizes[i].p[1]]; let mut n = 0; while !matches!(c.step, Step::Won(_) | Step::Lost(_)) { let s = [((to[0] - c.at[0]) * 20.0).clamp(-1.0, 1.0), ((to[1] - c.at[1]) * 20.0).clamp(-1.0, 1.0)]; let there = (to[0] - c.at[0]).hypot(to[1] - c.at[1]) < 0.004; c.step(1.0 / 60.0, s, there, |_| {}); n += 1; assert!(n < 60 * 40, "{:?}", c.step); assert!(c.at[0] >= X[0] - 1e-3 && c.at[0] <= X[1] + 1e-3 && c.at[2] >= LOW - 1e-3); } c.won > w }
    #[test] fn a_good_aim_wins() { let mut won = 0; for s in 0..60u32 { let mut c = Crane::new(s * 7 + 1); won += play(&mut c, 0.0) as i32; } assert_eq!(won, 60); let mut won = 0; for s in 0..200u32 { let mut c = Crane::new(s * 7 + 1); won += play(&mut c, 0.06) as i32; } println!("6 cm beside: {won} of 200"); assert!((50..150).contains(&won)); let mut c = Crane::new(4); assert!(!play(&mut c, 0.12)); }
    #[test] fn all_nine_and_again() { let mut c = Crane::new(3); for _ in 0..12 { play(&mut c, 0.0); } assert_eq!(c.won, 12); }
    #[test] fn time_runs_out() { let mut c = Crane::new(3); c.start(); let mut n = 0; while matches!(c.step, Step::Move(_)) { c.step(1.0 / 60.0, [0.0; 2], false, |_| {}); n += 1; } assert!((n as f32 / 60.0 - TIME).abs() < 0.1); }
}

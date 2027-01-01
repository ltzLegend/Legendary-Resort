//! How the revolving door turns: slowly by itself, never through the one who walks in it, and with him when he walks against the wing before him.
use std::f32::consts::FRAC_PI_2 as Q;
pub const AT: [f32; 3] = [-124.3269, 3096.3845, 7.08]; /// A model of the pack's own (models/fix144/rotor144.py). The first one was a piece of the old map, which the game knows only while that part of the map is in memory: most evenings the door had no wings.
pub const KEY: u64 = 0x04D7F717A9A86552; pub const REACH: f32 = 1.80; pub const BODY: f32 = 0.31; pub const SPEED: f32 = 0.50; pub const PUSH: f32 = 4.2;
/// How much of the round a body needs on each side of its middle, this far from the axis.
pub fn room(r: f32) -> f32 { (BODY / r.max(0.40)).min(0.95).asin().min(Q * 0.49) }
/// The door's next angle. `him`: where he is round the axis (angle, distance).
pub fn turn(a: f32, dt: f32, him: Option<(f32, f32)>) -> f32 {
    let dt = dt.clamp(0.0, 0.1); let mut step = SPEED * dt;
    if let Some((phi, r)) = him { if r < REACH + BODY * 0.7 {
        let m = room(r); let behind = (phi - a).rem_euclid(Q); let (back, front) = (behind - m, m - (Q - behind));
        step = step.min(back).max(front).clamp(-PUSH * dt, PUSH * dt);
    } }
    (a + step).rem_euclid(std::f32::consts::TAU)
}
/// How near the nearest wing's middle is to him, in metres along the round.
pub fn gap(a: f32, phi: f32, r: f32) -> f32 { let b = (phi - a).rem_euclid(Q); b.min(Q - b).sin() * r }

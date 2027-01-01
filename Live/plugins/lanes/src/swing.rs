//! The throw: four steps up to the foul line, the ball out, down, back, through, and the hand after it. Worked out joint by joint from a still pose of the figure, so that nothing has to
//! be read back while it moves. Metres and degrees; the figure's own frame: x to its right, y ahead toward the pins, z up from the floor, 0 where it stands. No game in here.
use crate::pins::{add, cross, dot, len, mul, sub, P};
/// The three axes of a joint, as columns.
pub type M = [P; 3];
pub const ONE: M = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub fn by(m: &M, v: P) -> P { [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2], m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2], m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]] }
pub fn seen(m: &M, v: P) -> P { [dot(m[0], v), dot(m[1], v), dot(m[2], v)] }
pub fn both(a: &M, b: &M) -> M { [by(a, b[0]), by(a, b[1]), by(a, b[2])] }
pub fn within(a: &M, b: &M) -> M { [seen(a, b[0]), seen(a, b[1]), seen(a, b[2])] }
pub fn norm(a: P) -> P { mul(a, 1.0 / len(a).max(1e-6)) }
pub fn about(axis: usize, deg: f32) -> M { let (s, c) = deg.to_radians().sin_cos(); match axis { 0 => [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]], 1 => [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]], _ => [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]] } }
/// The game's three angles for a turn on top of an animation: about X, then the turned Y, then the turned Z.
pub fn angles(m: &M) -> P { let y = m[2][0].clamp(-1.0, 1.0).asin(); [(-m[2][1]).atan2(m[2][2]).to_degrees(), y.to_degrees(), (-m[1][0]).atan2(m[0][0]).to_degrees()] }
/// The shortest turn that brings direction `a` onto `b`.
pub fn onto(a: P, b: P) -> M { let (a, b) = (norm(a), norm(b)); let v = cross(a, b); let c = dot(a, b); if c < -0.9999 { let e = if a[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }; let k = norm(cross(a, e)); return std::array::from_fn(|i| { let q = ONE[i]; sub(mul(k, 2.0 * dot(k, q)), q) }) } let k = 1.0 / (1.0 + c); std::array::from_fn(|i| { let q = ONE[i]; add(add(mul(q, c), cross(v, q)), mul(v, k * dot(v, q))) }) }
/// The joints that are turned. A limb's children follow it; the head looks where it is told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum J { Hips, S0, S1, S2, S3, Neck, Head, RCol, RArm, RFore, RHand, LCol, LArm, LFore, LHand, RThigh, RCalf, RFoot, LThigh, LCalf, LFoot }
use J::*;
pub const JOINTS: [J; 21] = [Hips, S0, S1, S2, S3, Neck, Head, RCol, RArm, RFore, RHand, LCol, LArm, LFore, LHand, RThigh, RCalf, RFoot, LThigh, LCalf, LFoot];
pub const CALLED: [&str; 21] = ["SKEL_Pelvis", "SKEL_Spine0", "SKEL_Spine1", "SKEL_Spine2", "SKEL_Spine3", "SKEL_Neck1", "SKEL_Head", "SKEL_R_Clavicle", "SKEL_R_UpperArm", "SKEL_R_Forearm", "SKEL_R_Hand", "SKEL_L_Clavicle", "SKEL_L_UpperArm", "SKEL_L_Forearm", "SKEL_L_Hand", "SKEL_R_Thigh", "SKEL_R_Calf", "SKEL_R_Foot", "SKEL_L_Thigh", "SKEL_L_Calf", "SKEL_L_Foot"];
/// Whose child each one is here (the pelvis carries the legs, the spine hangs beside it on the root).
pub const OF: [usize; 21] = [99, 99, 1, 2, 3, 4, 5, 4, 7, 8, 9, 4, 11, 12, 13, 0, 15, 16, 0, 18, 19];
/// The still pose: every joint's place and axes in the figure's own frame.
#[derive(Clone, Debug, PartialEq)] pub struct Rest { pub at: [P; 21], pub ax: [M; 21] }
/// What the body does at one moment, worked out before any joint is turned.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Pose { /** where the hips are, seen from their rest */ pub hips: P, /** the back: forward, to its right, turned to its left */ pub lean: f32, pub side: f32, pub twist: f32, /** the right arm with the ball at its end: degrees from hanging straight down, + ahead; how far the ball's middle is from the shoulder; how far it leans out to the side */ pub arm: f32, pub reach: f32, pub out: f32, /** 1: the palm is under the ball, 0: behind it */ pub under: f32, /** 1: the hand turns in, as in a handshake */ pub shake: f32, /** left hand: on the ball's other side, or out for balance */ pub left: P, pub left_hold: f32, /** the feet: ankle, how far the toes point down, turned outward */ pub feet: [(P, f32, f32); 2] }
fn smooth(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn mixp(a: P, b: P, k: f32) -> P { [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)] }
/// Through keys (time, value) without a corner.
fn along(k: &[(f32, f32)], t: f32) -> f32 {
    if t <= k[0].0 { return k[0].1 } let n = k.len(); if t >= k[n - 1].0 { return k[n - 1].1 } let i = (0..n - 1).find(|&i| t < k[i + 1].0).unwrap_or(n - 2); let (a, b) = (k[i], k[i + 1]); let h = b.0 - a.0; let s = (b.1 - a.1) / h;
    let slope = |j: usize| -> f32 { if j == 0 || j == n - 1 { return 0.0 } let l = (k[j].1 - k[j - 1].1) / (k[j].0 - k[j - 1].0); let r = (k[j + 1].1 - k[j].1) / (k[j + 1].0 - k[j].0); if l * r <= 0.0 { 0.0 } else { 2.0 * l * r / (l + r) } };
    let (ma, mb) = (slope(i), slope(i + 1)); let x = (t - a.0) / h; let _ = s; let (x2, x3) = (x * x, x * x * x); (2.0 * x3 - 3.0 * x2 + 1.0) * a.1 + (x3 - 2.0 * x2 + x) * h * ma + (-2.0 * x3 + 3.0 * x2) * b.1 + (x3 - x2) * h * mb
}
/// The ball leaves the hand here; how long the whole takes. The way from where he stands to where the hand lets go.
pub const RELEASE: f32 = 1.72; pub const DONE: f32 = 3.25; pub const RUN: f32 = 3.64;
/// Steps: when a foot leaves the floor, when it is down again, and how far it is then (0: right, 1: left). The last one slides.
const STEPS: [(usize, f32, f32, f32); 4] = [(0, 0.02, 0.42, 0.62), (1, 0.42, 0.82, 1.36), (0, 0.82, 1.20, 2.16), (1, 1.20, 1.66, 3.42)];
const HALF: f32 = 0.105; const ANKLE: f32 = 0.085;
/// The way of the hips (ahead, height): even steps, then deep into the slide, and up again.
fn body(t: f32) -> (f32, f32) { (along(&[(0.0, 0.0), (0.42, 0.40), (0.82, 1.08), (1.20, 1.90), (1.50, 2.68), (1.72, 3.03), (2.05, 3.14), (3.25, 3.22)], t), along(&[(0.0, -0.035), (0.42, -0.055), (0.82, -0.07), (1.20, -0.13), (1.50, -0.29), (1.72, -0.405), (2.05, -0.37), (2.6, -0.13), (3.25, -0.02)], t)) }
/// The whole pose at `t` seconds. `size`: how tall the figure is against 1.80 m.
pub fn pose(t: f32, size: f32) -> Pose {
    let (y, z) = body(t); let k = |k: &[(f32, f32)]| along(k, t);
    let lean = k(&[(0.0, 8.0), (0.42, 13.0), (0.82, 20.0), (1.20, 33.0), (1.50, 51.0), (1.72, 63.0), (2.0, 53.0), (2.5, 23.0), (3.25, 4.0)]); let side = k(&[(0.0, 0.0), (0.82, 4.0), (1.35, 11.0), (1.72, 15.0), (2.2, 9.0), (3.25, 0.0)]); let twist = k(&[(0.0, 0.0), (0.82, -7.0), (1.20, -15.0), (1.55, -6.0), (1.80, 6.0), (2.3, 4.0), (3.25, 0.0)]);
    // the ball: before the chest, out, down past the knee, up behind, down through the lowest point and off over the line; then the empty hand goes on up
    let arm = k(&[(0.0, 47.0), (0.36, 56.0), (0.62, 24.0), (0.84, -8.0), (1.02, -44.0), (1.22, -74.0), (1.38, -60.0), (1.55, -24.0), (1.72, 29.0), (1.88, 92.0), (2.06, 138.0), (2.35, 120.0), (2.75, 48.0), (3.25, 6.0)]);
    let reach = k(&[(0.0, 0.45), (0.36, 0.655), (0.62, 0.70), (1.22, 0.70), (1.72, 0.70), (1.95, 0.66), (2.15, 0.56), (2.6, 0.55), (3.25, 0.66)]); let out = k(&[(0.0, -0.16), (0.36, -0.06), (0.84, 0.13), (1.22, 0.09), (1.55, 0.05), (1.72, -0.08), (2.05, -0.16), (2.7, 0.02), (3.25, 0.06)]);
    let near = smooth((0.52 - t) / 0.22); let left = [k(&[(0.0, -0.20), (0.5, -0.26), (0.9, -0.55), (1.30, -0.68), (1.72, -0.70), (2.2, -0.55), (3.25, -0.27)]) * size, y + k(&[(0.0, 0.30), (0.5, 0.34), (0.9, 0.16), (1.30, 0.06), (1.72, 0.02), (2.2, 0.05), (3.25, 0.05)]) * size, k(&[(0.0, 1.10), (0.5, 1.02), (0.9, 1.04), (1.30, 1.02), (1.72, 0.92), (2.2, 0.96), (3.25, 0.84)]) * size];
    // the feet
    let mut feet = [([HALF, 0.0, ANKLE], 0.0, 6.0), ([-HALF, 0.0, ANKLE], 0.0, 6.0)]; let mut from = [0.0f32; 2];
    for (n, &(who, off, down, to)) in STEPS.iter().enumerate() { let s = if who == 0 { 1.0 } else { -1.0 }; let k = ((t - off) / (down - off)).clamp(0.0, 1.0); if t < off { break } let last = n == 3; let q = if last { 1.0 - (1.0 - k).powf(1.7) } else { smooth(k) }; let lift = if last { 0.035 * (k * std::f32::consts::PI).sin().max(0.0) * (1.0 - k) } else { 0.085 * (k * std::f32::consts::PI).sin() };
        // the foot swings through narrow, the sliding one comes in before the middle
        feet[who] = ([s * (HALF - if last { 0.045 * q } else { 0.02 * (k * 3.14159).sin() }), mix(from[who], to, q), ANKLE + lift], if last { 4.0 * (1.0 - k) } else { 16.0 * (1.0 - k) * (k * 3.14159).sin() + 14.0 * smooth(k * 3.0) * (1.0 - smooth(k * 1.6)) }, 6.0); from[who] = if k >= 1.0 { to } else { from[who] }; }
    // the right leg goes out behind him, across to the left, on the ball of the foot; then it comes up beside the other
    let back = along(&[(1.24, 0.0), (1.72, 1.0), (2.05, 1.0), (2.75, 0.0)], t); let came = along(&[(2.05, 0.0), (2.75, 1.0)], t); if t > 1.24 { let p0 = [HALF, 2.16, ANKLE]; let p1 = [-0.26, 2.40, ANKLE + 0.075]; let home = [HALF, 3.36, ANKLE]; let a = mixp(p0, p1, back.max(if t > 2.05 { 1.0 } else { 0.0 }).min(1.0)); let mut p = mixp(a, home, came); p[2] += 0.10 * (came * 3.14159).sin(); feet[0] = (p, 52.0 * back, 6.0 + 16.0 * back); }
    for f in feet.iter_mut() { f.0 = [f.0[0] * size, f.0[1], f.0[2] * size]; }
    Pose { hips: [along(&[(0.0, 0.0), (0.42, 0.02), (0.82, -0.02), (1.20, 0.02), (1.60, -0.05), (2.2, -0.05), (3.25, 0.0)], t), y, z * size], lean, side, twist, arm, reach, out, under: smooth((0.60 - t) / 0.35), shake: smooth((t - 1.76) / 0.35), left, left_hold: near, feet }
}
/// Two bones to a place: the turned directions of the upper and the lower one, bent toward `pole`.
fn two(root: P, a: f32, b: f32, to: P, pole: P) -> (P, P) { let d = sub(to, root); let l = len(d).clamp(0.12, (a + b) * 0.9985); let e = norm(d); let q = norm(sub(pole, mul(e, dot(pole, e)))); let c = ((a * a + l * l - b * b) / (2.0 * a * l)).clamp(-1.0, 1.0); let s = (1.0 - c * c).sqrt(); let knee = add(mul(e, c * a), mul(q, s * a)); (norm(knee), norm(sub(mul(e, l), knee))) }
/// The turns on top of the still pose for every joint, how far the whole figure is moved, and where the middle of the ball is.
pub fn turns(r: &Rest, p: &Pose) -> ([P; 21], P, P) {
    let mut ax = r.ax; let mut at = r.at; let mut own = [ONE; 21]; let ix = |j: J| j as usize; let moved = p.hips; let mut ball = [0.0; 3];
    // every joint's axes if only its parent had turned
    let set = |i: usize, want: M, ax: &mut [M; 21], at: &mut [P; 21], own: &mut [M; 21]| { let o = OF[i]; let (free, place) = if o == 99 { (r.ax[i], add(r.at[i], moved)) } else { (both(&ax[o], &within(&r.ax[o], &r.ax[i])), add(at[o], by(&ax[o], seen(&r.ax[o], sub(r.at[i], r.at[o]))))) }; at[i] = place; own[i] = within(&free, &want); ax[i] = want; };
    // the hips lean a third with the back
    let turn = |share: f32| both(&both(&about(2, p.twist * share), &about(0, -p.lean * share)), &about(1, p.side * share));
    set(0, both(&turn(0.36), &r.ax[0]), &mut ax, &mut at, &mut own);
    for (n, k) in [(1, 0.45), (2, 0.62), (3, 0.82), (4, 1.0)] { set(n, both(&turn(k), &r.ax[n]), &mut ax, &mut at, &mut own); if n == 1 { /* the first joint of the back stands on the hips */ let on = add(at[0], by(&ax[0], seen(&r.ax[0], sub(r.at[1], r.at[0])))); at[1] = on; } }
    // eyes on the pins, whatever the back does
    let up = both(&about(2, p.twist * 0.25), &about(0, -p.lean * 0.22)); set(5, both(&both(&about(2, p.twist * 0.6), &about(0, -p.lean * 0.62)), &r.ax[5]), &mut ax, &mut at, &mut own); set(6, both(&up, &r.ax[6]), &mut ax, &mut at, &mut own);
    for (col, arm, fore, hand, right) in [(RCol, RArm, RFore, RHand, true), (LCol, LArm, LFore, LHand, false)] {
        let (c, a, f, h) = (ix(col), ix(arm), ix(fore), ix(hand)); let s = if right { 1.0 } else { -1.0 };
        // the shoulder goes a little with the hand
        let (sn, cs) = p.arm.to_radians().sin_cos(); let way = norm([p.out, sn, -cs]); let free = both(&ax[4], &within(&r.ax[4], &r.ax[c])); set(c, free, &mut ax, &mut at, &mut own); let root0 = add(at[c], by(&ax[c], seen(&r.ax[c], sub(r.at[a], r.at[c])))); let other = add(ball, [-0.118, 0.02, -0.03]); let aim = mixp(p.left, other, p.left_hold); let d = if right { way } else { norm(sub(aim, root0)) }; let give = both(&both(&about(2, s * 9.0 * d[1]), &about(1, -s * 5.0 * d[2].max(0.0))), &free); set(c, give, &mut ax, &mut at, &mut own);
        let root = add(at[c], by(&ax[c], seen(&r.ax[c], sub(r.at[a], r.at[c])))); let (la, lf) = (len(sub(r.at[f], r.at[a])), len(sub(r.at[h], r.at[f])));
        // the ball lies before the palm and a hand's length further out than the wrist
        let flat = norm(mixp(mixp([0.0, cs, sn], [0.0, 0.15, 0.98], p.under), [-0.85, cs * 0.3, sn * 0.3 + 0.1], p.shake)); if right { ball = add(root, mul(way, p.reach * (la + lf) / 0.53)); }
        let hold = if right { 1.0 } else { p.left_hold }; let palm = if right { flat } else { norm([0.95, 0.05, 0.25]) }; let wrist = if right { sub(ball, add(mul(palm, crate::pins::BALL * 0.80 * (1.0 - p.shake)), mul(way, 0.075))) } else { mixp(p.left, sub(other, [0.03, 0.06, 0.03]), hold) };
        let (u, w) = two(root, la, lf, wrist, [s * 0.35, -0.85, -0.35]);
        let was = |i: usize, j: usize, ax: &[M; 21]| { let o = OF[i]; let free = both(&ax[o], &within(&r.ax[o], &r.ax[i])); let along = by(&free, seen(&r.ax[i], sub(r.at[j], r.at[i]))); (free, along) };
        let (fr, al) = was(a, f, &ax); set(a, both(&onto(al, u), &fr), &mut ax, &mut at, &mut own); let (fr, al) = was(f, h, &ax); set(f, both(&onto(al, w), &fr), &mut ax, &mut at, &mut own);
        // the hand: its flat side toward the ball. In the still pose the palms look at the thighs
        let (fr, _) = was(h, h, &ax); let inward = by(&both(&fr, &within(&r.ax[h], &ONE)), [-s, 0.0, 0.0]); let k = if right { hold } else { hold * 0.9 }; let to = norm(mixp(inward, if right { palm } else { palm }, k)); let mut want = both(&onto(inward, to), &fr);
        // no wrist bends further than this
        let back = within(&fr, &want); let q = ((back[0][0] + back[1][1] + back[2][2] - 1.0) * 0.5).clamp(-1.0, 1.0).acos().to_degrees(); if q > 62.0 { let k = 62.0 / q; let to = norm(mixp(inward, to, k)); want = both(&onto(inward, to), &fr); } set(h, want, &mut ax, &mut at, &mut own);
    }
    for (th, ca, fo, n) in [(RThigh, RCalf, RFoot, 0usize), (LThigh, LCalf, LFoot, 1)] {
        let (t, c, f) = (ix(th), ix(ca), ix(fo)); let root = add(at[0], by(&ax[0], seen(&r.ax[0], sub(r.at[t], r.at[0])))); let (la, lc) = (len(sub(r.at[c], r.at[t])), len(sub(r.at[f], r.at[c]))); let (ankle, toe, outw) = p.feet[n]; let (u, w) = two(root, la, lc, ankle, [if n == 0 { 0.10 } else { -0.10 }, 1.0, 0.05]);
        let was = |i: usize, j: usize, ax: &[M; 21]| { let o = OF[i]; let free = both(&ax[o], &within(&r.ax[o], &r.ax[i])); let along = by(&free, seen(&r.ax[i], sub(r.at[j], r.at[i]))); (free, along) };
        let (fr, al) = was(t, c, &ax); set(t, both(&onto(al, u), &fr), &mut ax, &mut at, &mut own); let (fr, al) = was(c, f, &ax); set(c, both(&onto(al, w), &fr), &mut ax, &mut at, &mut own);
        // the sole as in the still pose, the toes down by so much
        let s = if n == 0 { -1.0 } else { 1.0 }; set(f, both(&both(&about(2, s * (outw - 6.0)), &about(0, -toe)), &r.ax[f]), &mut ax, &mut at, &mut own);
    }
    (std::array::from_fn(|i| angles(&own[i])), moved, ball)
}
/// Every joint's place for a set of turns, the way the game puts them on: for the tests and the drawing.
pub fn built(r: &Rest, t: &[P; 21], moved: P) -> ([P; 21], [M; 21]) { let mut ax = r.ax; let mut at = r.at; for i in 0..21 { let o = OF[i]; let turn = both(&both(&about(0, t[i][0]), &about(1, t[i][1])), &about(2, t[i][2])); let (free, place) = if o == 99 { (r.ax[i], add(r.at[i], moved)) } else { (both(&ax[o], &within(&r.ax[o], &r.ax[i])), add(at[o], by(&ax[o], seen(&r.ax[o], sub(r.at[i], r.at[o]))))) }; at[i] = place; ax[i] = both(&free, &turn); } (at, ax) }
#[cfg(test)] pub mod tests { use super::*;
    /// A man of 1.80 m with his arms down, every joint along its bone.
    pub fn man() -> Rest { let at: [P; 21] = [[0.0, 0.0, 0.96], [0.0, 0.0, 1.00], [0.0, -0.01, 1.09], [0.0, -0.015, 1.19], [0.0, -0.01, 1.31], [0.0, -0.01, 1.51], [0.0, 0.01, 1.60], [0.03, 0.0, 1.46], [0.185, -0.02, 1.445], [0.215, -0.03, 1.17], [0.225, 0.02, 0.92], [-0.03, 0.0, 1.46], [-0.185, -0.02, 1.445], [-0.215, -0.03, 1.17], [-0.225, 0.02, 0.92], [0.095, 0.0, 0.93], [0.10, 0.01, 0.50], [0.105, 0.0, 0.085], [-0.095, 0.0, 0.93], [-0.10, 0.01, 0.50], [-0.105, 0.0, 0.085]]; let next = [1usize, 2, 3, 4, 5, 6, 6, 8, 9, 10, 10, 12, 13, 14, 14, 16, 17, 17, 19, 20, 20];
        let ax = std::array::from_fn(|i| { let d = if next[i] == i { [0.0, 0.0, if i == 6 { 1.0 } else { -1.0 }] } else { norm(sub(at[next[i]], at[i])) }; let y = norm(cross([1.0, 0.1, 0.0], d)); [d, y, cross(d, y)] }); Rest { at, ax } }
    #[test] fn turns_are_what_they_say() { let r = man(); for k in 0..66 { let p = pose(k as f32 * 0.05, 1.0); let (t, m, ball) = turns(&r, &p); let (at, _) = built(&r, &t, m); assert!(t.iter().flatten().all(|x| x.is_finite()));
        // the feet are where they were told, as far as the legs reach; the ball is at the palm
        for (n, f) in [(0, RFoot as usize), (1, LFoot as usize)] { let d = len(sub(at[f], p.feet[n].0)); assert!(d < 0.10, "{k}: foot {n} off by {d}"); } let d = len(sub(at[RHand as usize], ball)); assert!(d < 0.22, "{k}: hand {d} from the ball"); } }
    #[test] fn it_leaves_where_the_roll_begins() { let r = man(); let b = |t: f32| turns(&r, &pose(t, 1.0)).2; let p = b(RELEASE); assert!((p[1] - RUN - 0.06).abs() < 0.06 && (0.17..0.29).contains(&p[2]), "{p:?}"); let v = (b(RELEASE + 0.01)[1] - b(RELEASE - 0.01)[1]) / 0.02; assert!(v > 4.0, "{v}"); }
    #[test] fn nothing_jumps() { let r = man(); let mut last: Option<[P; 21]> = None; for k in 0..330 { let p = pose(k as f32 * 0.01, 1.0); let (t, m, _) = turns(&r, &p); let (at, _) = built(&r, &t, m); if let Some(l) = last { for i in 0..21 { let v = len(sub(at[i], l[i])) / 0.01; assert!(v < 13.0, "{k} joint {i}: {v} m/s"); } } last = Some(at); } }
    #[test] fn a_figure_drawn() { let r = man(); let mut o = String::from("["); for k in 0..100 { let t = k as f32 * DONE / 99.0; let p = pose(t, 1.0); let (a, m, ball) = turns(&r, &p); let (at, _) = built(&r, &a, m); o += &format!("{}[{t:.3},{:?},{:?}]", if k > 0 { "," } else { "" }, at.iter().collect::<Vec<_>>(), ball); } o.push(']'); let _ = std::fs::write(std::env::temp_dir().join(format!("legendary-swing-{}.json", std::process::id())), o); }
}

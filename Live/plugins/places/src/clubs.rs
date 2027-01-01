//! The game's own golf clubs in a golfer's hands (29 Dec 2026). The game's golf clips move his body; where the club lies in which hand at every moment of them was read in the game
//! itself, joint by joint, with each clip held still at many moments (clubs_data.in). A club is tied to a joint by the game, so it follows his hands in the same picture. No game in here.
use crate::plan::*;
include!("clubs_data.in");
/// A turn as a quaternion (x, y, z, w); a frame as three rows, its axes being the columns.
pub type Quat = [f32; 4]; pub type Frame = [V; 3];
/// His skeleton is larger than its own numbers by this much: what is tied to a joint is shifted in the joint's measure, not in metres.
pub const SKEL: f32 = 1.027;
pub fn frame_of(q: Quat) -> Frame { let n = q.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-9); let [x, y, z, w] = q.map(|v| v / n); [[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)], [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)], [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)]] }
/// Between two turns that lie near each other.
pub fn between(a: Quat, b: Quat, k: f32) -> Quat { let d: f32 = (0..4).map(|i| a[i] * b[i]).sum(); let s = if d < 0.0 { -1.0 } else { 1.0 }; let mut q: Quat = std::array::from_fn(|i| a[i] + (s * b[i] - a[i]) * k); let n = q.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-9); for v in &mut q { *v /= n; } q }
pub fn times(a: &Frame, b: &Frame) -> Frame { std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j])) }
pub fn turned_over(a: &Frame) -> Frame { std::array::from_fn(|i| std::array::from_fn(|j| a[j][i])) }
pub fn along(a: &Frame, v: V) -> V { std::array::from_fn(|i| a[i][0] * v[0] + a[i][1] * v[1] + a[i][2] * v[2]) }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: V) -> V { let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-9); [a[0] / n, a[1] / n, a[2] / n] }
/// A turn about an axis of length one.
pub fn about(k: V, angle: f32) -> Frame { let (s, c) = angle.sin_cos(); let t = 1.0 - c; [[c + k[0] * k[0] * t, k[0] * k[1] * t - k[2] * s, k[0] * k[2] * t + k[1] * s], [k[1] * k[0] * t + k[2] * s, c + k[1] * k[1] * t, k[1] * k[2] * t - k[0] * s], [k[2] * k[0] * t - k[1] * s, k[2] * k[1] * t + k[0] * s, c + k[2] * k[2] * t]] }
/// The three turns (about x, y and z, in radians) the game wants for a thing whose axes in the joint are the columns of `a`. The game turns about y first, then x, then z
/// (its "order 2"); measured on 29 Dec 2026 with the driver on six joints, exact to 0.2 mm.
pub fn turns(a: &Frame) -> V { let rx = a[2][1].clamp(-1.0, 1.0).asin(); if a[2][1].abs() > 0.99999 { [rx, 0.0, a[1][0].atan2(a[0][0])] } else { [rx, (-a[2][0]).atan2(a[2][2]), (-a[0][1]).atan2(a[1][1])] } }
/// And back: the frame of such turns.
pub fn of_turns(r: V) -> Frame { times(&times(&about([0.0, 0.0, 1.0], r[2]), &about([1.0, 0.0, 0.0], r[0])), &about([0.0, 1.0, 0.0], r[1])) }
/// A joint's frame from three places read in the game: the joint itself, and one of its own measures along its x and along its y.
pub fn frame(o: V, x: V, y: V) -> Frame { let a = unit([x[0] - o[0], x[1] - o[1], x[2] - o[2]]); let b = unit([y[0] - o[0], y[1] - o[1], y[2] - o[2]]); let c = cross(a, b); std::array::from_fn(|i| [a[i], b[i], c[i]]) }
/// How a club lies in a joint: shifted so far along the joint's own axes (metres), and turned so.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Lies { pub p: V, pub q: Quat }
fn row(t: &[[f32; 7]], x: f32) -> Lies { let x = x.clamp(0.0, (t.len() - 1) as f32); let i = (x.floor() as usize).min(t.len() - 2); let k = x - i as f32; let (a, b) = (t[i], t[i + 1]); Lies { p: std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k), q: between([a[3], a[4], a[5], a[6]], [b[3], b[4], b[5], b[6]], k) } }
fn shift(t: &[[f32; 3]], k: f32) -> V { let x = k.clamp(0.0, 1.0) * (t.len() - 1) as f32; let i = (x.floor() as usize).min(t.len() - 2); let u = x - i as f32; std::array::from_fn(|j| t[i][j] + (t[i + 1][j] - t[i][j]) * u) }
/// The driver, carried by his left hand. At the ball; drawing back (0 to 1 of that clip); letting it down again; through the strike (the release clip, as far as it has come);
/// from the finish back to the ball.
pub fn driver_at_ball() -> Lies { Lies { p: D_GL, q: D_QL } }
pub fn driver_back(k: f32) -> Lies { Lies { p: shift(&D_BACK, k), q: D_QL } }
pub fn driver_down(k: f32) -> Lies { Lies { p: shift(&D_DOWN, k), q: D_QL } }
pub fn driver_strike(k: f32) -> Lies { row(&D_REL, k * 1000.0) }
pub fn driver_home(k: f32) -> Lies { row(&D_HOME, k.clamp(0.0, 1.0) * (D_HOME.len() - 1) as f32) }
/// The putter on the joint the game made for it.
pub fn putter() -> Lies { Lies { p: P_SHIFT, q: P_T } }
/// How a club rests: the ground under it, the lowest corners of its head, how far over the ground they stay, and whether the head also sinks onto it.
#[derive(Clone, Copy, Debug)] pub struct Rest { pub ground: f32, pub low: &'static [[f32; 3]], pub least: f32, pub down: bool }
/// The club's frame in the world, turned about its own origin in the upright plane of its shaft until the lowest corner of its head is `least` over the ground.
/// `o` its origin, `w` its frame. A golfer's wrists do the same.
pub fn rested(o: V, w: &Frame, r: &Rest) -> Frame {
    let mut w = *w; let mut all = 0.0f32;
    for _ in 0..5 {
        let (mut h, mut arm) = (f32::MAX, [0.0; 3]); for c in r.low { let v = along(&w, *c); if v[2] < h { h = v[2]; arm = v; } } let h = o[2] + h - r.ground;
        if (h - r.least).abs() < 2e-4 || h > r.least && !r.down { break }
        let down = [-w[0][2], -w[1][2], -w[2][2]]; let n = cross(down, [0.0, 0.0, 1.0]); if n[0].hypot(n[1]) < 1e-3 { break } let n = unit(n); let lever = cross(n, arm)[2]; if lever.abs() < 0.05 { break }
        let a = ((r.least - h) / lever).clamp(-0.06, 0.06); if (all + a).abs() > 0.21 { break } all += a; w = times(&about(n, a), &w);
    }
    w
}
/// What the game is told to tie the club with: the shift in the joint's measure and the three turns. `joint`: the joint's place and frame in the world, where the club must rest on the ground.
pub fn tie(l: Lies, joint: Option<(V, Frame)>, rest: Option<Rest>) -> (V, V) {
    let mut a = frame_of(l.q);
    if let (Some((o, m)), Some(r)) = (joint, rest) { let s = along(&m, l.p); let c = [o[0] + s[0], o[1] + s[1], o[2] + s[2]]; let w = rested(c, &times(&m, &a), &r); a = times(&turned_over(&m), &w); }
    ([l.p[0] / SKEL, l.p[1] / SKEL, l.p[2] / SKEL], turns(&a))
}
/// The strength of a putt as the pace of the stroke: the head must not come faster than the ball leaves.
pub fn putt_pace(ball_speed: f32) -> f32 { (ball_speed / (1.6 * P_HEAD)).clamp(0.5, 1.25) }

#[cfg(test)] mod tests { use super::*;
    fn near(a: V, b: V, by: f32) -> bool { (0..3).all(|i| (a[i] - b[i]).abs() < by) }
    fn same(a: &Frame, b: &Frame, by: f32) -> bool { (0..3).all(|i| near(a[i], b[i], by)) }
    /// The angle between two turns, in degrees: from the frames, so that it is exact for small ones too.
    fn angle(a: Quat, b: Quat) -> f32 { let r = times(&turned_over(&frame_of(a)), &frame_of(b)); let s = ((r[2][1] - r[1][2]).powi(2) + (r[0][2] - r[2][0]).powi(2) + (r[1][0] - r[0][1]).powi(2)).sqrt() / 2.0; s.atan2((r[0][0] + r[1][1] + r[2][2] - 1.0) / 2.0).to_degrees() }
    #[test] fn the_turns_come_back() { let mut n = 7u32; let mut r = || { n = mix(n, 3); (n % 20001) as f32 / 10000.0 - 1.0 }; for _ in 0..500 { let t = [r() * 1.5, r() * 3.1, r() * 3.1]; let a = of_turns(t); assert!(same(&of_turns(turns(&a)), &a, 2e-4), "{t:?}"); } let a = frame_of(P_T); assert!(same(&a, &[[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]], 1e-5)); let t = turns(&a); assert!(t[0].abs() < 1e-5 && t[1].abs() < 1e-5 && (t[2].abs() - std::f32::consts::PI).abs() < 1e-4, "{t:?}"); }
    #[test] fn a_quaternion_is_its_frame() { let q = between([0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0], 0.5); let a = frame_of(q); assert!(same(&a, &about([0.0, 0.0, 1.0], std::f32::consts::FRAC_PI_2), 1e-5)); let b = between(q, [-q[0], -q[1], -q[2], -q[3]], 0.5); assert!(angle(q, b) < 0.01); }
    #[test] fn the_moves_join() {
        assert!(near(driver_back(0.0).p, D_GL, 2e-3) && near(driver_back(1.0).p, driver_strike(0.0).p, 2e-3) && near(driver_down(0.0).p, driver_back(1.0).p, 2e-3) && near(driver_down(1.0).p, D_GL, 6e-3), "{:?} {:?}", driver_back(1.0), driver_down(1.0));
        assert!(angle(driver_strike(0.0).q, D_QL) < 0.1 && angle(driver_strike(D_CUT).q, D_QL) < 0.1 && near(driver_strike(D_CUT).p, D_GL, 1e-3) && near(driver_strike(0.5).p, D_GL, 1e-3));
        assert!(angle(driver_home(0.0).q, D_QL) < 0.5 && near(driver_home(0.0).p, D_GL, 4e-3) && angle(driver_home(1.0).q, D_QL) < 3.0 && near(driver_home(1.0).p, D_GL, 6e-3), "{:?}", driver_home(1.0));
        // no leap from one thousandth of the strike to the next: the club comes round, it does not jump
        let mut most = 0.0f32; for i in 1..D_REL.len() { let (a, b) = (row(&D_REL, i as f32 - 1.0), row(&D_REL, i as f32)); most = most.max(angle(a.q, b.q)); assert!(near(a.p, b.p, 1e-3)); } println!("most turn of the club in the hand in a thousandth of the strike clip: {most:.2} degrees"); assert!(most < 4.0);
        assert!((0.12..0.145).contains(&D_STRIKE) && D_CUT > D_STRIKE + 0.05 && (0.15..0.25).contains(&P_STRIKE));
    }
    #[test] fn the_driver_meets_the_ball() {
        // his left hand at the address and at the strike, as read in the game (his own frame: x to his right, y ahead, z up from his root, the ground 1.03 under it)
        let g = -1.03; let at = |h: [f32; 7], l: Lies| { let m = frame_of([h[3], h[4], h[5], h[6]]); let s = along(&m, l.p); ([h[0] + s[0], h[1] + s[1], h[2] + s[2]], times(&m, &frame_of(l.q))) };
        let lowest = |o: V, w: &Frame| D_LOW.iter().map(|c| o[2] + along(w, *c)[2]).fold(f32::MAX, f32::min) - g;
        let (o, w) = at(T_HAND_AIM, driver_at_ball()); let h = lowest(o, &w); assert!((0.001..0.008).contains(&h), "{h}"); let c = along(&w, D_FACE); let face = [o[0] + c[0], o[1] + c[1], o[2] + c[2]];
        // at the address the face stands just behind the ball, square to the line
        assert!((face[0] - D_BALL[0] - 0.02135 - 0.006).abs() < 1.5e-3 && (face[1] - D_BALL[1]).abs() < 1.5e-3, "{face:?}"); assert!(w[0][1] < -0.99);
        let (o, w) = at(T_HAND_STRIKE, driver_strike(D_STRIKE)); let c = along(&w, D_FACE); let face = [o[0] + c[0], o[1] + c[1], o[2] + c[2]]; let back = [D_BALL[0] + 0.02135, D_BALL[1], g + D_BALL[2]];
        println!("at the strike the middle of the face is {:.1} mm from the back of the ball; the face looks {:?}; the head {:.1} mm over the ground", gap3(face, back) * 1000.0, [w[0][1], w[1][1], w[2][1]], lowest(o, &w) * 1000.0);
        assert!(gap3(face, back) < 2e-3, "{face:?} {back:?}"); assert!(w[0][1] < -0.99 && lowest(o, &w) > 0.003);
    }
    fn gap3(a: V, b: V) -> f32 { ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() }
    #[test] fn a_club_rests_on_the_ground() {
        let rest = |down| Rest { ground: 10.0, low: &D_LOW, least: 0.003, down };
        for (lift, down) in [(-0.02f32, false), (0.03, true), (-0.012, true)] { let w = about(unit([1.0, 0.3, 0.0]), 0.8); let w = times(&w, &about([0.0, 0.0, 1.0], 0.4)); let low = D_LOW.iter().map(|c| along(&w, *c)[2]).fold(f32::MAX, f32::min); let o = [3.0, 4.0, 10.0 - low + lift]; let r = rested(o, &w, &rest(down)); let h = D_LOW.iter().map(|c| o[2] + along(&r, *c)[2]).fold(f32::MAX, f32::min) - 10.0; assert!(if down { (h - 0.003).abs() < 4e-4 } else { (0.0026..0.0045).contains(&h) }, "{lift} {h}"); }
        // what floats stays as it is unless it may sink
        let w = about([1.0, 0.0, 0.0], 0.8); let low = D_LOW.iter().map(|c| along(&w, *c)[2]).fold(f32::MAX, f32::min); let o = [0.0, 0.0, 10.0 - low + 0.05]; assert!(same(&rested(o, &w, &rest(false)), &w, 1e-6));
        // and tied with it, the joint's own frame comes out again
        let m = about(unit([0.2, 1.0, 0.4]), 1.1); let l = driver_at_ball(); let (p, t) = tie(l, None, None); assert!(near(p, [l.p[0] / SKEL, l.p[1] / SKEL, l.p[2] / SKEL], 1e-6) && same(&of_turns(t), &frame_of(l.q), 1e-4)); let (_, t) = tie(l, Some(([0.0, 0.0, 50.0], m)), Some(rest(false))); assert!(same(&of_turns(t), &frame_of(l.q), 1e-4));
    }
    #[test] fn the_putter_meets_the_ball() {
        // the joint the game made for the putter, at the aim and at the strike of the short stroke, as read in the game
        let g = -1.03; let at = |h: [f32; 7]| { let m = frame_of([h[3], h[4], h[5], h[6]]); let l = putter(); let s = along(&m, l.p); ([h[0] + s[0], h[1] + s[1], h[2] + s[2]], times(&m, &frame_of(l.q))) };
        let (o, w) = at(T_PUTT_AIM); let low = P_LOW.iter().map(|c| o[2] + along(&w, *c)[2]).fold(f32::MAX, f32::min) - g; assert!((0.0005..0.003).contains(&low), "{low}"); let c = along(&w, P_FACE); let face = [o[0] + c[0], o[1] + c[1], o[2] + c[2]];
        assert!((face[0] - P_BALL[0] - 0.02135 - 0.003).abs() < 1e-3 && (face[1] - P_BALL[1]).abs() < 1e-3 && w[0][1] < -0.999, "{face:?}");
        let (o, w) = at(T_PUTT_STRIKE); let c = along(&w, P_FACE); let face = [o[0] + c[0], o[1] + c[1], o[2] + c[2]]; println!("the putter's face at the strike: {:.1} mm from the back of the ball along the line, {:.1} mm beside its middle; it looks {:?}", (face[0] - P_BALL[0] - 0.02135) * 1000.0, (face[1] - P_BALL[1]) * 1000.0, [w[0][1], w[1][1], w[2][1]]);
        assert!((face[0] - P_BALL[0] - 0.02135).abs() < 1.5e-3 && (face[1] - P_BALL[1]).abs() < 0.008 && w[0][1] < -0.998);
    }
    #[test] fn a_soft_putt_is_a_slow_stroke() { assert!(putt_pace(0.75) < 0.6 && (0.9..1.1).contains(&putt_pace(1.6 * P_HEAD)) && putt_pace(9.0) == 1.25); for v in [0.78f32, 1.2, 1.9, 2.5] { assert!(putt_pace(v) * P_HEAD < v, "{v}"); } }
}

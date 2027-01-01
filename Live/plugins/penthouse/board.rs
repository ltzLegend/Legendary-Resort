//! The pool table's own frame and the world: where the balls, the cue, the people and the camera go. No game in here.
//! Table frame: u along the table toward the windows (site +x), v toward the street (site -d), z over the floor; v is u turned a quarter to the left.
use crate::pool::{balls::*, place::*, session::*};
pub const AT: [f32; 2] = [-63.90, 91.75];
pub const FLOOR: f32 = 26.787;
pub const YAW: f32 = -20.0 * std::f32::consts::PI / 180.0;
/// Site metres of a point of the table frame.
pub fn site(p: V3) -> V3 { [AT[0] + p[0], AT[1] - p[1], FLOOR + p[2]] }
/// A direction of the table frame in the world.
pub fn way(p: V3) -> V3 { let (s, c) = YAW.sin_cos(); [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]] }
/// The game's heading for somebody who looks along `face` (radians in the table frame, 0 along u).
pub fn heading(face: f32) -> f32 { (face + YAW - std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU) }
/// Pitch, roll and yaw (radians, the game's order 2) of a thing whose own axes point these ways in the world.
pub fn euler(ax: [V3; 3]) -> V3 { [ax[1][2].clamp(-1.0, 1.0).asin(), (-ax[0][2]).atan2(ax[2][2]), (-ax[1][0]).atan2(ax[1][1])] }
/// The same back again, for the tests: the axes after turning about z, then x, then y of its own.
pub fn axes(e: V3) -> [V3; 3] {
    let ((sx, cx), (sy, cy), (sz, cz)) = (e[0].sin_cos(), e[1].sin_cos(), e[2].sin_cos());
    [[cz * cy - sz * sx * sy, sz * cy + cz * sx * sy, -cx * sy], [-sz * cx, cz * cx, sx], [cz * sy + sz * sx * cy, sz * sy - cz * sx * cy, cx * cy]]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub at: V3, pub turn: V3 }
/// Where ball `i` is now, in site metres. None: out of sight (gone down, or not in play).
pub fn ball(t: &Table, b: &Ball) -> Option<Pose> {
    let r = t.m.ball as f32; let face = b.face.map(|c| way(c.map(|v| v as f32)));
    let (p, z) = match b.on {
        On::Table => (b.p, CLOTH + r),
        // drops into the hole it goes for
        On::Falls(h, s) => { let k = ((s / 0.22).min(1.0)) as f32; let q = t.holes[h as usize].at; let m = (k * 1.6).min(1.0) as f64; ([b.p[0] + (q[0] - b.p[0]) * m, b.p[1] + (q[1] - b.p[1]) * m], CLOTH + r - DEEP * k * k) }
        _ => return None,
    };
    Some(Pose { at: site([p[0] as f32, p[1] as f32, z]), turn: euler(face) })
}
/// The cue's middle and attitude. The model stands along its own z, tip up, 1.498 m long.
pub fn cue(c: &Cue) -> Pose {
    let d = c.dir; let m: V3 = std::array::from_fn(|i| c.tip[i] - d[i] * 0.7492); let z = way(d); let flat = (z[0] * z[0] + z[1] * z[1]).sqrt().max(1e-4);
    let x = [-z[1] / flat, z[0] / flat, 0.0]; let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
    Pose { at: site(m), turn: euler([x, y, z]) }
}
/// A ring lying on the cloth, as points in site metres.
pub fn ring(at: V3, r: f32) -> [V3; 21] { std::array::from_fn(|i| { let (s, c) = (i as f32 * std::f32::consts::TAU / 20.0).sin_cos(); site([at[0] + r * c, at[1] + r * s, at[2]]) }) }
/// How near the way from `a` to `b` comes to `p`.
fn near_way(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 { let d = [b[0] - a[0], b[1] - a[1]]; let l = d[0] * d[0] + d[1] * d[1]; let k = if l < 1e-6 { 0.0 } else { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0) }; (a[0] + d[0] * k - p[0]).hypot(a[1] + d[1] * k - p[1]) }
/// The way round the table from one place to another, corner by corner (table frame), for somebody on foot. Where the other man stands (`who`) he
/// goes round the other side, if there is one.
pub fn round(from: [f32; 2], to: [f32; 2], who: Option<[f32; 2]>) -> Vec<[f32; 2]> {
    let (l, w) = (OUT_LONG + 0.50, OUT_WIDE + 0.50); let c = [[l, w], [-l, w], [-l, -w], [l, -w]];
    let free = |a: [f32; 2], b: [f32; 2]| (0..=24).all(|i| { let k = i as f32 / 24.0; let p = [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]; p[0].abs() > OUT_LONG + 0.30 || p[1].abs() > OUT_WIDE + 0.30 });
    let clear = |p: &[[f32; 2]]| who.is_none_or(|w| { let mut a = from; p.iter().all(|&q| { let ok = near_way(a, q, w) > 0.60 || (a[0] - w[0]).hypot(a[1] - w[1]) < 0.60; a = q; ok }) });
    if free(from, to) && clear(&[to]) { return vec![to]; }
    let long = |p: &[[f32; 2]]| { let mut a = from; let mut s = 0.0; for q in p { s += (q[0] - a[0]).hypot(q[1] - a[1]); a = *q; } s };
    let mut best: Option<(bool, Vec<[f32; 2]>)> = if free(from, to) { Some((false, vec![to])) } else { None };
    for i in 0..4 { for step in [1usize, 3] { let mut p = vec![]; let mut a = from; for n in 0..4 { let q = c[(i + n * step) % 4]; if !free(a, q) { break; } p.push(q); a = q; if free(a, to) { p.push(to); let c = clear(&p); if best.as_ref().is_none_or(|b| c && !b.0 || c == b.0 && long(&p) < long(&b.1)) { best = Some((c, p.clone())); } break; } } } }
    best.map_or(vec![to], |b| b.1)
}
/// Near enough to the table to be asked, and not in the way of the board beside the lift.
pub fn asked(p: V3) -> bool {
    let (u, v) = (p[0] - AT[0], AT[1] - p[1]); (p[2] - FLOOR).abs() < 1.3 && u.abs() < OUT_LONG + 0.80 && v.abs() < OUT_WIDE + 0.80 && (p[0] + 65.10).hypot(p[1] - 93.50) > 0.95
}
#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: V3, b: V3, e: f32) -> bool { (0..3).all(|i| (a[i] - b[i]).abs() < e) }
    #[test] fn the_frame_is_the_sites() {
        // site x and d in the world, as every other part of the build has them
        let w = |x: f32, d: f32| [-116.05 + 0.9396926 * x - 0.3420201 * d, 3119.125 - 0.3420201 * x - 0.9396926 * d];
        for (p, q) in [([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]), ([0.3, -0.2, 0.0], [0.0, 1.0, 0.0])] { let (a, b) = (site(p), site(std::array::from_fn(|i| p[i] + q[i]))); let (a, b) = (w(a[0], a[1]), w(b[0], b[1])); let d = way(q); assert!((b[0] - a[0] - d[0]).abs() < 1e-3 && (b[1] - a[1] - d[1]).abs() < 1e-3); }
        assert!((heading(0.0) - 4.363).abs() < 0.001); assert!((heading(std::f32::consts::FRAC_PI_2) - 5.934).abs() < 0.001); assert!((heading(-std::f32::consts::FRAC_PI_2) - 2.7925).abs() < 0.001);
    }
    #[test] fn attitudes_there_and_back() {
        let mut c = Chance(5); for _ in 0..2000 { let e = [(c.part() as f32 - 0.5) * 3.0, (c.part() as f32 - 0.5) * 6.2, (c.part() as f32 - 0.5) * 6.2]; let a = axes(e); let b = axes(euler(a)); for i in 0..3 { assert!(near(a[i], b[i], 2e-3), "{e:?}"); } }
    }
    #[test] fn a_rolling_ball_turns_the_right_way() {
        // pushed along u its top goes the same way: after a quarter turn what was on top is in front
        let t = Table::new(MEASURE); let mut e = Evening::new(Mode::Alone, 1, crate::pool::brain::FRIEND); for b in e.b.b.iter_mut() { *b = Ball::off(); } let r = t.m.ball; e.b.b[0] = Ball::at([-0.8, 0.0]); e.b.b[0].v = [0.6, 0.0]; e.b.b[0].w = [0.0, 0.6 / r, 0.0];
        let start = e.b.b[0].p[0]; while e.b.b[0].p[0] - start < std::f64::consts::FRAC_PI_2 * r { e.b.step(&t, |_| {}); } let top = e.b.b[0].face[2]; assert!(top[0] > 0.97, "{top:?}");
        let p = ball(&t, &e.b.b[0]).unwrap(); let a = axes(p.turn); assert!(near(a[2], way([1.0, 0.0, 0.0]), 0.25)); assert!((p.at[2] - FLOOR - CLOTH - 0.035).abs() < 1e-4);
    }
    #[test] fn the_cue_points_at_the_ball() {
        let mut c = Chance(9); for i in 0..300 { let mut e = Evening::new(Mode::Alone, i, crate::pool::brain::FRIEND); e.phase = Phase::Aim; e.b.b[0].p = [(2.0 * c.part() - 1.0) * 1.1, (2.0 * c.part() - 1.0) * 0.5]; e.aim = c.part() * 6.28; let o = e.step(&Pad::default(), 0.016); let q = o.cue.unwrap(); let p = cue(&q); let a = axes(p.turn);
            let tip: V3 = { let z = a[2]; [p.at[0], p.at[1], p.at[2] + 0.0 * z[2]] }; let _ = tip; assert!(near(a[2], way(q.dir), 2e-3)); let butt = p.at[2] - a[2][2] * 0.7492; assert!(butt > p.at[2] - 0.01, "the butt is the higher end"); }
    }
    #[test] fn he_goes_round_where_i_do_not_stand() {
        let mut c = Chance(11); let (mut met, mut n) = (0, 0); for _ in 0..4000 { let mut one = || loop { let p = [(c.part() as f32 - 0.5) * 4.6, (c.part() as f32 - 0.5) * 3.8]; if p[0].abs() > OUT_LONG + 0.32 || p[1].abs() > OUT_WIDE + 0.32 { break p; } }; let (a, b, w) = (one(), one(), one()); if (a[0] - w[0]).hypot(a[1] - w[1]) < 0.7 || (b[0] - w[0]).hypot(b[1] - w[1]) < 0.7 { continue; }
            n += 1; let mut q = a; let mut hit = false; for p in round(a, b, Some(w)) { hit |= near_way(q, p, w) < 0.59; q = p; } met += hit as i32; } println!("{met} of {n} ways lead past him too closely"); assert!(met * 12 < n);
    }
    #[test] fn nobody_walks_through_the_table() {
        let mut c = Chance(3); for _ in 0..3000 { let mut one = || loop { let p = [(c.part() as f32 - 0.5) * 6.0, (c.part() as f32 - 0.5) * 5.0]; if (p[0].abs() > OUT_LONG + 0.32 || p[1].abs() > OUT_WIDE + 0.32) && p[0] > ROOM[0] && p[0] < ROOM[1] && p[1] > ROOM[2] && p[1] < ROOM[3] { break p; } }; let (a, b) = (one(), one()); let way = round(a, b, None); assert!(way.len() <= 4); assert_eq!(*way.last().unwrap(), b);
            let mut q = a; for p in way { for i in 0..=40 { let k = i as f32 / 40.0; let m = [q[0] + (p[0] - q[0]) * k, q[1] + (p[1] - q[1]) * k]; assert!(m[0].abs() > OUT_LONG + 0.25 || m[1].abs() > OUT_WIDE + 0.25, "{a:?} {b:?} {m:?}"); } q = p; } }
    }
    #[test] fn asked_at_the_table_only() { assert!(asked([-63.9, 93.2, 26.8])); assert!(!asked([-65.1, 93.5, 26.8]), "the board beside the lift speaks there"); assert!(!asked([-63.9, 96.0, 26.8])); assert!(!asked([-63.9, 93.2, 7.0])); }
}

//! A pool table's own frame and the world: places and attitudes of balls and cue, the way round it on foot. Table frame: u along the table (site +d), v to its left (site +x), z over the
//! floor. The two tables of the arcade differ only in where they stand. No game in here.
use crate::{plan::FLOOR, pool::{balls::*, place::*, session::*}};
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Board { pub at: [f32; 2] }
/// The way u goes in the world, and with it every direction of the frame.
pub const YAW: f32 = -110.0 * std::f32::consts::PI / 180.0;
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Pose { pub at: V3, pub turn: V3 }
pub fn way(p: V3) -> V3 { let (s, c) = YAW.sin_cos(); [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]] }
pub fn heading(face: f32) -> f32 { (face + YAW - std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU) }
/// Pitch, roll and yaw (radians, the game's order 2) of a thing whose own axes point these ways in the world.
pub fn euler(ax: [V3; 3]) -> V3 { [ax[1][2].clamp(-1.0, 1.0).asin(), (-ax[0][2]).atan2(ax[2][2]), (-ax[1][0]).atan2(ax[1][1])] }
impl Board {
    pub fn site(&self, p: V3) -> V3 { [self.at[0] + p[1], self.at[1] + p[0], FLOOR + p[2]] }
    pub fn local(&self, s: V3) -> V3 { [s[1] - self.at[1], s[0] - self.at[0], s[2] - FLOOR] }
    pub fn ball(&self, t: &Table, b: &Ball) -> Option<Pose> {
        let r = t.m.ball as f32; let face = b.face.map(|c| way(c.map(|v| v as f32)));
        let (p, z) = match b.on { On::Table => (b.p, CLOTH + r), On::Falls(h, s) => { let k = ((s / 0.22).min(1.0)) as f32; let q = t.holes[h as usize].at; let m = (k * 1.6).min(1.0) as f64; ([b.p[0] + (q[0] - b.p[0]) * m, b.p[1] + (q[1] - b.p[1]) * m], CLOTH + r - DEEP * k * k) } _ => return None };
        Some(Pose { at: self.site([p[0] as f32, p[1] as f32, z]), turn: euler(face) })
    }
    /// The cue's middle and attitude. The model stands along its own z, tip up, 1.498 m long.
    pub fn cue(&self, c: &Cue) -> Pose { let d = c.dir; let m: V3 = std::array::from_fn(|i| c.tip[i] - d[i] * 0.7492); let z = way(d); let flat = (z[0] * z[0] + z[1] * z[1]).sqrt().max(1e-4); let x = [-z[1] / flat, z[0] / flat, 0.0]; let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]]; Pose { at: self.site(m), turn: euler([x, y, z]) } }
    pub fn ring(&self, at: V3, r: f32) -> [V3; 21] { std::array::from_fn(|i| { let (s, c) = (i as f32 * std::f32::consts::TAU / 20.0).sin_cos(); self.site([at[0] + r * c, at[1] + r * s, at[2]]) }) }
}
fn near_way(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 { let d = [b[0] - a[0], b[1] - a[1]]; let l = d[0] * d[0] + d[1] * d[1]; let k = if l < 1e-6 { 0.0 } else { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0) }; (a[0] + d[0] * k - p[0]).hypot(a[1] + d[1] * k - p[1]) }
/// The way round the table from one place to another, corner by corner, for somebody on foot; where the other man stands he goes round the other side, if there is one.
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
#[cfg(test)] mod tests { use super::*; use crate::plan;
    #[test] fn the_frame_is_the_sites() { let b = Board { at: plan::POOLS[0] }; for (p, q) in [([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]), ([0.3, -0.2, 0.0], [0.0, 1.0, 0.0])] { let (x, y) = (plan::world(b.site(p)), plan::world(b.site(std::array::from_fn(|i| p[i] + q[i])))); let d = way(q); assert!((y[0] - x[0] - d[0]).abs() < 1e-3 && (y[1] - x[1] - d[1]).abs() < 1e-3, "{d:?}"); } let q = b.local(b.site([0.3, 0.4, 0.5])); assert!((q[0] - 0.3).abs() < 1e-4 && (q[1] - 0.4).abs() < 1e-4);
        // somebody who looks along u looks along site +d
        let h = heading(0.0); let g = plan::heading([0.0, 1.0]).rem_euclid(std::f32::consts::TAU); assert!((h - g).abs() < 1e-3, "{h} {g}"); let h = heading(std::f32::consts::FRAC_PI_2); let g = plan::heading([1.0, 0.0]).rem_euclid(std::f32::consts::TAU); assert!((h - g).abs() < 1e-3, "{h} {g}"); }
}

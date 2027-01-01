//! The two flumes of SPLASH-130: where a raft is after so many metres, how it gathers speed, how it glides out on the lagoon. No game in here.
use crate::plan::*;
pub struct Flume { pub step: f32, pub length: f32, pub inner: f32, pub points: &'static [(V, V, V)] }
pub fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn plus(a: V, b: V, k: f32) -> V { [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k] }
pub fn unit(a: V) -> V { let l = dot(a, a).sqrt().max(1e-6); [a[0] / l, a[1] / l, a[2] / l] }
pub fn mixed(a: V, b: V, t: f32) -> V { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
/// Where something is and how it lies: its place, where it goes, what is up for it.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Lie { pub at: V, pub ahead: V, pub up: V }
impl Flume {
    /// The middle of the trough after `s` metres; before the start and behind the end it goes straight on.
    pub fn at(&self, s: f32) -> Lie {
        let n = self.points.len(); let q = s.clamp(0.0, self.length); let i = ((q / self.length * (n - 1) as f32) as usize).min(n - 2); let span = self.length / (n - 1) as f32; let t = (q - i as f32 * span) / span; let (a, b) = (&self.points[i], &self.points[i + 1]);
        let ahead = unit(mixed(a.1, b.1, t)); let u = mixed(a.2, b.2, t); let up = unit(plus(u, ahead, -dot(u, ahead))); let mut at = mixed(a.0, b.0, t); if s < 0.0 { at = plus(at, ahead, s); } if s > self.length { at = plus(at, ahead, s - self.length); } Lie { at, ahead, up }
    }
    /// The bottom of the trough: there the raft lies, a finger's breadth over it.
    pub fn floor(&self, s: f32) -> Lie { let l = self.at(s); Lie { at: plus(l.at, l.up, 0.03 - self.inner), ..l } }
}
/// The push at the top, metres a second.
pub const PUSH: f32 = 1.6;
/// Faster downhill, held back by the trough and by the water that goes along.
pub fn faster(f: &Flume, s: f32, v: f32, dt: f32) -> f32 { let l = f.at(s); (v + (-9.81 * l.ahead[2] - 0.45 - 0.040 * v * v) * dt).max(1.0) }
/// So far a raft has glided on the water, and how fast it still is, after it left the lip at `v`.
pub fn glide(v: f32, t: f32) -> (f32, f32) { let (mut s, mut w, mut u) = (0.0f32, v, 0.0f32); while u < t && w > 0.0 { let h = (t - u).min(0.01); w = (w - (0.75 + 0.115 * w * w) * h).max(0.0); s += w * h; u += h; } (s, w) }
/// The raft on the water: it dips in when it comes down and rocks a little afterwards.
pub fn afloat(which: usize, v: f32, t: f32) -> (Lie, f32) {
    let (a, b) = GLIDE[which]; let (s, w) = glide(v, t); let ahead = unit([b[0] - a[0], b[1] - a[1], 0.0]); let f = [&SPIRAL, &TUNNEL][which]; let drop = f.floor(f.length).at[2] - WATER - 0.02; let z = if t < 0.16 { drop * (1.0 - t / 0.16) } else { -0.10 * (-(t - 0.16) * 2.2).exp() * ((t - 0.16) * 7.5).sin().max(-0.6) } + 0.012 * (t * 1.7).sin();
    let pitch = 0.10 * (-t * 1.5).exp() * (t * 6.0).cos(); let l = unit([ahead[0], ahead[1], pitch]); let u = [0.0, 0.0, 1.0]; (Lie { at: plus([a[0], a[1], WATER + 0.02 + z], ahead, s), ahead: l, up: unit(plus(u, l, -dot(u, l))) }, w)
}
/// A guest paddles out of the way after the splash, so that the next one (or he) has free water: +1 to one side of the slide, -1 to the other.
pub fn aside(l: &Lie, side: f32, t: f32) -> V { let k = side * (0.42 * (t - 0.7).max(0.0).powf(1.45)).min(5.2); [l.at[0] - l.ahead[1] * k / l.ahead[0].hypot(l.ahead[1]).max(0.1), l.at[1] + l.ahead[0] * k / l.ahead[0].hypot(l.ahead[1]).max(0.1), l.at[2]] }
#[cfg(test)] mod tests { use super::*;
    fn run(f: &Flume) -> (f32, f32, f32) { let (mut s, mut v, mut t, mut top) = (0.0, PUSH, 0.0, 0.0f32); while s < f.length { v = faster(f, s, v, 0.01); s += v * 0.01; t += 0.01; top = top.max(v); assert!(t < 60.0); } (t, v, top) }
    #[test] fn a_ride_takes_its_time() { for (n, f) in [("spiral", &SPIRAL), ("tunnel", &TUNNEL)] { let (t, v, top) = run(f); println!("{n}: {:.1} m in {t:.1} s, at the lip {v:.1} m/s, at most {top:.1}", f.length); assert!((6.0..13.0).contains(&t) && (3.0..8.5).contains(&v) && top < 9.6); } }
    #[test] fn the_way_is_smooth() { for f in [&SPIRAL, &TUNNEL] { let mut a = f.floor(0.0); for k in 1..=(f.length / 0.05) as usize { let b = f.floor(k as f32 * 0.05); let d = [b.at[0] - a.at[0], b.at[1] - a.at[1], b.at[2] - a.at[2]]; assert!((0.02..0.09).contains(&dot(d, d).sqrt()), "{k} {d:?}"); assert!(dot(a.ahead, b.ahead) > 0.995 && dot(a.up, b.up) > 0.99 && dot(b.ahead, b.up).abs() < 1e-3); a = b; } } }
    #[test] fn guests_make_room() { for (w, side) in [(0usize, 1.0f32), (1, -1.0)] { let (_, v, _) = run([&SPIRAL, &TUNNEL][w]); for t in [3.0f32, 5.0, 8.0] { let l = afloat(w, v, t).0; let q = aside(&l, side, t); println!("{w} {t}: {:.1} {:.1} instead of {:.1} {:.1}", q[0], q[1], l.at[0], l.at[1]); assert!(gap(q, l.at) > 1.3 && gap(q, l.at) < 5.3); let other = afloat(1 - w, v, t).0.at; assert!(gap(q, other) > gap(l.at, other), "away from the other slide"); } } }
    #[test] fn he_comes_to_rest_on_the_water() { for (w, f) in [(0, &SPIRAL), (1, &TUNNEL)] { let (_, v, _) = run(f); let (l, left) = afloat(w, v, 30.0); let gone = gap(l.at, GLIDE[w].0); let most = gap(GLIDE[w].0, GLIDE[w].1); println!("glides {gone:.1} of {most:.1} m"); assert!(left == 0.0 && gone < most && gone > 4.0, "{gone} {most}"); assert!((l.at[2] - WATER).abs() < 0.06);
        // from the lip on to the water without a leap
        let end = f.floor(f.length).at; let first = afloat(w, v, 0.0).0.at; assert!(gap(end, first) < 0.02 && (end[2] - first[2]).abs() < 0.04, "{end:?} {first:?}"); } }
}

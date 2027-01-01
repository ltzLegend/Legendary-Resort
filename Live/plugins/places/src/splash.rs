//! Water that is thrown up: how drops, thin sheets, foam and rings move after something hits the lagoon. No game in here; site metres, z up.
use crate::plan::{mix, V, WATER};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum What { Drops, Mist, Crown, Foam }
/// How many of each lie ready.
pub const MANY: [(What, usize); 4] = [(What::Crown, 10), (What::Drops, 30), (What::Mist, 6), (What::Foam, 12)];
/// One piece of water on its way. `dim`: how strong the splash was that threw it, 0 to 1.
#[derive(Clone, Copy, Debug)] pub struct Bit { pub what: What, pub p: V, pub v: V, pub t: f32, pub life: f32, pub face: [f32; 2], pub dim: f32 }
fn unit(v: V) -> V { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6); [v[0] / l, v[1] / l, v[2] / l] }
impl Bit {
    /// One step; false when it is over.
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt; let k = (-match self.what { What::Drops => 0.6f32, What::Mist => 1.5, What::Crown => 1.0, What::Foam => 1.3 } * dt).exp(); self.v[0] *= k; self.v[1] *= k;
        if self.what != What::Foam { self.v[2] -= 9.8 * dt; } for i in 0..3 { self.p[i] += self.v[i] * dt; }
        self.t < self.life && match self.what { What::Drops | What::Mist => self.p[2] > WATER - 0.40 || self.v[2] > 0.0, What::Crown => self.p[2] > WATER - 0.62 || self.v[2] > 0.0, What::Foam => true }
    }
    /// Foam gets thinner in three steps; of the others any piece will do.
    pub fn variant(&self) -> Option<usize> { (self.what == What::Foam).then(|| match self.t / self.life { u if u < 0.34 => 0, u if u < 0.68 => 1, _ => 2 }) }
    /// What is ahead of it and what is up: drops lie along their way, a sheet leans farther out as it opens.
    pub fn lie(&self) -> (V, V) { match self.what {
        What::Drops | What::Mist => { let up = unit([self.v[0], self.v[1], self.v[2].abs() + 0.8]); let a = [self.face[0], self.face[1], 0.0]; let d = a[0] * up[0] + a[1] * up[1]; (unit([a[0] - d * up[0], a[1] - d * up[1], -d * up[2] + 1e-4]), up) }
        What::Crown => { let (s, c) = (4.0 + 58.0 * (self.t / 0.85).min(1.0)).to_radians().sin_cos(); (unit([self.face[0] * c, self.face[1] * c, -s]), unit([self.face[0] * s, self.face[1] * s, c])) }
        What::Foam => ([self.face[0], self.face[1], 0.0], [0.0, 0.0, 1.0]) } }
}
/// The froth that a hit pushes outward: loose flecks in a broken band that thins out. (Thin bright circles stood here first; they did not look like water, 24 Dec 2026.)
#[derive(Clone, Copy, Debug)] pub struct Ring { pub n: u32, pub at: V, pub t: f32, pub power: f32 }
impl Ring { pub fn radius(&self) -> f32 { 0.30 + 2.0 * self.t - 0.35 * self.t * self.t } pub fn over(&self) -> bool { self.t > 0.5 + 1.2 * self.power }
    /// The ring among those that lie ready that is nearest to its size.
    pub fn size(&self, first: f32, step: f32, n: usize) -> usize { (((self.radius() - first) / step).round().max(0.0) as usize).min(n - 1) } }
/// Everything that is wet at the moment.
pub struct Water { pub bits: Vec<Bit>, pub rings: Vec<Ring>, n: u32, spray: f32, foam: f32 }
fn turned(a: [f32; 2], deg: f32) -> [f32; 2] { let (s, c) = deg.to_radians().sin_cos(); [a[0] * c - a[1] * s, a[0] * s + a[1] * c] }
impl Water {
    pub const fn new() -> Water { Water { bits: vec![], rings: vec![], n: 0, spray: 0.0, foam: 0.0 } }
    fn r(&mut self) -> f32 { self.n = self.n.wrapping_add(1); (mix(self.n, 133) % 10000) as f32 / 10000.0 }
    fn free(&self, w: What) -> bool { self.bits.iter().filter(|b| b.what == w).count() < MANY.iter().find(|m| m.0 == w).map_or(0, |m| m.1) }
    fn put(&mut self, b: Bit) { if self.free(b.what) { self.bits.push(b); } }
    pub fn ring(&mut self, at: V, power: f32) { if self.rings.len() < 14 { self.n = self.n.wrapping_add(1); self.rings.push(Ring { n: self.rings.last().map_or(0, |r| r.n.wrapping_add(1)), at: [at[0], at[1], WATER + 0.006], t: 0.0, power: power.clamp(0.05, 1.0) }); } }
    fn spot(&mut self, at: V, drift: [f32; 2], dim: f32) { let a = 360.0 * self.r(); let life = 2.6 + 1.6 * self.r(); self.put(Bit { what: What::Foam, p: [at[0], at[1], WATER + 0.012 + 0.004 * dim], v: [drift[0], drift[1], 0.0], t: 0.0, life, face: turned([1.0, 0.0], a), dim }); }
    fn throw(&mut self, what: What, at: V, dir: [f32; 2], go: [f32; 2], out: f32, up: f32, dim: f32) { let life = 1.75; self.put(Bit { what, p: [at[0] + dir[0] * 0.28, at[1] + dir[1] * 0.28, WATER + 0.02], v: [go[0] + dir[0] * out, go[1] + dir[1] * out, up], t: 0.0, life: if what == What::Mist { 0.9 } else { life }, face: dir, dim }); }
    /// Something comes down on the water at `at`, on its way along `ahead` with `v` metres a second. `k`: 1 the raft from the flume, less for a smaller thing.
    pub fn burst(&mut self, at: V, ahead: [f32; 2], v: f32, k: f32) {
        let k = k.clamp(0.1, 1.3); let h = k.sqrt(); let go = [ahead[0] * v, ahead[1] * v]; let bow = [at[0] + ahead[0] * 0.5 * (v / 8.0), at[1] + ahead[1] * 0.5 * (v / 8.0), WATER];
        let n = (10.0 * h.min(1.0)) as i32; for i in 0..n { let a = if n > 1 { -118.0 + 236.0 * i as f32 / (n - 1) as f32 } else { 0.0 } + 12.0 * (self.r() - 0.5); let d = turned(ahead, a); let (p, q, s) = (self.r(), self.r(), self.r()); self.put(Bit { what: What::Crown, p: [bow[0] + d[0] * 0.30, bow[1] + d[1] * 0.30, WATER - 0.62 + 0.10 * p], v: [go[0] * 0.40 + d[0] * (1.5 + 0.9 * q), go[1] * 0.40 + d[1] * (1.5 + 0.9 * q), (3.7 + 0.9 * s) * h], t: 0.0, life: 1.05, face: d, dim: k.min(1.0) }); }
        for i in 0..(27.0 * h.min(1.0)) as i32 { let a = -140.0 + 280.0 * self.r(); let d = turned(ahead, a); let (p, q, s) = (self.r(), self.r(), self.r()); let g = 0.26 + 0.26 * s; self.throw(if i % 5 == 4 { What::Mist } else { What::Drops }, bow, d, [go[0] * g, go[1] * g], 0.8 + 3.2 * p * h, (2.9 + 3.9 * q) * h, k.min(1.0)); }
        self.spot(bow, [go[0] * 0.10, go[1] * 0.10], k.min(1.0)); self.spot(at, [0.0, 0.0], k.min(1.0)); self.ring(bow, k.min(1.0)); self.spray = 0.0; self.foam = 0.0;
    }
    /// It goes on over the water with `v` metres a second and throws less and less.
    pub fn wake(&mut self, at: V, ahead: [f32; 2], v: f32, dt: f32) {
        let u = (v / 8.0).clamp(0.0, 1.2); if u < 0.06 { return } let go = [ahead[0] * v, ahead[1] * v]; let bow = [at[0] + ahead[0] * 0.75, at[1] + ahead[1] * 0.75, WATER];
        self.spray += dt * 21.0 * u; while self.spray > 0.0 { self.spray -= 1.0; let side = if self.r() < 0.5 { 1.0 } else { -1.0 }; let d = turned(ahead, side * (62.0 + 34.0 * self.r())); let (p, q) = (self.r(), self.r()); self.throw(What::Drops, [bow[0] + d[0] * 0.25, bow[1] + d[1] * 0.25, WATER], d, [go[0] * 0.50, go[1] * 0.50], (0.9 + 1.7 * p) * u.max(0.35), (1.2 + 2.3 * q) * u.max(0.30), 0.35 + 0.5 * u); }
        self.foam += dt * u; if self.foam > 0.26 { self.foam = 0.0; self.spot(at, [go[0] * 0.05, go[1] * 0.05], 0.4 + 0.5 * u); }
    }
    pub fn step(&mut self, dt: f32) { self.bits.retain_mut(|b| b.step(dt)); for r in &mut self.rings { r.t += dt; } self.rings.retain(|r| !r.over()); }
    pub fn still(&self) -> bool { self.bits.is_empty() && self.rings.is_empty() }
}
/// He is somewhere round the lagoon: then the water lies ready.
pub fn by_water(p: V, near: bool) -> bool { let k = if near { 8.0 } else { 0.0 }; (-46.0 - k..=112.0 + k).contains(&p[0]) && (54.0 - k..=192.0 + k).contains(&p[1]) && (1.5..=17.5).contains(&p[2]) }
/// Over the lagoon itself.
pub fn over_water(p: V) -> bool { (-38.2..=103.7).contains(&p[0]) && (62.0..=172.6).contains(&p[1]) }

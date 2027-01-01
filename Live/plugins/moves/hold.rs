// The things in his hands: a glass or a dumbbell is tied to the hand, a bar lies across both and follows them every frame.
use super::*; use crate::places::{Hold, Thing};
const TIE: u64 = 0x54F86920946442C7; const SIZE: u64 = 0x2FAB58182347222A; const TILT: u64 = 0x0121BBE16337CEB2; const KEEP: u64 = 0xF7D1A79123E63D77; const EXISTS: u64 = 0xD1F0E9882BD42914; const DELETE: u64 = 0x42E65B68B32C7387;
const NEAREST: u64 = 0xB6C9BC961EBC05DD; const SHOWN: u64 = 0x37B27ED0E86B4B03;
pub struct Held { /** the bar that rests in the gym: out of sight while he has it in his hands */ rest: Id, id: Id, what: Thing, off: V, turn: V, mid: V, long: usize, tries: u32, last: Option<Instant> }
impl Held {
    pub fn new(what: Thing, off: V, turn: V) -> Held { Held { rest: Id::default(), id: Id::default(), what, off, turn, mid: [0.0; 3], long: 0, tries: 0, last: None } }
    pub fn step(&mut self, who: Id) {
        if self.id == Id::default() {
            if self.tries > 90 || self.last.is_some_and(|t| t.elapsed().as_millis() < 45) { return } self.last = Some(Instant::now()); self.tries += 1;
            let k = crate::keys::key(self.what.model); if k == 0 { self.tries = 91; log(&format!("LegendaryMoves78 no number for {}", self.what.model)); return } let Some(h) = bone(who, "SKEL_R_Hand") else { return }; let w = world(h); if self.what.hold == Hold::Bar && self.rest == Id::default() { if let Some(r) = raw(NEAREST, &[xy(w), f(w[2]), f(2.6), k, 0, 0, 0]) { let q = Id(r[0], r[1]); if q != Id::default() && yes(EXISTS, &[q.0, q.1]) { call(SHOWN, &[q.0, q.1, 0]); self.rest = q; } } } let mut e = Id::default();
            // a model the game knows by name but cannot load holds this whole script up for five to ten seconds with every try (the bottle of a protein shake, 31 December 2026): twice is enough
            let asked = Instant::now(); let made = unsafe { spawnObject(k, Point { x: w[0], y: w[1], z: w[2] - 0.4, w: 0.0 }, &mut e) } != 0 && e != Id::default();
            if !made { if asked.elapsed().as_millis() > 1500 { self.tries = self.tries.max(1) + 45; } if self.tries >= 90 { self.tries = 91; log(&format!("LegendaryMoves78 no {}", self.what.model)); } return }
            call(SOLID, &[e.0, e.1, 0, 0, 0]); call(KEEP, &[e.0, e.1, 1, 1]);
            #[repr(C, align(16))] #[derive(Default)] struct Out([f32; 4]); let (mut lo, mut hi) = (Out::default(), Out::default()); call(SIZE, &[k, &mut lo as *mut Out as u64, &mut hi as *mut Out as u64]);
            let s = [hi.0[0] - lo.0[0], hi.0[1] - lo.0[1], hi.0[2] - lo.0[2]]; self.long = (0..3).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap_or(0); self.mid = [(hi.0[0] + lo.0[0]) / 2.0, (hi.0[1] + lo.0[1]) / 2.0, (hi.0[2] + lo.0[2]) / 2.0];
            if !self.mid.iter().all(|v| v.abs() < 1.5) { self.mid = [0.0; 3]; }
            log(&format!("LegendaryMoves78 {}: {:.3} {:.3} {:.3} long, middle {:.3} {:.3} {:.3}", self.what.model, s[0], s[1], s[2], self.mid[0], self.mid[1], self.mid[2])); self.id = e;
            match self.what.hold { Hold::Bar => call(FREEZE, &[e.0, e.1, 1]), h => { let n = raw(NUMBER, &[who.0, who.1, joaat(if h == Hold::Right { "PH_R_Hand" } else { "PH_L_Hand" })]).map_or(-1, |r| r[0] as i32); log(&format!("LegendaryMoves78 hand {n}")); let (o, t) = (self.off, self.turn);
                call(TIE, &[e.0, e.1, who.0, who.1, n as u32 as u64, xy(o), f(o[2]), xy(t.map(f32::to_radians)), f(t[2].to_radians()), 0, 0, 0, 0, 2]); } }
        }
        if self.what.hold == Hold::Bar { if let (Some(a), Some(b)) = (grip(who, "L"), grip(who, "R")) { self.across(a, b); } }
    }
    /// The bar with its middle between the two grips, along the line from the one to the other (world).
    fn across(&self, a: V, b: V) {
        let (a, b) = (world(a), world(b)); let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let l = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt(); if l < 0.1 { return } let u = u.map(|v| v / l); let up = u[2].clamp(-1.0, 1.0).asin();
        let (yaw, x, y) = match self.long { 0 => (u[1].atan2(u[0]), 0.0, -up), 1 => ((-u[0]).atan2(u[1]), up, 0.0), _ => ((-u[0]).atan2(u[1]), up - std::f32::consts::FRAC_PI_2, 0.0) };
        let m = turned([self.mid[0] - self.off[0], self.mid[1] - self.off[1], self.mid[2] - self.off[2]], yaw, x, y); let q = [(a[0] + b[0]) / 2.0 - m[0], (a[1] + b[1]) / 2.0 - m[1], (a[2] + b[2]) / 2.0 - m[2]];
        call(EXACT, &[self.id.0, self.id.1, xy(q), f(q[2]), 0, 0, 0, f(-1.0)]); call(TILT, &[self.id.0, self.id.1, f(x) | f(y) << 32, f(yaw), 2, 1]);
    }
    /// Another glass into the same hand.
    pub fn change(&mut self, model: &'static str) { self.away(); self.what.model = model; self.tries = 0; self.last = None; }
    pub fn away(&mut self) { let q = self.rest; if q != Id::default() && yes(EXISTS, &[q.0, q.1]) { call(SHOWN, &[q.0, q.1, 1]); } self.rest = Id::default(); let e = self.id; if e != Id::default() && yes(EXISTS, &[e.0, e.1]) { let mut q = e; call(DELETE, &[&mut q as *mut Id as u64]); } self.id = Id::default(); self.tries = 99; }
}
/// First about y, then x, then z, as the game turns a thing (its order 2).
fn turned(v: V, z: f32, x: f32, y: f32) -> V { let (s, c) = y.sin_cos(); let v = [c * v[0] + s * v[2], v[1], -s * v[0] + c * v[2]]; let (s, c) = x.sin_cos(); let v = [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]]; let (s, c) = z.sin_cos(); [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]] }
/// Where a closed hand has hold of something: between the knuckle and the end of the middle finger.
pub fn grip(who: Id, side: &str) -> Option<V> { let (a, b) = (bone(who, &format!("SKEL_{side}_Finger20")), bone(who, &format!("SKEL_{side}_Finger22"))); match (a, b) { (Some(a), Some(b)) => Some([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]), _ => bone(who, &format!("PH_{side}_Hand")) } }

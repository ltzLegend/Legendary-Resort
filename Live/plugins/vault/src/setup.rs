//! Before the night of the job: what he finds out, pays for and loosens in the casino and on the quiet walk along its east side, and what each of it is worth below ("scope it out, find hidden
//! back alleys, make distractions, bribe guards": a wish from the owner's channel, 30 Dec 2026). Nothing here is a must: the job works as before without any of it.
use crate::plan::*; use std::ffi::CStr;
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Prep { Vent, Guard, Fuses, Card, Wire, Rounds }
pub const ALL: [Prep; 6] = [Prep::Vent, Prep::Guard, Prep::Fuses, Prep::Card, Prep::Wire, Prep::Rounds];
/// The walk along the casino's east side, between the street and the pools: lawn and flowers, fan windows, a wall lamp between two of them.  Under it the air intake and the fuse box in the plinth,
/// one to each side of the lamp, and a coat on a hook.  (Until 30 December 2026 all this lay in the dry ditch behind the house: the game's ground there was higher than thought, and full of weeds.)
pub const GROUND: f32 = 4.45;
/// Where he stands for it, which way he looks, how near is near enough, how long his hands (or eyes) need; the line he reads there; and on the plan: what it is, where, and how it reads when it is done.
pub struct Spot { pub at: V, pub look: [f32; 2], pub near: f32, pub time: f32, pub ask: &'static CStr, pub what: &'static str, pub place: &'static str, pub done: &'static str, pub word: &'static str }
pub const SPOTS: [Spot; 6] = [
    Spot { at: [112.30, crate::vent::SIDE, GROUND], look: [-1.0, 0.0], near: 0.80, time: 5.0, ask: c"Loosen the grille", what: "The air vent", place: "in the wall, east side", done: "loose", word: "The screws are out. One pull, and you are in" },
    Spot { at: [113.40, 7.50, GROUND], look: [0.0, -1.0], near: 1.00, time: 1.4, ask: c"Slip him $5,000", what: "The man at the lift", place: "smokes on the east side", done: "paid", word: "" },
    Spot { at: [112.30, crate::vent::FUSES, GROUND], look: [-1.0, 0.0], near: 0.80, time: 4.2, ask: c"Loosen the fuses", what: "The fuses", place: "in the wall, east side", done: "loose", word: "One good pull, and it goes dark down there" },
    Spot { at: [112.35, 13.00, GROUND], look: [-1.0, 0.0], near: 0.80, time: 2.6, ask: c"Search the porter's coat", what: "The key card", place: "the porter's coat, east side", done: "yours", word: "His key card. It opens the grille in the gallery" },
    Spot { at: [105.30, 19.95, 7.03], look: [0.0, 1.0], near: 0.95, time: 4.2, ask: c"Wire up a jackpot", what: "The jackpot", place: "the slots by the staff door", done: "wired", word: "It pays when you say so" },
    Spot { at: [103.10, 17.95, 7.03], look: [1.0, 0.0], near: 1.00, time: 9.0, ask: c"Watch the staff door", what: "Their rounds", place: "watch the staff door", done: "known", word: "You know their rounds now" },
];
pub fn spot(p: Prep) -> &'static Spot { &SPOTS[p as usize] }
pub fn alley(p: V) -> bool { (3.7..6.4).contains(&p[2]) && (111.3..116.8).contains(&p[0]) && (-11.5..30.0).contains(&p[1]) }
/// Where the man smokes, and where he himself comes out of the vent.
pub const SMOKER: (V, [f32; 2]) = ([113.40, 6.20, GROUND], [0.0, 1.0]); pub const OUTSIDE: (V, [f32; 2]) = ([112.45, crate::vent::SIDE, GROUND], [1.0, 0.0]); pub const BRIBE: u64 = 5_000;

#[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Setup { /** he has looked at the plan: from then on the places offer themselves */ pub on: bool, pub done: [bool; 6], /** the man took the money, and he talked */ pub talks: bool }
impl Setup {
    pub fn has(&self, p: Prep) -> bool { self.done[p as usize] } pub fn set(&mut self, p: Prep) { self.done[p as usize] = true; } pub fn count(&self) -> usize { self.done.iter().filter(|d| **d).count() }
    /// What can be prepared where he stands.
    pub fn near(&self, p: V) -> Option<Prep> { if !self.on { return None } ALL.into_iter().filter(|q| !self.has(*q)).find(|q| { let s = spot(*q); (p[2] - s.at[2]).abs() < 1.2 && gap(p, s.at) < s.near }) }
    /// The night uses everything up but the loose grille.
    pub fn after(&mut self) { let d = self.has(Prep::Vent); self.done = [false; 6]; self.done[Prep::Vent as usize] = d; self.talks = false; }
    /// One in six takes the money and talks.
    pub fn pays(&mut self, seed: u32) { self.set(Prep::Guard); self.talks = mix(seed, 77) % 6 == 0; }
    pub fn says(&self) -> &'static str { if self.talks { "\"Yeah. Sure. Whatever you say.\"" } else { "\"Never saw you. I feel a long break coming.\"" } }
    pub fn edge(&self) -> Edge { Edge { guard: self.has(Prep::Guard) && !self.talks, told: self.has(Prep::Guard) && self.talks, fuses: self.has(Prep::Fuses), card: self.has(Prep::Card), wire: self.has(Prep::Wire), rounds: self.has(Prep::Rounds), dark: 0.0, lure: 0.0 } }
    pub fn text(&self) -> String { let names = ["vent", "guard", "fuses", "card", "wire", "rounds"]; format!("plan {}\nready{}\ntalks {}\n", if self.on { "yes" } else { "no" }, (0..6).filter(|i| self.done[*i]).map(|i| format!(" {}", names[i])).collect::<String>(), if self.talks { "yes" } else { "no" }) }
    pub fn line(&mut self, w: &[&str]) { match w.first() { Some(&"plan") => self.on = w.get(1) == Some(&"yes"), Some(&"talks") => self.talks = w.get(1) == Some(&"yes"), Some(&"ready") => for n in &w[1..] { if let Some(i) = ["vent", "guard", "fuses", "card", "wire", "rounds"].iter().position(|m| m == n) { self.done[i] = true; } }, _ => {} } }
}
/// What the night has of it: `dark` and `lure` are the seconds left of the power cut and of the jackpot upstairs.
#[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Edge { pub guard: bool, pub told: bool, pub fuses: bool, pub card: bool, pub wire: bool, pub rounds: bool, pub dark: f32, pub lure: f32 }
pub const DARK: f32 = 16.0; pub const LURE: f32 = 26.0;
/// Where the two who walk go when the slots upstairs go off: to the lift, looking up.
pub const TO_LIFT: [V; 2] = [[58.60, 12.10, FLOOR], [58.60, 13.40, FLOOR]];
impl Edge {
    pub fn step(&mut self, dt: f32) { self.dark = (self.dark - dt).max(0.0); self.lure = (self.lure - dt).max(0.0); }
    /// The next shift comes earlier when somebody has talked.
    pub fn window(&self) -> f32 { if self.told { WINDOW - 15.0 } else { WINDOW } }
    /// In the dark a guard sees less than half as well.
    pub fn dim(&self, notice: f32) -> f32 { if self.dark > 0.0 { notice * 0.38 } else { notice } }
    pub fn cut(&mut self) -> bool { let ok = self.fuses && self.dark <= 0.0; if ok { self.fuses = false; self.dark = DARK; } ok }
    pub fn ring(&mut self) -> bool { let ok = self.wire && self.lure <= 0.0; if ok { self.wire = false; self.lure = LURE; } ok }
}
/// The nearest guard for one who knows their rounds: how far, and whether he comes nearer.
pub fn nearest(him: V, guards: &[(V, [f32; 2])]) -> Option<(f32, bool)> { guards.iter().map(|(p, l)| { let g = gap(*p, him); (g, g > 0.05 && ((him[0] - p[0]) * l[0] + (him[1] - p[1]) * l[1]) / g > 0.25) }).min_by(|a, b| a.0.total_cmp(&b.0)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn every_place_stands_alone() { for (i, a) in SPOTS.iter().enumerate() { assert!((a.look[0].hypot(a.look[1]) - 1.0).abs() < 1e-3 && a.time > 1.0 && a.ask.to_bytes().len() < 32); for b in &SPOTS[..i] { assert!(gap(a.at, b.at) > a.near + b.near || (a.at[2] - b.at[2]).abs() > 2.0, "{} {}", a.what, b.what); } assert!(alley(a.at) || above(a.at), "{}", a.what); }
        assert!(alley(OUTSIDE.0) && alley(SMOKER.0) && !alley([112.0, 7.4, 7.03]) && !alley(YARD.0) && !alley([111.0, 7.4, 4.45])); assert!(gap(OUTSIDE.0, spot(Prep::Vent).at) < spot(Prep::Vent).near); assert!(gap(SMOKER.0, spot(Prep::Guard).at) > 1.0 && gap(SMOKER.0, spot(Prep::Guard).at) < 1.6); assert!(gap(spot(Prep::Rounds).at, UPSTAIRS.1) > 2.4 && gap(spot(Prep::Wire).at, UPSTAIRS.1) > 1.15 + 0.95 - 0.1); }
    #[test] fn nothing_is_offered_before_he_has_seen_the_plan() { let mut s = Setup::default(); assert_eq!(s.near(spot(Prep::Fuses).at), None); s.on = true; for p in ALL { assert_eq!(s.near(spot(p).at), Some(p)); s.set(p); assert_eq!(s.near(spot(p).at), None); } assert_eq!(s.count(), 6); s.after(); assert_eq!((s.count(), s.has(Prep::Vent), s.on), (1, true, true)); }
    #[test] fn it_is_written_down() { let mut s = Setup { on: true, ..Setup::default() }; s.set(Prep::Card); s.set(Prep::Rounds); s.talks = true; let mut r = Setup::default(); for l in s.text().lines() { r.line(&l.split_whitespace().collect::<Vec<_>>()); } assert_eq!(s, r); let mut r = Setup::default(); for l in Setup::default().text().lines() { r.line(&l.split_whitespace().collect::<Vec<_>>()); } assert_eq!(r, Setup::default()); }
    #[test] fn some_talk() { let mut n = 0; for k in 0..600 { let mut s = Setup::default(); s.pays(k); let e = s.edge(); assert!(e.guard != e.told); if s.talks { n += 1; assert_eq!(e.window(), 75.0); } else { assert_eq!(e.window(), 90.0); } } assert!((60..150).contains(&n), "{n}"); }
    #[test] fn one_pull_each() { let mut e = Setup { on: true, done: [true; 6], talks: false }.edge(); assert_eq!(e.dim(1.0), 1.0); assert!(e.cut() && !e.cut() && e.dim(1.0) < 0.5); assert!(e.ring() && !e.ring()); for _ in 0..270 { e.step(0.1); } assert_eq!((e.dark, e.lure, e.cut(), e.ring()), (0.0, 0.0, false, false)); let mut none = Edge::default(); assert!(!none.cut() && !none.ring()); }
    #[test] fn the_two_who_walk_find_the_lift() { for to in TO_LIFT { assert!(below(to)); for w in SOLIDS { assert!(!(to[0] > w[0] - 0.2 && to[0] < w[1] + 0.2 && to[1] > w[2] - 0.2 && to[1] < w[3] + 0.2), "{to:?} {w:?}"); } for way in WAYS { for p in way { let (mut at, mut k) = (*p, 0); loop { let n = next(at, to, true); assert!(n.is_some(), "{p:?}"); at = n.unwrap(); k += 1; if at == to { break } assert!(k < 30); } } } } }
    #[test] fn who_comes_nearer() { let g = [([10.0, 0.0, 0.0], [-1.0, 0.0]), ([3.0, 0.0, 0.0], [1.0, 0.0])]; assert_eq!(nearest([0.0; 3], &g), Some((3.0, false))); assert_eq!(nearest([0.0; 3], &g[..1]), Some((10.0, true))); assert_eq!(nearest([0.0; 3], &[]), None); }
}

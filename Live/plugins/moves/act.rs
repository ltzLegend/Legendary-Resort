//! He uses something: the order of things, without the game. A short dark moment, then he is at it; now and then he does something else and goes on;
//! where there are paces he can be faster or slower; it goes on until he has had enough; another dark moment and he stands beside it again.
use crate::places::Set;
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Step { Out, Closing, Busy, /** a dark moment while he turns to the next exercise */ Between, Leaving }
/// What the game has to be told now. `Main(n)`: the loop, or pace n. `Once(n)`: one of the things between.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Do { Nothing, Enter, Main(usize), Once(usize), Leave, Done }
pub struct Act { pub step: Step, t: f32, pub pace: usize, /** how long he takes to get into the clip he is told now; 0: as usual */ pub into: f32, next: f32, turn: usize, once: Option<(usize, f32)>, dice: u64, soft: bool }
impl Default for Act { fn default() -> Self { Act { step: Step::Out, t: 0.0, pace: 0, into: 0.0, next: 0.0, turn: 0, once: None, dice: 77, soft: false } } }
pub const DARK: f32 = 0.24; const LIGHT: f32 = 0.40;
impl Act {
    pub fn on(&self) -> bool { self.step != Step::Out }
    pub fn begin(&mut self, s: &Set, seed: u64) -> bool { if self.on() { return false } *self = Act { step: Step::Closing, pace: s.first, dice: seed | 1, soft: s.soft, ..Act::default() }; true }
    fn wait(&mut self, s: &Set) -> f32 { self.dice = self.dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); s.every.0 + (s.every.1 - s.every.0) * ((self.dice >> 33) % 1000) as f32 / 1000.0 }
    /// One picture later. `over`: the clip that is played once has come to its end. `faster`: +1, -1 or 0. `enough`: he wants to stop.
    pub fn tick(&mut self, s: &Set, dt: f32, over: bool, faster: i32, enough: bool) -> Do {
        self.t += dt;
        match self.step {
            Step::Out => Do::Nothing,
            Step::Closing => if self.soft || self.t >= DARK + 0.05 { self.step = Step::Busy; self.t = 0.0; self.next = if s.beats.is_empty() { 3.0 + self.wait(s) * 0.5 } else { 1.2 }; Do::Enter } else { Do::Nothing },
            Step::Busy => {
                if enough && self.t > 0.5 { self.step = Step::Leaving; self.t = 0.0; return Do::Nothing }
                if !s.beats.is_empty() { if self.t >= self.next { let b = s.beats[self.turn % s.beats.len()]; self.turn += 1; self.pace = b.0; self.into = b.2; self.next = self.t + b.1 + b.2; return Do::Main(b.0) } return Do::Nothing }
                if faster != 0 && s.main.len() > 1 && self.t > 0.6 { let all = s.main.len() as i32; let round = !s.word.is_empty(); let n = if round { (self.pace as i32 + faster).rem_euclid(all) } else { (self.pace as i32 + faster).clamp(0, all - 1) } as usize;
                    if n != self.pace { self.pace = n; if round && !s.soft { self.step = Step::Between; self.t = 0.0; return Do::Nothing } return Do::Main(n) } }
                if s.between.is_empty() { return Do::Nothing }
                if let Some((_, since)) = self.once { if over && self.t - since > 0.6 || self.t - since > 25.0 { self.once = None; self.next = self.t + self.wait(s); return Do::Main(self.pace) } return Do::Nothing }
                if self.t >= self.next { let n = self.turn % s.between.len(); self.turn += 1; self.once = Some((n, self.t)); return Do::Once(n) }
                Do::Nothing
            }
            Step::Between => if self.t >= DARK + 0.05 { self.step = Step::Busy; self.t = 0.0; Do::Main(self.pace) } else { Do::Nothing },
            Step::Leaving => if (self.soft || self.t >= DARK + 0.05) && self.next >= 0.0 { self.next = -1.0; Do::Leave } else if self.t > DARK + 0.12 + LIGHT { *self = Act::default(); Do::Done } else { Do::Nothing },
        }
    }
    /// How dark the picture is, 0 to 1.
    pub fn dark(&self) -> f32 { if self.soft { return 0.0 } match self.step { Step::Closing | Step::Between => (self.t / DARK).clamp(0.004, 1.0), Step::Busy => (1.0 - (self.t - 0.35) / LIGHT).clamp(0.0, 1.0), Step::Leaving => if self.next >= 0.0 { (self.t / DARK).clamp(0.004, 1.0) } else { (1.0 - (self.t - DARK - 0.12) / LIGHT).clamp(0.0, 1.0) }, Step::Out => 0.0 } }
}
/// A night in his bed: it gets dark, it is eight in the morning, it gets light again and he gets up.
#[derive(Default)] pub struct Night { t: f32, turned: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Dawn { Nothing, /** the clock goes on to the morning */ Morning, /** he is awake */ Up }
impl Night {
    pub fn tick(&mut self, dt: f32) -> Dawn { self.t += dt; if self.t > 1.9 && !self.turned { self.turned = true; return Dawn::Morning } if self.t > 5.6 { return Dawn::Up } Dawn::Nothing }
    pub fn dark(&self) -> f32 { if self.t < 1.6 { self.t / 1.6 } else if self.t < 3.4 { 1.0 } else { (1.0 - (self.t - 3.4) / 1.8).max(0.0) } }
}
/// From this time of day to the next morning: hours and minutes.
pub fn till_morning(h: u32, m: u32) -> (u32, u32) { let n = (8 * 60 + 24 * 60 - (h % 24 * 60 + m % 60) - 1) % (24 * 60) + 1; (n / 60, n % 60) }
#[cfg(test)]
mod tests {
    use super::*; use crate::places::{DRINK, RUN}; const F: f32 = 1.0 / 60.0;
    #[test] fn he_drinks_now_and_then_and_gets_up() {
        let mut a = Act::default(); assert!(a.begin(&DRINK, 5) && !a.begin(&DRINK, 5)); let mut said = vec![]; let mut t = 0.0; let mut began = -1.0f32;
        while t < 70.0 && a.on() { let over = began >= 0.0 && t - began > 4.0; let d = a.tick(&DRINK, F, over, 0, t > 60.0); match d { Do::Nothing => {} Do::Once(_) => { began = t; said.push(d) } Do::Main(_) => { began = -1.0; said.push(d) } _ => said.push(d) } if (2.0..60.0).contains(&t) { assert_eq!(a.dark(), 0.0); } t += F; }
        assert_eq!(said[0], Do::Enter); assert_eq!(said[said.len() - 2..], [Do::Leave, Do::Done]); let once = said.iter().filter(|d| matches!(d, Do::Once(_))).count(); assert!((4..=8).contains(&once), "{said:?}"); assert!(said.windows(2).all(|w| !matches!(w, [Do::Once(_), Do::Once(_)])));
    }
    #[test] fn he_runs_faster_and_slower() {
        let mut a = Act::default(); a.begin(&RUN, 1); let mut said = vec![]; for i in 0..600 { let k = match i { 100 | 160 | 200 | 240 => 1, 300 | 330 => -1, _ => 0 }; let d = a.tick(&RUN, F, false, k, false); if d != Do::Nothing { said.push(d); } }
        assert_eq!(said, [Do::Enter, Do::Main(3), Do::Main(4), Do::Main(3), Do::Main(2)]); assert_eq!(a.pace, 2);
    }
    #[test] fn dances_go_round_and_nothing_goes_dark() {
        use crate::places::DANCE; let mut a = Act::default(); a.begin(&DANCE, 3); let mut said = vec![]; for i in 0..900 { let k = if i > 60 && i % 60 == 0 && i < 600 { 1 } else if i == 700 { -1 } else { 0 }; let d = a.tick(&DANCE, F, false, k, i == 800); assert_eq!(a.dark(), 0.0); if d != Do::Nothing { said.push(d); } }
        assert_eq!(said[0], Do::Enter); assert!(said.contains(&Do::Main(7)) && said.contains(&Do::Main(0)), "{said:?}"); assert_eq!(said[said.len() - 2..], [Do::Leave, Do::Done]);
    }
    #[test] fn he_lifts_and_sets_down_over_and_over() {
        use crate::places::PULL; let mut a = Act::default(); a.begin(&PULL, 3); let mut said = vec![]; let mut t = 0.0f32;
        while t < 30.0 { let d = a.tick(&PULL, F, false, if t > 5.0 { 1 } else { 0 }, false); if d != Do::Nothing { if let Do::Main(n) = d { assert!(a.into > 0.8 && n == a.pace); } said.push(d); } t += F; }
        assert_eq!(said[..5], [Do::Enter, Do::Main(0), Do::Main(1), Do::Main(0), Do::Main(1)]); assert!((11..=14).contains(&said.len()), "{}", said.len());
    }
    #[test] fn the_next_exercise_begins_in_the_dark() {
        use crate::places::MAT; let mut a = Act::default(); a.begin(&MAT, 3); let mut said = vec![]; for i in 0..900 { let d = a.tick(&MAT, F, false, if i % 180 == 179 { 1 } else { 0 }, false); if matches!(d, Do::Main(_)) { assert_eq!(a.step, Step::Busy); assert_eq!(a.dark(), 1.0); } if d != Do::Nothing { said.push(d); } }
        assert_eq!(said, [Do::Enter, Do::Main(1), Do::Main(2), Do::Main(0), Do::Main(1)]);
    }
    #[test] fn a_night_goes_by_in_the_dark() {
        assert_eq!(till_morning(23, 30), (8, 30)); assert_eq!(till_morning(2, 0), (6, 0)); assert_eq!(till_morning(8, 0), (24, 0)); assert_eq!(till_morning(8, 1), (23, 59)); assert_eq!(till_morning(7, 59), (0, 1));
        let mut n = Night::default(); let mut said = vec![]; let mut t = 0.0; while t < 8.0 { let was = n.dark(); let d = n.tick(F); if d == Dawn::Morning { assert_eq!(n.dark(), 1.0); } assert!((n.dark() - was).abs() < 0.05); if d != Dawn::Nothing { said.push(d); } if d == Dawn::Up { assert_eq!(n.dark(), 0.0); break } t += F; } assert_eq!(said, [Dawn::Morning, Dawn::Up]);
    }
    #[test] fn it_is_dark_when_he_is_moved() {
        let mut a = Act::default(); a.begin(&RUN, 1); for i in 0..400 { let d = a.tick(&RUN, F, false, 0, i > 200); if matches!(d, Do::Enter | Do::Leave) { assert_eq!(a.dark(), 1.0, "{d:?}"); } } assert!(!a.on() && a.dark() == 0.0);
    }
}

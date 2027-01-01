//! Two six-sided dice, for craps and anything else that rolls.
#![allow(dead_code)]

use crate::core_lib::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roll { pub a: u8, pub b: u8 }

impl Roll {
    pub const fn new(a: u8, b: u8) -> Roll { Roll { a, b } }
    pub const fn total(self) -> u8 { self.a + self.b }
    /// Both dice the same: a hard 4, 6, 8 or 10.
    pub const fn hard(self) -> bool { self.a == self.b }
    /// "5-3 (8)".
    pub fn write(self, out: &mut LogLine) {
        out.int(self.a as i64).text(b"-").int(self.b as i64).text(b" (").int(self.total() as i64).text(b")");
    }
    /// All 36 equally likely rolls, for exact odds in tests.
    pub fn all() -> impl Iterator<Item = Roll> { (1..=6).flat_map(|a| (1..=6).map(move |b| Roll::new(a, b))) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dice { rng: Rng }

impl Dice {
    pub const fn new(seed: u64, stream: u64) -> Dice { Dice { rng: Rng::new(seed, stream) } }
    pub fn roll(&mut self) -> Roll {
        let a = 1 + self.rng.below(6) as u8;
        let b = 1 + self.rng.below(6) as u8;
        Roll::new(a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_roll_once_and_fair_dice() {
        assert_eq!(Roll::all().count(), 36);
        assert_eq!(Roll::all().filter(|r| r.total() == 7).count(), 6);
        assert_eq!(Roll::all().filter(|r| r.hard()).count(), 6);
        let mut d = Dice::new(12, 3);
        let mut sums = [0u32; 13];
        let n = 360_000;
        for _ in 0..n { let r = d.roll(); assert!((1..=6).contains(&r.a) && (1..=6).contains(&r.b)); sums[r.total() as usize] += 1; }
        // Chi-squared, 10 degrees of freedom: 99.9% of fair dice score under 29.6.
        let ways = |s: usize| 6 - (s as i32 - 7).abs();
        let chi: f64 = (2..=12).map(|s| { let e = n as f64 * ways(s) as f64 / 36.; (sums[s] as f64 - e).powi(2) / e }).sum();
        assert!(chi < 29.6, "chi-squared {chi}");
        let mut l = LogLine::new();
        Roll::new(5, 3).write(&mut l);
        assert_eq!(l.bytes(), b"5-3 (8)");
    }
}

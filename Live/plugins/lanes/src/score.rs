//! Ten frames of bowling: what fell, what it counts, what stands on the board. No game in here.
/// One player's card: how many fell with each ball, in order.
#[derive(Clone, Debug, Default, PartialEq)] pub struct Card { pub rolls: Vec<u8> }
/// Where the next ball belongs: frame (0 to 9), which ball of it.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Next { pub frame: usize, pub ball: usize, /** the ten stand fresh for it */ pub fresh: bool }
/// What the ball just thrown was.
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Call { Strike, Spare, Gutter, Open(u8) }
impl Card {
    /// The balls of every frame: (first roll, how many so far).
    fn frames(&self) -> Vec<(usize, usize)> { let mut v = vec![]; let mut i = 0; let n = self.rolls.len(); for f in 0..10 { if i >= n { break } let k = if f == 9 { n - i } else if self.rolls[i] == 10 { 1 } else { 2.min(n - i) }; v.push((i, k)); i += k; } v }
    pub fn next(&self) -> Option<Next> {
        let v = self.frames(); let Some(&(i, k)) = v.last() else { return Some(Next { frame: 0, ball: 0, fresh: true }) }; let f = v.len() - 1; let r = &self.rolls[i..i + k];
        if f < 9 { return Some(if k == 1 && r[0] < 10 { Next { frame: f, ball: 1, fresh: false } } else { Next { frame: f + 1, ball: 0, fresh: true } }) }
        match r { [10] => Some(Next { frame: 9, ball: 1, fresh: true }), [_] => Some(Next { frame: 9, ball: 1, fresh: false }), [10, 10] => Some(Next { frame: 9, ball: 2, fresh: true }), [10, _] => Some(Next { frame: 9, ball: 2, fresh: false }), [a, b] if a + b == 10 => Some(Next { frame: 9, ball: 2, fresh: true }), _ => None }
    }
    pub fn over(&self) -> bool { self.next().is_none() }
    /// Adds a ball; what it was.
    pub fn roll(&mut self, down: u8, gutter: bool) -> Call { let n = self.next(); let before = n.filter(|n| !n.fresh).and_then(|_| self.rolls.last().copied()).unwrap_or(0); let d = down.min(10 - before); self.rolls.push(d); if n.is_some_and(|n| n.fresh) && d == 10 { Call::Strike } else if before + d == 10 { Call::Spare } else if gutter && d == 0 { Call::Gutter } else { Call::Open(d) } }
    /// Strikes in a row up to now.
    pub fn row(&self) -> usize { let v = self.frames(); let mut n = 0; for (f, &(i, k)) in v.iter().enumerate().rev() { let r = &self.rolls[i..i + k]; if f == 9 { let t = r.iter().rev().take_while(|x| **x == 10).count(); n += t; if t < r.len() { return n } } else if r[0] == 10 { n += 1; } else { return n } } n }
    /// The running total after every frame that can be counted already.
    pub fn totals(&self) -> [Option<u16>; 10] { let v = self.frames(); let mut o = [None; 10]; let mut sum = 0u16; let r = |i: usize| self.rolls.get(i).map(|x| *x as u16);
        for (f, &(i, k)) in v.iter().enumerate() { let s = if f == 9 { if self.over() { Some(self.rolls[i..].iter().map(|x| *x as u16).sum()) } else { None } } else if self.rolls[i] == 10 { r(i + 1).zip(r(i + 2)).map(|(a, b)| 10 + a + b) } else if k == 2 { let two = (self.rolls[i] + self.rolls[i + 1]) as u16; if two == 10 { r(i + 2).map(|a| 10 + a) } else { Some(two) } } else { None }; let Some(s) = s else { break }; sum += s; o[f] = Some(sum); } o }
    /// What is on the board now: the last total, and what fell since.
    pub fn now(&self) -> u16 { let t = self.totals(); let done = t.iter().filter(|x| x.is_some()).count(); let v = self.frames(); let base = if done > 0 { t[done - 1].unwrap_or(0) } else { 0 }; base + v.get(done).map_or(0, |&(i, _)| self.rolls[i..].iter().map(|x| *x as u16).sum::<u16>()) }
    /// The signs of all frames begun so far.
    pub fn frames_shown(&self) -> Vec<String> { (0..self.frames().len()).map(|f| self.marks(f)).collect() }
    /// The signs of a frame: X, /, -, a figure.
    pub fn marks(&self, f: usize) -> String { let Some(&(i, k)) = self.frames().get(f) else { return String::new() }; let r = &self.rolls[i..i + k]; let mut s = String::new(); let mut left = 10; for &d in r { if left == 10 && d == 10 { s.push('X'); } else if d == left { s.push('/'); left = 10; continue } else { s.push(if d == 0 { '-' } else { (b'0' + d) as char }); left -= d; continue } } s }
}
/// Pins left that stand apart, the first one gone: a split.
pub fn split(up: &[bool; 10]) -> bool {
    const NEAR: [&[usize]; 10] = [&[1, 2], &[0, 2, 3, 4], &[0, 1, 4, 5], &[1, 4, 6, 7], &[1, 2, 3, 5, 7, 8], &[2, 4, 8, 9], &[3, 7], &[3, 4, 6, 8], &[4, 5, 7, 9], &[5, 8]]; if up[0] { return false } let n = up.iter().filter(|x| **x).count(); if n < 2 || n > 5 { return false }
    let first = up.iter().position(|x| *x).unwrap_or(0); let mut seen = [false; 10]; let mut todo = vec![first]; while let Some(i) = todo.pop() { if seen[i] { continue } seen[i] = true; for &j in NEAR[i] { if up[j] { todo.push(j); } } } (0..10).any(|i| up[i] && !seen[i])
}
#[cfg(test)] mod tests { use super::*; fn card(r: &[u8]) -> Card { let mut c = Card::default(); for &d in r { assert!(!c.over()); c.roll(d, false); } c }
    #[test] fn a_perfect_game() { let c = card(&[10; 12]); assert!(c.over()); assert_eq!(c.now(), 300); assert_eq!(c.row(), 12); assert_eq!(c.marks(9), "XXX"); assert_eq!(c.totals()[0], Some(30)); }
    #[test] fn spares_and_opens() { let c = card(&[5; 21]); assert!(c.over()); assert_eq!(c.now(), 150); assert_eq!(c.marks(0), "5/"); assert_eq!(c.marks(9), "5/5"); let c = card(&[9, 0].repeat(10)); assert_eq!(c.now(), 90); assert!(c.over()); assert_eq!(c.marks(3), "9-"); }
    #[test] fn a_real_card() { let c = card(&[10, 7, 3, 9, 0, 10, 0, 8, 8, 2, 0, 6, 10, 10, 10, 8, 1]); assert!(c.over()); assert_eq!(c.now(), 167); assert_eq!(c.totals()[0], Some(20)); assert_eq!(c.marks(1), "7/"); assert_eq!(c.marks(6), "-6"); assert_eq!(c.marks(9), "X81"); }
    #[test] fn whose_turn() { let mut c = Card::default(); assert_eq!(c.next(), Some(Next { frame: 0, ball: 0, fresh: true })); assert_eq!(c.roll(10, false), Call::Strike); assert_eq!(c.next().unwrap().frame, 1); assert_eq!(c.roll(4, false), Call::Open(4)); assert_eq!(c.next(), Some(Next { frame: 1, ball: 1, fresh: false })); assert_eq!(c.roll(6, false), Call::Spare); assert_eq!(c.roll(0, true), Call::Gutter); assert_eq!(c.now(), 30); let c = card(&[[0u8; 18].as_slice(), &[3, 7]].concat()); assert_eq!(c.next(), Some(Next { frame: 9, ball: 2, fresh: true })); let c = card(&[[0u8; 18].as_slice(), &[10, 4]].concat()); assert_eq!(c.next(), Some(Next { frame: 9, ball: 2, fresh: false })); let c = card(&[[0u8; 18].as_slice(), &[3, 4]].concat()); assert!(c.over()); }
    #[test] fn splits() { let up = |l: &[usize]| { let mut u = [false; 10]; for i in l { u[i - 1] = true; } u }; assert!(split(&up(&[7, 10]))); assert!(split(&up(&[4, 6, 7, 10]))); assert!(split(&up(&[5, 7]))); assert!(!split(&up(&[1, 7, 10]))); assert!(!split(&up(&[3, 6, 10]))); assert!(!split(&up(&[2, 4, 5, 8]))); assert!(!split(&up(&[10]))); }
}

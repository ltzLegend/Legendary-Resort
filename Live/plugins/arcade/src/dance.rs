//! Beatweave: arrows climb to the band, the feet meet them on the beat. Columns from his left: left, up, down, right. No game in here.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Song { pub name: &'static str, pub file: &'static str, pub beat: f32, pub first: f32, pub long: f32, pub easy: &'static [(f32, u8)], pub hard: &'static [(f32, u8)] }
/// How long an arrow climbs, and how near the beat a step has to be: perfect, good, late.
pub const CLIMB: f32 = 1.417; pub const NEAR: [f32; 3] = [0.060, 0.115, 0.175];
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Word { Perfect, Good, Okay, Miss }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Heard { Step(Word, u8), Cheer, Over }
#[derive(Clone, Copy, PartialEq, Debug)] enum State { Comes, Done, Missed }
#[derive(Clone, Debug)] pub struct Floor { pub song: Song, pub hard: bool, notes: Vec<(f32, u8, State)>, /** seconds of the song; it begins before 0 */ pub t: f32, pub score: u32, pub chain: u32, pub most: u32, pub count: [u32; 4], pub word: Option<(Word, f32)>, pub life: f32, pub over: bool, was: [bool; 4], /** where the feet are: a column, or 4 the middle; and since when */ pub feet: [(u8, f32); 2], last: usize, pub pads: [f32; 4] }
impl Floor {
    pub fn new(song: Song, hard: bool) -> Floor { let n = if hard { song.hard } else { song.easy }; Floor { song, hard, notes: n.iter().map(|q| (q.0, q.1, State::Comes)).collect(), t: -2.2, score: 0, chain: 0, most: 0, count: [0; 4], word: None, life: 0.6, over: false, was: [true; 4], feet: [(4, 9.0), (4, 9.0)], last: 1, pads: [9.0; 4] } }
    /// The arrows on the board: (column, how high from 0 at the bottom to 1 in the band).
    pub fn board(&self) -> impl Iterator<Item = (u8, f32)> + '_ { self.notes.iter().filter(|n| n.2 == State::Comes).map(|n| (n.1, 1.0 - (n.0 - self.t) / CLIMB)).filter(|n| n.1 > 0.0 && n.1 < 1.16) }
    pub fn steps(&self) -> usize { self.notes.len() }
    fn tell(&mut self, w: Word, c: u8, hear: &mut impl FnMut(Heard)) { self.word = Some((w, 0.0)); self.count[w as usize] += 1; match w { Word::Miss => { if self.chain > 0 { self.chain = 0; } self.life = (self.life - if self.hard { 0.055 } else { 0.035 }).max(0.0); } _ => { self.chain += 1; self.most = self.most.max(self.chain); let k = 1 + self.chain / 20; self.score += [300, 180, 80, 0][w as usize] * k.min(4); self.life = (self.life + [0.025, 0.012, 0.0, 0.0][w as usize]).min(1.0); if self.chain % 25 == 0 { hear(Heard::Cheer); } } } hear(Heard::Step(w, c)); }
    /// `now`: how far the song is, if the host knows better than the clock.
    pub fn step(&mut self, dt: f32, pads: [bool; 4], now: Option<f32>, mut hear: impl FnMut(Heard)) {
        self.t = now.unwrap_or(self.t + dt); if let Some(w) = &mut self.word { w.1 += dt; } for f in &mut self.feet { f.1 += dt; } for p in &mut self.pads { *p += dt; }
        for c in 0..4u8 { let i = c as usize; let hit = pads[i] && !self.was[i]; self.was[i] = pads[i]; if !hit || self.over { continue } self.pads[i] = 0.0;
            // which foot: the left one on the left, the right one on the right, else the one that did not step last
            let foot = match c { 0 => if self.feet[1].0 == 0 || self.last == 0 && self.feet[0].1 < 0.12 { 1 } else { 0 }, 3 => if self.last == 1 && self.feet[1].1 < 0.12 { 0 } else { 1 }, _ => 1 - self.last }; self.feet[foot] = (c, 0.0); self.last = foot;
            let t = self.t; let near = self.notes.iter_mut().filter(|n| n.2 == State::Comes && n.1 == c).map(|n| ((n.0 - t).abs(), n)).min_by(|a, b| a.0.total_cmp(&b.0)); if let Some((d, n)) = near { if d < NEAR[2] { n.2 = State::Done; let w = if d < NEAR[0] { Word::Perfect } else if d < NEAR[1] { Word::Good } else { Word::Okay }; self.tell(w, c, &mut hear); } } }
        let t = self.t; let late: Vec<u8> = self.notes.iter_mut().filter(|n| n.2 == State::Comes && t - n.0 > NEAR[2]).map(|n| { n.2 = State::Missed; n.1 }).collect(); for c in late { self.tell(Word::Miss, c, &mut hear); }
        if !self.over && self.t > self.song.long { self.over = true; hear(Heard::Over); }
    }
    pub fn grade(&self) -> &'static str { let n = self.count.iter().sum::<u32>().max(1) as f32; let k = (self.count[0] as f32 + self.count[1] as f32 * 0.7 + self.count[2] as f32 * 0.3) / n; if k > 0.95 { "S" } else if k > 0.85 { "A" } else if k > 0.70 { "B" } else if k > 0.50 { "C" } else { "D" } }
    /// What somebody who knows it would press now.
    pub fn sure(&self, late: f32) -> [bool; 4] { let mut p = [false; 4]; for n in &self.notes { if n.2 == State::Comes && self.t >= n.0 + late { p[n.1 as usize] = !self.was[n.1 as usize]; } } p }
}
#[cfg(test)] mod tests { use super::*;
    static N: [(f32, u8); 60] = { let mut o = [(0.0, 0); 60]; let mut i = 0; while i < 60 { o[i] = (1.0 + i as f32 * 0.5, (i * 7 % 4) as u8); i += 1; } o };
    const S: Song = Song { name: "Test", file: "", beat: 0.5, first: 0.0, long: 33.0, easy: &N, hard: &N };
    #[test] fn whoever_knows_it_wins() { let mut f = Floor::new(S, false); while !f.over { let p = f.sure(0.0); f.step(1.0 / 60.0, p, None, |_| {}); assert!(f.board().all(|b| b.0 < 4)); } println!("{} points, {:?}, chain {}, {}", f.score, f.count, f.most, f.grade()); assert!(f.count[0] == 60 && f.most == 60 && f.grade() == "S"); let mut f = Floor::new(S, true); while !f.over { let p = f.sure(0.07); f.step(1.0 / 60.0, p, None, |_| {}); } assert!(f.count[1] == 60, "{:?} {}", f.count, f.grade()); }
    #[test] fn whoever_stands_still_misses() { let mut f = Floor::new(S, false); while !f.over { f.step(1.0 / 60.0, [false; 4], None, |_| {}); } assert!(f.count[3] == 60 && f.score == 0 && f.life == 0.0 && f.grade() == "D"); }
}

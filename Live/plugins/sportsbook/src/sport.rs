//! The games on the big screen and the bets on them. Twenty-four fixtures of invented teams with their lines (odds.json of Sportsbook-86); every game is drawn once, when it begins, in
//! such a way that the lines are fair but for the house's share, and then told score by score in about two minutes. Nothing here knows the game it runs in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Sport { Football, Basketball, Baseball, Hockey }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Side { pub name: &'static str, pub spread: f32, pub spread_price: i32, pub money: i32 }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Game { pub sport: Sport, pub a: Side, pub b: Side, pub total: f32, pub over: i32, pub under: i32 }
include!("fixtures.in");
impl Sport {
    pub fn name(self) -> &'static str { match self { Sport::Football => "Football", Sport::Basketball => "Basketball", Sport::Baseball => "Baseball", Sport::Hockey => "Hockey" } }
    /// Periods, seconds of ours each, seconds of rest between them.
    pub fn shape(self) -> (u32, f32, f32) { match self { Sport::Football => (4, 28.0, 4.0), Sport::Basketball => (4, 27.0, 4.0), Sport::Baseball => (9, 11.0, 1.2), Sport::Hockey => (3, 34.0, 4.0) } }
    /// Which picture of the big screen: football, basketball, baseball, hockey.
    pub fn picture(self) -> usize { self as usize }
}
#[derive(Clone, Copy, Debug)] pub struct Dice(pub u64);
impl Dice {
    pub fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; if self.0 == 0 { self.0 = 0x9E37_79B9_7F4A_7C15; } self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11 }
    pub fn unit(&mut self) -> f32 { (self.next() % 1_000_003) as f32 / 1_000_003.0 }
    pub fn below(&mut self, n: usize) -> usize { (self.next() % n.max(1) as u64) as usize }
    fn bell(&mut self) -> f32 { let mut s = 0.0; for _ in 0..6 { s += self.unit(); } (s - 3.0) * 1.414 }
}
/// The chance a price stands for, the house's share still in it.
pub fn implied(price: i32) -> f32 { if price > 0 { 100.0 / (price as f32 + 100.0) } else { -price as f32 / (-price as f32 + 100.0) } }
fn fair(p: i32, q: i32) -> f32 { let (p, q) = (implied(p), implied(q)); p / (p + q) }
/// The final score, drawn so that the money line, the spread and the total each come out as often as their prices say (without the house's share).
pub fn draw(g: &Game, r: &mut Dice) -> (u32, u32) {
    let win = fair(g.a.money, g.b.money); let cover = fair(g.a.spread_price, g.b.spread_price); let over = fair(g.over, g.under);
    // what comes out for the three lines is settled first, once; the figures are drawn until they fit it
    let gives = g.a.spread < 0.0; let line = g.a.spread.abs(); let (fav_wins, fav_covers) = if gives { (win, cover) } else { (1.0 - win, 1.0 - cover) }; let need = line.floor() as i32 + 1; let u = r.unit(); let up = r.unit() < over;
    for k in 0..4000 {
        // by how much A wins; whoever gives points has to win by more than that
        let tail = |r: &mut Dice| -> i32 { match g.sport { Sport::Football => [0, 0, 1, 3, 4, 4, 7, 7, 8, 11, 14, 14, 18, 21][r.below(14)], Sport::Basketball => (r.bell().abs() * 8.0) as i32, Sport::Baseball => { let mut n = 0; while r.unit() < 0.52 && n < 9 { n += 1; } n } Sport::Hockey => { let mut n = 0; while r.unit() < 0.42 && n < 5 { n += 1; } n } } };
        let m = if u < fav_covers.min(fav_wins) { need + tail(r) } else if u < fav_wins { 1 + r.below((need - 1).max(1) as usize) as i32 } else { -1 - tail(r) }; let m = if gives { m } else { -m };
        // the total on its side of the line, even or odd as the margin asks
        let wide = match g.sport { Sport::Football => 9.0, Sport::Basketball => 13.0, Sport::Baseball => 2.8, Sport::Hockey => 1.7 }; let off = (r.bell().abs() * wide) as i32; let mut t = if up { g.total.ceil() as i32 + off } else { g.total.floor() as i32 - off }; if k > 3000 { t = if up { g.total.ceil() as i32 } else { g.total.floor() as i32 } }
        if (t - m).rem_euclid(2) != 0 { t += if up { 1 } else { -1 }; } if t < m.abs() { continue }
        let (a, b) = ((t + m) / 2, (t - m) / 2); if g.sport == Sport::Football && (parts(a as u32, &mut Dice(1)).is_none() || parts(b as u32, &mut Dice(1)).is_none()) { continue }
        return (a as u32, b as u32);
    }
    (3, 0)
}
/// Touchdowns, field goals and the rare rest that make up a football score.
fn parts(n: u32, r: &mut Dice) -> Option<Vec<u32>> {
    if n == 0 { return Some(vec![]) } let mut all = vec![];
    for seven in 0..=n / 7 { for three in 0..=(n - 7 * seven) / 3 { let rest = n - 7 * seven - 3 * three; match rest { 0 => all.push((seven, three, 0)), 6 | 8 => all.push((seven, three, rest)), _ => {} } } }
    all.retain(|q| q.1 <= 5 + n / 20); if all.is_empty() { return None } let q = all[r.below(all.len())]; let mut v = vec![7; q.0 as usize]; v.extend(vec![3; q.1 as usize]); if q.2 > 0 { v.push(q.2); } Some(v)
}
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Event { pub at: f32, pub a: bool, pub points: u32 }
/// The game as it will be told: every score with its moment, seconds from the start without the rests.
pub fn story(g: &Game, end: (u32, u32), r: &mut Dice) -> Vec<Event> {
    let (n, long, _) = g.sport.shape(); let all = n as f32 * long; let mut v = vec![];
    for (a, mut left) in [(true, end.0), (false, end.1)] { let list = match g.sport {
            Sport::Football => parts(left, r).unwrap_or_default(),
            Sport::Basketball => { let mut l = vec![]; while left > 0 { let k = match r.below(20) { 0..=2 => 1, 3..=13 => 2, _ => 3 }.min(left); l.push(k); left -= k; } l }
            Sport::Baseball => { let mut l = vec![]; while left > 0 { let k = [1, 1, 1, 2, 2, 3, 4][r.below(7)].min(left); l.push(k); left -= k; } l }
            Sport::Hockey => vec![1; left as usize] };
        for p in list { v.push(Event { at: 1.5 + r.unit() * (all - 3.0), a, points: p }); } }
    v.sort_by(|x, y| x.at.total_cmp(&y.at)); v
}
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Phase { /** the teams come out */ Soon, Play, Rest, Final }
#[derive(Clone, Debug)] pub struct Live { pub game: usize, pub a: u32, pub b: u32, pub period: u32, pub phase: Phase, pub end: (u32, u32), t: f32, clock: f32, next: usize, story: Vec<Event>, pub hurry: bool }
/// What just happened, for the noise in the room.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum News { Begins, Score(bool, u32), Pause, Goes, Over }
pub const SOON: f32 = 9.0; pub const HOLD: f32 = 11.0;
impl Live {
    pub fn new(game: usize, r: &mut Dice) -> Live { let g = &GAMES[game]; let end = draw(g, r); Live { game, a: 0, b: 0, period: 1, phase: Phase::Soon, end, t: 0.0, clock: 0.0, next: 0, story: story(g, end, r), hurry: false } }
    /// Seconds until the last whistle, about.
    pub fn left(&self) -> f32 { let (n, long, rest) = GAMES[self.game].sport.shape(); match self.phase { Phase::Final => 0.0, _ => (n as f32 * long - self.clock).max(0.0) + (n - self.period.min(n)) as f32 * rest + if self.phase == Phase::Soon { SOON - self.t } else { 0.0 } } }
    /// Goes on by `dt` seconds. True when the next game may begin.
    pub fn step(&mut self, dt: f32, news: &mut Vec<News>) -> bool {
        let (n, long, rest) = GAMES[self.game].sport.shape(); let dt = if self.hurry && self.phase != Phase::Final && self.left() > 14.0 { dt * 5.0 } else { dt }; self.t += dt;
        match self.phase {
            Phase::Soon => if self.t >= SOON { self.t = 0.0; self.phase = Phase::Play; news.push(News::Begins); },
            Phase::Play => { self.clock += dt; while self.next < self.story.len() && self.story[self.next].at <= self.clock { let e = self.story[self.next]; self.next += 1; if e.a { self.a += e.points } else { self.b += e.points } news.push(News::Score(e.a, e.points)); }
                if self.clock >= self.period as f32 * long { self.t = 0.0; if self.period >= n { self.a = self.end.0; self.b = self.end.1; self.phase = Phase::Final; news.push(News::Over); } else { self.phase = Phase::Rest; news.push(News::Pause); } } }
            Phase::Rest => if self.t >= rest { self.t = 0.0; self.period += 1; self.phase = Phase::Play; news.push(News::Goes); },
            Phase::Final => return self.t >= HOLD }
        false
    }
}
// ---- the bets
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Pick { SpreadA, SpreadB, MoneyA, MoneyB, Over, Under }
pub const PICKS: [Pick; 6] = [Pick::SpreadA, Pick::SpreadB, Pick::MoneyA, Pick::MoneyB, Pick::Over, Pick::Under];
pub const STAKES: [u64; 9] = [25, 50, 100, 250, 500, 1000, 2500, 5000, 10000];
pub fn signed(v: f32) -> String { if v.fract() == 0.0 { format!("{v:+.0}") } else { format!("{v:+.1}") } }
impl Pick {
    pub fn price(self, g: &Game) -> i32 { match self { Pick::SpreadA => g.a.spread_price, Pick::SpreadB => g.b.spread_price, Pick::MoneyA => g.a.money, Pick::MoneyB => g.b.money, Pick::Over => g.over, Pick::Under => g.under } }
    pub fn words(self, g: &Game) -> String { match self { Pick::SpreadA => format!("{} {}", g.a.name, signed(g.a.spread)), Pick::SpreadB => format!("{} {}", g.b.name, signed(g.b.spread)), Pick::MoneyA => format!("{} to win", g.a.name), Pick::MoneyB => format!("{} to win", g.b.name), Pick::Over => format!("Over {:.1}", g.total), Pick::Under => format!("Under {:.1}", g.total) } }
    /// Has it won? The lines all end in a half, so nothing is ever even; if one did not, the stake comes back (None).
    pub fn wins(self, g: &Game, a: u32, b: u32) -> Option<bool> { let (a, b) = (a as f32, b as f32); let v = match self { Pick::SpreadA => a + g.a.spread - b, Pick::SpreadB => b + g.b.spread - a, Pick::MoneyA => a - b, Pick::MoneyB => b - a, Pick::Over => a + b - g.total, Pick::Under => g.total - a - b }; if v == 0.0 { None } else { Some(v > 0.0) } }
}
/// What a stake wins at a price, in cents, without the stake itself.
pub fn winnings(cents: u64, price: i32) -> u64 { if price > 0 { cents * price as u64 / 100 } else { cents * 100 / (-price) as u64 } }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Fate { Open, /** cents to be paid at the window */ Pays(u64), Lost }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Ticket { pub no: u32, pub game: usize, pub pick: Pick, pub cents: u64, pub price: i32, pub fate: Fate }
impl Ticket { pub fn settle(&mut self, end: (u32, u32)) { if self.fate != Fate::Open { return } self.fate = match self.pick.wins(&GAMES[self.game], end.0, end.1) { Some(true) => Fate::Pays(self.cents + winnings(self.cents, self.price)), Some(false) => Fate::Lost, None => Fate::Pays(self.cents) }; } }
pub const MOST: usize = 12;
/// "$1,250.50", without the cents when there are none.
pub fn dollars(cents: u64) -> String { let mut s = (cents / 100).to_string(); let mut i = s.len(); while i > 3 { i -= 3; s.insert(i, ','); } if cents % 100 == 0 { format!("${s}") } else { format!("${s}.{:02}", cents % 100) } }
/// The evening: which game is on, which comes next, his tickets.
#[derive(Clone, Debug)] pub struct Book { pub live: Live, pub tickets: Vec<Ticket>, pub no: u32, order: Vec<usize>, at: usize, dice: Dice, pub played: u32, /** the last results, newest first */ pub results: Vec<(usize, u32, u32)> }
impl Book {
    pub fn new(seed: u64) -> Book { let mut dice = Dice(seed | 1); for _ in 0..9 { dice.next(); } let mut order: Vec<usize> = (0..24).collect(); for i in (1..24).rev() { order.swap(i, dice.below(i + 1)); } let live = Live::new(order[0], &mut dice); Book { live, tickets: vec![], no: 0, order, at: 1, dice, played: 0, results: vec![] } }
    /// The game after this one: the first he has money on, else the next of the evening.
    pub fn next(&self) -> usize { if let Some(t) = self.tickets.iter().find(|t| t.fate == Fate::Open && t.game != self.live.game) { return t.game } let mut k = self.at; while self.order[k % 24] == self.live.game { k += 1; } self.order[k % 24] }
    /// Bets are taken until the teams are on the field.
    pub fn open(&self, game: usize) -> bool { game != self.live.game || self.live.phase == Phase::Soon }
    pub fn bet(&mut self, game: usize, pick: Pick, cents: u64) -> Option<u32> { if !self.open(game) || self.tickets.len() >= MOST || cents == 0 { return None } self.no += 1; self.tickets.push(Ticket { no: self.no, game, pick, cents, price: pick.price(&GAMES[game]), fate: Fate::Open }); self.live.hurry = !self.tickets.iter().any(|t| t.fate == Fate::Open && t.game == self.live.game); Some(self.no) }
    /// Goes on by dt; what happened in `news`; the tickets that were settled now.
    pub fn step(&mut self, dt: f32, news: &mut Vec<News>) -> Vec<Ticket> {
        let was = self.live.phase; let over = self.live.step(dt, news); let mut out = vec![];
        if self.live.phase == Phase::Final && was != Phase::Final { let l = &self.live; self.results.insert(0, (l.game, l.a, l.b)); self.results.truncate(8); self.played += 1; for t in self.tickets.iter_mut().filter(|t| t.game == l.game && t.fate == Fate::Open) { t.settle(l.end); out.push(*t); } self.tickets.retain(|t| t.fate != Fate::Lost); }
        if over { let g = self.next(); if self.order[self.at % 24] == g { self.at += 1; } self.live = Live::new(g, &mut self.dice); let mine = self.tickets.iter().any(|t| t.fate == Fate::Open && t.game == g); self.live.hurry = !mine && self.tickets.iter().any(|t| t.fate == Fate::Open); }
        out
    }
    pub fn owed(&self) -> u64 { self.tickets.iter().map(|t| if let Fate::Pays(c) = t.fate { c } else { 0 }).sum() }
    pub fn paid(&mut self) { self.tickets.retain(|t| !matches!(t.fate, Fate::Pays(_))); }
    /// Open tickets and those not yet cashed, a line each, for the next evening.
    pub fn keep(&self) -> String { let mut s = String::from("# Tickets of THE BOARD, the sportsbook of the Legendary resort: number, fixture, bet, cents, price, what it pays (0: the game is still to come).\r\n"); s += &format!("last {}\r\n", self.no); for t in &self.tickets { let pay = match t.fate { Fate::Open => 0, Fate::Pays(c) => c, Fate::Lost => continue }; s += &format!("ticket {} {} {} {} {} {}\r\n", t.no, t.game + 1, PICKS.iter().position(|p| *p == t.pick).unwrap_or(0), t.cents, t.price, pay); } s }
    pub fn load(&mut self, s: &str) { for l in s.lines() { let w: Vec<&str> = l.split_whitespace().collect(); if w.first() == Some(&"last") { self.no = w.get(1).and_then(|v| v.parse().ok()).unwrap_or(0); } if w.first() != Some(&"ticket") || w.len() < 7 { continue } let n: Vec<i64> = w[1..7].iter().filter_map(|v| v.parse().ok()).collect(); if n.len() < 6 || !(1..=24).contains(&n[1]) || !(0..6).contains(&n[2]) || !(1..=1_000_000).contains(&n[3]) || n[4].abs() < 100 || n[4].abs() > 2000 || self.tickets.len() >= MOST { continue }
            let (game, pick, cents, price) = (n[1] as usize - 1, PICKS[n[2] as usize], n[3] as u64, n[4] as i32); let most = cents + winnings(cents, price); let fate = if n[5] > 0 { Fate::Pays((n[5] as u64).min(most)) } else { Fate::Open }; self.tickets.push(Ticket { no: n[0] as u32, game, pick, cents, price, fate }); } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn the_lines_are_fair_but_for_the_houses_share() {
        let mut r = Dice(12345); let (mut worst, mut best) = (0.0f32, -1.0f32);
        for g in &GAMES { const N: usize = 40000; let mut won = [0u32; 6]; for _ in 0..N { let (a, b) = draw(g, &mut r); assert!(a != b, "a tie"); for (i, p) in PICKS.iter().enumerate() { won[i] += (p.wins(g, a, b) == Some(true)) as u32; } }
            for (i, p) in PICKS.iter().enumerate() { let q = won[i] as f32 / N as f32; let price = p.price(g); let ev = q * winnings(10000, price) as f32 / 10000.0 - (1.0 - q); worst = worst.min(ev); best = best.max(ev); assert!((-0.12..-0.005).contains(&ev), "{} v {}: {:?} {price} wins {q:.3}, he gets {ev:.3}", g.a.name, g.b.name, p); } }
        println!("what a bet brings him on the average: from {worst:.3} to {best:.3}");
    }
    #[test] fn every_story_ends_as_it_was_drawn() { let mut r = Dice(99); for k in 0..2400 { let g = &GAMES[k % 24]; let e = draw(g, &mut r); let s = story(g, e, &mut r); let sum = |a: bool| s.iter().filter(|x| x.a == a).map(|x| x.points).sum::<u32>(); assert_eq!((sum(true), sum(false)), e); if g.sport == Sport::Football { assert!(s.iter().all(|x| [3, 6, 7, 8].contains(&x.points))); } assert!(e.0 < 300 && e.1 < 300); } }
    #[test] fn a_game_is_told_in_two_minutes() { let mut r = Dice(5); for k in 0..48 { let mut l = Live::new(k % 24, &mut r); let mut t = 0.0; let mut n = vec![]; while !l.step(0.05, &mut n) { t += 0.05; assert!(t < 200.0); assert!(l.period <= 9); } assert_eq!((l.a, l.b), l.end); assert!((100.0..160.0).contains(&t), "{t} {:?}", GAMES[k % 24].sport); assert_eq!(n.iter().filter(|x| **x == News::Over).count(), 1); assert_eq!(n.iter().filter(|x| **x == News::Begins).count(), 1); } }
    #[test] fn his_game_comes_next_and_pays() {
        let mut b = Book::new(7); let mut n = vec![]; for _ in 0..400 { b.step(0.05, &mut n); } let g = (b.live.game + 5) % 24; assert!(b.bet(g, Pick::MoneyA, 10_000).is_some()); assert!(b.live.hurry); assert_eq!(b.next(), g); let mut t = 0.0; while b.live.game != g { b.step(0.05, &mut n); t += 0.05; assert!(t < 60.0, "{t}"); }
        assert!(b.bet(g, Pick::Over, 5_000).is_some()); while b.live.phase == Phase::Soon { b.step(0.05, &mut n); } assert!(b.bet(g, Pick::Under, 5_000).is_none(), "the game has begun"); let mut paid = vec![]; while paid.is_empty() { paid = b.step(0.05, &mut n); } assert_eq!(paid.len(), 2);
        let end = b.live.end; for t in &paid { let w = t.pick.wins(&GAMES[g], end.0, end.1).unwrap(); assert_eq!(matches!(t.fate, Fate::Pays(_)), w); } let owed = b.owed(); let mut c = Book::new(3); c.load(&b.keep()); assert_eq!(c.owed(), owed); assert_eq!(c.no, b.no); b.paid(); assert_eq!(b.owed(), 0);
    }
    #[test] fn money_is_written_as_people_do() { assert_eq!(dollars(125_050), "$1,250.50"); assert_eq!(dollars(100_000_000), "$1,000,000"); assert_eq!(winnings(10_000, -110), 9090); assert_eq!(winnings(10_000, 120), 12_000); assert_eq!(signed(-2.5), "-2.5"); assert_eq!(signed(3.0), "+3"); }
    #[test] fn a_broken_file_gives_nothing_away() { let mut b = Book::new(3); b.load("ticket 1 1 0 100 -110 999999999\nticket 2 99 0 100 -110 0\nticket x\nticket 3 1 9 100 -110 0\nticket 4 2 1 100 5 0\n"); assert_eq!(b.tickets.len(), 1); assert_eq!(b.owed(), 190); }
}

//! He picks a game, a bet and a stake at the window: what the buttons do and what stands small at the lower right. No game in here.
use crate::{hud_rows::*, sport::*};
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Key { Up, Down, Left, Right, Less, More, Yes, Back }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Order { /** take this many cents, then print the ticket */ Bet { game: usize, pick: Pick, cents: u64 }, Done }
#[derive(Clone, Debug)] pub struct Desk { pub k: usize, pub game: usize, pub pick: usize, pub stake: usize, note: Option<(String, u32, f32)>, /** the money is on its way */ pub wait: bool }
impl Desk {
    pub fn new(k: usize, b: &Book, last: Option<(usize, usize, usize)>) -> Desk { let (g, pick, stake) = last.unwrap_or((b.next(), 0, 2)); let mut d = Desk { k, game: g, pick, stake, note: None, wait: false }; if !b.open(d.game) { d.turn(b, 1); } d }
    fn turn(&mut self, b: &Book, by: i32) { for _ in 0..24 { self.game = (self.game as i32 + by).rem_euclid(24) as usize; if b.open(self.game) { return } } }
    pub fn say(&mut self, s: &str, c: u32) { self.note = Some((s.into(), c, 0.0)); }
    /// Which page of the big board his game stands on.
    pub fn page(&self) -> usize { self.game / 6 }
    /// `spare`: what he has, in cents; None: nobody has said yet.
    pub fn step(&mut self, key: Option<Key>, b: &Book, spare: Option<u64>, dt: f32) -> Option<Order> {
        if let Some(n) = &mut self.note { n.2 += dt; if n.2 > 5.0 { self.note = None; } } if !b.open(self.game) { self.turn(b, 1); self.say("That game has started", BRIGHT); }
        match key? {
            Key::Up => { self.turn(b, -1); self.note = None; } Key::Down => { self.turn(b, 1); self.note = None; } Key::Left => { self.pick = (self.pick + 5) % 6; self.note = None; } Key::Right => { self.pick = (self.pick + 1) % 6; self.note = None; }
            Key::Less => self.stake = self.stake.saturating_sub(1), Key::More => self.stake = (self.stake + 1).min(STAKES.len() - 1), Key::Back => return (!self.wait).then_some(Order::Done),
            Key::Yes => { if self.wait { return None } let cents = STAKES[self.stake] * 100; if b.tickets.len() >= MOST { self.say("Twelve tickets are enough. Cash some first", BRIGHT); return None } if spare.is_some_and(|s| s < cents) { self.say(&format!("You have {}", dollars(spare.unwrap_or(0))), BRIGHT); return None } self.wait = true; return Some(Order::Bet { game: self.game, pick: PICKS[self.pick], cents }) } }
        None
    }
    /// The rows, the lowest first.
    pub fn rows(&self, b: &Book, spare: Option<u64>) -> Vec<Row> {
        let g = &GAMES[self.game]; let p = PICKS[self.pick]; let cents = STAKES[self.stake] * 100; let price = p.price(g); let stake = dollars(cents);
        let mut v = vec![Row::new(0.0195).key(Button::A, &format!("Bet {stake}")).key(Button::B, "Done"), Row::new(0.0195).key(Button::Cross, "Game and bet").key(Button::Shoulders, "Stake")];
        let open = b.tickets.iter().filter(|t| t.fate == Fate::Open).count(); v.push(match &self.note { Some((s, c, _)) => Row::new(0.0215).text(s, *c), None => { let mut r = Row::new(0.0195); if let Some(s) = spare { r = r.text(&format!("You have {}", dollars(s)), QUIET); } if open > 0 { r = r.text(&format!("{}{open} ticket{} open", if spare.is_some() { "     " } else { "" }, if open == 1 { "" } else { "s" }), QUIET); } r } });
        v.push(Row::new(0.0225).text(&format!("{stake} at {price:+}"), PALE).text(&format!("     pays {}", dollars(cents + winnings(cents, price))), PALE)); v.push(Row::new(0.0360).text(&p.words(g), BRIGHT)); v.push(Row::new(0.0205).text(&format!("B{:02}   {}   {} v {}", self.game + 1, g.sport.name(), g.a.name, g.b.name), QUIET)); v
    }
}
/// Words for the corner while he is about in the resort: his game begins, his ticket has won or not.
pub fn begins(l: &Live) -> Vec<Row> { let g = &GAMES[l.game]; vec![Row::new(0.0205).text("on the big screen of THE BOARD", QUIET), Row::new(0.0270).text(&format!("Your game is on: {} v {}", g.a.name, g.b.name), BRIGHT)] }
pub fn ended(t: &Ticket, l: &Live) -> Vec<Row> { let g = &GAMES[t.game]; let score = format!("{} {}   {} {}", g.a.name, l.a, g.b.name, l.b); match t.fate { Fate::Pays(c) => vec![Row::new(0.0205).text("Cash your ticket at any window of THE BOARD", QUIET), Row::new(0.0215).text(&score, PALE), Row::new(0.0320).text(&format!("{} wins: {}", t.pick.words(g), dollars(c)), GREEN)], _ => vec![Row::new(0.0215).text(&score, PALE), Row::new(0.0270).text(&format!("{} did not come in", t.pick.words(g)), PALE)] } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn he_bets_and_leaves() {
        let mut b = Book::new(11); let mut d = Desk::new(0, &b, None); assert!(b.open(d.game)); let g = d.game; assert_eq!(d.step(Some(Key::Down), &b, None, 0.1), None); assert_ne!(d.game, g); d.step(Some(Key::Right), &b, None, 0.1); d.step(Some(Key::More), &b, None, 0.1);
        let o = d.step(Some(Key::Yes), &b, Some(100_000), 0.1).unwrap(); assert_eq!(o, Order::Bet { game: d.game, pick: Pick::SpreadB, cents: 25_000 }); assert_eq!(d.step(Some(Key::Yes), &b, Some(100_000), 0.1), None, "one at a time"); assert_eq!(d.step(Some(Key::Back), &b, None, 0.1), None, "not while the money is on its way");
        if let Order::Bet { game, pick, cents } = o { assert_eq!(b.bet(game, pick, cents), Some(1)); } d.wait = false; d.say("Ticket 1 is yours", GREEN); let r = d.rows(&b, Some(75_000)); assert_eq!(r.len(), 6); assert!(r[4].bits[0].1.starts_with(GAMES[d.game].b.name)); assert_eq!(d.step(Some(Key::Back), &b, None, 0.1), Some(Order::Done));
    }
    #[test] fn too_little_money_is_said() { let b = Book::new(11); let mut d = Desk::new(0, &b, None); assert_eq!(d.step(Some(Key::Yes), &b, Some(5_000), 0.1), None); assert!(!d.wait); assert!(d.rows(&b, Some(5_000))[2].bits[0].1.contains("$50")); }
    #[test] fn the_game_that_is_on_is_left_out() { let mut b = Book::new(4); let mut n = vec![]; while b.live.phase == Phase::Soon { b.step(0.1, &mut n); } let mut d = Desk::new(0, &b, None); for _ in 0..60 { d.step(Some(Key::Up), &b, None, 0.1); assert_ne!(d.game, b.live.game); } }
}

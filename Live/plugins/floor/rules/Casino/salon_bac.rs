//! Baccarat (punto banco) for the casino plugin.
//!
//! Eight decks, reshuffled when fewer than 16 cards remain. Bet on Player (pays 1:1),
//! Banker (pays 19:20, the usual 5% commission, so Banker stakes are multiples of $20) or
//! Tie (pays 8:1). A tie returns Player and Banker stakes. Cards count face value, tens and
//! faces nothing, and a hand's total is the last digit. Either side on 8 or 9 with two
//! cards is a natural and nobody draws. Otherwise the Player draws on 0-5, and the Banker
//! follows the standard third-card rule.
//!
//! Two side bets, as printed on the Legendary layout: Panda 8 pays 25:1 when the Player wins
//! with a three-card 8, and Dragon 7 pays 40:1 when the Banker wins with a three-card 7. Both
//! lose otherwise, a tie included, and neither needs a Player or Banker bet. House edge over
//! eight decks: Panda 8 10.19%, Dragon 7 7.61%.
#![allow(dead_code)]

use crate::cards::*;
use crate::core_lib::*;
use crate::table::*;
use crate::wager::*;

pub const DECKS: usize = 8;
pub const CUT: usize = 16;

/// A card's baccarat points: ace 1, two to nine face value, tens and faces 0.
pub const fn points(c: Card) -> u32 { let r = rank(c) as u32; if r >= 10 { 0 } else { r } }
pub fn total(cards: &[Card]) -> u32 { cards.iter().map(|&c| points(c)).sum::<u32>() % 10 }

/// Does the Banker draw a third card? `player_third` is the points of the Player's third
/// card, or None when the Player stood.
pub const fn banker_draws(banker: u32, player_third: Option<u32>) -> bool {
    match player_third {
        None => banker <= 5,
        Some(t) => match banker {
            0..=2 => true,
            3 => t != 8,
            4 => t >= 2 && t <= 7,
            5 => t >= 4 && t <= 7,
            6 => t == 6 || t == 7,
            _ => false,
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Winner { Player, Banker, Tie }

pub const PLAYER: u8 = 0;
pub const BANKER: u8 = 1;
pub const TIE: u8 = 2;
pub const PANDA8: u8 = 3;
pub const DRAGON7: u8 = 4;
pub const SPOTS: [Spot; 5] = [
    Spot::new(PLAYER, b"Player", Odds::EVEN, 10, 100, 5000),
    Spot::new(BANKER, b"Banker", Odds { num: 19, den: 20 }, 20, 100, 5000),
    Spot::new(TIE, b"Tie", Odds::to_one(8), 10, 100, 1000),
    Spot::new(PANDA8, b"Panda 8", Odds::to_one(25), 100, 100, 500),
    Spot::new(DRAGON7, b"Dragon 7", Odds::to_one(40), 100, 100, 500),
];
pub const CHIPS: [u32; 5] = [100, 200, 500, 1000, 5000];
pub const LIMITS: Limits = Limits { min: 100, max: 5000 };
/// How long the cards take to come out.
pub const REVEAL_MS: u64 = 4000;

#[derive(Clone, Debug, PartialEq)]
pub struct Baccarat {
    pub shoe: Shoe,
    player: Cards,
    banker: Cards,
    winner: Winner,
    bets: BetSlip,
    staked: u32,
    returned: u32,
    round: u32,
}

impl Baccarat {
    pub fn new(seed: u64) -> Self {
        Baccarat { shoe: Shoe::new(DECKS, CUT, seed, 8), player: Cards::new(), banker: Cards::new(), winner: Winner::Tie,
                   bets: BetSlip::default(), staked: 0, returned: 0, round: 0 }
    }
    pub fn player(&self) -> &[Card] { self.player.as_slice() }
    pub fn banker(&self) -> &[Card] { self.banker.as_slice() }
    pub fn winner(&self) -> Winner { self.winner }
    pub fn round(&self) -> u32 { self.round }
    /// The Player won with three cards totalling 8.
    pub fn panda8(&self) -> bool { self.winner == Winner::Player && self.player.len() == 3 && total(self.player()) == 8 }
    /// The Banker won with three cards totalling 7.
    pub fn dragon7(&self) -> bool { self.winner == Winner::Banker && self.banker.len() == 3 && total(self.banker()) == 7 }

    /// Deal one coup by the drawing rules.
    pub fn coup(&mut self) -> Winner {
        self.shoe.ready_for_round();
        self.player = Cards::new();
        self.banker = Cards::new();
        for _ in 0..2 {
            let c = self.shoe.draw(); self.player.push(c);
            let c = self.shoe.draw(); self.banker.push(c);
        }
        let (p, b) = (total(self.player()), total(self.banker()));
        if p < 8 && b < 8 {
            let mut third = None;
            if p <= 5 {
                let c = self.shoe.draw();
                self.player.push(c);
                third = Some(points(c));
            }
            if banker_draws(b, third) { let c = self.shoe.draw(); self.banker.push(c); }
        }
        let (p, b) = (total(self.player()), total(self.banker()));
        self.winner = if p > b { Winner::Player } else if b > p { Winner::Banker } else { Winner::Tie };
        self.round += 1;
        self.winner
    }

    /// What a stake on `spot` returns for this coup's winner.
    pub fn result_for(&self, spot: u8) -> Result3 {
        match (spot, self.winner) {
            (PANDA8, _) => if self.panda8() { Result3::Win } else { Result3::Lose },
            (DRAGON7, _) => if self.dragon7() { Result3::Win } else { Result3::Lose },
            (TIE, Winner::Tie) => Result3::Win,
            (TIE, _) => Result3::Lose,
            (_, Winner::Tie) => Result3::Push,
            (PLAYER, Winner::Player) | (BANKER, Winner::Banker) => Result3::Win,
            _ => Result3::Lose,
        }
    }
}

impl TableGame for Baccarat {
    fn name(&self) -> &'static [u8] { b"Baccarat" }
    fn start_label(&self) -> &'static [u8] { b"Deal" }
    fn spots(&self) -> &'static [Spot] { &SPOTS }
    fn limits(&self) -> Limits { LIMITS }
    fn chips(&self) -> &'static [u32] { &CHIPS }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.bets = *slip;
        self.staked = slip.total();
        self.coup();
        self.returned = slip.iter().map(|(id, a)| returned(a, SPOTS[id as usize].odds, self.result_for(id))).sum();
        Step::Settled(self.returned)
    }
    fn actions(&self, _: &mut dyn Bank, _: &mut Actions) {}
    fn act(&mut self, _: &mut dyn Bank, _: u8) -> Result<Step, Refusal> { Err(Refusal::Unavailable) }
    fn finish_now(&mut self) -> Option<u32> { None }
    fn reveal_ms(&self) -> u64 { REVEAL_MS }
    fn describe(&self, hidden: bool, out: &mut Lines) {
        if self.round == 0 { return; }
        if hidden { out.next().text(b"Dealing..."); return; }
        for (name, cards) in [(b"Player: " as &[u8], &self.player), (b"Banker: ", &self.banker)] {
            let l = out.next();
            l.text(name);
            cards.write(l, None);
            l.text(b"  (").int(total(cards.as_slice()) as i64).text(b")");
        }
    }
    fn result(&self, out: &mut LogLine) {
        let (p, b) = (total(self.player()) as i64, total(self.banker()) as i64);
        match self.winner {
            Winner::Player => { out.text(b"Player wins ").int(p).text(b"-").int(b); }
            Winner::Banker => { out.text(b"Banker wins ").int(b).text(b"-").int(p); }
            Winner::Tie => { out.text(b"Tie ").int(p).text(b"-").int(b); }
        }
        if self.panda8() { out.text(b" (Panda 8)"); }
        if self.dragon7() { out.text(b" (Dragon 7)"); }
    }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.returned }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

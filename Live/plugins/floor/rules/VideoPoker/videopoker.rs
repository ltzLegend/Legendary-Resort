//! Video poker for the casino plugin: one engine, several paytables.
//!
//! The player bets 1 to 5 coins, is dealt five cards from a fresh deck, holds any of
//! them (Hold actions toggle) and draws once. Pays are "for one": a pay of 1 hands the
//! stake back. A royal flush pays 250 a coin, or 800 a coin with 5 coins bet.
//!
//! | Paytable                         | Return with perfect play |
//! |----------------------------------|--------------------------|
//! | Jacks or Better 8/5              | 97.30%                   |
//! | Jacks or Better 9/6              | 99.54%                   |
//! | Double Double Bonus 9/6          | 98.98%                   |
//! | Deuces Wild ("Not So Ugly Ducks")| 99.73%                   |
//!
//! These are exact: tests::optimal_play_returns plays every deal perfectly (run it with
//! rustc -O and --ignored; a few seconds). Real players lose a little more.
#![allow(dead_code)]

use crate::cards::*;
use crate::core_lib::*;
use crate::poker::*;
use crate::table::*;
use crate::wager::*;

/// Every paying hand of every paytable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Hand {
    Nothing, JacksOrBetter, TwoPair, Trips, Straight, Flush, FullHouse,
    /// Four of a kind; in Double Double Bonus, fives to kings.
    Quads,
    /// Double Double Bonus quads: twos to fours, aces, and each with a kicker.
    FourLow, FourAces, FourLowKicker, FourAcesKicker,
    StraightFlush, FiveKind, WildRoyal, FourDeuces, Royal,
}
pub const HANDS: usize = 17;

impl Hand {
    pub fn name(self) -> &'static [u8] {
        match self {
            Hand::Nothing => b"No win",
            Hand::JacksOrBetter => b"Jacks or better",
            Hand::TwoPair => b"Two pair",
            Hand::Trips => b"Three of a kind",
            Hand::Straight => b"Straight",
            Hand::Flush => b"Flush",
            Hand::FullHouse => b"Full house",
            Hand::Quads => b"Four of a kind",
            Hand::FourLow => b"Four 2s, 3s or 4s",
            Hand::FourAces => b"Four aces",
            Hand::FourLowKicker => b"Four 2s-4s with an A-4 kicker",
            Hand::FourAcesKicker => b"Four aces with a 2-4 kicker",
            Hand::StraightFlush => b"Straight flush",
            Hand::FiveKind => b"Five of a kind",
            Hand::WildRoyal => b"Wild royal flush",
            Hand::FourDeuces => b"Four deuces",
            Hand::Royal => b"Royal flush",
        }
    }
    fn short(self) -> &'static [u8] {
        match self {
            Hand::JacksOrBetter => b"Jacks+",
            Hand::TwoPair => b"2 pair",
            Hand::Trips => b"3 of a kind",
            Hand::Quads => b"4 of a kind",
            Hand::FourLow => b"4 2s-4s",
            Hand::FourLowKicker => b"4 2s-4s+A-4",
            Hand::FourAcesKicker => b"4 aces+2-4",
            Hand::StraightFlush => b"Str flush",
            Hand::FiveKind => b"5 of a kind",
            Hand::WildRoyal => b"Wild royal",
            h => h.name(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rules { Jacks, DoubleDouble, Deuces }

/// The best hand under a game's rules.
pub fn evaluate(rules: Rules, cards: &[Card; 5]) -> Hand {
    if rules == Rules::Deuces { return deuces(cards); }
    let v = rank5(cards);
    let r = v.ranks();
    match v.class() {
        Class::StraightFlush if v.is_royal() => Hand::Royal,
        Class::StraightFlush => Hand::StraightFlush,
        Class::Quads if rules == Rules::DoubleDouble => match (r[0], r[1]) {
            (14, 2..=4) => Hand::FourAcesKicker,
            (14, _) => Hand::FourAces,
            (2..=4, 2..=4 | 14) => Hand::FourLowKicker,
            (2..=4, _) => Hand::FourLow,
            _ => Hand::Quads,
        },
        Class::Quads => Hand::Quads,
        Class::FullHouse => Hand::FullHouse,
        Class::Flush => Hand::Flush,
        Class::Straight => Hand::Straight,
        Class::Trips => Hand::Trips,
        Class::TwoPair => Hand::TwoPair,
        Class::Pair if r[0] >= 11 => Hand::JacksOrBetter,
        _ => Hand::Nothing,
    }
}

/// Deuces Wild: every 2 stands for any card.
fn deuces(cards: &[Card; 5]) -> Hand {
    let wild = cards.iter().filter(|&&c| rank(c) == 2).count() as u8;
    if wild == 4 { return Hand::FourDeuces; }
    if wild == 0 && rank5(cards).is_royal() { return Hand::Royal; }
    let mut counts = [0u8; 15];
    let mut suits = 0u8;
    let mut low = 15u8;
    let mut high = 0u8;
    for &c in cards.iter().filter(|&&c| rank(c) != 2) {
        let r = high_rank(c);
        counts[r as usize] += 1;
        suits |= 1 << suit(c);
        low = low.min(r);
        high = high.max(r);
    }
    let most = *counts.iter().max().unwrap_or(&0);
    let pairs = counts.iter().filter(|&&n| n == 2).count();
    let flush = suits.count_ones() <= 1;
    let distinct = most <= 1;
    // Distinct naturals fit five in a row, the ace high or (with 3, 4, 5) low.
    let ace_low_high = (3..=13).rev().find(|&r| counts[r] > 0).unwrap_or(1) as u8;
    let straight = distinct && (high - low <= 4 || (counts[14] > 0 && ace_low_high <= 5));
    if wild > 0 && flush && distinct && low >= 10 { return Hand::WildRoyal; }
    if most + wild >= 5 { return Hand::FiveKind; }
    if flush && straight { return Hand::StraightFlush; }
    if most + wild >= 4 { return Hand::Quads; }
    if (wild == 0 && most == 3 && pairs == 1) || (wild == 1 && pairs == 2) { return Hand::FullHouse; }
    if flush { return Hand::Flush; }
    if straight { return Hand::Straight; }
    if most + wild >= 3 { return Hand::Trips; }
    Hand::Nothing
}

/// Pays a coin, indexed by Hand, best first in `order` for the panel.
#[derive(Debug, PartialEq, Eq)]
pub struct Paytable {
    pub name: &'static [u8],
    pub rules: Rules,
    pub pays: [u32; HANDS],
    pub order: &'static [Hand],
    /// Return with perfect play at 5 coins, in hundredths of a percent.
    pub return_bp: u32,
}

/// A royal flush with 5 coins bet pays this a coin instead of pays[Royal].
pub const ROYAL_MAX_BET: u32 = 800;
pub const MAX_COINS: u32 = 5;

const fn pays(list: &[(Hand, u32)]) -> [u32; HANDS] {
    let mut p = [0; HANDS];
    let mut i = 0;
    while i < list.len() { p[list[i].0 as usize] = list[i].1; i += 1; }
    p
}

use Hand::*;
const JACKS_ORDER: [Hand; 9] = [Royal, StraightFlush, Quads, FullHouse, Flush, Straight, Trips, TwoPair, JacksOrBetter];
pub static JACKS_8_5: Paytable = Paytable {
    name: b"Jacks or Better 8/5",
    rules: Rules::Jacks,
    pays: pays(&[(Royal, 250), (StraightFlush, 50), (Quads, 25), (FullHouse, 8), (Flush, 5), (Straight, 4), (Trips, 3), (TwoPair, 2), (JacksOrBetter, 1)]),
    order: &JACKS_ORDER,
    return_bp: 9730,
};
pub static JACKS_9_6: Paytable = Paytable {
    name: b"Jacks or Better 9/6",
    rules: Rules::Jacks,
    pays: pays(&[(Royal, 250), (StraightFlush, 50), (Quads, 25), (FullHouse, 9), (Flush, 6), (Straight, 4), (Trips, 3), (TwoPair, 2), (JacksOrBetter, 1)]),
    order: &JACKS_ORDER,
    return_bp: 9954,
};
pub static DOUBLE_DOUBLE: Paytable = Paytable {
    name: b"Double Double Bonus 9/6",
    rules: Rules::DoubleDouble,
    pays: pays(&[(Royal, 250), (StraightFlush, 50), (FourAcesKicker, 400), (FourLowKicker, 160), (FourAces, 160), (FourLow, 80), (Quads, 50),
                 (FullHouse, 9), (Flush, 6), (Straight, 4), (Trips, 3), (TwoPair, 1), (JacksOrBetter, 1)]),
    order: &[Royal, FourAcesKicker, FourLowKicker, FourAces, FourLow, Quads, StraightFlush, FullHouse, Flush, Straight, Trips, TwoPair, JacksOrBetter],
    return_bp: 9898,
};
pub static DEUCES_WILD: Paytable = Paytable {
    name: b"Deuces Wild",
    rules: Rules::Deuces,
    pays: pays(&[(Royal, 250), (FourDeuces, 200), (WildRoyal, 25), (FiveKind, 16), (StraightFlush, 10), (Quads, 4), (FullHouse, 4), (Flush, 3), (Straight, 2), (Trips, 1)]),
    order: &[Royal, FourDeuces, WildRoyal, FiveKind, StraightFlush, Quads, FullHouse, Flush, Straight, Trips],
    return_bp: 9973,
};

impl Paytable {
    /// Coins paid for a hand at this many coins bet.
    pub fn pay(&self, hand: Hand, coins: u32) -> u32 {
        if hand == Hand::Royal && coins >= MAX_COINS { ROYAL_MAX_BET * coins } else { self.pays[hand as usize] * coins }
    }
}

/// One machine: a paytable at a coin size.
#[derive(Debug, PartialEq, Eq)]
pub struct Machine { pub table: &'static Paytable, pub coin: u32, pub spots: [Spot; 1], pub chips: [u32; 2] }

pub const fn machine(table: &'static Paytable, coin: u32) -> Machine {
    Machine { table, coin, spots: [Spot::new(0, b"Bet: 1 to 5 coins", Odds::EVEN, coin, coin, MAX_COINS * coin)], chips: [coin, MAX_COINS * coin] }
}

/// The machines on the floor: $1 coins on the main floor, $5 in the high-limit room.
pub static JACKS_8_5_DOLLAR: Machine = machine(&JACKS_8_5, 1);
pub static DEUCES_WILD_DOLLAR: Machine = machine(&DEUCES_WILD, 1);
pub static DOUBLE_DOUBLE_DOLLAR: Machine = machine(&DOUBLE_DOUBLE, 1);
pub static JACKS_9_6_FIVE: Machine = machine(&JACKS_9_6, 5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Idle, Hold, Done }

pub const HOLD: u8 = 0; // 0..=4 toggle a card
pub const DRAW: u8 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct VideoPoker {
    pub m: &'static Machine,
    deck: Shoe,
    stacked: bool,
    pub hand: [Card; 5],
    pub held: [bool; 5],
    phase: Phase,
    coins: u32,
    pub win: Hand,
    staked: u32,
    returned: u32,
}

impl VideoPoker {
    pub fn new(m: &'static Machine, seed: u64) -> Self {
        VideoPoker { m, deck: Shoe::new(1, 0, seed, 52), stacked: false, hand: [0; 5], held: [false; 5], phase: Phase::Idle, coins: 0,
                     win: Hand::Nothing, staked: 0, returned: 0 }
    }
    /// For tests: the next deal is `order` (five cards, then the draws).
    pub fn stack(&mut self, order: &[Card]) { self.deck.stack(order, card(1, 0)); self.stacked = true; }
    /// What the cards in hand make now.
    pub fn made(&self) -> Hand { evaluate(self.m.table.rules, &self.hand) }

    fn draw(&mut self) -> u32 {
        for i in 0..5 { if !self.held[i] { self.hand[i] = self.deck.draw(); } }
        self.win = self.made();
        self.returned = self.m.table.pay(self.win, self.coins) * self.m.coin;
        self.phase = Phase::Done;
        self.returned
    }

    fn paytable(&self, out: &mut Lines) {
        let t = self.m.table;
        let mut l = out.next();
        let mut on_line = 0;
        for (i, &h) in t.order.iter().enumerate() {
            if on_line == 5 { l = out.next(); on_line = 0; }
            if on_line > 0 { l.text(b"  "); }
            l.text(h.short()).text(b" ").int(t.pays[h as usize] as i64);
            if i == 0 { l.text(b" (").int(ROYAL_MAX_BET as i64).text(b" at 5 coins)"); }
            on_line += 1;
        }
    }
}

impl TableGame for VideoPoker {
    fn name(&self) -> &'static [u8] { self.m.table.name }
    fn start_label(&self) -> &'static [u8] { b"Deal" }
    fn spots(&self) -> &'static [Spot] { &self.m.spots }
    fn limits(&self) -> Limits { Limits { min: self.m.coin, max: MAX_COINS * self.m.coin } }
    fn chips(&self) -> &'static [u32] { &self.m.chips }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.staked = slip.total();
        self.coins = (self.staked / self.m.coin).clamp(1, MAX_COINS);
        self.returned = 0;
        self.win = Hand::Nothing;
        if !self.stacked { self.deck.reshuffle(); }
        self.stacked = false;
        for c in self.hand.iter_mut() { *c = self.deck.draw(); }
        self.held = [false; 5];
        self.phase = Phase::Hold;
        Step::Continue
    }
    fn actions(&self, _: &mut dyn Bank, out: &mut Actions) {
        if self.phase != Phase::Hold { return; }
        for i in 0..5 {
            let l = out.push(HOLD + i as u8);
            let mut c = LogLine::new();
            write_cards(&self.hand[i..=i], &mut c);
            if self.held[i] { l.text(b"HELD ").text(c.bytes()).text(b" (release)"); } else { l.text(b"Hold ").text(c.bytes()); }
        }
        out.push(DRAW).text(b"Draw");
    }
    fn act(&mut self, _: &mut dyn Bank, id: u8) -> Result<Step, Refusal> {
        if self.phase != Phase::Hold { return Err(Refusal::Unavailable); }
        match id {
            0..=4 => { self.held[id as usize] ^= true; Ok(Step::Continue) }
            DRAW => Ok(Step::Settled(self.draw())),
            _ => Err(Refusal::Unavailable),
        }
    }
    fn finish_now(&mut self) -> Option<u32> { if self.phase == Phase::Hold { Some(self.draw()) } else { None } }
    fn describe(&self, _: bool, out: &mut Lines) {
        let l = out.next();
        l.text(self.m.table.name).text(b", ").dollars(self.m.coin as i64).text(b" a coin");
        if self.phase != Phase::Idle {
            let l = out.next();
            write_cards(&self.hand, l);
            let l = out.next();
            l.text(b"Held:");
            if !self.held.contains(&true) { l.text(b" none"); }
            for i in 0..5 { if self.held[i] { l.text(b" ").int(i as i64 + 1); } }
            let made = if self.phase == Phase::Hold { self.made() } else { self.win };
            let l = out.next();
            if self.phase == Phase::Hold {
                l.text(b"Dealt: ").text(made.name());
            } else if self.win == Hand::Nothing {
                l.text(b"No win");
            } else {
                l.text(made.name()).text(b" pays ").dollars(self.returned as i64);
            }
        }
        self.paytable(out);
    }
    fn result(&self, out: &mut LogLine) {
        write_cards(&self.hand, out);
        out.text(b": ").text(self.win.name());
        if self.win != Hand::Nothing { out.text(b", pays ").dollars(self.returned as i64); }
    }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.returned }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

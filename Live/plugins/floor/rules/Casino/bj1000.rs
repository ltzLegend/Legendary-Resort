//! Blackjack rules for the casino plugin: a port of the Sun Court practice engine
//! (Run11/Exterior17/Blackjack20/table.js), which remains the reference spec.
//!
//! Six decks, reshuffled at the cut card (78 left). Bets $1000-$50000, even amounts so a 3:2
//! natural pays whole dollars. The dealer stands on every 17 (downstairs he hits a soft one). Double on any first two
//! cards, after a split too. A pair of equal value may be split, and split
//! again, up to four hands (the owner's word, 28 Dec 2026); split aces take one card each and are not split again, and 21 on
//! a split hand is not a natural. The hand on his right is played first, as the dealer goes round the table. Insurance for half the bet when the dealer
//! shows an ace, 2 to 1; with a natural of his own he may take even money instead (the owner's word, 24 Dec 2026).
#![allow(dead_code)]

use crate::cards::*;
use crate::core_lib::*;
use crate::table::*;
use crate::wager::*;

pub const DECKS: usize = 6;
pub const CUT: usize = 78;
pub const MIN_BET: u32 = 1000;
pub const MAX_BET: u32 = 50000;

/// The dealer takes another card with an ace and seventeen.
pub const HIT_SOFT_17: bool = false;

/// So many hands can come out of one.
pub const MAX_HANDS: usize = 4;

/// Blackjack value of a card: aces 11 (counted down to 1 as needed), faces 10.
pub const fn value(c: Card) -> u32 {
    let r = rank(c);
    if r == 1 { 11 } else if r > 10 { 10 } else { r as u32 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count { pub total: u32, pub soft: bool, pub blackjack: bool }

pub fn count(cards: &[Card]) -> Count {
    let (mut total, mut aces) = (0u32, 0u32);
    for &c in cards {
        total += value(c);
        if is_ace(c) { aces += 1; }
    }
    while total > 21 && aces > 0 { total -= 10; aces -= 1; }
    Count { total, soft: aces > 0, blackjack: total == 21 && cards.len() == 2 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Pending, Bust, Blackjack, /** his natural paid one to one, before the dealer looks */ EvenMoney, DealerBlackjack, Win, Push, DealerWins }

impl Outcome {
    pub fn text(self) -> &'static [u8] {
        match self {
            Outcome::Pending => b"",
            Outcome::Bust => b"Bust",
            Outcome::Blackjack => b"Blackjack",
            Outcome::EvenMoney => b"Even money",
            Outcome::DealerBlackjack => b"Dealer blackjack",
            Outcome::Win => b"Win",
            Outcome::Push => b"Push",
            Outcome::DealerWins => b"Dealer wins",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hand {
    pub bet: u32,
    pub cards: Cards,
    pub outcome: Outcome,
    /// Winnings less the stake, set at settlement.
    pub delta: i64,
}

impl Hand {
    const fn new(bet: u32) -> Self { Hand { bet, cards: Cards::new(), outcome: Outcome::Pending, delta: 0 } }
    pub fn count(&self) -> Count { count(self.cards.as_slice()) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Wager, /** the dealer shows an ace: insurance or not */ Ask, Play, Done }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Hit = 0, Stand = 1, Double = 2, Split = 3, Decline = 4, Insure = 5 }

impl Action {
    pub const ALL: [Action; 6] = [Action::Hit, Action::Stand, Action::Double, Action::Split, Action::Decline, Action::Insure];
    pub fn from_id(id: u8) -> Option<Action> { Self::ALL.get(id as usize).copied() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { InvalidWager, RoundInProgress, Unavailable, Funds }

/// The legal actions, as a set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Moves(u8);

impl Moves {
    pub fn has(self, a: Action) -> bool { self.0 & (1 << a as u8) != 0 }
    fn add(&mut self, a: Action) { self.0 |= 1 << a as u8; }
    pub fn is_empty(self) -> bool { self.0 == 0 }
    pub fn list(self) -> impl Iterator<Item = Action> { Action::ALL.into_iter().filter(move |&a| self.has(a)) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Blackjack {
    pub shoe: Shoe,
    phase: Phase,
    hands: [Hand; MAX_HANDS],
    hand_count: usize,
    active: usize,
    dealer: Cards,
    staked: u32,
    payout: u32,
    round: u32,
    /// Half his bet against the dealer's blackjack, and what came back for it.
    insurance: u32,
    insurance_paid: u32,
    /// He has taken even money for his natural.
    even: bool,
    /// Other guests at the table still play against the dealer: he draws his hand out for them, also when this guest is over 21 or has been paid his natural.
    pub others: bool,
}

impl Blackjack {
    pub fn new(seed: u64) -> Self {
        Blackjack { shoe: Shoe::new(DECKS, CUT, seed, 21), phase: Phase::Wager, hands: [Hand::new(0); MAX_HANDS], hand_count: 0,
                    active: 0, dealer: Cards::new(), staked: 0, payout: 0, round: 0, insurance: 0, insurance_paid: 0, even: false, others: false }
    }

    pub fn phase(&self) -> Phase { self.phase }
    pub fn round(&self) -> u32 { self.round }
    pub fn hands(&self) -> &[Hand] { &self.hands[..self.hand_count] }
    pub fn active(&self) -> usize { self.active }
    pub fn dealer(&self) -> &[Card] { self.dealer.as_slice() }
    pub fn payout(&self) -> u32 { self.payout }
    pub fn insurance(&self) -> u32 { self.insurance }
    pub fn insurance_paid(&self) -> u32 { self.insurance_paid }
    /// He is being asked whether he wants insurance.
    pub fn asking(&self) -> bool { self.phase == Phase::Ask }
    /// His own first two cards are a blackjack: insurance is even money.
    pub fn even_paid(&self) -> bool { self.even }
    /// In the end nobody was left who played against the dealer: he only shows his second card. This guest's money does not hang on the others
    /// (over 21 or a natural, nothing else gets here).
    pub fn undraw(&mut self) {
        let single = self.hand_count == 1;
        if self.phase == Phase::Done && !self.hands().iter().any(|h| { let a = h.count(); a.total <= 21 && !(single && a.blackjack) }) { while self.dealer.len() > 2 { self.dealer.pop(); } }
    }
    pub fn even_money(&self) -> bool { self.hand_count == 1 && self.hands[0].count().blackjack }

    /// What the player may do now. Double and split need the stake again from `bank`.
    pub fn moves<B: Bank + ?Sized>(&self, bank: &mut B) -> Moves {
        let mut m = Moves::default();
        if self.phase == Phase::Ask {
            m.add(Action::Decline);
            if self.even_money() || bank.balance().map_or(false, |b| b >= self.hands[0].bet as i64 / 2) { m.add(Action::Insure); }
            return m;
        }
        if self.phase != Phase::Play { return m; }
        m.add(Action::Hit);
        m.add(Action::Stand);
        let h = &self.hands[self.active];
        let cards = h.cards.as_slice();
        if cards.len() == 2 && bank.balance().map_or(false, |b| b >= h.bet as i64) {
            m.add(Action::Double);
            if self.hand_count < MAX_HANDS && value(cards[0]) == value(cards[1]) { m.add(Action::Split); }
        }
        m
    }

    /// Deal a round for a bet already taken from the wallet. Ok(Some(total)) when it
    /// settled at once (a natural), with the total to hand back.
    pub fn deal(&mut self, bet: u32) -> Result<Option<u32>, Error> {
        if matches!(self.phase, Phase::Play | Phase::Ask) { return Err(Error::RoundInProgress); }
        if bet % 2 != 0 || bet < MIN_BET || bet > MAX_BET { return Err(Error::InvalidWager); }
        self.shoe.ready_for_round();
        self.round += 1;
        self.active = 0;
        self.staked = bet;
        self.payout = 0;
        self.insurance = 0;
        self.insurance_paid = 0;
        self.even = false;
        self.hands = [Hand::new(0); MAX_HANDS];
        self.hands[0] = Hand::new(bet);
        self.hand_count = 1;
        self.dealer = Cards::new();
        let c = self.shoe.draw(); self.hands[0].cards.push(c);
        let c = self.shoe.draw(); self.dealer.push(c);
        let c = self.shoe.draw(); self.hands[0].cards.push(c);
        let c = self.shoe.draw(); self.dealer.push(c);
        if is_ace(self.dealer()[0]) { self.phase = Phase::Ask; return Ok(None); }
        self.phase = Phase::Play;
        Ok(self.naturals())
    }

    /// The dealer has looked at his second card: with a blackjack on either side the round is over.
    fn naturals(&mut self) -> Option<u32> {
        if count(self.dealer()).blackjack || self.hands[0].count().blackjack { Some(self.finish()) } else { None }
    }

    /// Ok(Some(total)) when this action settled the round. A refused move changes nothing.
    pub fn play<B: Bank + ?Sized>(&mut self, bank: &mut B, action: Action) -> Result<Option<u32>, Error> {
        if !self.moves(bank).has(action) { return Err(Error::Unavailable); }
        if self.phase == Phase::Ask {
            if action == Action::Insure && self.even_money() {
                // no chips on the line for this: the bet is paid one to one at once
                self.even = true;
                return Ok(Some(self.finish()));
            }
            if action == Action::Insure {
                let half = self.hands[0].bet / 2;
                if !bank.take(half) { return Err(Error::Funds); }
                self.staked += half;
                self.insurance = half;
            }
            self.phase = Phase::Play;
            return Ok(self.naturals());
        }
        let i = self.active;
        match action {
            Action::Split => {
                let bet = self.hands[i].bet;
                if !bank.take(bet) { return Err(Error::Funds); }
                self.staked += bet;
                // the card on top goes to his right and is played first, the one under it makes the hand to its left; those that wait move up
                let top = self.hands[i].cards.pop().unwrap_or(0);
                let under = self.hands[i].cards.pop().unwrap_or(0);
                for k in (i + 1..self.hand_count).rev() { self.hands[k + 1] = self.hands[k]; }
                self.hands[i] = Hand::new(bet);
                self.hands[i].cards.push(top);
                self.hands[i + 1] = Hand::new(bet);
                self.hands[i + 1].cards.push(under);
                self.hand_count += 1;
                let c = self.shoe.draw();
                self.hands[i].cards.push(c);
                let h = &self.hands[i];
                if is_ace(h.cards.as_slice()[0]) || h.count().total == 21 { return Ok(self.next()); }
                return Ok(None);
            }
            Action::Double => {
                let bet = self.hands[i].bet;
                if !bank.take(bet) { return Err(Error::Funds); }
                self.staked += bet;
                self.hands[i].bet *= 2;
            }
            Action::Hit | Action::Stand | Action::Decline | Action::Insure => {}
        }
        if action != Action::Stand {
            let c = self.shoe.draw();
            self.hands[i].cards.push(c);
        }
        if action == Action::Hit && self.hands[i].count().total < 21 { return Ok(None); }
        Ok(self.next())
    }

    /// Stand on every unfinished hand and settle. None between rounds.
    pub fn stand_all(&mut self) -> Option<u32> {
        let mut settled = None;
        if self.phase == Phase::Ask {
            self.phase = Phase::Play;
            if let Some(t) = self.naturals() { return Some(t); }
        }
        let mut guard = 0;
        while self.phase == Phase::Play && guard < 2 * MAX_HANDS { settled = self.next(); guard += 1; }
        settled
    }

    fn next(&mut self) -> Option<u32> {
        while self.active + 1 < self.hand_count {
            self.active += 1;
            let c = self.shoe.draw();
            let h = &mut self.hands[self.active];
            h.cards.push(c);
            if !is_ace(h.cards.as_slice()[0]) && h.count().total != 21 { return None; }
        }
        Some(self.finish())
    }

    fn finish(&mut self) -> u32 {
        let single = self.hand_count == 1;
        let live = self.others && !count(self.dealer()).blackjack || self.hands().iter().any(|h| { let a = h.count(); a.total <= 21 && !(single && a.blackjack) });
        if live {
            loop {
                let d = count(self.dealer());
                if d.total > 17 || d.total == 17 && !(HIT_SOFT_17 && d.soft) { break; }
                let c = self.shoe.draw(); self.dealer.push(c);
            }
        }
        let d = count(self.dealer());
        let mut total = 0u32;
        for h in self.hands[..self.hand_count].iter_mut() {
            let a = h.count();
            let natural = single && a.blackjack;
            // Handed back in half-stakes: 5 is a 3:2 natural, 4 a win, 2 a push.
            let (outcome, halves) = if a.total > 21 { (Outcome::Bust, 0) }
                else if natural && self.even { (Outcome::EvenMoney, 4) }
                else if natural && !d.blackjack { (Outcome::Blackjack, 5) }
                else if d.blackjack && !natural { (Outcome::DealerBlackjack, 0) }
                else if d.total > 21 || a.total > d.total { (Outcome::Win, 4) }
                else if a.total == d.total { (Outcome::Push, 2) }
                else { (Outcome::DealerWins, 0) };
            let back = halves * h.bet / 2; // bets are even, so this is exact
            h.outcome = outcome;
            h.delta = back as i64 - h.bet as i64;
            total += back;
        }
        if self.insurance > 0 && d.blackjack { self.insurance_paid = 3 * self.insurance; }
        total += self.insurance_paid;
        self.payout = total;
        self.phase = Phase::Done;
        total
    }
}

pub const SPOTS: [Spot; 1] = [Spot::new(0, b"Bet", Odds::EVEN, 2, MIN_BET, MAX_BET)];
pub const CHIPS: [u32; 5] = [1000, 2000, 5000, 10000, 50000];

impl TableGame for Blackjack {
    /// One hand after the other is paid or taken in.
    fn result_ms(&self) -> u64 { 6000 + 1300 * self.hand_count.saturating_sub(1) as u64 }
    fn name(&self) -> &'static [u8] { b"Blackjack" }
    fn start_label(&self) -> &'static [u8] { b"Deal" }
    fn spots(&self) -> &'static [Spot] { &SPOTS }
    fn limits(&self) -> Limits { Limits { min: MIN_BET, max: MAX_BET } }
    fn chips(&self) -> &'static [u32] { &CHIPS }
    fn start(&mut self, slip: &BetSlip) -> Step {
        match self.deal(slip.total()) {
            Ok(None) => Step::Continue,
            Ok(Some(total)) => Step::Settled(total),
            // A checked slip can't fail here. If it ever does, the stake goes back.
            Err(_) => { self.staked = slip.total(); self.payout = slip.total(); Step::Settled(slip.total()) }
        }
    }
    fn actions(&self, bank: &mut dyn Bank, out: &mut Actions) {
        let stake = self.hands.get(self.active).map_or(0, |h| h.bet) as i64;
        for a in self.moves(bank).list() {
            let l = out.push(a as u8);
            match a {
                Action::Hit => { l.text(b"Hit"); }
                Action::Stand => { l.text(b"Stand"); }
                Action::Double => { l.text(b"Double ").dollars(stake); }
                Action::Split => { l.text(b"Split ").dollars(stake); }
                Action::Decline => { l.text(if self.even_money() { b"No, play on" as &[u8] } else { b"No insurance" }); }
                Action::Insure => { if self.even_money() { l.text(b"Even money ").dollars(stake); } else { l.text(b"Insurance ").dollars(stake / 2); } }
            }
        }
    }
    fn act(&mut self, bank: &mut dyn Bank, id: u8) -> Result<Step, Refusal> {
        let a = Action::from_id(id).ok_or(Refusal::Unavailable)?;
        match self.play(bank, a) {
            Ok(None) => Ok(Step::Continue),
            Ok(Some(t)) => Ok(Step::Settled(t)),
            Err(Error::Funds) => Err(Refusal::Funds),
            Err(_) => Err(Refusal::Unavailable),
        }
    }
    fn finish_now(&mut self) -> Option<u32> { self.stand_all() }
    fn describe(&self, hidden: bool, out: &mut Lines) {
        if self.round == 0 { return; }
        let playing = hidden && matches!(self.phase, Phase::Play | Phase::Ask);
        let l = out.next();
        l.text(b"Dealer: ");
        self.dealer.write(l, if playing { Some(1) } else { None });
        if !playing { l.text(b"  (").int(count(self.dealer()).total as i64).text(b")"); }
        let split = self.hand_count > 1;
        for (i, h) in self.hands().iter().enumerate() {
            let l = out.next();
            l.text(if split && playing && i == self.active { b"> You: " } else { b"You: " });
            h.cards.write(l, None);
            let a = h.count();
            l.text(b"  (").text(if a.soft && a.total < 21 { b"soft " } else { b"" }).int(a.total as i64).text(b")");
            l.text(b"  bet ").dollars(h.bet as i64);
            if !playing && h.outcome != Outcome::Pending { l.text(b"  ").text(h.outcome.text()); }
        }
    }
    fn result(&self, out: &mut LogLine) {
        let h = self.hands();
        if h.is_empty() { return; }
        for (i, h) in h.iter().enumerate() { if i > 0 { out.text(b" / "); } out.text(h.outcome.text()); }
        if self.insurance_paid > 0 { out.text(b"   insurance pays ").dollars((self.insurance_paid - self.insurance) as i64); }
    }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.payout }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

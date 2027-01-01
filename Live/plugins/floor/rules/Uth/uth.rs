//! Ultimate Texas Hold'em for the casino plugin: the player against the dealer.
//!
//! The player puts up an Ante, and a Blind of the same size goes with it; Trips is
//! optional. Player and dealer get two cards each, then five shared cards come out in
//! two steps. The player makes one Play bet, as late as they dare: 3x or 4x the ante
//! before the flop, 2x after it, or 1x after the river; otherwise they fold at the end.
//!
//! - Play pays 1:1 when the player beats the dealer.
//! - Ante pays 1:1 too, but pushes if the dealer doesn't qualify (needs a pair).
//! - Blind pays by the player's winning hand: royal 500:1, straight flush 50:1, quads
//!   10:1, full house 3:1, flush 3:2, straight 1:1; it pushes on a smaller win.
//! - Trips pays on the player's hand whatever happens, a fold included: royal 50,
//!   straight flush 40, quads 30, full house 8, flush 7, straight 4, three of a kind 3.
//!   Its house edge is 3.50% (tests::trips_edge).
//!
//! - The progressive ($5, optional) is on his first five: his own two and the first three of the board. It pays for the bet
//!   whatever happens later: a royal flush the whole meter, a straight flush a tenth of it, quads $1,500, a full house $250,
//!   a flush $200, a straight $150, three of a kind $45. The table keeps the meter; the rules are told how high it stands.
//!
//! - The envy comes with the progressive: $5,000 when somebody else at the table has the royal flush, $1,500 for a straight flush.
//!
//! The ante comes in $2 steps, so 3:2 on the blind is always whole dollars. A player who
//! walks away mid-hand folds; Trips still settles.
#![allow(dead_code)]

use crate::cards::*;
use crate::core_lib::*;
use crate::poker::*;
use crate::table::*;
use crate::wager::*;

pub const ANTE: u8 = 0;
pub const TRIPS: u8 = 1;
pub const PROG: u8 = 2;
pub const SPOTS: [Spot; 3] = [
    Spot::new(ANTE, b"Ante (the blind matches it)", Odds::EVEN, 2, 10, 500),
    Spot::new(TRIPS, b"Trips", Odds::EVEN, 1, 10, 100),
    Spot::new(PROG, b"Progressive jackpot", Odds::EVEN, 5, 5, 5),
];
pub const CHIPS: [u32; 4] = [10, 20, 50, 100];
pub const LIMITS: Limits = Limits { min: 10, max: 605 };

pub const CHECK: u8 = 0;
pub const BET1: u8 = 1;
pub const BET2: u8 = 2;
pub const BET3: u8 = 3;
pub const BET4: u8 = 4;
pub const FOLD: u8 = 5;

/// What the blind pays on a winning hand; None pushes.
pub fn blind_odds(v: Value) -> Option<Odds> {
    match v.class() {
        Class::StraightFlush if v.is_royal() => Some(Odds::to_one(500)),
        Class::StraightFlush => Some(Odds::to_one(50)),
        Class::Quads => Some(Odds::to_one(10)),
        Class::FullHouse => Some(Odds::to_one(3)),
        Class::Flush => Some(Odds { num: 3, den: 2 }),
        Class::Straight => Some(Odds::EVEN),
        _ => None,
    }
}

/// What trips pays; None loses.
pub fn trips_odds(v: Value) -> Option<Odds> {
    match v.class() {
        Class::StraightFlush if v.is_royal() => Some(Odds::to_one(50)),
        Class::StraightFlush => Some(Odds::to_one(40)),
        Class::Quads => Some(Odds::to_one(30)),
        Class::FullHouse => Some(Odds::to_one(8)),
        // 7 and 4 since 24 Dec 2026, as it is printed on the cloth (after the owner's own table); before it was 6 and 5
        Class::Flush => Some(Odds::to_one(7)),
        Class::Straight => Some(Odds::to_one(4)),
        Class::Trips => Some(Odds::to_one(3)),
        _ => None,
    }
}

/// What the progressive pays for his bet on five cards, with the meter at so many dollars. The bet itself does not come back.
pub fn progressive(v: Value, bet: u32, meter: u32) -> u32 {
    let k = bet / 5;
    match v.class() {
        Class::StraightFlush if v.is_royal() => meter,
        Class::StraightFlush => meter / 10,
        Class::Quads => 1500 * k,
        Class::FullHouse => 250 * k,
        Class::Flush => 200 * k,
        Class::Straight => 150 * k,
        Class::Trips => 45 * k,
        _ => 0,
    }
}

/// The envy (24 Dec 2026, after the screen at the owner's own table): with the progressive on, he is paid when somebody else at the table has a royal flush
/// or a straight flush in his first five.
pub fn envy(v: Value) -> u32 { match v.class() { Class::StraightFlush if v.is_royal() => 5000, Class::StraightFlush => 1500, _ => 0 } }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Street { Idle, Preflop, Flop, River, Done }

#[derive(Clone, Debug, PartialEq)]
pub struct Uth {
    deck: Shoe,
    stacked: bool,
    pub player: [Card; 2],
    pub dealer: [Card; 2],
    pub board: [Card; 5],
    /// Two cards for each of the five other chairs, from the same deck after everything else. The rules never look at them: they are for the people who sit there.
    pub others: [[Card; 2]; 5],
    pub street: Street,
    pub ante: u32,
    pub trips: u32,
    pub play: u32,
    pub prog: u32,
    /// The progressive's meter in dollars, told by the table before the round.
    pub meter: u32,
    pub prog_paid: u32,
    /// Which of the five others sit there (the first one is the lowest bit), told by the table; what their hands bring him.
    pub company: u8,
    pub envy: u32,
    pub folded: bool,
    staked: u32,
    returned: u32,
}

impl Uth {
    pub fn new(seed: u64) -> Self {
        Uth { deck: Shoe::new(1, 0, seed, 0x07), stacked: false, player: [0; 2], dealer: [0; 2], board: [0; 5], others: [[0; 2]; 5], street: Street::Idle,
              ante: 0, trips: 0, play: 0, prog: 0, meter: 0, prog_paid: 0, company: 0, envy: 0, folded: false, staked: 0, returned: 0 }
    }
    /// For tests: the next deal, in the order player, player, dealer, dealer, board x5.
    pub fn stack(&mut self, order: &[Card]) { self.deck.stack(order, card(1, 0)); self.stacked = true; }

    pub fn hand(&self, two: &[Card; 2]) -> Value {
        let mut seven = [0; 7];
        seven[..2].copy_from_slice(two);
        seven[2..].copy_from_slice(&self.board);
        best(&seven)
    }
    /// The player's hand with only the board cards shown so far (none before the flop).
    pub fn visible(&self) -> Option<Value> {
        let n = self.shown();
        if n == 0 { return None; }
        let mut cards = [0; 7];
        cards[..2].copy_from_slice(&self.player);
        cards[2..2 + n].copy_from_slice(&self.board[..n]);
        Some(best(&cards[..2 + n]))
    }
    /// The board the player can see now.
    pub fn shown(&self) -> usize {
        match self.street { Street::Idle | Street::Preflop => 0, Street::Flop => 3, _ => 5 }
    }
    /// His own two cards with the first three of the board.
    pub fn first_five(&self) -> Value {
        let mut five = [0; 5];
        five[..2].copy_from_slice(&self.player);
        five[2..].copy_from_slice(&self.board[..3]);
        best(&five)
    }
    /// The best straight flush of those who sit beside him, out of their first five.
    pub fn neighbour(&self) -> Option<Value> {
        (0..5).filter(|k| self.company >> k & 1 == 1).map(|k| { let c = self.others[k]; best(&[c[0], c[1], self.board[0], self.board[1], self.board[2]]) }).filter(|v| envy(*v) > 0).max()
    }
    pub fn qualifies(&self) -> bool { self.hand(&self.dealer).class() >= Class::Pair }

    fn allowed(&self, id: u8) -> bool {
        match self.street {
            Street::Preflop => matches!(id, CHECK | BET3 | BET4),
            Street::Flop => matches!(id, CHECK | BET2),
            Street::River => matches!(id, BET1 | FOLD),
            _ => false,
        }
    }

    fn settle(&mut self) -> u32 {
        let p = self.hand(&self.player);
        let d = self.hand(&self.dealer);
        let blind = self.ante;
        let mut back = 0;
        if self.trips > 0 { if let Some(o) = trips_odds(p) { back += self.trips + o.winnings(self.trips); } }
        self.prog_paid = if self.prog > 0 { progressive(self.first_five(), self.prog, self.meter) } else { 0 };
        self.envy = if self.prog > 0 { self.neighbour().map_or(0, envy) } else { 0 };
        back += self.prog_paid + self.envy;
        if !self.folded {
            let qualify = self.qualifies();
            match p.cmp(&d) {
                core::cmp::Ordering::Greater => {
                    back += 2 * self.play;
                    back += if qualify { 2 * self.ante } else { self.ante };
                    back += blind + blind_odds(p).map_or(0, |o| o.winnings(blind));
                }
                core::cmp::Ordering::Equal => back += self.play + self.ante + blind,
                core::cmp::Ordering::Less => if !qualify { back += self.ante },
            }
        }
        self.street = Street::Done;
        self.returned = back;
        back
    }
}

impl TableGame for Uth {
    fn name(&self) -> &'static [u8] { b"Ultimate Texas Hold'em" }
    fn start_label(&self) -> &'static [u8] { b"Deal" }
    fn spots(&self) -> &'static [Spot] { &SPOTS }
    fn limits(&self) -> Limits { LIMITS }
    fn chips(&self) -> &'static [u32] { &CHIPS }
    fn stake(&self, slip: &BetSlip) -> u32 { slip.total() + slip.amount(ANTE) }
    fn pays(&self, spot: &Spot) -> Option<Odds> { if spot.id == ANTE { Some(spot.odds) } else { None } }
    fn check(&self, slip: &BetSlip) -> Result<(), SlipError> {
        if slip.amount(ANTE) == 0 { Err(SlipError::BelowMin) } else { Ok(()) }
    }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.ante = slip.amount(ANTE);
        self.trips = slip.amount(TRIPS);
        self.prog = slip.amount(PROG);
        self.prog_paid = 0;
        self.envy = 0;
        self.play = 0;
        self.folded = false;
        self.staked = 2 * self.ante + self.trips + self.prog;
        self.returned = 0;
        if !self.stacked { self.deck.reshuffle(); }
        self.stacked = false;
        self.player = [self.deck.draw(), self.deck.draw()];
        self.dealer = [self.deck.draw(), self.deck.draw()];
        for c in self.board.iter_mut() { *c = self.deck.draw(); }
        for c in self.others.iter_mut().flatten() { *c = self.deck.draw(); }
        self.street = Street::Preflop;
        Step::Continue
    }
    fn actions(&self, bank: &mut dyn Bank, out: &mut Actions) {
        let have = bank.balance().unwrap_or(0);
        let afford = |m: u32| have >= (m * self.ante) as i64;
        match self.street {
            Street::Preflop => {
                out.push(CHECK).text(b"Check");
                for m in [3, 4] { if afford(m) { out.push(m as u8).text(b"Bet ").int(m as i64).text(b"x: ").dollars((m * self.ante) as i64); } }
            }
            Street::Flop => {
                out.push(CHECK).text(b"Check");
                if afford(2) { out.push(BET2).text(b"Bet 2x: ").dollars(2 * self.ante as i64); }
            }
            Street::River => {
                if afford(1) { out.push(BET1).text(b"Bet 1x: ").dollars(self.ante as i64); }
                out.push(FOLD).text(b"Fold (lose ante and blind)");
            }
            _ => {}
        }
    }
    fn act(&mut self, bank: &mut dyn Bank, id: u8) -> Result<Step, Refusal> {
        if !self.allowed(id) { return Err(Refusal::Unavailable); }
        match id {
            CHECK => {
                self.street = if self.street == Street::Preflop { Street::Flop } else { Street::River };
                Ok(Step::Continue)
            }
            FOLD => { self.folded = true; Ok(Step::Settled(self.settle())) }
            m => {
                let bet = m as u32 * self.ante;
                if !bank.take(bet) { return Err(Refusal::Funds); }
                self.play = bet;
                self.staked += bet;
                Ok(Step::Settled(self.settle()))
            }
        }
    }
    fn finish_now(&mut self) -> Option<u32> {
        if matches!(self.street, Street::Preflop | Street::Flop | Street::River) {
            self.folded = true;
            Some(self.settle())
        } else {
            None
        }
    }
    fn describe(&self, _: bool, out: &mut Lines) {
        if self.street == Street::Idle {
            out.next().text(b"Blind pays: royal 500:1, str flush 50:1, quads 10:1, full house 3:1, flush 3:2, straight 1:1");
            out.next().text(b"Trips pays: royal 50, str flush 40, quads 30, full house 8, flush 7, straight 4, trips 3");
            out.next().text(b"Dealer needs a pair; if not, the ante pushes");
            return;
        }
        let done = self.street == Street::Done;
        let l = out.next();
        l.text(b"You: ");
        write_cards(&self.player, l);
        if let Some(v) = self.visible() { l.text(b"  ("); v.write(l); l.text(b")"); }
        let l = out.next();
        l.text(b"Board: ");
        write_cards(&self.board[..self.shown()], l);
        for i in self.shown()..5 { if i > 0 { l.text(b" "); } l.text(b"?"); }
        let l = out.next();
        l.text(b"Dealer: ");
        if done {
            write_cards(&self.dealer, l);
            l.text(b"  (");
            self.hand(&self.dealer).write(l);
            l.text(if self.qualifies() { b")" as &[u8] } else { b", doesn't qualify)" });
        } else {
            l.text(b"? ?");
        }
        let l = out.next();
        l.text(b"Ante ").dollars(self.ante as i64).text(b"  Blind ").dollars(self.ante as i64);
        if self.play > 0 { l.text(b"  Play ").dollars(self.play as i64); }
        if self.trips > 0 { l.text(b"  Trips ").dollars(self.trips as i64); }
        if self.prog > 0 { l.text(b"  Progressive ").dollars(self.prog as i64); }
        if done && self.folded { out.next().text(b"Folded"); }
    }
    fn result(&self, out: &mut LogLine) {
        let p = self.hand(&self.player);
        let d = self.hand(&self.dealer);
        if self.folded {
            out.text(b"Folded; the dealer had ");
            d.write(out);
        } else if p > d {
            out.text(b"You win: ");
            p.write(out);
            out.text(b" beats ");
            d.write(out);
        } else if p < d {
            out.text(b"Dealer wins: ");
            d.write(out);
            out.text(b" beats ");
            p.write(out);
        } else {
            out.text(b"Tie: ");
            p.write(out);
        }
        if !self.folded && !self.qualifies() { out.text(b"; dealer doesn't qualify"); }
        if self.prog_paid > 0 { out.text(b"; the progressive pays ").dollars(self.prog_paid as i64); }
        if self.envy > 0 { out.text(b"; the envy pays ").dollars(self.envy as i64); }
    }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.returned }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

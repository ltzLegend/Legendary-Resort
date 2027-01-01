//! No-limit Texas Hold'em for the casino plugin: the player and five bots, six-handed.
//!
//! - The player buys in from the wallet (the slip's one spot), up to the table's
//!   maximum, and can top up between hands. The stack stays at the table between hands
//!   (TableGame::held) and comes back to the wallet on leaving. A player who walks away
//!   mid-hand folds; the hand plays out at once.
//! - No rake: the bots are the house. A bot that drops below the big blind leaves after
//!   the hand and a new one sits down with a fresh buy-in.
//! - Rules: the button moves every hand and the blinds follow it. A raise must be at
//!   least the size of the last one (the big blind at least). An all-in for less than a
//!   full raise doesn't reopen the betting for players who already acted. Bets nobody
//!   called go back. Side pots go to the best hand among the players in each; a split
//!   pot's odd chip goes to the first winner after the button.
#![allow(dead_code)]

use crate::cards::*;
use crate::core_lib::*;
use crate::poker::*;
use crate::table::*;
use crate::wager::*;

#[path = "bots.rs"]
pub mod bots;
use bots::{Move, Style, View};
#[path = "tour.rs"]
pub mod tour;
use tour::Tour;

pub const SEATS: usize = 6;
pub const PLAYER: usize = 0;

#[derive(Debug, PartialEq, Eq)]
pub struct Stakes {
    pub name: &'static [u8],
    pub small: u32,
    pub big: u32,
    pub min_buy: u32,
    pub max_buy: u32,
    pub spots: [Spot; 1],
    pub chips: [u32; 3],
}

/// Buy-ins from 40 to 200 big blinds.
pub const fn stakes(name: &'static [u8], small: u32, big: u32, chips: [u32; 3]) -> Stakes {
    Stakes { name, small, big, min_buy: 40 * big, max_buy: 200 * big, spots: [Spot::new(0, b"Buy in or top up", Odds::EVEN, 1, chips[0], 200 * big)], chips }
}
pub static LOW: Stakes = stakes(b"Hold'em $2/$5", 2, 5, [25, 100, 500]);
pub static MIDDLE: Stakes = stakes(b"Hold'em $5/$10", 5, 10, [50, 250, 1000]);
pub static HIGH: Stakes = stakes(b"Hold'em $25/$50", 25, 50, [250, 1000, 5000]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    pub name: &'static [u8],
    pub style: Option<Style>,
    pub stack: u32,
    /// This street's bet, and everything put in this hand.
    pub bet: u32,
    pub put_in: u32,
    pub cards: [Card; 2],
    pub folded: bool,
    /// Acted since the last full raise.
    pub acted: bool,
    /// Won this hand, for the panel.
    pub won: u32,
}

impl Seat {
    const EMPTY: Seat = Seat { name: b"", style: None, stack: 0, bet: 0, put_in: 0, cards: [0; 2], folded: true, acted: false, won: 0 };
    pub fn can_act(&self) -> bool { !self.folded && self.stack > 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Idle, Hand, Done }

/// The player's choices, as action ids.
pub const FOLD: u8 = 0;
pub const CALL: u8 = 1;
pub const MIN_RAISE: u8 = 2;
pub const HALF_POT: u8 = 3;
pub const POT: u8 = 4;
pub const ALL_IN: u8 = 5;

pub const THINK_MS: (u32, u32) = (600, 1200);
pub const QUICK_MS: (u32, u32) = (250, 450);
pub const DEFAULT_TRIALS: u32 = 150;

#[derive(Clone, Debug, PartialEq)]
pub struct Holdem {
    pub stakes: &'static Stakes,
    deck: Shoe,
    rng: Rng,
    pub seats: [Seat; SEATS],
    pub button: usize,
    pub board: [Card; 5],
    /// Board cards dealt so far: 0, 3, 4 or 5.
    pub shown: usize,
    pub phase: Phase,
    pub to_act: usize,
    /// The street's bet to match, and the size of its last full raise.
    pub current: u32,
    pub min_raise: u32,
    next_at: Option<u64>,
    pub said: [LogLine; 2],
    outcome: LogLine,
    /// Of the last pot: what nobody had called, and went back to him who bet it.
    pub returned: u32,
    /// Monte Carlo deals per bot decision after the flop.
    pub trials: u32,
    /// Empty chairs, one bit a seat: no cards, no blinds, nobody new sits down there. The player's own seat is never one.
    pub away: u8,
    /// The first seat plays by itself as well (a table that plays for the eye).
    pub alone: bool,
    /// The Final Table is a tournament; everywhere else the chips are money.
    pub tour: Option<Tour>,
    stacked: bool,
    start_stack: u32,
    topup: u32,
    /// Chips new bots brought, and chips leaving bots took (tests).
    pub bots_in: u64,
    pub bots_out: u64,
}

impl Holdem {
    pub fn new(stakes: &'static Stakes, seed: u64) -> Self {
        let mut h = Holdem {
            stakes, deck: Shoe::new(1, 0, seed, 0x401D), rng: Rng::new(seed, 0xB075), seats: [Seat::EMPTY; SEATS], button: 0, board: [0; 5],
            shown: 0, phase: Phase::Idle, to_act: 0, current: 0, min_raise: 0, next_at: None, said: [LogLine::new(); 2], outcome: LogLine::new(), returned: 0,
            trials: DEFAULT_TRIALS, away: 0, alone: false, tour: None, stacked: false, start_stack: 0, topup: 0, bots_in: 0, bots_out: 0,
        };
        h.seats[PLAYER].name = b"You";
        let mut styles = Style::ALL;
        h.rng.shuffle(&mut styles);
        for (i, &s) in styles.iter().enumerate() { h.seat_bot(i + 1, s); }
        h.bots_in = 0;
        h.button = h.rng.below(SEATS as u32) as usize;
        h
    }

    fn seat_bot(&mut self, i: usize, style: Style) {
        let st = self.stakes;
        let steps = (st.max_buy - st.min_buy) / st.big;
        let stack = st.min_buy + st.big * self.rng.below(steps + 1);
        let names = style.names();
        let pick = self.rng.below(3) as usize;
        // Not a name already at the table.
        let free = (0..3).map(|k| names[(pick + k) % 3]).find(|n| self.seats.iter().all(|s| s.name != *n));
        let name = free.unwrap_or(names[pick]);
        self.seats[i] = Seat { name, style: Some(style), stack, ..Seat::EMPTY };
        self.bots_in += stack as u64;
    }

    /// For tests: the next deal, seat by seat from the small blind (two cards each),
    /// then the five board cards.
    pub fn stack(&mut self, order: &[Card]) { self.deck.stack(order, card(1, 0)); self.stacked = true; }

    pub fn pot(&self) -> u32 { self.seats.iter().map(|s| s.put_in).sum() }
    pub fn next_seat(i: usize) -> usize { (i + 1) % SEATS }
    fn gone(&self, i: usize) -> bool { i != PLAYER && self.away >> i & 1 != 0 || !self.plays(i) }
    /// The blinds of this hand.
    pub fn small(&self) -> u32 { self.tour.as_ref().map_or(self.stakes.small, |t| t.blinds().0) }
    pub fn big(&self) -> u32 { self.tour.as_ref().map_or(self.stakes.big, |t| t.blinds().1) }
    /// The next seat that gets cards: in a tournament the empty chairs are passed over.
    fn next_in(&self, i: usize) -> usize {
        let mut k = Self::next_seat(i);
        if self.tour.is_some() { for _ in 0..SEATS { if !self.gone(k) { break; } k = Self::next_seat(k); } }
        k
    }
    fn live(&self) -> usize { self.seats.iter().filter(|s| !s.folded).count() }
    fn can_act_count(&self) -> usize { self.seats.iter().filter(|s| s.can_act()).count() }
    /// Two players left in a tournament: the button is the small blind.
    pub fn small_blind(&self) -> usize { if self.tour.as_ref().is_some_and(|t| t.left() == 2) { self.button } else { self.next_in(self.button) } }
    pub fn big_blind(&self) -> usize { self.next_in(self.small_blind()) }

    /// Start a new line of table talk with a seat's name.
    fn say(&mut self, seat: usize) {
        self.said[1] = self.said[0];
        self.said[0].clear();
        self.said[0].text(self.seats[seat].name).text(b" ");
    }

    /// An amount at the end of what was said last.
    fn tell(&mut self, v: u32) { let mut l = self.said[0]; self.money(&mut l, v); self.said[0] = l; }

    fn put(&mut self, seat: usize, amount: u32) {
        let s = &mut self.seats[seat];
        let a = amount.min(s.stack);
        s.stack -= a;
        s.bet += a;
        s.put_in += a;
    }

    fn deal_hand(&mut self) {
        if let Some(t) = self.tour.as_mut() { t.hand += 1; t.fell = 0; let s = self.seats.map(|s| s.stack); self.tour.as_mut().unwrap().had = s; }
        // Bots that can't cover the big blind leave; new ones sit down.
        for i in 1..if self.tour.is_some() { 1 } else { SEATS } {
            if self.gone(i) { self.bots_out += self.seats[i].stack as u64; self.seats[i].stack = 0; continue; }
            if self.seats[i].stack < self.stakes.big {
                self.bots_out += self.seats[i].stack as u64;
                let style = Style::ALL[self.rng.below(5) as usize];
                self.seat_bot(i, style);
                let stack = self.seats[i].stack;
                self.say(i);
                self.said[0].text(b"sits down with ").dollars(stack as i64);
            }
        }
        self.button = self.next_in(self.button);
        if !self.stacked { self.deck.reshuffle(); }
        self.stacked = false;
        let first = self.small_blind();
        self.returned = 0;
        for k in 0..SEATS {
            let i = (first + k) % SEATS;
            let gone = self.gone(i);
            let s = &mut self.seats[i];
            s.bet = 0;
            s.put_in = 0;
            s.won = 0;
            s.acted = false;
            s.folded = gone;
        }
        for k in 0..SEATS { let i = (first + k) % SEATS; self.seats[i].cards = [self.deck.draw(), self.deck.draw()]; }
        for c in self.board.iter_mut() { *c = self.deck.draw(); }
        self.shown = 0;
        self.phase = Phase::Hand;
        self.outcome.clear();
        let (sb, bb) = (self.small_blind(), self.big_blind());
        let (small, big) = (self.small(), self.big());
        self.put(sb, small);
        self.put(bb, big);
        self.current = big;
        self.min_raise = big;
        self.to_act = bb;
        self.next_at = None;
        self.pass_turn();
    }

    /// The street's betting is over when every player who can still act has acted
    /// since the last full raise and matched the bet.
    fn street_over(&self) -> bool {
        self.seats.iter().all(|s| !s.can_act() || (s.acted && s.bet == self.current))
    }

    /// Move the turn on: to the next player who must act, or the next street, or the
    /// end of the hand.
    fn pass_turn(&mut self) {
        loop {
            if self.live() == 1 { return self.end_uncontested(); }
            if !self.street_over() {
                let mut i = Self::next_seat(self.to_act);
                for _ in 0..SEATS {
                    let s = &self.seats[i];
                    if s.can_act() && (!s.acted || s.bet < self.current) { break; }
                    i = Self::next_seat(i);
                }
                // Nobody else to act but one player who has as much in the middle as anybody still in the hand (a blind
                // that is all in may be less than the blind asked for): there is nothing to answer, run it out.
                let most = self.seats.iter().enumerate().filter(|(k, s)| *k != i && !s.folded).map(|(_, s)| s.bet).max().unwrap_or(0);
                if self.can_act_count() <= 1 && self.seats[i].bet >= most.min(self.current) {
                    // fall through to the next street
                } else {
                    self.to_act = i;
                    self.next_at = None;
                    return;
                }
            }
            if self.shown == 5 { return self.showdown(); }
            self.shown = if self.shown == 0 { 3 } else { self.shown + 1 };
            for s in self.seats.iter_mut() { s.bet = 0; s.acted = false; }
            self.current = 0;
            self.min_raise = self.big();
            self.to_act = self.button;
            if self.can_act_count() <= 1 {
                // Everyone else is all in: deal on without betting.
                for s in self.seats.iter_mut() { s.acted = true; }
            }
        }
    }

    /// Whether the seat to act may raise: not after acting, facing only a short all-in.
    fn may_raise(&self, seat: usize) -> bool {
        let s = &self.seats[seat];
        s.stack > self.current.saturating_sub(s.bet) && !s.acted
    }

    /// Apply a move for the seat to act. Illegal moves become the nearest legal one
    /// (check for a fold that isn't needed, call for a raise that isn't allowed).
    pub fn apply(&mut self, mv: Move) {
        let i = self.to_act;
        let to_call = self.current.saturating_sub(self.seats[i].bet);
        let mv = match mv {
            Move::Fold if to_call == 0 => Move::Check,
            Move::Check if to_call > 0 => Move::Call,
            Move::RaiseTo(_) if !self.may_raise(i) => Move::Call,
            Move::RaiseTo(t) if t <= self.current => Move::Call,
            m => m,
        };
        match mv {
            Move::Fold => { self.seats[i].folded = true; self.say(i); self.said[0].text(b"folds"); }
            Move::Check => { self.say(i); self.said[0].text(b"checks"); }
            Move::Call => {
                let paid = to_call.min(self.seats[i].stack);
                self.put(i, paid);
                self.say(i);
                self.said[0].text(b"calls ");
                self.tell(paid);
                if self.seats[i].stack == 0 { self.said[0].text(b", all in"); }
            }
            Move::RaiseTo(t) => {
                let s = self.seats[i];
                let max_to = s.bet + s.stack;
                let full = self.current + self.min_raise;
                // Below a full raise only as an all-in.
                let t = if t >= max_to { max_to } else { t.max(full).min(max_to) };
                self.put(i, t - s.bet);
                let raise = t - self.current;
                let opening = self.current == 0;
                if raise >= self.min_raise {
                    self.min_raise = raise;
                    for (k, o) in self.seats.iter_mut().enumerate() { if k != i { o.acted = false; } }
                }
                self.current = t;
                self.say(i);
                self.said[0].text(if opening { b"bets " as &[u8] } else { b"raises to " });
                self.tell(t);
                if self.seats[i].stack == 0 { self.said[0].text(b", all in"); }
            }
        }
        self.seats[i].acted = true;
        self.pass_turn();
    }

    fn end_uncontested(&mut self) {
        let w = self.seats.iter().position(|s| !s.folded).unwrap_or(PLAYER);
        let pot = self.pot();
        let (who, back) = uncalled(self.seats.map(|s| s.put_in));
        self.returned = back;
        self.seats[w].stack += pot;
        self.seats[w].won = pot;
        self.outcome.clear();
        let mut l = LogLine::new();
        l.text(self.seats[w].name).text(if w == PLAYER { b" win " as &[u8] } else { b" wins " });
        self.money(&mut l, pot - if who == w { back } else { 0 });
        self.outcome = l;
        self.finish();
    }

    fn showdown(&mut self) {
        let values: [Value; SEATS] = core::array::from_fn(|i| {
            let mut seven = [0; 7];
            seven[..2].copy_from_slice(&self.seats[i].cards);
            seven[2..].copy_from_slice(&self.board);
            best(&seven)
        });
        let put = self.seats.map(|s| s.put_in);
        let live = self.seats.map(|s| !s.folded);
        let won = split_pots(put, live, values, self.button);
        for i in 0..SEATS { self.seats[i].stack += won[i]; self.seats[i].won = won[i]; }
        // What nobody called was his own all the time: it is no win.
        let (who, back) = uncalled(put);
        self.returned = back;
        let won: [u32; SEATS] = core::array::from_fn(|i| won[i] - if i == who { back } else { 0 });
        // The biggest winner, for the toast.
        let top = (0..SEATS).max_by_key(|&i| (won[i], i == PLAYER)).unwrap_or(PLAYER);
        self.outcome.clear();
        let mut l = LogLine::new();
        l.text(self.seats[top].name).text(if top == PLAYER { b" win " as &[u8] } else { b" wins " });
        self.money(&mut l, won[top]);
        self.outcome = l;
        self.outcome.text(b" with ");
        values[top].write(&mut self.outcome);
        self.finish();
    }

    fn finish(&mut self) {
        self.phase = Phase::Done;
        self.shown = if self.live() > 1 { 5 } else { self.shown };
        for s in self.seats.iter_mut() { s.bet = 0; s.put_in = 0; }
        self.count_out();
    }

    fn view(&self, seat: usize) -> View<'_> {
        let s = &self.seats[seat];
        View {
            cards: s.cards, board: &self.board[..self.shown], pot: self.pot(), to_call: self.current.saturating_sub(s.bet),
            current: self.current, min_to: self.current + self.min_raise, max_to: s.bet + s.stack, big: self.big(),
            opponents: self.live() - 1, can_raise: self.may_raise(seat),
        }
    }

    /// The bot to act makes its move.
    pub fn bot_turn(&mut self) {
        let i = self.to_act;
        let style = self.seats[i].style.unwrap_or(Style::Tight);
        let mut rng = self.rng.clone();
        let mv = match (style, &self.tour) {
            (Style::Champ, Some(t)) => {
                let duel = !self.seats[PLAYER].folded && self.live() == 2;
                let late = self.last_word(i);
                bots::champ(&self.view(i), &bots::Knows { duel, late, read: t.read, raised: self.shown > 0 && self.pot() > 6 * self.big() }, self.trials.max(400).min(self.trials * 3), &mut rng)
            }
            _ => bots::decide(style, &self.view(i), self.trials, &mut rng),
        };
        self.rng = rng;
        self.apply(mv);
    }

    /// Nobody acts behind this seat any more in this street.
    fn last_word(&self, i: usize) -> bool {
        let mut k = Self::next_seat(self.button);
        let mut last = i;
        for _ in 0..SEATS { if self.seats[k].can_act() { last = k; } k = Self::next_seat(k); }
        last == i
    }

    /// Bot turns until the player's turn or the end of the hand.
    fn play_bots_now(&mut self) {
        let mut guard = 0;
        while self.phase == Phase::Hand && (self.to_act != PLAYER || self.seats[PLAYER].folded) && guard < 1000 {
            if self.to_act == PLAYER { break; }
            self.bot_turn();
            guard += 1;
        }
    }

    /// The player's choices, with their labels.
    pub fn choices(&self, out: &mut Actions) {
        if self.phase != Phase::Hand || self.to_act != PLAYER { return; }
        let me = &self.seats[PLAYER];
        let to_call = self.current.saturating_sub(me.bet);
        let max_to = me.bet + me.stack;
        if to_call > 0 {
            let l = out.push(CALL);
            if me.stack <= to_call { l.text(b"Call all in "); self.money(l, me.stack); } else { l.text(b"Call "); self.money(l, to_call); }
        } else {
            out.push(CALL).text(b"Check");
        }
        // Giving up the hand is never what the first button does.
        if !self.may_raise(PLAYER) { if to_call > 0 { out.push(FOLD).text(b"Fold"); } return; }
        let word: &[u8] = if self.current == 0 { b"Bet " } else { b"Raise to " };
        let min_to = self.current + self.min_raise;
        let mut last = self.current;
        for (id, to) in [(MIN_RAISE, min_to), (HALF_POT, self.pot_raise(true)), (POT, self.pot_raise(false))] {
            if to > last && to < max_to && to >= min_to {
                let l = out.push(id);
                l.text(word);
                self.money(l, to);
                if id == HALF_POT { l.text(b" (half pot)"); }
                if id == POT { l.text(b" (pot)"); }
                last = to;
            }
        }
        self.money(out.push(ALL_IN).text(b"All in "), max_to);
        if to_call > 0 { out.push(FOLD).text(b"Fold"); }
    }

    /// A raise to the pot (after calling), or half of it.
    fn pot_raise(&self, half: bool) -> u32 {
        let to_call = self.current.saturating_sub(self.seats[PLAYER].bet);
        let size = self.pot() + to_call;
        self.current + if half { size / 2 } else { size }
    }

    /// What the session does next: the round goes on, or is over and pays (a tournament's prize; at the money tables the chips
    /// stay in front of the player).
    fn step(&self) -> Step { if self.phase == Phase::Done { Step::Settled(self.returned()) } else { Step::Continue } }

    fn think_ms(&mut self) -> u64 {
        let (a, b) = if self.seats[PLAYER].folded { QUICK_MS } else { THINK_MS };
        (a + self.rng.below(b - a + 1)) as u64
    }

    fn position(&self, i: usize) -> &'static [u8] {
        if i == self.button { b" (button)" } else if i == self.small_blind() { b" (small blind)" } else if i == self.big_blind() { b" (big blind)" } else { b"" }
    }
}

/// The uncalled part of the biggest bet, and whose it is.
pub fn uncalled(put: [u32; SEATS]) -> (usize, u32) {
    let top = (0..SEATS).max_by_key(|&i| put[i]).unwrap_or(0);
    let second = (0..SEATS).filter(|&i| i != top).map(|i| put[i]).max().unwrap_or(0);
    (top, put[top] - second)
}

/// Share out the pots: `put` is what each seat put in, `live` who is still in, and
/// `values` their hands. Bets nobody matched go back first. Each layer of the pot goes
/// to the best live hand among the seats that put that much in; a split's odd chips go
/// to the first winners after the button.
pub fn split_pots(put: [u32; SEATS], live: [bool; SEATS], values: [Value; SEATS], button: usize) -> [u32; SEATS] {
    let mut won = [0u32; SEATS];
    let mut put = put;
    let (top, back) = uncalled(put);
    won[top] += back;
    put[top] -= back;
    let mut levels = put;
    levels.sort_unstable();
    let mut prev = 0;
    for &level in levels.iter() {
        if level <= prev { continue; }
        let layer: u32 = put.iter().map(|&p| p.min(level) - p.min(prev)).sum();
        let mut eligible: [bool; SEATS] = core::array::from_fn(|i| live[i] && put[i] >= level);
        if !eligible.contains(&true) { eligible = live; }
        let best = (0..SEATS).filter(|&i| eligible[i]).map(|i| values[i]).max().unwrap_or(Value(0));
        let winners: [bool; SEATS] = core::array::from_fn(|i| eligible[i] && values[i] == best);
        let n = winners.iter().filter(|&&w| w).count() as u32;
        let (share, mut odd) = (layer / n, layer % n);
        for k in 1..=SEATS {
            let i = (button + k) % SEATS;
            if !winners[i] { continue; }
            won[i] += share + if odd > 0 { 1 } else { 0 };
            odd = odd.saturating_sub(1);
        }
        prev = level;
    }
    won
}

impl TableGame for Holdem {
    fn name(&self) -> &'static [u8] { self.stakes.name }
    fn start_label(&self) -> &'static [u8] { if self.tour.as_ref().is_some_and(|t| !t.begun || t.over) { b"Shuffle up and deal" } else { b"Deal the next hand" } }
    fn spots(&self) -> &'static [Spot] { &self.stakes.spots }
    fn limits(&self) -> Limits { Limits { min: self.stakes.chips[0], max: self.stakes.max_buy } }
    fn chips(&self) -> &'static [u32] { &self.stakes.chips }
    fn pays(&self, _: &Spot) -> Option<Odds> { None }
    fn check(&self, slip: &BetSlip) -> Result<(), SlipError> {
        let have = self.seats[PLAYER].stack;
        let add = slip.amount(0);
        if let Some(t) = &self.tour { return if t.begun && !t.over { if add == 0 { Ok(()) } else { Err(SlipError::SpotMax) } } else if add == tour::ENTRY { Ok(()) } else { Err(SlipError::BelowMin) }; }
        if have == 0 && add < self.stakes.min_buy { return Err(SlipError::BelowMin); }
        // the maximum limits buying in and topping up; a stack that grew past it by winning plays on
        if add > 0 && have + add > self.stakes.max_buy { return Err(SlipError::SpotMax); }
        if have + add < self.stakes.big { return Err(SlipError::BelowMin); }
        Ok(())
    }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.topup = self.stake(slip);
        if self.tour.is_some() { if slip.amount(0) > 0 { self.sit_down(); } } else { self.seats[PLAYER].stack += self.topup; }
        self.start_stack = self.seats[PLAYER].stack;
        self.deal_hand();
        self.step()
    }
    fn stake(&self, slip: &BetSlip) -> u32 { if self.tour.as_ref().is_some_and(|t| t.ticket) { 0 } else { slip.total() } }
    fn actions(&self, _: &mut dyn Bank, out: &mut Actions) { self.choices(out); }
    fn act(&mut self, _: &mut dyn Bank, id: u8) -> Result<Step, Refusal> {
        let mut a = Actions::default();
        self.choices(&mut a);
        if !a.has(id) { return Err(Refusal::Unavailable); }
        let me = self.seats[PLAYER];
        let facing = self.current > me.bet;
        if let Some(t) = self.tour.as_mut() {
            t.read.acts += 1; t.read.raises += (id > CALL) as u32;
            if facing { t.read.faced += 1; t.read.folds += (id == FOLD) as u32; }
        }
        let mv = match id {
            FOLD => Move::Fold,
            CALL => if self.current > me.bet { Move::Call } else { Move::Check },
            MIN_RAISE => Move::RaiseTo(self.current + self.min_raise),
            HALF_POT => Move::RaiseTo(self.pot_raise(true)),
            POT => Move::RaiseTo(self.pot_raise(false)),
            _ => Move::RaiseTo(me.bet + me.stack),
        };
        self.apply(mv);
        Ok(self.step())
    }
    fn advance(&mut self, _: &mut dyn Bank, now: u64) -> Option<Step> {
        if self.phase != Phase::Hand || self.to_act == PLAYER && !self.alone { return None; }
        let due = match self.next_at { Some(t) => t, None => { let t = now + self.think_ms(); self.next_at = Some(t); t } };
        if now < due { return None; }
        self.bot_turn();
        if self.phase == Phase::Done { Some(self.step()) } else { None }
    }
    fn finish_now(&mut self) -> Option<u32> {
        if self.phase != Phase::Hand { return None; }
        let mut guard = 0;
        while self.phase == Phase::Hand && guard < 1000 {
            if self.to_act == PLAYER { self.apply(Move::Fold); } else { self.play_bots_now(); }
            guard += 1;
        }
        Some(self.returned())
    }
    fn describe(&self, _: bool, out: &mut Lines) {
        let st = self.stakes;
        let l = out.next();
        l.text(b"Blinds ");
        self.money(l, self.small());
        self.money(l.text(b"/"), self.big());
        if self.phase == Phase::Idle {
            l.text(b"; buy in ").dollars(st.min_buy as i64).text(b" to ").dollars(st.max_buy as i64);
        } else {
            if self.phase == Phase::Hand { self.money(l.text(b"   Pot "), self.pot()); }
            l.text(b"   Board: ");
            if self.shown == 0 { l.text(b"-"); } else { write_cards(&self.board[..self.shown], l); }
        }
        for i in 0..SEATS {
            let s = &self.seats[i];
            let l = out.next();
            if i == PLAYER { l.text(b"You"); } else { l.text(s.name).text(b", ").text(s.style.map_or(b"" as &[u8], |x| x.word())); }
            if self.phase != Phase::Idle { l.text(self.position(i)); }
            self.money(l.text(b": "), s.stack);
            if self.phase == Phase::Idle { continue; }
            if s.bet > 0 { self.money(l.text(b"  bet "), s.bet); }
            let showdown = self.phase == Phase::Done && self.live() > 1 && !s.folded;
            if i == PLAYER || showdown {
                l.text(b"  ");
                write_cards(&s.cards, l);
            }
            if s.folded { l.text(b"  folded"); } else if s.stack == 0 && self.phase == Phase::Hand { l.text(b"  all in"); }
            if s.won > 0 { self.money(l.text(b"  won "), s.won); }
            if self.phase == Phase::Hand && self.to_act == i && i != PLAYER { l.text(b"  ..."); }
        }
        let l = out.next();
        if self.phase == Phase::Done { l.text(self.outcome.bytes()); } else { l.text(self.said[0].bytes()); }
    }
    fn result(&self, out: &mut LogLine) {
        out.text(self.outcome.bytes());
        if let Some(t) = &self.tour {
            if t.over { out.text(b".  You finish ").text(tour::ordinal(t.place[PLAYER])); if t.prize > 0 { out.text(b" and win ").dollars(t.prize as i64); } }
            else if t.fell != 0 { for i in 1..SEATS { if t.fell >> i & 1 != 0 { out.text(b".  ").text(self.seats[i].name).text(if t.place[i] == 0 { b" buys back in" as &[u8] } else { b" is out" }); } } }
            return;
        }
        let net = self.net();
        if net != 0 { out.text(if net > 0 { b"; you're up " as &[u8] } else { b"; you're down " }).dollars(net.abs()); }
    }
    fn staked(&self) -> u32 { self.topup }
    fn returned(&self) -> u32 { self.tour.as_ref().map_or(0, |t| t.prize) }
    fn net(&self) -> i64 { self.seats[PLAYER].stack as i64 - self.start_stack as i64 }
    fn held(&self) -> u32 { if self.tour.is_some() { return 0; } self.seats[PLAYER].stack + if self.phase == Phase::Hand { self.seats[PLAYER].put_in } else { 0 } }
    /// Tournament chips are no money: the chair is kept, nothing is paid.
    fn cash_out(&mut self) -> u32 { if self.tour.is_some() { return 0; } core::mem::take(&mut self.seats[PLAYER].stack) }
    fn can_start_empty(&self) -> bool { if let Some(t) = &self.tour { return t.begun && !t.over; } self.seats[PLAYER].stack >= self.stakes.big }
    fn riding(&self, _: u8) -> u32 { if self.tour.is_some() { 0 } else { self.seats[PLAYER].stack } }
    fn spot_open(&self, _: u8) -> bool { self.tour.as_ref().map_or(true, |t| !t.begun || t.over) }
    fn spot_max(&self, _: &Spot) -> u32 { if self.tour.is_some() { return self.stakes.max_buy; } self.stakes.max_buy.saturating_sub(self.seats[PLAYER].stack) }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[cfg(test)]
#[path = "tour_tests.rs"]
mod tour_tests;

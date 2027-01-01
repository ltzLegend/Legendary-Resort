//! The hold'em bots: five styles, each deciding from what a player at the table could
//! know (its own cards, the board, the pot and the bets), never from other hands.
//!
//! Before the flop a bot scores its two cards with the Chen formula. After it, a bot
//! estimates its equity: it deals the unseen cards at random many times and counts how
//! often its hand beats every live opponent's, then weighs that against the pot odds.
#![allow(dead_code)]

use crate::cards::*;
use crate::core_lib::*;
use crate::poker::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style { Tight, Loose, Rock, Station, Maniac, /** only at The Final Table */ Champ }

impl Style {
    pub const ALL: [Style; 5] = [Style::Tight, Style::Loose, Style::Rock, Style::Station, Style::Maniac];
    /// How the panel describes them.
    pub fn word(self) -> &'static [u8] {
        match self { Style::Tight => b"sharp", Style::Loose => b"loose", Style::Rock => b"careful", Style::Station => b"calls a lot", Style::Maniac => b"wild", Style::Champ => b"the champion" }
    }
    pub fn names(self) -> [&'static [u8]; 3] {
        match self {
            Style::Tight => [b"Mia", b"Owen", b"Priya"],
            Style::Loose => [b"Dex", b"Lola", b"Ravi"],
            Style::Rock => [b"Walt", b"Edna", b"Hugo"],
            Style::Station => [b"Benny", b"Gus", b"Tammy"],
            Style::Maniac => [b"Rocco", b"Jinx", b"Zed"],
            Style::Champ => [b"The Champ"; 3],
        }
    }
    fn params(self) -> Params {
        match self {
            Style::Tight => Params { play: 8, raise: 10, value: 0.62, margin: 0.04, bluff: 0.06, aggression: 0.8 },
            Style::Loose => Params { play: 5, raise: 8, value: 0.55, margin: 0.0, bluff: 0.15, aggression: 0.75 },
            Style::Rock => Params { play: 10, raise: 12, value: 0.72, margin: 0.1, bluff: 0.0, aggression: 0.5 },
            Style::Station => Params { play: 4, raise: 14, value: 0.8, margin: -0.12, bluff: 0.02, aggression: 0.3 },
            Style::Maniac => Params { play: 3, raise: 6, value: 0.45, margin: -0.04, bluff: 0.3, aggression: 0.95 },
            Style::Champ => Params { play: 6, raise: 9, value: 0.6, margin: 0.03, bluff: 0.18, aggression: 0.9 },
        }
    }
}

struct Params {
    /// Chen score to play a hand, and to raise with it.
    play: i32,
    raise: i32,
    /// Equity to bet or raise for value.
    value: f64,
    /// Call when equity beats the pot odds by this much.
    margin: f64,
    /// Chance to bet with nothing when checked to.
    bluff: f64,
    /// Chance to raise when the hand is good enough.
    aggression: f64,
}

/// A move at the table. RaiseTo is the bet's new total for the street.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move { Fold, Check, Call, RaiseTo(u32) }

/// What a bot can see when it is its turn.
#[derive(Clone, Copy, Debug)]
pub struct View<'a> {
    pub cards: [Card; 2],
    pub board: &'a [Card],
    /// Everything in the middle, this street's bets included.
    pub pot: u32,
    pub to_call: u32,
    /// The street's bet to match, the smallest raise to, and everything it has.
    pub current: u32,
    pub min_to: u32,
    pub max_to: u32,
    pub big: u32,
    pub opponents: usize,
    /// False when it may only call or fold (facing a short all-in after acting).
    pub can_raise: bool,
}

/// The Chen formula: about -1 for 7-2 offsuit to 20 for aces. Worked in half points
/// (no floating point maths in the plugin), rounded up at the end.
pub fn chen(cards: [Card; 2]) -> i32 {
    let (a, b) = { let r = cards.map(high_rank); (r[0].max(r[1]), r[0].min(r[1])) };
    let halves = |r: u8| -> i32 { match r { 14 => 20, 13 => 16, 12 => 14, 11 => 12, r => r as i32 } };
    let mut s = halves(a);
    if a == b { s = (s * 2).max(10); }
    if suit(cards[0]) == suit(cards[1]) { s += 4; }
    if a != b {
        let gap = a - b - 1;
        s -= match gap { 0 => 0, 1 => 2, 2 => 4, 3 => 8, _ => 10 };
        if gap <= 1 && a < 12 { s += 2; }
    }
    (s + 1).div_euclid(2)
}

/// The chance this hand wins against `opponents` random hands, ties counting half,
/// from `trials` random deals of the unseen cards.
pub fn equity(cards: [Card; 2], board: &[Card], opponents: usize, trials: u32, rng: &mut Rng) -> f64 {
    let opponents = opponents.clamp(1, 5);
    let mut unseen = [0u8; 52];
    let mut n = 0;
    for s in 0..4 { for r in 1..=13 {
        let c = card(r, s);
        if !cards.contains(&c) && !board.contains(&c) { unseen[n] = c; n += 1; }
    } }
    let need = 2 * opponents + (5 - board.len());
    let mut score = 0.;
    let mut seven = [0u8; 7];
    for _ in 0..trials.max(1) {
        for i in 0..need { let j = i + rng.below((n - i) as u32) as usize; unseen.swap(i, j); }
        let mut full = [0u8; 5];
        full[..board.len()].copy_from_slice(board);
        full[board.len()..].copy_from_slice(&unseen[2 * opponents..need]);
        seven[2..].copy_from_slice(&full);
        seven[..2].copy_from_slice(&cards);
        let mine = best(&seven);
        let mut top = Value(0);
        let mut ties = 0;
        for o in 0..opponents {
            seven[..2].copy_from_slice(&unseen[2 * o..2 * o + 2]);
            let v = best(&seven);
            if v > top { top = v; ties = 0; }
            if v == mine { ties += 1; }
        }
        if mine > top { score += 1.; } else if mine == top { score += 1. / (ties + 1) as f64; }
    }
    score / trials.max(1) as f64
}

fn clamp_to(view: &View, to: u32) -> Move {
    let to = to.max(view.min_to).min(view.max_to);
    if to <= view.current { if view.to_call == 0 { Move::Check } else { Move::Call } } else { Move::RaiseTo(to) }
}

fn call_or_check(view: &View) -> Move { if view.to_call == 0 { Move::Check } else { Move::Call } }
fn check_or_fold(view: &View) -> Move { if view.to_call == 0 { Move::Check } else { Move::Fold } }

/// What it still costs is small against what lies in the middle: nobody throws his cards away then, whatever they are.
fn committed(view: &View) -> bool {
    let left = view.max_to.saturating_sub(view.current.saturating_sub(view.to_call));
    let cost = view.to_call.min(left);
    cost > 0 && (cost as u64 * 9 <= view.pot as u64 || view.opponents == 1 && cost == left && cost as u64 * 4 <= view.pot as u64)
}

/// A bot's move.
pub fn decide(style: Style, view: &View, trials: u32, rng: &mut Rng) -> Move {
    match weigh(style, view, trials, rng) { Move::Fold if committed(view) => Move::Call, m => m }
}
fn weigh(style: Style, view: &View, trials: u32, rng: &mut Rng) -> Move {
    let p = style.params();
    let roll = |rng: &mut Rng| rng.below(1000) as f64 / 1000.;
    if view.board.is_empty() {
        let c = chen(view.cards);
        let raised = view.current > view.big;
        let bump = if raised { 2 } else { 0 } + if view.to_call > view.max_to.saturating_sub(view.current) / 3 + view.big { 2 } else { 0 };
        if c >= p.raise + bump && view.can_raise && roll(rng) < p.aggression {
            let to = if raised { view.current * 3 } else { 3 * view.big };
            return clamp_to(view, to);
        }
        if c >= p.play + bump { return call_or_check(view); }
        return check_or_fold(view);
    }
    let eq = equity(view.cards, view.board, view.opponents, trials, rng);
    if eq >= p.value && view.can_raise && roll(rng) < p.aggression {
        let size = (view.pot as f64 * (0.5 + 0.25 * roll(rng))) as u32;
        let all_in = eq > 0.85 && view.max_to < view.pot;
        return clamp_to(view, if all_in { view.max_to } else { view.current + size.max(view.big) });
    }
    if view.to_call == 0 {
        if view.can_raise && roll(rng) < p.bluff { return clamp_to(view, view.current + view.pot / 2); }
        return Move::Check;
    }
    let pot_odds = view.to_call as f64 / (view.pot + view.to_call) as f64;
    if eq >= pot_odds + p.margin || eq >= 0.999 { Move::Call } else { Move::Fold }
}

// ---- The champion ------------------------------------------------------------------------

/// What the champion takes into account besides his cards.
#[derive(Clone, Copy, Debug)]
pub struct Knows {
    /// Only the player is left against him.
    pub duel: bool,
    /// Nobody acts after him.
    pub late: bool,
    pub read: super::tour::Read,
    /// Somebody has raised in this hand: the others do not sit there with any two cards.
    pub raised: bool,
}

/// As `equity`, but the others hold cards one plays with: a hand below `floor` (Chen) is mostly thrown back.
pub fn equity_range(cards: [Card; 2], board: &[Card], opponents: usize, floor: i32, trials: u32, rng: &mut Rng) -> f64 {
    let opponents = opponents.clamp(1, 5);
    let mut unseen = [0u8; 52];
    let mut n = 0;
    for s in 0..4 { for r in 1..=13 { let c = card(r, s); if !cards.contains(&c) && !board.contains(&c) { unseen[n] = c; n += 1; } } }
    let mut score = 0.;
    let mut seven = [0u8; 7];
    for _ in 0..trials.max(1) {
        let mut at = 0;
        let pick = |unseen: &mut [u8; 52], at: usize, rng: &mut Rng| { let j = at + rng.below((n - at) as u32) as usize; unseen.swap(at, j); };
        for _ in 0..opponents {
            for turn in 0..7 { pick(&mut unseen, at, rng); pick(&mut unseen, at + 1, rng); if chen([unseen[at], unseen[at + 1]]) >= floor || turn == 6 || rng.below(100) < 12 { break; } }
            at += 2;
        }
        let mut full = [0u8; 5];
        full[..board.len()].copy_from_slice(board);
        for f in full[board.len()..].iter_mut() { pick(&mut unseen, at, rng); *f = unseen[at]; at += 1; }
        seven[2..].copy_from_slice(&full);
        seven[..2].copy_from_slice(&cards);
        let mine = best(&seven);
        let mut top = Value(0);
        let mut ties = 0;
        for o in 0..opponents { seven[..2].copy_from_slice(&unseen[2 * o..2 * o + 2]); let v = best(&seven); if v > top { top = v; ties = 0; } if v == mine { ties += 1; } }
        if mine > top { score += 1.; } else if mine == top { score += 1. / (ties + 1) as f64; }
    }
    score / trials.max(1) as f64
}

/// The champion's move. He counts what his hand is worth against hands people really play, mixes sizes, lets a big hand walk now and
/// then, and remembers how the player answers: he bluffs more against one who gives up often, and pays off less against one who
/// hardly ever raises.
pub fn champ(view: &View, k: &Knows, trials: u32, rng: &mut Rng) -> Move {
    match think(view, k, trials, rng) { Move::Fold if committed(view) => Move::Call, m => m }
}
fn think(view: &View, k: &Knows, trials: u32, rng: &mut Rng) -> Move {
    let roll = |rng: &mut Rng| rng.below(1000) as f64 / 1000.;
    let folds = if k.duel && k.read.faced >= 12 { k.read.folds as f64 / k.read.faced as f64 } else { 0.45 };
    let raises = if k.duel && k.read.acts >= 16 { k.read.raises as f64 / k.read.acts as f64 } else { 0.25 };
    let deep = view.max_to as f64 / view.big.max(1) as f64;
    let to = |x: f64| x as u32;
    if view.board.is_empty() {
        let c = chen(view.cards);
        let raised = view.current > view.big;
        let need = match view.opponents { 1 => 2, 2 => 5, 3 => 7, 4 => 8, _ => 9 };
        // short of chips there are only two moves
        if deep <= 9. {
            if !raised { return if c >= need - 1 && view.can_raise { clamp_to(view, view.max_to) } else { check_or_fold(view) }; }
            let eq = equity_range(view.cards, &[], view.opponents.min(2), if k.duel && raises > 0.35 { 3 } else { 5 }, trials, rng);
            let odds = view.to_call as f64 / (view.pot + view.to_call) as f64;
            return if eq > 0.58 && view.can_raise { clamp_to(view, view.max_to) } else if eq >= odds + 0.03 { call_or_check(view) } else { check_or_fold(view) };
        }
        if !raised {
            if c >= 14 && view.opponents > 1 && roll(rng) < 0.15 { return call_or_check(view); }
            let light = roll(rng) < 0.18;
            if view.can_raise && (c >= need || light && c >= need - 3) { return clamp_to(view, to(view.big as f64 * (2.2 + 0.9 * roll(rng))) + if view.pot > 2 * view.big { view.big } else { 0 }); }
            if c >= need - 2 || view.to_call * 5 < view.pot { return call_or_check(view); }
            return check_or_fold(view);
        }
        let floor = if k.duel { if raises > 0.4 { 3 } else if raises < 0.12 { 8 } else { 6 } } else { 7 };
        let eq = equity_range(view.cards, &[], view.opponents.min(2), floor, trials, rng);
        let odds = view.to_call as f64 / (view.pot + view.to_call) as f64;
        let heavy = view.to_call as f64 > 0.4 * view.max_to as f64;
        if view.can_raise && eq > 0.60 && roll(rng) < 0.75 { return clamp_to(view, if heavy || eq > 0.72 && deep < 25. { view.max_to } else { to(view.current as f64 * (2.6 + 0.7 * roll(rng))) }); }
        if view.can_raise && !heavy && c >= 5 && roll(rng) < 0.05 + 0.10 * (folds - 0.4).max(0.) { return clamp_to(view, to(view.current as f64 * 2.8)); }
        return if eq >= odds + if heavy { 0.06 } else { 0.0 } && (c >= 5 || k.duel || eq > 0.5) { Move::Call } else { check_or_fold(view) };
    }
    let river = view.board.len() == 5;
    let eq = equity_range(view.cards, view.board, view.opponents, if k.raised { 6 } else { 2 }, trials, rng);
    let pot = view.pot as f64;
    let part = |x: f64| (view.current as f64 + (pot + view.to_call as f64) * x) as u32;
    if view.to_call == 0 {
        if !view.can_raise { return Move::Check; }
        if eq > 0.82 && !river && !k.late && roll(rng) < 0.35 || eq > 0.93 && !river && roll(rng) < 0.25 { return Move::Check; }
        if eq > 0.80 { let r = roll(rng); let x = if r < 0.3 { 0.35 } else if r < 0.75 { 0.65 } else { 1.05 }; return if view.max_to as f64 <= 1.3 * pot { clamp_to(view, view.max_to) } else { clamp_to(view, part(x)) }; }
        if eq > 0.58 && roll(rng) < 0.85 { return clamp_to(view, part(0.4 + 0.3 * roll(rng))); }
        if eq > 0.38 { return if k.late && roll(rng) < 0.30 { clamp_to(view, part(0.35)) } else { Move::Check }; }
        let nerve = if view.opponents == 1 { 0.34 } else { 0.10 } * (0.35 + 1.45 * folds) * if river { 0.8 } else { 1.0 };
        return if roll(rng) < nerve { clamp_to(view, part(0.45 + 0.35 * roll(rng))) } else { Move::Check };
    }
    let odds = view.to_call as f64 / (view.pot + view.to_call) as f64;
    // who bets has something, one who seldom does has more
    let size = view.to_call as f64 / (pot - view.to_call as f64).max(1.);
    let eq = eq - (0.05 + 0.06 * size.min(1.5)) * if k.duel { (1.5 - 2.2 * raises).clamp(0.3, 1.4) } else { 1.0 };
    if eq > 0.80 && view.can_raise { if !river && roll(rng) < 0.30 { return Move::Call; } let to = to(view.current as f64 * (2.4 + 0.8 * roll(rng))); return clamp_to(view, if to as f64 > 0.55 * view.max_to as f64 { view.max_to } else { to }); }
    if eq > 0.62 && view.can_raise && !river && roll(rng) < 0.22 { return clamp_to(view, to(view.current as f64 * 2.6)); }
    if eq >= odds + 0.01 { return Move::Call; }
    if view.can_raise && view.opponents == 1 && eq > 0.18 && deep > 14. && size < 0.8 && roll(rng) < 0.05 + 0.12 * (folds - 0.4).max(0.) { return clamp_to(view, to(view.current as f64 * 2.7)); }
    Move::Fold
}

//! Poker hand ranking, for hold'em, Ultimate Texas Hold'em and video poker.
//!
//! A hand's value is a u32 that compares like the hands do: the class in the top bits,
//! then the ranks that decide ties, highest first, four bits each. Aces are high (14),
//! except in the wheel straight A-2-3-4-5, which ranks as five high. Suits never break
//! ties.
#![allow(dead_code)]

use crate::cards::*;
use crate::core_lib::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class { HighCard, Pair, TwoPair, Trips, Straight, Flush, FullHouse, Quads, StraightFlush }

impl Class {
    pub const ALL: [Class; 9] = [Class::HighCard, Class::Pair, Class::TwoPair, Class::Trips, Class::Straight,
                                 Class::Flush, Class::FullHouse, Class::Quads, Class::StraightFlush];
}

/// A ranked hand. Greater is better; equal values split the pot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Value(pub u32);

impl Value {
    pub fn class(self) -> Class { Class::ALL[(self.0 >> 20) as usize] }
    /// The deciding ranks, highest first (2 to 14), as many as the class has.
    pub fn ranks(self) -> [u8; 5] { core::array::from_fn(|i| ((self.0 >> (16 - 4 * i)) & 15) as u8) }
    pub fn is_royal(self) -> bool { self.class() == Class::StraightFlush && self.ranks()[0] == 14 }
    /// "Two pair, kings and sixes", "Flush, ace high", "Royal flush".
    pub fn write(self, out: &mut LogLine) {
        let r = self.ranks();
        match self.class() {
            Class::HighCard => { out.text(b"High card, ").text(name(r[0])); }
            Class::Pair => { out.text(b"Pair of ").text(plural(r[0])); }
            Class::TwoPair => { out.text(b"Two pair, ").text(plural(r[0])).text(b" and ").text(plural(r[1])); }
            Class::Trips => { out.text(b"Three ").text(plural(r[0])); }
            Class::Straight => { out.text(b"Straight, ").text(name(r[0])).text(b" high"); }
            Class::Flush => { out.text(b"Flush, ").text(name(r[0])).text(b" high"); }
            Class::FullHouse => { out.text(b"Full house, ").text(plural(r[0])).text(b" full of ").text(plural(r[1])); }
            Class::Quads => { out.text(b"Four ").text(plural(r[0])); }
            Class::StraightFlush if r[0] == 14 => { out.text(b"Royal flush"); }
            Class::StraightFlush => { out.text(b"Straight flush, ").text(name(r[0])).text(b" high"); }
        }
    }
}

/// Cards with their suits, "As Kd 10h", for poker panels where suits matter.
pub fn write_cards(cards: &[Card], out: &mut LogLine) {
    for (i, &c) in cards.iter().enumerate() {
        if i > 0 { out.text(b" "); }
        out.text(rank_text(c)).text(&[suit_letter(c)]);
    }
}

/// Poker rank: 2 to 14, aces high.
pub const fn high_rank(c: Card) -> u8 { let r = rank(c); if r == 1 { 14 } else { r } }

const NAMES: [&[u8]; 13] = [b"two", b"three", b"four", b"five", b"six", b"seven", b"eight", b"nine", b"ten", b"jack", b"queen", b"king", b"ace"];
const PLURALS: [&[u8]; 13] = [b"twos", b"threes", b"fours", b"fives", b"sixes", b"sevens", b"eights", b"nines", b"tens", b"jacks", b"queens", b"kings", b"aces"];
fn name(r: u8) -> &'static [u8] { NAMES[(r.clamp(2, 14) - 2) as usize] }
fn plural(r: u8) -> &'static [u8] { PLURALS[(r.clamp(2, 14) - 2) as usize] }

fn pack(class: Class, ranks: &[u8]) -> Value {
    let mut v = (class as u32) << 20;
    for (i, &r) in ranks.iter().take(5).enumerate() { v |= (r as u32) << (16 - 4 * i); }
    Value(v)
}

/// The top card of a straight among these rank counts, if any (5 for the wheel).
fn straight_top(counts: &[u8; 15]) -> Option<u8> {
    let mut run = 0;
    for r in (2..=14).rev() {
        if counts[r] > 0 { run += 1; if run == 5 { return Some(r as u8 + 4); } } else { run = 0; }
    }
    if counts[14] > 0 && (2..=5).all(|r| counts[r] > 0) { Some(5) } else { None }
}

/// The value of exactly five cards.
pub fn rank5(cards: &[Card; 5]) -> Value {
    let mut counts = [0u8; 15];
    for &c in cards { counts[high_rank(c) as usize] += 1; }
    let flush = cards.iter().all(|&c| suit(c) == suit(cards[0]));
    let straight = straight_top(&counts);
    if let (true, Some(top)) = (flush, straight) { return pack(Class::StraightFlush, &[top]); }
    // Ranks grouped by count, then by rank, highest first.
    let mut groups = [(0u8, 0u8); 5];
    let mut n = 0;
    for r in (2..=14).rev() {
        if counts[r] > 0 { groups[n] = (counts[r], r as u8); n += 1; }
    }
    let groups = &mut groups[..n];
    groups.sort_unstable_by(|a, b| b.cmp(a));
    let ranks: [u8; 5] = core::array::from_fn(|i| groups.get(i).map_or(0, |g| g.1));
    let class = match (groups[0].0, groups.get(1).map_or(0, |g| g.0)) {
        (4, _) => Class::Quads,
        (3, 2) => Class::FullHouse,
        _ if flush => Class::Flush,
        _ if straight.is_some() => return pack(Class::Straight, &[straight.unwrap()]),
        (3, _) => Class::Trips,
        (2, 2) => Class::TwoPair,
        (2, _) => Class::Pair,
        _ => Class::HighCard,
    };
    pack(class, &ranks[..n])
}

/// The best five of five to seven cards.
pub fn best(cards: &[Card]) -> Value {
    let n = cards.len();
    assert!((5..=7).contains(&n));
    let mut top = Value(0);
    // Leave out every choice of n - 5 cards: none, one (a), or two (a < b).
    let skips = match n { 5 => 1, 6 => n, _ => n * n };
    for k in 0..skips {
        let (a, b) = match n { 5 => (usize::MAX, usize::MAX), 6 => (k, usize::MAX), _ => (k / n, k % n) };
        if n == 7 && a >= b { continue; }
        let mut five = [0u8; 5];
        let mut m = 0;
        for (i, &c) in cards.iter().enumerate() {
            if i != a && i != b { five[m] = c; m += 1; }
        }
        let v = rank5(&five);
        if v > top { top = v; }
    }
    top
}

#[cfg(test)]
#[path = "poker_tests.rs"]
mod tests;

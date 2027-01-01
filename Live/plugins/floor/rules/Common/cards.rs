//! Playing cards and the dealing shoe, for every card game at the resort: blackjack,
//! baccarat and, later, poker. No heap: a shoe holds up to eight decks in place.
#![allow(dead_code)]

use crate::core_lib::*;

/// A card is suit << 4 | rank: rank 1 (ace) to 13 (king), suit 0 to 3
/// (spades, hearts, diamonds, clubs). Games score by rank; suits matter for poker.
pub type Card = u8;

pub const fn card(rank: u8, suit: u8) -> Card { (suit << 4) | rank }
pub const fn rank(c: Card) -> u8 { c & 15 }
pub const fn suit(c: Card) -> u8 { c >> 4 }
pub const fn is_ace(c: Card) -> bool { rank(c) == 1 }

/// One or two ASCII characters: A, 2-10, J, Q, K. The overlay font may lack suit symbols.
pub fn rank_text(c: Card) -> &'static [u8] {
    const T: [&[u8]; 14] = [b"?", b"A", b"2", b"3", b"4", b"5", b"6", b"7", b"8", b"9", b"10", b"J", b"Q", b"K"];
    T[rank(c).min(13) as usize]
}
/// s, h, d or c.
pub fn suit_letter(c: Card) -> u8 { b"shdc"[(suit(c) & 3) as usize] }

/// A row of cards (a hand, the dealer's cards), up to 24.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cards { cards: [Card; 24], n: u8 }

impl Cards {
    pub const CAP: usize = 24;
    pub const fn new() -> Self { Cards { cards: [0; 24], n: 0 } }
    pub fn push(&mut self, c: Card) {
        if (self.n as usize) < Self::CAP { self.cards[self.n as usize] = c; self.n += 1; }
    }
    pub fn pop(&mut self) -> Option<Card> {
        if self.n == 0 { return None; }
        self.n -= 1;
        Some(self.cards[self.n as usize])
    }
    pub fn as_slice(&self) -> &[Card] { &self.cards[..self.n as usize] }
    pub fn len(&self) -> usize { self.n as usize }
    pub fn is_empty(&self) -> bool { self.n == 0 }
    /// Ranks separated by spaces, for the table panel. `hide` shows "?" for one card.
    pub fn write(&self, out: &mut LogLine, hide: Option<usize>) {
        for (i, &c) in self.as_slice().iter().enumerate() {
            if i > 0 { out.text(b" "); }
            if hide == Some(i) { out.text(b"?"); } else { out.text(rank_text(c)); }
        }
    }
}

pub const MAX_DECKS: usize = 8;

/// A multi-deck shoe with a cut card. Cards are dealt from the end of the array.
#[derive(Clone, Debug, PartialEq)]
pub struct Shoe {
    cards: [Card; 52 * MAX_DECKS],
    len: usize,
    decks: usize,
    cut: usize,
    rng: Rng,
}

impl Shoe {
    /// `decks` from 1 to 8. A new round should not start with fewer than `cut` cards left.
    pub fn new(decks: usize, cut: usize, seed: u64, stream: u64) -> Self {
        let decks = decks.clamp(1, MAX_DECKS);
        Shoe { cards: [0; 52 * MAX_DECKS], len: 0, decks, cut: cut.min(52 * decks), rng: Rng::new(seed, stream) }
    }
    pub fn decks(&self) -> usize { self.decks }
    pub fn size(&self) -> usize { 52 * self.decks }
    pub fn cut(&self) -> usize { self.cut }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    /// The cards left; the next to be dealt is last.
    pub fn remaining(&self) -> &[Card] { &self.cards[..self.len] }
    /// True when the cut card has come out: shuffle before the next round.
    pub fn past_cut(&self) -> bool { self.len < self.cut }

    /// Every deck back in the shoe, shuffled.
    pub fn reshuffle(&mut self) {
        let mut i = 0;
        for _ in 0..self.decks {
            for s in 0..4 {
                for r in 1..=13 { self.cards[i] = card(r, s); i += 1; }
            }
        }
        self.len = i;
        self.rng.shuffle(&mut self.cards[..i]);
    }
    /// Shuffle if the cut card has come out. Call between rounds.
    pub fn ready_for_round(&mut self) { if self.past_cut() { self.reshuffle(); } }

    /// The next card. An empty shoe is refilled rather than failing: the cut card makes
    /// that impossible in a normal round.
    pub fn draw(&mut self) -> Card {
        if self.len == 0 { self.reshuffle(); }
        self.len -= 1;
        self.cards[self.len]
    }

    /// For tests and replays: `order` comes out first, then `cut` copies of `filler`.
    pub fn stack(&mut self, order: &[Card], filler: Card) {
        assert!(self.cut + order.len() <= self.size(), "stacked shoe too long");
        for i in 0..self.cut { self.cards[i] = filler; }
        for (i, &c) in order.iter().rev().enumerate() { self.cards[self.cut + i] = c; }
        self.len = self.cut + order.len();
    }
    /// For tests: exactly these cards, the last dealt first.
    pub fn set(&mut self, cards: &[Card]) {
        assert!(cards.len() <= self.size());
        self.cards[..cards.len()].copy_from_slice(cards);
        self.len = cards.len();
    }
}

#[cfg(test)]
#[path = "cards_tests.rs"]
mod tests;

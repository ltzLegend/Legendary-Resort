//! Reels for the slot machines: strips built from symbol counts, the window of three
//! rows the player sees, and paylines.
//!
//! A reel is described by how many stops each symbol has. The strip spreads each
//! symbol evenly round the reel, rarest first, so a symbol with two stops on a 50-stop
//! reel shows them about 25 apart (never two in one window). Each stop is equally
//! likely. Because every payline takes one row from each reel, and every row of a reel
//! shows each symbol as often as the strip has it, a line's chance of any symbols is
//! the product of the reels' symbol shares: the slot tests prove each machine's return
//! exactly from the counts.
#![allow(dead_code)]

use crate::core_lib::*;

pub const MAX_STOPS: usize = 64;
pub const MAX_SYMBOLS: usize = 12;
pub const ROWS: usize = 3;

/// One reel's strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strip { stops: [u8; MAX_STOPS], len: u8 }

impl Strip {
    /// `counts[s]` stops of symbol s, spread round the reel.
    pub fn build(counts: &[u8]) -> Strip {
        let len: usize = counts.iter().map(|&c| c as usize).sum();
        assert!(len > 0 && len <= MAX_STOPS && counts.len() <= MAX_SYMBOLS, "reel of {len} stops");
        const FREE: u8 = u8::MAX;
        let mut stops = [FREE; MAX_STOPS];
        // Rarest first; ties in symbol order.
        let mut order: [u8; MAX_SYMBOLS] = core::array::from_fn(|i| i as u8);
        let order = &mut order[..counts.len()];
        order.sort_unstable_by_key(|&s| (counts[s as usize], s));
        for &s in order.iter() {
            let c = counts[s as usize] as usize;
            for k in 0..c {
                // Ideal spot, then the next free one round the reel.
                let mut at = (k * len + len / (2 * c)) / c + s as usize;
                at %= len;
                while stops[at] != FREE { at = (at + 1) % len; }
                stops[at] = s;
            }
        }
        Strip { stops, len: len as u8 }
    }
    pub fn len(&self) -> usize { self.len as usize }
    pub fn at(&self, i: usize) -> u8 { self.stops[i % self.len()] }
    /// The symbol on `row` (0 top, 1 middle, 2 bottom) when the reel stops at `stop`,
    /// which shows in the middle row.
    pub fn row(&self, stop: usize, row: usize) -> u8 { self.at(stop + self.len() + row - 1) }
    pub fn count(&self, symbol: u8) -> usize { self.stops[..self.len()].iter().filter(|&&s| s == symbol).count() }
    /// Spin: a stop, each equally likely.
    pub fn spin(&self, rng: &mut Rng) -> usize { rng.below(self.len() as u32) as usize }
}

/// What the player sees: three rows of up to five reels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Window { pub cells: [[u8; 5]; ROWS], pub reels: usize }

impl Window {
    pub fn read(strips: &[Strip], stops: &[usize]) -> Window {
        let mut w = Window { cells: [[0; 5]; ROWS], reels: strips.len() };
        for (r, s) in strips.iter().enumerate() {
            for row in 0..ROWS { w.cells[row][r] = s.row(stops[r], row); }
        }
        w
    }
    /// The symbols on a payline, left to right.
    pub fn line(&self, rows: &[u8]) -> [u8; 5] {
        let mut out = [0; 5];
        for (r, &row) in rows.iter().enumerate().take(self.reels) { out[r] = self.cells[row as usize][r]; }
        out
    }
    /// How many reels show this symbol anywhere.
    pub fn reels_showing(&self, symbol: u8) -> usize {
        (0..self.reels).filter(|&r| (0..ROWS).any(|row| self.cells[row][r] == symbol)).count()
    }
}

/// Three reels: the three rows and the two diagonals.
pub const LINES_3: [[u8; 3]; 5] = [[1, 1, 1], [0, 0, 0], [2, 2, 2], [0, 1, 2], [2, 1, 0]];

/// Five reels: 20 fixed lines.
pub const LINES_5: [[u8; 5]; 20] = [
    [1, 1, 1, 1, 1], [0, 0, 0, 0, 0], [2, 2, 2, 2, 2], [0, 1, 2, 1, 0], [2, 1, 0, 1, 2],
    [0, 0, 1, 2, 2], [2, 2, 1, 0, 0], [1, 0, 0, 0, 1], [1, 2, 2, 2, 1], [1, 0, 1, 2, 1],
    [1, 2, 1, 0, 1], [0, 1, 0, 1, 0], [2, 1, 2, 1, 2], [1, 1, 0, 1, 1], [1, 1, 2, 1, 1],
    [0, 1, 1, 1, 0], [2, 1, 1, 1, 2], [0, 0, 2, 0, 0], [2, 2, 0, 2, 2], [0, 2, 0, 2, 0],
];

/// A symbol's text in a window cell, padded to a fixed width.
pub fn write_cell(out: &mut LogLine, name: &[u8]) {
    out.text(b"[").text(name).text(b"]");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_hold_their_counts_spread_round_the_reel() {
        let counts = [30u8, 2, 5, 9, 1, 3];
        let s = Strip::build(&counts);
        assert_eq!(s.len(), 50);
        for (sym, &c) in counts.iter().enumerate() { assert_eq!(s.count(sym as u8), c as usize); }
        // The two 1s are about half the reel apart, so no window shows both.
        let ones: Vec<usize> = (0..50).filter(|&i| s.at(i) == 1).collect();
        assert!((ones[1] - ones[0]).abs_diff(25) <= 2, "{ones:?}");
        for stop in 0..50 { assert!((0..3).filter(|&r| s.row(stop, r) == 1).count() <= 1); }
    }

    #[test]
    fn the_window_reads_three_rows_round_the_strip() {
        let s = Strip::build(&[1, 1, 1, 1]);
        let order: Vec<u8> = (0..4).map(|i| s.at(i)).collect();
        let w = Window::read(&[s, s, s], &[0, 1, 3]);
        assert_eq!(w.cells[1][..3], [order[0], order[1], order[3]]);
        assert_eq!(w.cells[0][..3], [order[3], order[0], order[2]]);
        assert_eq!(w.cells[2][..3], [order[1], order[2], order[0]]);
        assert_eq!(w.line(&LINES_3[3])[..3], [order[3], order[1], order[0]]);
    }

    #[test]
    fn every_line_is_different() {
        for (i, a) in LINES_5.iter().enumerate() { for b in &LINES_5[i + 1..] { assert_ne!(a, b); } }
        for (i, a) in LINES_3.iter().enumerate() { for b in &LINES_3[i + 1..] { assert_ne!(a, b); } }
    }
}

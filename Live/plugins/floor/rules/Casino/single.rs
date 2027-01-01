#![allow(dead_code)]

use crate::core_lib::*;
use crate::table::*;
use crate::wager::*;

/// Pocket numbers 0 to 36; 00 is pocket 37.
pub type Pocket = u8;
pub const DOUBLE_ZERO: Pocket = 37;
pub const POCKETS: usize = 37;

/// The number ring, clockwise, as wheel38.py ORDER.
pub const WHEEL: [Pocket; POCKETS] = [0,32,15,19,4,21,2,25,17,34,6,27,13,36,11,30,8,23,10,5,24,16,33,1,20,14,31,9,22,18,29,7,28,12,35,3,26];
/// The red numbers, as wheel38.py RED.
pub const RED: [Pocket; 18] = [1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36];

pub fn is_red(p: Pocket) -> bool { RED.contains(&p) }
pub fn is_zero(p: Pocket) -> bool { p == 0 || p == DOUBLE_ZERO }

pub fn write_pocket(p: Pocket, out: &mut LogLine) {
    if p == DOUBLE_ZERO { out.text(b"00"); } else { out.int(p as i64); }
}

/// The pockets a spot covers, one bit per pocket.
pub type Mask = u64;
const fn bit(p: Pocket) -> Mask { 1 << p }

pub const SPOT_RED: u8 = 0;
pub const SPOT_BLACK: u8 = 1;
pub const SPOT_ODD: u8 = 2;
pub const SPOT_EVEN: u8 = 3;
pub const SPOT_LOW: u8 = 4;
pub const SPOT_HIGH: u8 = 5;
pub const SPOT_DOZEN: u8 = 6; // 6, 7, 8
pub const SPOT_COLUMN: u8 = 9; // 9, 10, 11
pub const SPOT_ZERO: u8 = 12;
pub const SPOT_STRAIGHT: u8 = 13; // 13 + n - 1 for n in 1..=36
/// The spots before the splits, streets, corners and lines: their numbers did not change when those came.
pub const SPOT_CORE: usize = 49;
pub const SPOT_COUNT: usize = SPOT_CORE + crate::inside::SINGLE.len();

/// The pockets spot `id` covers.
pub fn mask(id: u8) -> Mask {
    if let Some(b) = (id as usize).checked_sub(SPOT_CORE) { return crate::inside::SINGLE.get(b).map_or(0, |b| b.mask); }
    let mut m = 0;
    for p in 1..=36u8 {
        let hit = match id {
            SPOT_RED => is_red(p),
            SPOT_BLACK => !is_red(p),
            SPOT_ODD => p % 2 == 1,
            SPOT_EVEN => p % 2 == 0,
            SPOT_LOW => p <= 18,
            SPOT_HIGH => p >= 19,
            6..=8 => (p - 1) / 12 == id - SPOT_DOZEN,
            9..=11 => (p - 1) % 3 == id - SPOT_COLUMN,
            13..=48 => p == id - SPOT_STRAIGHT + 1,
            _ => false,
        };
        if hit { m |= bit(p); }
    }
    match id {
        SPOT_ZERO => m |= bit(0),
        _ => {}
    }
    m
}

const fn outside(id: u8, label: &'static [u8], n: u32) -> Spot {
    Spot::new(id, label, Odds::to_one(n), 100, 100, 5000)
}
const fn inside(id: u8, label: &'static [u8], n: u32) -> Spot {
    Spot::new(id, label, Odds::to_one(n), 100, 100, 5000)
}

const LABELS: [&[u8]; 36] = [
    b"1", b"2", b"3", b"4", b"5", b"6", b"7", b"8", b"9", b"10", b"11", b"12",
    b"13", b"14", b"15", b"16", b"17", b"18", b"19", b"20", b"21", b"22", b"23", b"24",
    b"25", b"26", b"27", b"28", b"29", b"30", b"31", b"32", b"33", b"34", b"35", b"36",
];

const fn spots() -> [Spot; SPOT_COUNT] {
    let mut s = [inside(0, b"", 35); SPOT_COUNT];
    s[0] = outside(SPOT_RED, b"Red", 1);
    s[1] = outside(SPOT_BLACK, b"Black", 1);
    s[2] = outside(SPOT_ODD, b"Odd", 1);
    s[3] = outside(SPOT_EVEN, b"Even", 1);
    s[4] = outside(SPOT_LOW, b"1 to 18", 1);
    s[5] = outside(SPOT_HIGH, b"19 to 36", 1);
    s[6] = outside(6, b"1st 12", 2);
    s[7] = outside(7, b"2nd 12", 2);
    s[8] = outside(8, b"3rd 12", 2);
    s[9] = outside(9, b"Column 1-34", 2);
    s[10] = outside(10, b"Column 2-35", 2);
    s[11] = outside(11, b"Column 3-36", 2);
    s[12] = inside(SPOT_ZERO, b"0", 35);
    let mut n = 0;
    while n < 36 {
        s[13 + n] = inside(13 + n as u8, LABELS[n], 35);
        n += 1;
    }
    n = 0;
    while n < crate::inside::SINGLE.len() {
        let b = &crate::inside::SINGLE[n];
        s[SPOT_CORE + n] = Spot::new((SPOT_CORE + n) as u8, b.label, Odds::to_one(b.pays), 100, 100, 5000);
        n += 1;
    }
    s
}

pub const SPOTS: [Spot; SPOT_COUNT] = spots();
pub const CHIPS: [u32; 4] = [100, 500, 1000, 5000];
pub const LIMITS: Limits = Limits { min: 100, max: 5000 };
/// From "No more bets" until the ball settles.
pub const SPIN_MS: u64 = 9000;
pub const HISTORY: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct Roulette {
    rng: Rng,
    last: Pocket,
    history: [Pocket; HISTORY],
    spins: u32,
    staked: u32,
    returned: u32,
}

impl Roulette {
    pub fn new(seed: u64) -> Self {
        Roulette { rng: Rng::new(seed, 38), last: 0, history: [0; HISTORY], spins: 0, staked: 0, returned: 0 }
    }
    pub fn last(&self) -> Pocket { self.last }
    pub fn spins(&self) -> u32 { self.spins }
    /// Earlier results, newest first.
    pub fn history(&self) -> &[Pocket] { &self.history[..(self.spins as usize).min(HISTORY)] }
    /// Where the ball lands, as an index into WHEEL: for animating a wheel later.
    pub fn wheel_index(&self) -> usize { WHEEL.iter().position(|&p| p == self.last).unwrap_or(0) }

    pub fn spin(&mut self) -> Pocket {
        let p = WHEEL[self.rng.below(POCKETS as u32) as usize];
        self.land(p);
        p
    }

    /// Record a result.
    fn land(&mut self, p: Pocket) {
        self.history.copy_within(0..HISTORY - 1, 1);
        self.history[0] = p;
        self.last = p;
        self.spins += 1;
    }

    fn settle(&mut self, slip: &BetSlip) -> u32 {
        self.staked = slip.total();
        self.returned = slip.iter().map(|(id, a)| {
            let won = mask(id) & bit(self.last) != 0;
            returned(a, SPOTS[id as usize].odds, if won { Result3::Win } else { Result3::Lose })
        }).sum();
        self.returned
    }

    /// Settle a slip against a chosen pocket, for tests.
    pub fn settle_on(&mut self, slip: &BetSlip, p: Pocket) -> u32 { self.land(p); self.settle(slip) }
}

impl TableGame for Roulette {
    fn name(&self) -> &'static [u8] { b"Roulette" }
    fn start_label(&self) -> &'static [u8] { b"Spin" }
    fn spots(&self) -> &'static [Spot] { &SPOTS }
    fn limits(&self) -> Limits { LIMITS }
    fn chips(&self) -> &'static [u32] { &CHIPS }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.spin();
        Step::Settled(self.settle(slip))
    }
    fn actions(&self, _: &mut dyn Bank, _: &mut Actions) {}
    fn act(&mut self, _: &mut dyn Bank, _: u8) -> Result<Step, Refusal> { Err(Refusal::Unavailable) }
    fn finish_now(&mut self) -> Option<u32> { None }
    fn reveal_ms(&self) -> u64 { SPIN_MS }
    fn describe(&self, hidden: bool, out: &mut Lines) {
        if hidden { out.next().text(b"The ball is spinning..."); }
        let shown = if hidden { &self.history()[1.min(self.history().len())..] } else { self.history() };
        if shown.is_empty() { return; }
        let l = out.next();
        l.text(b"Last: ");
        for (i, &p) in shown.iter().enumerate() {
            if i > 0 { l.text(b" "); }
            write_pocket(p, l);
            if !is_zero(p) { l.text(if is_red(p) { b"r" } else { b"b" }); }
        }
    }
    fn result(&self, out: &mut LogLine) {
        write_pocket(self.last, out);
        out.text(if is_zero(self.last) { b" Green" } else if is_red(self.last) { b" Red" } else { b" Black" });
    }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.returned }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
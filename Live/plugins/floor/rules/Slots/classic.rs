//! Classic three-reel slots: a 3x3 window and five paylines (three rows, two
//! diagonals), the same bet on each line.
//!
//! A line pays its best rule: three of a symbol, any three of a set (any bars), or so
//! many cherries anywhere on the line. Some games have a wild that stands in for any
//! symbol but the blank and the cherry, and multiplies the pay of each line it helps
//! (x2 for each Diamond, x5 for each Gold); three wilds pay their own top award.
//!
//! The reel counts and pays are in themes.rs. The tests prove every machine's return
//! exactly, 95% on the main floor and 97% in the high-limit room, each within 0.5%.
#![allow(dead_code)]

use crate::core_lib::*;
use crate::reels::*;
use crate::table::*;
use crate::wager::*;

pub const BLANK: u8 = 0;
pub const CHERRY: u8 = 1;
pub const BAR: u8 = 2;
pub const BAR2: u8 = 3;
pub const BAR3: u8 = 4;
pub const SEVEN: u8 = 5;
pub const WILD: u8 = 6;
pub const BELL: u8 = 7;
pub const SYMBOLS: usize = 8;
pub const REELS: usize = 3;
pub const LINES: u32 = 5;
pub const BARS: u8 = 1 << BAR | 1 << BAR2 | 1 << BAR3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Three of a symbol, wilds standing in (three wilds: Three(WILD)).
    Three(u8, u32),
    /// Any three from a set of symbols (a bit each), wilds standing in.
    Any(u8, u32),
    /// At least this many cherries on the line.
    Cherries(u8, u32),
}

impl Rule {
    pub fn pay(self) -> u32 { match self { Rule::Three(_, p) | Rule::Any(_, p) | Rule::Cherries(_, p) => p } }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Classic {
    pub name: &'static [u8],
    /// The wild's name on the reels.
    pub wild: &'static [u8],
    /// Each wild in a winning line multiplies its pay by this.
    pub mult: u32,
    /// Highest first, for the panel.
    pub rules: &'static [Rule],
}

impl Classic {
    pub fn symbol(&self, s: u8) -> &'static [u8] {
        match s { CHERRY => b"CHERRY", BAR => b"BAR", BAR2 => b"2BAR", BAR3 => b"3BAR", SEVEN => b"7", WILD => self.wild, BELL => b"BELL", _ => b"-" }
    }
    /// A line's pay in line bets, and the rule that paid.
    pub fn line_pay(&self, line: [u8; REELS]) -> (u32, Option<Rule>) {
        let wilds = line.iter().filter(|&&s| s == WILD).count() as u32;
        let stands_in = |s: u8, ok: &dyn Fn(u8) -> bool| ok(s) || (s == WILD && wilds < 3);
        let mut best = (0, None);
        for &rule in self.rules {
            let (hit, boosted) = match rule {
                Rule::Three(WILD, _) => (wilds == 3, false),
                Rule::Three(sym, _) => (line.iter().all(|&s| stands_in(s, &|x| x == sym)), true),
                Rule::Any(set, _) => (line.iter().all(|&s| stands_in(s, &|x| set >> x & 1 == 1)), true),
                Rule::Cherries(k, _) => (line.iter().filter(|&&s| s == CHERRY).count() >= k as usize, false),
            };
            if !hit { continue; }
            let pay = if boosted { rule.pay() * self.mult.pow(wilds) } else { rule.pay() };
            if pay > best.0 { best = (pay, Some(rule)); }
        }
        best
    }
    fn write_rule(&self, rule: Rule, out: &mut LogLine) {
        match rule {
            Rule::Three(s, _) => { out.text(b"3 ").text(self.symbol(s)); }
            Rule::Any(_, _) => { out.text(b"Any bars"); }
            Rule::Cherries(1, _) => { out.text(b"1 CHERRY"); }
            Rule::Cherries(k, _) => { out.int(k as i64).text(b" CHERRY"); }
        }
    }
}

/// A machine: a game, its reels, and its bets.
#[derive(Debug, PartialEq, Eq)]
pub struct ClassicMachine {
    pub name: &'static [u8],
    pub game: &'static Classic,
    pub counts: [[u8; SYMBOLS]; REELS],
    /// The smallest line bet; up to 5x.
    pub line_bet: u32,
    pub spots: [Spot; 1],
    pub chips: [u32; 3],
}

pub const fn classic(name: &'static [u8], game: &'static Classic, counts: [[u8; SYMBOLS]; REELS], line_bet: u32) -> ClassicMachine {
    let unit = LINES * line_bet;
    ClassicMachine { name, game, counts, line_bet, spots: [Spot::new(0, b"Bet on 5 lines", Odds::EVEN, unit, unit, 5 * unit)], chips: [unit, 2 * unit, 5 * unit] }
}

/// How long the reels take to stop, one after another.
pub const STOP_MS: u64 = 600;

#[derive(Clone, Debug, PartialEq)]
pub struct ClassicSlot {
    pub m: &'static ClassicMachine,
    strips: [Strip; REELS],
    rng: Rng,
    pub window: Window,
    spun: bool,
    pub line_bet: u32,
    pub wins: [u32; LINES as usize],
    rules: [Option<Rule>; LINES as usize],
    staked: u32,
    returned: u32,
    spun_at: Option<u64>,
    now: u64,
}

impl ClassicSlot {
    pub fn new(m: &'static ClassicMachine, seed: u64) -> Self {
        ClassicSlot { m, strips: m.counts.map(|c| Strip::build(&c)), rng: Rng::new(seed, 0x5107), window: Window::default(), spun: false, line_bet: 0,
                      wins: [0; LINES as usize], rules: [None; LINES as usize], staked: 0, returned: 0, spun_at: None, now: 0 }
    }
    pub fn strips(&self) -> &[Strip; REELS] { &self.strips }
    /// For tests: stop at these stops and settle.
    pub fn stop_at(&mut self, stops: [usize; REELS]) -> u32 {
        self.window = Window::read(&self.strips, &stops);
        self.returned = 0;
        for (i, rows) in LINES_3.iter().enumerate() {
            let l = self.window.line(rows);
            let (pay, rule) = self.m.game.line_pay([l[0], l[1], l[2]]);
            self.wins[i] = pay * self.line_bet;
            self.rules[i] = rule;
            self.returned += self.wins[i];
        }
        self.spun = true;
        self.spun_at = None;
        self.returned
    }
    fn stopped(&self, hidden: bool, reel: usize) -> bool {
        !hidden || self.spun_at.map_or(false, |t| self.now >= t + STOP_MS * (reel as u64 + 1))
    }
}

impl TableGame for ClassicSlot {
    fn name(&self) -> &'static [u8] { self.m.name }
    fn start_label(&self) -> &'static [u8] { b"Spin" }
    fn spots(&self) -> &'static [Spot] { &self.m.spots }
    fn limits(&self) -> Limits { Limits { min: self.m.spots[0].min, max: self.m.spots[0].max } }
    fn chips(&self) -> &'static [u32] { &self.m.chips }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.staked = slip.total();
        self.line_bet = self.staked / LINES;
        let stops = [0, 1, 2].map(|r| self.strips[r].spin(&mut self.rng));
        Step::Settled(self.stop_at(stops))
    }
    fn actions(&self, _: &mut dyn Bank, _: &mut Actions) {}
    fn act(&mut self, _: &mut dyn Bank, _: u8) -> Result<Step, Refusal> { Err(Refusal::Unavailable) }
    fn finish_now(&mut self) -> Option<u32> { None }
    fn reveal_ms(&self) -> u64 { STOP_MS * REELS as u64 }
    fn animate(&mut self, now: u64) {
        self.now = now;
        if self.spun_at.is_none() { self.spun_at = Some(now); }
    }
    fn describe(&self, hidden: bool, out: &mut Lines) {
        let g = self.m.game;
        let l = out.next();
        l.dollars(self.m.line_bet as i64).text(b" to ").dollars(5 * self.m.line_bet as i64).text(b" a line, 5 lines");
        if g.mult > 1 { l.text(b"; each ").text(g.wild).text(b" x").int(g.mult as i64); }
        if self.spun {
            for row in 0..ROWS {
                let l = out.next();
                for r in 0..REELS {
                    if r > 0 { l.text(b" "); }
                    write_cell(l, if self.stopped(hidden, r) { g.symbol(self.window.cells[row][r]) } else { b" ~ " });
                }
            }
            if self.stopped(hidden, REELS - 1) {
                let mut shown = 0;
                for i in 0..LINES as usize {
                    let Some(rule) = self.rules[i] else { continue };
                    if self.wins[i] == 0 || shown == 2 { continue; }
                    let l = out.next();
                    l.text(b"Line ").int(i as i64 + 1).text(b": ");
                    g.write_rule(rule, l);
                    l.text(b" pays ").dollars(self.wins[i] as i64);
                    shown += 1;
                }
                let l = out.next();
                if self.returned > 0 { l.text(b"Won ").dollars(self.returned as i64); } else { l.text(b"No win"); }
            }
        }
        let mut l = out.next();
        for (i, &rule) in g.rules.iter().enumerate() {
            if i == 5 { l = out.next(); } else if i > 0 { l.text(b"  "); }
            g.write_rule(rule, l);
            l.text(b" ").int(rule.pay() as i64);
        }
    }
    fn result(&self, out: &mut LogLine) {
        if self.returned == 0 { out.text(b"No win"); return; }
        out.text(b"Won ").dollars(self.returned as i64);
        if let Some(i) = (0..LINES as usize).max_by_key(|&i| self.wins[i]) {
            if let Some(rule) = self.rules[i] { out.text(b": "); self.m.game.write_rule(rule, out); out.text(b" on line ").int(i as i64 + 1); }
        }
    }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.returned }
}

impl ClassicSlot {
 pub fn reel_age(&self)->Option<u64>{self.spun.then(||self.spun_at.map_or(0,|t|self.now.saturating_sub(t)))}
}

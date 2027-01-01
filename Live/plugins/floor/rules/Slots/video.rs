//! Five-reel video slots: a 5x3 window and 20 fixed paylines, the same bet on each.
//!
//! - A line pays for three, four or five of a symbol from the left reel. Wilds come
//!   only on reels 2 to 4 and stand in for every symbol but the scatter.
//! - Scatters pay anywhere in the window, by the total bet: three, four or five reels
//!   showing one. Three or more also start 10 free spins at double pays, played out on
//!   their own (TableGame::advance); free spins don't start more free spins.
//!
//! The reel counts and pays are in themes.rs. The tests prove every machine's return
//! exactly, 95% on the main floor and 97% in the high-limit room, each within 0.5%.
#![allow(dead_code)]

use crate::core_lib::*;
use crate::reels::*;
use crate::table::*;
use crate::wager::*;

pub const WILD: u8 = 0;
pub const SCATTER: u8 = 1;
pub const SYMBOLS: usize = 11;
pub const REELS: usize = 5;
pub const LINES: u32 = 20;
pub const FREE_SPINS: u32 = 10;
pub const FREE_MULT: u32 = 2;

#[derive(Debug, PartialEq, Eq)]
pub struct VideoTheme {
    pub name: &'static [u8],
    /// Short names for the window: wild, scatter, four pictures, then A K Q J 10.
    pub symbols: [&'static [u8]; SYMBOLS],
    /// Line pays in line bets for 3, 4 and 5 of a symbol.
    pub pays: [[u32; 3]; SYMBOLS],
    /// Scatter pays in total bets for 3, 4 and 5 reels.
    pub scatter: [u32; 3],
}

impl VideoTheme {
    /// A line's pay in line bets, its symbol and how many in a row.
    pub fn line_pay(&self, line: [u8; REELS]) -> (u32, u8, usize) {
        let s = line[0];
        if s == WILD || s == SCATTER { return (0, s, 0); }
        let n = 1 + line[1..].iter().take_while(|&&x| x == s || x == WILD).count();
        (if n >= 3 { self.pays[s as usize][n - 3] } else { 0 }, s, n)
    }
    /// The scatter pay in total bets for this many reels showing one.
    pub fn scatter_pay(&self, reels: usize) -> u32 { if reels >= 3 { self.scatter[reels.min(5) - 3] } else { 0 } }
}

#[derive(Debug, PartialEq, Eq)]
pub struct VideoMachine {
    pub name: &'static [u8],
    pub theme: &'static VideoTheme,
    pub counts: [[u8; SYMBOLS]; REELS],
    pub line_bet: u32,
    pub spots: [Spot; 1],
    pub chips: [u32; 3],
}

pub const fn video(name: &'static [u8], theme: &'static VideoTheme, counts: [[u8; SYMBOLS]; REELS], line_bet: u32) -> VideoMachine {
    let unit = LINES * line_bet;
    VideoMachine { name, theme, counts, line_bet, spots: [Spot::new(0, b"Bet on 20 lines", Odds::EVEN, unit, unit, 5 * unit)], chips: [unit, 2 * unit, 5 * unit] }
}

pub const STOP_MS: u64 = 400;
pub const FREE_SPIN_MS: u64 = 2600;

#[derive(Clone, Debug, PartialEq)]
pub struct VideoSlot {
    pub m: &'static VideoMachine,
    strips: [Strip; REELS],
    rng: Rng,
    pub window: Window,
    spun: bool,
    pub line_bet: u32,
    /// This spin's line wins (line, pay) and scatter pay, for the panel.
    best_line: Option<(usize, u8, usize, u32)>,
    paying_lines: u32,
    spin_won: u32,
    pub free_left: u32,
    pub in_feature: bool,
    feature_won: u32,
    next_at: Option<u64>,
    staked: u32,
    returned: u32,
    spun_at: Option<u64>,
    now: u64,
}

impl VideoSlot {
    pub fn new(m: &'static VideoMachine, seed: u64) -> Self {
        VideoSlot { m, strips: m.counts.map(|c| Strip::build(&c)), rng: Rng::new(seed, 0x51075), window: Window::default(), spun: false, line_bet: 0,
                    best_line: None, paying_lines: 0, spin_won: 0, free_left: 0, in_feature: false, feature_won: 0, next_at: None,
                    staked: 0, returned: 0, spun_at: None, now: 0 }
    }
    pub fn strips(&self) -> &[Strip; REELS] { &self.strips }

    /// Read a spin stopped at `stops`, pays multiplied by `mult`: the money it wins.
    pub fn stop_at(&mut self, stops: [usize; REELS], mult: u32) -> u32 {
        let t = self.m.theme;
        self.window = Window::read(&self.strips, &stops);
        self.best_line = None;
        self.paying_lines = 0;
        let mut won = 0;
        for (i, rows) in LINES_5.iter().enumerate() {
            let (pay, s, n) = t.line_pay(self.window.line(rows));
            if pay == 0 { continue; }
            let w = pay * self.line_bet * mult;
            won += w;
            self.paying_lines += 1;
            if self.best_line.map_or(true, |b| w > b.3) { self.best_line = Some((i, s, n, w)); }
        }
        won += t.scatter_pay(self.window.reels_showing(SCATTER)) * self.line_bet * LINES * mult;
        self.spun = true;
        self.spun_at = None;
        self.spin_won = won;
        won
    }
    fn spin(&mut self, mult: u32) -> u32 {
        let stops = core::array::from_fn(|r| self.strips[r].spin(&mut self.rng));
        self.stop_at(stops, mult)
    }
    pub fn triggered(&self) -> bool { self.window.reels_showing(SCATTER) >= 3 }
    fn free_spin(&mut self) {
        let w = self.spin(FREE_MULT);
        self.feature_won += w;
        self.returned += w;
        self.free_left -= 1;
    }
    fn stopped(&self, hidden: bool, reel: usize) -> bool {
        !hidden || self.spun_at.map_or(false, |t| self.now >= t + STOP_MS * (reel as u64 + 1))
    }
}

impl TableGame for VideoSlot {
    fn name(&self) -> &'static [u8] { self.m.name }
    fn start_label(&self) -> &'static [u8] { b"Spin" }
    fn spots(&self) -> &'static [Spot] { &self.m.spots }
    fn limits(&self) -> Limits { Limits { min: self.m.spots[0].min, max: self.m.spots[0].max } }
    fn chips(&self) -> &'static [u32] { &self.m.chips }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.staked = slip.total();
        self.line_bet = self.staked / LINES;
        self.feature_won = 0;
        self.returned = self.spin(1);
        if self.triggered() {
            self.in_feature = true;
            self.free_left = FREE_SPINS;
            self.next_at = None;
            Step::Continue
        } else {
            Step::Settled(self.returned)
        }
    }
    fn actions(&self, _: &mut dyn Bank, _: &mut Actions) {}
    fn act(&mut self, _: &mut dyn Bank, _: u8) -> Result<Step, Refusal> { Err(Refusal::Unavailable) }
    fn advance(&mut self, _: &mut dyn Bank, now: u64) -> Option<Step> {
        if !self.in_feature { return None; }
        let due = *self.next_at.get_or_insert(now + FREE_SPIN_MS);
        if now < due { return None; }
        if self.free_left == 0 {
            self.in_feature = false;
            return Some(Step::Settled(self.returned));
        }
        self.free_spin();
        self.next_at = Some(now + FREE_SPIN_MS);
        None
    }
    fn finish_now(&mut self) -> Option<u32> {
        if !self.in_feature { return None; }
        while self.free_left > 0 { self.free_spin(); }
        self.in_feature = false;
        Some(self.returned)
    }
    fn reveal_ms(&self) -> u64 { STOP_MS * REELS as u64 }
    fn animate(&mut self, now: u64) {
        self.now = now;
        if self.spun_at.is_none() { self.spun_at = Some(now); }
    }
    fn describe(&self, hidden: bool, out: &mut Lines) {
        let t = self.m.theme;
        out.next().dollars(self.m.line_bet as i64).text(b" to ").dollars(5 * self.m.line_bet as i64).text(b" a line, 20 lines");
        if self.spun {
            for row in 0..ROWS {
                let l = out.next();
                for r in 0..REELS {
                    if r > 0 { l.text(b" "); }
                    write_cell(l, if self.stopped(hidden, r) { t.symbols[self.window.cells[row][r] as usize] } else { b" ~ " });
                }
            }
            let landed = self.stopped(hidden, REELS - 1);
            if landed {
                if let Some((i, s, n, w)) = self.best_line {
                    let l = out.next();
                    l.int(n as i64).text(b" ").text(t.symbols[s as usize]).text(b" on line ").int(i as i64 + 1).text(b" pays ").dollars(w as i64);
                    if self.paying_lines > 1 { l.text(b" (").int(self.paying_lines as i64).text(b" lines pay)"); }
                }
                let scat = self.window.reels_showing(SCATTER);
                if scat >= 3 { out.next().int(scat as i64).text(b" ").text(t.symbols[SCATTER as usize]).text(b" pay ").dollars((t.scatter_pay(scat) * self.line_bet * LINES) as i64); }
            }
            if self.in_feature || self.feature_won > 0 {
                let l = out.next();
                l.text(b"FREE SPINS x2: ").int(self.free_left as i64).text(b" of 10 left, won ").dollars(self.feature_won as i64);
            }
            if landed && !self.in_feature {
                let l = out.next();
                if self.returned > 0 { l.text(b"Won ").dollars(self.returned as i64); } else { l.text(b"No win"); }
            }
        }
        let l = out.next();
        l.text(t.symbols[WILD as usize]).text(b" wild on reels 2-4; 3+ ").text(t.symbols[SCATTER as usize]).text(b" anywhere: 10 free spins x2");
        let l = out.next();
        for s in 2..6 {
            if s > 2 { l.text(b"  "); }
            l.text(t.symbols[s]).text(b" ").int(t.pays[s][2] as i64);
        }
        l.text(b" (5 in a row)");
    }
    fn result(&self, out: &mut LogLine) {
        if self.returned == 0 { out.text(b"No win"); return; }
        out.text(b"Won ").dollars(self.returned as i64);
        if self.feature_won > 0 { out.text(b", ").dollars(self.feature_won as i64).text(b" of it in free spins"); }
    }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.returned }
}

impl VideoSlot {
 pub fn reel_age(&self)->Option<u64>{self.spun.then(||self.spun_at.map_or(0,|t|self.now.saturating_sub(t)))}
}

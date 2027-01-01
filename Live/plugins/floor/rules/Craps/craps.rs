//! Craps for the casino plugin.
//!
//! Each round is one roll. Bets ride on the layout between rolls; the session holds them
//! (TableGame::held) and the player can keep rolling with nothing new. The puck is OFF
//! for the come-out roll and ON with the point.
//!
//! - Line bets: Pass and Don't Pass (bar 12) on the come-out; Come and Don't Come while
//!   the point is on. Pass and Come stay until decided. An established Don't bet
//!   may come down or decrease, but cannot increase. $10 to $500.
//! - Odds behind Pass and Come pay true odds (2:1 on 4 and 10, 3:2 on 5 and 9, 6:5 on 6
//!   and 8), up to 3-4-5x the flat bet. Lay odds behind Don't Pass and Don't Come pay
//!   1:2, 2:3 and 5:6, up to 6x. Odds on come points are off on the come-out roll.
//! - Place 4 and 10 pay 9:5, 5 and 9 pay 7:5, 6 and 8 pay 7:6; off on the come-out.
//! - Hardways: 4 and 10 pay 7:1, 6 and 8 pay 9:1; they lose to a seven or the easy way.
//! - One-roll bets: Field (3, 4, 9, 10, 11 pay 1:1; 2 pays 2:1; 12 pays 3:1), Any 7 (4:1),
//!   Any craps (7:1), Yo 11 (15:1), Aces (30:1), Twelve (30:1).
//!
//! Winning place bets and hardways stay up and pay their winnings; everything else comes
//! down with its stake. Place bets, hardways and all odds can be taken down between rolls.
//! A player who leaves with contract bets has them rolled out at once, so they settle
//! fairly; everything else is handed back.
#![allow(dead_code)]

use crate::core_lib::*;
use crate::dice::*;
use crate::table::*;
use crate::wager::*;

pub const PASS: u8 = 0;
pub const DONT_PASS: u8 = 1;
pub const COME: u8 = 2;
pub const DONT_COME: u8 = 3;
pub const PASS_ODDS: u8 = 4;
pub const LAY_ODDS: u8 = 5;
pub const PLACE: u8 = 6; // 6..=11 for 4, 5, 6, 8, 9, 10
pub const FIELD: u8 = 12;
pub const HARD: u8 = 13; // 13..=16 for 4, 6, 8, 10
pub const ANY_SEVEN: u8 = 17;
pub const ANY_CRAPS: u8 = 18;
pub const YO: u8 = 19;
pub const ACES: u8 = 20;
pub const TWELVE: u8 = 21;
pub const COME_ODDS: u8 = 22; // 22..=27 for 4, 5, 6, 8, 9, 10
pub const DC_LAY: u8 = 28; // 28..=33 for 4, 5, 6, 8, 9, 10
pub const SPOT_COUNT: usize = 34;

/// The box numbers.
pub const NUMBERS: [u8; 6] = [4, 5, 6, 8, 9, 10];
pub const HARDWAYS: [u8; 4] = [4, 6, 8, 10];
fn number_index(n: u8) -> Option<usize> { NUMBERS.iter().position(|&x| x == n) }

/// True odds on a point, and the most odds as a multiple of the flat bet (3-4-5x).
pub const fn true_odds(n: u8) -> Odds {
    match n { 4 | 10 => Odds { num: 2, den: 1 }, 5 | 9 => Odds { num: 3, den: 2 }, _ => Odds { num: 6, den: 5 } }
}
pub const fn lay_odds(n: u8) -> Odds { let o = true_odds(n); Odds { num: o.den, den: o.num } }
pub const fn odds_multiple(n: u8) -> u32 { match n { 4 | 10 => 3, 5 | 9 => 4, _ => 5 } }
pub const LAY_MULTIPLE: u32 = 6;
pub const fn place_odds(n: u8) -> Odds {
    match n { 4 | 10 => Odds { num: 9, den: 5 }, 5 | 9 => Odds { num: 7, den: 5 }, _ => Odds { num: 7, den: 6 } }
}
const fn hard_odds(n: u8) -> Odds { if n == 6 || n == 8 { Odds::to_one(9) } else { Odds::to_one(7) } }

const fn line(id: u8, label: &'static [u8]) -> Spot { Spot::new(id, label, Odds::EVEN, 5, 10, 500) }
const fn prop(id: u8, label: &'static [u8], odds: Odds) -> Spot { Spot::new(id, label, odds, 5, 5, 100) }
const fn odds_spot(id: u8, label: &'static [u8]) -> Spot {
    // $5 chips pay whole dollars except on 5 and 9. Pass takes its number
    // from the puck at run time. check() also validates any saved slip.
    let unit = if id == COME_ODDS + 1 || id == COME_ODDS + 4 { 10 } else { 5 };
    Spot::new(id, label, Odds::EVEN, unit, unit, 2500)
}
const fn lay_spot(id: u8, label: &'static [u8]) -> Spot { Spot::new(id, label, Odds::EVEN, 6, 6, 3000) }
const fn place_spot(id: u8, label: &'static [u8], n: u8) -> Spot {
    Spot::new(id, label, place_odds(n), if n == 6 || n == 8 { 6 } else { 5 }, 5, 500)
}

pub const SPOTS: [Spot; SPOT_COUNT] = [
    line(PASS, b"Pass line"),
    line(DONT_PASS, b"Don't pass"),
    line(COME, b"Come"),
    line(DONT_COME, b"Don't come"),
    odds_spot(PASS_ODDS, b"Odds behind pass"),
    lay_spot(LAY_ODDS, b"Lay odds behind don't pass"),
    place_spot(6, b"Place 4", 4),
    place_spot(7, b"Place 5", 5),
    place_spot(8, b"Place 6", 6),
    place_spot(9, b"Place 8", 8),
    place_spot(10, b"Place 9", 9),
    place_spot(11, b"Place 10", 10),
    Spot::new(FIELD, b"Field (2 pays 2:1, 12 pays 3:1)", Odds::EVEN, 5, 5, 500),
    prop(13, b"Hard 4", Odds::to_one(7)),
    prop(14, b"Hard 6", Odds::to_one(9)),
    prop(15, b"Hard 8", Odds::to_one(9)),
    prop(16, b"Hard 10", Odds::to_one(7)),
    prop(ANY_SEVEN, b"Any seven", Odds::to_one(4)),
    prop(ANY_CRAPS, b"Any craps", Odds::to_one(7)),
    prop(YO, b"Yo eleven", Odds::to_one(15)),
    prop(ACES, b"Aces (2)", Odds::to_one(30)),
    prop(TWELVE, b"Twelve", Odds::to_one(30)),
    odds_spot(22, b"Odds on come 4"),
    odds_spot(23, b"Odds on come 5"),
    odds_spot(24, b"Odds on come 6"),
    odds_spot(25, b"Odds on come 8"),
    odds_spot(26, b"Odds on come 9"),
    odds_spot(27, b"Odds on come 10"),
    lay_spot(28, b"Lay odds on don't come 4"),
    lay_spot(29, b"Lay odds on don't come 5"),
    lay_spot(30, b"Lay odds on don't come 6"),
    lay_spot(31, b"Lay odds on don't come 8"),
    lay_spot(32, b"Lay odds on don't come 9"),
    lay_spot(33, b"Lay odds on don't come 10"),
];
pub const CHIPS: [u32; 4] = [5, 25, 100, 500];
// TableGame::spots returns a static slice. Keep the initial $10 minimum on
// the control rail while permitting $5 additions to existing odds. Only
// Come 4,6,8,10 need distinct start/top-up states (four bits). Pass has
// three states: first bet, top-up, or point 5/9 with a $10 chip increment.
const FLEX_COME: [usize; 4] = [0, 2, 3, 5];
static ODDS_MENUS: [[Spot; SPOT_COUNT]; 48] = {
    let mut menus = [SPOTS; 48];
    let mut m = 0;
    while m < menus.len() {
        let pass = &mut menus[m][PASS_ODDS as usize];
        if m / 16 != 1 { pass.min = 10; }
        if m / 16 == 2 { pass.unit = 10; }
        let mut k = 0;
        while k < FLEX_COME.len() {
            if m & (1 << k) == 0 { menus[m][COME_ODDS as usize + FLEX_COME[k]].min = 10; }
            k += 1;
        }
        m += 1;
    }
    menus
};
pub const LIMITS: Limits = Limits { min: 5, max: 5000 };
/// The dice tumbling.
pub const ROLL_MS: u64 = 2000;
pub const HISTORY: usize = 10;

/// Everything riding on the layout. Arrays are indexed by the box number's place in
/// NUMBERS (or HARDWAYS for `hard`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Layout {
    pub pass: u32,
    pub dont: u32,
    pub pass_odds: u32,
    pub lay: u32,
    /// Come and Don't Come bets waiting for their first roll.
    pub come: u32,
    pub dont_come: u32,
    pub come_on: [u32; 6],
    pub come_odds: [u32; 6],
    pub dc_on: [u32; 6],
    pub dc_lay: [u32; 6],
    pub place: [u32; 6],
    pub hard: [u32; 4],
    pub field: u32,
    pub any_seven: u32,
    pub any_craps: u32,
    pub yo: u32,
    pub aces: u32,
    pub twelve: u32,
}

impl Layout {
    pub fn total(&self) -> u32 {
        let s = |a: &[u32]| a.iter().sum::<u32>();
        self.pass + self.dont + self.pass_odds + self.lay + self.come + self.dont_come + s(&self.come_on) + s(&self.come_odds)
            + s(&self.dc_on) + s(&self.dc_lay) + s(&self.place) + s(&self.hard)
            + self.field + self.any_seven + self.any_craps + self.yo + self.aces + self.twelve
    }
    /// Bets that must stay until a roll decides them.
    pub fn contract(&self) -> u32 {
        self.pass + self.come + self.come_on.iter().sum::<u32>()
    }
    pub fn odds(&self) -> u32 {
        self.pass_odds + self.lay + self.come_odds.iter().sum::<u32>() + self.dc_lay.iter().sum::<u32>()
    }
}

/// What one roll did, for the toast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Event { #[default] None, Natural, Craps, PointSet(u8), PointMade(u8), SevenOut, Rolled }

#[derive(Clone, Debug, PartialEq)]
pub struct Craps {
    dice: Dice,
    pub point: Option<u8>,
    pub bets: Layout,
    /// 0 selects Don't Pass and 1..=6 select numbered Don't Come bets.
    dark_cursor: usize,
    history: [Roll; HISTORY],
    rolls: u32,
    event: Event,
    staked: u32,
    returned: u32,
    /// Winnings less losing stakes, of the bets this roll decided.
    net: i64,
}

impl Craps {
    pub fn new(seed: u64) -> Self {
        Craps { dice: Dice::new(seed, 6), point: None, bets: Layout::default(), history: [Roll::new(1, 1); HISTORY], rolls: 0,
                event: Event::None, staked: 0, returned: 0, net: 0, dark_cursor: 0 }
    }
    pub fn last(&self) -> Option<Roll> { if self.rolls > 0 { Some(self.history[0]) } else { None } }
    pub fn history(&self) -> &[Roll] { &self.history[..(self.rolls as usize).min(HISTORY)] }
    pub fn event(&self) -> Event { self.event }

    /// Put a slip's bets on the layout.
    pub fn add(&mut self, slip: &BetSlip) {
        for (id, a) in slip.iter() {
            let b = &mut self.bets;
            match id {
                PASS => b.pass += a,
                DONT_PASS => b.dont += a,
                COME => b.come += a,
                DONT_COME => b.dont_come += a,
                PASS_ODDS => b.pass_odds += a,
                LAY_ODDS => b.lay += a,
                6..=11 => b.place[(id - PLACE) as usize] += a,
                FIELD => b.field += a,
                13..=16 => b.hard[(id - HARD) as usize] += a,
                ANY_SEVEN => b.any_seven += a,
                ANY_CRAPS => b.any_craps += a,
                YO => b.yo += a,
                ACES => b.aces += a,
                TWELVE => b.twelve += a,
                22..=27 => b.come_odds[(id - COME_ODDS) as usize] += a,
                28..=33 => b.dc_lay[(id - DC_LAY) as usize] += a,
                _ => {}
            }
        }
    }

    /// Settle one roll against the layout. The money handed back: stakes of bets that
    /// come down and all winnings.
    pub fn apply(&mut self, roll: Roll) -> u32 {
        let t = roll.total();
        let come_out = self.point.is_none();
        let b = &mut self.bets;
        let mut m = Tally::default();

        // One-roll bets.
        let field = match t { 2 => Some(Odds::to_one(2)), 12 => Some(Odds::to_one(3)), 3 | 4 | 9 | 10 | 11 => Some(Odds::EVEN), _ => None };
        m.settle(&mut b.field, field, false);
        m.settle(&mut b.any_seven, if t == 7 { Some(Odds::to_one(4)) } else { None }, false);
        m.settle(&mut b.any_craps, if matches!(t, 2 | 3 | 12) { Some(Odds::to_one(7)) } else { None }, false);
        m.settle(&mut b.yo, if t == 11 { Some(Odds::to_one(15)) } else { None }, false);
        m.settle(&mut b.aces, if t == 2 { Some(Odds::to_one(30)) } else { None }, false);
        m.settle(&mut b.twelve, if t == 12 { Some(Odds::to_one(30)) } else { None }, false);

        // Hardways: always working. Win stays up.
        for (i, &n) in HARDWAYS.iter().enumerate() {
            let s = b.hard[i];
            if s == 0 { continue; }
            if t == n && roll.hard() { m.win(hard_odds(n).winnings(s)); }
            else if t == 7 || t == n { b.hard[i] = 0; m.lose(s); }
        }

        // Place bets: off on the come-out. Win stays up.
        if !come_out {
            for (i, &n) in NUMBERS.iter().enumerate() {
                let s = b.place[i];
                if s == 0 { continue; }
                if t == n { m.win(place_odds(n).winnings(s)); }
                else if t == 7 { b.place[i] = 0; m.lose(s); }
            }
        }

        // Come and Don't Come bets already on a number.
        for (i, &n) in NUMBERS.iter().enumerate() {
            if t == n {
                m.settle(&mut b.come_on[i], Some(Odds::EVEN), false);
                let odds = if come_out { None } else { Some(true_odds(n)) };
                m.settle(&mut b.come_odds[i], odds, come_out);
                m.settle(&mut b.dc_on[i], None, false);
                m.settle(&mut b.dc_lay[i], None, false);
            } else if t == 7 {
                m.settle(&mut b.come_on[i], None, false);
                m.settle(&mut b.come_odds[i], None, come_out); // off on the come-out: returned
                m.settle(&mut b.dc_on[i], Some(Odds::EVEN), false);
                m.settle(&mut b.dc_lay[i], Some(lay_odds(n)), false);
            }
        }

        // New Come and Don't Come bets: their own come-out.
        match t {
            7 | 11 => { m.settle(&mut b.come, Some(Odds::EVEN), false); m.settle(&mut b.dont_come, None, false); }
            2 | 3 => { m.settle(&mut b.come, None, false); m.settle(&mut b.dont_come, Some(Odds::EVEN), false); }
            12 => { m.settle(&mut b.come, None, false); m.settle(&mut b.dont_come, None, true); }
            n => {
                let i = number_index(n).unwrap_or(0);
                b.come_on[i] += core::mem::take(&mut b.come);
                b.dc_on[i] += core::mem::take(&mut b.dont_come);
            }
        }

        // The line.
        self.event = Event::Rolled;
        match self.point {
            None => match t {
                7 | 11 => { m.settle(&mut b.pass, Some(Odds::EVEN), false); m.settle(&mut b.dont, None, false); self.event = Event::Natural; }
                2 | 3 => { m.settle(&mut b.pass, None, false); m.settle(&mut b.dont, Some(Odds::EVEN), false); self.event = Event::Craps; }
                12 => { m.settle(&mut b.pass, None, false); m.settle(&mut b.dont, None, true); self.event = Event::Craps; }
                n => { self.point = Some(n); self.event = Event::PointSet(n); }
            },
            Some(p) if t == p => {
                m.settle(&mut b.pass, Some(Odds::EVEN), false);
                m.settle(&mut b.pass_odds, Some(true_odds(p)), false);
                m.settle(&mut b.dont, None, false);
                m.settle(&mut b.lay, None, false);
                self.point = None;
                self.event = Event::PointMade(p);
            }
            Some(p) if t == 7 => {
                m.settle(&mut b.pass, None, false);
                m.settle(&mut b.pass_odds, None, false);
                m.settle(&mut b.dont, Some(Odds::EVEN), false);
                m.settle(&mut b.lay, Some(lay_odds(p)), false);
                self.point = None;
                self.event = Event::SevenOut;
            }
            Some(_) => {}
        }
        self.net += m.net;
        m.back
    }

    fn record(&mut self, roll: Roll) {
        self.history.copy_within(0..HISTORY - 1, 1);
        self.history[0] = roll;
        self.rolls += 1;
    }

    fn spot_riding(&self, id: u8) -> u32 {
        let b = &self.bets;
        match id {
            PASS => b.pass, DONT_PASS => b.dont, COME => b.come, DONT_COME => b.dont_come,
            PASS_ODDS => b.pass_odds, LAY_ODDS => b.lay,
            6..=11 => b.place[(id - PLACE) as usize],
            FIELD => b.field,
            13..=16 => b.hard[(id - HARD) as usize],
            ANY_SEVEN => b.any_seven, ANY_CRAPS => b.any_craps, YO => b.yo, ACES => b.aces, TWELVE => b.twelve,
            22..=27 => b.come_odds[(id - COME_ODDS) as usize],
            28..=33 => b.dc_lay[(id - DC_LAY) as usize],
            _ => 0,
        }
    }

    /// The most a spot may hold in all, riding and new together.
    fn spot_cap(&self, id: u8) -> u32 {
        let b = &self.bets;
        let s = &SPOTS[id as usize];
        match (id, self.point) {
            (PASS_ODDS, Some(p)) => odds_multiple(p) * b.pass,
            (LAY_ODDS, Some(_)) => LAY_MULTIPLE * b.dont,
            (22..=27, _) => { let i = (id - COME_ODDS) as usize; odds_multiple(NUMBERS[i]) * b.come_on[i] }
            (28..=33, _) => LAY_MULTIPLE * b.dc_on[(id - DC_LAY) as usize],
            (PASS_ODDS | LAY_ODDS, None) => 0,
            _ => s.max,
        }
    }

    fn dark_pair(&self, i: usize) -> (u32, u32) {
        if i == 0 { (self.bets.dont, self.bets.lay) }
        else { (self.bets.dc_on[i - 1], self.bets.dc_lay[i - 1]) }
    }
    fn dark_from(&self, start: usize) -> Option<usize> {
        (0..7).map(|offset| (start + offset) % 7).find(|&i| self.dark_pair(i).0 != 0)
    }
}

/// Money a roll hands back, and the result of the bets it decided.
#[derive(Default)]
struct Tally { back: u32, net: i64 }

impl Tally {
    /// A bet that comes down: paid with its stake, pushed, or lost.
    fn settle(&mut self, stake: &mut u32, outcome: Option<Odds>, push: bool) {
        let s = core::mem::take(stake);
        if s == 0 { return; }
        if let Some(o) = outcome { let w = o.winnings(s); self.back += s + w; self.net += w as i64; }
        else if push { self.back += s; }
        else { self.net -= s as i64; }
    }
    /// Winnings on a bet that stays up.
    fn win(&mut self, w: u32) { self.back += w; self.net += w as i64; }
    fn lose(&mut self, s: u32) { self.net -= s as i64; }
}

const fn take_down_label(id: u8) -> &'static [u8] {
    match id { 0 => b"Take down place bets ", 1 => b"Take down hardways ", _ => b"Take down odds " }
}

// Action ids encode the actual target. Selecting an old row cannot take
// down a different number after a previous bet disappears.
const DOWN: u8 = 3;
const LESS_FIVE: u8 = DOWN + 7;
const LESS_TEN: u8 = LESS_FIVE + 7;
const SELECT_DARK: u8 = LESS_TEN + 7;

fn dark_label(line: &mut LogLine, i: usize) -> &mut LogLine {
    if i == 0 { line.text(b"Don't pass") }
    else { line.text(b"Don't come ").int(NUMBERS[i - 1] as i64) }
}

impl TableGame for Craps {
    fn name(&self) -> &'static [u8] { b"Craps" }
    fn start_label(&self) -> &'static [u8] { b"Roll" }
    fn spots(&self) -> &'static [Spot] {
        let mut m = if matches!(self.point, Some(5 | 9)) { 32 }
                    else if self.bets.pass_odds > 0 { 16 } else { 0 };
        for (k, &i) in FLEX_COME.iter().enumerate() {
            if self.bets.come_odds[i] > 0 { m |= 1 << k; }
        }
        &ODDS_MENUS[m]
    }
    fn limits(&self) -> Limits { LIMITS }
    fn chips(&self) -> &'static [u32] { &CHIPS }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.staked = slip.total();
        self.net = 0;
        self.add(slip);
        let roll = self.dice.roll();
        self.record(roll);
        self.returned = self.apply(roll);
        Step::Settled(self.returned)
    }
    fn actions(&self, _: &mut dyn Bank, _: &mut Actions) {}
    fn act(&mut self, _: &mut dyn Bank, _: u8) -> Result<Step, Refusal> { Err(Refusal::Unavailable) }
    fn finish_now(&mut self) -> Option<u32> { None }
    fn reveal_ms(&self) -> u64 { ROLL_MS }
    fn describe(&self, hidden: bool, out: &mut Lines) {
        let b = &self.bets;
        // During the roll the puck and the layout are as they were: show the roll coming.
        if hidden { out.next().text(b"The dice are rolling..."); }
        let l = out.next();
        match self.point {
            Some(p) if !hidden => { l.text(b"Puck ON ").int(p as i64); }
            _ if !hidden => { l.text(b"Puck OFF: come-out roll"); }
            _ => {}
        }
        if !hidden && !self.history().is_empty() {
            let l = out.next();
            l.text(b"Rolls: ");
            for (i, r) in self.history().iter().enumerate() {
                if i > 0 { l.text(b" "); }
                l.int(r.total() as i64);
            }
        }
        if b.pass + b.dont > 0 {
            let l = out.next();
            if b.pass > 0 { l.text(b"Pass ").dollars(b.pass as i64); if b.pass_odds > 0 { l.text(b" odds ").dollars(b.pass_odds as i64); } }
            if b.pass > 0 && b.dont > 0 { l.text(b"   "); }
            if b.dont > 0 { l.text(b"Don't ").dollars(b.dont as i64); if b.lay > 0 { l.text(b" lay ").dollars(b.lay as i64); } }
        }
        fn list(label: &[u8], on: &[u32], extra: &[u32], numbers: &[u8], out: &mut Lines) {
            if on.iter().all(|&a| a == 0) { return; }
            let l = out.next();
            l.text(label);
            for (i, &a) in on.iter().enumerate() {
                if a == 0 { continue; }
                l.text(b" ").int(numbers[i] as i64).text(b":").dollars(a as i64);
                if extra.get(i).copied().unwrap_or(0) > 0 { l.text(b"+").dollars(extra[i] as i64); }
            }
        }
        list(b"Come", &b.come_on, &b.come_odds, &NUMBERS, out);
        list(b"Don't come", &b.dc_on, &b.dc_lay, &NUMBERS, out);
        list(b"Place", &b.place, &[], &NUMBERS, out);
        list(b"Hard", &b.hard, &[], &HARDWAYS, out);
        if !hidden { out.next().text(b"On the table ").dollars(b.total() as i64); }
    }
    fn result(&self, out: &mut LogLine) {
        let Some(r) = self.last() else { return };
        r.write(out);
        match self.event {
            Event::Natural => { out.text(b" natural"); }
            Event::Craps => { out.text(b" craps"); }
            Event::PointSet(p) => { out.text(b", the point is ").int(p as i64); }
            Event::PointMade(_) => { out.text(b", point made"); }
            Event::SevenOut => { out.text(b", seven out"); }
            Event::Rolled | Event::None => {}
        }
    }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.returned }
    fn net(&self) -> i64 { self.net }

    fn held(&self) -> u32 { self.bets.total() }
    fn cash_out(&mut self) -> u32 {
        // Everything that can come down comes down; contract bets are rolled out.
        let b = &mut self.bets;
        let mut back = b.total() - b.contract();
        let keep = Layout { pass: b.pass, come: b.come, come_on: b.come_on, ..Layout::default() };
        *b = keep;
        self.dark_cursor = 0;
        let mut guard = 0;
        while self.bets.contract() > 0 && guard < 100_000 {
            let roll = self.dice.roll();
            back += self.apply(roll);
            guard += 1;
        }
        self.bets = Layout::default();
        self.point = None;
        back
    }
    fn can_start_empty(&self) -> bool { self.bets.total() > 0 }
    fn riding(&self, id: u8) -> u32 { self.spot_riding(id) }
    fn spot_open(&self, id: u8) -> bool {
        let on = self.point.is_some();
        match id {
            PASS | DONT_PASS => !on,
            COME | DONT_COME => on,
            PASS_ODDS => on && self.bets.pass > 0,
            LAY_ODDS => on && self.bets.dont > 0,
            22..=27 => self.bets.come_on[(id - COME_ODDS) as usize] > 0,
            28..=33 => self.bets.dc_on[(id - DC_LAY) as usize] > 0,
            _ => true,
        }
    }
    fn spot_max(&self, spot: &Spot) -> u32 { self.spot_cap(spot.id).saturating_sub(self.spot_riding(spot.id)) }
    fn pays(&self, spot: &Spot) -> Option<Odds> {
        Some(match (spot.id, self.point) {
            (PASS_ODDS, Some(p)) => true_odds(p),
            (LAY_ODDS, Some(p)) => lay_odds(p),
            (22..=27, _) => true_odds(NUMBERS[(spot.id - COME_ODDS) as usize]),
            (28..=33, _) => lay_odds(NUMBERS[(spot.id - DC_LAY) as usize]),
            _ => spot.odds,
        })
    }
    fn check(&self, slip: &BetSlip) -> Result<(), SlipError> {
        let spots = self.spots();
        for (id, a) in slip.iter() {
            let spot = spots.get(id as usize).ok_or(SlipError::UnknownSpot)?;
            if !self.spot_open(id) { return Err(SlipError::UnknownSpot); }
            if a > self.spot_max(spot) { return Err(SlipError::SpotMax); }
            if a % spot.unit != 0 { return Err(SlipError::Unit); }
            if a < spot.min { return Err(SlipError::BelowMin); }
        }
        Ok(())
    }
    fn table_actions(&self, out: &mut Actions) {
        let b = &self.bets;
        let place: u32 = b.place.iter().sum();
        let hard: u32 = b.hard.iter().sum();
        if place > 0 { out.push(0).text(take_down_label(0)).dollars(place as i64); }
        if hard > 0 { out.push(1).text(take_down_label(1)).dollars(hard as i64); }
        if b.odds() > 0 { out.push(2).text(take_down_label(2)).dollars(b.odds() as i64); }

        // Keep all existing actions reachable even with seven Don't bets
        // and only six action rows available. Rotate the selected flat.
        let Some(i) = self.dark_from(self.dark_cursor) else { return };
        let (flat, lay) = self.dark_pair(i);
        dark_label(out.push(DOWN + i as u8).text(b"Down "), i)
            .text(b" ").dollars((flat + lay) as i64);
        if let Some(next) = self.dark_from(i + 1).filter(|&j| j != i) {
            dark_label(out.push(SELECT_DARK + next as u8).text(b"Edit "), next);
        }
        for (id, cut) in [(LESS_FIVE, 5), (LESS_TEN, 10)] {
            if flat < 10 + cut || out.len() >= MAX_ACTIONS { continue; }
            let excess = lay.saturating_sub((flat - cut) * LAY_MULTIPLE);
            let l = dark_label(out.push(id + i as u8), i).text(b" -").dollars(cut as i64);
            if excess > 0 { l.text(b" (+").dollars(excess as i64).text(b")"); }
        }
    }
    fn table_act(&mut self, id: u8) -> u32 {
        if id >= DOWN {
            let mut offered = Actions::default();
            self.table_actions(&mut offered);
            if !offered.has(id) { return 0; }
            let i = ((id - DOWN) % 7) as usize;
            self.dark_cursor = i;
            if id >= SELECT_DARK { return 0; }
            let b = &mut self.bets;
            let (flat, lay) = if i == 0 { (&mut b.dont, &mut b.lay) }
                              else { (&mut b.dc_on[i - 1], &mut b.dc_lay[i - 1]) };
            let cut = if id >= LESS_TEN { 10 } else if id >= LESS_FIVE { 5 } else { *flat };
            *flat -= cut;
            let excess = lay.saturating_sub(*flat * LAY_MULTIPLE);
            *lay -= excess;
            return cut + excess;
        }
        let b = &mut self.bets;
        match id {
            0 => { let s = b.place.iter().sum(); b.place = [0; 6]; s }
            1 => { let s = b.hard.iter().sum(); b.hard = [0; 4]; s }
            2 => { let s = b.odds(); b.pass_odds = 0; b.lay = 0; b.come_odds = [0; 6]; b.dc_lay = [0; 6]; s }
            _ => 0,
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

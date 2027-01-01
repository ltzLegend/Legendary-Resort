//! Legendary Casino: the Resort 34 casino tables and machines, played for the
//! character's own cash through ViceHook 0.16. One plugin runs every game on the floor. See ../README.md for
//! the games, the money model, the controls and what is still to be checked in game.
//!
//! This file is the crate root for the plugin and for every gameplay test:
//!   rustc --edition=2021 --test casino.rs                   (all tests)
//!   rustc --edition=2021 --crate-type=cdylib -C panic=abort -C opt-level=2 casino.rs
//!         [--cfg table_here]                                (the plugin; the test build)
//!
//! Layers, each tested offline:
//! - Common: core (money, time, text, maths), cards, wager (bets and payouts),
//!   table (the session and menu every game shares), sites (the floor plan).
//! - Common also has dice, poker (hand ranks) and reels (slot strips and lines).
//! - Games: Blackjack21, Baccarat, Roulette, Craps, Uth (Ultimate Texas Hold'em),
//!   Holdem (against bots), VideoPoker and Slots. Each is only its rules, a TableGame.
//! - Common/vh.rs: the ViceHook binding, built only for the DLL.
#![cfg_attr(not(test), no_std)]

#[path = "../Common/core.rs"]
pub mod core_lib;
#[path = "../Common/cards.rs"]
pub mod cards;
#[path = "../Common/dice.rs"]
pub mod dice;
#[path = "../Common/poker.rs"]
pub mod poker;
#[path = "../Common/wager.rs"]
pub mod wager;
#[path = "../Common/table.rs"]
pub mod table;
#[path = "../Common/sites.rs"]
pub mod sites;
#[path = "../Common/marks.rs"]
pub mod marks;
#[path = "../Common/props.rs"]
pub mod props;
#[cfg(test)]
#[path = "../Common/testkit.rs"]
pub mod testkit;
#[cfg(not(test))]
#[path = "../Common/vh.rs"]
#[macro_use]
pub mod vh;

#[path = "../Blackjack21/blackjack.rs"]
pub mod blackjack;
#[path = "../Baccarat/baccarat.rs"]
pub mod baccarat;
#[path = "../Roulette/inside.rs"]
pub mod inside;
#[path = "../Roulette/roulette.rs"]
pub mod roulette;
#[path = "../Craps/craps.rs"]
pub mod craps;
#[path = "../VideoPoker/videopoker.rs"]
pub mod videopoker;
#[path = "../Uth/uth.rs"]
pub mod uth;
#[path = "../Common/reels.rs"]
pub mod reels;
#[path = "../Slots/slots.rs"]
pub mod slots;
#[path = "../Holdem/holdem.rs"]
pub mod holdem;

use core_lib::*;
use sites::*;
use table::*;

use slots::{classic::ClassicSlot, themes, video::VideoSlot};
use videopoker::VideoPoker;

/// The sessions, one per game: tables of the same game share one, and so do machines
/// of the same game in different banks.
pub const SEAT_BLACKJACK: usize = 0;
pub const SEAT_BACCARAT: usize = 1;
pub const SEAT_ROULETTE: usize = 2;
pub const SEAT_CRAPS: usize = 3;
pub const SEAT_UTH: usize = 4;
/// Hold'em at $2/$5, $5/$10 and $25/$50: the poker room's first three tables.
pub const SEAT_HOLDEM: [usize; 3] = [5, 6, 7];
/// Main-floor machines: classic (4), video (4), video poker (3).
pub const MAIN_MACHINES: [usize; 11] = [8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18];
/// High-limit machines: classic (4), video (4), video poker (1).
pub const HIGH_MACHINES: [usize; 9] = [19, 20, 21, 22, 23, 24, 25, 26, 27];
pub const SEATS: usize = 28;

/// A bank shows eight machines (floor.py: two sides of four), each bank starting from a
/// different one so neighbouring banks differ.
pub const BANK_SIZE: usize = 8;
const fn banks() -> [[usize; BANK_SIZE]; 12] {
    let mut b = [[0; BANK_SIZE]; 12];
    let mut i = 0;
    while i < 12 {
        let mut k = 0;
        while k < BANK_SIZE {
            b[i][k] = if i < MAIN_SLOT_BANKS { MAIN_MACHINES[(3 * i + k) % 11] } else { HIGH_MACHINES[(3 * (i - MAIN_SLOT_BANKS) + k) % 9] };
            k += 1;
        }
        i += 1;
    }
    b
}
pub static BANKS: [[usize; BANK_SIZE]; 12] = banks();

/// The sessions behind a site of the floor plan.
pub fn seats_for(i: usize) -> &'static [usize] {
    let site = &SITES[i];
    match site.kind {
        Kind::Blackjack => &[SEAT_BLACKJACK],
        Kind::Baccarat => &[SEAT_BACCARAT],
        Kind::Roulette => &[SEAT_ROULETTE],
        Kind::Craps => &[SEAT_CRAPS],
        Kind::Uth => &[SEAT_UTH],
        Kind::Holdem => {
            let n = SITES[..i].iter().filter(|s| s.kind == Kind::Holdem).count();
            core::slice::from_ref(&SEAT_HOLDEM[n.min(2)])
        }
        Kind::Slots => &BANKS[i.min(11)],
    }
}

/// The Resort 34 tables and slot banks.
pub fn resort_tables() -> [Table; SITES.len()] {
    core::array::from_fn(|i| Table { anchor: SITES[i].anchor(), seats: SeatList::of(seats_for(i)) })
}

/// The marks file's game ids (MARKERS.md) and the sessions they play.
pub const TABLE_IDS: [(&[u8], usize); 8] = [
    (b"blackjack", SEAT_BLACKJACK), (b"baccarat", SEAT_BACCARAT), (b"roulette", SEAT_ROULETTE), (b"craps", SEAT_CRAPS),
    (b"uth", SEAT_UTH), (b"holdem_low", SEAT_HOLDEM[0]), (b"holdem_mid", SEAT_HOLDEM[1]), (b"holdem_high", SEAT_HOLDEM[2]),
];
/// Slot machine ids, in MAIN_MACHINES order; the reel games come in HIGH_MACHINES order too.
pub const MACHINE_IDS: [&[u8]; 11] = [
    b"lucky_sevens", b"diamond_wild", b"cherry_strike", b"gold_multiplier",
    b"palm_royale", b"neon_tides", b"sapphire_nights", b"lucky_lagoon",
    b"jacks_8_5", b"deuces_wild", b"double_double",
];
pub const HIGH_POKER_ID: &[u8] = b"jacks_9_6";

/// The session of a table in the marks file: its kind's own, or a hold'em stake.
pub fn table_seat(kind: Kind, game: &[u8]) -> Option<usize> {
    let id: &[u8] = match kind {
        Kind::Slots => return None,
        Kind::Holdem => game,
        _ if game.is_empty() => kind_id(kind),
        _ => game,
    };
    let seat = TABLE_IDS.iter().find(|(name, _)| *name == id)?.1;
    // A table's game must be its own kind's.
    let same = match kind { Kind::Holdem => SEAT_HOLDEM.contains(&seat), _ => id == kind_id(kind) };
    if same { Some(seat) } else { None }
}

fn kind_id(kind: Kind) -> &'static [u8] {
    match kind {
        Kind::Blackjack => b"blackjack", Kind::Baccarat => b"baccarat", Kind::Roulette => b"roulette",
        Kind::Craps => b"craps", Kind::Uth => b"uth", Kind::Holdem => b"holdem", Kind::Slots => b"slots",
    }
}

/// The session of a slot machine: its game at its limit, if that version exists.
pub fn machine_seat(game: &[u8], limit: marks::Limit) -> Option<usize> {
    let i = MACHINE_IDS.iter().position(|&g| g == game);
    match (limit, i) {
        (marks::Limit::Main, Some(i)) => Some(MAIN_MACHINES[i]),
        (marks::Limit::High, Some(i)) if i < 8 => Some(HIGH_MACHINES[i]),
        (marks::Limit::High, None) if game == HIGH_POKER_ID => Some(HIGH_MACHINES[8]),
        _ => None,
    }
}

/// The floor from a marks file into `out`: (tables placed, sites or machines skipped
/// because their game doesn't exist).
pub fn marks_tables(m: &marks::Marks, out: &mut [Table]) -> (usize, usize) {
    let (mut n, mut skipped) = (0, 0);
    for s in m.sites() {
        let mut seats = SeatList::NONE;
        if s.kind == Kind::Slots {
            for mc in &s.machines[..s.n_machines] {
                match machine_seat(mc.game.bytes(), mc.limit) { Some(seat) => { seats.push(seat); } None => skipped += 1 }
            }
        } else if let Some(seat) = table_seat(s.kind, s.game.bytes()) {
            seats.push(seat);
        }
        let anchor = if s.offer.finite() && s.radius > 0. { Some(Anchor { offer: s.offer, radius: s.radius }) } else { None };
        match anchor {
            Some(anchor) if !seats.is_empty() && n < out.len() => { out[n] = Table { anchor, seats }; n += 1; }
            _ => skipped += 1,
        }
    }
    (n, skipped)
}

/// The game menu (Delete) lists every game: tables, poker, reel slots, video slots,
/// video poker. Only the test build turns it on.
pub const MENU_GAMES: [usize; SEATS] = [
    SEAT_BLACKJACK, SEAT_BACCARAT, SEAT_ROULETTE, SEAT_CRAPS, SEAT_UTH, 5, 6, 7,
    8, 9, 10, 11, 19, 20, 21, 22, 12, 13, 14, 15, 23, 24, 25, 26, 16, 17, 18, 27,
];

pub struct Casino {
    pub floor: Floor,
    pub blackjack: Session<blackjack::Blackjack>,
    pub baccarat: Session<baccarat::Baccarat>,
    pub roulette: Session<roulette::Roulette>,
    pub craps: Session<craps::Craps>,
    pub uth: Session<uth::Uth>,
    pub holdem: [Session<holdem::Holdem>; 3],
    /// Main floor then high limit, in each four games.
    pub classic: [Session<ClassicSlot>; 8],
    pub video: [Session<VideoSlot>; 8],
    /// Jacks or Better 8/5, Deuces Wild, Double Double Bonus ($1); Jacks or Better 9/6 ($5).
    pub poker_machines: [Session<VideoPoker>; 4],
}

impl Casino {
    pub fn new(seed: u64) -> Self {
        let classic = [themes::CLASSIC_MAIN, themes::CLASSIC_HIGH].concat_machines();
        let video = [themes::VIDEO_MAIN, themes::VIDEO_HIGH].concat_machines();
        let vp = [&videopoker::JACKS_8_5_DOLLAR, &videopoker::DEUCES_WILD_DOLLAR, &videopoker::DOUBLE_DOUBLE_DOLLAR, &videopoker::JACKS_9_6_FIVE];
        let stakes = [&holdem::LOW, &holdem::MIDDLE, &holdem::HIGH];
        Casino {
            floor: Floor::default(),
            blackjack: Session::new(blackjack::Blackjack::new(seed)),
            baccarat: Session::new(baccarat::Baccarat::new(seed ^ 0xBACC)),
            roulette: Session::new(roulette::Roulette::new(seed ^ 0x38)),
            craps: Session::new(craps::Craps::new(seed ^ 0xD1CE)),
            uth: Session::new(uth::Uth::new(seed ^ 0x07)),
            holdem: core::array::from_fn(|i| Session::new(holdem::Holdem::new(stakes[i], seed ^ (0x401D + i as u64)))),
            classic: core::array::from_fn(|i| Session::new(ClassicSlot::new(classic[i], seed ^ (0xC1A5 + i as u64)))),
            video: core::array::from_fn(|i| Session::new(VideoSlot::new(video[i], seed ^ (0x51D0 + i as u64)))),
            poker_machines: core::array::from_fn(|i| Session::new(VideoPoker::new(vp[i], seed ^ (0x85 + i as u64)))),
        }
    }
    /// Every session, in seat order.
    pub fn seats(&mut self) -> [&mut dyn Seat; SEATS] {
        let [c0, c1, c2, c3, c4, c5, c6, c7] = &mut self.classic;
        let [v0, v1, v2, v3, v4, v5, v6, v7] = &mut self.video;
        let [p0, p1, p2, p3] = &mut self.poker_machines;
        let [h0, h1, h2] = &mut self.holdem;
        [
            &mut self.blackjack, &mut self.baccarat, &mut self.roulette, &mut self.craps, &mut self.uth, h0, h1, h2,
            c0, c1, c2, c3, v0, v1, v2, v3, p0, p1, p2,
            c4, c5, c6, c7, v4, v5, v6, v7, p3,
        ]
    }
    /// One frame. `menu`: the seats the game menu lists (empty: no menu). True while any
    /// table needs ticking every frame.
    pub fn tick(&mut self, host: &mut dyn TableHost, tables: &[Table], pos: Point, menu: &[usize]) -> bool {
        let mut floor = core::mem::take(&mut self.floor);
        let awake = floor.tick_with_menu(host, tables, &mut self.seats(), pos, pos.finite(), menu);
        self.floor = floor;
        awake
    }
    pub fn shutdown(&mut self, host: &mut dyn TableHost) {
        let mut floor = core::mem::take(&mut self.floor);
        floor.shutdown(host, &mut self.seats());
        self.floor = floor;
    }
    /// Payouts the wallet refused, still to be made.
    pub fn owed(&mut self) -> u64 { self.seats().iter().map(|s| s.owed()).sum() }
}

/// Two lists of four machines as one of eight.
trait ConcatMachines<T: 'static> { fn concat_machines(self) -> [&'static T; 8]; }
impl<T: 'static> ConcatMachines<T> for [[&'static T; 4]; 2] {
    fn concat_machines(self) -> [&'static T; 8] { core::array::from_fn(|i| self[i / 4][i % 4]) }
}


pub mod bj100;

pub mod bj500;

pub mod bj1000;
pub mod salon_bac;
pub mod single;

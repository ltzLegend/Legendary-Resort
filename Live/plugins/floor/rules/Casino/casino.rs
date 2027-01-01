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
    fn seats(&mut self) -> [&mut dyn Seat; SEATS] {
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

// ---- The plugin ------------------------------------------------------------------------

#[cfg(not(test))]
mod plugin {
    use super::*;
    use crate::vh::{self, ViceHost};

    const NAME: &[u8] = b"LegendaryCasino";
    /// The floor from markers (source/Design/Casino-Floor-01/MARKERS.md), beside the plugin.
    const MARKS_FILE: &[u8] = b"LegendaryCasino.marks";
    const MAX_TABLES: usize = if SITES.len() > marks::MAX_SITES { SITES.len() } else { marks::MAX_SITES };

    struct Live { casino: Casino, host: ViceHost, tables: [Table; MAX_TABLES], n: usize, stage: props::Stage }

    // Lives here so the unload handler can settle a round in play and remove the props.
    static mut LIVE: Option<Live> = None;
    static mut MARKS: marks::Marks = marks::Marks::EMPTY;
    static mut FILE: [u8; 256 * 1024] = [0; 256 * 1024];

    /// The floor: from the marks file when there is one. Otherwise the Resort build uses
    /// its compiled floor plan, and the test build has no tables, only the Delete menu.
    fn place(live: &mut Live) {
        let m = unsafe { &mut *core::ptr::addr_of_mut!(MARKS) };
        let buf = unsafe { &mut *core::ptr::addr_of_mut!(FILE) };
        let mut line = LogLine::from(NAME);
        match vh::read_beside(MARKS_FILE, buf) {
            Some(n) if n == buf.len() => { line.text(b" marks: LegendaryCasino.marks is over 256 KB; not read"); }
            Some(n) => {
                m.parse(&buf[..n]);
                let (placed, skipped) = marks_tables(m, &mut live.tables);
                live.n = placed;
                line.text(b" marks: ").int(placed as i64).text(b" sites from LegendaryCasino.marks, ").int(m.np as i64).text(b" props");
                if skipped > 0 { line.text(b"; ").int(skipped as i64).text(b" sites or machines with no such game"); }
                if m.bad > 0 { line.text(b"; ").int(m.bad as i64).text(b" lines not read, first line ").int(m.first_bad as i64); }
                if m.dropped > 0 { line.text(b"; ").int(m.dropped as i64).text(b" past the limit"); }
            }
            None => { line.text(b" marks: no LegendaryCasino.marks beside the plugin"); }
        }
        vh::log(line.bytes());
        if live.n == 0 {
            #[cfg(not(table_here))]
            {
                let t = resort_tables();
                live.tables[..t.len()].copy_from_slice(&t);
                live.n = t.len();
            }
        }
        if m.np > 0 {
            if vh::props_available() {
                live.stage = props::Stage::new(m.props_centre());
            } else {
                vh::log(b"LegendaryCasino props: spawning isn't available in this game; the games run without stand-ins");
            }
        }
        // Test build (rustc --cfg table_here): Delete opens a menu of every game, playable
        // wherever the player is, and the marks file's test area is at its own place.
        #[cfg(table_here)]
        unsafe {
            let toast: &[u8] = if live.n > 0 {
                b"Casino TEST: Delete opens every game. The test area from LegendaryCasino.marks is in place\0"
            } else {
                b"Casino TEST: Delete opens every game. No LegendaryCasino.marks, so no test area\0"
            };
            vh::hudNotice(vh::VH_NOTICE_TOAST, toast.as_ptr().cast(), 6.0);
        }
    }

    pub fn entry() {
        if !vh::ready(NAME, &vh::FEATURES) { loop { vh::wait(60_000); } }
        let live = unsafe { &mut *core::ptr::addr_of_mut!(LIVE) };
        let mut l = Live { casino: Casino::new(vh::seed()), host: ViceHost::new(), tables: [resort_tables()[0]; MAX_TABLES], n: 0,
                           stage: props::Stage::new(None) };
        place(&mut l);
        let mut line = LogLine::from(NAME);
        line.text(if cfg!(table_here) { b" TEST build ready: " as &[u8] } else { b" ready: " });
        line.int(l.n as i64).text(b" sites");
        if l.n > 0 {
            let o = l.tables[0].anchor.offer;
            line.text(b", first at world ").centi(o.x).text(b", ").centi(o.y).text(b", ").centi(o.z);
        }
        line.text(b"; tables, hold'em, slots and video poker for wallet cash");
        if cfg!(table_here) { line.text(b"; Delete opens the game menu"); }
        vh::log(line.bytes());
        l.host.start_input();
        *live = Some(l);
        let mut world = vh::ViceWorld;
        let mut props_logged = false;
        loop {
            let Some(l) = live.as_mut() else { vh::wait(1000); continue };
            let pos = vh::player_position();
            let tables = &l.tables[..l.n];
            // The test build ticks every frame, so Delete answers wherever the player is.
            let menu: &[usize] = if cfg!(table_here) { &MENU_GAMES } else { &[] };
            let awake = !menu.is_empty() || tables.iter().any(|t| t.anchor.awake(pos));
            let busy = l.casino.floor.active().is_some();
            let m = unsafe { &*core::ptr::addr_of!(MARKS) };
            let spawning = l.stage.tick(&mut world, m.props(), pos, vh::game_timer(), busy);
            if !spawning && !props_logged && l.stage.spawned > 0 {
                props_logged = true;
                let mut line = LogLine::from(NAME);
                line.text(b" props: ").int(l.stage.spawned as i64).text(b" spawned, ").int(l.stage.refused as i64)
                    .text(b" refused, ").int(l.stage.swept_n as i64).text(b" left by an earlier run removed");
                vh::log(line.bytes());
            }
            if awake || busy || spawning || l.casino.owed() > 0 {
                l.casino.tick(&mut l.host, tables, pos, menu);
                vh::wait(0);
            } else {
                vh::wait(500);
            }
        }
    }

    /// Before a plugin reload: settle a round in play and take the prompt down. ViceHook
    /// may refuse money calls off the script fiber: anything still owed is logged.
    pub extern "C" fn unload() {
        let live = unsafe { &mut *core::ptr::addr_of_mut!(LIVE) };
        if let Some(l) = live.as_mut() {
            l.casino.shutdown(&mut l.host);
            l.host.stop();
            // The game may refuse these here; the next run sweeps any it left.
            l.stage.clear(&mut vh::ViceWorld);
            let owed = l.casino.owed();
            if owed > 0 {
                let mut line = LogLine::from(NAME);
                line.text(b" unloaded with a payout not made: ").dollars(owed as i64);
                vh::log(line.bytes());
            }
        }
        *live = None;
    }

    vicehook_plugin!(entry, unload);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn every_site_has_its_games_and_every_game_a_place() {
        let t = resort_tables();
        assert!(t.iter().all(|t| !t.seats.is_empty()));
        let holdem: Vec<&[usize]> = SITES.iter().zip(t.iter()).filter(|(s, _)| s.kind == Kind::Holdem).map(|(_, t)| &t.seats[..]).collect();
        assert_eq!(holdem, [&[5][..], &[6], &[7]]);
        let mut placed = [false; SEATS];
        for (i, (s, t)) in SITES.iter().zip(t.iter()).enumerate() {
            for &seat in t.seats.iter() { placed[seat] = true; }
            if s.kind != Kind::Slots { continue; }
            // Eight different machines, from the bank's own room.
            let mut seen = t.seats.to_vec();
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), BANK_SIZE);
            let room: &[usize] = if i < MAIN_SLOT_BANKS { &MAIN_MACHINES } else { &HIGH_MACHINES };
            assert!(t.seats.iter().all(|x| room.contains(x)), "bank {i}");
        }
        assert!(placed.iter().all(|&p| p), "every game is somewhere on the floor");
        // Seat order matches the sessions.
        let mut c = Casino::new(1);
        let names: Vec<String> = c.seats().iter().map(|s| text_of(s.name())).collect();
        assert_eq!(names[..8], ["Blackjack", "Baccarat", "Roulette", "Craps", "Ultimate Texas Hold'em", "Hold'em $2/$5", "Hold'em $5/$10", "Hold'em $25/$50"]);
        assert_eq!(names[8], "Lucky Sevens");
        assert_eq!(names[16], "Jacks or Better 8/5");
        assert_eq!(names[19], "Lucky Sevens High Limit");
        assert_eq!(names[27], "Jacks or Better 9/6");
        let mut menu = MENU_GAMES.to_vec();
        menu.sort();
        assert_eq!(menu, (0..SEATS).collect::<Vec<_>>());
    }

    fn text_of(b: &[u8]) -> String { String::from_utf8_lossy(b).into() }

    /// The compiled floor plan, written out as marks_export.py writes a resort-frame scene.
    fn floor_as_marks() -> String {
        let mut text = String::from("version 1\n");
        let mut holdem = 0;
        for (i, s) in SITES.iter().enumerate() {
            let at = site_to_world(s.x, s.d, FLOOR_Z - 2.);
            let (kind, game) = match s.kind {
                Kind::Holdem => { holdem += 1; ("holdem", ["holdem_low", "holdem_mid", "holdem_high"][holdem - 1]) }
                Kind::Slots => ("slots", "-"),
                k => (std::str::from_utf8(kind_id(k)).unwrap(), "-"),
            };
            let limit = match s.kind { Kind::Slots if i < MAIN_SLOT_BANKS => "main", Kind::Slots => "high", _ => "-" };
            // Guests toward +d: heading 160 in the world (the resort frame turns 20 degrees).
            text += &format!("site {kind} {game} {limit} {} {} {} 160\n", at.x, at.y, at.z);
            if s.kind == Kind::Slots {
                for &seat in &BANKS[i] {
                    let (id, lim) = match MAIN_MACHINES.iter().position(|&m| m == seat) {
                        Some(k) => (MACHINE_IDS[k], "main"),
                        None => match HIGH_MACHINES.iter().position(|&m| m == seat).unwrap() { 8 => (HIGH_POKER_ID, "high"), k => (MACHINE_IDS[k], "high") },
                    };
                    text += &format!("machine {} {lim} {} {} {} 0\n", std::str::from_utf8(id).unwrap(), at.x, at.y, at.z);
                }
            }
        }
        text
    }

    #[test]
    fn the_compiled_floor_read_back_from_markers_is_the_same_floor() {
        let mut m = marks::Marks::EMPTY;
        m.parse(floor_as_marks().as_bytes());
        assert_eq!((m.n, m.bad, m.dropped), (SITES.len(), 0, 0));
        let mut t = [Table { anchor: Anchor::at(point(0., 0., 0.)).unwrap(), seats: SeatList::NONE }; marks::MAX_SITES];
        assert_eq!(marks_tables(&m, &mut t), (SITES.len(), 0));
        for (i, (got, want)) in t.iter().zip(resort_tables().iter()).enumerate() {
            assert_eq!(got.seats, want.seats, "site {i}");
            assert_eq!(got.anchor.radius, want.anchor.radius, "site {i}");
            assert!(got.anchor.offer.plan_d2(want.anchor.offer) < 1e-5 && (got.anchor.offer.z - want.anchor.offer.z).abs() < 1e-4,
                    "site {i}: {:?} {:?}", got.anchor.offer, want.anchor.offer);
        }
    }

    #[test]
    fn every_game_id_reaches_its_session_and_no_other() {
        let mut reached = [false; SEATS];
        for (id, seat) in TABLE_IDS { reached[seat] = true; assert!(id.len() <= marks::ID_LEN); }
        for id in MACHINE_IDS.iter().chain([&HIGH_POKER_ID]) {
            for lim in [marks::Limit::Main, marks::Limit::High] {
                if let Some(seat) = machine_seat(id, lim) { reached[seat] = true; }
            }
        }
        assert!(reached.iter().all(|&r| r), "{reached:?}");
        let mut c = Casino::new(1);
        let names: Vec<String> = c.seats().iter().map(|s| text_of(s.name())).collect();
        assert_eq!(names[machine_seat(b"neon_tides", marks::Limit::High).unwrap()], "Neon Tides High Limit");
        assert_eq!(names[machine_seat(b"deuces_wild", marks::Limit::Main).unwrap()], "Deuces Wild");
        assert_eq!(names[table_seat(Kind::Holdem, b"holdem_high").unwrap()], "Hold'em $25/$50");
        assert_eq!(table_seat(Kind::Blackjack, b""), Some(SEAT_BLACKJACK));
        assert_eq!(table_seat(Kind::Blackjack, b"blackjack"), Some(SEAT_BLACKJACK));
        assert_eq!(table_seat(Kind::Blackjack, b"craps"), None, "a table plays its own kind");
        assert_eq!(table_seat(Kind::Holdem, b"blackjack"), None);
        assert_eq!(table_seat(Kind::Holdem, b""), None);
        assert_eq!(machine_seat(b"jacks_9_6", marks::Limit::Main), None);
        assert_eq!(machine_seat(b"jacks_8_5", marks::Limit::High), None);
        assert_eq!(machine_seat(b"blackjack", marks::Limit::Main), None);
    }

    /// An exported marks file (LR_MARKS=<file>), read as the plugin reads it: every line
    /// read, every site placed. For the showcase, every game is somewhere.
    ///   LR_MARKS=<LegendaryCasino.marks> casino-tests --ignored a_marks_file_from_the_exporter
    #[test]
    #[ignore]
    fn a_marks_file_from_the_exporter_reads_cleanly() {
        let path = std::env::var("LR_MARKS").expect("set LR_MARKS to a marks file");
        let text = std::fs::read(&path).unwrap();
        let mut m = marks::Marks::EMPTY;
        m.parse(&text);
        assert_eq!((m.bad, m.dropped), (0, 0), "first bad line {}", m.first_bad);
        let mut t = [Table { anchor: Anchor::at(point(0., 0., 0.)).unwrap(), seats: SeatList::NONE }; marks::MAX_SITES];
        assert_eq!(marks_tables(&m, &mut t), (m.n, 0));
        let mut games: Vec<usize> = t[..m.n].iter().flat_map(|t| t.seats.iter().copied()).collect();
        games.sort();
        games.dedup();
        println!("{}: {} sites, {} games, {} props", path, m.n, games.len(), m.np);
        if std::env::var("LR_MARKS_ALL").is_ok() { assert_eq!(games, (0..SEATS).collect::<Vec<_>>()); }
    }

    #[test]
    fn a_marks_file_with_unknown_games_places_the_rest() {
        let mut m = marks::Marks::EMPTY;
        m.parse(b"version 1
site holdem holdem_huge - 0 0 0 0
site slots - main 10 0 0 0
machine lucky_sevens main 10 0 0 0
machine jacks_9_6 main 10 0 0 0
site slots - main 20 0 0 0
machine jacks_9_6 main 20 0 0 0
site craps - - 30 0 0 0
");
        let mut t = [Table { anchor: Anchor::at(point(0., 0., 0.)).unwrap(), seats: SeatList::NONE }; 8];
        // The hold'em stake, the 9/6 machine twice, and the bank left with no machine.
        assert_eq!(marks_tables(&m, &mut t), (2, 4));
        assert_eq!((&t[0].seats[..], &t[1].seats[..]), (&[MAIN_MACHINES[0]][..], &[SEAT_CRAPS][..]));
    }

    #[test]
    fn a_walk_across_the_floor_plays_every_game() {
        let tables = resort_tables();
        let mut c = Casino::new(4);
        let mut h = SimHost::new(10_000);
        let away = point(0., 0., 0.);
        let mut after = [0; 5];
        let go = |c: &mut Casino, h: &mut SimHost, pos: Point, navs: &[Nav]| {
            h.now += 16;
            h.navs.extend(navs.iter().copied());
            c.tick(h, &tables, pos, &[])
        };
        // Blackjack (site 20), baccarat (site 12), roulette (site 18), craps (site 15),
        // Ultimate Texas Hold'em (site 27): sit, put chips on the first spot, start, take
        // the second choice if asked (stand; bet 3x), see the result and walk off.
        // Craps's first open spot on the come-out is the pass line.
        let games = [(20, 1, 2), (12, 1, 4), (18, 2, 52), (15, 2, 19), (27, 1, 3)];
        for (n, (site, chips, start_row)) in games.into_iter().enumerate() {
            let at = tables[site].anchor.offer;
            let before = h.chips;
            go(&mut c, &mut h, at, &[]);
            h.press_offer = true;
            go(&mut c, &mut h, at, &[]);
            assert_eq!(c.floor.active(), Some(site));
            for _ in 0..chips { go(&mut c, &mut h, at, &[Nav::Select]); }
            for _ in 0..start_row { go(&mut c, &mut h, at, &[Nav::Down]); }
            go(&mut c, &mut h, at, &[Nav::Select]);
            assert!(h.chips < before || !h.notices.is_empty(), "site {site}: rows {:?}", h.rows());
            go(&mut c, &mut h, at, &[Nav::Down, Nav::Select]); // stand, for blackjack
            h.now += 10_000;
            go(&mut c, &mut h, at, &[]);
            assert_eq!(h.notices.len(), n + 1, "site {site}");
            go(&mut c, &mut h, away, &[]);
            go(&mut c, &mut h, away, &[]);
            assert_eq!(c.floor.active(), None);
            after[n] = h.chips;
        }
        assert_eq!(c.owed(), 0);
        let net = c.blackjack.game.net() + c.baccarat.game.net() + c.roulette.game.net();
        assert_eq!(after[2], 10_000 + net);
        // Craps bets still riding were settled when the player walked away; one round
        // played, so the craps net covers them too.
        assert_eq!(c.craps.game.held(), 0);
        assert_eq!(after[3], after[2] + c.craps.game.net());
        assert_eq!(c.uth.game.street, uth::Street::Done);
        assert_eq!(h.chips, after[3] + c.uth.game.net());
    }

    #[test]
    fn the_test_menu_lists_every_game_and_seats_the_player_anywhere() {
        let tables = resort_tables();
        let mut c = Casino::new(5);
        let mut h = SimHost::new(10_000);
        let away = point(0., 0., 0.);
        h.press_menu = true;
        c.tick(&mut h, &tables, away, &MENU_GAMES);
        assert_eq!(h.rows()[..3], [">Blackjack", " Baccarat", " Roulette"]);
        let names: Vec<String> = { let s = c.seats(); MENU_GAMES.iter().map(|&i| text_of(s[i].name())).collect() };
        for (row, name) in names.iter().enumerate() {
            for _ in 0..row { h.navs.push_back(Nav::Down); }
            h.navs.push_back(Nav::Select);
            h.now += 16;
            c.tick(&mut h, &tables, away, &MENU_GAMES);
            h.now += 16;
            c.tick(&mut h, &tables, away, &MENU_GAMES);
            assert!(text(&h.panel.unwrap().title).starts_with(name.as_str()), "{name}");
            h.navs.push_back(Nav::Back);
            h.now += 16;
            c.tick(&mut h, &tables, away, &MENU_GAMES);
            assert_eq!(c.floor.menu(), Menu::Open { cursor: row, at: None });
            // Back to the top for the next game.
            for _ in 0..row { h.navs.push_back(Nav::Up); }
        }
        h.press_menu = true;
        c.tick(&mut h, &tables, away, &MENU_GAMES);
        assert_eq!(c.floor.menu(), Menu::Closed);
        assert_eq!(h.chips, 10_000);
    }

    #[test]
    fn a_slot_bank_on_the_floor_plays_a_machine() {
        let tables = resort_tables();
        let mut c = Casino::new(6);
        let mut h = SimHost::new(10_000);
        let at = tables[0].anchor.offer;
        let go = |c: &mut Casino, h: &mut SimHost, navs: &[Nav]| { h.now += 16; h.navs.extend(navs.iter().copied()); c.tick(h, &tables, at, &[]); };
        go(&mut c, &mut h, &[]);
        h.press_offer = true;
        go(&mut c, &mut h, &[]);
        assert_eq!(c.floor.menu(), Menu::Open { cursor: 0, at: Some(0) });
        go(&mut c, &mut h, &[]);
        assert_eq!(h.rows().len(), BANK_SIZE + 1);
        assert_eq!(h.rows()[0], ">Lucky Sevens");
        go(&mut c, &mut h, &[Nav::Select]);
        assert_eq!(c.floor.menu(), Menu::Playing { seat: BANKS[0][0], at: Some(0) });
        // Bet one chip, spin, and let the reels stop.
        go(&mut c, &mut h, &[Nav::Select]);
        go(&mut c, &mut h, &[Nav::Down, Nav::Down, Nav::Select]);
        assert_eq!(h.chips, 10_000 - 5);
        h.now += 5_000;
        go(&mut c, &mut h, &[]);
        assert_eq!(h.chips, 10_000 - 5 + c.classic[0].game.returned() as i64);
        assert_eq!(c.owed(), 0);
    }
}

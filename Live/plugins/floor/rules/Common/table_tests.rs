//! The shared table session, driven through a simulated host with a toy coin game, so
//! these tests hold for every game built on it.
use super::*;
use crate::sites::*;
use crate::testkit::*;

const fn coin(id: u8, label: &'static [u8]) -> Spot { Spot::new(id, label, Odds::EVEN, 10, 10, 200) }
const SPOTS: [Spot; 12] = [
    coin(0, b"Heads"), coin(1, b"Tails"), coin(2, b"Spare 2"), coin(3, b"Spare 3"), coin(4, b"Spare 4"),
    coin(5, b"Spare 5"), coin(6, b"Spare 6"), coin(7, b"Spare 7"), coin(8, b"Spare 8"), coin(9, b"Spare 9"),
    coin(10, b"Spare 10"), coin(11, b"Spare 11"),
];
const CHIPS: [u32; 2] = [10, 50];

/// Heads or tails. `interactive`: the round waits for Flip (and allows Raise, which takes
/// the stake again). `reveal`: ms before the result shows.
struct Coin { heads: bool, interactive: bool, reveal: u64, slip: BetSlip, staked: u32, back: u32, playing: bool }

impl Coin {
    fn new(interactive: bool, reveal: u64) -> Self {
        Coin { heads: true, interactive, reveal, slip: BetSlip::default(), staked: 0, back: 0, playing: false }
    }
    fn settle(&mut self) -> u32 {
        self.playing = false;
        let win = if self.heads { 0 } else { 1 };
        self.back = self.slip.iter().map(|(id, a)| if id == win { a * 2 } else { 0 }).sum();
        self.back
    }
}

impl TableGame for Coin {
    fn name(&self) -> &'static [u8] { b"Coin" }
    fn start_label(&self) -> &'static [u8] { b"Flip" }
    fn spots(&self) -> &'static [Spot] { &SPOTS }
    fn limits(&self) -> Limits { Limits { min: 10, max: 300 } }
    fn chips(&self) -> &'static [u32] { &CHIPS }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.slip = *slip;
        self.staked = slip.total();
        self.back = 0;
        if self.interactive { self.playing = true; Step::Continue } else { Step::Settled(self.settle()) }
    }
    fn actions(&self, _: &mut dyn Bank, out: &mut Actions) {
        out.push(0).text(b"Flip now");
        out.push(1).text(b"Raise");
    }
    fn act(&mut self, bank: &mut dyn Bank, id: u8) -> Result<Step, Refusal> {
        match id {
            0 => Ok(Step::Settled(self.settle())),
            1 => {
                let t = self.slip.total();
                if !bank.take(t) { return Err(Refusal::Funds); }
                self.staked += t;
                for (i, a) in self.slip.clone().iter() { let _ = self.slip.add(&SPOTS[i as usize], a, Limits { min: 0, max: u32::MAX }); }
                Ok(Step::Continue)
            }
            _ => Err(Refusal::Unavailable),
        }
    }
    fn finish_now(&mut self) -> Option<u32> { if self.playing { Some(self.settle()) } else { None } }
    fn reveal_ms(&self) -> u64 { self.reveal }
    fn describe(&self, hidden: bool, out: &mut Lines) {
        out.next().text(if hidden { b"Flipping" } else if self.heads { b"Heads" } else { b"Tails" });
    }
    fn result(&self, out: &mut LogLine) { out.text(if self.heads { b"Heads" } else { b"Tails" }); }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.back }
}

/// Move the cursor to the row starting with `label`.
fn goto(s: &mut Session<Coin>, h: &mut SimHost, label: &str) {
    for _ in 0..40 {
        frame(s, h, true, &[]);
        if h.rows().iter().any(|r| r.starts_with('>') && r[1..].starts_with(label)) { return; }
        frame(s, h, true, &[Nav::Down]);
    }
    panic!("no row {label}: {:?}", h.rows());
}

fn press(s: &mut Session<Coin>, h: &mut SimHost, navs: &[Nav]) { frame(s, h, true, navs); }

#[test]
fn the_seat_is_offered_and_taken_without_placing_a_bet() {
    let mut s = Session::new(Coin::new(false, 0));
    let mut h = SimHost::new(1000);
    assert!(!frame(&mut s, &mut h, false, &[Nav::Select]));
    assert_eq!((s.state, h.offer_calls, h.draws), (State::Idle, 0, 0));
    sit(&mut s, &mut h);
    assert_eq!(h.offer, None); // taken down once seated
    assert!(h.locks > 0);
    assert_eq!(h.rows()[0], ">Heads  (pays 1:1)");
    assert_eq!(h.footer(), "Cash $1,000   Bet $0");
    frame(&mut s, &mut h, true, &[Nav::Back]);
    assert_eq!(s.state, State::Offered);
    assert_eq!(h.offer.as_deref(), Some("Play Coin"));
    frame(&mut s, &mut h, false, &[]);
    assert_eq!((s.state, h.offer.as_deref()), (State::Idle, None));
}

#[test]
fn a_round_takes_the_stake_once_and_pays_the_result() {
    let mut s = Session::new(Coin::new(false, 0));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    press(&mut s, &mut h, &[Nav::Select, Nav::Right]); // $20 on heads
    goto(&mut s, &mut h, "Chip");
    press(&mut s, &mut h, &[Nav::Right]);
    assert_eq!(s.chip(), 50);
    goto(&mut s, &mut h, "Tails");
    press(&mut s, &mut h, &[Nav::Select, Nav::Select, Nav::Left]); // $50 on tails
    assert_eq!((s.slip.amount(0), s.slip.amount(1)), (20, 50));
    goto(&mut s, &mut h, "Flip");
    assert!(h.rows().iter().any(|r| r == ">Flip $70"));
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!(h.chips, 1000 - 70 + 40);
    assert_eq!(h.notices, ["Heads  -$30"]);
    assert!(matches!(s.state, State::Result { .. }));
    assert_eq!(h.message(), "Select: bet again   Back: leave");
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!(s.state, State::Betting);
    assert!(s.slip.is_empty());
    goto(&mut s, &mut h, "Repeat last bet $70");
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!(s.slip.total(), 70);
    goto(&mut s, &mut h, "Clear bets");
    press(&mut s, &mut h, &[Nav::Select]);
    assert!(s.slip.is_empty());
}

#[test]
fn the_result_times_out_into_the_next_bet() {
    let mut s = Session::new(Coin::new(false, 0));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    press(&mut s, &mut h, &[Nav::Select]);
    goto(&mut s, &mut h, "Flip");
    h.now = u32::MAX - 100; // the game timer wraps during the result
    press(&mut s, &mut h, &[Nav::Select]);
    assert!(matches!(s.state, State::Result { .. }));
    h.now = h.now.wrapping_add(RESULT_MS as u32 - 100);
    frame(&mut s, &mut h, true, &[]);
    assert!(matches!(s.state, State::Result { .. }));
    h.now = h.now.wrapping_add(200);
    frame(&mut s, &mut h, true, &[]);
    assert_eq!(s.state, State::Betting);
}

#[test]
fn bad_slips_and_short_wallets_move_no_money() {
    let mut s = Session::new(Coin::new(false, 0));
    let mut h = SimHost::new(15);
    sit(&mut s, &mut h);
    goto(&mut s, &mut h, "Flip");
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!(h.message(), "Place a bet first");
    goto(&mut s, &mut h, "Heads");
    press(&mut s, &mut h, &[Nav::Select, Nav::Select]);
    goto(&mut s, &mut h, "Flip");
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!(h.message(), "Not enough cash for that bet");
    assert_eq!((h.chips, s.state), (15, State::Betting));
    h.chips = 1000;
    h.refuse_take = true;
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!((h.chips, s.state), (1000, State::Betting));
    // The message fades.
    h.now += 4000;
    frame(&mut s, &mut h, true, &[]);
    assert_eq!(h.message(), "");
    // A table maximum.
    h.refuse_take = false;
    goto(&mut s, &mut h, "Chip");
    press(&mut s, &mut h, &[Nav::Right]);
    goto(&mut s, &mut h, "Tails");
    for _ in 0..6 { press(&mut s, &mut h, &[Nav::Right]); }
    assert_eq!(s.slip.total(), 20 + 200);
    assert_eq!(h.message(), "That's the most this bet takes");
}

#[test]
fn a_reveal_holds_the_payout_and_the_saves() {
    let mut s = Session::new(Coin::new(false, 2000));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    press(&mut s, &mut h, &[Nav::Select]);
    goto(&mut s, &mut h, "Flip");
    press(&mut s, &mut h, &[Nav::Select, Nav::Select, Nav::Down]); // ignored while revealing
    assert!(matches!(s.state, State::Revealing { .. }));
    assert_eq!(h.chips, 990);
    assert_eq!(h.lines(), ["Flipping"]);
    assert_eq!(h.message(), "No more bets");
    let holds = h.holds;
    frame(&mut s, &mut h, true, &[]);
    assert_eq!(h.holds, holds + 1);
    h.now += 2000;
    frame(&mut s, &mut h, true, &[]);
    assert_eq!(h.chips, 1010);
    assert_eq!(h.notices, ["Heads  +$10"]);
    assert_eq!(h.lines(), ["Heads"]);
    let holds = h.holds;
    frame(&mut s, &mut h, true, &[]);
    assert_eq!(h.holds, holds);
}

#[test]
fn walking_away_during_a_reveal_pays_at_once() {
    let mut s = Session::new(Coin::new(false, 5000));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    press(&mut s, &mut h, &[Nav::Select]);
    goto(&mut s, &mut h, "Flip");
    press(&mut s, &mut h, &[Nav::Select]);
    frame(&mut s, &mut h, false, &[]);
    assert_eq!((s.state, h.chips), (State::Idle, 1010));
    assert_eq!(h.logs, ["LegendaryCoin player left during a round; settled $10"]);
}

#[test]
fn choices_during_a_round_and_leaving_mid_round() {
    let mut s = Session::new(Coin::new(true, 0));
    let mut h = SimHost::new(30);
    sit(&mut s, &mut h);
    press(&mut s, &mut h, &[Nav::Select, Nav::Select]); // $20
    goto(&mut s, &mut h, "Flip");
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!(s.state, State::Playing);
    assert_eq!(h.rows(), [">Flip now", " Raise"]);
    press(&mut s, &mut h, &[Nav::Down, Nav::Select]);
    assert_eq!(h.message(), "Not enough cash for that");
    assert_eq!((h.chips, s.state), (10, State::Playing));
    assert!(h.holds > 0);
    h.chips = 100;
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!((h.chips, s.game.staked), (80, 40));
    frame(&mut s, &mut h, false, &[]);
    assert_eq!((s.state, h.chips), (State::Idle, 160));
    assert_eq!(h.logs, ["LegendaryCoin player left during a round; settled $40"]);
}

#[test]
fn a_refused_payout_is_retried_and_saves_wait_for_it() {
    let mut s = Session::new(Coin::new(false, 0));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    press(&mut s, &mut h, &[Nav::Select]);
    goto(&mut s, &mut h, "Flip");
    h.refuse_pay = 3;
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!((h.chips, s.owed()), (990, 20));
    frame(&mut s, &mut h, false, &[]);
    let holds = h.holds;
    assert!(frame(&mut s, &mut h, false, &[]), "keeps ticking while money is owed");
    assert_eq!((h.holds, s.owed()), (holds + 1, 20));
    frame(&mut s, &mut h, false, &[]);
    assert_eq!((h.chips, s.owed()), (1010, 0));
    assert_eq!(h.logs, ["LegendaryCoin payout refused, retrying: $20", "LegendaryCoin payout completed"]);
    assert!(!frame(&mut s, &mut h, false, &[]));
}

#[test]
fn a_long_menu_scrolls_around_the_cursor() {
    let mut s = Session::new(Coin::new(false, 0));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    assert_eq!((h.rows().len(), h.panel.unwrap().more_above, h.panel.unwrap().more_below), (VISIBLE_ROWS, false, true));
    press(&mut s, &mut h, &[Nav::Up]); // wraps to the last row
    let p = h.panel.unwrap();
    assert_eq!((p.more_above, p.more_below), (true, false));
    assert_eq!(h.rows().last().unwrap(), ">Leave table");
    press(&mut s, &mut h, &[Nav::Select]);
    assert_eq!(s.state, State::Offered);
}

#[test]
fn the_floor_routes_the_player_to_the_nearest_table() {
    let a = Anchor::at(point(0., 0., 0.)).unwrap();
    let b = Anchor::at(point(3.0, 0., 0.)).unwrap();
    let far = Anchor::at(point(100., 0., 0.)).unwrap();
    let tables = [Table { anchor: a, seats: SeatList::of(&[0]) }, Table { anchor: b, seats: SeatList::of(&[1]) }, Table { anchor: far, seats: SeatList::NONE }];
    let mut x = Session::new(Coin::new(true, 0));
    let mut y = Session::new(Coin::new(false, 0));
    let mut floor = Floor::default();
    let mut h = SimHost::new(1000);
    let tick = |floor: &mut Floor, h: &mut SimHost, x: &mut Session<Coin>, y: &mut Session<Coin>, pos: Point, navs: &[Nav]| {
        h.now += 16;
        h.navs.extend(navs.iter().copied());
        let mut seats: [&mut dyn Seat; 2] = [x, y];
        floor.tick(h, &tables, &mut seats, pos, true)
    };
    assert!(!tick(&mut floor, &mut h, &mut x, &mut y, point(50., 0., 0.), &[]));
    assert_eq!(floor.active(), None);
    // Between the two, nearer b.
    tick(&mut floor, &mut h, &mut x, &mut y, point(1.7, 0., 0.), &[]);
    assert_eq!((floor.active(), y.state), (Some(1), State::Offered));
    // Nearer a now, but b keeps the player while its seat is busy.
    tick(&mut floor, &mut h, &mut x, &mut y, point(1.4, 0., 0.), &[]);
    assert_eq!((floor.active(), x.state), (Some(1), State::Idle));
    // Leave b's area: b goes idle, then a takes over.
    tick(&mut floor, &mut h, &mut x, &mut y, point(-1.0, 0., 0.), &[]);
    assert_eq!(y.state, State::Idle);
    tick(&mut floor, &mut h, &mut x, &mut y, point(-1.0, 0., 0.), &[]);
    assert_eq!((floor.active(), x.state), (Some(0), State::Offered));
    // Sit at a and start a round; a refused payout follows the player away.
    h.press_offer = true;
    tick(&mut floor, &mut h, &mut x, &mut y, point(-1.0, 0., 0.), &[]);
    tick(&mut floor, &mut h, &mut x, &mut y, point(-1.0, 0., 0.), &[Nav::Select]);
    for _ in 0..13 { tick(&mut floor, &mut h, &mut x, &mut y, point(-1.0, 0., 0.), &[Nav::Down]); }
    tick(&mut floor, &mut h, &mut x, &mut y, point(-1.0, 0., 0.), &[Nav::Select]);
    assert_eq!(x.state, State::Playing);
    h.refuse_pay = 1;
    assert!(tick(&mut floor, &mut h, &mut x, &mut y, point(50., 0., 0.), &[]));
    assert_eq!((x.state, x.owed(), floor.active()), (State::Idle, 20, Some(0)));
    tick(&mut floor, &mut h, &mut x, &mut y, point(50., 0., 0.), &[]);
    assert_eq!((x.owed(), h.chips), (0, 1010));
    assert!(!tick(&mut floor, &mut h, &mut x, &mut y, point(50., 0., 0.), &[]));
    assert_eq!(floor.active(), None);
    // Dead or in a car: nothing is offered.
    h.offer = None;
    h.now += 16;
    let mut seats: [&mut dyn Seat; 2] = [&mut x, &mut y];
    floor.tick(&mut h, &tables, &mut seats, point(0., 0., 0.), false);
    assert_eq!((floor.active(), h.offer.as_deref()), (None, None));
}

#[test]
fn shutdown_settles_and_takes_the_offer_down() {
    let mut s = Session::new(Coin::new(true, 0));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    press(&mut s, &mut h, &[Nav::Select]);
    goto(&mut s, &mut h, "Flip");
    press(&mut s, &mut h, &[Nav::Select]);
    s.shutdown(&mut h);
    assert_eq!((s.state, h.chips), (State::Idle, 1010));
    let mut t = Session::new(Coin::new(false, 0));
    frame(&mut t, &mut h, true, &[]);
    assert!(h.offer.is_some());
    t.shutdown(&mut h);
    assert_eq!(h.offer, None);
}

/// Two coin seats, a table for seat 0 at the origin, and a game menu listing both.
struct MenuRig { x: Session<Coin>, y: Session<Coin>, floor: Floor, tables: [Table; 1] }

impl MenuRig {
    fn new(interactive: bool) -> Self {
        MenuRig { x: Session::new(Coin::new(interactive, 0)), y: Session::new(Coin::new(false, 0)), floor: Floor::default(),
                  tables: [Table { anchor: Anchor::at(point(0., 0., 0.)).unwrap(), seats: SeatList::of(&[0]) }] }
    }
    fn tick(&mut self, h: &mut SimHost, pos: Point, able: bool, menu: bool, navs: &[Nav], games: &[usize]) -> bool {
        h.now += 16;
        h.press_menu = menu;
        h.navs.extend(navs.iter().copied());
        let mut seats: [&mut dyn Seat; 2] = [&mut self.x, &mut self.y];
        self.floor.tick_with_menu(h, &self.tables, &mut seats, pos, able, games)
    }
}

const FAR: Point = point(500., 0., 0.);

#[test]
fn delete_opens_a_menu_of_games_playable_anywhere() {
    let mut r = MenuRig::new(false);
    let mut h = SimHost::new(1000);
    // Without a menu, Delete does nothing.
    assert!(!r.tick(&mut h, FAR, true, true, &[], &[]));
    assert_eq!((r.floor.menu(), h.draws), (Menu::Closed, 0));
    // With one, it opens the list wherever the player is, and keeps the game's keys.
    let locks = h.locks;
    assert!(r.tick(&mut h, FAR, true, true, &[], &[0, 1]));
    assert_eq!(r.floor.menu(), Menu::Open { cursor: 0, at: None });
    assert_eq!(h.rows(), [">Coin", " Coin", " Close"]);
    assert_eq!(h.message(), "Delete closes this menu");
    assert!(h.locks > locks);
    // Choose the second game: seated at once, no prompt, and the Select places no chip.
    r.tick(&mut h, FAR, true, false, &[Nav::Down, Nav::Select, Nav::Select], &[0, 1]);
    assert_eq!((r.floor.menu(), r.y.state, h.offer_calls), (Menu::Playing { seat: 1, at: None }, State::Betting, 0));
    assert!(r.y.slip.is_empty());
    r.tick(&mut h, FAR, true, false, &[], &[0, 1]);
    assert_eq!(h.rows()[0], ">Heads  (pays 1:1)");
    // Play a round far from any table.
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]);
    for _ in 0..13 { r.tick(&mut h, FAR, true, false, &[Nav::Down], &[0, 1]); }
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]);
    assert_eq!((h.chips, h.notices.len()), (1010, 1));
    // Back leaves the game for the list, with the cursor on it.
    r.tick(&mut h, FAR, true, false, &[Nav::Back], &[0, 1]);
    assert_eq!((r.y.state, r.floor.menu()), (State::Idle, Menu::Open { cursor: 1, at: None }));
    assert_eq!(h.offer_calls, 0);
    // Close, from the list.
    r.tick(&mut h, FAR, true, false, &[Nav::Down, Nav::Select], &[0, 1]);
    assert_eq!(r.floor.menu(), Menu::Closed);
    assert!(!r.tick(&mut h, FAR, true, false, &[], &[0, 1]));
}

#[test]
fn delete_waits_for_a_round_to_end_and_never_interrupts_a_table() {
    let mut r = MenuRig::new(true);
    let mut h = SimHost::new(1000);
    r.tick(&mut h, FAR, true, true, &[], &[0, 1]);
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]); // seat 0, interactive coin
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]); // $10 on heads
    for _ in 0..13 { r.tick(&mut h, FAR, true, false, &[Nav::Down], &[0, 1]); }
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]);
    assert_eq!(r.x.state, State::Playing);
    // Delete during a round: ignored.
    r.tick(&mut h, FAR, true, true, &[], &[0, 1]);
    assert_eq!((r.x.state, r.floor.menu()), (State::Playing, Menu::Playing { seat: 0, at: None }));
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]); // flip now
    assert!(matches!(r.x.state, State::Result { .. }));
    // Delete between rounds: get up and close everything.
    r.tick(&mut h, FAR, true, true, &[], &[0, 1]);
    assert_eq!((r.x.state, r.floor.menu(), h.chips), (State::Idle, Menu::Closed, 1010));
    // Seated at the real table: Delete is ignored.
    let at = point(0., 0., 0.);
    r.tick(&mut h, at, true, false, &[], &[0, 1]);
    h.press_offer = true;
    r.tick(&mut h, at, true, false, &[], &[0, 1]);
    assert_eq!(r.x.state, State::Betting);
    r.tick(&mut h, at, true, true, &[], &[0, 1]);
    assert_eq!((r.floor.menu(), r.x.state), (Menu::Closed, State::Betting));
    // Offered but not seated: the menu takes over and the table's prompt goes.
    r.tick(&mut h, at, true, false, &[Nav::Back], &[0, 1]);
    assert_eq!(h.offer.as_deref(), Some("Play Coin"));
    r.tick(&mut h, at, true, true, &[], &[0, 1]);
    assert_eq!((r.floor.menu(), r.x.state, h.offer.as_deref()), (Menu::Open { cursor: 0, at: None }, State::Idle, None));
}

#[test]
fn losing_the_player_closes_the_menu_and_settles() {
    let mut r = MenuRig::new(true);
    let mut h = SimHost::new(1000);
    r.tick(&mut h, FAR, false, true, &[], &[0, 1]);
    assert_eq!(r.floor.menu(), Menu::Closed); // no menu for a dead player
    r.tick(&mut h, FAR, true, true, &[], &[0, 1]);
    r.tick(&mut h, FAR, false, false, &[], &[0, 1]);
    assert_eq!(r.floor.menu(), Menu::Closed);
    r.tick(&mut h, FAR, true, true, &[], &[0, 1]);
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]);
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]);
    for _ in 0..13 { r.tick(&mut h, FAR, true, false, &[Nav::Down], &[0, 1]); }
    r.tick(&mut h, FAR, true, false, &[Nav::Select], &[0, 1]);
    assert_eq!((r.x.state, h.chips), (State::Playing, 990));
    r.tick(&mut h, FAR, false, false, &[], &[0, 1]);
    assert_eq!((r.x.state, r.floor.menu(), h.chips), (State::Idle, Menu::Closed, 1010));
}

// ---- Bets that ride, state-dependent spots, rounds that run on their own ----

const RIDE_SPOTS: [Spot; 2] = [Spot::new(0, b"Line", Odds::EVEN, 10, 10, 100), Spot::new(1, b"Odds", Odds::EVEN, 10, 10, 300)];

/// A toy craps: Line rides until a roll decides it; Odds (up to twice the line) only
/// behind a riding line, and can be taken down. Roll outcomes come from `script`, or
/// from the seed when it is empty. `auto`: a roll takes a second, run by advance().
struct Ride { line: u32, odds: u32, script: std::collections::VecDeque<u8>, rng: Rng, auto: bool,
              rolling: Option<u64>, staked: u32, back: u32 }

impl Ride {
    fn new(script: &[u8], auto: bool) -> Self {
        Ride { line: 0, odds: 0, script: script.iter().copied().collect(), rng: Rng::new(7, 7), auto, rolling: None, staked: 0, back: 0 }
    }
    fn roll(&mut self) -> u32 {
        let o = self.script.pop_front().unwrap_or_else(|| self.rng.below(3) as u8);
        self.back = match o {
            1 => { let b = 2 * (self.line + self.odds); self.line = 0; self.odds = 0; b }
            2 => { self.line = 0; self.odds = 0; 0 }
            _ => 0,
        };
        self.back
    }
}

impl TableGame for Ride {
    fn name(&self) -> &'static [u8] { b"Ride" }
    fn start_label(&self) -> &'static [u8] { b"Roll" }
    fn spots(&self) -> &'static [Spot] { &RIDE_SPOTS }
    fn limits(&self) -> Limits { Limits { min: 10, max: 400 } }
    fn chips(&self) -> &'static [u32] { &[10] }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.line += slip.amount(0);
        self.odds += slip.amount(1);
        self.staked = slip.total();
        self.back = 0;
        if self.auto { self.rolling = Some(0); Step::Continue } else { Step::Settled(self.roll()) }
    }
    fn actions(&self, _: &mut dyn Bank, _: &mut Actions) {}
    fn act(&mut self, _: &mut dyn Bank, _: u8) -> Result<Step, Refusal> { Err(Refusal::Unavailable) }
    fn finish_now(&mut self) -> Option<u32> { self.rolling.take().map(|_| self.roll()) }
    fn advance(&mut self, _: &mut dyn Bank, now: u64) -> Option<Step> {
        let since = self.rolling.get_or_insert(now);
        if now >= *since + 1000 { self.rolling = None; Some(Step::Settled(self.roll())) } else { None }
    }
    fn describe(&self, _: bool, out: &mut Lines) {
        out.next().text(if self.rolling.is_some() { b"Rolling" } else { b"Ready" });
        out.next().text(b"Riding ").dollars(self.held() as i64);
    }
    fn result(&self, out: &mut LogLine) { out.text(b"Rolled"); }
    fn staked(&self) -> u32 { self.staked }
    fn returned(&self) -> u32 { self.back }
    fn held(&self) -> u32 { self.line + self.odds }
    fn cash_out(&mut self) -> u32 { let b = self.held(); self.line = 0; self.odds = 0; b }
    fn can_start_empty(&self) -> bool { self.line > 0 }
    fn riding(&self, id: u8) -> u32 { if id == 0 { self.line } else { self.odds } }
    fn spot_open(&self, id: u8) -> bool { id == 0 || self.line > 0 }
    fn spot_max(&self, s: &Spot) -> u32 { if s.id == 1 { (2 * self.line).saturating_sub(self.odds) } else { s.max } }
    fn check(&self, slip: &BetSlip) -> Result<(), SlipError> {
        if slip.amount(1) > 0 && self.line == 0 { Err(SlipError::UnknownSpot) } else { Ok(()) }
    }
    fn table_actions(&self, out: &mut Actions) { if self.odds > 0 { out.push(0).text(b"Take down odds ").dollars(self.odds as i64); } }
    fn table_act(&mut self, _: u8) -> u32 { std::mem::take(&mut self.odds) }
}

fn ride_frame(s: &mut Session<Ride>, h: &mut SimHost, navs: &[Nav]) { frame(s, h, true, navs); }

fn ride_goto(s: &mut Session<Ride>, h: &mut SimHost, label: &str) {
    for _ in 0..12 {
        ride_frame(s, h, &[]);
        if h.rows().iter().any(|r| r.starts_with('>') && r[1..].starts_with(label)) { return; }
        ride_frame(s, h, &[Nav::Down]);
    }
    panic!("no row {label}: {:?}", h.rows());
}

#[test]
fn bets_ride_between_rounds_and_come_back_when_the_player_leaves() {
    let mut s = Session::new(Ride::new(&[0, 0, 0], false));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    assert_eq!(h.rows(), [">Line  (pays 1:1)", " Chip  < $10 >", " Roll", " Leave table"]); // Odds closed
    ride_frame(&mut s, &mut h, &[Nav::Select, Nav::Select]);
    ride_goto(&mut s, &mut h, "Roll");
    ride_frame(&mut s, &mut h, &[Nav::Select, Nav::Select]); // roll, then bet again
    assert_eq!((h.chips, s.game.held(), s.state), (980, 20, State::Betting));
    let holds = h.holds;
    ride_frame(&mut s, &mut h, &[]);
    assert_eq!(h.holds, holds + 1, "saves wait while money rides");
    assert_eq!(h.rows()[0], ">Line  (pays 1:1)   on $20");
    assert_eq!(h.rows()[1], " Odds  (pays 1:1)");
    // Odds up to twice the line.
    ride_frame(&mut s, &mut h, &[Nav::Down]);
    for _ in 0..5 { ride_frame(&mut s, &mut h, &[Nav::Right]); }
    assert_eq!(s.slip.amount(1), 40);
    assert_eq!(h.message(), "That's the most this bet takes");
    // Roll on the riding bets and the new odds; then roll again with nothing new.
    ride_goto(&mut s, &mut h, "Roll $40");
    ride_frame(&mut s, &mut h, &[Nav::Select, Nav::Select]);
    assert_eq!((h.chips, s.game.held()), (940, 60));
    ride_goto(&mut s, &mut h, "Roll");
    ride_frame(&mut s, &mut h, &[Nav::Select, Nav::Select]);
    assert_eq!((h.chips, s.game.held(), s.game.staked()), (940, 60, 0));
    // Take the odds down, then leave: the line comes back too.
    ride_goto(&mut s, &mut h, "Take down odds $40");
    ride_frame(&mut s, &mut h, &[Nav::Select]);
    assert_eq!((h.chips, s.game.held()), (980, 20));
    ride_goto(&mut s, &mut h, "Leave table");
    ride_frame(&mut s, &mut h, &[Nav::Select]);
    assert_eq!((h.chips, s.game.held(), s.state), (1000, 0, State::Offered));
}

#[test]
fn walking_away_cashes_out_what_rides() {
    let mut s = Session::new(Ride::new(&[0], false));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    ride_frame(&mut s, &mut h, &[Nav::Select]);
    ride_goto(&mut s, &mut h, "Roll");
    ride_frame(&mut s, &mut h, &[Nav::Select]);
    assert_eq!((h.chips, s.game.held()), (990, 10));
    frame(&mut s, &mut h, false, &[]);
    assert_eq!((h.chips, s.game.held(), s.state), (1000, 0, State::Idle));
    assert_eq!(h.logs, ["LegendaryRide player left; cashed out $10"]);
}

#[test]
fn a_round_can_run_on_its_own() {
    let mut s = Session::new(Ride::new(&[1], true));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    ride_frame(&mut s, &mut h, &[Nav::Select]);
    ride_goto(&mut s, &mut h, "Roll");
    ride_frame(&mut s, &mut h, &[Nav::Select]);
    assert_eq!(s.state, State::Playing);
    ride_frame(&mut s, &mut h, &[]);
    assert_eq!((h.rows().len(), h.lines()[0].as_str()), (0, "Rolling"));
    for _ in 0..70 { ride_frame(&mut s, &mut h, &[]); }
    assert!(matches!(s.state, State::Result { .. }), "{:?}", s.state);
    assert_eq!((h.chips, h.notices.len()), (1010, 1));
}

#[test]
fn riding_games_conserve_money() {
    let r = conserve(&mut Ride::new(&[], false), 3000, 5);
    assert!(r.cash_outs > 10 && r.rounds == 3000);
    let r = conserve(&mut Ride::new(&[], true), 500, 6);
    assert!(r.rounds == 500);
}

// ---- A site with several machines ----

#[test]
fn a_slot_bank_offers_a_list_of_its_machines() {
    let mut x = Session::new(Coin::new(false, 0));
    let mut y = Session::new(Coin::new(false, 0));
    let bank = [Table { anchor: Anchor::at(point(0., 0., 0.)).unwrap(), seats: SeatList::of(&[0, 1]) }];
    let mut floor = Floor::default();
    let mut h = SimHost::new(1000);
    let at = point(0.5, 0., 0.);
    let tick = |h: &mut SimHost, x: &mut Session<Coin>, y: &mut Session<Coin>, floor: &mut Floor, pos: Point, navs: &[Nav], menu: bool| {
        h.now += 16;
        h.press_menu = menu;
        h.navs.extend(navs.iter().copied());
        let mut seats: [&mut dyn Seat; 2] = [x, y];
        floor.tick_with_menu(h, &bank, &mut seats, pos, true, &[0, 1])
    };
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[], false);
    assert_eq!(h.offer.as_deref(), Some("Choose a machine"));
    assert_eq!((x.state, y.state), (State::Idle, State::Idle)); // the machines don't offer themselves
    h.press_offer = true;
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[Nav::Select], false);
    assert_eq!((floor.menu(), h.offer.as_deref()), (Menu::Open { cursor: 0, at: Some(0) }, None));
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[], false);
    assert_eq!(text(&h.panel.unwrap().title), "Choose a machine");
    assert_eq!(h.rows(), [">Coin", " Coin", " Close"]);
    // Play the second machine, then Back to the bank's list.
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[Nav::Down, Nav::Select], false);
    assert_eq!((floor.menu(), y.state), (Menu::Playing { seat: 1, at: Some(0) }, State::Betting));
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[Nav::Back], false);
    assert_eq!((floor.menu(), y.state), (Menu::Open { cursor: 1, at: Some(0) }, State::Idle));
    // Back from the list: the bank offers itself again.
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[Nav::Back], false);
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[], false);
    assert_eq!((floor.menu(), h.offer.as_deref()), (Menu::Closed, Some("Choose a machine")));
    // Walking off while playing a machine settles and closes everything.
    h.press_offer = true;
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[], false);
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[Nav::Select], false);
    assert_eq!(x.state, State::Betting);
    tick(&mut h, &mut x, &mut y, &mut floor, point(9., 0., 0.), &[], false);
    assert_eq!((floor.menu(), x.state, floor.active()), (Menu::Closed, State::Idle, None));
    tick(&mut h, &mut x, &mut y, &mut floor, point(9., 0., 0.), &[], false);
    assert_eq!(h.offer, None);
    // At the bank, Delete swaps its prompt for the Delete menu.
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[], false);
    assert_eq!(h.offer.as_deref(), Some("Choose a machine"));
    tick(&mut h, &mut x, &mut y, &mut floor, at, &[], true);
    assert_eq!((floor.menu(), h.offer.as_deref()), (Menu::Open { cursor: 0, at: None }, None));
}

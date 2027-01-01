//! The machine played from prompt to ticket against the stand-in host. Every frame of every test checks the money:
//! wallet + credit + printer + unused tickets must equal what the player started with, plus wins, minus bets.

use crate::engine::{Game, Link, Rng};
use crate::host::{Key, Station, View};
use crate::ledger::{Book, Used};
use crate::machine::{Floor, Phase};
use crate::pack::Pack;
use crate::sim::SimHost;
use crate::sound::Bus;

const RULES: &str = include_str!("../data/standing-ovation.json");
const LINK: &str = include_str!("../data/link.json");
const CUES: &str = include_str!("../data/cues.txt");
const TWO: &str = "01S1 standing-ovation 0 0 0 0  0 -1.08 0  0 -0.62 1.05  0 -1.55 1.45  0 -0.8 0\n04N1 standing-ovation 10 0 0 0  10 -1.08 0  10 -0.62 1.05  10 -1.55 1.45  10 -0.8 0\n";
const AT_A: [f32; 3] = [0.2, -1.2, 0.0];
const AT_B: [f32; 3] = [10.1, -1.0, 0.0];
const FAR: [f32; 3] = [200.0, 200.0, 0.0];

/// The one loop that stands for the machines too far away to hear singly.
const BED: &str = "shared/floor_bed";

fn pack() -> Pack {
    let dir = std::env::var("SLOT_DATA").unwrap_or_else(|_| "../data".into());
    Pack::read(&std::fs::read(format!("{}/standing-ovation.pix", dir)).expect("run from src/, or set SLOT_DATA to the data folder")).unwrap()
}
fn floor(h: &mut SimHost, stations: &str) -> Floor {
    Floor::new(h, Game::load(RULES).unwrap(), Link::load(LINK).unwrap(), pack(), CUES, Station::parse_list(stations).unwrap()).unwrap()
}

struct Audit { start: i64 }
impl Audit {
    fn new(h: &SimHost, f: &Floor) -> Audit { Audit { start: Self::held(h, f) - f.book.won + f.book.paid } }
    fn held(h: &SimHost, f: &Floor) -> i64 { h.wallet * 100 + f.book.credit + f.book.printer.as_ref().map_or(0, |p| p.amount) + f.book.tickets.iter().filter(|t| t.used.is_none()).map(|t| t.amount).sum::<i64>() + f.owed_dollars * 100 }
    fn check(&self, h: &SimHost, f: &Floor) {
        f.book.verify().unwrap();
        assert_eq!(Self::held(h, f), self.start + f.book.won - f.book.paid, "a cent went missing or appeared");
        assert!(f.mixer.sounding() <= f.mixer.cap, "too many voices");
        if let Some(s) = &f.session { assert!(s.shown.0 <= f.book.credit, "the screen showed {} with only {} in the book", s.shown.0, f.book.credit); }
        // what the book says is saved: reading the file back gives the same book
        if let Some(text) = &h.book { assert_eq!(Book::from_text(text).unwrap(), f.book); }
    }
}
/// Run frames of 16 ms for `ms`, auditing each one.
fn run(f: &mut Floor, h: &mut SimHost, a: &Audit, ms: u64) { let end = h.now + ms; while h.now < end { h.now += 16; f.tick(h); a.check(h, f); } }
fn press(f: &mut Floor, h: &mut SimHost, a: &Audit, k: Key) { h.keys.push_back(k); run(f, h, a, 32); }
fn sit(f: &mut Floor, h: &mut SimHost, a: &Audit, at: [f32; 3]) { h.pos = Some(at); run(f, h, a, 48); assert!(h.offer.is_some(), "no prompt at {:?}", at); h.press_offer = true; run(f, h, a, 800); }
fn phase(f: &Floor) -> Phase { f.session.as_ref().expect("nobody is seated").phase.clone() }
/// Play until the machine is waiting for the player again.
fn settle(f: &mut Floor, h: &mut SimHost, a: &Audit) { let mut n = 0; while f.session.as_ref().map_or(false, |s| !matches!(s.phase, Phase::Ready | Phase::TicketOut)) { run(f, h, a, 160); n += 1; assert!(n < 4000, "the machine never came back"); } }
fn seed_where(pred: impl Fn(&crate::engine::Spin, &Option<crate::engine::Hit>) -> bool) -> u32 {
    let (g, l0) = (Game::load(RULES).unwrap(), Link::load(LINK).unwrap());
    (1u32..5_000_000).find(|&s| { let mut r = Rng::new(s); let mut l = l0.clone(); let sp = g.spin(1, &mut r, true); let hit = l.on_spin(0.88, &mut r); pred(&sp, &hit) }).expect("no such seed")
}

#[test]
fn a_whole_visit_from_prompt_to_ticket() {
    let mut h = SimHost::new(500, 11).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    h.pos = Some(FAR); run(&mut f, &mut h, &a, 100);
    assert!(h.offer.is_none());
    h.pos = Some(AT_A); run(&mut f, &mut h, &a, 48);
    assert_eq!(h.offer.as_deref(), Some("Play Standing Ovation"));
    h.press_offer = true; run(&mut f, &mut h, &a, 32);
    assert!(h.offer.is_none() && h.seated.as_deref() == Some("01S1"));
    assert!(matches!(phase(&f), Phase::Sitting { .. }));
    assert!(h.opacity < 0.2, "the screen fades in");
    run(&mut f, &mut h, &a, 700);
    assert_eq!(phase(&f), Phase::Ready);
    assert!(h.opacity > 0.99 && h.locked > 10);
    assert!(h.events.iter().any(|(n, j)| n == "legendary.slots.seat" && j.contains("\"01S1\"") && j.contains("taken")));
    // no credit: the button refuses, politely
    press(&mut f, &mut h, &a, Key::A);
    assert_eq!(phase(&f), Phase::Ready);
    assert_eq!(h.played("shared/refuse"), 1);
    assert_eq!(f.book.spins, 0);
    // a $20 bill
    press(&mut f, &mut h, &a, Key::X);
    assert_eq!(phase(&f), Phase::BillMenu { sel: 0 });
    press(&mut f, &mut h, &a, Key::A);
    assert!(matches!(phase(&f), Phase::CashIn { cents: 2000, .. }));
    assert_eq!((h.wallet, f.book.credit, f.book.inserted), (480, 2000, 2000));
    assert_eq!(h.played("shared/bill_in"), 1);
    settle(&mut f, &mut h, &a);
    // raise the bet to level 2, play five spins
    press(&mut f, &mut h, &a, Key::Up);
    assert_eq!(f.bet_cents(f.session.as_ref().unwrap().level_ix), 176);
    for _ in 0..5 { press(&mut f, &mut h, &a, Key::A); assert_eq!(phase(&f), Phase::Playing); settle(&mut f, &mut h, &a); let s = f.session.as_ref().unwrap(); assert_eq!(s.shown.0, f.book.credit, "after the replay the screen shows the book's credit"); }
    assert_eq!((f.book.spins, f.book.paid), (5, 880));
    assert_eq!(h.played("standing-ovation/reel_spin"), 5);
    assert_eq!(h.played("standing-ovation/reel_stop_5"), 5);
    assert!(h.playing().iter().all(|s| !s.cue.ends_with("reel_spin")), "the reel loop stops with the reels");
    // cash out: a ticket for exactly what is left, cents and all
    let left = f.book.credit;
    assert!(left > 0);
    press(&mut f, &mut h, &a, Key::B);
    assert!(matches!(phase(&f), Phase::Printing { .. }));
    assert_eq!((f.book.credit, f.book.printer.as_ref().unwrap().amount), (0, left));
    settle(&mut f, &mut h, &a);
    assert_eq!(phase(&f), Phase::TicketOut);
    press(&mut f, &mut h, &a, Key::A);
    assert_eq!(phase(&f), Phase::Ready);
    assert_eq!((f.book.tickets.len(), f.book.tickets[0].amount, f.book.tickets[0].id), (1, left, 1));
    assert!(f.book.at.is_none());
    assert_eq!(h.wallet, 480, "a ticket never pays cash");
    // stand up
    press(&mut f, &mut h, &a, Key::B);
    run(&mut f, &mut h, &a, 600);
    assert!(f.session.is_none() && h.seated.is_none());
    assert!(h.events.iter().any(|(n, j)| n == "legendary.slots.seat" && j.contains("free")));
    assert_eq!(f.mixer.sounding_on(Bus::Seat), 0);
    assert_eq!(h.offer.as_deref(), Some("Play Standing Ovation"), "the prompt is back");
}

#[test]
fn a_ticket_plays_at_another_machine_and_only_once() {
    let mut h = SimHost::new(500, 5).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    sit(&mut f, &mut h, &a, AT_A);
    press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::Right); press(&mut f, &mut h, &a, Key::A);
    assert_eq!((h.wallet, f.book.credit), (400, 10_000));
    settle(&mut f, &mut h, &a);
    press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
    press(&mut f, &mut h, &a, Key::B); settle(&mut f, &mut h, &a); press(&mut f, &mut h, &a, Key::A);
    let amount = f.book.tickets[0].amount;
    press(&mut f, &mut h, &a, Key::B); run(&mut f, &mut h, &a, 600);
    // the other machine
    sit(&mut f, &mut h, &a, AT_B);
    assert_eq!(h.seated.as_deref(), Some("04N1"));
    // on a pad: Left opens the choice of tickets and cash, and his ticket is the first of it, the bills after it
    press(&mut f, &mut h, &a, Key::Left);
    assert_eq!(phase(&f), Phase::BillMenu { sel: 0 });
    for _ in 0..5 { press(&mut f, &mut h, &a, Key::Right); }
    assert_eq!(phase(&f), Phase::BillMenu { sel: 3 });
    for _ in 0..5 { press(&mut f, &mut h, &a, Key::Left); }
    assert_eq!(phase(&f), Phase::BillMenu { sel: 0 });
    press(&mut f, &mut h, &a, Key::A);
    assert!(matches!(phase(&f), Phase::CashIn { ticket: true, .. }));
    assert_eq!((f.book.credit, f.book.tickets[0].used, f.book.at.as_deref()), (amount, Some(Used::Insert), Some("04N1")));
    settle(&mut f, &mut h, &a);
    press(&mut f, &mut h, &a, Key::Y); // no tickets left
    assert_eq!(phase(&f), Phase::Ready);
    press(&mut f, &mut h, &a, Key::Left); for _ in 0..5 { press(&mut f, &mut h, &a, Key::Right); }
    assert_eq!(phase(&f), Phase::BillMenu { sel: 2 }, "with no ticket in hand there is no ticket tile");
    press(&mut f, &mut h, &a, Key::B);
    press(&mut f, &mut h, &a, Key::Right);
    assert_eq!(phase(&f), Phase::Info { page: 0 });
    press(&mut f, &mut h, &a, Key::B);
    assert_eq!(h.wallet, 400);
}

#[test]
fn credit_left_on_a_machine_is_held_there_and_nowhere_else() {
    let mut h = SimHost::new(500, 5).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    sit(&mut f, &mut h, &a, AT_A);
    press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
    // carried off without cashing out
    h.pos = Some(FAR); run(&mut f, &mut h, &a, 100);
    assert!(f.session.is_none() && h.seated.is_none());
    assert_eq!((f.book.credit, f.book.at.as_deref()), (2000, Some("01S1")));
    assert!(h.logs.iter().any(|l| l.contains("stays on the machine")));
    // another machine will not take a seat while money is waiting elsewhere
    h.pos = Some(AT_B); run(&mut f, &mut h, &a, 48);
    assert_eq!(h.offer.as_deref(), Some("Play Standing Ovation"));
    h.press_offer = true; run(&mut f, &mut h, &a, 48);
    assert!(f.session.is_none());
    assert!(h.notices.last().unwrap().contains("$20.00") && h.notices.last().unwrap().contains("01S1"));
    // the machine itself says so and takes the player back
    h.pos = Some(AT_A); run(&mut f, &mut h, &a, 48);
    assert_eq!(h.offer.as_deref(), Some("Resume Standing Ovation \u{b7} $20.00"));
    h.press_offer = true; run(&mut f, &mut h, &a, 800);
    assert_eq!(phase(&f), Phase::Ready);
    // a ticket left in the printer is offered the same way
    press(&mut f, &mut h, &a, Key::B); run(&mut f, &mut h, &a, 300);
    h.pos = Some(FAR); run(&mut f, &mut h, &a, 100);
    h.pos = Some(AT_A); run(&mut f, &mut h, &a, 48);
    assert_eq!(h.offer.as_deref(), Some("Take your ticket \u{b7} $20.00"));
    h.press_offer = true; run(&mut f, &mut h, &a, 48);
    assert_eq!(phase(&f), Phase::TicketOut);
    press(&mut f, &mut h, &a, Key::A);
    assert_eq!(f.book.unused().len(), 1);
}

#[test]
fn losing_the_player_mid_spin_loses_nothing() {
    for lost in [Some(FAR), None] {
        let mut h = SimHost::new(500, seed_where(|s, _| s.win > 0 && s.feature.is_none())).cues(CUES);
        let mut f = floor(&mut h, TWO);
        let a = Audit::new(&h, &f);
        sit(&mut f, &mut h, &a, AT_A);
        press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
        press(&mut f, &mut h, &a, Key::A);
        run(&mut f, &mut h, &a, 300); // the reels have only just started
        assert_eq!(phase(&f), Phase::Playing);
        let committed = f.book.credit;
        assert!(committed > 2000 - 88, "the win is already in the book while the reels still turn");
        h.pos = lost; run(&mut f, &mut h, &a, 200);
        assert!(f.session.is_none());
        assert_eq!(f.book.credit, committed);
        assert!(h.playing().iter().all(|x| x.cue == BED), "every sound of the seat stopped: {:?}", h.playing());
        // a plugin reload reads the same book from the file
        let mut h2 = SimHost::new(h.wallet, 3); h2.book = h.book.clone();
        let f2 = floor(&mut h2, TWO);
        assert_eq!((f2.book.credit, f2.book.at.as_deref()), (committed, Some("01S1")));
    }
}

#[test]
fn a_feature_plays_out_spin_by_spin_and_the_screen_ends_on_the_book() {
    let seed = seed_where(|s, hit| hit.is_none() && s.feature.as_ref().map_or(false, |f| f.played >= 8 && f.win > 0 && f.spins.iter().any(|x| x.added > 0)));
    let mut h = SimHost::new(500, seed).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    sit(&mut f, &mut h, &a, AT_A);
    press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
    press(&mut f, &mut h, &a, Key::A);
    let total = f.book.won;
    assert!(total > 0);
    let show = f.session.as_ref().unwrap().show.as_ref().unwrap();
    // the time line has no holes and no overlaps
    let mut t = 0; for st in &show.steps { assert_eq!(st.at, t); assert!(st.dur > 0); t += st.dur; } assert_eq!(t, show.dur);
    assert_eq!(show.steps.iter().map(|s| s.pays).sum::<i64>(), total, "the wins shown add up to the win paid");
    let feature_total: i64 = show.steps.iter().filter_map(|s| if let crate::machine::StepKind::Total { cents, .. } = s.kind { Some(cents) } else { None }).sum();
    assert_eq!(feature_total, show.steps.iter().filter(|s| s.free_scene).map(|s| s.pays).sum::<i64>(), "the feature's total banner is the sum of its spins");
    let mut seen_free = false; let mut last = 0;
    let mut n = 0;
    while phase(&f) == Phase::Playing {
        run(&mut f, &mut h, &a, 48);
        let s = f.session.as_ref().unwrap();
        assert!(s.shown.0 >= last, "the credit shown never goes down during a replay"); last = s.shown.0;
        if h.playing().iter().any(|x| x.cue == "standing-ovation/bonus_music") { seen_free = true; }
        n += 1; assert!(n < 20_000);
    }
    assert!(seen_free, "the feature's music played");
    assert_eq!(h.played("standing-ovation/feature_trigger"), 1);
    assert_eq!(h.played("standing-ovation/bonus_end"), 1);
    let music: Vec<&(String, String)> = h.events.iter().filter(|e| e.0 == "legendary.slots.music").collect();
    assert_eq!(music.len(), 2, "the room is told once that the seat has music on and once that it is over: {:?}", music);
    assert!(music[0].1.contains("\"state\":\"on\"") && music[0].1.contains("feature") && music[1].1.contains("\"state\":\"off\""));
    assert_eq!(f.session.as_ref().unwrap().shown, (f.book.credit, total));
    run(&mut f, &mut h, &a, 6000);
    assert!(h.playing().iter().all(|x| !x.looped || x.cue == BED), "no loop of the machine is left running: {:?}", h.playing());
}

#[test]
fn a_jackpot_is_paid_once_and_resets_its_meter() {
    let seed = seed_where(|_, hit| hit.is_some());
    let mut h = SimHost::new(500, seed).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    sit(&mut f, &mut h, &a, AT_A);
    press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
    press(&mut f, &mut h, &a, Key::A);
    assert!(f.book.won >= 2500, "an Opener is at least $25: {}", f.book.won);
    assert_eq!(f.link.meters[0], 25.0, "the meter went back to its seed");
    assert_eq!(f.book.meters[0], 25.0, "and the book holds the same meter");
    settle(&mut f, &mut h, &a);
    assert_eq!(h.played("standing-ovation/jackpot"), 1);
    assert_eq!(f.session.as_ref().unwrap().shown.0, f.book.credit);
}

#[test]
fn skipping_only_shortens_the_show() {
    let seed = seed_where(|s, hit| hit.is_none() && s.feature.is_none() && s.win >= 88 * 5);
    let play = |skip: bool| {
        let mut h = SimHost::new(500, seed).cues(CUES);
        let mut f = floor(&mut h, TWO);
        let a = Audit::new(&h, &f);
        sit(&mut f, &mut h, &a, AT_A);
        press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
        let t0 = h.now;
        press(&mut f, &mut h, &a, Key::A);
        if skip { run(&mut f, &mut h, &a, 200); press(&mut f, &mut h, &a, Key::A); run(&mut f, &mut h, &a, 200); press(&mut f, &mut h, &a, Key::A); }
        settle(&mut f, &mut h, &a);
        run(&mut f, &mut h, &a, 3000);
        assert!(h.playing().iter().all(|x| !x.looped || x.cue == BED));
        (f.book.credit, f.session.as_ref().unwrap().shown, h.now - t0)
    };
    let (c1, s1, d1) = play(false);
    let (c2, s2, d2) = play(true);
    assert_eq!((c1, s1), (c2, s2), "the same money either way");
    assert!(d2 + 1500 < d1, "skipping was quicker: {} against {}", d2, d1);
}

#[test]
fn when_the_wallet_or_the_file_says_no_nothing_changes() {
    {
        let mut h = SimHost::new(5, 5).cues(CUES); // $5 in the wallet
        let mut f = floor(&mut h, TWO);
        let a = Audit::new(&h, &f);
        sit(&mut f, &mut h, &a, AT_A);
        press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A);
        assert_eq!((h.wallet, f.book.credit, f.book.pending_bill, h.saves), (5, 0, 0, 0));
        assert_eq!(phase(&f), Phase::BillMenu { sel: 0 });
    }
    let mut h = SimHost::new(500, 5).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    sit(&mut f, &mut h, &a, AT_A);
    press(&mut f, &mut h, &a, Key::X);
    // the wallet has it but the game refuses the debit
    h.refuse_take = true;
    press(&mut f, &mut h, &a, Key::A);
    assert_eq!((h.wallet, f.book.credit, f.book.pending_bill), (500, 0, 0));
    h.refuse_take = false;
    press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
    assert_eq!((h.wallet, f.book.credit), (480, 2000));
    // the file cannot be written: a spin is refused before a reel moves, and the jackpot meters do not move either
    let (meters, rev) = (f.link.meters.clone(), f.book.rev);
    h.save_fails = true;
    press(&mut f, &mut h, &a, Key::A);
    assert_eq!(phase(&f), Phase::Ready);
    assert_eq!((f.book.credit, f.book.rev, f.book.spins), (2000, rev, 0));
    assert_eq!(f.link.meters, meters);
    // nor can cash go in or a ticket come out
    press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A);
    assert_eq!((h.wallet, f.book.credit), (480, 2000));
    press(&mut f, &mut h, &a, Key::B); press(&mut f, &mut h, &a, Key::B);
    assert!(f.book.printer.is_none());
    h.save_fails = false;
}

#[test]
fn a_bill_caught_between_the_wallet_and_the_book_is_refunded_or_owed() {
    // The book saves the intent, the wallet is debited, then the final save fails: the bill goes back.
    struct FailThird(SimHost, u32);
    use crate::host::Host;
    impl Host for FailThird {
        fn now_ms(&mut self) -> u64 { self.0.now_ms() } fn log(&mut self, l: &str) { self.0.log(l) } fn notice(&mut self, t: &str) { self.0.notice(t) }
        fn player(&mut self) -> Option<[f32; 3]> { self.0.player() } fn offer(&mut self, l: Option<&str>) { self.0.offer(l) } fn offer_taken(&mut self) -> bool { self.0.offer_taken() }
        fn keys(&mut self, o: &mut Vec<Key>) { self.0.keys(o) } fn lock_input(&mut self) { self.0.lock_input() } fn wallet(&mut self) -> Option<i64> { self.0.wallet() }
        fn wallet_take(&mut self, d: i64) -> bool { self.0.wallet_take(d) } fn wallet_pay(&mut self, d: i64) -> bool { self.0.wallet_pay(d) } fn load_book(&mut self) -> Option<String> { self.0.load_book() }
        fn save_book(&mut self, t: &str) -> bool { self.1 += 1; if self.1 == 2 { false } else { self.0.save_book(t) } }
        fn sit(&mut self, s: &Station) -> View { self.0.sit(s) } fn stand(&mut self, s: &Station) { self.0.stand(s) } fn show(&mut self, c: &crate::pack::Canvas, v: View, o: f32) { self.0.show(c, v, o) }
        fn sound(&mut self, c: &str, a: Option<[f32; 3]>, r: f32, v: f32, l: bool) -> u32 { self.0.sound(c, a, r, v, l) } fn sound_stop(&mut self, i: u32) { self.0.sound_stop(i) } fn sound_volume(&mut self, i: u32, v: f32) { self.0.sound_volume(i, v) }
        fn emit(&mut self, n: &str, j: &str) { self.0.emit(n, j) } fn entropy(&mut self) -> u32 { self.0.entropy() }
    }
    for refuse_refund in [false, true] {
        let mut h = FailThird(SimHost::new(500, 5), 0);
        let mut f = Floor::new(&mut h, Game::load(RULES).unwrap(), Link::load(LINK).unwrap(), pack(), CUES, Station::parse_list(TWO).unwrap()).unwrap();
        h.0.pos = Some(AT_A); h.0.now += 16; f.tick(&mut h); h.0.press_offer = true;
        for _ in 0..60 { h.0.now += 16; f.tick(&mut h); }
        h.0.refuse_pay = refuse_refund;
        h.0.keys.push_back(Key::X); h.0.keys.push_back(Key::A);
        for _ in 0..4 { h.0.now += 16; f.tick(&mut h); }
        assert_eq!(f.book.credit, 0, "no credit without a saved book");
        if refuse_refund {
            assert_eq!((h.0.wallet, f.owed_dollars), (480, 20));
            h.0.refuse_pay = false; h.0.now += 16; f.tick(&mut h);
        }
        assert_eq!((h.0.wallet, f.owed_dollars), (500, 0), "the bill came back");
    }
    // And if the game stops between the debit and the book: the next start finds the note, credits nothing and says so.
    let mut h = SimHost::new(480, 5);
    let mut b = Book::new([25.0, 250.0, 2500.0, 25000.0]); b.pending_bill = 2000; b.rev = 1; h.book = Some(b.to_text());
    let f = floor(&mut h, TWO);
    assert_eq!((f.book.credit, f.book.pending_bill), (0, 0));
    assert!(h.logs.iter().any(|l| l.contains("unfinished bill of $20.00")) && !h.notices.is_empty());
}

#[test]
fn a_book_that_cannot_be_read_closes_the_floor_and_is_left_alone() {
    let mut h = SimHost::new(500, 5).cues(CUES);
    h.book = Some("LEGENDARY-SLOTS-BOOK 1\nrev 4\ncredit 999999\ncheck 0000000000000000\n".into());
    let before = h.book.clone();
    let r = Floor::new(&mut h, Game::load(RULES).unwrap(), Link::load(LINK).unwrap(), pack(), CUES, Station::parse_list(TWO).unwrap());
    assert!(r.is_err());
    assert_eq!(h.book, before);
    assert_eq!(h.saves, 0);
}

#[test]
fn a_machine_in_use_offers_no_seat() {
    let mut h = SimHost::new(500, 5).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    f.set_occupied("01S1", true);
    h.pos = Some(AT_A); run(&mut f, &mut h, &a, 100);
    assert!(h.offer.is_none());
    f.set_occupied("01S1", false);
    run(&mut f, &mut h, &a, 100);
    assert_eq!(h.offer.as_deref(), Some("Play Standing Ovation"));
}

#[test]
fn unloading_mid_play_leaves_a_clean_floor() {
    let mut h = SimHost::new(500, 9).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    sit(&mut f, &mut h, &a, AT_A);
    press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
    press(&mut f, &mut h, &a, Key::A); run(&mut f, &mut h, &a, 400);
    f.shutdown(&mut h);
    a.check(&h, &f);
    assert!(f.session.is_none() && h.seated.is_none() && h.offer.is_none() && h.playing().is_empty());
}

#[test]
fn five_hundred_spins_with_top_ups_keep_every_cent() {
    let mut h = SimHost::new(100_000, 20261219);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    sit(&mut f, &mut h, &a, AT_A);
    for _ in 0..4 { press(&mut f, &mut h, &a, Key::Up); } // the top bet: $8.80
    let (mut spins, mut features) = (0, 0);
    while spins < 500 {
        if f.book.credit < 880 { press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a); }
        let before = f.book.spins;
        h.keys.push_back(Key::A); h.now += 16; f.tick(&mut h); a.check(&h, &f);
        if f.book.spins == before { continue; }
        spins += 1;
        if f.session.as_ref().unwrap().show.as_ref().unwrap().steps.iter().any(|s| matches!(s.kind, crate::machine::StepKind::Total { .. })) { features += 1; }
        // skip through quickly, in big steps of time
        let mut n = 0; while phase(&f) == Phase::Playing { h.keys.push_back(Key::A); h.now += 400; f.tick(&mut h); a.check(&h, &f); n += 1; assert!(n < 5000); }
        assert_eq!(f.session.as_ref().unwrap().shown.0, f.book.credit);
    }
    assert_eq!(f.book.spins, 500);
    assert_eq!(f.book.paid, 500 * 880);
    println!("500 spins at $8.80: paid {}, won {}, features {}, bills in {}", crate::ledger::dollars(f.book.paid), crate::ledger::dollars(f.book.won), features, crate::ledger::dollars(f.book.inserted));
}

#[test]
fn a_full_floor_never_plays_more_than_the_mixer_allows() {
    let stations = include_str!("../data/stations-211.txt");
    let h = SimHost::new(500, 77);
    let mut h = h.cues(include_str!("../data/all-cues.txt"));
    let mut f = Floor::new(&mut h,Game::load(RULES).unwrap(),Link::load(LINK).unwrap(),pack(),include_str!("../data/all-cues.txt"),Station::parse_list(stations).unwrap()).unwrap();
    assert_eq!(f.stations.len(), 211);
    for i in (0..211).step_by(3) { f.occupied[i] = true; } // a third of the machines have guests at them
    let a = Audit::new(&h, &f);
    // ten minutes walking up and down the main floor at 1.4 m/s, 20 frames a second
    let (mut starts, mut near_peak, mut last_attract) = (0usize, 0usize, 0u64);
    let mut gaps_ok = true;
    for step in 0..12_000u64 {
        h.now += 50;
        let s = step as f32 * 0.05 * 1.4;
        let lap = 2.0 * 100.0;
        let u = s % lap;
        let x = 3.0 + if u < 100.0 { u } else { lap - u };
        h.pos = Some([x, -9.0 + 6.0 * (s / 37.0).sin(), 0.0]);
        let before = h.sounds.len();
        f.tick(&mut h);
        a.check(&h, &f);
        for snd in &h.sounds[before..] { starts += 1; if snd.cue.ends_with("/attract") { if last_attract != 0 && snd.started < last_attract + crate::sound::ATTRACT_GAP_MS { gaps_ok = false; } last_attract = snd.started; } }
        near_peak = near_peak.max(f.mixer.sounding_on(Bus::Near));
        assert!(f.mixer.sounding_on(Bus::Near) <= f.mixer.cap_near);
    }
    assert!(gaps_ok, "two attract calls started within {} ms", crate::sound::ATTRACT_GAP_MS);
    assert!(starts > 100, "the floor is alive: {} sounds in ten minutes", starts);
    assert!(h.sounds.iter().all(|s| s.at.is_some() && s.range <= 11.0), "every floor sound is placed and ends within its row");
    assert_eq!(h.played(BED), 0, "no loop under the floor: it was heard in the lobby and in the front lot");
    println!("192 machines, 64 in use, ten minutes of walking: {} sounds started, most at once {} (near {}), turned away {}", starts, f.mixer.peak, near_peak, f.mixer.refused);
}


#[test]fn station_screen_frame_cost(){
    let game=std::sync::Arc::new(Game::load(RULES).unwrap());
    let mut sc=crate::screen::Scene::new(game);
    let mut buf=crate::pack::Canvas::new(crate::machine::SCREEN_W,crate::machine::SCREEN_H);
    let sprites=pack();let mut samples=vec![];
    for i in 0..105{
        sc.time=i as f32/60.;let tic=std::time::Instant::now();
        crate::screen::draw(&mut buf,&sprites,&sc);
        if i>=5{samples.push(tic.elapsed().as_micros())}
    }
    assert_eq!(buf.serial,105);samples.sort();
    std::fs::write("../build/canvas-timing.txt",format!("Idle CPU only in the offline optimized test process. 100 frames, microseconds. Median {}. p95 {}. High {}. Excludes uploads and game.\n",samples[49],samples[94],samples[99])).unwrap();
}


/// The drums behind the glass hear of every spin once, of what it stops on in time to brake, and that the seat is free again.
#[test]
fn the_drums_are_told_of_every_spin() {
    let mut h = SimHost::new(500, 11).cues(CUES);
    let mut f = floor(&mut h, TWO);
    let a = Audit::new(&h, &f);
    sit(&mut f, &mut h, &a, AT_A); run(&mut f, &mut h, &a, 900);
    press(&mut f, &mut h, &a, Key::X); press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a);
    for _ in 0..5 { press(&mut f, &mut h, &a, Key::A); settle(&mut f, &mut h, &a); }
    press(&mut f, &mut h, &a, Key::B); settle(&mut f, &mut h, &a); press(&mut f, &mut h, &a, Key::A); press(&mut f, &mut h, &a, Key::B); run(&mut f, &mut h, &a, 900);
    assert!(f.session.is_none());
    let l: Vec<&str> = h.events.iter().filter(|e| e.0 == "legendary.slots").map(|e| e.1.as_str()).collect();
    let count = |w: &str| l.iter().filter(|e| e.contains(w)).count();
    assert!(count("spin") >= 5 && count("spin") == count("stop"), "{l:?}");
    for e in l.iter().filter(|e| e.contains("cells")) { assert_eq!(e.matches("],[").count(), f.game.rows - 1, "{e}"); assert_eq!(e.matches('"').count(), 14 + 2 * f.game.rows * f.game.reels, "{e}"); let at: Vec<u32> = e.split("\"at\":[").nth(1).unwrap().split(']').next().unwrap().split(',').map(|n| n.parse().unwrap()).collect(); assert!(at.len() == f.game.reels && at.windows(2).all(|w| w[0] <= w[1]) && at[0] <= 700, "{e}"); assert!(!e.contains("[\"\"") && !e.contains(",\"\"") && e.len() < 2048); }
    assert_eq!(l.last().copied(), Some("{\"id\":\"01S1\",\"e\":\"leave\"}"));
    // they come to rest when he sits down, once each time
    assert_eq!(l[0], "{\"id\":\"01S1\",\"e\":\"sit\"}"); assert_eq!(count("sit"), count("leave"));
}

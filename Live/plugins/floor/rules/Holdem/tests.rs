use super::bots::*;
use super::*;
use crate::testkit::*;

fn cards(s: &str) -> Vec<Card> {
    s.split_whitespace().map(|t| {
        let (r, su) = t.split_at(t.len() - 1);
        let r = match r { "A" => 1, "J" => 11, "Q" => 12, "K" => 13, n => n.parse().unwrap() };
        card(r, "shdc".find(su).unwrap() as u8)
    }).collect()
}
fn two(s: &str) -> [Card; 2] { cards(s).try_into().unwrap() }
fn v(n: u32) -> Value { Value(n) }

// ---- Pots -----------------------------------------------------------------------------

#[test]
fn pots_go_to_the_best_hand_in_each() {
    let none = [false; SEATS];
    let mut live = none;
    live[1] = true; live[2] = true;
    // Heads up, the better hand takes it all.
    assert_eq!(split_pots([0, 100, 100, 0, 0, 0], live, [v(0), v(9), v(5), v(0), v(0), v(0)], 0), [0, 200, 0, 0, 0, 0]);
    // A short all-in wins the main pot; the side pot goes to the best of the rest.
    let live3 = [false, true, true, true, false, false];
    assert_eq!(split_pots([0, 50, 200, 200, 0, 0], live3, [v(0), v(9), v(5), v(7), v(0), v(0)], 0), [0, 150, 0, 300, 0, 0]);
    // A bet nobody called goes back.
    assert_eq!(split_pots([0, 300, 100, 0, 0, 0], live, [v(0), v(1), v(5), v(0), v(0), v(0)], 0), [0, 200, 200, 0, 0, 0]);
    // Folded money stays in the pot.
    assert_eq!(split_pots([40, 100, 100, 0, 0, 0], live, [v(9), v(5), v(4), v(0), v(0), v(0)], 0), [0, 240, 0, 0, 0, 0]);
    // A split: the odd chip to the first winner after the button.
    let ends = [false, true, true, true, false, false];
    assert_eq!(split_pots([0, 25, 25, 25, 0, 0], ends, [v(0), v(9), v(3), v(9), v(0), v(0)], 0), [0, 38, 0, 37, 0, 0]);
    assert_eq!(split_pots([0, 25, 25, 25, 0, 0], ends, [v(0), v(9), v(3), v(9), v(0), v(0)], 2), [0, 37, 0, 38, 0, 0]);
}

// ---- Betting rules --------------------------------------------------------------------

fn table(stakes: &'static Stakes, buy: u32) -> Holdem {
    let mut h = Holdem::new(stakes, 3);
    h.trials = 8;
    let mut s = BetSlip::default();
    s.add(&stakes.spots[0], buy, h.limits()).unwrap();
    h.button = SEATS - 1; // the next hand's button is seat 0, the player
    h.start(&s);
    h
}

#[test]
fn blinds_and_the_first_to_act() {
    let h = table(&MIDDLE, 1000);
    assert_eq!((h.button, h.small_blind(), h.big_blind()), (0, 1, 2));
    assert_eq!((h.seats[1].bet, h.seats[2].bet, h.current, h.to_act), (5, 10, 10, 3));
    assert_eq!(h.pot(), 15);
    assert_eq!(h.held(), 1000);
}

#[test]
fn raises_must_be_full_unless_all_in() {
    let mut h = table(&MIDDLE, 1000);
    h.apply(Move::RaiseTo(15)); // seat 3: under a full raise, made one
    assert_eq!((h.seats[3].bet, h.current, h.min_raise), (20, 20, 10));
    h.apply(Move::RaiseTo(60)); // seat 4: a raise of 40
    assert_eq!((h.current, h.min_raise), (60, 40));
    h.apply(Move::RaiseTo(70)); // seat 5: must be at least 100
    assert_eq!(h.current, 100);
    assert_eq!(h.to_act, PLAYER);
    let mut a = Actions::default();
    h.choices(&mut a);
    let labels: Vec<_> = (0..a.len()).map(|i| text(a.label(i))).collect();
    // giving up the hand is the last choice, never the first
    assert_eq!(labels[..2], ["Call $100", "Raise to $140"]);
    assert_eq!(labels[labels.len() - 2..], ["All in $1,000", "Fold"]);
}

#[test]
fn a_short_all_in_does_not_reopen_the_betting() {
    let mut h = table(&MIDDLE, 1000);
    h.seats[4].stack = 120;
    h.apply(Move::RaiseTo(100)); // seat 3 raises to 100 (a raise of 90)
    h.apply(Move::RaiseTo(10_000)); // seat 4 all in for 120: short of a full raise
    assert_eq!((h.current, h.min_raise), (120, 90));
    for _ in 0..4 { h.apply(Move::Fold); } // seat 5, the player, the blinds
    assert_eq!(h.to_act, 3);
    assert!(!h.may_raise(3), "seat 3 already acted; only a full raise reopens it");
    h.apply(Move::RaiseTo(500));
    assert_eq!(text(&h.said[0]), format!("{} calls $20", text_of(h.seats[3].name)), "the raise became a call");
    assert_eq!(h.phase, Phase::Done);
}

#[test]
fn everyone_folds_to_the_big_blind() {
    let mut h = table(&LOW, 500);
    let before: u32 = h.seats.iter().map(|s| s.stack + s.put_in).sum();
    for _ in 0..5 { h.apply(Move::Fold); }
    assert_eq!(h.phase, Phase::Done);
    assert_eq!(h.seats[2].won, 7);
    assert_eq!(h.seats.iter().map(|s| s.stack).sum::<u32>(), before);
}

#[test]
fn an_all_in_runs_the_board_out() {
    let mut h = Holdem::new(&LOW, 1);
    h.trials = 4;
    h.button = SEATS - 1;
    // Small blind seat 1, big blind seat 2, then 3, 4, 5, and the player (seat 0).
    h.stack(&cards("2c 7d 3c 8d As Ad 4c 9d 5c 10d Kh Kd Ah Qs Js 3h 9c"));
    let mut s = BetSlip::default();
    s.add(&LOW.spots[0], 500, h.limits()).unwrap();
    h.start(&s);
    assert_eq!(h.seats[3].cards, two("As Ad"));
    h.apply(Move::RaiseTo(u32::MAX)); // seat 3 all in
    h.apply(Move::Fold);
    h.apply(Move::Fold);
    assert_eq!(h.to_act, PLAYER);
    h.apply(Move::Call); // the player calls with kings
    h.apply(Move::Fold);
    h.apply(Move::Fold);
    assert_eq!((h.phase, h.shown), (Phase::Done, 5));
    // Board Ah Qs Js 3h 9c: three aces beat a pair of kings.
    assert!(h.seats[3].won > 0 && h.seats[PLAYER].won == 0);
    let mut l = Lines::default();
    h.describe(false, &mut l);
    let t: Vec<_> = l.as_slice().iter().map(text).collect();
    assert_eq!(t[0], "Blinds $2/$5   Board: Ah Qs Js 3h 9c");
    assert!(t[1].starts_with("You (button): ") && t[1].contains("Kh Kd"), "{t:?}");
    assert!(t[4].contains("As Ad") && t[4].contains("won $"), "{t:?}");
    assert!(t[7].starts_with(&format!("{} wins $", text_of(h.seats[3].name))), "{t:?}");
}

fn text_of(b: &[u8]) -> String { String::from_utf8_lossy(b).into() }

// ---- Many hands -----------------------------------------------------------------------

/// Hands where the player makes random legal moves: chips are conserved every hand
/// (bots coming and going counted), and every move is legal.
fn fuzz(hands: u32, seed: u64) {
    let mut h = Holdem::new(&MIDDLE, seed);
    h.trials = 4;
    let mut r = Rng::new(seed, 77);
    for _ in 0..hands {
        let topup = if h.seats[PLAYER].stack < MIDDLE.big { MIDDLE.min_buy } else { 0 };
        let total = |h: &Holdem| h.seats.iter().map(|s| (s.stack + s.put_in) as u64).sum::<u64>();
        let (before, bots_in, bots_out) = (total(&h), h.bots_in, h.bots_out);
        let mut s = BetSlip::default();
        if topup > 0 { s.add(&MIDDLE.spots[0], topup, h.limits()).unwrap(); }
        let mut step = h.start(&s);
        let mut guard = 0;
        while step == Step::Continue {
            guard += 1;
            assert!(guard < 500);
            assert!(h.seats[h.to_act].can_act(), "a seat that can't act was asked to");
            let (cur, min, actor) = (h.current, h.min_raise, h.to_act);
            if h.to_act == PLAYER {
                let mut a = Actions::default();
                h.choices(&mut a);
                let id = a.id(r.below(a.len() as u32) as usize).unwrap();
                step = h.act(&mut ChipBank { chips: 0 }, id).unwrap();
            } else {
                h.bot_turn();
                if h.phase == Phase::Done { step = Step::Settled(0); }
            }
            if h.phase == Phase::Hand && h.current > cur {
                let s = h.seats[actor];
                assert!(h.current - cur >= min || s.stack == 0, "a short raise that wasn't all in");
            }
            if h.phase == Phase::Hand {
                assert_eq!(total(&h), before + topup as u64 + (h.bots_in - bots_in) - (h.bots_out - bots_out));
                assert!(h.seats.iter().all(|s| s.bet <= h.current));
            }
        }
        assert_eq!(h.phase, Phase::Done);
        assert_eq!(total(&h), before + topup as u64 + (h.bots_in - bots_in) - (h.bots_out - bots_out), "chips conserved");
    }
}

#[test]
fn hands_conserve_chips_and_stay_legal() { fuzz(1500, 9); }

#[test]
#[ignore = "under a second with rustc -O, a minute without: run with --ignored"]
fn twenty_thousand_hands() { fuzz(20_000, 10); }

#[test]
fn walking_away_mid_hand_folds_and_cashes_out() {
    let mut s = Session::new(Holdem::new(&LOW, 4));
    s.game.trials = 4;
    let mut h = SimHost::new(10_000);
    sit(&mut s, &mut h);
    // Buy in for $500 (five $100 chips), then deal.
    frame(&mut s, &mut h, true, &[Nav::Down, Nav::Right]);
    frame(&mut s, &mut h, true, &[Nav::Up]);
    for _ in 0..5 { frame(&mut s, &mut h, true, &[Nav::Select]); }
    assert_eq!(s.slip.amount(0), 500);
    frame(&mut s, &mut h, true, &[Nav::Down, Nav::Down, Nav::Select]);
    assert_eq!(h.chips, 9_500);
    assert!(s.in_round());
    // Let the bots act until it's the player's turn or the hand ends.
    for _ in 0..200 { h.now += 300; frame(&mut s, &mut h, true, &[]); }
    // Walk away: the hand finishes at once (the player folds) and the stack comes
    // back. A copy of the table, finished the same way, says what that stack is.
    let mut copy = s.game.clone();
    let in_hand = copy.finish_now().is_some();
    let expect = copy.cash_out();
    frame(&mut s, &mut h, false, &[]);
    assert!(!s.in_round());
    assert_eq!(s.game.held(), 0);
    assert_eq!(h.chips, 9_500 + expect as i64, "in a hand: {in_hand}");
}

#[test]
fn every_dollar_is_accounted_for() {
    let mut g = Holdem::new(&HIGH, 6);
    g.trials = 4;
    let r = conserve(&mut g, 600, 7);
    assert!(r.rounds > 100, "{}", r.rounds);
}

// ---- Bots -----------------------------------------------------------------------------

#[test]
fn chen_scores() {
    assert_eq!(chen(two("As Ad")), 20);
    assert_eq!(chen(two("As Ks")), 12);
    assert_eq!(chen(two("2s 2d")), 5);
    assert_eq!(chen(two("7c 2d")), -1);
    assert_eq!(chen(two("Jh 10h")), 9);
}

#[test]
fn equity_is_about_right() {
    let mut r = Rng::new(1, 2);
    let aa = equity(two("As Ad"), &[], 1, 4000, &mut r);
    assert!((aa - 0.85).abs() < 0.025, "{aa}");
    let nuts = equity(two("10s 3c"), &cards("As Ks Qs Js 2d"), 3, 200, &mut r);
    assert_eq!(nuts, 1.0);
}

fn view<'a>(c: [Card; 2], board: &'a [Card], to_call: u32, current: u32) -> View<'a> {
    View { cards: c, board, pot: 60 + to_call, to_call, current, min_to: current + 20, max_to: 1000, big: 10, opponents: 2, can_raise: true }
}

#[test]
fn the_rock_folds_rags_and_everyone_calls_with_the_nuts() {
    let mut r = Rng::new(3, 4);
    for _ in 0..50 { assert_eq!(decide(Style::Rock, &view(two("7c 2d"), &[], 30, 30), 50, &mut r), Move::Fold); }
    let board = cards("As Ks Qs Js 2d");
    for style in Style::ALL {
        for _ in 0..30 {
            let m = decide(style, &view(two("10s 3c"), &board, 200, 200), 50, &mut r);
            assert!(m == Move::Call || matches!(m, Move::RaiseTo(_)), "{style:?} {m:?}");
        }
    }
}

#[test]
fn nobody_folds_for_the_last_chips_when_the_middle_is_full() {
    let mut r = Rng::new(3, 9);
    // 25,000 left, 1,125,000 in the middle: the champion sees it through with anything
    let v = View { cards: two("7c 2d"), board: &[], pot: 45, to_call: 15, current: 30, min_to: 60, max_to: 16, big: 30, opponents: 1, can_raise: false };
    let k = Knows { duel: true, late: false, read: super::tour::Read::default(), raised: false };
    for _ in 0..40 { assert_eq!(champ(&v, &k, 60, &mut r), Move::Call); assert_eq!(decide(Style::Rock, &v, 60, &mut r), Move::Call); }
}

#[test]
#[ignore = "timing: run with rustc -O and --ignored"]
fn a_bot_decides_in_under_two_milliseconds() {
    let mut r = Rng::new(5, 6);
    let board = cards("9h 4c Kd");
    let v = View { opponents: 5, ..view(two("Qh Jh"), &board, 40, 40) };
    let t = std::time::Instant::now();
    for _ in 0..100 { decide(Style::Tight, &v, DEFAULT_TRIALS, &mut r); }
    let each = t.elapsed() / 100;
    println!("a decision takes {each:?}");
    assert!(each < std::time::Duration::from_millis(2));
}

#[test]
fn empty_chairs_get_no_cards_and_no_blinds_and_the_first_seat_can_play_by_itself() {
    let mut host = SimHost::new(0);
    for away in [0b000100u8, 0b101000, 0b011110] {
        let mut h = Holdem::new(&LOW, away as u64 + 7);
        h.trials = 20;
        h.away = away;
        h.alone = true;
        let mut slip = BetSlip::default();
        let _ = slip.add(&LOW.spots[0], LOW.min_buy, h.limits());
        h.start(&slip);
        let mut now = 0;
        for hand in 0..30 {
            assert!((1..SEATS).all(|i| away >> i & 1 == 0 || h.seats[i].folded && h.seats[i].stack == 0), "hand {hand}");
            assert!(h.seats[1..].iter().enumerate().any(|(i, s)| away >> (i + 1) & 1 == 0 && s.stack + s.put_in > 0));
            let mut guard = 0;
            while h.phase == Phase::Hand && guard < 20_000 { now += 400; h.advance(&mut host, now); guard += 1; }
            assert!(h.phase == Phase::Done, "hand {hand} never ends");
            assert!((1..SEATS).all(|i| away >> i & 1 == 0 || h.seats[i].won == 0));
            if h.seats[PLAYER].stack < LOW.big { let mut s = BetSlip::default(); let _ = s.add(&LOW.spots[0], LOW.min_buy, h.limits()); h.start(&s); } else { h.start(&BetSlip::default()); }
        }
    }
}

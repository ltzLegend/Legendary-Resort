use super::*;
use crate::testkit::*;
use std::collections::HashMap;

enum Next { Done(f64), State(usize) }

/// Money handed back per dollar staked, per decision: from this puck and layout, the
/// rules are played over all 36 rolls from every reachable state until a roll pays
/// something or changes what rides (a decision). A win on a bet that stays up counts its
/// stake as handed back. Solved by value iteration, exact to far below the tolerance.
fn value(point: Option<u8>, bets: Layout) -> f64 {
    let stake = bets.total() as f64;
    let mut index: HashMap<(Option<u8>, Layout), usize> = HashMap::from([((point, bets), 0)]);
    let mut states = vec![(point, bets)];
    let mut trans: Vec<Vec<Next>> = vec![];
    let mut k = 0;
    while k < states.len() {
        let (p, l) = states[k];
        let mut row = vec![];
        for r in Roll::all() {
            let mut c = Craps::new(1);
            c.point = p;
            c.bets = l;
            let back = c.apply(r);
            let held = c.bets.total();
            if back > 0 || held != l.total() {
                row.push(Next::Done((back + held) as f64));
            } else {
                let key = (c.point, c.bets);
                let id = *index.entry(key).or_insert_with(|| { states.push(key); states.len() - 1 });
                row.push(Next::State(id));
            }
        }
        trans.push(row);
        k += 1;
    }
    let mut v = vec![0.0; states.len()];
    for _ in 0..3000 {
        v = trans.iter().map(|row| row.iter().map(|n| match n { Next::Done(x) => *x, Next::State(j) => v[*j] }).sum::<f64>() / 36.).collect();
    }
    v[0] / stake
}

fn edge(point: Option<u8>, bets: Layout) -> f64 { 1. - value(point, bets) }
fn lay(f: impl FnOnce(&mut Layout)) -> Layout { let mut l = Layout::default(); f(&mut l); l }

#[test]
fn every_bet_has_its_published_house_edge() {
    let cases: [(&str, Option<u8>, Layout, f64); 16] = [
        ("pass", None, lay(|l| l.pass = 10), 7. / 495.),
        ("don't pass", None, lay(|l| l.dont = 10), 3. / 220.),
        ("come", Some(6), lay(|l| l.come = 10), 7. / 495.),
        ("don't come", Some(6), lay(|l| l.dont_come = 10), 3. / 220.),
        ("place 6", Some(4), lay(|l| l.place[2] = 6), 1. / 66.),
        ("place 5", Some(4), lay(|l| l.place[1] = 10), 1. / 25.),
        ("place 4", Some(6), lay(|l| l.place[0] = 10), 1. / 15.),
        ("field", None, lay(|l| l.field = 10), 1. / 36.),
        ("hard 6", None, lay(|l| l.hard[1] = 10), 1. / 11.),
        ("hard 4", Some(5), lay(|l| l.hard[0] = 10), 1. / 9.),
        ("any seven", None, lay(|l| l.any_seven = 10), 1. / 6.),
        ("any craps", None, lay(|l| l.any_craps = 10), 1. / 9.),
        ("yo", None, lay(|l| l.yo = 10), 1. / 9.),
        ("aces", None, lay(|l| l.aces = 10), 5. / 36.),
        ("twelve", None, lay(|l| l.twelve = 10), 5. / 36.),
        // Pass and don't pass always decide on the same roll, so together they measure as
        // the average. (Bets decided on different rolls can't be mixed in this measure.)
        ("both sides of the line", None, lay(|l| { l.pass = 10; l.dont = 10; }), (7. / 495. + 3. / 220.) / 2.),
    ];
    for (name, p, l, want) in cases {
        let got = edge(p, l);
        assert!((got - want).abs() < 1e-9, "{name}: edge {got}, published {want}");
    }
}

#[test]
fn odds_are_free_of_any_edge() {
    for p in NUMBERS {
        let i = NUMBERS.iter().position(|&n| n == p).unwrap();
        let other = if p == 8 { 6 } else { 8 };
        for (name, point, l) in [
            ("pass odds", Some(p), lay(|l| l.pass_odds = 30)),
            ("lay odds", Some(p), lay(|l| l.lay = 30)),
            ("come odds", Some(other), lay(|l| l.come_odds[i] = 30)),
            ("don't come lay", Some(other), lay(|l| l.dc_lay[i] = 30)),
        ] {
            assert!(edge(point, l).abs() < 1e-9, "{name} on {p}: {}", edge(point, l));
        }
    }
}

fn roll(c: &mut Craps, a: u8, b: u8) -> u32 { let r = Roll::new(a, b); c.apply(r) }

#[test]
fn the_puck_and_the_line() {
    let mut c = Craps::new(1);
    c.bets.pass = 10;
    c.bets.dont = 10;
    assert_eq!(roll(&mut c, 3, 4), 20); // natural: pass paid, don't lost
    assert_eq!((c.point, c.event()), (None, Event::Natural));
    c.bets.pass = 10;
    c.bets.dont = 10;
    assert_eq!(roll(&mut c, 6, 6), 10); // twelve: pass lost, don't pushed
    c.bets.pass = 10;
    assert_eq!(roll(&mut c, 4, 2), 0);
    assert_eq!((c.point, c.event()), (Some(6), Event::PointSet(6)));
    c.bets.pass_odds = 50;
    assert_eq!(roll(&mut c, 3, 3), 20 + 50 + 60); // point made: odds pay 6:5
    assert_eq!((c.point, c.event(), c.bets.total()), (None, Event::PointMade(6), 0));
    c.bets.dont = 10;
    roll(&mut c, 5, 4);
    c.bets.lay = 60;
    assert_eq!(roll(&mut c, 6, 1), 20 + 60 + 40); // seven out: lay 60 on 9 wins 40
    assert_eq!((c.point, c.event()), (None, Event::SevenOut));
}

#[test]
fn come_bets_travel_and_their_odds_are_off_on_the_come_out() {
    let mut c = Craps::new(1);
    c.point = Some(4);
    c.bets.come = 10;
    roll(&mut c, 5, 4); // the come bet goes to 9
    assert_eq!((c.bets.come, c.bets.come_on[4]), (0, 10));
    c.bets.come_odds[4] = 20;
    roll(&mut c, 2, 2); // point made; puck off
    assert_eq!(c.point, None);
    assert_eq!(roll(&mut c, 3, 4), 20); // come-out seven: the come bet loses, its odds come back
    assert_eq!(c.bets.total(), 0);
    c.point = Some(4);
    c.bets.come_on[4] = 10;
    c.bets.come_odds[4] = 20;
    assert_eq!(roll(&mut c, 6, 3), 20 + 50); // nine: flat 1:1, odds 3:2
}

#[test]
fn place_bets_and_hardways_stay_up_and_one_roll_bets_come_down() {
    let mut c = Craps::new(1);
    c.point = Some(5);
    c.bets.place = [10, 10, 12, 12, 10, 10];
    c.bets.hard = [10, 10, 10, 10];
    c.bets.field = 10;
    c.bets.aces = 5;
    assert_eq!(roll(&mut c, 3, 3), 14 + 90); // place 6 pays 7:6 on 12, hard 6 pays 9:1; field and aces lose
    assert_eq!(c.bets.place, [10, 10, 12, 12, 10, 10]);
    assert_eq!(c.bets.hard, [10, 10, 10, 10]);
    assert_eq!((c.bets.field, c.bets.aces), (0, 0));
    assert_eq!(roll(&mut c, 5, 3), 14); // easy 8: place 8 pays, hard 8 loses
    assert_eq!(c.bets.hard, [10, 10, 0, 10]);
    c.bets.field = 10;
    assert_eq!(roll(&mut c, 1, 1), 30); // field 2 pays 2:1; the hard 4 is untouched
    c.bets.field = 10;
    assert_eq!(roll(&mut c, 6, 6), 40); // field 12 pays 3:1
    assert_eq!(roll(&mut c, 4, 3), 0); // seven out takes the rest
    assert_eq!(c.bets.total(), 0);
    // Off on the come-out: place bets don't move.
    c.bets.place[0] = 10;
    roll(&mut c, 2, 2);
    assert_eq!((c.bets.place[0], c.point), (10, Some(4)));
}

#[test]
fn odds_limits_follow_the_point() {
    let mut c = Craps::new(1);
    c.bets.pass = 10;
    c.bets.dont = 10;
    assert!(!c.spot_open(PASS_ODDS) && c.spot_open(PASS) && !c.spot_open(COME));
    for (n, max) in [(4, 30), (5, 40), (6, 50), (8, 50), (9, 40), (10, 30)] {
        c.point = Some(n);
        assert!(c.spot_open(PASS_ODDS) && !c.spot_open(PASS) && c.spot_open(COME));
        assert_eq!(c.spot_max(&SPOTS[PASS_ODDS as usize]), max, "on {n}");
        assert_eq!(c.spot_max(&SPOTS[LAY_ODDS as usize]), 60);
    }
    c.bets.pass_odds = 20;
    assert_eq!(c.spot_max(&SPOTS[PASS_ODDS as usize]), 10); // 3x on 10, 20 already riding
    let mut s = BetSlip::default();
    s.add(&SPOTS[PASS_ODDS as usize], 20, LIMITS).unwrap();
    assert_eq!(c.check(&s), Err(SlipError::SpotMax));
    assert_eq!(c.pays(&SPOTS[PASS_ODDS as usize]), Some(Odds { num: 2, den: 1 }));
    assert_eq!(c.pays(&SPOTS[LAY_ODDS as usize]), Some(Odds { num: 1, den: 2 }));
}

#[test]
fn taking_down_and_cashing_out() {
    let mut c = Craps::new(3);
    c.point = Some(6);
    c.bets.pass = 10;
    c.bets.pass_odds = 50;
    c.bets.place = [10, 0, 12, 0, 0, 0];
    c.bets.hard[1] = 5;
    let mut a = Actions::default();
    c.table_actions(&mut a);
    let labels: Vec<_> = (0..a.len()).map(|i| text(a.label(i))).collect();
    assert_eq!(labels, ["Take down place bets $22", "Take down hardways $5", "Take down odds $50"]);
    assert_eq!(c.table_act(1), 5);
    assert_eq!(c.held(), 10 + 50 + 22);
    // Leaving: odds and place come back; the pass line is rolled out to a decision.
    let back = c.cash_out();
    assert!(back == 72 || back == 92, "{back}");
    assert_eq!((c.held(), c.point), (0, None));
}

#[test]
fn a_five_dollar_chip_makes_a_six_dollar_place_bet() {
    let mut s = Session::new(Craps::new(1));
    let mut h = SimHost::new(1000);
    sit(&mut s, &mut h);
    for _ in 0..4 { frame(&mut s, &mut h, true, &[Nav::Down]); }
    assert!(h.rows().iter().any(|r| r.starts_with(">Place 6  (pays 7:6)")), "{:?}", h.rows());
    frame(&mut s, &mut h, true, &[Nav::Select, Nav::Select]);
    assert_eq!(s.slip.amount(8), 12);
    frame(&mut s, &mut h, true, &[Nav::Left]);
    assert_eq!(s.slip.amount(8), 6);
}

#[test]
fn the_table_reads_out() {
    let mut c = Craps::new(1);
    c.point = Some(8);
    c.bets.pass = 10;
    c.bets.pass_odds = 50;
    c.bets.come_on[0] = 10;
    c.bets.come_odds[0] = 20;
    c.bets.place[2] = 12;
    c.record(Roll::new(5, 3));
    let mut l = Lines::default();
    c.describe(false, &mut l);
    let t: Vec<_> = l.as_slice().iter().map(text).collect();
    assert_eq!(t, ["Puck ON 8", "Rolls: 8", "Pass $10 odds $50", "Come 4:$10+$20", "Place 6:$12", "On the table $102"]);
    c.event = Event::PointSet(8);
    let mut r = LogLine::new();
    c.result(&mut r);
    assert_eq!(text(&r), "5-3 (8), the point is 8");
}

#[test]
fn every_dollar_is_accounted_for() {
    let r = conserve(&mut Craps::new(8), 20_000, 21);
    assert_eq!(r.rounds, 20_000);
    assert!(r.cash_outs > 50);
    assert!(r.rtp() > 0.85 && r.rtp() < 1.02, "{}", r.rtp());
}

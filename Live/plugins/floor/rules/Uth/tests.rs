use super::*;
use crate::testkit::*;

fn cards(s: &str) -> Vec<Card> {
    s.split_whitespace().map(|t| {
        let (r, su) = t.split_at(t.len() - 1);
        let r = match r { "A" => 1, "J" => 11, "Q" => 12, "K" => 13, n => n.parse().unwrap() };
        card(r, "shdc".find(su).unwrap() as u8)
    }).collect()
}

fn slip(ante: u32, trips: u32) -> BetSlip {
    let mut s = BetSlip::default();
    s.add(&SPOTS[0], ante, LIMITS).unwrap();
    if trips > 0 { s.add(&SPOTS[1], trips, LIMITS).unwrap(); }
    s
}

/// Deal `order` (player x2, dealer x2, board x5), play `moves`, and return the settled
/// total and what was staked.
fn play(order: &str, ante: u32, trips: u32, moves: &[u8]) -> (u32, u32, Uth) {
    let mut g = Uth::new(1);
    let mut bank = ChipBank { chips: 10_000 };
    g.stack(&cards(order));
    let s = slip(ante, trips);
    assert_eq!(g.stake(&s), 2 * ante + trips);
    let mut step = g.start(&s);
    for &m in moves { step = g.act(&mut bank, m).unwrap(); }
    let Step::Settled(back) = step else { panic!("not settled") };
    (back, g.staked(), g)
}

#[test]
fn a_flush_raised_four_times_before_the_flop() {
    // Ante 10, blind 10, play 40, trips 10: flush pays trips 6:1, play and ante 1:1, blind 3:2.
    let (back, staked, _) = play("Ah Kh 9c 9d Qh 7h 2h 3s 4c", 10, 10, &[BET4]);
    assert_eq!((back, staked), (70 + 80 + 20 + 25, 70));
}

#[test]
fn the_ante_pushes_when_the_dealer_does_not_qualify() {
    // Ace high beats queen high; no pair for the dealer.
    let (back, staked, g) = play("As Kd Qc Jd 2h 5s 8c 9d 3h", 10, 0, &[CHECK, CHECK, BET1]);
    assert!(!g.qualifies());
    assert_eq!((back, staked), (20 + 10 + 10, 30));
    // The dealer's king high beats queen high: the ante still pushes; play and blind lose.
    let (back, staked, _) = play("Qc 3d Kc 4d 2h 6s 8c 9d Js", 10, 0, &[CHECK, CHECK, BET1]);
    assert_eq!((back, staked), (10, 30));
}

#[test]
fn a_tie_pushes_everything_and_a_fold_keeps_only_trips() {
    let (back, staked, _) = play("Ac 2d Ad 3c Ks Kh Qs Qh Jc", 10, 0, &[CHECK, BET2]);
    assert_eq!((back, staked), (40, 40));
    let (back, staked, g) = play("7c 7d As Ad 7h 2c 9s Kd 4h", 10, 10, &[CHECK, CHECK, FOLD]);
    assert_eq!((back, staked), (40, 30));
    let mut r = LogLine::new();
    g.result(&mut r);
    assert_eq!(text(&r), "Folded; the dealer had Pair of aces");
}

#[test]
fn bets_come_at_the_right_time() {
    let mut g = Uth::new(2);
    let mut bank = ChipBank { chips: 10_000 };
    g.stack(&cards("Ah Kh 9c 9d Qh 7h 2h 3s 4c"));
    g.start(&slip(10, 0));
    let labels = |g: &Uth, bank: &mut ChipBank| {
        let mut a = Actions::default();
        g.actions(bank, &mut a);
        (0..a.len()).map(|i| text(a.label(i))).collect::<Vec<_>>()
    };
    assert_eq!(labels(&g, &mut bank), ["Check", "Bet 3x: $30", "Bet 4x: $40"]);
    assert_eq!(g.act(&mut bank, BET2), Err(Refusal::Unavailable));
    g.act(&mut bank, CHECK).unwrap();
    assert_eq!(labels(&g, &mut bank), ["Check", "Bet 2x: $20"]);
    let mut l = Lines::default();
    g.describe(true, &mut l);
    let t: Vec<_> = l.as_slice().iter().map(text).collect();
    assert_eq!(t, ["You: Ah Kh  (Flush, ace high)", "Board: Qh 7h 2h ? ?", "Dealer: ? ?", "Ante $10  Blind $10"]);
    g.act(&mut bank, CHECK).unwrap();
    assert_eq!(labels(&g, &mut bank), ["Bet 1x: $10", "Fold (lose ante and blind)"]);
    // Not enough cash for the bet: only the fold is offered.
    assert_eq!(labels(&g, &mut ChipBank { chips: 5 }), ["Fold (lose ante and blind)"]);
    assert_eq!(g.act(&mut ChipBank { chips: 5 }, BET1), Err(Refusal::Funds));
    // Walking away folds.
    assert_eq!(g.finish_now(), Some(0));
    assert_eq!(g.finish_now(), None);
}

#[test]
fn the_ante_must_be_there() {
    let g = Uth::new(1);
    let mut s = BetSlip::default();
    s.add(&SPOTS[1], 10, LIMITS).unwrap();
    assert_eq!(g.check(&s), Err(SlipError::BelowMin));
    assert_eq!(g.pays(&SPOTS[1]), None);
}

/// Best-of-seven classes over all 133,784,560 seven-card hands: the known counts.
const SEVEN: [(Class, u64); 9] = [
    (Class::HighCard, 23_294_460), (Class::Pair, 58_627_800), (Class::TwoPair, 31_433_400), (Class::Trips, 6_461_620),
    (Class::Straight, 6_180_020), (Class::Flush, 4_047_644), (Class::FullHouse, 3_473_184), (Class::Quads, 224_848),
    (Class::StraightFlush, 41_584),
];
const ROYALS: u64 = 4_324;

#[test]
fn trips_edge() {
    assert_eq!(SEVEN.iter().map(|s| s.1).sum::<u64>(), 133_784_560);
    // The counts agree with a sample of random hands.
    let mut r = Rng::new(5, 9);
    let mut deck: Vec<Card> = (0..52).map(|i| card(i % 13 + 1, i / 13)).collect();
    let n = 200_000;
    let mut seen = [0u64; 9];
    for _ in 0..n {
        for i in 0..7 { let j = i + r.below(52 - i as u32) as usize; deck.swap(i, j); }
        seen[best(&deck[..7]).class() as usize] += 1;
    }
    for (class, count) in SEVEN {
        let p = count as f64 / 133_784_560.;
        let sd = (n as f64 * p * (1. - p)).sqrt();
        assert!((seen[class as usize] as f64 - n as f64 * p).abs() < 5. * sd + 1., "{class:?}");
    }
    // Each class at its top card (the pay depends only on the class, and the royal).
    let pays = |v: Value| trips_odds(v).map_or(0., |o| 1. + o.num as f64 / o.den as f64);
    let at = |class: Class, top: u32| Value((class as u32) << 20 | top << 16);
    let mut back = ROYALS as f64 * pays(at(Class::StraightFlush, 14));
    for (class, count) in SEVEN {
        let count = if class == Class::StraightFlush { count - ROYALS } else { count };
        back += count as f64 * pays(at(class, 13));
    }
    let edge = 1. - back / 133_784_560.;
    assert!((edge - 0.034979).abs() < 1e-5, "{edge}");
}

/// The well-known simple strategy, which loses about 2.4% of the ante (perfect play 2.19%):
/// - before the flop, 4x with a pair of threes or better, any ace, a king with a five
///   or better suited or a ten or better, a queen with an eight suited or ten, or J-10
///   suited;
/// - on the flop, 2x with two pair or better, or a pair that uses a hole card (not twos);
/// - on the river, 1x with a pair that uses a hole card or better, or when fewer than
///   21 cards would give the dealer a better hand; else fold.
fn simple(g: &Uth) -> u8 {
    let [a, b] = { let r = g.player.map(high_rank); if r[0] >= r[1] { r } else { [r[1], r[0]] } };
    let suited = suit(g.player[0]) == suit(g.player[1]);
    match g.street {
        Street::Preflop => {
            let raise = (a == b && a >= 3) || a == 14
                || (a == 13 && (b >= 10 || (suited && b >= 5)))
                || (a == 12 && (b >= 10 || (suited && b >= 8)))
                || (a == 11 && b == 10 && suited);
            if raise { BET4 } else { CHECK }
        }
        Street::Flop => {
            let v = g.visible().unwrap();
            let hidden_pair = (a == b && a > 2) || g.board[..3].iter().any(|&c| high_rank(c) == a || high_rank(c) == b);
            if v.class() >= Class::TwoPair || hidden_pair { BET2 } else { CHECK }
        }
        _ => {
            let v = g.visible().unwrap();
            let board = rank5(&g.board);
            if v.class() > board.class() && v.class() >= Class::Pair { return BET1; }
            let seen: Vec<Card> = g.player.iter().chain(g.board.iter()).copied().collect();
            let outs = (0..52).map(|i| card(i % 13 + 1, i / 13)).filter(|c| !seen.contains(c)).filter(|&c| {
                let mut six = g.board.to_vec();
                six.push(c);
                best(&six) > v
            }).count();
            if outs < 21 { BET1 } else { FOLD }
        }
    }
}

#[test]
fn the_simple_strategy_loses_what_it_should() {
    let mut g = Uth::new(77);
    let mut bank = ChipBank { chips: 1 << 40 };
    let (mut staked, mut back) = (0u64, 0u64);
    let hands = 60_000;
    for _ in 0..hands {
        let s = slip(10, 0);
        bank.chips -= g.stake(&s) as i64;
        let mut step = g.start(&s);
        while step == Step::Continue { step = g.act(&mut bank, simple(&g)).unwrap(); }
        let Step::Settled(t) = step else { unreachable!() };
        bank.chips += t as i64;
        staked += g.staked() as u64;
        back += t as u64;
    }
    // About 0.02 of the ante either way at one standard deviation.
    let ante_edge = (staked as f64 - back as f64) / (hands as f64 * 10.);
    println!("simple strategy loses {ante_edge:.4} of the ante a hand");
    assert!(ante_edge > -0.04 && ante_edge < 0.09, "loses {ante_edge} of the ante a hand");
}

#[test]
fn every_dollar_is_accounted_for() {
    let r = conserve(&mut Uth::new(3), 20_000, 6);
    assert!(r.rtp() > 0.5 && r.rtp() < 1.1, "{}", r.rtp());
}

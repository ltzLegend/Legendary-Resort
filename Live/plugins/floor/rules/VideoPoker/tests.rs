use super::*;
use crate::testkit::*;

/// "As Kd 10h 2c 2s": rank then suit letter (s h d c).
fn hand(s: &str) -> Vec<Card> {
    s.split_whitespace().map(|t| {
        let (r, su) = t.split_at(t.len() - 1);
        let r = match r { "A" => 1, "J" => 11, "Q" => 12, "K" => 13, n => n.parse().unwrap() };
        card(r, "shdc".find(su).unwrap() as u8)
    }).collect()
}
fn five(s: &str) -> [Card; 5] { hand(s).try_into().unwrap() }
fn all_cards() -> Vec<Card> { (0..52).map(|i| card(i % 13 + 1, i / 13)).collect() }

#[test]
fn hands_under_each_set_of_rules() {
    let cases = [
        (Rules::Jacks, "As Ks Qs Js 10s", Royal),
        (Rules::Jacks, "9s Ks Qs Js 10s", StraightFlush),
        (Rules::Jacks, "Jh Jd 4c 7s 9s", JacksOrBetter),
        (Rules::Jacks, "10h 10d 4c 7s 9s", Nothing),
        (Rules::Jacks, "5h 5d 5c 5s 9s", Quads),
        (Rules::Jacks, "Ah 2d 3c 4s 5s", Straight),
        (Rules::DoubleDouble, "Ah Ad Ac As 3s", FourAcesKicker),
        (Rules::DoubleDouble, "Ah Ad Ac As 5s", FourAces),
        (Rules::DoubleDouble, "3h 3d 3c 3s As", FourLowKicker),
        (Rules::DoubleDouble, "3h 3d 3c 3s 2s", FourLowKicker),
        (Rules::DoubleDouble, "3h 3d 3c 3s 9s", FourLow),
        (Rules::DoubleDouble, "Kh Kd Kc Ks 2s", Quads),
        (Rules::Deuces, "As Ks Qs Js 10s", Royal),
        (Rules::Deuces, "2s 2h 2d 2c 9s", FourDeuces),
        (Rules::Deuces, "2s Ks Qs Js 10s", WildRoyal),
        (Rules::Deuces, "2h Kd Kc Ks 2s", FiveKind),
        (Rules::Deuces, "2h 3c 4c 5c 6c", StraightFlush),
        (Rules::Deuces, "2h Ac 3c 5c 2d", StraightFlush),
        (Rules::Deuces, "2h 9d 9c 4s 4h", FullHouse),
        (Rules::Deuces, "2h 9d 7c 4s 4h", Trips),
        (Rules::Deuces, "2h Ad 3c 4s 5h", Straight),
        (Rules::Deuces, "Kh Kd 7c 7s 4h", Nothing),
        (Rules::Deuces, "2h Jd 7c 9s 4h", Nothing),
    ];
    for (rules, h, want) in cases { assert_eq!(evaluate(rules, &five(h)), want, "{h} under {rules:?}"); }
}

/// Every deal of 5 cards, counted by hand: the known figures.
fn deal_counts(rules: Rules) -> [u32; HANDS] {
    let d = all_cards();
    let mut n = [0; HANDS];
    for a in 0..52 { for b in a + 1..52 { for c in b + 1..52 { for e in c + 1..52 { for f in e + 1..52 {
        n[evaluate(rules, &[d[a], d[b], d[c], d[e], d[f]]) as usize] += 1;
    } } } } }
    n
}

#[test]
fn every_deal_counted_under_deuces_wild() {
    let n = deal_counts(Rules::Deuces);
    let want = [(Royal, 4), (FourDeuces, 48), (WildRoyal, 480), (FiveKind, 624), (StraightFlush, 2068), (Quads, 31_552),
                (FullHouse, 12_672), (Flush, 14_472), (Straight, 62_232), (Trips, 355_080), (Nothing, 2_119_728)];
    for (h, c) in want { assert_eq!(n[h as usize], c, "{h:?}"); }
}

#[test]
fn every_deal_counted_under_double_double_bonus() {
    let n = deal_counts(Rules::DoubleDouble);
    let want = [(FourAcesKicker, 12), (FourAces, 36), (FourLowKicker, 36), (FourLow, 108), (Quads, 432), (Royal, 4), (StraightFlush, 36),
                (JacksOrBetter, 337_920), (TwoPair, 123_552)];
    for (h, c) in want { assert_eq!(n[h as usize], c, "{h:?}"); }
}

/// Brute force: each deuce becomes every card in turn; the best pay wins.
fn brute_deuces(h: &[Card; 5]) -> u32 {
    let t = &DEUCES_WILD;
    let wild: Vec<usize> = (0..5).filter(|&i| rank(h[i]) == 2).collect();
    if wild.len() == 4 { return t.pays[FourDeuces as usize]; }
    if wild.is_empty() && rank5(h).is_royal() { return t.pays[Royal as usize]; }
    let deck = all_cards();
    let mut best = 0;
    let mut pick = vec![0usize; wild.len()];
    loop {
        let mut x = *h;
        for (k, &i) in wild.iter().enumerate() { x[i] = deck[pick[k]]; }
        let mut counts = [0u8; 15];
        for &c in &x { counts[high_rank(c) as usize] += 1; }
        let hand = if counts.contains(&5) { FiveKind } else {
            let v = rank5(&x);
            match v.class() {
                Class::StraightFlush if v.is_royal() => if wild.is_empty() { Royal } else { WildRoyal },
                Class::StraightFlush => StraightFlush,
                Class::Quads => Quads, Class::FullHouse => FullHouse, Class::Flush => Flush,
                Class::Straight => Straight, Class::Trips => Trips, _ => Nothing,
            }
        };
        best = best.max(t.pays[hand as usize]);
        let mut k = 0;
        while k < pick.len() { pick[k] += 1; if pick[k] < 52 { break; } pick[k] = 0; k += 1; }
        if k == pick.len() { break; }
    }
    best
}

#[test]
fn deuces_wild_ranks_as_brute_force_substitution_does() {
    let mut r = Rng::new(17, 3);
    let deck = all_cards();
    let deuces: Vec<Card> = deck.iter().copied().filter(|&c| rank(c) == 2).collect();
    let others: Vec<Card> = deck.iter().copied().filter(|&c| rank(c) != 2).collect();
    for (wild, trials) in [(0, 3000), (1, 3000), (2, 600), (3, 20)] {
        for _ in 0..trials {
            let mut d = deuces.clone();
            let mut o = others.clone();
            r.shuffle(&mut d);
            r.shuffle(&mut o);
            let mut h = [0; 5];
            for i in 0..5 { h[i] = if i < wild { d[i] } else { o[i] }; }
            let got = DEUCES_WILD.pays[evaluate(Rules::Deuces, &h) as usize];
            assert_eq!(got, brute_deuces(&h), "{:?} {:?}", h, evaluate(Rules::Deuces, &h));
        }
    }
}

/// The exact return of a paytable with perfect play at 5 coins.
///
/// For every subset S of up to five cards, T[S] sums the pays of all 5-card hands that
/// contain S. Holding H from a deal D and drawing from the other 47 cards, the hands
/// that can come are those containing H and none of D's other cards: by
/// inclusion-exclusion their pay is the sum over H <= S <= D of (-1)^|S-H| T[S].
fn optimal_return(t: &Paytable) -> f64 {
    let mut c = [[0u64; 6]; 53];
    for n in 0..53 { c[n][0] = 1; for k in 1..6 { if n > 0 { c[n][k] = c[n - 1][k - 1] + c[n - 1][k]; } } }
    let mut off = [0usize; 6];
    for k in 1..6 { off[k] = off[k - 1] + c[52][k - 1] as usize; }
    let index = |s: &[usize]| off[s.len()] + s.iter().enumerate().map(|(i, &x)| c[x][i + 1] as usize).sum::<usize>();
    let deck = all_cards();
    let mut total = vec![0f64; off[5] + c[52][5] as usize];
    let mut sub = [0usize; 5];
    let each = |f: &mut dyn FnMut([usize; 5])| {
        for a in 0..52 { for b in a + 1..52 { for d in b + 1..52 { for e in d + 1..52 { for g in e + 1..52 { f([a, b, d, e, g]); } } } } }
    };
    each(&mut |h| {
        let pay = t.pay(evaluate(t.rules, &h.map(|i| deck[i])), MAX_COINS) as f64;
        for mask in 0..32u32 {
            let mut n = 0;
            for i in 0..5 { if mask >> i & 1 == 1 { sub[n] = h[i]; n += 1; } }
            total[index(&sub[..n])] += pay;
        }
    });
    let mut sum = 0f64;
    each(&mut |h| {
        let mut g = [0f64; 32];
        for mask in 0..32u32 {
            let mut n = 0;
            for i in 0..5 { if mask >> i & 1 == 1 { sub[n] = h[i]; n += 1; } }
            g[mask as usize] = total[index(&sub[..n])];
        }
        for bit in 0..5 { for mask in 0..32 { if mask >> bit & 1 == 0 { g[mask] -= g[mask | 1 << bit]; } } }
        let best = (0..32).map(|m: usize| g[m] / c[47][5 - m.count_ones() as usize] as f64).fold(0., f64::max);
        sum += best;
    });
    sum / c[52][5] as f64 / MAX_COINS as f64
}

#[test]
#[ignore = "a few seconds with rustc -O, minutes without: run with --ignored"]
fn optimal_play_returns() {
    for t in [&JACKS_8_5, &JACKS_9_6, &DOUBLE_DOUBLE, &DEUCES_WILD] {
        let r = optimal_return(t);
        println!("{}: {:.6}", String::from_utf8_lossy(t.name), r);
        assert!((r * 10_000. - t.return_bp as f64).abs() < 0.5, "{}: {r}", String::from_utf8_lossy(t.name));
    }
}

static TEST_JACKS: Machine = machine(&JACKS_8_5, 1);
static TEST_DDB: Machine = machine(&DOUBLE_DOUBLE, 5);

#[test]
fn hold_and_draw() {
    let mut g = VideoPoker::new(&TEST_JACKS, 1);
    let mut bank = ChipBank { chips: 100 };
    let mut slip = BetSlip::default();
    slip.add(&TEST_JACKS.spots[0], 5, g.limits()).unwrap();
    g.stack(&hand("Jh 4c Jd 9s 2s 3d Js 7h"));
    assert_eq!(g.start(&slip), Step::Continue);
    let mut a = Actions::default();
    g.actions(&mut bank, &mut a);
    assert_eq!(text(a.label(0)), "Hold Jh");
    assert_eq!(text(a.label(5)), "Draw");
    assert_eq!(g.act(&mut bank, 0), Ok(Step::Continue));
    assert_eq!(g.act(&mut bank, 2), Ok(Step::Continue));
    let mut a = Actions::default();
    g.actions(&mut bank, &mut a);
    assert_eq!(text(a.label(2)), "HELD Jd (release)");
    let mut l = Lines::default();
    g.describe(true, &mut l);
    let t: Vec<_> = l.as_slice().iter().map(text).collect();
    assert_eq!(t[..4], ["Jacks or Better 8/5, $1 a coin", "Jh 4c Jd 9s 2s", "Held: 1 3", "Dealt: Jacks or better"]);
    assert_eq!(t[4], "Royal flush 250 (800 at 5 coins)  Str flush 50  4 of a kind 25  Full house 8  Flush 5");
    // Three drawn: 3d, Js, 7h. Three jacks pay 3 a coin.
    assert_eq!(g.act(&mut bank, DRAW), Ok(Step::Settled(15)));
    let mut r = LogLine::new();
    g.result(&mut r);
    assert_eq!(text(&r), "Jh 3d Jd Js 7h: Three of a kind, pays $15");
    assert_eq!(g.act(&mut bank, DRAW), Err(Refusal::Unavailable));
}

#[test]
fn a_royal_pays_800_a_coin_only_at_five_coins() {
    for (coins, pay) in [(4, 4 * 250 * 5), (5, 5 * 800 * 5)] {
        let mut g = VideoPoker::new(&TEST_DDB, 1);
        let mut slip = BetSlip::default();
        slip.add(&TEST_DDB.spots[0], coins * 5, g.limits()).unwrap();
        g.stack(&hand("As Ks Qs Js 10s"));
        g.start(&slip);
        for i in 0..5 { g.act(&mut ChipBank { chips: 0 }, i).unwrap(); }
        assert_eq!(g.act(&mut ChipBank { chips: 0 }, DRAW), Ok(Step::Settled(pay)));
    }
}

#[test]
fn walking_away_draws_to_the_holds() {
    let mut g = VideoPoker::new(&TEST_JACKS, 1);
    let mut slip = BetSlip::default();
    slip.add(&TEST_JACKS.spots[0], 1, g.limits()).unwrap();
    g.stack(&hand("Ah Ad 4c 9s 2s 3d 5s 7h"));
    g.start(&slip);
    g.act(&mut ChipBank { chips: 0 }, 0).unwrap();
    g.act(&mut ChipBank { chips: 0 }, 1).unwrap();
    assert_eq!(g.finish_now(), Some(1));
    assert_eq!(g.finish_now(), None);
}

#[test]
fn every_dollar_is_accounted_for() {
    for m in [&TEST_JACKS, &TEST_DDB] {
        // Random holds play badly: the check is the money, not the return.
        let r = conserve(&mut VideoPoker::new(m, 9), 20_000, 4);
        assert!(r.rtp() > 0.1 && r.rtp() < 1.2, "{}", r.rtp());
    }
}

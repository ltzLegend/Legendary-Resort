use super::*;
use crate::testkit::conserve;

fn slip(bets: &[(u8, u32)]) -> BetSlip {
    let mut s = BetSlip::default();
    for &(id, a) in bets { s.add(&SPOTS[id as usize], a, LIMITS).unwrap(); }
    s
}

#[test]
fn the_wheel_holds_every_pocket_once_and_alternates_colours() {
    let mut seen = [false; POCKETS];
    for &p in &WHEEL { assert!(!seen[p as usize]); seen[p as usize] = true; }
    assert_eq!(WHEEL[19], DOUBLE_ZERO);
    let colours: Vec<bool> = WHEEL.iter().filter(|&&p| !is_zero(p)).map(|&p| is_red(p)).collect();
    let expect: Vec<bool> = [false, true].repeat(9).into_iter().chain([true, false].repeat(9)).collect();
    assert_eq!(colours, expect);
}

#[test]
fn spots_cover_the_right_pockets_and_pay_the_right_odds() {
    assert_eq!(SPOTS.len(), SPOT_COUNT);
    for (i, s) in SPOTS.iter().enumerate() {
        assert_eq!(s.id as usize, i);
        let n = mask(s.id).count_ones();
        if s.id == SPOT_TOP_LINE { assert_eq!((n, s.odds.num), (5, 6)); }
        else { assert_eq!(s.odds.num, 36 / n - 1, "{:?}", core::str::from_utf8(s.label)); }
        assert_eq!(s.odds.den, 1);
    }
    assert_eq!(mask(SPOT_RED) & mask(SPOT_BLACK), 0);
    assert_eq!(mask(SPOT_RED) | mask(SPOT_BLACK) | mask(SPOT_ZERO) | mask(SPOT_DOUBLE_ZERO), (1 << 38) - 1);
    assert_eq!(mask(SPOT_COLUMN), (0..12).map(|k| 1u64 << (1 + 3 * k)).sum::<u64>());
    assert_eq!(mask(SPOT_DOZEN + 2), (25..=36).map(|p| 1u64 << p).sum::<u64>());
    assert_eq!(mask(SPOT_STRAIGHT + 16), 1 << 17);
    assert_eq!(SPOTS[(SPOT_STRAIGHT + 16) as usize].label, b"17");
}

#[test]
fn every_bet_has_the_house_edge_of_a_double_zero_wheel() {
    // Exact: stake 1 on each pocket in turn. All bets lose 2/38 except the top line, 3/38.
    for s in &SPOTS {
        let back: u32 = (0..POCKETS as u8).map(|p| if mask(s.id) & (1 << p) != 0 { 1 + s.odds.num } else { 0 }).sum();
        let lost = 38 - back as i32;
        assert_eq!(lost, if s.id == SPOT_TOP_LINE { 3 } else { 2 }, "{:?}", core::str::from_utf8(s.label));
    }
}

#[test]
fn bets_settle_on_the_pocket() {
    let mut g = Roulette::new(1);
    let s = slip(&[(SPOT_RED, 20), (SPOT_STRAIGHT + 16, 5), (SPOT_DOZEN + 1, 10), (SPOT_ZERO, 5)]);
    // 17 black, second dozen: the straight pays 175 + 5 back, the dozen 20 + 10 back.
    assert_eq!(g.settle_on(&s, 17), 180 + 30);
    assert_eq!(g.net(), 210 - 40);
    assert_eq!(g.settle_on(&s, 0), 180);
    assert_eq!(g.settle_on(&s, DOUBLE_ZERO), 0);
    assert_eq!(g.settle_on(&s, 3), 40);
    let mut l = LogLine::new();
    g.result(&mut l);
    assert_eq!(l.bytes(), b"3 Red");
    let mut lines = Lines::default();
    g.describe(false, &mut lines);
    assert_eq!(crate::testkit::text(&lines.as_slice()[0]), "Last: 3r 00 0 17b");
    let mut hidden = Lines::default();
    g.describe(true, &mut hidden);
    let t: Vec<_> = hidden.as_slice().iter().map(crate::testkit::text).collect();
    assert_eq!(t, ["The ball is spinning...", "Last: 00 0 17b"]);
}

#[test]
fn the_wheel_is_fair() {
    let mut g = Roulette::new(38);
    let mut counts = [0u32; POCKETS];
    let n = 380_000;
    for _ in 0..n { counts[g.spin() as usize] += 1; }
    // Chi-squared with 37 degrees of freedom: 99.9% of fair wheels score under 69.3.
    let e = n as f64 / 38.;
    let chi: f64 = counts.iter().map(|&c| (c as f64 - e).powi(2) / e).sum();
    assert!(chi < 69.3, "chi-squared {chi}");
    assert_eq!(g.history().len(), HISTORY);
    assert_eq!(g.history()[0], g.last());
    assert_eq!(WHEEL[g.wheel_index()], g.last());
}

#[test]
fn every_dollar_is_accounted_for() {
    let r = conserve(&mut Roulette::new(9), 30_000, 13);
    assert_eq!(r.rounds, 30_000);
    assert!((r.rtp() - 0.947).abs() < 0.03, "{}", r.rtp());
}

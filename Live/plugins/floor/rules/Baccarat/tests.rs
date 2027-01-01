use super::*;
use crate::testkit::conserve;

fn parse(rank: &str) -> u8 {
    match rank { "A" => 1, "T" => 10, "J" => 11, "Q" => 12, "K" => 13, n => n.parse().unwrap() }
}
/// Cards in dealing order: Player, Banker, Player, Banker, then any third cards.
fn stacked(order: &str) -> Baccarat {
    let mut g = Baccarat::new(1);
    let cards: Vec<Card> = order.split(' ').enumerate().map(|(i, r)| card(parse(r), (i % 4) as u8)).collect();
    g.shoe.stack(&cards, card(13, 0));
    g
}

fn slip(bets: &[(u8, u32)]) -> BetSlip {
    let mut s = BetSlip::default();
    for &(id, a) in bets { s.add(&SPOTS[id as usize], a, LIMITS).unwrap(); }
    s
}

#[test]
fn points_and_totals() {
    assert_eq!([1, 9, 10, 11, 12, 13].map(|r| points(card(r, 0))), [1, 9, 0, 0, 0, 0]);
    assert_eq!(total(&[card(7, 0), card(8, 1)]), 5);
    assert_eq!(total(&[card(13, 0), card(9, 1), card(9, 2)]), 8);
}

#[test]
fn the_banker_third_card_rule_matches_the_published_chart() {
    // Rows: banker total 0-7. Columns: no third card, then player's third card 0-9.
    // D = draws, S = stands. The standard punto banco tableau.
    const CHART: [&str; 8] = [
        "D DDDDDDDDDD",
        "D DDDDDDDDDD",
        "D DDDDDDDDDD",
        "D DDDDDDDDSD",
        "D SSDDDDDDSS",
        "D SSSSDDDDSS",
        "S SSSSSSDDSS",
        "S SSSSSSSSSS",
    ];
    for (b, row) in CHART.iter().enumerate() {
        let row: Vec<char> = row.chars().filter(|c| *c != ' ').collect();
        assert_eq!(banker_draws(b as u32, None), row[0] == 'D', "banker {b}, player stood");
        for t in 0..10 {
            assert_eq!(banker_draws(b as u32, Some(t)), row[1 + t as usize] == 'D', "banker {b}, player third {t}");
        }
    }
    assert!(!banker_draws(8, None) && !banker_draws(9, Some(0)));
}

#[test]
fn naturals_stop_the_draw() {
    let mut g = stacked("4 2 4 3"); // player 8, banker 5
    assert_eq!(g.coup(), Winner::Player);
    assert_eq!((g.player().len(), g.banker().len()), (2, 2));
    let mut g = stacked("A 9 2 K"); // player 3, banker natural 9
    assert_eq!(g.coup(), Winner::Banker);
    assert_eq!(g.player().len(), 2);
}

#[test]
fn player_draws_on_five_and_stands_on_six() {
    let mut g = stacked("3 K 2 5 9 4"); // player 5 draws 9 -> 4; banker 5 vs third 9 stands
    assert_eq!(g.coup(), Winner::Banker);
    assert_eq!((g.player().len(), g.banker().len()), (3, 2));
    let mut g = stacked("3 K 3 4 2"); // player 6 stands; banker 4 draws 2 -> 6
    assert_eq!(g.coup(), Winner::Tie);
    assert_eq!((g.player().len(), g.banker().len()), (2, 3));
}

#[test]
fn bets_pay_by_the_house_rules() {
    // Player 8 beats banker 5.
    let mut g = stacked("4 2 4 3");
    let s = slip(&[(PLAYER, 100), (BANKER, 40), (TIE, 10)]);
    assert_eq!(g.start(&s), Step::Settled(200));
    assert_eq!(g.net(), 50);
    // Banker wins: 19:20 on 40 is 38.
    let mut g = stacked("A 9 2 K");
    assert_eq!(g.start(&slip(&[(BANKER, 40)])), Step::Settled(78));
    // A tie: tie pays 8:1, player and banker stakes come back.
    let mut g = stacked("3 K 3 4 2");
    assert_eq!(g.start(&slip(&[(PLAYER, 20), (BANKER, 20), (TIE, 10)])), Step::Settled(20 + 20 + 90));
    let mut l = LogLine::new();
    g.result(&mut l);
    assert_eq!(l.bytes(), b"Tie 6-6");
    let mut lines = Lines::default();
    g.describe(false, &mut lines);
    let t: Vec<_> = lines.as_slice().iter().map(crate::testkit::text).collect();
    assert_eq!(t, ["Player: 3 3  (6)", "Banker: K 4 2  (6)"]);
    let mut hidden = Lines::default();
    g.describe(true, &mut hidden);
    assert_eq!(crate::testkit::text(&hidden.as_slice()[0]), "Dealing...");
}

#[test]
fn the_odds_match_the_published_figures() {
    // Eight decks: Banker 45.86%, Player 44.62%, Tie 9.52%.
    let mut g = Baccarat::new(2026);
    let n = 400_000;
    let mut wins = [0u32; 3];
    for _ in 0..n {
        let w = g.coup();
        wins[w as usize] += 1;
    }
    let f = |i: usize| wins[i] as f64 / n as f64;
    assert!((f(0) - 0.4462).abs() < 0.004, "player {}", f(0));
    assert!((f(1) - 0.4586).abs() < 0.004, "banker {}", f(1));
    assert!((f(2) - 0.0952).abs() < 0.003, "tie {}", f(2));
}

#[test]
fn every_dollar_is_accounted_for() {
    let r = conserve(&mut Baccarat::new(5), 20_000, 11);
    assert_eq!(r.rounds, 20_000);
    // Mixed bets on all three spots return roughly 86-99% of stakes.
    assert!(r.rtp() > 0.85 && r.rtp() < 1.0, "{}", r.rtp());
}

#[test]
fn panda_eight_and_dragon_seven_pay_by_the_layout() {
    // Player 3 2 draws 3 for a three-card 8; banker K 6 stands on 6 against a third 3.
    let mut g = stacked("3 K 2 6 3");
    let s = slip(&[(PLAYER, 20), (BANKER, 20), (PANDA8, 20), (DRAGON7, 20)]);
    assert_eq!(g.start(&s), Step::Settled(40 + 20 * 26));
    assert!(g.panda8() && !g.dragon7());
    let mut l = LogLine::new();
    g.result(&mut l);
    assert_eq!(l.bytes(), b"Player wins 8-6 (Panda 8)");
    // Player 2 3 draws K and stays on 5; banker 3 K draws 4 for a three-card 7.
    let mut g = stacked("2 3 3 K K 4");
    let s = slip(&[(BANKER, 20), (DRAGON7, 20), (PANDA8, 20)]);
    assert_eq!(g.start(&s), Step::Settled(39 + 20 * 41));
    assert!(g.dragon7() && !g.panda8());
    let mut l = LogLine::new();
    g.result(&mut l);
    assert_eq!(l.bytes(), b"Banker wins 7-5 (Dragon 7)");
}

#[test]
fn the_side_bets_need_three_cards_and_lose_on_a_tie() {
    // A two-card banker 7 against a standing player 6 is no Dragon.
    let mut g = stacked("3 3 3 4");
    assert_eq!(g.start(&slip(&[(DRAGON7, 20)])), Step::Settled(0));
    assert_eq!(g.winner(), Winner::Banker);
    // A two-card player 8 is a natural, not a Panda.
    let mut g = stacked("4 2 4 3");
    assert_eq!(g.start(&slip(&[(PANDA8, 20)])), Step::Settled(0));
    // A three-card player 8 that ties a three-card banker 8: the side bets lose, the tie pays.
    let mut g = stacked("3 2 2 2 3 4");
    let s = slip(&[(PLAYER, 20), (PANDA8, 20), (DRAGON7, 20), (TIE, 10)]);
    assert_eq!(g.start(&s), Step::Settled(20 + 90));
    assert_eq!(g.winner(), Winner::Tie);
}

#[test]
fn the_side_bets_take_twenty_to_a_hundred() {
    for id in [PANDA8, DRAGON7] {
        let mut s = BetSlip::default();
        assert!(s.add(&SPOTS[id as usize], 20, LIMITS).is_ok());
        assert!(s.add(&SPOTS[id as usize], 80, LIMITS).is_ok());
        assert!(s.add(&SPOTS[id as usize], 20, LIMITS).is_err());
    }
}

#[test]
fn the_side_bets_hit_as_often_as_published() {
    // Eight decks: Panda 8 3.4543%, Dragon 7 2.2534% of coups.
    let mut g = Baccarat::new(2026);
    let (n, mut panda, mut dragon) = (400_000, 0u32, 0u32);
    for _ in 0..n {
        g.coup();
        panda += g.panda8() as u32;
        dragon += g.dragon7() as u32;
    }
    let (p, d) = (panda as f64 / n as f64, dragon as f64 / n as f64);
    assert!((p - 0.034543).abs() < 0.0015, "panda {p}");
    assert!((d - 0.022534).abs() < 0.0015, "dragon {d}");
}

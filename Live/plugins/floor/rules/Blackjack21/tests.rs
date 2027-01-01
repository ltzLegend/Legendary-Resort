//! Blackjack rules, ported one for one from Blackjack20/table.test.js, plus a
//! 10,000-round simulation and the shared money-conservation check.
use super::*;
use crate::testkit::conserve;

fn parse(rank: &str) -> u8 {
    match rank { "A" => 1, "J" => 11, "Q" => 12, "K" => 13, n => n.parse().unwrap() }
}
/// Space-separated ranks, suits cycling as in table.test.js.
pub fn cards(order: &str) -> Vec<Card> {
    order.split(' ').enumerate().map(|(i, r)| card(parse(r), (i % 4) as u8)).collect()
}

/// A table whose shoe deals `order` first.
pub fn stacked(order: &str) -> Blackjack {
    let mut t = Blackjack::new(1);
    t.shoe.stack(&cards(order), card(6, 0));
    t
}

struct Game { t: Blackjack, bank: ChipBank, before: i64 }

impl Game {
    fn settle(&mut self, r: Result<Option<u32>, Error>) {
        if let Some(total) = r.unwrap() { assert!(self.bank.pay(total)); }
    }
    fn act(&mut self, a: Action) {
        let r = self.t.play(&mut self.bank, a);
        self.settle(r);
    }
    fn moves(&mut self) -> Vec<Action> { self.t.moves(&mut self.bank).list().collect() }
}

/// Take the stake and deal, as the session does.
fn start(order: &str, chips: i64, bet: u32) -> Game {
    let mut g = Game { t: stacked(order), bank: ChipBank::new(chips), before: chips };
    assert!(g.bank.take(bet));
    let r = g.t.deal(bet);
    g.settle(r);
    g
}

fn settled(g: &mut Game, net: i64, outcomes: &[Outcome]) {
    assert_eq!(g.t.phase(), Phase::Done);
    assert_eq!(g.t.net(), net);
    assert_eq!(g.bank.chips, g.before + net);
    assert_eq!(g.t.hands().iter().map(|h| h.outcome).collect::<Vec<_>>(), outcomes);
    assert!(g.moves().is_empty());
    assert_eq!(g.t.play(&mut g.bank, Action::Hit), Err(Error::Unavailable));
}

use Outcome::{Bust, DealerBlackjack, Push, Win};

#[test]
fn several_aces_can_soften_harden_and_bust() {
    assert_eq!(count(&cards("A A 9")), Count { soft: true, total: 21, blackjack: false });
    assert_eq!(count(&cards("A A K")), Count { soft: false, total: 12, blackjack: false });
    assert_eq!(count(&cards("A A K Q")).total, 22);
}

#[test]
fn invalid_wagers_and_actions_preserve_state() {
    let mut t = Blackjack::new(1);
    for n in [0, 8, 11, 501, 502, u32::MAX] { assert_eq!(t.deal(n), Err(Error::InvalidWager)); }
    assert_eq!(t.round(), 0);
    let mut u = start("9 9 K 8", 20, 20);
    let before = (u.t.clone(), u.bank.clone());
    for a in [Action::Split, Action::Double] { assert_eq!(u.t.play(&mut u.bank, a), Err(Error::Unavailable)); }
    assert_eq!(u.t.deal(20), Err(Error::RoundInProgress));
    assert_eq!((u.t.clone(), u.bank.clone()), before);
    u.act(Action::Stand);
    settled(&mut u, 20, &[Win]);
}

#[test]
fn natural_pays_3_to_2_no_extra_dealer_draws_both_naturals_push() {
    let mut t = start("A 5 K 6", 50, 10);
    settled(&mut t, 15, &[Outcome::Blackjack]);
    assert_eq!(t.t.dealer().len(), 2);
    settled(&mut start("A 10 J A", 1000, 20), 0, &[Push]);
    let mut t = start("K A Q J", 1000, 20);
    t.act(Action::Decline);
    settled(&mut t, -20, &[DealerBlackjack]);
}

#[test]
fn an_ace_asks_for_insurance_once() {
    // taken and the dealer has it: two to one on half the bet makes the loss good
    let mut t = start("K A Q J", 1000, 20);
    assert_eq!((t.t.phase(), t.moves()), (Phase::Ask, vec![Action::Decline, Action::Insure]));
    t.act(Action::Insure);
    assert_eq!((t.t.insurance(), t.t.insurance_paid()), (10, 30));
    settled(&mut t, 0, &[DealerBlackjack]);
    // taken and he has not: it is lost, and the hand goes on
    let mut t = start("10 A 9 8", 1000, 20);
    t.act(Action::Insure);
    assert_eq!((t.t.phase(), t.bank.chips), (Phase::Play, 970));
    t.act(Action::Stand);
    settled(&mut t, -10, &[Push]);
    // even money: his natural is paid one to one at once, whatever lies under the ace, and it takes no more chips
    for order in ["A A K J", "A A K 9"] { for chips in [1000, 20] {
        let mut t = start(order, chips, 20);
        assert!(t.t.even_money());
        t.act(Action::Insure);
        assert_eq!((t.t.phase(), t.bank.chips, t.t.insurance(), t.t.even_paid()), (Phase::Done, chips + 20, 0, true), "{order}");
        settled(&mut t, 20, &[Outcome::EvenMoney]);
    }}
    let mut t = start("A A K J", 1000, 20);
    t.act(Action::Decline);
    settled(&mut t, 0, &[Push]);
    let mut t = start("A A K 9", 1000, 20);
    t.act(Action::Decline);
    settled(&mut t, 30, &[Outcome::Blackjack]);
    // a ten asks nothing, and without the money for it there is nothing to choose
    assert_eq!(start("10 K 9 8", 1000, 20).t.phase(), Phase::Play);
    let mut t = start("10 A 9 8", 25, 20);
    assert_eq!(t.moves(), vec![Action::Decline]);
    // who walks away has declined
    let mut t = start("K A Q J", 1000, 20);
    assert_eq!(t.t.stand_all(), Some(0));
    assert_eq!((t.t.phase(), t.t.staked()), (Phase::Done, 20));
}

#[test]
fn dealer_hits_soft_17_draws_on_soft_16_and_stops_on_hard_17() {
    let mut t = start("10 A 8 6 Q", 1000, 20);
    t.act(Action::Decline);
    t.act(Action::Stand);
    settled(&mut t, 20, &[Win]);
    assert_eq!(t.t.dealer().len(), if HIT_SOFT_17 { 3 } else { 2 });
    let mut t = start("10 6 8 A 3", 1000, 20);
    t.act(Action::Stand);
    settled(&mut t, if HIT_SOFT_17 { -20 } else { 20 }, &[if HIT_SOFT_17 { Outcome::DealerWins } else { Win }]);
    let mut t = start("10 A 7 5 10 A", 1000, 20);
    t.act(Action::Decline);
    t.act(Action::Stand);
    settled(&mut t, 0, &[Push]);
    assert_eq!(t.t.dealer().len(), 4);
}

#[test]
fn dealer_bust_player_bust_and_forced_stand_at_21() {
    let mut t = start("10 9 9 6 8", 1000, 20);
    t.act(Action::Stand);
    settled(&mut t, 20, &[Win]);
    let mut t = start("10 9 9 6 5", 1000, 20);
    t.act(Action::Hit);
    settled(&mut t, -20, &[Bust]);
    assert_eq!(t.t.dealer().len(), 2);
    let mut t = start("10 9 9 6 2 4", 1000, 20);
    t.act(Action::Hit);
    settled(&mut t, 20, &[Win]);
}

#[test]
fn double_takes_one_card_and_only_the_original_stake_again() {
    let mut t = start("6 10 5 8 9", 40, 20);
    t.act(Action::Double);
    settled(&mut t, 40, &[Win]);
    assert_eq!(t.t.hands()[0].cards.len(), 3);
    assert_eq!(t.t.hands()[0].bet, 40);
    let mut u = start("2 10 4 8 5", 1000, 20);
    u.act(Action::Hit);
    assert_eq!(u.moves(), vec![Action::Hit, Action::Stand]);
}

#[test]
fn split_aces_draw_one_per_hand_split_21_pays_even_money() {
    let mut t = start("A 9 A J K 8", 1000, 20);
    t.act(Action::Split);
    settled(&mut t, 20, &[Win, Push]);
    assert_eq!(t.t.hands().iter().map(|h| h.cards.len()).collect::<Vec<_>>(), vec![2, 2]);
}

#[test]
fn split_face_cards_by_value_double_after_split() {
    let mut t = start("K 9 Q 10 J 3 7", 1000, 20);
    t.act(Action::Split);
    // the card on top stays with the hand that is played first, the one under it waits
    assert_eq!(t.t.hands().iter().map(|h| rank(h.cards.as_slice()[0])).collect::<Vec<_>>(), vec![12, 13]);
    assert!(t.moves().contains(&Action::Split), "a ten value on a ten value may be split again");
    t.act(Action::Stand);
    assert_eq!(t.t.active(), 1);
    t.act(Action::Double);
    settled(&mut t, 60, &[Win, Win]);
}

/// The hands as they lie, from his right to his left.
fn lie(t: &Blackjack) -> Vec<Vec<u8>> { t.hands().iter().map(|h| h.cards.as_slice().iter().map(|&c| rank(c)).collect()).collect() }

#[test]
fn a_pair_can_be_split_up_to_four_hands() {
    // 8 8 against a 6: another eight on the first hand, and one more; then the four hands are played one after the other
    let mut t = start("8 6 8 10 8 8 3 10 2 9 7 4 5 10", 1000, 20);
    t.act(Action::Split);
    assert_eq!((t.t.active(), lie(&t.t)), (0, vec![vec![8, 8], vec![8]]));
    t.act(Action::Split);
    assert_eq!((t.t.active(), lie(&t.t), t.bank.chips, t.t.staked()), (0, vec![vec![8, 8], vec![8], vec![8]], 940, 60));
    t.act(Action::Split);
    assert_eq!((t.t.active(), lie(&t.t), t.bank.chips, t.t.staked()), (0, vec![vec![8, 3], vec![8], vec![8], vec![8]], 920, 80));
    assert!(!t.moves().contains(&Action::Split));
    t.act(Action::Double); // eleven and a ten
    assert_eq!((t.t.active(), lie(&t.t)), (1, vec![vec![8, 3, 10], vec![8, 2], vec![8], vec![8]]));
    t.act(Action::Hit); // nineteen
    t.act(Action::Stand);
    assert_eq!((t.t.active(), lie(&t.t)[2].clone()), (2, vec![8, 7]));
    t.act(Action::Stand);
    assert_eq!((t.t.active(), lie(&t.t)[3].clone()), (3, vec![8, 4]));
    t.act(Action::Hit); // seventeen; the dealer has sixteen and breaks
    t.act(Action::Stand);
    settled(&mut t, 100, &[Win, Win, Win, Win]);
}

#[test]
fn a_hand_in_the_middle_can_be_split_and_those_that_wait_move_up() {
    // the first hand stands, the second gets an eight: the third and last one is the lower card of that pair
    let mut t = start("8 7 8 10 10 8 3 9 10", 1000, 20);
    t.act(Action::Split);
    t.act(Action::Stand);
    assert_eq!((t.t.active(), lie(&t.t)), (1, vec![vec![8, 10], vec![8, 8]]));
    t.act(Action::Split);
    assert_eq!((t.t.active(), lie(&t.t)), (1, vec![vec![8, 10], vec![8, 3], vec![8]]));
    t.act(Action::Stand);
    assert_eq!((t.t.active(), lie(&t.t)), (2, vec![vec![8, 10], vec![8, 3], vec![8, 9]]));
    t.act(Action::Stand); // seventeen against eighteen, eleven, seventeen
    settled(&mut t, 0, &[Win, Outcome::DealerWins, Push]);
}

#[test]
fn twenty_ones_and_aces_pass_the_turn_through_all_hands() {
    // a ten on the last three elevens... here: tens split three times, every hand gets an ace at once
    let mut t = start("10 6 10 10 10 10 A A A A 9", 1000, 20);
    t.act(Action::Split);
    t.act(Action::Split);
    t.act(Action::Split);
    settled(&mut t, 80, &[Win, Win, Win, Win]);
    // aces: one card each, also when it is another ace
    let mut t = start("A 6 A 10 A A 9", 1000, 20);
    t.act(Action::Split);
    assert_eq!(lie(&t.t), vec![vec![1, 1], vec![1, 1]]);
    settled(&mut t, 40, &[Win, Win]);
    // without the money there is nothing to split
    let mut t = start("8 6 8 10 8 2", 40, 20);
    t.act(Action::Split);
    assert_eq!(t.moves(), vec![Action::Hit, Action::Stand]);
    // who walks away stands on all of them
    let mut t = start("8 6 8 10 8 8 3 2 3 4 10", 1000, 20);
    for _ in 0..3 { t.act(Action::Split); }
    assert_eq!(t.t.hands().len(), 4);
    assert_eq!(t.t.stand_all(), Some(160));
    assert_eq!((t.t.phase(), t.t.result_ms()), (Phase::Done, 9900));
}

#[test]
fn split_balance_is_bound_and_mixed_losses_are_settled_separately() {
    let mut t = start("8 10 8 8 7 K J", 40, 20);
    t.act(Action::Split);
    assert_eq!(t.bank.chips, 0);
    assert_eq!(t.moves(), vec![Action::Hit, Action::Stand]);
    t.act(Action::Hit);
    t.act(Action::Stand);
    settled(&mut t, -20, &[Bust, Push]);
}

#[test]
fn shoe_is_replaced_between_rounds_at_the_cut_card() {
    let mut t = start("K 10 K 8", 1000, 20);
    t.act(Action::Stand);
    t.t.shoe.set(&[card(13, 3); 77]);
    assert!(t.bank.take(10));
    let r = t.t.deal(10);
    t.settle(r);
    assert_eq!(t.t.shoe.len(), 308);
    assert_eq!(t.t.round(), 2);
}

#[test]
fn ten_thousand_reproducible_rounds_preserve_cards_payouts_and_chips() {
    let mut r = Rng::new(182933, 7);
    let mut t = Blackjack::new(5);
    let mut bank = ChipBank::new(3_000_000);
    let mut paid = 0i64;
    let mut used = [false; 6];
    for i in 0..10_000u32 {
        t.shoe.ready_for_round();
        let before_cards = t.shoe.len();
        let before_chips = bank.chips;
        let bet = 10 + 2 * r.below(246);
        assert!(bank.take(bet));
        let mut settled = t.deal(bet).unwrap();
        let mut guard = 0;
        while matches!(t.phase(), Phase::Play | Phase::Ask) {
            guard += 1;
            assert!(guard < 44);
            assert!(bank.chips >= 0);
            assert_eq!(bank.chips + t.hands().iter().map(|h| h.bet as i64).sum::<i64>() + t.insurance() as i64, before_chips);
            let options: Vec<Action> = t.moves(&mut bank).list().collect();
            let a = options[r.below(options.len() as u32) as usize];
            used[a as usize] = true;
            settled = t.play(&mut bank, a).unwrap();
        }
        assert!(bank.pay(settled.expect("a finished round reports its payout")));
        assert_eq!(t.round(), i + 1);
        let dealt = t.dealer().len() + t.hands().iter().map(|h| h.cards.len()).sum::<usize>();
        assert_eq!(before_cards - t.shoe.len(), dealt);
        let d = count(t.dealer());
        for h in t.hands() {
            let a = h.count();
            // Expected result in half-stakes, written independently of finish().
            let halves: i64 = if a.total > 21 { -2 }
                else if a.blackjack && t.hands().len() == 1 { if t.even_paid() { 2 } else if d.blackjack { 0 } else { 3 } }
                else if d.blackjack { -2 }
                else if d.total > 21 { 2 }
                else { 2 * (a.total as i64 - d.total as i64).signum() };
            assert_eq!(h.delta, halves * h.bet as i64 / 2);
            paid += h.delta;
        }
        paid += t.insurance() as i64 * if d.blackjack { 2 } else { -1 };
        assert_eq!(bank.chips, 3_000_000 + paid);
    }
    assert_eq!(used, [true; 6]);
}

#[test]
fn stand_all_settles_every_unfinished_hand() {
    let mut t = start("8 10 8 8 7 K J", 1000, 20);
    t.act(Action::Split);
    let total = t.t.stand_all().unwrap();
    assert!(t.bank.pay(total));
    assert_eq!(t.t.phase(), Phase::Done);
    assert_eq!(t.bank.chips, 1000 + t.t.net());
    assert_eq!(t.t.stand_all(), None);
}

#[test]
fn every_dollar_is_accounted_for() {
    let r = conserve(&mut Blackjack::new(77), 5000, 3);
    assert_eq!(r.rounds, 5000);
    assert!(r.early > 100);
    assert!(r.actions[..6].iter().all(|&n| n > 0), "{:?}", r.actions);
}

#[test]
fn the_table_describes_and_names_its_choices() {
    let mut t = stacked("8 10 8 8 7 K J");
    let mut bank = ChipBank::new(1000);
    let mut slip = BetSlip::default();
    slip.add(&SPOTS[0], 20, t.limits()).unwrap();
    assert!(bank.take(20));
    assert_eq!(t.start(&slip), Step::Continue);
    let mut a = Actions::default();
    t.actions(&mut bank, &mut a);
    let labels: Vec<_> = (0..a.len()).map(|i| crate::testkit::text(a.label(i))).collect();
    assert_eq!(labels, ["Hit", "Stand", "Double $20", "Split $20"]);
    let mut l = Lines::default();
    t.describe(true, &mut l);
    let lines: Vec<_> = l.as_slice().iter().map(crate::testkit::text).collect();
    assert_eq!(lines, ["Dealer: 10 ?", "You: 8 8  (16)  bet $20"]);
    assert_eq!(t.act(&mut bank, 9), Err(Refusal::Unavailable));
    for (order, want) in [("8 A 8 8", ["No insurance", "Insurance $10"]), ("A A K 8", ["No, play on", "Even money $20"])] {
        let mut t = stacked(order);
        assert_eq!(t.start(&slip), Step::Continue);
        let mut a = Actions::default();
        t.actions(&mut bank, &mut a);
        assert_eq!((0..a.len()).map(|i| crate::testkit::text(a.label(i))).collect::<Vec<_>>(), want);
    }
}

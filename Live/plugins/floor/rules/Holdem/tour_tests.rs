use super::bots::*;
use super::tour::*;
use super::*;
use crate::testkit::*;

fn seated(seed: u64) -> Holdem { let mut h = Holdem::tournament(seed, false, Read::default()); h.trials = 12; h }
fn enter(h: &mut Holdem) -> Step { let mut s = BetSlip::default(); s.add(&FINAL.spots[0], ENTRY, h.limits()).unwrap(); h.check(&s).unwrap(); assert_eq!(h.stake(&s), if h.tour.as_ref().unwrap().ticket { 0 } else { ENTRY }); h.start(&s) }
fn on(h: &mut Holdem) -> Step { let s = BetSlip::default(); assert!(h.can_start_empty()); h.check(&s).unwrap(); h.start(&s) }
fn sum(h: &Holdem) -> u64 { h.seats.iter().map(|s| s.stack as u64 + s.put_in as u64).sum() }

/// Plays a whole tournament; `who` decides for the player. Gives the finished game and how many hands it took.
fn play(h: &mut Holdem, who: &mut dyn FnMut(&Holdem) -> Move) -> u32 {
    let mut step = enter(h);
    for _ in 0..400 {
        let mut guard = 0;
        while h.phase == Phase::Hand { if h.to_act == PLAYER { let m = who(h); h.apply(m); } else { h.bot_turn(); } guard += 1; assert!(guard < 500); }
        let t = h.tour.clone().unwrap();
        assert_eq!(sum(h), 24_000 + 3_000 * t.back as u64, "chips");
        if let Step::Settled(n) = step { assert!(n == 0 || t.over); }
        if t.over { return t.hand; }
        step = on(h);
        assert_eq!(h.big(), LEVELS[(((h.tour.as_ref().unwrap().hand - 1) / 3) as usize).min(13)].1);
    }
    panic!("no end")
}
fn by(style: Style) -> impl FnMut(&Holdem) -> Move { let mut r = Rng::new(9, 77); move |h| decide(style, &h.view(PLAYER), 30, &mut r) }

#[test]
fn a_tournament_ends_with_everybody_in_a_place() {
    let mut wins = [0u32; SEATS]; let mut hands = 0; let mut backs = 0;
    for seed in 0..240u64 {
        let mut h = seated(seed * 7919 + 1);
        let styles = [Style::Tight, Style::Loose, Style::Station, Style::Maniac]; hands += play(&mut h, &mut by(styles[(seed % 4) as usize]));
        let t = h.tour.as_ref().unwrap(); backs += t.back as u32;
        let mut p: Vec<u8> = t.place.iter().copied().filter(|&p| p != 0).collect(); p.sort(); p.dedup(); assert_eq!(p.len(), t.place.iter().filter(|&&p| p != 0).count(), "{:?}", t.place);
        let mine = t.place[PLAYER]; assert_eq!(t.prize, if mine <= 3 { PRIZES[mine as usize - 1] } else { 0 }); assert_eq!(h.returned(), t.prize);
        if mine == 1 { assert!(t.place.iter().all(|&p| p != 0) && t.place[CHAMP] > 1); wins[0] += 1; assert_eq!(h.seats[PLAYER].stack as u64, sum(&h)); }
        assert!(!h.can_start_empty() && h.spot_open(0) && h.held() == 0 && h.cash_out() == 0);
    }
    println!("hands on average {:.1}, the player wins {} of 240, the champion came back {backs} times", hands as f64 / 240., wins[0]);
    assert!((6.0..40.0).contains(&(hands as f64 / 240.)) && (12..110).contains(&wins[0]));
}
#[test]
fn the_champion_is_the_best_of_them() {
    // alone at the table: the player's chair is played by a careful one; who has the most chips at the end of his tournament?
    let mut better = 0; let n = 200;
    for seed in 0..n { let mut h = seated(seed * 104_729 + 5); let _ = enter(&mut h); h.seats[CHAMP].stack = 4_000;
        // heads up against each of the styles in turn, same chips
        for i in 1..SEATS { if i != CHAMP { h.seats[i].stack = 0; h.tour.as_mut().unwrap().place[i] = 6; } }
        h.phase = Phase::Done; h.seats[PLAYER].stack = 4_000; let mut b = by([Style::Tight, Style::Loose, Style::Rock, Style::Station, Style::Maniac][(seed % 5) as usize]);
        for _ in 0..300 { on(&mut h); while h.phase == Phase::Hand { if h.to_act == PLAYER { let m = b(&h); h.apply(m); } else { h.bot_turn(); } } if h.tour.as_ref().unwrap().over { break; } }
        better += (h.tour.as_ref().unwrap().place[PLAYER] == 2) as u32; }
    println!("the champion wins {better} of {n} duels"); assert!(better * 100 >= n as u32 * 53, "{better} of {n}");
}
#[test]
fn two_left_the_button_is_the_small_blind_and_speaks_first() {
    let mut h = seated(3); enter(&mut h);
    { let t = h.tour.as_mut().unwrap(); t.place = [0, 6, 5, 0, 4, 3]; } for i in [1, 2, 4, 5] { h.seats[i].stack = 0; } h.phase = Phase::Done; h.button = CHAMP;
    on(&mut h); assert_eq!((h.button, h.small_blind(), h.big_blind(), h.to_act), (PLAYER, PLAYER, CHAMP, PLAYER)); assert!(h.seats[1].folded && h.seats[4].folded);
    h.apply(Move::Call); assert_eq!(h.to_act, CHAMP); h.apply(Move::Check); assert_eq!((h.shown, h.to_act), (3, CHAMP), "after the flop the other one speaks first");
    // three left: the blinds pass over the empty chairs
    let mut h = seated(3); enter(&mut h); h.tour.as_mut().unwrap().place = [0, 6, 0, 0, 5, 4]; for i in [1, 4, 5] { h.seats[i].stack = 0; } h.phase = Phase::Done; h.button = 5; on(&mut h);
    assert_eq!((h.button, h.small_blind(), h.big_blind(), h.to_act), (0, 2, 3, 0));
}
#[test]
fn a_blind_that_is_all_in_asks_nothing_more_of_the_other_one() {
    let mut h = seated(5); enter(&mut h);
    { let t = h.tour.as_mut().unwrap(); t.place = [0, 6, 5, 0, 4, 3]; } let all: u32 = h.seats.iter().map(|s| s.stack + s.put_in).sum(); for i in 0..SEATS { h.seats[i].stack = 0; h.seats[i].put_in = 0; } let b = h.small();
    h.seats[CHAMP].stack = b / 2; h.seats[PLAYER].stack = all - b / 2; h.phase = Phase::Done; h.button = CHAMP;
    // the champion is the big blind with less than the small one: the board is run out at once
    let before = h.seats[PLAYER].stack + h.seats[CHAMP].stack; on(&mut h); assert_eq!((h.button, h.big_blind(), h.phase, h.shown), (PLAYER, CHAMP, Phase::Done, 5));
    assert_eq!(h.seats[PLAYER].stack + h.seats[CHAMP].stack, before); assert!(h.returned >= h.small() - b / 2, "{}", h.returned);
}
#[test]
fn only_the_player_sends_the_champion_home() {
    // the others take his chips: he comes back; the player takes them: he is out
    for (winner, out) in [(1usize, false), (PLAYER, true)] {
        let mut h = seated(11); enter(&mut h); h.phase = Phase::Hand; for s in h.seats.iter_mut() { s.stack += s.put_in; s.put_in = 0; s.won = 0; }
        let chips = h.seats[CHAMP].stack; h.tour.as_mut().unwrap().had = h.seats.map(|s| s.stack); h.seats[CHAMP].stack = 0; h.seats[winner].stack += chips; h.seats[winner].won = 2 * chips; h.count_out();
        let t = h.tour.as_ref().unwrap(); assert_eq!(t.fell, 1 << CHAMP); assert_eq!(t.place[CHAMP], if out { 6 } else { 0 }); assert_eq!((t.back, h.seats[CHAMP].stack), if out { (0, 0) } else { (1, 3000) }); assert!(!t.over);
    }
    // two at once: who had more goes further
    let mut h = seated(11); enter(&mut h); h.tour.as_mut().unwrap().had = [4000, 900, 3000, 6000, 1200, 3500]; for s in h.seats.iter_mut() { s.won = 0; s.stack = 1000; } h.seats[1].stack = 0; h.seats[4].stack = 0; h.count_out(); assert_eq!(h.tour.as_ref().unwrap().place, [0, 6, 0, 0, 5, 0]);
    // the player and somebody else in one hand
    let mut h = seated(11); enter(&mut h); h.tour.as_mut().unwrap().had = [4000, 900, 3000, 6000, 1200, 3500]; for s in h.seats.iter_mut() { s.won = 0; s.stack = 1000; } h.seats[0].stack = 0; h.seats[4].stack = 0; h.count_out(); let t = h.tour.as_ref().unwrap(); assert_eq!((t.place, t.over, t.prize), ([5, 0, 0, 0, 6, 0], true, 0));
}
#[test]
fn the_chair_is_kept_and_the_house_invites_once() {
    let mut h = Holdem::tournament(5, true, Read::default()); h.trials = 8; assert!(h.spot_open(0) && !h.can_start_empty()); enter(&mut h);
    assert!(!h.tour.as_ref().unwrap().ticket, "the ticket is used"); assert_eq!(h.staked(), 0);
    let back = h.finish_now().unwrap(); assert_eq!(back, 0); assert_eq!(h.cash_out(), 0); assert!(h.can_start_empty() && !h.spot_open(0));
    let n = h.note().unwrap(); let mut g = Holdem::resumed(77, &n); g.trials = 8;
    assert_eq!(g.seats.map(|s| s.stack), h.seats.map(|s| s.stack)); let (a, b) = (g.tour.clone().unwrap(), h.tour.clone().unwrap()); assert_eq!((a.hand, a.place, a.begun, a.over), (b.hand, b.place, true, false)); assert!(g.can_start_empty());
    on(&mut g); assert_eq!(g.tour.as_ref().unwrap().hand, b.hand + 1); assert!(g.note().is_none(), "not in the middle of a hand");
    // nonsense is a new tournament
    for bad in [[0u32; 32], { let mut x = n; x[8] = 0; x }, { let mut x = n; x[9] += 50_000; x }, { let mut x = n; x[4] = 9; x }, { let mut x = n; x[14] = 3; x }] { let g = Holdem::resumed(1, &bad); assert!(!g.can_start_empty() && g.spot_open(0)); }
    // the second entry costs money
    let mut h = seated(8); assert_eq!(play(&mut h, &mut |h| Move::RaiseTo(h.seats[0].bet + h.seats[0].stack)) > 0, true); enter(&mut h); assert_eq!(h.staked(), ENTRY); assert_eq!(h.tour.as_ref().unwrap().hand, 1); assert_eq!(h.seats[CHAMP].stack + h.seats[CHAMP].put_in, 6000);
}
#[test]
fn the_big_numbers_are_said_without_dollars() {
    let mut h = seated(3); enter(&mut h); h.button = 2; let mut a = Actions::default();
    let mut guard = 0; while h.to_act != PLAYER && guard < 40 { h.apply(Move::Call); guard += 1; } h.choices(&mut a);
    let l = a.label(0); assert!(l.bytes() == b"Call 50,000" || l.bytes() == b"Check" || l.bytes() == b"Call 25,000", "{l:?}"); let all = a.label(a.len() - if l.bytes() == b"Check" { 1 } else { 2 }); assert!(all.bytes().starts_with(b"All in 2,000,000"), "{all:?}");
    h.apply(Move::RaiseTo(400)); assert!(h.said[0].bytes().starts_with(b"You raises to 200,000"), "{:?}", h.said[0]);
}
#[test]
fn the_champion_answers_in_time_and_legally() {
    let mut rng = Rng::new(4, 4); let t = std::time::Instant::now(); let mut n = 0; let mut kinds = [0u32; 4];
    for seed in 0..60u64 { let mut h = seated(seed + 900); h.trials = 150; enter(&mut h); let mut guard = 0;
        while h.phase == Phase::Hand && guard < 80 { if h.to_act == CHAMP { let v = h.view(CHAMP); let k = Knows { duel: false, late: h.last_word(CHAMP), read: Read { acts: 40, raises: 20, faced: 30, folds: 20 }, raised: true }; let m = champ(&v, &k, 400, &mut rng); n += 1;
            match m { Move::Fold => { assert!(v.to_call > 0); kinds[0] += 1 } Move::Check => { assert_eq!(v.to_call, 0); kinds[1] += 1 } Move::Call => { assert!(v.to_call > 0); kinds[2] += 1 } Move::RaiseTo(t) => { assert!(t > v.current && t <= v.max_to && (t >= v.min_to || t == v.max_to)); kinds[3] += 1 } } h.apply(m); } else { h.bot_turn(); } guard += 1; } }
    println!("the champion: {n} moves, {:.2} ms each, fold/check/call/raise {kinds:?}", t.elapsed().as_secs_f64() * 1000. / n as f64); assert!(kinds.iter().all(|&k| k > 0));
}

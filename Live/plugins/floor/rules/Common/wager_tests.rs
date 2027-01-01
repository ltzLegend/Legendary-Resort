use super::*;

const LIMITS: Limits = Limits { min: 10, max: 500 };
const PLAYER: Spot = Spot::new(0, b"Player", Odds::EVEN, 10, 20, 400);
const BANKER: Spot = Spot::new(1, b"Banker", Odds { num: 19, den: 20 }, 20, 20, 400);
const TIE: Spot = Spot::new(2, b"Tie", Odds::to_one(8), 5, 5, 100);
const SPOTS: [Spot; 3] = [PLAYER, BANKER, TIE];

#[test]
fn odds_pay_exactly() {
    assert_eq!(Odds::EVEN.winnings(25), 25);
    assert_eq!(Odds { num: 3, den: 2 }.winnings(20), 30);
    assert_eq!(Odds { num: 19, den: 20 }.winnings(100), 95);
    assert_eq!(Odds::to_one(35).winnings(10), 350);
    assert_eq!(Odds { num: 3, den: 2 }.winnings(5), 7); // rounded down
    assert_eq!(Odds::to_one(35).winnings(u32::MAX / 35), u32::MAX / 35 * 35);
    let mut l = LogLine::new();
    BANKER.odds.write(&mut l);
    assert_eq!(l.bytes(), b"19:20");
    assert_eq!(returned(40, BANKER.odds, Result3::Win), 78);
    assert_eq!(returned(40, BANKER.odds, Result3::Push), 40);
    assert_eq!(returned(40, BANKER.odds, Result3::Lose), 0);
}

#[test]
fn a_slip_respects_units_spot_and_table_limits() {
    let mut s = BetSlip::default();
    assert_eq!(s.check(&SPOTS, LIMITS), Err(SlipError::Empty));
    assert_eq!(s.add(&BANKER, 10, LIMITS), Err(SlipError::Unit));
    s.add(&BANKER, 20, LIMITS).unwrap();
    s.add(&PLAYER, 10, LIMITS).unwrap();
    assert_eq!(s.check(&SPOTS, LIMITS), Err(SlipError::BelowMin)); // player 10 < 20
    s.add(&PLAYER, 10, LIMITS).unwrap();
    assert_eq!(s.check(&SPOTS, LIMITS), Ok(()));
    assert_eq!((s.amount(0), s.amount(1), s.total()), (20, 20, 40));
    assert_eq!(s.add(&TIE, 105, LIMITS), Err(SlipError::SpotMax));
    s.add(&PLAYER, 380, LIMITS).unwrap();
    assert_eq!(s.add(&PLAYER, 10, LIMITS), Err(SlipError::SpotMax));
    s.add(&TIE, 60, LIMITS).unwrap(); // total 480
    assert_eq!(s.add(&TIE, 25, LIMITS), Err(SlipError::TableMax));
    assert_eq!(s.total(), 480);
    assert_eq!(s.iter().collect::<Vec<_>>(), vec![(0, 400), (1, 20), (2, 60)]);
    let unknown = Spot::new(250, b"?", Odds::EVEN, 1, 1, 10);
    assert_eq!(s.add(&unknown, 1, LIMITS), Err(SlipError::UnknownSpot));
}

#[test]
fn removing_chips_never_leaves_a_stake_below_its_minimum() {
    let mut s = BetSlip::default();
    s.add(&PLAYER, 50, LIMITS).unwrap();
    s.remove(&PLAYER, 20);
    assert_eq!(s.amount(0), 30);
    s.remove(&PLAYER, 20);
    assert_eq!(s.amount(0), 0);
    s.add(&BANKER, 60, LIMITS).unwrap();
    s.remove(&BANKER, 30);
    assert_eq!(s.amount(1), 20); // back to a whole unit
    s.clear();
    assert!(s.is_empty());
}

#[test]
fn a_table_minimum_applies_to_the_whole_round() {
    let limits = Limits { min: 25, max: 500 };
    let mut s = BetSlip::default();
    s.add(&TIE, 10, limits).unwrap();
    assert_eq!(s.check(&SPOTS, limits), Err(SlipError::BelowMin));
    s.add(&TIE, 15, limits).unwrap();
    assert_eq!(s.check(&SPOTS, limits), Ok(()));
}

struct Flaky { chips: i64, refuse: u32 }
impl Bank for Flaky {
    fn balance(&mut self) -> Option<i64> { Some(self.chips) }
    fn take(&mut self, n: u32) -> bool { self.chips -= n as i64; true }
    fn pay(&mut self, n: u32) -> bool {
        if self.refuse > 0 { self.refuse -= 1; return false; }
        self.chips += n as i64;
        true
    }
}

#[test]
fn the_ledger_retries_and_reports_once() {
    let mut l = Ledger::default();
    let mut b = Flaky { chips: 0, refuse: 2 };
    assert_eq!(l.settle(&mut b), LedgerEvent::Settled);
    l.owe(75);
    assert_eq!(l.settle(&mut b), LedgerEvent::Refused(75));
    l.owe(5);
    assert_eq!(l.settle(&mut b), LedgerEvent::StillOwed);
    assert_eq!(l.owed(), 80);
    assert_eq!(l.settle(&mut b), LedgerEvent::Recovered);
    assert_eq!((l.owed(), b.chips), (0, 80));
    assert_eq!(l.settle(&mut b), LedgerEvent::Settled);
}

#[test]
fn the_ledger_pays_huge_sums_in_parts() {
    let mut l = Ledger::default();
    let mut b = Flaky { chips: 0, refuse: 0 };
    for _ in 0..3 { l.owe(u32::MAX); }
    assert_eq!(l.settle(&mut b), LedgerEvent::Settled);
    assert_eq!(b.chips, 3 * u32::MAX as i64);
}

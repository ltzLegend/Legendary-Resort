//! Offline tests for the gameplay toolkit. Built into the casino test program:
//! rustc --edition=2021 --test ../Casino/casino.rs
use super::*;

#[test]
fn rng_is_reproducible_and_streams_differ() {
    let (mut a, mut b, mut c) = (Rng::new(42, 54), Rng::new(42, 54), Rng::new(42, 55));
    let xs: Vec<u32> = (0..64).map(|_| a.next_u32()).collect();
    let ys: Vec<u32> = (0..64).map(|_| b.next_u32()).collect();
    let zs: Vec<u32> = (0..64).map(|_| c.next_u32()).collect();
    assert_eq!(xs, ys);
    assert_ne!(xs, zs);
    // The PCG32 reference output for seed 42, stream 54 (pcg32-demo).
    assert_eq!(&xs[..6], &[0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e]);
}

#[test]
fn below_stays_in_range_and_is_roughly_uniform() {
    let mut r = Rng::new(7, 1);
    assert_eq!(r.below(1), 0);
    let mut counts = [0u32; 13];
    for _ in 0..130_000 {
        let v = r.below(13) as usize;
        counts[v] += 1;
    }
    // Expect 10,000 each; five standard deviations is about 480.
    for &n in &counts { assert!((9_500..=10_500).contains(&n), "{counts:?}"); }
    // A range just past half of u32 is where a plain modulo would be most biased.
    let n = (1u32 << 31) + 1;
    for _ in 0..1000 { assert!(r.below(n) < n); }
}

#[test]
#[should_panic]
fn below_zero_is_refused() { Rng::new(1, 1).below(0); }

#[test]
fn shuffle_keeps_every_item() {
    let mut r = Rng::new(3, 9);
    let mut cards: Vec<u16> = (0..312).collect();
    r.shuffle(&mut cards);
    assert_ne!(cards, (0..312).collect::<Vec<u16>>());
    let mut sorted = cards.clone();
    sorted.sort();
    assert_eq!(sorted, (0..312).collect::<Vec<u16>>());
    let mut one = [5u8];
    r.shuffle(&mut one);
    assert_eq!(one, [5]);
    let mut none: [u8; 0] = [];
    r.shuffle(&mut none);
}

#[test]
fn chip_bank_refusals_change_nothing() {
    let mut b = ChipBank::new(100);
    assert!(!b.take(101));
    assert_eq!(b.balance(), Some(100));
    assert!(b.take(100));
    assert_eq!(b.chips, 0);
    assert!(b.pay(250));
    assert!(!b.pay(MOVE_MAX + 1));
    assert!(!b.take(MOVE_MAX + 1));
    assert_eq!(b.chips, 250);
    let mut full = ChipBank::new(i64::MAX - 1);
    assert!(!full.pay(2));
    assert_eq!(full.chips, i64::MAX - 1);
}

#[test]
fn clock_survives_wrap_and_ignores_rewinds() {
    let mut c = GameClock::default();
    assert_eq!(c.sample(u32::MAX - 99), 0);
    assert_eq!(c.sample(100), 200);
    assert_eq!(c.sample(50), 200); // backwards: nothing added
    assert_eq!(c.sample(1050), 1200);
    assert_eq!(c.total(), 1200);
}

#[test]
fn log_line_formats_and_stays_terminated() {
    let mut l = LogLine::new();
    l.text(b"bet ").int(-42).text(b" ").int(0).text(b" ").int(i64::MIN);
    assert_eq!(l.bytes(), b"bet -42 0 -9223372036854775808");
    let mut d = LogLine::new();
    d.dollars(0).text(b" ").dollars(999).text(b" ").dollars(1000).text(b" ").dollars(-1_234_567).text(b" ").dollars(20_005);
    assert_eq!(d.bytes(), b"$0 $999 $1,000 -$1,234,567 $20,005");
    let mut m = LogLine::new();
    m.centi(-51.456).text(b" ").centi(3087.5).text(b" ").centi(0.004).text(b" ").centi(-0.004).text(b" ").centi(f32::NAN);
    assert_eq!(m.bytes(), b"-51.46 3087.50 0.00 0.00 invalid");
    let mut long = LogLine::from(b"x");
    for _ in 0..300 { long.text(b"y"); }
    assert_eq!(long.len(), LogLine::CAP);
    unsafe { assert_eq!(*long.as_ptr().add(LogLine::CAP), 0); }
    let mut nul = LogLine::from(b"a\0b");
    assert_eq!(nul.bytes(), b"ab");
    nul.clear();
    assert_eq!(nul.len(), 0);
}

#[test]
fn joaat_matches_the_game() {
    // ViceHook src/flow.cpp: kSettingsApp = 0xA4FEB6F7, joaat("settings").
    assert_eq!(joaat(b"settings"), 0xA4FEB6F7);
    assert_eq!(joaat(b"SETTINGS"), 0xA4FEB6F7);
    assert_eq!(joaat(b""), 0);
    const B: u32 = joaat(b"INPUT_CONTEXT_B");
    assert_ne!(B, joaat(b"INPUT_CONTEXT_X"));
}

#[test]
fn site_to_world_matches_the_entrance_pivot() {
    // Rotor20: site (x 0, d 24.20, z 5.08) is world (-124.32689, 3096.38444, 7.08).
    let p = site_to_world(0., 24.20, 5.08);
    assert!((p.x - -124.32689).abs() < 0.001 && (p.y - 3096.38444).abs() < 0.001 && (p.z - 7.08).abs() < 1e-4, "{p:?}");
    let a = site_to_world(10., 0., 0.);
    let b = site_to_world(0., 0., 0.);
    assert!((a.plan_d2(b) - 100.).abs() < 1e-3); // a rotation, no scale
    assert!(p.finite());
    assert_eq!(point(1., 2., 3.).d2(point(1., 2., 5.)), 4.);
}

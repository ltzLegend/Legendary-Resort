use super::*;
use std::collections::HashMap;

#[test]
fn cards_encode_rank_and_suit() {
    for s in 0..4 {
        for r in 1..=13 {
            let c = card(r, s);
            assert_eq!((rank(c), suit(c)), (r, s));
        }
    }
    assert!(is_ace(card(1, 3)));
    assert_eq!(rank_text(card(10, 0)), b"10");
    assert_eq!(rank_text(card(12, 1)), b"Q");
    assert_eq!(suit_letter(card(5, 2)), b'd');
}

#[test]
fn shoes_hold_every_deck_shuffled() {
    for decks in [1, 6, 8] {
        let mut s = Shoe::new(decks, 20, 9, 1);
        s.reshuffle();
        assert_eq!(s.len(), 52 * decks);
        let mut seen = HashMap::new();
        for &c in s.remaining() { *seen.entry(c).or_insert(0) += 1; }
        assert_eq!(seen.len(), 52);
        assert!(seen.values().all(|&n| n == decks));
    }
    assert_eq!(Shoe::new(12, 0, 1, 1).decks(), MAX_DECKS);
}

#[test]
fn the_same_seed_gives_the_same_shoe() {
    let (mut a, mut b, mut c) = (Shoe::new(6, 78, 5, 1), Shoe::new(6, 78, 5, 1), Shoe::new(6, 78, 6, 1));
    a.reshuffle(); b.reshuffle(); c.reshuffle();
    assert_eq!(a.remaining(), b.remaining());
    assert_ne!(a.remaining(), c.remaining());
}

#[test]
fn drawing_stops_at_the_cut_card_and_refills_when_empty() {
    let mut s = Shoe::new(1, 10, 3, 3);
    s.reshuffle();
    for _ in 0..42 { s.draw(); }
    assert!(!s.past_cut());
    s.draw();
    assert!(s.past_cut());
    s.ready_for_round();
    assert_eq!(s.len(), 52);
    s.set(&[]);
    s.draw();
    assert_eq!(s.len(), 51);
}

#[test]
fn a_stacked_shoe_deals_in_order() {
    let mut s = Shoe::new(6, 78, 1, 1);
    let order = [card(1, 0), card(13, 1), card(5, 2)];
    s.stack(&order, card(6, 0));
    assert_eq!(s.len(), 81);
    assert_eq!([s.draw(), s.draw(), s.draw()], order);
    assert_eq!(s.draw(), card(6, 0));
}

#[test]
fn card_rows_push_pop_and_print() {
    let mut h = Cards::new();
    assert_eq!(h.pop(), None);
    for c in [card(1, 0), card(10, 1), card(12, 2)] { h.push(c); }
    let mut l = LogLine::new();
    h.write(&mut l, Some(1));
    assert_eq!(l.bytes(), b"A ? Q");
    assert_eq!(h.pop(), Some(card(12, 2)));
    assert_eq!(h.len(), 2);
    for _ in 0..40 { h.push(card(2, 0)); }
    assert_eq!(h.len(), Cards::CAP);
}

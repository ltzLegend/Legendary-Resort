use super::*;
use std::collections::HashSet;

/// "As Kd 10h" style: rank then suit letter (s h d c).
pub fn hand(s: &str) -> Vec<Card> {
    s.split(' ').map(|t| {
        let (r, su) = t.split_at(t.len() - 1);
        let rank = match r { "A" => 1, "K" => 13, "Q" => 12, "J" => 11, n => n.parse().unwrap() };
        card(rank, "shdc".find(su).unwrap() as u8)
    }).collect()
}
fn v(s: &str) -> Value { best(&hand(s)) }
fn said(s: &str) -> String { let mut l = LogLine::new(); v(s).write(&mut l); String::from_utf8(l.bytes().to_vec()).unwrap() }

#[test]
fn every_five_card_hand_falls_in_its_known_class() {
    // The 2,598,960 five-card hands, by class, and the 7,462 distinct values.
    let deck: Vec<Card> = (0..4).flat_map(|s| (1..=13).map(move |r| card(r, s))).collect();
    let mut counts = [0u32; 9];
    let mut distinct = HashSet::new();
    for a in 0..52 { for b in a + 1..52 { for c in b + 1..52 { for d in c + 1..52 { for e in d + 1..52 {
        let x = rank5(&[deck[a], deck[b], deck[c], deck[d], deck[e]]);
        counts[x.class() as usize] += 1;
        distinct.insert(x);
    }}}}}
    assert_eq!(counts, [1_302_540, 1_098_240, 123_552, 54_912, 10_200, 5_108, 3_744, 624, 40]);
    assert_eq!(distinct.len(), 7_462);
}

#[test]
fn ties_and_kickers_compare_like_the_rules() {
    assert!(v("As Ah Kd Qc 2s") > v("Ad Ac Kh Jc 9s")); // kicker
    assert_eq!(v("As Ah Kd Qc 2s"), v("Ad Ac Kh Qs 2h")); // suits never break ties
    assert!(v("5s 4h 3d 2c As") < v("6s 5h 4d 3c 2s")); // the wheel is the lowest straight
    assert!(v("Ks Kh 2d 2c 3s") > v("Qs Qh Jd Jc As"));
    assert!(v("3s 3h 3d 2c 2s") > v("As Ks 9s 5s 2s")); // full house beats flush
    assert!(v("2s 3s 4s 5s As") > v("Kh Kd Kc Ks Ah")); // steel wheel beats quads
    assert!(v("10s Js Qs Ks As").is_royal());
    assert!(!v("9s 10s Js Qs Ks").is_royal());
    // Best five of seven, the board playing.
    assert_eq!(v("2c 3d As Ks Qs Js 10s"), v("As Ks Qs Js 10s"));
    assert_eq!(v("2c 2d Ah Kh Qd Jc 10s").class(), Class::Straight);
    assert_eq!(v("2c 2d 2h Kh Kd Kc 10s"), v("Kh Kd Kc 2c 2d"));
    assert_eq!(v("9h 9d 9s 9c 2h 3h"), v("9h 9d 9s 9c 3h"));
}

#[test]
fn hands_read_aloud() {
    assert_eq!(said("Ks Kh 6d 6c 2s"), "Two pair, kings and sixes");
    assert_eq!(said("Js Jh 6d 4c 2s"), "Pair of jacks");
    assert_eq!(said("As 9s 6s 4s 2s"), "Flush, ace high");
    assert_eq!(said("5s 4h 3d 2c Ah"), "Straight, five high");
    assert_eq!(said("7s 7h 7d 2c 2s"), "Full house, sevens full of twos");
    assert_eq!(said("10h Jh Qh Kh Ah"), "Royal flush");
    assert_eq!(said("9h 10h Jh Qh Kh"), "Straight flush, king high");
    assert_eq!(said("Ah Jd 9c 4s 2h"), "High card, ace");
    assert_eq!(said("8s 8h 8d 8c 2s"), "Four eights");
    assert_eq!(said("3s 3h 3d Ac 2s"), "Three threes");
}

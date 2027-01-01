use super::*;

#[test]
fn the_floor_matches_its_counts() {
    let count = |k: Kind| SITES.iter().filter(|s| s.kind == k).count();
    assert_eq!(Kind::ALL.map(count), [6, 3, 2, 1, 3, 1, 12]);
    assert!(SITES[..MAIN_SLOT_BANKS].iter().all(|s| s.kind == Kind::Slots && s.d < 10.));
    assert!(SITES[MAIN_SLOT_BANKS..12].iter().all(|s| s.kind == Kind::Slots && s.d > 20.));
}

#[test]
fn the_first_blackjack_table_keeps_its_offer_point() {
    let a = SITES[20].anchor(); // x 71.5, d 6.6: the table the first plugin used
    assert_eq!((SITES[20].kind, SITES[20].x, SITES[20].d), (Kind::Blackjack, 71.5, 6.6));
    assert!((a.offer.x - -51.46).abs() < 0.01 && (a.offer.y - 3087.53).abs() < 0.01 && (a.offer.z - 7.03).abs() < 1e-4, "{a:?}");
}

#[test]
fn offer_areas_never_overlap() {
    for (i, a) in SITES.iter().enumerate() {
        for b in &SITES[i + 1..] {
            let gap = a.anchor().offer.plan_d2(b.anchor().offer).sqrt();
            assert!(gap > a.anchor().radius + b.anchor().radius, "{a:?} and {b:?} are {gap} m apart");
        }
    }
}

#[test]
fn near_and_awake() {
    let a = SITES[12].anchor(); // the first baccarat table
    let o = a.offer;
    assert!(a.near(o));
    assert!(a.near(point(o.x + 1.2, o.y + 1.2, o.z + 1.0)));
    assert!(!a.near(point(o.x + 2.0, o.y, o.z)));
    assert!(!a.near(point(o.x, o.y, o.z + 5.0))); // the balcony above
    assert!(!a.near(point(f32::NAN, o.y, o.z)));
    assert!(a.awake(point(o.x + 29., o.y, o.z)));
    assert!(!a.awake(point(o.x + 31., o.y, o.z)));
}

#[test]
fn an_anchor_offers_around_its_point() {
    assert_eq!(Anchor::at(point(f32::NAN, 0., 0.)), None);
    let p = point(512.25, -1880.5, 31.4);
    let a = Anchor::at(p).unwrap();
    assert!(a.near(p));
    assert!(!a.near(point(p.x + 9., p.y, p.z)));
    assert_eq!(Anchor::at_kind(p, Kind::Slots).unwrap().radius, SLOT_OFFER_RADIUS);
    let s = SITES[0].anchor();
    assert_eq!(s.radius, SLOT_OFFER_RADIUS);
    assert!(s.near(point(s.offer.x + 1.9, s.offer.y, s.offer.z)));
}

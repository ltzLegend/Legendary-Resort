use super::*;

// Lines as marks_export.py writes them (Markers/marks.py write()).
const SAMPLE: &[u8] = b"# LegendaryCasino marks, written by marks_export.py.
version 1
site blackjack - - 2002.89 1523.26 3.07 0
offer 2002.89 1524.26 3.07 1.8
mark dealer 2002.89 1522.751 3.07 0
mark seat.1 2001.639 1523.983 3.07 240
site holdem holdem_mid - 2017.89 1515.26 3.07 90
offer 2017.89 1515.26 3.07 2.3
site slots - high 2025.89 1506.26 3.07 0
offer 2025.89 1506.26 3.07 2
machine lucky_sevens high 2024.84 1506.86 3.07 0
mark face 2024.84 1506.74 4.37 0 0.25 0.01 0.18 -15
mark seat 2024.84 1507.36 3.07 180
machine jacks_9_6 high 2026.94 1505.66 3.07 180
prop prop_am_chair_stool_01a 2001.639 1523.983 3.07 240 ground
prop mint_kitchen_table_01a 2002.89 1523.26 3.07 0
";

#[test]
fn reads_sites_machines_offers_and_props() {
    let mut m = Marks::EMPTY;
    m.parse(SAMPLE);
    assert_eq!((m.n, m.np, m.bad, m.dropped), (3, 2, 0, 0));
    let s = &m.sites()[0];
    assert_eq!((s.kind, s.game, s.limit, s.marks), (Kind::Blackjack, Id::EMPTY, None, 2));
    assert_eq!((s.at, s.offer, s.radius), (point(2002.89, 1523.26, 3.07), point(2002.89, 1524.26, 3.07), 1.8));
    let h = &m.sites()[1];
    assert_eq!((h.kind, h.game.bytes(), h.heading), (Kind::Holdem, &b"holdem_mid"[..], 90.));
    let b = &m.sites()[2];
    assert_eq!((b.kind, b.limit, b.n_machines, b.marks), (Kind::Slots, Some(Limit::High), 2, 2), "its machines' marks count to the bank");
    assert_eq!((b.machines[0].game.bytes(), b.machines[1].game.bytes()), (&b"lucky_sevens"[..], &b"jacks_9_6"[..]));
    assert_eq!(b.machines[1].heading, 180.);
    let p = m.props();
    assert_eq!((p[0].key, p[0].ground, p[1].ground), (model_key(b"prop_am_chair_stool_01a"), true, false));
}

#[test]
fn model_keys_match_the_games_own_list() {
    // From ViceHook's menu/spawnlist.h.
    assert_eq!(model_key(b"ambulance"), 0x3B06_70BE_A710_2573);
    assert_eq!(model_key(b"prop_am_code_block_5x5"), 0x14FA_14D4_021F_0FF4);
    assert_eq!(model_key(b"mint_kitchen_table_01a"), 0xE3C5_275D_6537_A2DB);
    assert_eq!(model_key(b"Ambulance"), model_key(b"ambulance"));
}

#[test]
fn a_site_without_an_offer_line_offers_as_the_compiled_floor_does() {
    let mut m = Marks::EMPTY;
    m.parse(b"version 1\nsite roulette - - 10 20 7 90\nsite slots - main 0 0 7 0\n");
    let (t, b) = (&m.sites()[0], &m.sites()[1]);
    // Heading 90 turns the guests' side to the west.
    assert!(t.offer.plan_d2(point(9., 20., 7.)) < 1e-8 && t.offer.z == 7., "{:?}", t.offer);
    assert_eq!((t.radius, b.offer, b.radius), (OFFER_RADIUS, b.at, SLOT_OFFER_RADIUS));
}

#[test]
fn bad_lines_are_skipped_and_counted_with_the_first_ones_number() {
    let mut m = Marks::EMPTY;
    m.parse(b"version 1
site blackjack - - 1 2 3 0
site poker - - 1 2 3 0
mark dealer 1 2 3 0
offer 1 2 3
site craps - - 10 x 3 0
prop Bad-Name 1 2 3 0
prop ok_name 1 2 3 0 grounded
wobble
site uth - - 20 2 3 0
mark dealer 20 1.5 3 0
");
    assert_eq!(m.n, 2, "blackjack and uth");
    assert_eq!((m.bad, m.first_bad), (5, 3));
    assert_eq!(m.sites()[1].marks, 1);
    // The mark and offer under the unreadable poker site are skipped quietly with it; one before any site is bad.
    let mut m = Marks::EMPTY;
    m.parse(b"version 1\nmark dealer 1 2 3 0\n");
    assert_eq!((m.bad, m.first_bad), (1, 2));
}

#[test]
fn a_file_without_version_1_gives_nothing() {
    let mut m = Marks::EMPTY;
    m.parse(b"site blackjack - - 1 2 3 0\nversion 2\nsite blackjack - - 1 2 3 0\n");
    assert_eq!((m.n, m.bad), (0, 3));
}

#[test]
fn too_many_sites_machines_or_props_are_dropped_and_counted() {
    let mut text = String::from("version 1\n");
    for i in 0..MAX_SITES + 2 { text += &format!("site craps - - {i} 0 0 0\nmark dealer {i} 0 0 0\n"); }
    text += "site slots - main 0 0 0 0\n";
    for _ in 0..MAX_MACHINES + 1 { text += "machine neon_tides main 0 0 0 0\n"; }
    for _ in 0..MAX_PROPS + 3 { text += "prop mint_kitchen_table_01a 0 0 0 0\n"; }
    let mut m = Marks::EMPTY;
    m.parse(text.as_bytes());
    assert_eq!((m.n, m.np, m.bad), (MAX_SITES, MAX_PROPS, 0));
    assert_eq!(m.dropped, 2 + 1 + 3);
    assert_eq!(m.sites()[MAX_SITES - 1].marks, 1, "marks of dropped sites don't land on the last one");
}

#[test]
fn numbers_read_as_written() {
    for (s, v) in [(&b"0"[..], 0.), (b"-0.509", -0.509), (b"2017.89", 2017.89), (b"+3", 3.), (b"7.", 7.), (b".5", 0.5)] {
        assert_eq!(number(s), Some(v as f32), "{}", String::from_utf8_lossy(s));
    }
    for s in [&b""[..], b"-", b".", b"1.2.3", b"1e5", b"0x10", b"12a"] {
        assert_eq!(number(s), None, "{}", String::from_utf8_lossy(s));
    }
}

#[test]
fn sine_and_cosine_hold_across_the_circle() {
    for d in (-720..=720).map(|i| i as f32 * 0.5) {
        let (s, c) = sin_cos_deg(d);
        let r = (d as f64).to_radians();
        assert!((s as f64 - r.sin()).abs() < 2e-5 && (c as f64 - r.cos()).abs() < 2e-5, "{d}: {s} {c}");
    }
}

#[test]
fn the_props_centre_holds_every_prop() {
    let mut m = Marks::EMPTY;
    m.parse(b"version 1\nprop a 0 0 0 0\nprop a 10 0 0 0\nprop a 5 4 0 0\n");
    let (c, r) = m.props_centre().unwrap();
    assert!((c.x - 5.).abs() < 1e-5 && (c.y - 4. / 3.).abs() < 1e-5);
    assert!(m.props().iter().all(|p| p.at.plan_d2(c) <= r * r + 1e-3));
    assert!(Marks::EMPTY.props_centre().is_none());
}

#[test]
fn headings_go_to_the_game_in_radians() {
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    assert!(close(heading_radians(0.), 0.));
    assert!(close(heading_radians(90.), core::f32::consts::FRAC_PI_2));
    assert!(close(heading_radians(160.), 160f32.to_radians()));
    assert!(close(heading_radians(270.), -core::f32::consts::FRAC_PI_2));
    assert!(close(heading_radians(-450.), -core::f32::consts::FRAC_PI_2));
    assert!(close(heading_radians(720.), 0.));
}

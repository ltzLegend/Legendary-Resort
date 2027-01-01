//! LegendaryVenues114: three places of the resort that come alive while he is near. The yacht "The Legend", moored for good at Pier 08 (YACHT-111): a DJ, a barkeeper, a captain, guests on every deck and in
//! the tub. The chapel "The Little Legend" on the promenade (CHAPEL-113): a wedding, with an organ, bells and rose petals. The podium in the casino, "Win this ride" (PRIZE-112): a car that
//! turns, a draw for it, confetti, and the way out at the wheel.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
mod plan; #[path = "../../skybar/src/show.rs"] mod show; #[path = "../../vault/src/hud_rows.rs"] mod hud_rows;
#[cfg(not(test))] #[path = "../../skybar/src/ear.rs"] mod ear;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*; use std::collections::HashSet;
    #[test] fn the_figures_of_a_sum() {
        assert_eq!(figures(2_541_862, 9), [2, 6, 8, 1, 4, 5, 2, 10, 11]); assert_eq!(figures(25_000_000, 9), [0, 0, 0, 0, 0, 0, 5, 2, 10]);
        assert_eq!(figures(500_000, 9), [0, 0, 0, 0, 0, 5, 10, 11, 11]); assert_eq!(figures(5, 8), [5, 0, 0, 10, 11, 11, 11, 11]); assert_eq!(figures(1_003_048, 8), [8, 4, 0, 3, 0, 0, 1, 10]); assert_eq!(figures(561_820, 7), [0, 2, 8, 1, 6, 5, 10]); assert_eq!(figures(99_999_999, 7), [9, 9, 9, 9, 9, 9, 10]); }
    #[test] fn the_number_board_keeps_its_numbers() {
        let (t, f) = fell(r#"{"t":1,"open":1,"n":[7,31,36,37,0,4]}"#).unwrap(); assert_eq!((t, f.len, f.open, &f.n[..6]), (1, 6, true, &[7u8, 31, 36, 37, 0, 4][..])); assert!(fell(r#"{"t":3,"open":1,"n":[]}"#).is_none() && fell(r#"{"t":0,"open":0,"n":[38]}"#).is_none()); assert_eq!(fell(r#"{"t":0,"open":0,"n":[]}"#).unwrap().1.len, 0);
        let w = plates(&f); assert_eq!(w.len(), 8); assert_eq!((w[0].0, w[0].1), (0, 7)); assert!(w[1].2[0] > 0.0 && w[2].2[0] < 0.0 && w[4].2[0] == 0.0, "red right, black left, green between"); assert!((1..7).all(|i| i == 1 || w[i].2[1] < w[i - 1].2[1]));
        // everything lies on the glass
        for p in &w { assert!(p.2[0].abs() < 0.2 && p.2[1] > 0.07 && p.2[1] < 0.90, "{p:?}"); }
        // one more number: the old ones move down a row, only the new ones are made
        let have: Vec<_> = w.iter().map(|p| (p.0, p.1, Some(p.2))).collect(); let g = Fell { n: { let mut n = f.n; n.rotate_right(1); n[0] = 12; n }, len: 7, open: false }; let x = plates(&g); let o = deal(&have, &x);
        assert_eq!(o.iter().filter(|q| q.is_none()).count(), 3, "the hit, its row, the call"); let mut u: Vec<usize> = o.iter().flatten().copied().collect(); u.sort(); u.dedup(); assert_eq!(u.len(), 6); assert_eq!(deal(&have, &w), (0..8).map(Some).collect::<Vec<_>>());
        for b in &BOARDS { let near = [81.0, 3.0, 8.4]; if b.0[2] < 10.0 { assert!(!behind(b.0, b.1, near)); } }
    }
    #[test] fn the_tiles_lie_before_the_screens() {
        // the Ultimate's stand looks to the guests, a little to their right; its tiles lie before it, on the back they lie behind
        let (foot, turn) = ([95.32, 21.7056, 7.03], -19.0); let guest = [96.1, 25.0, 7.03]; let dealer = [95.0, 19.5, 7.03]; assert!(!behind(foot, turn, guest) && behind(foot, turn, dealer));
        let (a, t) = on_stand(foot, turn, [0.1, 1.5], -0.0266, false); assert_eq!(t, -19.0); assert!(a[1] > 21.68 && a[0] > foot[0] + 0.09 && (a[2] - 8.53).abs() < 1e-4, "{a:?}"); let (m, _) = on_stand(foot, turn, [0.0, 1.5], -0.0266, false); assert!(m[1] > foot[1] + 0.02 && m[0] > foot[0], "{m:?}");
        let (b, t) = on_stand(foot, turn, [0.1, 1.5], -0.0266, true); assert_eq!(t, 161.0); assert!(b[0] < foot[0] && b[1] < foot[1] + 0.02, "{b:?}"); }
    #[test] fn everybody_has_a_place_of_his_own() { for v in 0..60 { for n in [false, true] { for w in 0..2 { let l = list(w, v, n); let s: HashSet<usize> = l.iter().copied().collect(); assert_eq!(s.len(), l.len()); for &i in &l { assert!(PEOPLE[i].venue == w && !his(i)); } assert!(l.len() <= 30, "{}", l.len()); if w == CHAPEL { for d in [Does::Bride, Does::Groom, Does::Officiant, Does::Camera] { assert_eq!(l.iter().filter(|&&i| PEOPLE[i].does == d).count(), 1); } } else { assert!(l.iter().any(|&i| PEOPLE[i].does == Does::Decks)); assert_eq!(l.iter().filter(|&&i| PEOPLE[i].does == Does::Drink).count(), 2); } } } } }
    #[test] fn the_activities_exist() { let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let l: HashSet<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..PEOPLE.len() { for turn in 0..12 { for n in [false, true] { let a = act(i, turn, n); assert!(l.contains(a), "{a}"); } assert!(stay(i, turn) > 15.0); } } }
    #[test] fn some_places_stay_his() { let n = |d: Does| (0..PEOPLE.len()).filter(|&i| his(i) && PEOPLE[i].does == d).count(); assert_eq!((n(Does::Stool), n(Does::Cards), n(Does::Sofa), n(Does::Sun), n(Does::Spa), n(Does::Pew)), (1, 1, 1, 1, 2, 3)); }
    #[test] fn nobody_stands_in_the_way() { // from the gangway over the aft deck to the bar; through the chapel's door up to the couple
        let ways: [&[[f32; 2]]; 2] = [&[[92.2, 106.4], [90.6, 106.6], [89.6, 107.9], [87.8, 108.75], [86.6, 108.9]], &[[-57.5, 159.8], [-60.0, 159.8], [-62.6, 159.8]]];
        for (v, w) in ways.iter().enumerate() { for q in w.windows(2) { for k in 0..=20 { let t = k as f32 / 20.0; let p = [q[0][0] + (q[1][0] - q[0][0]) * t, q[0][1] + (q[1][1] - q[0][1]) * t]; for a in PEOPLE.iter().filter(|a| a.venue == v && !a.does.sits() && a.at[2] < 5.5) { let g = (a.at[0] - p[0]).hypot(a.at[1] - p[1]); assert!(g > 0.55, "{:?} {:?} {g}", a, p); } } } } }
    #[test] fn far_away_is_far_away() { assert!(off(YACHT, [87.0, 104.0, 4.85]) < 2.0 && off(YACHT, [87.0, 104.0, 26.8]) > 200.0); assert!(off(CHAPEL, [-54.0, 160.0, 4.45]) < 10.0); assert!(aboard([87.75, 106.9, 4.85]) && aboard([88.0, 99.0, 8.6]) && !aboard([94.1, 106.4, 4.55])); let w = local(world([87.0, 104.0, 4.85])); assert!(gap(w, [87.0, 104.0, 0.0]) < 0.01); let h = heading([0.0, -1.0]).to_degrees().rem_euclid(360.0); assert!((h - 340.0).abs() < 0.01); }
    #[test] fn the_draw_is_honest() { let mut n = 0; for d in 0..400 { let w = number(d); assert!((1..=TICKETS).contains(&w)); for k in 0..100u32 { if 1 + mix(k * 7919 + d, k ^ 31) % TICKETS == w { n += 1; } } } let share = n as f32 / 40000.0; assert!((share - 1.0 / TICKETS as f32).abs() < 0.004, "{share}");
        for his in 1..=TICKETS { let mut last = 0; let mut changes = 0; let mut t = 0.0; while t < ROLL + 1.0 { let s = shown(t, his); assert!((1..=TICKETS).contains(&s)); if s != last { changes += 1; last = s; } t += 0.02; } assert_eq!(last, his); assert!(changes > 15, "{changes}"); } }
    #[test] fn the_confetti_comes_down() { let (a, _, s) = flight(0.0); assert!(a.abs() < 0.01 && s == 1.0); let top = (0..400).map(|k| flight(k as f32 * 0.02).0).fold(0.0f32, f32::max); assert!((2.2..2.7).contains(&top), "{top}"); assert!(flight(5.0).0 < 0.0 && flight(FLIGHT).2 == 0.0); }
    #[test] fn he_reaches_the_ropes() { assert!(at_ropes([77.30, 14.95 - 3.9, 7.03]) && !at_ropes([77.30, 14.95 - 6.0, 7.03]) && !at_ropes([77.30, 14.95 - 3.9, 12.03]) && !at_ropes(PODIUM)); for m in MOUTHS { assert!(gap(m.0, PODIUM) < 3.4, "{:?}", m); } for l in PRIZE_LAMPS { assert!(gap(l.0, PODIUM) < 3.4); } }
    #[test] fn the_settings_are_read() { let s = Settings::read("yacht no\nstool 0.1 -0.2\nprice 250 # dollars\nchapel_power 10 20\nveil 1 2 3 4 5 6\ncar 0.1 0 0\nspeaker AB09F043\nsay yes\ndo lucky 3\n"); assert_eq!((s.on, s.shift[1], s.price, s.chapel, s.bridal[0][5], s.car[0], s.say, s.todo.as_str()), ([false, true, true], [0.1, -0.2], 250, [10.0, 20.0], 6.0, 0.1, true, "do lucky 3".trim_start_matches("do "))); }
    #[test] fn the_lamps_stay_on_board() { for b in 0..200 { for i in 0..YACHT_LAMPS.len() + MOVERS { let l = light(i, b, b as f32 * 0.47, 1.0); assert!((83.0..=92.5).contains(&l.at[0]) && (90.0..=113.0).contains(&l.at[1]) && l.power <= 2.0 && l.reach < 6.0); } } assert_eq!(dark(12, 0), 0.0); assert_eq!(dark(23, 0), 1.0); assert_eq!(dark(3, 0), 1.0); }
}

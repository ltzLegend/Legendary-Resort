//! LegendarySuites85: the three suites on the 6th floor of the hotel wing (601 Sapphire, 602 Afterglow, 603 Golden Hour) and their corridor.
//! Doors that open before him, the lamps and a second light for every suite, soft music, a bed to sleep in until morning, and in Afterglow
//! a party that comes up when he calls it. The models are LegendaryArt41's and this plugin's own; no file of the game is touched.
#![allow(non_snake_case, static_mut_refs)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask;
#[cfg(not(test))] #[path = "../../common/bound.rs"] mod bound;
mod floor;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::floor::*;
    #[test] fn where_he_is() {
        assert_eq!(whereis([-65.8, 95.2, FL]), Where::Hall); assert_eq!(whereis(at(0, 4.0, 3.0, 0.0)), Where::Suite(0)); assert_eq!(whereis(at(1, 0.3, 0.8, 0.0)), Where::Suite(1)); assert_eq!(whereis(at(2, 8.0, 6.0, 0.14)), Where::Suite(2));
        assert_eq!(whereis([-60.0, 99.0, 26.79]), Where::Away, "the penthouse above"); assert_eq!(whereis([0.0, 0.0, 7.03]), Where::Away); assert_eq!(whereis([-60.0, 99.0, 4.45]), Where::Away);
        let p = at(1, 3.0, 2.0, 0.5); let q = local(world(p)); for i in 0..3 { assert!((p[i] - q[i]).abs() < 0.001); }
    }
    #[test] fn headings_are_the_games() {
        // to the pools' side: 160 degrees; toward +x: 250; toward -x: 70 (measured at the game's machines)
        for (a, b, want) in [([0., 0.], [0., 1.], 160.0f32), ([0., 0.], [1., 0.], 250.0), ([0., 0.], [-1., 0.], 70.0), ([0., 0.], [0., -1.], 340.0)] { let h = heading(toward(a, b)).to_degrees().rem_euclid(360.0); assert!((h - want).abs() < 0.1, "{a:?} {b:?} {h}"); }
        // a step along the heading leads there
        let (a, b) = ([-60.0f32, 99.0f32], [-57.0f32, 101.0f32]); let h = heading(toward(a, b)); let w = world([a[0], a[1], 0.]); let q = local([w[0] - h.sin(), w[1] + h.cos(), 0.]); let g = |p: [f32; 2]| (p[0] - b[0]).hypot(p[1] - b[1]); assert!(g([q[0], q[1]]) < g(a) - 0.99);
    }
    #[test] fn a_door_opens_before_him_and_falls_shut_behind_him() {
        let mut d = Door::default(); let mut said = vec![]; let mut t = 0.0f32; while t < 12.0 { let far = if t < 1.0 { 5.0 } else if t < 6.0 { 1.0 } else { 6.0 }; let s = d.step(0.02, far); if s != Said::Nothing { said.push((s, t)); } if t > 2.0 && t < 6.0 { assert!((d.turn().to_degrees() - 88.0).abs() < 0.1); } t += 0.02; }
        assert_eq!(said.iter().map(|s| s.0).collect::<Vec<_>>(), [Said::Opens, Said::Shuts]); assert!(said[1].1 > 6.6 && said[1].1 < 7.0 && d.turn() == 0.0);
        // it is open before he reaches it: he walks 1.5 m a second and stops nowhere
        let mut d = Door::default(); let mut far = 3.0f32; while far > 0.45 { d.step(1.0 / 60.0, far); far -= 1.5 / 60.0; } assert!(d.a > 0.99, "{}", d.a);
    }
    #[test] fn lamps_hang_in_their_rooms() {
        assert_eq!(LAMPS.len(), 30); for l in LAMPS { let w = whereis([l.at[0], l.at[1], FL]); assert_eq!(w, if l.room == 3 { Where::Hall } else { Where::Suite(l.room) }, "{}", l.name); assert!(l.at[2] > FL + 0.4 && l.at[2] < FL + 2.6 && l.reach > 1.0 && l.reach < 6.0); for on in [0.0, 0.5, 1.0] { let (k, c) = scene(l, on, 12.3); assert!(k >= 0.0 && k < 5.0 && c.iter().all(|v| (0.0..=255.0).contains(v))); } assert_eq!(scene(l, 0.0, 3.0).0, 1.0); }
        for r in 0..4 { assert!(LAMPS.iter().filter(|l| l.room == r).count() <= 9); }
    }
    #[test] fn the_party_has_room_to_dance() {
        for i in 0..GUESTS { let (a, look, does) = guest(i); assert_eq!(whereis([a[0], a[1], FL]), Where::Suite(1), "{i}"); assert!(look.is_finite()); for k in 0..i { let (b, _, o) = guest(k); let g = (a[0] - b[0]).hypot(a[1] - b[1]); assert!(g > if does == Does::Sit && o == Does::Sit { 0.8 } else { 1.0 }, "{i} {k} {g}"); }
            if does == Does::Dance { let (u, v) = (a[0] - XS, a[1] - D0[1]); assert!(!(u < 5.45 && v > 3.35), "{i} dances on the bed"); assert!(v < 5.2 && !(u > 6.7 && v < 2.2), "{i} {u} {v}"); } }
        let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let l: Vec<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..GUESTS { for n in 0..12 { assert!(l.contains(&act(i, n)), "{}", act(i, n)); } }
    }
    #[test] fn the_corridors_people_leave_the_way_free() { for i in GUESTS..GUESTS + CREW { let (a, look, does) = guest(i); assert_eq!((whereis(a), does), (Where::Hall, Does::Crew)); assert!(look.is_finite()); for k in 0..3 { let d = door_at(k); assert!((a[0] - d[0]).hypot(a[1] - d[1]) > 1.0); } assert!((a[0] + 65.55f32).hypot(a[1] - 96.55) > 1.5, "where he steps out"); } let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; for i in GUESTS..GUESTS + CREW { assert!(t.lines().any(|l| l.trim() == act(i, 0)), "{}", act(i, 0)); } }
    #[test] fn the_floor_follows_the_beat() { let mut seen = [false; 4]; for b in 0..16 { seen[tiles(b)] = true; } assert!(seen.iter().all(|s| *s)); let (b, k) = beat(BEAT * 10.25); assert_eq!(b, 10); assert!((k - 0.75).abs() < 0.01); for i in 0..SHOW { let (p, _, r, w) = show(i, 7.7); assert_eq!(whereis([p[0], p[1], FL]), Where::Suite(1)); assert!(r > 1.0 && w >= 0.0); } }
    #[test] fn he_sleeps_until_morning_or_until_the_evening() { assert_eq!(sleep(22, 30), (9, 30, true)); assert_eq!(sleep(2, 0), (6, 0, true)); assert_eq!(sleep(13, 15), (6, 45, false)); assert_eq!(sleep(18, 0), (14, 0, true)); assert_eq!(sleep(7, 0), (13, 0, false));
        assert_eq!(by_bed(at(0, 5.6, 4.5, 0.0)), Some(0)); assert_eq!(by_bed(at(2, 4.0, 3.2, 0.0)), Some(2)); assert_eq!(by_bed(at(1, 7.0, 4.5, 0.0)), None); assert_eq!(by_bed([-65.8, 95.0, FL]), None); }
    #[test] fn one_question_at_a_time() { for k in 0..3 { for i in 0..90 { for j in 0..70 { let p = at(k, i as f32 * 0.1, j as f32 * 0.1, 0.0); assert!(!(by_bed(p).is_some() && by_switch(p).is_some()), "{p:?}"); } } } assert_eq!(by_switch(at(1, 7.7, 2.1, 0.0)), Some(1)); assert_eq!(by_switch(at(0, 5.3, 0.9, 0.0)), Some(0)); }
    #[test] fn night_and_day() { assert_eq!((dark(12, 0), dark(23, 0), dark(18, 30), dark(5, 30)), (0.0, 1.0, 0.5, 0.5)); }
}

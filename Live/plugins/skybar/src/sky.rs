//! LegendarySky107: the Sky Bar on the roof of the west wing and the helipad on the roof of the casino. Both places are the other agent's SKY-107 and HELI-108; this makes them live:
//! guests on the jewelled floor, at the bar, round the fire and at the pool's edge, two barkeepers, a DJ with music of his own, lamps on the beat, flames, a windsock in the wind, a helicopter.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask;
#[cfg(not(test))] #[path = "../../common/bound.rs"] mod bound;
mod plan; mod show;
#[cfg(not(test))] mod ear;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*; use std::collections::HashSet;
    const FULL: Crowd = [14, 8, 5, 10, 12, 2, 6];
    #[test] fn everybody_has_a_place_of_his_own() { for v in 0..60 { for c in [Settings::default().day, Settings::default().night, FULL] { let l = list(v, c); assert_eq!(l.len(), 3 + c.iter().sum::<usize>(), "{c:?}"); assert_eq!(l.iter().collect::<HashSet<_>>().len(), l.len()); assert_eq!(l[0], DJ); assert!(HIS.iter().all(|h| !l.contains(h)) && l.iter().all(|&i| i < PEOPLE)); assert!(l.len() <= 64); } } assert!(Settings::default().night.iter().sum::<usize>() + 3 <= 44); }
    #[test] fn the_activities_exist() { let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let l: HashSet<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..PEOPLE { for turn in 0..12 { for n in [false, true] { let a = act(i, turn, n); assert!(l.contains(a), "{a}"); } } } for a in UP { assert!(l.contains(a), "{a}"); } }
    #[test] fn two_who_talk_look_at_each_other() { for q in GROUPS.chunks(2) { let (a, b) = (&q[0], &q[1]); let g = (b.0[0] - a.0[0]).hypot(b.0[1] - a.0[1]); assert!(g > 0.7 && g < 1.3, "{g}"); let t = ((b.0[0] - a.0[0]) * a.1[0] + (b.0[1] - a.0[1]) * a.1[1]) / g; let u = ((a.0[0] - b.0[0]) * b.1[0] + (a.0[1] - b.0[1]) * b.1[1]) / g; assert!(t > 0.8 && u > 0.8, "{t} {u}"); } }
    #[test] fn nobody_stands_in_his_way() { // the way from the lift to the floor and on to the fire (SKY-107, layout.json)
        let way: [[f32; 2]; 10] = [[-64.8, 88.91], [-63.58, 89.06], [-63.67, 90.24], [-63.67, 91.64], [-62.75, 92.89], [-61.58, 93.39], [-61.38, 101.1], [-61.05, 104.4], [-63.46, 106.85], [-63.46, 107.08]]; for i in 0..PEOPLE { let (p, _, d) = who(i); if matches!(d, Does::Dance) { continue } for w in way.windows(2) { for k in 0..40 { let t = k as f32 / 39.0; let q = [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]; let g = (p[0] - q[0]).hypot(p[1] - q[1]); assert!(g > 0.60, "{i} {p:?} {q:?} {g}"); } } } }
    #[test] fn he_is_up_here_only_up_here() { assert!(inside([-61.0, 99.5, FLOOR]) && !inside([-61.0, 99.5, 26.8]) && !inside([-61.0, 99.5, 23.6]) && !inside([-54.0, 99.5, FLOOR])); assert_eq!(off([-61.0, 99.5, FLOOR]), 0.0); assert!(off([-61.0, 99.5, 26.79]) > 900.0 && off([-60.0, 99.0, 4.47]) > 900.0); for i in 0..PEOPLE { let (p, _, _) = who(i); assert!(inside([p[0], p[1], FLOOR]), "{p:?}"); } }
    #[test] fn the_lamps_stay_over_the_roof() { for b in 0..200 { for i in 0..LAMPS.len() + MOVERS { let l = light(i, b, b as f32 * 0.47, 1.0); assert!(l.at[0] > -66.7 && l.at[0] < -55.4 && l.at[1] > 85.0 && l.at[1] < 114.0 && l.at[2] > 31.9 && l.at[2] < 34.6 && l.power <= 2.0 && l.power > 0.0, "{i} {l:?}"); } } }
    #[test] fn one_looks_where_the_marker_says() { let h = heading([0.0, -1.0]).to_degrees().rem_euclid(360.0); assert!((h - 340.0).abs() < 0.01, "{h}"); let w = local(world([-61.75, 107.6, 5.0])); assert!((w[0] + 61.75).abs() < 0.001 && (w[1] - 107.6).abs() < 0.001); }
    #[test] fn the_helicopter_comes_and_goes() {
        assert_eq!(bird(Bird::None, 400.0, None, false), (Bird::None, Order::Nothing)); assert_eq!(bird(Bird::None, 120.0, None, false), (Bird::Parked, Order::Make)); assert_eq!(bird(Bird::Parked, 20.0, Some(0.1), false), (Bird::Parked, Order::Nothing)); assert_eq!(bird(Bird::Parked, 200.0, Some(0.1), false), (Bird::None, Order::Delete));
        // he flies away in it, however far: it is never deleted under him, and no second one is made
        let mut b = Bird::Parked; for d in [5.0, 30.0, 200.0, 2000.0] { let (n, o) = bird(b, d, Some(d), true); assert_eq!(o, Order::Nothing); b = n; } assert_eq!(b, Bird::Gone); assert_eq!(bird(b, 2.0, Some(2.0), true), (Bird::Gone, Order::Nothing));
        // he lands it at home again; he leaves it in town and comes back on foot; it is lost at sea
        assert_eq!(bird(b, 3.0, Some(1.0), false), (Bird::Parked, Order::Nothing)); assert_eq!(bird(b, 900.0, Some(1500.0), false), (Bird::None, Order::Forget)); assert_eq!(bird(b, 900.0, None, false), (Bird::None, Order::Nothing)); assert_eq!(bird(b, 3000.0, Some(3000.0), true), (Bird::Gone, Order::Nothing));
    }
    #[test] fn the_wind_is_never_wild() { let mut t = 0.0; let mut old = wind(0.0); while t < 900.0 { t += 0.04; let w = wind(t); assert!(w.abs() < 60.0 && (w - old).abs() < 0.6, "{t} {w} {old}"); old = w; } }
    #[test] fn the_settings_are_read() { let s = Settings::read("music 0.5\nguests_night 14 8 5 10 12 2 6 # all\npit 0.05 -0.1\nspeaker AB09F043\ncopter no\nsay yes\n"); assert_eq!((s.music, s.night, s.pit, s.speaker, s.copter, s.say), (0.5, FULL, [0.05, -0.1], 0xAB09F043, false, true)); }
}

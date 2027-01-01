//! LegendaryClub86: BACKSTAGE, the club at the pool deck. The room is the other agent's Club-Backstage-82; this makes it live: the crowd, the bouncers, the bar, the DJ at
//! two turntables, four floors and four pictures that change on the beat of the music that really plays, three crystal rings that rise and fall over the floor, lamps, sparks.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask;
mod plan; mod show;
#[cfg(not(test))] mod ear;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*; use std::collections::HashSet;
    #[test] fn everybody_has_a_place_of_his_own() { for v in 0..60 { for c in [Settings::default().day, Settings::default().night, Crowd { dance: 25, booth: 20, stool: 6 }] { let l = list(v, c); assert_eq!(l.len(), 5 + c.dance + c.booth + c.stool); assert_eq!(l.iter().collect::<HashSet<_>>().len(), l.len()); assert_eq!(&l[..5], &[60, 61, 62, 58, 59]);
        assert!(!l.contains(&HIS_DANCE) && HIS_BOOTH.iter().all(|b| !l.contains(&(26 + b))) && HIS_STOOLS.iter().all(|s| !l.contains(&(50 + s)))); assert!(l.iter().all(|&i| i < PEOPLE)); assert!(l[..GLIMPSE].iter().filter(|&&i| i < 26).count() >= 1); } } }
    #[test] fn the_activities_exist() { let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let l: HashSet<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..PEOPLE { for turn in 0..12 { for n in [false, true] { let a = act(i, turn, n); assert!(l.contains(a), "{a}"); } } } for a in UP { assert!(l.contains(a), "{a}"); } }
    #[test] fn the_crystal_never_leaves_its_way() { for i in 0..3 { let mut k = 0.0; while k < 400.0 { let r = ring(i, k); assert!(r.abs() <= SWING, "{i} {k} {r}"); k += 0.05; } } assert!(RINGS[0] - RINGS[1] > 0.4); }
    #[test] fn the_pictures_change_on_the_beat() { let (mut n, mut last) = (0, 9); for h in 0..768 { let c = cue(h); assert!(c < 4 && picture(h) < 4); if c != last { n += 1; assert!(h % 4 == 0 || h % 64 == 0 || drop(h / 2) || drop((h - 1) / 2)); last = c; } } assert!(n > 180, "{n}"); }
    #[test] fn he_is_inside_only_inside() { assert!(inside([-61.75, 100.0, 4.47]) && !inside([-54.0, 97.6, 4.45]) && !inside([-61.0, 99.5, 23.6]) && !inside([-61.0, 99.5, 26.8])); assert_eq!(off([-61.75, 100.0, 5.0]), 0.0); assert!((off([-44.9, 97.6, 4.45]) - 10.0).abs() < 0.01); assert!(off([0.0, 0.0, 7.03]) > 100.0 && off([-60.0, 99.0, 23.6]) > 900.0); }
    #[test] fn nobody_stands_in_his_way() { let l = list(3, Crowd { dance: 25, booth: 20, stool: 6 }); for k in 0..60 { let p = [-54.2 - k as f32 * 0.14, 97.6]; for &i in &l { let (w, _, _) = who(i); let g = (w[0] - p[0]).hypot(w[1] - p[1]); assert!(g > 0.55, "{i} {w:?} {p:?} {g}"); } } }
    #[test] fn the_lamps_keep_to_the_room() { for b in 0..200 { for i in 0..LAMPS.len() + MOVERS { let l = light(i, b, b as f32 * 0.47, 1.0); assert!(l.at[0] > -67.0 && l.at[0] < -54.3 && l.at[1] > 90.0 && l.at[1] < 110.4 && l.at[2] > 5.5 && l.at[2] < 9.0 && l.power <= 2.0 && l.power > 0.0, "{i} {l:?}"); } } }
    #[test] fn one_looks_where_the_marker_says() { let h = heading([0.0, -1.0]).to_degrees().rem_euclid(360.0); assert!((h - 340.0).abs() < 0.01, "{h}"); let h = heading([-1.0, 0.0]).to_degrees().rem_euclid(360.0); assert!((h - 70.0).abs() < 0.01, "{h}"); let w = local(world([-61.75, 107.6, 5.0])); assert!((w[0] + 61.75).abs() < 0.001 && (w[1] - 107.6).abs() < 0.001); }
    #[test] fn the_settings_are_read() { let s = Settings::read("music 0.5\nguests_night 25 20 6 # all\nbooth 0.05 -0.1\nhold 2\nspeaker AB09F043\n"); assert_eq!((s.music, s.night, s.booth, s.hold, s.speaker), (0.5, Crowd { dance: 25, booth: 20, stool: 6 }, [0.05, -0.1], 2, 0xAB09F043)); }
}

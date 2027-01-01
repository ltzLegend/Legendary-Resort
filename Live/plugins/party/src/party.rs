//! LegendaryParty82: the pool stage. Boards with a light wall, a glass floor that lights up, a gantry with lamps and mirror balls, the DJ at the
//! game's own decks, a crowd that dances, and the game's own stations out of the game's own loudspeakers. Lamps and pictures follow the drum.
#![allow(non_snake_case, static_mut_refs)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask;
mod show;
#[cfg(not(test))] mod ear;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::show::*;
    /// The pieces are found by their number: what is added to the stage's things moves the first wave of the hotel wing.
    #[test] fn the_wing_begins_after_the_things() { let g = include_str!("game.rs"); let n = include_str!("things.in").matches("p(0x").count(); let v = |k: &str| -> usize { let i = g.find(&format!("const {k}: usize = ")).unwrap() + k.len() + 16; g[i..].split(';').next().unwrap().trim().parse().unwrap() }; assert_eq!(v("FLOOR"), v("WALL") + 32); assert_eq!(v("THINGS"), v("FLOOR") + 4); assert_eq!(v("WING"), v("THINGS") + n); }
    #[test] fn guests_have_room_and_leave_his_place_free() {
        for i in 0..GUESTS { let (a, _) = spot(i); assert!(gap(a, HIS) > 1.25, "{i}"); assert!(a[1] > 3.4 && a[1] < 11.2 && a[0] > -4.6 && a[0] < 6.0); for k in 0..i { assert!(gap(a, spot(k).0) > 1.0, "{i} {k} {}", gap(a, spot(k).0)); }
            for q in [[-3.28, 2.88], [4.48, 2.88], [4.48, 9.72], [-3.28, 9.72]] { assert!(gap(a, [q[0], q[1], 0.]) > 0.55, "{i} stands in a tower {}", gap(a, [q[0], q[1], 0.])); } }
    }
    #[test] fn the_wing_lies_in_the_frame_of_the_site() { let (at, turn) = home(); let w = world(site(at)); assert!((w[0] + 116.05).abs() < 0.001 && (w[1] - 3119.125).abs() < 0.001 && w[2].abs() < 0.001, "{w:?}"); assert!((yaw(turn).to_degrees() - 340.0).abs() < 0.001); }
    #[test] fn the_stage_lies_where_it_was_planned() { let e = site([0., 2.5, 0.]); assert!((e[0] + 7.95).abs() < 0.03 && (e[1] - 52.56).abs() < 0.03, "{e:?}"); let w = world(e); let b = unworld(w); assert!((b[0] - e[0]).abs() < 0.01 && (b[1] - e[1]).abs() < 0.01);
        // looking to the crowd: a step along the heading leads to the crowd
        let y = yaw(0.0); let s = site([0., 0., 0.]); let w = world(s); let g = unworld([w[0] - y.sin(), w[1] + y.cos(), 0.]); let q = site([0., 1., 0.]); assert!(gap(g, q) < 0.02, "{g:?} {q:?}"); }
    #[test] fn pictures_and_tiles_stay_in_their_sets() { for h in 0..2000u32 { assert!(picture(h) < 16); assert!(tiles(h) < 4); } let mut seen = [false; 16]; for h in 0..512 { seen[picture(h)] = true } assert!(seen.iter().all(|s| *s)); }
    #[test] fn the_clock_follows_the_pulse() {
        let mut c = Clock::new(); let mut t = 0.0f32; let mut at = vec![]; while t < 40.0 { t += 0.02; if c.step(0.02, Some((0.4688, t % 0.4688))) && t > 10.0 { at.push(t) } } let n = at.len() as f32 / 30.0 * 60.0; assert!((n - 128.0).abs() < 3.0, "{n}");
        for a in &at { let q = a % 0.4688; assert!(q < 0.06 || q > 0.41, "{a} is {q} off"); }
        let b = c.beat; for _ in 0..500 { c.step(0.02, None); } assert!((c.beat - b) >= 19, "{}", c.beat - b);
    }
    #[test] fn the_ear_finds_the_pulse_of_real_recordings() {
        let Ok(b) = std::fs::read("/tmp/house.wav") else { return }; let s: Vec<i16> = b[44..].chunks_exact(4).map(|c| ((i16::from_le_bytes([c[0], c[1]]) as i32 + i16::from_le_bytes([c[2], c[3]]) as i32) / 2) as i16).collect();
        for (a, name, bpm) in [(2.5, "house", 128.), (16.5, "hits", 111.), (30.5, "indie", 130.), (44.5, "reggaeton", 104.), (86.5, "house 2", 127.)] { let mut e = Ear::new(24000.); e.span = span(["house", "hits", "indie", "reggaeton"].iter().position(|k| name.starts_with(k)).unwrap()); let mut l = vec![]; for x in s[(a * 24000.) as usize..((a + 11.5) * 24000.) as usize].iter() { if e.hear(*x as f32 / 32768.) { l.push(e.pulse.map_or(0., |p| 60. / p.0)) } }
            eprintln!("{name} ({bpm} beats a minute): heard {:?} sure {:.2}", l.iter().map(|x| x.round() as i32).collect::<Vec<_>>(), e.sure); }
    }
    #[test] fn every_room_has_its_music_and_loudspeakers_inside() {
        let name = |p: V| house_room(p).map(|i| HOUSE[i].name); assert_eq!(name([80., 8., 7.03]), Some("casino")); assert_eq!(name([0., -5., 2.4]), Some("lobby")); assert_eq!(name([30., 14., 7.03]), Some("lobby")); assert_eq!(name([25., 26., 7.03]), Some("gym")); assert_eq!(name([95., 22., 12.03]), Some("lounge")); assert_eq!(name([60., 0., 12.03]), Some("high limit rooms")); assert_eq!(name([20., 6., 7.03]), None); assert_eq!(name([-10., 60., 4.45]), None);
        for r in &HOUSE { assert!(!r.at.is_empty()); for a in r.at { assert!(r.zones.iter().any(|z| a[0] > z[0] && a[0] < z[1] && a[1] > z[2] && a[1] < z[3] && a[2] > z[4] && a[2] < z[5] + 1.5), "{}", r.name); } }
    }
    #[test] fn the_light_wall_is_soft_from_dusk_to_dawn() { assert!(sunny(12, 0) && sunny(17, 40) && sunny(7, 0)); assert!(!sunny(17, 50) && !sunny(18, 35) && !sunny(23, 0) && !sunny(3, 0) && !sunny(6, 30)); }
    #[test] fn settings() { let s = Settings::read("music 0.5\nguests_night 99 # many\nspeaker DC791544\nlamps x\n"); assert_eq!((s.music, s.night, s.speaker, s.lamps), (0.5, GUESTS, 0xDC791544, 1.0)); }
    #[test] fn the_club_is_another_room() { assert!(clubbing([-61.7, 100.0, 5.5]) && !clubbing([-54.5, 97.6, 5.5]) && !clubbing([-61.0, 99.5, 24.6]) && !clubbing([-10.0, 54.0, 5.5])); assert!(boarding([-53.0, 60.0, 5.5]) && boarding([-50.0, 56.5, 5.5]) && !boarding([-45.5, 63.0, 5.5]) && !boarding([-53.0, 60.0, 12.0])); }
}

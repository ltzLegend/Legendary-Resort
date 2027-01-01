//! LegendaryFountains68: a water show on the lagoon, in the tradition of the great resorts, and living water in the basins of the gate signs.
//! Everything is the game's own water; this plugin only opens and closes the taps, sets the lights and keeps the time.
#[cfg(not(test))] #[path = "../common/ask.rs"] mod ask;
mod show;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::show::*;
    fn all() -> Vec<Nozzle> { (0..JETS).map(nozzle).collect() }
    #[test] fn nozzles_stand_in_the_lagoon_and_apart() {
        let n = all(); assert_eq!(n.len(), 29);
        for a in &n { let r = gap(a.at, [HUB[0], HUB[1], 0.0]); assert!((50.0..70.0).contains(&r), "{r}"); assert_eq!(a.at[2], WATER); assert!(a.at[1] > 135.0); }
        for i in 0..n.len() { for k in 0..i { assert!(gap(n[i].at, n[k].at) > 1.6, "{i} {k} {}", gap(n[i].at, n[k].at)); } }
        assert!((n[0].u + 1.0).abs() < 1e-6 && (n[ROW - 1].u - 1.0).abs() < 1e-6);
    }
    #[test] fn the_halls_are_quiet() { assert_eq!((through([78.8, 13.2, 7.03]), through([0.0, -5.0, 2.3]), through([75.7, 5.3, 12.03]), through([25.0, 26.0, 7.03])), (0.0, 0.0, 0.0, 0.0)); assert_eq!((through([15.0, 55.0, 4.45]), through([-54.0, 96.0, 26.8])), (1.0, 1.0)); assert!(through([0.0, -60.0, 2.3]) < 0.3 && through([-60.0, 100.0, 26.8]) < 0.3); }
    #[test] fn the_row_is_even_about_the_middle() { for i in 0..ROW / 2 { let (a, b) = (nozzle(i), nozzle(ROW - 1 - i)); assert!((a.u + b.u).abs() < 1e-6 && (a.at[0] + b.at[0] - 2.0 * HUB[0]).abs() < 1e-3 && (a.at[1] - b.at[1]).abs() < 1e-3); } }
    #[test] fn pressure_is_always_between_nothing_and_full() {
        for n in all() { let mut t = 0.0; while t < LENGTH + 2.0 { let p = show(&n, t); assert!(p.is_finite() && (0.0..=1.0).contains(&p)); assert!((0.2..0.6).contains(&idle(&n, t * 40.0))); t += 0.02; } }
    }
    #[test] fn water_follows_without_jumps_and_the_finale_is_full() {
        let n = all(); let dt = 1.0 / 60.0; let mut now: Vec<f32> = n.iter().map(|n| idle(n, 0.0)).collect(); let mut top = vec![0.0f32; n.len()]; let mut t = 0.0; let mut big = 0.0f32;
        while t < LENGTH { for (i, a) in n.iter().enumerate() { let v = follow(now[i], show(a, t), dt); assert!((v - now[i]).abs() <= 2.6 * dt + 1e-6); now[i] = v; if (86.0..96.0).contains(&t) { top[i] = top[i].max(v); } } big = big.max(roar(&now)); t += dt; }
        assert!(top.iter().all(|&v| v > 0.985), "{top:?}"); assert!(big > 0.95);
        for (i, a) in n.iter().enumerate() { assert!((now[i] - idle(a, 0.0)).abs() < 0.22, "{i}: {} {}", now[i], idle(a, 0.0)); }
    }
    #[test] fn every_movement_has_its_own_face() { let n = all(); let at = |t: f32| n.iter().map(|a| show(a, t)).collect::<Vec<_>>(); for (a, b) in [(4.0, 15.0), (15.0, 30.0), (30.0, 45.0), (45.0, 58.0), (58.0, 70.0), (70.0, 82.0), (82.0, 91.0)] { let (x, y) = (at(a), at(b)); assert!(x.iter().zip(&y).map(|(p, q)| (p - q).abs()).sum::<f32>() > 1.5, "{a} {b}"); } }
    #[test] fn lights_are_few_and_never_wrong() {
        assert_eq!((0..JETS).filter(|&i| lit(i)).count(), 13);
        for n in all() { for k in 0..1100 { let t = k as f32 * 0.1; let (_, s) = light(&n, (t < LENGTH).then_some(t), t, 1.0); assert!(s.is_finite() && (0.0..=1.2).contains(&s)); } }
    }
    #[test] fn a_new_hour_starts_it_once() {
        let mut w = Watch::new(&[18, 20]); assert_eq!(w.step(18, 0.1), None); assert_eq!(w.step(19, 0.1), None); assert_eq!(w.step(20, 0.1), Some(0.0)); let mut n = 0; while w.step(20, 0.1).is_some() { n += 1; assert!(n < 2000); }
        assert!((1030..1050).contains(&n), "{n}"); for _ in 0..50 { assert_eq!(w.step(20, 0.1), None); } w.ask(); assert_eq!(w.step(21, 0.1), Some(0.1)); w.ask(); assert!(w.step(21, 0.1).unwrap() > 0.15);
    }
    #[test] fn dark_at_night_only() { assert_eq!(dark(12, 0), 0.0); assert_eq!(dark(21, 0), 1.0); assert_eq!(dark(2, 30), 1.0); assert_eq!(dark(8, 0), 0.0); assert!(dark(19, 0) > 0.2 && dark(19, 0) < 0.9); assert!(dark(6, 0) > 0.2 && dark(6, 0) < 0.9); }
    #[test] fn it_starts_from_the_rail_and_from_the_bank() { assert!(at_start([-54.2, 95.2, 26.8])); assert!(!at_start([-54.2, 98.0, 26.8])); assert!(!at_start([-54.2, 95.2, 4.5])); assert!(at_start([29.4, 135.4, 4.5])); assert!(!at_start([29.4, 120.0, 4.5])); assert!(!at_start([29.4, 151.0, 4.3])); }
    #[test] fn gate_jets_stand_in_the_basins() { for i in 0..GATE_JETS { let (p, g) = (thin(i), GATES[i / THIN]); let (u, v) = (p[0] - g[0], g[1] - p[1]); assert!(u.abs() < 2.1 && (0.45..0.8).contains(&v) && (p[2] - g[2] - 0.62).abs() < 1e-3); assert!(v < 0.98 - 0.09 * u * u + 0.05, "{u} {v}"); } }
    #[test] fn settings_read_and_bad_ones_keep_their_values() {
        let s = Settings::read("strength 0.8 # note\nlight 3\nhours 20 22 99 -1\nnow 4\nrange nan\nvolume 7\nfoo 3\ngate"); assert_eq!((s.strength, s.light, s.now, s.volume), (0.8, 3.0, 4, 1.0)); assert_eq!(s.hours, [20, 22]); assert_eq!((s.range, s.gate), (Settings::default().range, Settings::default().gate)); assert_eq!(Settings::read(""), Settings::default());
    }
}

//! LegendaryRotor41: the revolving door to the pools. It takes the place of the build's first plugin of this name, whose wings went through everybody ("spinning door goes through me", 24 Dec 2026):
//! the wing behind him waits, and the one before him is pushed on as he walks.
#![allow(static_mut_refs, dead_code)]
mod plan;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*;
    #[test] fn alone_it_turns_slowly_and_always() { let mut a = 0.0f32; for _ in 0..600 { let b = turn(a, 1.0 / 60.0, None); assert!(((b - a).rem_euclid(6.2831855) - SPEED / 60.0).abs() < 1e-4); a = b; } }
    #[test] fn no_wing_goes_through_one_who_walks_in_and_out() {
        for start in 0..36 { for pace in [0.8f32, 1.5, 2.4] { for side in [-1.0f32, 1.0] {
            let mut a = start as f32 * 0.0436; let (mut t, mut worst) = (0.0f32, 9.0f32);
            // he comes from the pools (or the lobby), walks round the column on the right side, and goes out on the other side
            loop { let s = -2.6 + pace * t; if s > 2.6 { break } let x = side * 0.75; let y = side * s; let (phi, r) = (y.atan2(x), x.hypot(y)); a = turn(a, 1.0 / 60.0, Some((phi, r))); if r < 1.6 { worst = worst.min(gap(a, phi, r)); } t += 1.0 / 60.0; }
            assert!(worst > 0.22, "start {start} pace {pace} side {side}: {worst}");
        } } }
    }
    #[test] fn one_who_stands_still_stops_it() { let (phi, r) = (0.7f32, 1.1f32); let mut a = 0.0; for _ in 0..900 { a = turn(a, 1.0 / 60.0, Some((phi, r))); } let b = turn(a, 1.0 / 60.0, Some((phi, r))); assert!((b - a).abs() < 1e-3 && gap(a, phi, r) > 0.28); }
    #[test] fn somebody_beside_it_changes_nothing() { let a = turn(1.0, 0.016, Some((1.01, 2.4))); assert!((a - 1.0 - SPEED * 0.016).abs() < 1e-5); }
}

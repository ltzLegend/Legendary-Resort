//! LegendaryLift114: the inside of the private lift (LIFTS-110, the other agent's cabin). He presses at one of the lift doors, the picture goes dark, and he stands in the cabin: the doors
//! close, the display counts, the bell rings, the doors open, dark again, and he is there. The doors plugin (LegendaryDoors41) asks for the ride and moves him; without this plugin its ride
//! stays the dark one with the numbers.
#![allow(non_snake_case, static_mut_refs, dead_code)]
mod plan;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*;
    #[test] fn the_doors_close_and_open_again() { assert!(open(0.0) > 0.25 && open(1.0) < 0.001 && open(3.0) < 0.001 && open(4.9) < 0.001 && open(RIDE) > 0.1); for k in 0..560 { let o = open(k as f32 * 0.01); assert!((0.0..=0.531).contains(&o)); } }
    #[test] fn every_ride_ends_where_it_should() { for to in 3..=12 { let w = way(to); assert_eq!(shows(to, 0.0), w[0]); assert_eq!(shows(to, TILL), *w.last().unwrap()); assert!(w.len() >= 2); let mut last = shows(to, 0.0); for k in 0..560 { let n = shows(to, k as f32 * 0.01); if n != last { let i = w.iter().position(|q| *q == last).unwrap(); assert_eq!(w[i + 1], n); last = n; } } } }
    #[test] fn the_camera_stays_in_the_cabin() { for k in 0..560 { let v = view(k as f32 * 0.01); for p in [v.eye] { assert!(p[0].abs() < 1.02 && p[1].abs() < 0.94 && (0.2..2.5).contains(&p[2]), "{p:?}"); } let d = (v.eye[0] - HE.0[0]).hypot(v.eye[1] - HE.0[1]); assert!(d > 0.8, "{d}"); assert!(shake(k as f32 * 0.01).abs() < 0.005); } }
    #[test] fn near_the_doors_is_near() { for d in DOORS { assert!(near(d) < 0.01); } assert!(near([0.0, 0.0, 7.0]) > 16.0 && near([-4.0, 12.0, 8.0]) < 8.0); let w = local(world([3.0, 40.0, 8.0])); assert!((w[0] - 3.0).abs() < 0.01 && (w[1] - 40.0).abs() < 0.01); }
}

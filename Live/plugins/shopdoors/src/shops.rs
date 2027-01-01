//! LegendaryShopDoors136: the glass doors of the stores (boutique south and north, THE BOARD, HEADLINER, the spa) swing open for whoever comes ("No glass doors for the stores", 24 Dec 2026). The models are QUALITY-136, package 6.
#![allow(static_mut_refs, dead_code)]
mod plan;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*;
    #[test] fn every_door_has_two_leaves_that_open_apart() { assert_eq!(DOORS.len(), 5); for d in &DOORS { let g = d.leaves.iter().map(|l| (l.at[0] - d.at[0]).hypot(l.at[1] - d.at[1])).collect::<Vec<_>>(); assert!(g.iter().all(|v| (v - d.wide / 2.0).abs() < 0.16), "{} {g:?}", d.name); assert!((d.leaves[0].open - d.leaves[0].shut).signum() != (d.leaves[1].open - d.leaves[1].shut).signum()); assert!(d.leaves.iter().all(|l| (80.0..90.0).contains(&(l.open - l.shut).abs()))); assert!((d.leaves[0].key != d.leaves[1].key) && d.leaves[0].key > 0); } }
    #[test] fn they_open_and_shut_in_their_time() { let mut t = 0.0; let mut n = 0; while t < 1.0 { t = step(t, true, 0.016); n += 1; } assert!((0.80..0.90).contains(&(n as f32 * 0.016))); while t > 0.0 { t = step(t, false, 0.016); n += 1; } assert!(n < 170); }
    #[test] fn a_leaf_ends_where_it_should() { let l = Leaf { key: 1, at: [0.0; 3], shut: 0.0, open: 86.0 }; assert!((heading(&l, 0.0) - (340.0f32).to_radians()).abs() < 1e-4); assert!((heading(&l, 1.0) - (254.0f32).to_radians()).abs() < 1e-4); }
    #[test] fn he_keeps_them_open_while_he_stands_there() { assert!(asks(2.5, 0.0, false) && !asks(2.9, 0.0, false) && asks(2.9, 0.0, true) && !asks(1.0, 4.0, true)); }
}

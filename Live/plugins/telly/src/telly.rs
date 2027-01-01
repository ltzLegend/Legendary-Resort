//! LegendaryTelly138: the televisions of the casino and of the high limit room show moving pictures ("Tvs dont work..just a still picture", 24 Dec 2026). A frame of the house's own channel L7 is one model with the pictures of all the sets; one after another is shown.
#![allow(static_mut_refs, dead_code)]
mod plan;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*;
    #[test] fn every_frame_has_its_model() { let mut k = KEYS.to_vec(); k.sort(); k.dedup(); assert_eq!(k.len(), N); assert!(GO > COME + 10.0); }
    #[test] fn the_programme_runs_in_order_and_twice() {
        let step = 1.0 / PACE; let mut last = on_air(0.0); assert_eq!(last, 0); let mut seen = vec![0; N];
        for n in 1..N * TWICE { let i = on_air(n as f32 * step + 0.001); if i % FRAMES != 0 { assert_eq!(i, last + 1, "{n}"); } else { assert!(i == last + 1 - FRAMES || i == last + 1, "{n} {i} {last}"); } seen[i] += 1; last = i; }
        assert!(seen.iter().skip(1).all(|&s| s == TWICE), "{seen:?}"); assert_eq!(on_air((N * TWICE) as f32 * step + 0.001), 0); assert_eq!(on_air(-3.0), 0); assert_eq!(next_part(N - 1), 0); assert_eq!(next_part(0), 1);
    }
}

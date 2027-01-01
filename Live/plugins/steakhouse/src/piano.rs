//! What a pianist's hands do. No game in here: metres along the keys from the middle (to the right of who sits there) and above them.
fn dice(a: u32, b: u32) -> f32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^= h >> 13; h = h.wrapping_mul(0x27D4_EB2F); h ^= h >> 16; (h >> 8) as f32 / 16_777_216.0 }
fn ease(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
/// (which note, how far into it) in swung eighths: the first of two is twice as long.
fn eighth(beats: f32) -> (u32, f32) { let b = beats.max(0.0); let n = b.floor(); let k = b - n; if k < 2.0 / 3.0 { (n as u32 * 2, k * 1.5) } else { (n as u32 * 2 + 1, (k - 2.0 / 3.0) * 3.0) } }
/// The right hand's place for a note: a tune that wanders, now and then a leap.
fn tune(n: u32, seed: u32) -> f32 { if n % 2 == 1 { return ((tune(n - 1, seed) + tune(n + 1, seed)) / 2.0 + 0.02 * (dice(n, seed) - 0.5)).clamp(0.02, 0.43) } let t = n as f32; (0.205 + 0.115 * (t * 0.23 + seed as f32).sin() + 0.06 * (t * 0.71).sin() + if dice(n / 8, seed) > 0.72 { 0.05 } else { 0.0 } + 0.045 * (dice(n, seed) - 0.5)).clamp(0.02, 0.43) }
/// The left hand strides: a low note, a chord, a low note, a chord.
fn stride(n: u32, seed: u32) -> f32 { let d = dice(n, seed ^ 77); if n % 2 == 0 { -0.40 + 0.07 * d } else { -0.20 + 0.08 * d } }
/// Down on the key, up between two keys.
fn lift(k: f32, high: f32) -> f32 { high * (std::f32::consts::PI * k.clamp(0.0, 1.0)).sin().max(0.0).powf(0.8) }
/// [along, up] of the right and of the left hand after `t` seconds; `beat` = seconds of one beat.
pub fn hands(t: f32, beat: f32, seed: u32) -> [[f32; 2]; 2] {
    let b = t / beat.max(0.2); let (n, k) = eighth(b); let rest = |n: u32| n % 32 > 28 || dice(n, seed ^ 5) < 0.13;
    let from = tune(n, seed); let to = tune(n + 1, seed); let right = [from + (to - from) * ease((k - 0.25) / 0.7), lift(k, if rest(n) { 0.060 } else { 0.036 })];
    let m = b.floor() as u32; let q = b - b.floor(); let (from, to) = (stride(m, seed), stride(m + 1, seed)); let left = [from + (to - from) * ease((q - 0.22) / 0.68), lift(q, 0.055)];
    [right, left]
}
/// What he may play: a name, the beat, the two stations it comes from.
pub const SONGS: [(&str, f32, [u32; 2]); 3] = [("Smoky jazz", 0.44, [0x9AA7EDD0, 0x73867254]), ("Soul after midnight", 0.62, [0x73867254, 0x73867254]), ("Something classical", 0.52, [0x55AC405C, 0x55AC405C])];
#[cfg(test)] mod tests { use super::*;
    #[test] fn on_the_keys() { for seed in [1, 9, 400] { let mut was = hands(0.0, 0.44, seed); let mut low = [9f32; 2]; let mut span = [[9f32, -9f32]; 2]; for i in 1..40_000 { let h = hands(i as f32 * 0.01, 0.44, seed); for s in 0..2 { assert!((-0.45..=0.45).contains(&h[s][0]) && (0.0..0.09).contains(&h[s][1]), "{h:?}"); let v = (h[s][0] - was[s][0]).hypot(h[s][1] - was[s][1]) / 0.01; assert!(v < 2.6, "{v} at {i} hand {s}"); low[s] = low[s].min(h[s][1]); span[s][0] = span[s][0].min(h[s][0]); span[s][1] = span[s][1].max(h[s][0]); } assert!(h[0][0] - h[1][0] > 0.10, "the hands meet: {h:?}"); was = h; } assert!(low[0] < 0.004 && low[1] < 0.004); assert!(span[0][1] - span[0][0] > 0.2 && span[1][1] - span[1][0] > 0.2, "{span:?}"); } }
    #[test] fn it_swings() { assert_eq!(eighth(0.0).0, 0); assert_eq!(eighth(0.7).0, 1); assert_eq!(eighth(1.1).0, 2); }
}

//! The ride in the private lift (LIFTS-110) without the game: where the cabin hides, what its doors, its display and its buttons do, where the camera looks from.
pub type V = [f32; 3];
const C: f32 = 0.9396926; const S: f32 = 0.3420201;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The game's heading, in radians, of somebody who looks along (dx, dd).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// The middle of the cabin's floor: under the grand lobby, where nobody ever comes: a stone floor at 4.45, the lobby's floor above it at 7.03 (rays of 24 Dec 2026).
/// Its doors are at d -1.0, the mirror at d +1.0; it is put there for a ride only.
pub const CABIN: V = [-4.16, 13.0, 4.48];
pub fn inside(p: V) -> V { [CABIN[0] + p[0], CABIN[1] + p[1], CABIN[2] + p[2]] }
/// The six places of the lifts, as in doors.rs: (x, d, z of his middle).
pub const DOORS: [V; 6] = [[-4.16, 18.72, 8.06], [-65.95, 95.20, 27.82], [-6.44, 18.72, 8.06], [-65.95, 95.20, 24.63], [-64.80, 89.05, 32.29], [65.25, 23.05, 21.46]];
pub fn near(p: V) -> f32 { DOORS.iter().map(|d| gap(p, *d) + (p[2] - d[2]).abs() * 2.0).fold(9999.0, f32::min) }
/// How long the ride takes; the doors plugin counts the same (CABIN_MS). The picture is dark at both ends.
pub const RIDE: f32 = 5.6; pub const LIGHT_UP: f32 = 0.30;
/// What a ride shows: the codes of the display, one after the other (0 L, 1 the 6th floor, 2 PH, 3 SKY, 4 ROOF).
/// 20 to 44: from one stop to another (20 + 5 a + b), he has chosen in the cabin.
const UP: [usize; 5] = [0, 1, 2, 3, 4]; const DOWN: [usize; 5] = [4, 3, 2, 1, 0];
pub fn way(to: usize) -> &'static [usize] { if (20..45).contains(&to) { let (a, b) = ((to - 20) / 5, (to - 20) % 5); return if a <= b { &UP[a..=b] } else { &DOWN[4 - a..=4 - b] } } match to { 3 => &[0, 1, 2], 4 => &[2, 1, 0], 5 => &[0, 1], 6 => &[1, 0], 7 => &[0, 1, 2, 3], 8 => &[3, 2, 1, 0], 9 => &[0, 4], 10 => &[4, 0], 11 => &[3, 2], 12 => &[2, 3], _ => &[0] } }
/// The part of the ride in which it moves.
pub const FROM: f32 = 1.05; pub const TILL: f32 = 4.55;
pub fn shows(to: usize, t: f32) -> usize { let w = way(to); let k = ((t - FROM) / (TILL - FROM)).clamp(0.0, 1.0); w[((k * w.len() as f32) as usize).min(w.len() - 1)] }
fn soft(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// How far each leaf stands open, in metres (0.53 is all the way): they close behind him, and begin to open as the picture goes dark.
pub fn open(t: f32) -> f32 { 0.53 * (0.62 * (1.0 - soft(t / 0.95)) + soft((t - 4.95) / 1.5)) }
/// Going, it trembles a little.
pub fn shake(t: f32) -> f32 { if (FROM..TILL).contains(&t) { let e = soft((t - FROM) / 0.4) * soft((TILL - t) / 0.4); 0.0022 * e * ((t * 31.0).sin() + 0.6 * (t * 47.0).sin()) } else { 0.0 } }
#[derive(Clone, Copy, Debug)] pub struct View { pub eye: V, pub aim: V, pub fov: f32 }
/// First from behind him, over the shoulder to the doors and the display; then his face, with the mirror behind him.
pub fn view(t: f32) -> View { if t < 2.7 { let k = t * 0.018; View { eye: [0.90, 0.84 - k, 2.20], aim: [-0.16, -0.70, 1.42], fov: 66.0 } } else { let k = (t - 2.7) * 0.022; View { eye: [-0.86 + k, -0.86 + k, 1.86], aim: [0.12, 0.45, 1.36], fov: 62.0 } } }
/// Where he stands, and the way he looks: to the doors.
pub const HE: (V, [f32; 2]) = ([-0.10, 0.10, 0.0], [0.12, -0.99]);
pub const LAMPS: [(V, [f32; 3], f32); 2] = [([-0.51, -0.04, 2.42], [255., 224., 171.], 2.65), ([0.51, -0.04, 2.42], [255., 224., 171.], 2.65)];
/// The pieces that always stand there: name, place in the cabin.
pub const FIXED: [(&str, V); 4] = [("cab", [0.0; 3]), ("trim", [0.0; 3]), ("arch", [0.0; 3]), ("ceiling", [0.0; 3])];
pub const LEAVES: [(&str, V, f32); 2] = [("leaf_l", [-0.260, -1.097, 0.0], -1.0), ("leaf_r", [0.260, -1.097, 0.0], 1.0)];
pub const SIGN: V = [0.0, -0.977, 2.413]; pub const BUTTON: V = [0.797, -0.944, 0.934]; pub const STEP: f32 = 0.128;

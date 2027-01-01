//! Which lines are shown and how they stand. No game in here.
#[derive(Clone, Debug, PartialEq)] pub struct Ask { pub slot: usize, pub turn: u32, pub key: u32, pub text: String, pub born: u32 }
/// One line for each button, the one that came last; what is only said first, then A, X, Y and B.
pub fn shown(all: &[Ask]) -> Vec<Ask> { [4, 0, 1, 2, 3].into_iter().filter_map(|k| all.iter().filter(|a| a.key == k).max_by_key(|a| a.turn).cloned()).collect() }
/// How the lines share the rows: beside each other as long as a row is not wider than `most`. `wide`: how wide each one is, `gap` between two. The first row is the upper one.
pub fn rows(wide: &[f32], gap: f32, most: f32) -> Vec<Vec<usize>> { let mut out: Vec<Vec<usize>> = vec![]; let mut w = 0.0; for (i, &x) in wide.iter().enumerate() { if let Some(r) = out.last_mut().filter(|_| w + gap + x <= most) { r.push(i); w += gap + x; } else { out.push(vec![i]); w = x; } } out }
/// He runs through the house with A: then no line comes up and none is taken. Slower than `CALM` again and they are back.
pub const FAST: f32 = 4.1; pub const CALM: f32 = 3.2;
pub fn running(was: bool, v: f32) -> bool { v > if was { CALM } else { FAST } }
/// How clearly a line stands: it comes in a seventh of a second and goes as fast.
pub fn clear(ms: u32) -> f32 { let t = (ms as f32 / 140.0).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

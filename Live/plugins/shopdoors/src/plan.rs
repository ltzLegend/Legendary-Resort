//! The glass doors of the stores: two leaves each, they swing into the room when somebody comes and shut again behind him.
#[derive(Clone, Copy, Debug)] pub struct Leaf { pub key: u64, /** its hinge on the floor, in the world */ pub at: [f32; 3], /** degrees from the resort's +x toward +d */ pub shut: f32, pub open: f32 }
#[derive(Clone, Copy, Debug)] pub struct Door { pub name: &'static str, pub at: [f32; 3], pub wide: f32, pub leaves: [Leaf; 2] }
include!("doors.in");
pub const COME: f32 = 46.0; pub const GO: f32 = 54.0; pub const OPENS: f32 = 0.85; pub const SHUTS: f32 = 1.45;
/// He is near enough for the doors to open, from either side; when they stand open a little farther away still counts.
pub fn asks(gap: f32, up: f32, open: bool) -> bool { up.abs() < 2.2 && gap < if open { 3.1 } else { 2.6 } }
/// How far they stand open, 0 to 1, after another `dt`.
pub fn step(t: f32, want: bool, dt: f32) -> f32 { let dt = dt.clamp(0.0, 0.1); (t + if want { dt / OPENS } else { -dt / SHUTS }).clamp(0.0, 1.0) }
/// The heading of a leaf in the world (radians), gently at both ends.
pub fn heading(l: &Leaf, t: f32) -> f32 { let u = t * t * (3.0 - 2.0 * t); (-20.0 - (l.shut + (l.open - l.shut) * u)).to_radians().rem_euclid(std::f32::consts::TAU) }

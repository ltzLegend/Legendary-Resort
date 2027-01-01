//! The channel L7 without the game: which frame is on air, and when the sets are switched on and off.
include!("keys.in");
/// Every part of the programme runs twice before the next one (the replay).
pub const TWICE: usize = 2; pub const N: usize = PARTS * FRAMES;
/// How near (metres) he has to be for the sets to come, and how far for them to go.
pub const COME: f32 = 62.0; pub const GO: f32 = 80.0;
/// The frame on air `t` seconds after the channel went on.
pub fn on_air(t: f32) -> usize { let n = (t.max(0.0) * PACE) as usize; let part = n / (FRAMES * TWICE) % PARTS; part * FRAMES + n % FRAMES }
/// The part after the one on air: its frames have to be there in time.
pub fn next_part(i: usize) -> usize { (i / FRAMES + 1) % PARTS }

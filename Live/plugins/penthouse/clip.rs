// One of the game's own clips on a person, played the way the game's scripts and ViceMenu do it: PLAY_ENTITY_SCRIPTED_ANIM with a block of
// settings (folder, clip, start, pace, weight, the two blends, how long, flags). Read in ViceHook's public source, 22 Dec 2026.
use super::*;
const ASK: u64 = 0xCDE06B4B579D5D52; const HAVE: u64 = 0xFF64BF35D8009017; const KNOWN: u64 = 0xF280EAF2AC80BB34; const GIVE_BACK: u64 = 0xAC5CC2B9B89CEBAF;
const PLAY: u64 = 0xB818030E885E113A; const PLAYING: u64 = 0x593B6EB7211B62A3; const TIME: u64 = 0x61D7758C9D8ADFC7; const END: u64 = 0x2BF15FF56800C95E;
pub const CALLS: [u64; 7] = [ASK, HAVE, GIVE_BACK, PLAY, PLAYING, TIME, END];
pub const LOOP: u32 = 1; pub const HOLD: u32 = 2; pub const UPPER: u32 = 16; pub const BESIDE: u32 = 32; pub const NO_SOLID: u32 = 512; pub const NO_PHYSICS: u32 = 1024; pub const NO_WEIGHT: u32 = 2048;
pub fn known(dict: u64) -> bool { yes(KNOWN, &[dict]) }
pub fn ready(dict: u64) -> bool { call(ASK, &[dict]); yes(HAVE, &[dict]) }
pub fn done(dict: u64) { call(GIVE_BACK, &[dict]); }
#[derive(Clone, Copy)] pub struct How { pub flags: u32, /** only from the hips up, over what the legs do */ pub upper: bool, pub into: f32, pub out: f32, pub from: f32, pub pace: f32, pub ms: i32 }
impl Default for How { fn default() -> Self { How { flags: LOOP, upper: false, into: 0.25, out: 0.25, from: 0.0, pace: 1.0, ms: -1 } } }
pub fn play(e: Id, dict: u64, clip: u64, h: How) {
    #[repr(C, align(16))] struct Block([u8; 0x100]); let mut b = Block([0; 0x100]);
    let mut put = |at: usize, v: &[u8]| b.0[8 + at..8 + at + v.len()].copy_from_slice(v);
    put(0, &(dict as u32).to_le_bytes()); put(4, &(clip as u32).to_le_bytes()); put(8, &h.from.to_le_bytes()); put(12, &h.pace.to_le_bytes()); put(16, &1f32.to_le_bytes()); put(24, &h.into.to_le_bytes()); put(28, &h.out.to_le_bytes()); put(32, &h.ms.to_le_bytes());
    put(48, &(h.flags as u64).to_le_bytes()); put(56, &(h.upper as u64).to_le_bytes()); put(64, &(if h.upper { 0x8000u64 } else { 0 }).to_le_bytes()); put(72, &(-1f32).to_le_bytes());
    call(PLAY, &[e.0, e.1, b.0.as_ptr() as u64]);
}
pub fn playing(e: Id, dict: u64, clip: u64) -> bool { yes(PLAYING, &[e.0, e.1, dict, clip, 3]) }
/// How far the clip is, 0 to 1.
pub fn at(e: Id, dict: u64, clip: u64) -> f32 { raw(TIME, &[e.0, e.1, dict, clip]).map_or(0.0, |r| f32::from_bits(r[0] as u32)) }
pub fn end(e: Id, dict: u64, clip: u64, blend: f32) { call(END, &[e.0, e.1, dict, clip, f(blend)]); }

/// Every field of the block by itself, for the bench: the floats at +10, +14, +18, +1C, +20 and +24, how long, the three flag words, the float at +50.
pub fn play_raw(e: Id, dict: u64, clip: u64, a: [f32; 6], ms: i32, w: [u64; 3], last: f32) {
    #[repr(C, align(16))] struct Block([u8; 0x100]); let mut b = Block([0; 0x100]); let mut put = |at: usize, v: &[u8]| b.0[at..at + v.len()].copy_from_slice(v);
    put(8, &(dict as u32).to_le_bytes()); put(12, &(clip as u32).to_le_bytes()); for (i, v) in a.iter().enumerate() { put(16 + 4 * i, &v.to_le_bytes()); } put(0x28, &ms.to_le_bytes()); for (i, v) in w.iter().enumerate() { put(0x38 + 8 * i, &v.to_le_bytes()); } put(0x50, &last.to_le_bytes());
    call(PLAY, &[e.0, e.1, b.0.as_ptr() as u64]);
}

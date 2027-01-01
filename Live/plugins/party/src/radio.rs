//! One of the game's own stations on a thing in the world: every loudspeaker of the game has a radio of its own inside. The two functions used
//! here lie at fixed places of game build 1.0.2.1 and are only called when their first bytes are the expected ones; else there is no music.
use super::*;
fn game() -> usize { let mut n = 0; unsafe { getGameImage(&mut n) as usize } }
fn peek(at: usize, to: &mut [u8]) -> bool { let mut n = 0; at >= 0x10000 && unsafe { ReadProcessMemory(GetCurrentProcess(), at as _, to.as_mut_ptr() as _, to.len(), &mut n) != 0 && n == to.len() } }
fn p8(at: usize) -> usize { let mut b = [0u8; 8]; if peek(at, &mut b) { u64::from_le_bytes(b) as usize } else { 0 } }
fn p4(at: usize) -> u32 { let mut b = [0u8; 4]; if peek(at, &mut b) { u32::from_le_bytes(b) } else { 0 } }
fn at(rva: usize, head: &[u8]) -> Option<usize> { let g = game(); let mut b = vec![0u8; head.len()]; (g != 0 && peek(g + rva, &mut b) && b == head).then_some(g + rva) }
struct Calls { thing: usize, radio: usize, ask: usize }
fn calls() -> Option<Calls> { Some(Calls { thing: at(0x350170, &[0x56, 0x48, 0x83, 0xEC, 0x20, 0xE8, 0x56, 0x71, 0x0E, 0x00])?, radio: at(0x183b4c0, &[0x48, 0x85, 0xC9, 0x74, 0x3F, 0x0F, 0xB6, 0x41, 0x30, 0x49, 0x89, 0xC8])?, ask: at(0x173bd90, &[0x48, 0x83, 0xEC, 0x38, 0x4C, 0x8B, 0x4A, 0x10, 0x48, 0x8D, 0x44, 0x24, 0x20])? }) }
fn station(hash: u32) -> Option<usize> { let m = p8(game() + 0xAB5CDF8); let n = p4(m + 0x840).min(256) as usize; (0..n).map(|i| p8(m + 0x40 + 8 * i)).find(|&o| { let r = p8(o + 0x360); r != 0 && p4(r + 8) == hash }) }
const TURN_ON: u64 = 0x31B01D2DA84EFE7B; const VOLUME: u64 = 0x3ABE57D595F9AD3F; const KIND: u64 = 0xFCBF9A1833FF0D29;
pub const NEEDED: [u64; 3] = [TURN_ON, VOLUME, KIND];
#[repr(C)] struct Ask { what: usize, a: i32, id: i32, rank: u32, x: u8, y: u8, pad: u16 }
/// Tunes the loudspeaker `e`; the first of `hashes` that this game has. False when nothing could be done.
pub fn tune(e: Id, hashes: [u32; 2]) -> bool {
    let Some(c) = calls() else { return false }; let Some(s) = hashes.iter().find_map(|&h| station(h)) else { return false };
    let thing: extern "win64" fn(*mut Id) -> usize = unsafe { std::mem::transmute(c.thing) }; let radio: extern "win64" fn(usize) -> usize = unsafe { std::mem::transmute(c.radio) }; let ask: extern "win64" fn(usize, *mut Ask, u32) = unsafe { std::mem::transmute(c.ask) };
    let mut i = e; let t = thing(&mut i); if t == 0 { return false } let r = radio(t); if r == 0 { return false }
    let mut q = Ask { what: s, a: -1, id: 0x4C45_4732, rank: 8, x: 1, y: 1, pad: 0 }; ask(r, &mut q, 0); true
}
pub fn play(e: Id, kind: u32, volume: f32) -> bool { call(KIND, &[e.0, e.1, kind as u64, 1]); call(VOLUME, &[e.0, e.1, f(volume), 1]); yes(TURN_ON, &[e.0, e.1, 1]) }
pub fn volume(e: Id, v: f32) { call(VOLUME, &[e.0, e.1, f(v), 1]); }

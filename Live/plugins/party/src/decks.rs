//! The DJ at his desk. The game's own booth activity belongs to the places of its clubs and is never taken up here, so its clips are played
//! instead: the groove goes on for ever, and over it, every few seconds, one of the six things he does there (a fader, the headphones, a hand up).
use super::{call, joaat, yes, Id};
use std::time::Instant;
const ASK: u64 = 0xCDE06B4B579D5D52; const HAVE: u64 = 0xFF64BF35D8009017; const PLAY: u64 = 0xB818030E885E113A; const PLAYING: u64 = 0x593B6EB7211B62A3;
/// All of them have to be there, else he only dances.
pub const NEEDED: [u64; 4] = [ASK, HAVE, PLAY, PLAYING];
const WAYS: [&str; 3] = ["techno", "latin", "hiphop"]; const THINGS: [&str; 6] = ["idle_a", "idle_b", "idle_c", "idle_d", "idle_e", "idle_f"];
pub struct Decks { way: usize, /** a woman has clips of her own */ woman: bool, thing: Option<(u32, u32)>, next: Instant, asked: Instant, turn: usize, on: bool }
fn folder(way: usize, woman: bool, tail: &str) -> u32 { joaat(&format!("ambient@scenarios@prop@djbooth@{}@{}_a@average@{tail}", WAYS[way % 3], if woman { "female" } else { "male" })) }
fn groove(way: usize, w: bool) -> (u32, u32) { (folder(way, w, "base"), joaat("base")) }
fn thing(way: usize, w: bool, n: usize) -> (u32, u32) { let k = n % 6; (folder(way, w, if k < 3 { "idles@idle_lo" } else { "idles@idle_med" }), joaat(THINGS[k])) }
fn ready(d: u32) -> bool { call(ASK, &[d as u64]); yes(HAVE, &[d as u64]) }
fn plays(id: Id, c: (u32, u32)) -> bool { yes(PLAYING, &[id.0, id.1, c.0 as u64, c.1 as u64, 3]) }
fn play(id: Id, c: (u32, u32), again: bool, blend: f32) {
    #[repr(C, align(16))] struct Block([u8; 0x100]); let mut b = Block([0; 0x100]); let mut put = |at: usize, v: [u8; 4]| b.0[at..at + 4].copy_from_slice(&v);
    put(0x08, c.0.to_le_bytes()); put(0x0C, c.1.to_le_bytes()); put(0x14, 1f32.to_le_bytes()); put(0x18, 1f32.to_le_bytes()); put(0x20, blend.to_le_bytes()); put(0x24, blend.to_le_bytes()); put(0x28, (-1i32).to_le_bytes());
    put(0x38, (again as u32).to_le_bytes()); put(0x50, (-1f32).to_le_bytes()); call(PLAY, &[id.0, id.1, b.0.as_ptr() as u64]);
}
impl Decks {
    pub fn new() -> Decks { let t = Instant::now(); Decks { way: 0, woman: false, thing: None, next: t + std::time::Duration::from_secs(9), asked: t, turn: 0, on: false } }
    #[allow(dead_code)] pub fn of(woman: bool) -> Decks { Decks { woman, ..Decks::new() } }
    /// As often as one likes, he looks after himself every eighth of a second. True as soon as he is at it.
    pub fn keep(&mut self, id: Id, way: usize) -> bool {
        if self.asked.elapsed().as_millis() < 125 { return self.on } self.asked = Instant::now(); if way % 3 != self.way { self.way = way % 3; self.thing = None; self.on = false; }
        let base = groove(self.way, self.woman); if !ready(base.0) { return self.on }
        if let Some(c) = self.thing { if !plays(id, c) { self.thing = None; } }
        if self.thing.is_none() { if plays(id, base) { self.on = true; } else { play(id, base, true, if self.on { 0.40 } else { 0.0 }); } }
        if self.on && self.thing.is_none() && Instant::now() >= self.next { let c = thing(self.way, self.woman, self.turn); if ready(c.0) { play(id, c, false, 0.40); self.thing = Some(c); self.turn += 1; self.next = Instant::now() + std::time::Duration::from_millis(9000 + (self.turn as u64 * 3700) % 7000); } }
        self.on
    }
}

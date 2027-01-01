//! The floor's mixer. ViceHook will play any number of sounds at once; a casino of 208 machines must not.
//! Everything a machine or the floor wants to play goes through here, and the mixer decides what is heard:
//!   - at most `cap` voices in all, and at most `cap_near` from machines the player is not seated at;
//!   - when it is full, a new sound takes the place of the least important old one, or is not played;
//!   - while the player is seated, the other machines play lower, and lower again under a jackpot;
//!   - neighbours' attract sounds never start close together.
//! Lengths come from the cue sheets, so the mixer knows when a voice has ended without asking the game.

use crate::host::Host;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bus { Seat, Near }

/// Higher plays over lower when the mixer is full.
pub mod pri {
    pub const ATTRACT: u8 = 2;
    pub const NEAR_PLAY: u8 = 3;
    pub const REEL: u8 = 5;
    pub const UI: u8 = 6;
    pub const WIN: u8 = 7;
    pub const MUSIC: u8 = 8;
    pub const FEATURE: u8 = 9;
    pub const JACKPOT: u8 = 10;
}

struct Voice { id: u32, handle: u32, bus: Bus, priority: u8, base: f32, ends: Option<u64>, started: u64, tag: u32 }

pub struct Cue { pub ms: u32, pub looped: bool }

pub struct Mixer {
    voices: Vec<Voice>,
    cues: HashMap<String, Cue>,
    pub cap: usize,
    pub cap_near: usize,
    next: u32,
    seated: bool,
    duck_until: u64,
    last_attract: u64,
    /// For the tests and the log: the most voices ever sounding at once, and how many requests were turned away.
    pub peak: usize,
    pub refused: u32,
    pub started: u32,
}

/// The seat's own sounds, all of them: 3 dB under full so that a jackpot, its count and the reels together stay
/// under the ceiling (measured: their worst sum reaches 1.03 of full scale at 1.0, 0.72 at this).
pub const SEAT_GAIN: f32 = 0.70;
pub const NEAR_SEATED: f32 = 0.40; // other machines while the player is seated (about 8 dB down)
pub const UNDER_JACKPOT: f32 = 0.30;
/// An empty machine's call is five chimes on a chord: one every nine seconds at most (at 1.5 s they ran into one another and were heard as a loop of chimes).
pub const ATTRACT_GAP_MS: u64 = 9000;

impl Mixer {
    /// `sheet` is cues.txt: one "title/event milliseconds loop|once" per line.
    pub fn new(sheet: &str) -> Mixer {
        let mut cues = HashMap::new();
        for line in sheet.lines() {
            let mut w = line.split_whitespace();
            if let (Some(name), Some(ms), Some(kind)) = (w.next(), w.next().and_then(|m| m.parse().ok()), w.next()) { cues.insert(name.to_string(), Cue { ms, looped: kind == "loop" }); }
        }
        Mixer { voices: Vec::new(), cues, cap: 12, cap_near: 5, next: 1, seated: false, duck_until: 0, last_attract: 0, peak: 0, refused: 0, started: 0 }
    }
    pub fn knows(&self, cue: &str) -> bool { self.cues.contains_key(cue) }
    pub fn length_ms(&self, cue: &str) -> u32 { self.cues.get(cue).map_or(0, |c| c.ms) }
    pub fn sounding(&self) -> usize { self.voices.len() }
    pub fn sounding_on(&self, bus: Bus) -> usize { self.voices.iter().filter(|v| v.bus == bus).count() }

    fn gain(&self, v: &Voice, now: u64) -> f32 {
        let mut g = v.base;
        if v.bus == Bus::Seat { g *= SEAT_GAIN; }
        if self.seated { match v.bus { Bus::Near => g *= NEAR_SEATED, Bus::Seat => {} } }
        if now < self.duck_until && v.priority < pri::JACKPOT { g *= UNDER_JACKPOT; }
        g
    }

    /// Start a cue. Returns a handle (0 = not played). `tag` groups voices so they can be stopped together.
    #[allow(clippy::too_many_arguments)]
    pub fn play(&mut self, h: &mut dyn Host, now: u64, cue: &str, bus: Bus, priority: u8, at: Option<[f32; 3]>, range: f32, volume: f32, tag: u32) -> u32 {
        let Some(c) = self.cues.get(cue) else { self.refused += 1; return 0 };
        let (ms, looped) = (c.ms, c.looped);
        if bus == Bus::Near && priority <= pri::ATTRACT { if now < self.last_attract + ATTRACT_GAP_MS { self.refused += 1; return 0; } }
        // make room
        let over_near = bus == Bus::Near && self.sounding_on(Bus::Near) >= self.cap_near;
        if over_near || self.voices.len() >= self.cap {
            let pool = self.voices.iter().enumerate().filter(|(_, v)| if over_near { v.bus == Bus::Near } else { true });
            let victim = pool.min_by_key(|(_, v)| (v.priority, v.started)).map(|(i, v)| (i, v.priority));
            match victim {
                Some((i, p)) if p < priority => { let v = self.voices.remove(i); h.sound_stop(v.id); }
                _ => { self.refused += 1; return 0; }
            }
        }
        let mut v = Voice { id: 0, handle: self.next, bus, priority, base: volume, ends: if looped { None } else { Some(now + ms as u64 + 60) }, started: now, tag };
        let id = h.sound(cue, at, range, self.gain(&v, now).clamp(0.0, 1.0), looped);
        if id == 0 { self.refused += 1; return 0; }
        v.id = id;
        self.next += 1;
        if bus == Bus::Near && priority <= pri::ATTRACT { self.last_attract = now; }
        if priority >= pri::JACKPOT { self.duck_until = now + ms as u64; }
        self.voices.push(v);
        self.started += 1;
        self.peak = self.peak.max(self.voices.len());
        self.level(h, now);
        self.next - 1
    }
    pub fn stop(&mut self, h: &mut dyn Host, handle: u32) { if let Some(i) = self.voices.iter().position(|v| v.handle == handle) { let v = self.voices.remove(i); h.sound_stop(v.id); } }
    pub fn stop_tag(&mut self, h: &mut dyn Host, tag: u32) { let mut i = 0; while i < self.voices.len() { if self.voices[i].tag == tag { let v = self.voices.remove(i); h.sound_stop(v.id); } else { i += 1; } } }
    pub fn stop_bus(&mut self, h: &mut dyn Host, bus: Bus) { let mut i = 0; while i < self.voices.len() { if self.voices[i].bus == bus { let v = self.voices.remove(i); h.sound_stop(v.id); } else { i += 1; } } }
    pub fn stop_all(&mut self, h: &mut dyn Host) { for v in self.voices.drain(..) { h.sound_stop(v.id); } }
    pub fn set_seated(&mut self, h: &mut dyn Host, now: u64, seated: bool) { if self.seated != seated { self.seated = seated; self.level(h, now); } }
    fn level(&mut self, h: &mut dyn Host, now: u64) { for i in 0..self.voices.len() { let g = self.gain(&self.voices[i], now).clamp(0.0, 1.0); h.sound_volume(self.voices[i].id, g); } }
    /// Each frame: forget voices that have ended, and lift the ducking when a jackpot is over.
    pub fn tick(&mut self, h: &mut dyn Host, now: u64) {
        let before = self.voices.len();
        self.voices.retain(|v| v.ends.map_or(true, |e| now < e));
        if self.voices.len() != before || (self.duck_until != 0 && now >= self.duck_until) { if now >= self.duck_until { self.duck_until = 0; } self.level(h, now); }
    }
}

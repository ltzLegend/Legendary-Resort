//! A stand-in for the game, for the tests and for the offline pictures: a wallet, a clock, a player who can be put
//! anywhere, buttons, a file for the book, and a record of every sound, prompt, notice and event the floor asked for.

use crate::host::{Host, Key, Station, View};
use crate::pack::Canvas;
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub struct SimSound { pub id: u32, pub cue: String, pub at: Option<[f32; 3]>, pub range: f32, pub volume: f32, pub looped: bool, pub started: u64, pub stopped: Option<u64>,
    /// What distance left of it when it started: 1 in the ears, falling in a straight line to 0 at `range`, as ViceHook does.
    pub heard: f32 }

pub struct SimHost {
    pub now: u64,
    pub pos: Option<[f32; 3]>,
    pub wallet: i64,
    pub refuse_take: bool,
    pub refuse_pay: bool,
    pub book: Option<String>,
    pub save_fails: bool,
    pub saves: u32,
    pub offer: Option<String>,
    pub press_offer: bool,
    pub keys: VecDeque<Key>,
    pub seated: Option<String>,
    pub view: View,
    pub sounds: Vec<SimSound>,
    next_id: u32,
    pub events: Vec<(String, String)>,
    pub notices: Vec<String>,
    pub logs: Vec<String>,
    pub shown: u64,
    pub opacity: f32,
    pub locked: u64,
    pub seed: u32,
    /// Keep a copy of the last screen (the offline renderer wants it; the tests do not).
    pub keep_frames: bool,
    pub frame: Vec<u32>,
    /// How long each cue lasts, so the stand-in knows when a one-shot has finished by itself.
    pub lengths: std::collections::HashMap<String, u64>,
}

impl SimHost {
    pub fn new(wallet: i64, seed: u32) -> SimHost {
        SimHost { now: 1000, pos: None, wallet, refuse_take: false, refuse_pay: false, book: None, save_fails: false, saves: 0, offer: None, press_offer: false, keys: VecDeque::new(), seated: None, view: View::Camera, sounds: Vec::new(), next_id: 1, events: Vec::new(), notices: Vec::new(), logs: Vec::new(), shown: 0, opacity: 0.0, locked: 0, seed, keep_frames: false, frame: Vec::new(), lengths: Default::default() }
    }
    pub fn cues(mut self, sheet: &str) -> SimHost { for l in sheet.lines() { let mut w = l.split_whitespace(); if let (Some(n), Some(ms)) = (w.next(), w.next().and_then(|m| m.parse().ok())) { self.lengths.insert(n.to_string(), ms); } } self }
    /// Sounds still sounding now: loops not stopped, and one-shots that have not run out.
    pub fn playing(&self) -> Vec<&SimSound> { self.sounds.iter().filter(|s| s.stopped.is_none() && (s.looped || self.now < s.started + self.lengths.get(&s.cue).copied().unwrap_or(u64::MAX / 2))).collect() }
    pub fn played(&self, cue: &str) -> usize { self.sounds.iter().filter(|s| s.cue == cue).count() }
}

impl Host for SimHost {
    fn now_ms(&mut self) -> u64 { self.now }
    fn log(&mut self, line: &str) { self.logs.push(line.to_string()); }
    fn notice(&mut self, text: &str) { self.notices.push(text.to_string()); }
    fn player(&mut self) -> Option<[f32; 3]> { self.pos }
    fn offer(&mut self, label: Option<&str>) { self.offer = label.map(str::to_string); }
    fn offer_taken(&mut self) -> bool { let p = self.press_offer && self.offer.is_some(); self.press_offer = false; p }
    fn keys(&mut self, out: &mut Vec<Key>) { out.extend(self.keys.drain(..)); }
    fn lock_input(&mut self) { self.locked += 1; }
    fn wallet(&mut self) -> Option<i64> { Some(self.wallet) }
    fn wallet_take(&mut self, d: i64) -> bool { if self.refuse_take || d > self.wallet || d < 0 { false } else { self.wallet -= d; true } }
    fn wallet_pay(&mut self, d: i64) -> bool { if self.refuse_pay || d < 0 { false } else { self.wallet += d; true } }
    fn load_book(&mut self) -> Option<String> { self.book.clone() }
    fn save_book(&mut self, text: &str) -> bool { if self.save_fails { false } else { self.book = Some(text.to_string()); self.saves += 1; true } }
    fn sit(&mut self, st: &Station) -> View { self.seated = Some(st.id.clone()); self.pos = Some(st.seat); self.view }
    fn stand(&mut self, _st: &Station) { self.seated = None; }
    fn show(&mut self, canvas: &Canvas, _view: View, opacity: f32) { self.shown += 1; self.opacity = opacity; if self.keep_frames { self.frame.clear(); self.frame.extend_from_slice(&canvas.px); } }
    fn sound(&mut self, cue: &str, at: Option<[f32; 3]>, range: f32, volume: f32, looped: bool) -> u32 {
        let id = self.next_id; self.next_id += 1;
        let heard = match (at, self.pos) { (Some(a), Some(p)) => { let d = ((a[0] - p[0]).powi(2) + (a[1] - p[1]).powi(2) + (a[2] - p[2] - 1.2).powi(2)).sqrt(); (1.0 - d / range).max(0.0) } (Some(_), None) => 0.0, _ => 1.0 };
        self.sounds.push(SimSound { id, cue: cue.to_string(), at, range, volume, looped, started: self.now, stopped: None, heard });
        id
    }
    fn sound_stop(&mut self, id: u32) { if let Some(s) = self.sounds.iter_mut().find(|s| s.id == id) { if s.stopped.is_none() { s.stopped = Some(self.now); } } }
    fn sound_volume(&mut self, id: u32, volume: f32) { if let Some(s) = self.sounds.iter_mut().find(|s| s.id == id) { s.volume = volume; } }
    fn emit(&mut self, name: &str, json: &str) { self.events.push((name.to_string(), json.to_string())); }
    fn entropy(&mut self) -> u32 { self.seed }
}

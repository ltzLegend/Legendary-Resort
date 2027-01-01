//! The house's own music. What the DJ plays at the pool is heard through the whole resort: the same station out of loudspeakers that hang unseen
//! under the ceilings. The gym and the high limit rooms have a station of their own. The game keeps every radio of one station at the same place of
//! the same song, so nothing jumps when he walks from one room into the next, and what he asks the DJ for is heard inside too.
use super::*;
use std::sync::atomic::AtomicUsize;
/// The style the DJ plays now.
pub static NOW: AtomicUsize = AtomicUsize::new(0);
pub static ALLOWED: AtomicBool = AtomicBool::new(false); pub static LOUD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); pub static KIND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0xAB09F043); pub static SAY: AtomicBool = AtomicBool::new(false);
const SPEAKER: u64 = 0xB3B0050FD90F3E6D; const TURN_OFF: u64 = 0xE762788D92177600; const FADE: f32 = 1.6;
struct Hall { room: usize, set: Vec<Piece>, gain: f32, sent: f32, told: Option<[u32; 2]>, tried: Instant }
impl Hall {
    fn new(room: usize) -> Hall { Hall { room, set: HOUSE[room].at.iter().map(|&at| Piece { key: SPEAKER, at, turn: 0., tilt: 0., solid: false, far: 60, id: Id::default(), since: Instant::now() - std::time::Duration::from_secs(1), shown: true, bad: 0 }).collect(), gain: 0., sent: -1., told: None, tried: Instant::now() - std::time::Duration::from_secs(9) } }
    /// One step; false when it has faded out and is gone.
    fn step(&mut self, here: bool, dt: f32, loud: f32) -> bool {
        self.gain = (self.gain + if here { dt } else { -dt } / FADE).clamp(0., 1.); if !here && self.gain <= 0. { self.end(); return false }
        for p in &mut self.set { if !p.standing() { p.hang(); if p.standing() { p.show(false); self.told = None; } return true } p.watch(); }
        let r = &HOUSE[self.room]; let want = r.own.unwrap_or_else(|| { let s = STYLES[NOW.load(Acquire) % STYLES.len()]; [s.1, s.2] }); let v = r.volume * loud * self.gain * self.gain;
        if self.told != Some(want) && self.tried.elapsed().as_millis() > 900 { self.tried = Instant::now(); let mut ok = true; for p in &self.set { ok &= radio::tune(p.id, want) && radio::play(p.id, KIND.load(Acquire), v); } if ok { if SAY.load(Acquire) { log(&format!("the house plays {:08X} in the {}", want[0], r.name)); } self.told = Some(want); self.sent = v; } }
        else if (v - self.sent).abs() > 0.006 || (v == 0.) != (self.sent == 0.) { self.sent = v; for p in &self.set { radio::volume(p.id, v); } }
        true
    }
    fn end(&mut self) { for p in &mut self.set { if p.standing() { call(TURN_OFF, &[p.id.0, p.id.1]); erase(&mut p.id, false); } } }
}
static mut HALLS: Vec<Hall> = Vec::new();
pub fn clear() { unsafe { for h in &mut HALLS { h.end(); } HALLS.clear(); } }
pub extern "C" fn entry() {
    let halls = unsafe { &mut HALLS }; let (mut last, mut room, mut next, mut since, mut told) = (Instant::now(), None, None, Instant::now(), Instant::now()); let mut wait = 500;
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.3); last = Instant::now(); let loud = f32::from_bits(LOUD.load(Acquire));
        if !ALLOWED.load(Acquire) || loud <= 0. { if !halls.is_empty() { clear(); } room = None; wait = 700; continue }
        let Some(at) = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1]))) else { wait = 500; continue };
        // a new room counts after he has been in it for a moment
        let r = house_room(local(at)); if r != next { next = r; since = Instant::now(); } if r != room && since.elapsed().as_millis() > 450 { room = r; if let Some(i) = r { if !halls.iter().any(|h| h.room == i) { halls.push(Hall::new(i)); } } }
        halls.retain_mut(|h| h.step(room == Some(h.room), dt, loud)); ear::ALSO.store(SAY.load(Acquire) && !halls.is_empty(), Release); wait = if halls.is_empty() { 350 } else { 60 };
        if SAY.load(Acquire) && told.elapsed().as_secs() >= 5 { told = Instant::now(); if let Some(h) = halls.iter().find(|h| Some(h.room) == room) { log(&format!("house: {} {} of {} loudspeakers, gain {:.2}, sent {:.3}, level {:.4}", HOUSE[h.room].name, h.set.iter().filter(|p| p.standing()).count(), h.set.len(), h.gain, h.sent, f32::from_bits(ear::LEVEL.load(Relaxed)))); } }
    }
}
impl Piece {
    /// Hangs it at a place of the site (not of the stage).
    fn hang(&mut self) {
        if self.bad > 4 || self.since.elapsed().as_millis() < 150 { return } self.since = Instant::now(); if !yes(LOADED, &[self.key]) { if !yes(VALID, &[self.key]) { self.bad = 9; } else { call(REQUEST, &[self.key, 0]); } return }
        let w = world(self.at); let mut e = Id::default(); if unsafe { spawnObject(self.key, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { self.bad += 1; return }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(MISSION, &[e.0, e.1, 1, 1]); self.id = e; self.shown = true;
    }
    fn watch(&mut self) { if self.since.elapsed().as_millis() > 2500 { self.since = Instant::now(); if !ours(self.id, self.key) { self.id = Id::default(); } } }
}

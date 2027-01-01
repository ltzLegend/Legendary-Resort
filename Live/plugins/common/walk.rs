// ---- steps (included by a plugin's game.rs, whose helpers it uses). Sent to a place of the world, nobody takes a step where the game has no walking net: up in the hotel wing, down in the
// vault. Told from a thing that stands somewhere, they walk there as well (found on 22 December 2026). The thing is an unseen ball that stays as long as the plugin wants it.
const STEP: u64 = 0x1FBF2ED19E1C9F48; const BALL: u64 = 0xF09E41F14FEB602C;
struct Post { id: Id, at: V, tried: Instant }
impl Post {
    fn new(at: V) -> Post { Post { id: Id::default(), at, tried: ago(9000) } }
    fn keep(&mut self) -> bool {
        if self.id != Id::default() { if self.tried.elapsed().as_millis() > 3000 { self.tried = Instant::now(); if !ours(self.id, BALL) { self.id = Id::default(); return false } } return true }
        if self.tried.elapsed().as_millis() < 400 { return false } self.tried = Instant::now(); if !have(BALL) { return false }
        let w = world(self.at); let mut e = Id::default(); if unsafe { spawnObject(BALL, Xyz(w[0], w[1], w[2], 0.), &mut e) } == 0 || e == Id::default() { return false }
        call(TOUCH, &[e.0, e.1, 0, 0, 0]); call(FREEZE, &[e.0, e.1, 1]); call(SET_POS, &[e.0, e.1, xy(w), f(w[2]), 0, 0, 0, f(-1.0)]); call(HEADING, &[e.0, e.1, f(0.0)]); call(DISPLAY, &[e.0, e.1, 0]); call(0xF7D1A79123E63D77, &[e.0, e.1, 1, 1]); self.id = e; true
    }
    fn end(&mut self) { erase(&mut self.id, false); self.tried = ago(9000); }
    /// Sends somebody to a place: `pace` 1 is a walk, 2 a run.
    fn send(&self, who: Id, to: V, pace: f32, ms: u64) -> bool { if self.id == Id::default() { return false } let (a, b) = (world(self.at), world(to)); call(STEP, &[who.0, who.1, self.id.0, self.id.1, xy([b[0] - a[0], b[1] - a[1], 0.0]), f(b[2] - a[2]), f(pace), ms, 0]); true }
}

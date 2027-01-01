// His wardrobe in the penthouse, the part that talks to the game: the doors that swing, the lamps in it, and the clothes he puts on. What he can do there and when is in closet_plan.rs.
use super::*;
use crate::closet_plan::{before, ease, far, hangs, outfits, written, Rack, Step, Visit, HANGS, LEAVES, LIGHTS, MARK, MOST, RACKS, STANDS, SWING, TURN, WIDE};
use crate::hud_rows::Button;
mod clip { include!("../../moves/clip.rs"); }
/// How somebody stands before his clothes, and what he does when he has something new on: the game's own recordings for its two people, by the numbers it knows them by (a man's, a woman's).
const MOVES: u64 = 0xE0E12B15; const WAITS: [u64; 2] = [0xAF9FDBB9, 0x87A6FCF1]; const NEW: [[u64; 4]; 2] = [[0x7BACA18B, 0xEE2004B8, 0x4B4FB917, 0xF6A3ADB2], [0x7FE27517, 0x54AB6B24, 0xC7D35F75, 0x3DC273D2]]; const MAN: u64 = 0x8B7745B99260A055;
/// What belongs to his body and not to his clothes: eyes, teeth, beard, hair.
const BODY: [u32; 4] = [0xEA24B45E, 0x96EDAE5C, 0x44D2709F, HAIR];
/// Both hands of a controller at the wardrobe: the cross chooses, A and B leave, X puts an outfit away.
struct Pad { was: u32, since: Instant, again: Instant, stick: f32 }
impl Pad {
    fn new() -> Pad { KEYS.store(0, Release); Pad { was: 0xFFFF, since: Instant::now(), again: Instant::now(), stick: 0.0 } }
    fn read(&mut self) -> Option<crate::closet_plan::Key> {
        use crate::closet_plan::Key; let mut s = PadState::default(); unsafe { getPadState(&mut s); } let a = |v: i16| { let v = v as f32 / 32767.0; if v.abs() < 0.18 { 0.0 } else { (v - 0.18 * v.signum()) / 0.82 } }; self.stick = a(s.sticks[2]);
        let now = (s.buttons as u32 | crate::hands::choosing(KEYS.load(Acquire))) & 0x700F; let new = now & !self.was; if now != self.was { self.since = Instant::now(); self.again = Instant::now(); } self.was = now;
        let k = if new != 0 { new } else if now & 15 != 0 && self.since.elapsed().as_millis() > 480 && self.again.elapsed().as_millis() > 420 { self.again = Instant::now(); now & 15 } else { 0 };
        [(4, Key::Left), (8, Key::Right), (1, Key::Up), (2, Key::Down), (0x1000, Key::Yes), (0x2000, Key::Back), (0x4000, Key::Keep)].iter().find(|q| k & q.0 != 0).map(|q| q.1)
    }
}
pub(super) struct Closet { leaves: [Piece; 2], lamps: Piece, clothes: Piece, visit: Option<Visit>, me: Id, /** hair, beard, eyes and teeth as he came in */ body: Vec<(u32, u32)>, came: V, first: u32, cam: u64, pad: Pad, open: f32, was_open: bool, put_away: Vec<Vec<u32>>, after: Instant, prompts: Prompts, does: Option<(u64, Instant)>, n: usize, last: usize, todo: String }
impl Closet {
    pub fn new() -> Closet {
        let p = |k: usize| Piece::turned(LEAVES[k].0, LEAVES[k].1, TURN, 45, true); let put_away = outfits(&std::fs::read_to_string(closet()).unwrap_or_default());
        Closet { leaves: [p(0), p(1)], lamps: Piece::turned(LIGHTS, STANDS, TURN, 45, false), clothes: Piece::turned(HANGS, STANDS, TURN, 45, false), visit: None, me: Id::default(), body: vec![], came: [0.0; 3], first: 0, cam: 0, pad: Pad::new(), open: 0.0, was_open: false, put_away, after: ago(9000), prompts: Prompts { have: vec![] }, does: None, n: 0, last: 0, todo: String::new() }
    }
    pub fn busy(&self) -> bool { self.visit.is_some() }
    /// All of it away; he is free, as he came.
    pub fn end(&mut self) { self.prompts.clear(); if self.visit.take().is_some() { self.leave(false); } for p in &mut self.leaves { p.end(); } self.lamps.end(); self.clothes.end(); self.open = 0.0; }
    fn many(&self, have: &[String]) -> [usize; RACKS.len()] { std::array::from_fn(|k| match RACKS[k] { Rack::Outfits => self.put_away.len(), Rack::Of(r) => hangs(r, have).len() }) }
    fn face(&self, look: [f32; 2], turn: f32) { let (s, c) = turn.sin_cos(); call(HEADING, &[self.me.0, self.me.1, f(heading([look[0] * c - look[1] * s, look[0] * s + look[1] * c]))]); }
    fn put(&self, look: [f32; 2]) { let w = world(MARK); let Id(a, b) = self.me; call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); self.face(look, 0.0); }
    fn man(&self) -> usize { (unsafe { nativeExists(MAN) } != 0 && !yes(MAN, &[self.me.0, self.me.1])) as usize }
    /// He stands and looks himself over; `new`: he has just put something on.
    fn stand(&mut self, new: bool) {
        if clip::CALLS.iter().any(|&n| unsafe { nativeExists(n) } == 0) || !clip::ready(MOVES) { return } let m = self.man(); if new { self.n += 1; let c = NEW[m][self.n % 4]; clip::play(self.me, MOVES, c, clip::How { flags: 0, into: 0.30, out: 0.35, ..clip::How::default() }); self.does = Some((c, Instant::now())); return }
        let over = match self.does { None => true, Some((c, t)) => t.elapsed().as_millis() > 500 && (!clip::playing(self.me, MOVES, c) || c != WAITS[m] && clip::at(self.me, MOVES, c) > 0.90) }; if over { clip::play(self.me, MOVES, WAITS[m], clip::How { flags: clip::LOOP, into: 0.35, out: 0.35, ..clip::How::default() }); self.does = Some((WAITS[m], Instant::now())); }
    }
    /// Whatever he puts on, his hair, his beard, his eyes and his teeth stay his: what is missing of them comes back. On 31 December 2026 he stood there bald once, right after a start.
    fn whole(&self) {
        let on = worn::worn(self.me); if on.len() < 8 { return }
        for p in &self.body { if !on.iter().any(|q| q.1 == p.1) { let ok = worn::wear(self.me, p.0); log(&format!("the wardrobe: something of his own was missing ({:08X}), on again: {ok}", p.1)); } }
    }
    /// What he has chosen on all racks, put on one after the other over what he came in.
    fn dress(&mut self, v: &Visit, have: &[String], cap: &mut Cap, s: &Settings) {
        let him = Who(self.me.0, self.me.1); if self.first != 0 { unsafe { outfitApply(him, self.first); } for _ in 0..6 { unsafe { scriptWait(0) } } } cap.off();
        if v.at[0] > 0 { if let Some(l) = self.put_away.get(v.at[0] - 1).cloned() { let on = worn::worn(self.me); let kinds: Vec<u32> = on.iter().filter(|p| [HOODIES, JACKETS, HATS].contains(&p.1) && !l.contains(&p.0)).map(|p| p.1).collect(); if !kinds.is_empty() { worn::strip(self.me, &kinds); } for i in l { if !on.iter().any(|p| p.0 == i) { worn::wear(self.me, i); } } } }
        for (k, r) in RACKS.iter().enumerate() { let Rack::Of(r) = *r else { continue }; if v.at[k] == 0 { continue } let Some(it) = hangs(r, have).get(v.at[k] - 1).copied() else { continue }; if !self.on(r, it, cap, s) { log(&format!("the wardrobe: \"{}\" does not go on", it.name)); } } self.whole();
    }
    fn on(&self, r: Rail, it: &Item, cap: &mut Cap, s: &Settings) -> bool {
        if it.tied != 0 { worn::strip(self.me, &[HATS]); return cap.on(self.me, it.tied, s) } if r == Rail::Caps { cap.off(); } if it.id == merch::HOOD { merch::ours(); }
        if r == Rail::Hoods { worn::strip(self.me, &[JACKETS]); } if r == Rail::Suits { worn::strip(self.me, &[HOODIES]); for &c in it.with.iter().filter(|&&c| c != 0) { worn::wear(self.me, c); } }
        let on = worn::wear_pack(self.me, it.id, it.pack); if r == Rail::Jackets && it.with[0] != 0 && !worn::worn(self.me).iter().any(|p| p.1 == TEES || p.1 == SHIRTS || p.1 == HOODIES) { worn::wear(self.me, it.with[0]); } on
    }
    fn leave(&mut self, wears: bool) {
        cam_off(&mut self.cam, 0); let Id(a, b) = self.me; if !wears && self.first != 0 { unsafe { outfitApply(Who(a, b), self.first); } } self.whole(); if self.first != 0 { unsafe { outfitRelease(self.first); } self.first = 0; } self.does = None;
        call(CLEAR, &[a, b, 1, 0]); let mut to = self.came; to[0] = to[0].max(MARK[0]); to[2] = MARK[2]; let w = world(to); call(SET_POS, &[a, b, xy(w), f(w[2] + 1.0), 0, 0, 1, f(0.0)]); call(HEADING, &[a, b, f(heading([1.0, 0.0]))]); call(FREEZE, &[a, b, 0]); unsafe { blockGameInput(0); }
    }
    fn cameras(&mut self, v: &Visit) {
        let s = STANDS[2]; let view = if v.step == Step::Opening || v.step == Step::Dark { let k = ease(v.t / 2.2); View { eye: [-59.55 - 0.35 * k, 104.95 + 0.12 * k, s + 1.82], aim: [-62.30, 106.22, s + 1.16], fov: 50.0 } }
            else { let q = crate::closet_plan::view(RACKS[v.rack]); View { eye: [MARK[0] + q[0], MARK[1] - q[4], s + q[1]], aim: [MARK[0], MARK[1] - q[4], s + q[2]], fov: q[3] } };
        camera(&mut self.cam, view);
    }
    /// One picture. True while he is at it: then nothing else of the shop is asked.
    pub fn step(&mut self, me: Id, feet: V, dt: f32, may: bool, gone: bool, seen: bool, have: &[String], cap: &mut Cap, set: &Settings) -> bool {
        let d = far(feet); if d > 60.0 && self.visit.is_none() { if self.leaves[0].standing() || self.lamps.standing() { self.end(); } return false }
        if d < 45.0 { for p in self.leaves.iter_mut().chain([&mut self.lamps, &mut self.clothes]) { if p.keep() { break } } }
        // the doors follow what he does there
        let want = self.visit.as_ref().is_some_and(|v| v.open()); if want != self.was_open { self.was_open = want; noise(if want { "closet_open" } else { "closet_shut" }, [STANDS[0] + 0.6, STANDS[1], STANDS[2] + 1.1], 12.0, 0.75 * set.sound, false); }
        let old = self.open; self.open = (self.open + (if want { dt } else { -dt }) / SWING).clamp(0.0, 1.0); if self.open != old { let a = ease(self.open) * WIDE; for (p, l) in self.leaves.iter().zip(LEAVES) { if p.standing() { call(HEADING, &[p.id.0, p.id.1, f(TURN + l.2 * a)]); } } } self.lamps.show(self.open > 0.03); self.clothes.show(self.open > 0.0);
        if self.open > 0.03 { let k = ease(self.open) * set.lamps; for (x, y, z, reach, n) in [(-61.98f32, 106.86f32, 2.18f32, 2.4f32, 9.0f32), (-61.98, 105.32, 2.18, 2.4, 9.0), (-61.70, 106.09, 1.25, 1.9, 4.0)] { let w = world([x, y, STANDS[2] + z]); call(LIGHT, &[xy(w), f(w[2]), 255, 206, 148, f(reach), f(n * k)]); } }
        if gone || self.visit.is_some() && self.me != me { if self.visit.take().is_some() { self.leave(false); self.after = Instant::now(); log("the wardrobe: he is called away"); } self.prompts.clear(); return false }
        let near = before(feet); if near && unsafe { nativeExists(HOLD_OFF) } != 0 && self.visit.is_none() { for c in [0xD9D0E1C0u64, 0xCEFD9220] { call(HOLD_OFF, &[0, c, 1]); } if clip::CALLS.iter().all(|&n| unsafe { nativeExists(n) } != 0) { clip::ready(MOVES); } }
        // in a test run the file may give the orders
        let mut order = None; if seen && set.todo.starts_with("closet") && set.todo != self.todo { self.todo = set.todo.clone(); order = self.todo.split_whitespace().nth(1).map(str::to_string); log(&format!("asked by the file: {}", self.todo)); }
        if self.visit.is_none() {
            let hit = self.prompts.step(&if near && may && self.after.elapsed().as_millis() > 900 { vec![(1u8, "Open the closet".to_string())] } else { vec![] }) == 1;
            if hit || near && order.as_deref() == Some("open") { self.prompts.clear(); self.me = me; self.came = feet; self.pad = Pad::new(); self.does = None; self.visit = Some(Visit::new(self.last)); log("he opens his wardrobe"); }
            return self.visit.is_some()
        }
        use crate::closet_plan::{Do, Key}; let mut v = self.visit.take().unwrap(); let many = self.many(have); let full = self.put_away.len() >= MOST;
        let key = order.and_then(|o| [("left", Key::Left), ("right", Key::Right), ("up", Key::Up), ("down", Key::Down), ("yes", Key::Yes), ("back", Key::Back), ("keep", Key::Keep)].into_iter().find(|q| q.0 == o).map(|q| q.1)).or(if may || seen { self.pad.read() } else { None });
        match v.tick(if may || seen { dt.min(0.1) } else { 0.0 }, &many, full, key, self.pad.stick) {
            Do::Enter => { self.body = worn::worn(me).into_iter().filter(|p| BODY.contains(&p.1)).collect(); self.first = unsafe { outfitSave(Who(me.0, me.1)) }; call(CLEAR, &[me.0, me.1, 1, 0]); call(FREEZE, &[me.0, me.1, 1]); self.put([-1.0, 0.0]); }
            Do::Face => { self.put([1.0, 0.0]); self.stand(false); }
            Do::Wear => { noise("hanger", [MARK[0] - 0.8, MARK[1], MARK[2] + 1.5], 9.0, 0.6 * set.sound, false); self.dress(&v, have, cap, set); self.stand(true); let i = v.at[v.rack]; log(&format!("the wardrobe: {:?} {i}", RACKS[v.rack])); }
            Do::Keep => { let l: Vec<u32> = worn::worn(me).iter().filter(|p| !BODY.contains(&p.1)).map(|p| p.0).collect(); if !l.is_empty() && !self.put_away.contains(&l) { self.put_away.push(l); } if !set.free { put_down(have, cap.id.valid()); } }
            Do::Leave(w) => { if !w { cap.off(); } self.leave(w); self.last = v.rack; log(&format!("he shuts his wardrobe, wears it: {w}")); }
            Do::Done => { self.after = Instant::now(); return false }
            Do::Nothing => {}
        }
        if v.step != Step::Back { deaf(); if v.step == Step::Choosing { self.face([1.0, 0.0], v.turn); self.stand(false);
                // two lamps of the room for him: one over the camera, one lower from the side
                if set.lamps > 0.0 { for (x, y, z, c, reach, n) in [(1.70f32, -0.55f32, 2.10f32, [255u64, 234, 210], 4.2f32, 34.0f32), (1.35, 0.95, 1.20, [206, 222, 255], 3.2, 9.0)] { let w = world([MARK[0] + x, MARK[1] + y, MARK[2] + z]); call(LIGHT, &[xy(w), f(w[2]), c[0], c[1], c[2], f(reach), f(n * set.lamps)]); } } }
            self.cameras(&v); let name = match RACKS[v.rack] { Rack::Outfits => match v.at[0] { 0 => "As you came in".to_string(), i => format!("Your outfit {i}") }, Rack::Of(r) => match v.at[v.rack] { 0 => "Nothing from here".to_string(), i => hangs(r, have).get(i - 1).map_or(String::new(), |i| i.name.to_string()) } };
            let (keys, line, name) = v.rows(&many, &name, full); if !keys.is_empty() { let mut top = Row::new(0.0205); for (b, t) in &keys { top = if *b == "X" { top.key(Button::X, t) } else { row(b, t, top) }; } hud::corner(&[top, Row::new(0.0205).text(&line, PALE), Row::new(0.0330).text(&name, BRIGHT)], 1.0); } }
        let k = v.dark(); if k > 0.0 { unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (k * 255.0) as u32) } } self.visit = Some(v); true
    }
    /// The lines of the outfits he has put away, for the file.
    pub fn lines(&self) -> String { self.put_away.iter().map(|l| written(l) + "\n").collect() }
}

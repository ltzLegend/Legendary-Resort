// The number boards at the roulette tables (board135): the number that hit, the twenty before it and the call, each a lit plate on the monitor at the
// wheel's corner of the table. The wheels' plugin says what fell and whether bets go down ("legendary.wheelboard"); it keeps the numbers while nobody
// sits there, so the board never starts from nothing. Only the side he looks at is laid. (the owner, 24 Dec 2026: "All the info of numbers hit should be on
// the board itself by the table." "The board resets in game by the table.")
static FELL: Mutex<[Option<Fell>; 3]> = Mutex::new([None; 3]);
extern "C" fn wheeled(_: *const c_char, json: *const c_char, _: *mut c_void) { if json.is_null() { return } if let Some((t, f)) = (unsafe { CStr::from_ptr(json) }).to_str().ok().and_then(fell) { if let Ok(mut m) = FELL.lock() { m[t] = Some(f); } } }
struct Plate { p: Piece, kind: u8, n: u8, at: Option<[f32; 2]> }
struct Sign { plates: Vec<Plate>, back: bool, said: Option<Fell> }
struct Signs { all: [Sign; 3] }
impl Signs {
    fn new() -> Signs { Signs { all: std::array::from_fn(|_| Sign { plates: vec![], back: false, said: None }) } }
    fn clear(&mut self) { for s in &mut self.all { for p in &mut s.plates { p.p.off(); } s.plates.clear(); s.said = None; } }
    fn standing(&self) -> bool { self.all.iter().any(|s| s.plates.iter().any(|p| p.p.standing())) }
    fn far(feet: V) -> f32 { BOARDS.iter().map(|b| gap(feet, b.0)).fold(999.0, f32::min) }
    /// One step; true when the game made something.
    fn step(&mut self, feet: V) -> bool {
        let told = FELL.lock().map(|m| *m).unwrap_or([None; 3]); let mut made = false;
        for (k, s) in self.all.iter_mut().enumerate() {
            let (foot, turn) = BOARDS[k]; let d = gap(feet, foot); let Some(f) = told[k] else { continue };
            if d > 17.0 || (feet[2] - foot[2]).abs() > 3.4 { if (d > 20.0 || (feet[2] - foot[2]).abs() > 3.4) && !s.plates.is_empty() { for p in &mut s.plates { p.p.off(); } s.plates.clear(); s.said = None; } continue }
            let back = behind(foot, turn, feet); let all = s.said != Some(f) || s.back != back || s.plates.iter().any(|p| p.at.is_some() && !p.p.standing()); let want = plates(&f);
            if !all && s.plates.iter().filter(|p| p.at.is_some()).count() == want.len() { continue }
            let turned = s.back != back; let have: Vec<_> = s.plates.iter().map(|p| (p.kind, p.n, p.at)).collect(); let mut o = deal(&have, &want); let mut whole = true;
            for (i, w) in want.iter().enumerate() {
                if o[i].is_none() { let key = [&HITS[..], &NUMBERS[..], &CALLS[..]][w.0 as usize][w.1 as usize]; s.plates.push(Plate { p: Piece::new(key), kind: w.0, n: w.1, at: None }); o[i] = Some(s.plates.len() - 1); }
                let q = &mut s.plates[o[i].unwrap()]; let (at, tu) = on_stand(foot, turn, w.2, SKIN, back);
                if !q.p.standing() { if made { whole = false; continue } made |= q.p.keep(at, tu, 32); if q.p.standing() { q.at = Some(w.2); } else { whole = false; } continue }
                if q.at != Some(w.2) || turned { if !ours(q.p.id, q.p.key) { q.p.id = Id::default(); q.at = None; whole = false; continue } q.p.put(at, tu); if q.at.is_none() { call(DISPLAY, &[q.p.id.0, q.p.id.1, 1]); } q.at = Some(w.2); }
            }
            // what is not needed now waits unseen; too many are taken away
            let keep: Vec<usize> = o.iter().flatten().copied().collect(); for (i, q) in s.plates.iter_mut().enumerate() { if !keep.contains(&i) && q.at.is_some() { q.at = None; if q.p.standing() { call(DISPLAY, &[q.p.id.0, q.p.id.1, 0]); } } }
            if s.plates.len() > 64 { if let Some(i) = (0..s.plates.len()).find(|i| !keep.contains(i)) { s.plates[i].p.off(); s.plates.remove(i); } }
            s.back = back; if whole { s.said = Some(f); }
        }
        made
    }
}

// The progressives on the tall screens beside the dealers (tall124): three meters at the blackjack tables, one at the Ultimate table with a tenth of it below.
// The casino's plugin says how high they stand ("legendary.progressive"). The pictures have figures printed on them for whoever sees them from afar; at the
// screens near him little tiles with the true ones lie over them, on the side he looks at. A tile that is not needed waits, hidden, until its figure comes again.
include!("meter.in");
#[derive(Clone, Copy, Default)] struct Heard { cents: [u64; 4], lit: u8, table: u8, eyes: u8, won: Option<(u64, u8, u8)> }
static METERED: Mutex<Heard> = Mutex::new(Heard { cents: [0; 4], lit: 0, table: 0, eyes: 0, won: None });
extern "C" fn metered(_: *const c_char, json: *const c_char, _: *mut c_void) {
    if json.is_null() { return } let Ok(j) = (unsafe { CStr::from_ptr(json) }.to_str()) else { return }; let Some(c) = number_of(j, "cents") else { return }; let n = |k: &str| number_of(j, k).unwrap_or(0);
    if let Ok(mut m) = METERED.lock() { m.cents = [c, n("mega"), n("major"), n("minor")]; m.lit = n("lit") as u8; m.table = n("bj") as u8; m.eyes = n("eyes") as u8; if let Some(w) = number_of(j, "won") { m.won = Some((w, n("what") as u8, n("at") as u8)); } }
}
struct Tile { p: Piece, figure: u8, big: bool, used: bool }
impl Tile { fn show(&self, on: bool) { if self.p.standing() { call(DISPLAY, &[self.p.id.0, self.p.id.1, on as u64]); } } }
/// One screen near him: which stand, which side, the tiles, and which of them lies on every place.
struct Board { stand: usize, back: bool, tiles: Vec<Tile>, on: Vec<Option<usize>>, plate: Piece, plated: bool }
impl Board {
    fn new() -> Board { Board { stand: usize::MAX, back: false, tiles: vec![], on: vec![], plate: Piece::new(WINNER), plated: false } }
    fn rest(&mut self) { for t in &mut self.tiles { t.used = false; t.show(false); } self.on.clear(); self.stand = usize::MAX; self.plate.off(); self.plated = false; }
    fn clear(&mut self) { for t in &mut self.tiles { t.p.off(); } *self = Board::new(); }
    fn step(&mut self, stand: usize, back: bool, wants: &[([f32; 2], bool, u8)], plate: bool, made: &mut bool) {
        if (self.stand, self.back) != (stand, back) || self.on.len() != wants.len() { self.rest(); self.stand = stand; self.back = back; self.on = vec![None; wants.len()]; }
        let (_, foot, turn, _) = STANDS[stand];
        for (i, &(p, big, n)) in wants.iter().enumerate() {
            let (at, tu) = on_stand(foot, turn, p, FACE, back);
            if let Some(t) = self.on[i] { *made |= self.tiles[t].p.keep(at, tu, 30); if !self.tiles[t].p.standing() { self.tiles[t].used = false; self.on[i] = None; } else if self.tiles[t].figure == n { continue } }
            let free = |s: &Board, up: bool| s.tiles.iter().position(|t| !t.used && t.figure == n && t.big == big && t.p.standing() == up);
            let t = match free(self, true) { Some(t) => t, None => {
                if *made { continue } let t = match free(self, false) { Some(t) => t, None => { if self.tiles.len() > 110 { continue } self.tiles.push(Tile { p: Piece::new(if big { BIG } else { SMALL }[n as usize]), figure: n, big, used: false }); self.tiles.len() - 1 } };
                *made |= self.tiles[t].p.keep(at, tu, 30); if !self.tiles[t].p.standing() { continue } t } };
            self.tiles[t].used = true; self.tiles[t].p.put(at, tu); self.tiles[t].show(true); if let Some(o) = self.on[i].replace(t) { self.tiles[o].used = false; self.tiles[o].show(false); }
        }
        // the winner's plate over the title
        if plate || self.plate.standing() { let (at, tu) = on_stand(foot, turn, PLATE, FACE - 0.004, back); if !*made { *made |= self.plate.keep(at, tu, 60); if *made && self.plate.standing() { self.plated = true; } } if self.plate.standing() && self.plated != plate { self.plated = plate; call(DISPLAY, &[self.plate.id.0, self.plate.id.1, plate as u64]); } }
    }
}
/// How long a win stands there: a jackpot longer than a tenth.
fn stands(what: u8) -> f32 { if what == 1 { 14.0 } else { 30.0 } }
struct Meter { boards: [Board; 3], heard: Heard, won: Option<(u64, u8, u8, Instant)> }
impl Meter {
    fn new() -> Meter { Meter { boards: std::array::from_fn(|_| Board::new()), heard: Heard::default(), won: None } }
    fn clear(&mut self) { for b in &mut self.boards { b.clear(); } self.won = None; }
    fn standing(&self) -> bool { self.boards.iter().any(|b| b.tiles.iter().any(|t| t.p.standing())) }
    /// How far he is from the nearest screen.
    fn far(feet: V) -> f32 { STANDS.iter().map(|s| gap(feet, s.1)).fold(999.0, f32::min) }
    /// One step; true when the game made something.
    fn step(&mut self, feet: V, s: &Settings, clock: f32) -> bool {
        if let Ok(mut m) = METERED.lock() { if let Some((w, what, at)) = m.won.take() { self.won = Some((w, what, at, Instant::now())); let p = STANDS.iter().find(|q| q.0 == at).map_or([96.14, 22.0, 8.6], |q| [q.1[0], q.1[1], 8.6]); noise("prize/win", p, 40.0, 0.9 * s.sound, false); log(&format!("a progressive is hit at table {at}: {w} cents ({what})")); } self.heard = *m; }
        if self.heard.cents[0] == 0 { return false } let mut made = false; let h = self.heard;
        if self.won.is_some_and(|w| w.3.elapsed().as_secs_f32() > stands(w.1)) { self.won = None; }
        let dark = self.won.is_some_and(|w| w.3.elapsed().as_secs_f32() % 0.7 > 0.46);
        // the three nearest screens run; a board stays at its stand while that is one of them
        let mut near: Vec<(f32, usize)> = STANDS.iter().enumerate().map(|(k, q)| (gap(feet, q.1), k)).filter(|q| q.0 < 13.0).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); near.truncate(3);
        for b in &mut self.boards { if b.stand != usize::MAX && !near.iter().any(|n| n.1 == b.stand) { b.rest(); } }
        for &(_, k) in &near {
            let Some(i) = self.boards.iter().position(|b| b.stand == k).or_else(|| self.boards.iter().position(|b| b.stand == usize::MAX)) else { continue }; let (table, foot, turn, uth) = STANDS[k];
            let mine = self.won.filter(|w| w.2 == table); let all: &[(&[[f32; 2]], bool, u64, u8)] = &if uth { vec![(ROYAL.0, ROYAL.1, h.cents[0], 0), (TENTH.0, TENTH.1, h.cents[0] / 10, 1)] } else { vec![(MEGA.0, MEGA.1, h.cents[1], 2), (MAJOR.0, MAJOR.1, h.cents[2], 3), (MINOR.0, MINOR.1, h.cents[3], 4)] };
            let mut wants = Vec::with_capacity(24); for &(at, big, c, what) in all { let hit = mine.filter(|w| w.1 == what); let c = hit.map_or(c, |w| w.0); for (p, n) in at.iter().zip(figures(c, at.len())) { wants.push((*p, big, if hit.is_some() && dark { 11 } else { n })); } }
            self.boards[i].step(k, behind(foot, turn, feet), &wants, mine.is_some() && !dark, &mut made);
        }
        // a red sensor glows where somebody has a chip on it, and all of them at the table where it is won
        let p0 = s.lamps * s.sensor; if p0 > 0.0 {
            let mut glow = |all: &[V], lit: u8, table: u8| { if gap(feet, all[all.len() / 2]) > 14.0 { return } let won = self.won.is_some_and(|w| w.2 == table); for (k, l) in all.iter().enumerate() { let b = if won { if ((clock * 6.0) as usize + k) % 3 == 0 { 1.6 } else { 0.0 } } else if lit >> k & 1 == 1 { 1.0 } else { 0.0 }; if b > 0.0 { let w = world(*l); call(LIGHT, &[xy(w), f(w[2] + 0.035), 255, 24, 20, f(0.30), f(p0 * b)]); } } };
            glow(&SENSORS, h.lit, 16); for (t, eyes) in &EYES { glow(eyes, if h.table == *t { h.eyes } else { 0 }, *t); }
        }
        made
    }
}

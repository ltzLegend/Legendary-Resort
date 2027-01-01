//! What the pool stage does and when: places of the pieces and of the guests, the beat, lamps, which picture is on the light wall. No game in here.
/// Local metres of the stage: x along its front, y towards the crowd, z above the deck.
pub type V = [f32; 3];
pub const DECK: f32 = 4.45; const TURN: f32 = -61.9; const O: [f32; 2] = [-10.15, 53.74]; const C: f32 = 0.9396926; const S: f32 = 0.3420201;
pub fn site(p: V) -> V { let (s, c) = TURN.to_radians().sin_cos(); let (rx, rd, fx, fd) = (c, -s, -s, -c); [O[0] + rx * p[0] + fx * p[1], O[1] + rd * p[0] + fd * p[1], DECK + p[2]] }
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn unworld(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The game's heading in radians of something that looks `h` degrees to the left of the crowd's direction.
/// Where the middle of the site lies in the stage's own frame, and the turn of a thing made in the site's frame (the wing's light lines).
pub fn home() -> (V, f32) { let (s, c) = TURN.to_radians().sin_cos(); let (x, y) = (-O[0], -O[1]); ([x * c - y * s, -x * s - y * c, -DECK], -TURN) }
pub fn yaw(h: f32) -> f32 { (340.0 + TURN + h).rem_euclid(360.0).to_radians() }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
pub const GLASS: [f32; 4] = [0.60, 6.30, 3.5, 3.0]; pub const TOP: f32 = 0.045; pub const BOARDS: f32 = 0.90;
/// His own place in the middle of the glass floor, where he can dance.
pub const HIS: V = [0.60, 5.90, TOP];

pub const GUESTS: usize = 26;
/// Where the guests dance: on the glass and round it, never on his place, never behind the towers. (x, y, height, look in degrees away from the DJ)
pub fn spot(i: usize) -> ([f32; 3], f32) {
    const P: [[f32; 3]; GUESTS] = [[-0.95, 3.75, 6.], [0.55, 3.62, -4.], [2.05, 3.80, -10.], [3.42, 4.05, -18.], [-2.25, 4.30, 16.], [-0.90, 5.05, 28.], [2.35, 5.00, -30.], [3.55, 5.60, -22.], [-2.35, 5.75, 24.], [-1.05, 6.55, 150.],
        [2.15, 6.55, -8.], [3.45, 7.10, 196.], [-2.20, 7.30, 14.], [-0.75, 7.85, 4.], [0.60, 7.55, -3.], [2.05, 7.90, 160.], [3.30, 8.55, -16.], [-1.70, 8.85, 12.], [0.05, 8.98, 2.], [1.75, 9.05, -6.],
        [5.45, 4.95, -28.], [5.70, 6.60, -30.], [-4.25, 5.20, 26.], [-4.40, 6.75, 24.], [-0.40, 10.75, 4.], [1.65, 10.95, -8.]];
    let p = P[i % GUESTS]; let glass = (p[0] - GLASS[0]).abs() < GLASS[2] && (p[1] - GLASS[1]).abs() < GLASS[3]; ([p[0], p[1], if glass { TOP } else { 0.0 }], p[2])
}
/// How wild a guest dances: 0 swaying with a drink or a phone, 4 hands in the air.
pub fn joaat(s: &str) -> u32 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) }
const CALM: [&str; 6] = ["stand_dance_techno_low", "stand_dance_latin_drink_med", "stand_dance_techno_sexy_low", "stand_dance_rock_drink_low", "stand_dance_latin_med", "stand_dance_hiphop_med"];
const WARM: [&str; 7] = ["stand_dance_techno_med", "stand_dance_techno_handsinair_low", "stand_dance_techno_sexy_med", "stand_dance_techno_handsinair_med", "stand_dance_hiphop_sexy_med", "stand_dance_rock_drink_med", "stand_cheer_drink"];
const WILD: [&str; 8] = ["stand_dance_techno_high", "stand_dance_techno_handsinair_high", "stand_dance_techno_max", "stand_dance_techno_handsinair_max", "stand_dance_techno_sexy_max", "stand_dance_techno_handsinair_med", "stand_cheer", "stand_dance_techno_med"];
pub fn steps(i: usize, turn: u32, night: bool) -> u32 {
    let k = (i as u32).wrapping_mul(7).wrapping_add(turn.wrapping_mul(5)); let front = i < 8;
    let l: &[&str] = if night { if front || (i + turn as usize) % 3 != 0 { &WILD } else { &WARM } } else if front || (i + turn as usize) % 2 == 0 { &WARM } else { &CALM };
    joaat(l[k as usize % l.len()])
}
/// Seconds a guest keeps to one way of dancing.
pub fn stay(i: usize, turn: u32) -> f32 { 24.0 + ((i as u32 * 37 + turn * 53) % 31) as f32 }

/// The programme on the light wall: four pictures follow each other on the half beats, every 32 beats another set.
pub fn picture(half: u32) -> usize { const SETS: [usize; 6] = [2, 1, 0, 2, 3, 1]; let set = SETS[(half / 64) as usize % 6]; set * 4 + (if set == 2 { half / 2 } else { half }) as usize % 4 }
/// The big moments: every 64 beats fountains of sparks at the front of the stage and everybody's hands go up, and white jets then and half way between.
pub fn drop(beat: u32) -> bool { beat >= 64 && beat % 64 < 8 }
pub fn jets(beat: u32) -> bool { beat >= 32 && beat % 32 < 4 }
/// What the DJ does at his desk, by the style he plays: the game's own.
pub const DECKS: [&str; 5] = ["prop_djbooth_techno", "prop_djbooth_techno", "prop_djbooth_techno", "prop_djbooth_latin", "prop_djbooth_hiphop"];
/// From inside the casino nobody sees or hears the stage; the game keeps only so many people at a time, and they belong there then. (site metres)
pub fn walled(p: V) -> bool { (45.6..=109.2).contains(&p[0]) && (-9.5..=26.4).contains(&p[1]) && (6.6..=14.5).contains(&p[2]) }
/// Inside BACKSTAGE, the club in the hotel wing: the stage stays, its people and its music rest until he comes out again. (site metres, his middle)
pub fn clubbing(p: V) -> bool { (-67.0..=-56.4).contains(&p[0]) && (90.2..=110.4).contains(&p[1]) && (4.6..=10.9).contains(&p[2]) || boarding(p) }
/// Inside THE BOARD, the sportsbook in the same wing (its own directions: s along the wall of the deck, t into the house).
pub fn boarding(p: V) -> bool { let (x, d) = (p[0] + 44.42, p[1] - 57.41); let (s, t) = (-0.4274 * x + 0.9041 * d, -0.9041 * x - 0.4274 * d); (0.9..=12.9).contains(&t) && (-0.4..=12.4).contains(&s) && (s > 4.1 || t < 7.3) && (4.6..=10.2).contains(&p[2]) }
/// Under a roof of the resort, with walls or glass between him and the stage: the lobby, the hall, the rooms above.
pub fn indoors(p: V) -> bool { (-27.0..=112.0).contains(&p[0]) && (-27.0..=27.5).contains(&p[1]) && (6.5..=19.0).contains(&p[2]) || (-72.0..=-53.6).contains(&p[0]) && (86.0..=112.0).contains(&p[1]) && p[2] > 26.0 }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
pub fn tiles(beat: u32) -> usize { const T: [usize; 8] = [0, 2, 0, 2, 1, 3, 1, 3]; T[(beat / 4 % 2 * 4 + beat % 4) as usize] }
const PINK: [f32; 3] = [255., 40., 150.]; const CYAN: [f32; 3] = [30., 215., 255.]; const VIOLET: [f32; 3] = [140., 60., 255.]; const GOLD: [f32; 3] = [255., 180., 80.]; const BLUE: [f32; 3] = [40., 95., 255.];
#[derive(Clone, Copy, Debug)] pub struct Lamp { pub at: V, pub rgb: [f32; 3], pub reach: f32, pub power: f32 }
pub const LAMPS: usize = 9;
/// `kick`: 1 on the beat, falling to 0 before the next one.
pub fn lamp(i: usize, beat: u32, t: f32, kick: f32) -> Lamp {
    let four = [PINK, CYAN, VIOLET, GOLD, BLUE]; let c = |k: u32| four[((beat / 2 + k) % 5) as usize]; let pulse = 0.42 + 0.95 * kick;
    match i {
        0..=3 => { let a = t * 0.55 + i as f32 * std::f32::consts::FRAC_PI_2; Lamp { at: [GLASS[0] + 2.35 * a.cos(), GLASS[1] + 2.05 * a.sin(), 3.3], rgb: c(i as u32 * 2), reach: 6.8, power: 1.0 * pulse } }
        4 => Lamp { at: [GLASS[0], GLASS[1], 4.6], rgb: [255., 205., 230.], reach: 9.0, power: 0.32 + 0.5 * kick },
        5 | 6 => Lamp { at: [if i == 5 { -3.1 } else { 3.1 }, 3.1, 2.4], rgb: c(i as u32), reach: 6.0, power: 0.55 * pulse },
        7 => Lamp { at: [0.0, 1.9, 3.1], rgb: [255., 190., 210.], reach: 4.6, power: 1.15 },                       // on the DJ
        _ => { let p = picture(beat * 2) / 4; Lamp { at: [0.0, -0.2, 4.9], rgb: [VIOLET, CYAN, PINK, GOLD][p], reach: 5.0, power: 0.07 + 0.05 * kick } }       // from above, it must not wash out the light wall behind him
    }
}
/// The light wall has a strong set of pictures for the sun and a soft one for the night. The sun is down at a quarter to six on the game's clock; until 29 December 2026 the strong set stayed on until seven
/// and stood in the dusk like a white window, seen as far as the lobby.
pub fn sunny(h: u32, m: u32) -> bool { let t = h as f32 + m as f32 / 60.0; (6.8..17.8).contains(&t) }
/// 0 by day, 1 at night.
pub fn dark(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; let up = ((t - 18.6) / 1.2).clamp(0., 1.); let off = ((7.0 - t) / 1.0).clamp(0., 1.); if t > 12.0 { up } else { off } }

/// Finds the pulse in what the PC plays: how much louder three bands get every hundredth of a second, the distance at which that repeats itself, and where in it we are.
pub struct Ear { rate: f32, lo: [f32; 2], mid: [f32; 2], e: [f32; 3], old: [f32; 3], n: u32, frame: u32, flux: Vec<f32>, at: usize, filled: usize, since: usize, pub level: f32, pub pulse: Option<(f32, f32)>, pub sure: f32, k: [f32; 2], /** hundredths of a second between beats that this music can have */ pub span: (f32, f32) }
pub const FRAMES: usize = 640;
impl Ear {
    pub fn new(rate: f32) -> Ear { let k = |hz: f32| 1.0 - (-2.0 * std::f32::consts::PI * hz / rate).exp(); Ear { rate, lo: [0.; 2], mid: [0.; 2], e: [0.; 3], old: [-9.; 3], n: 0, frame: (rate / 100.0) as u32, flux: vec![0.; FRAMES], at: 0, filled: 0, since: 0, level: 0., pulse: None, sure: 0., k: [k(140.0), k(2200.0)], span: (36.0, 72.0) } }
    /// One sample; true when the pulse was measured anew (twice a second): `pulse` = (seconds between beats, seconds since the last one).
    pub fn hear(&mut self, x: f32) -> bool {
        self.lo[0] += self.k[0] * (x - self.lo[0]); self.lo[1] += self.k[0] * (self.lo[0] - self.lo[1]); self.mid[0] += self.k[1] * (x - self.mid[0]); self.mid[1] += self.k[1] * (self.mid[0] - self.mid[1]);
        let (l, m, h) = (self.lo[1], self.mid[1] - self.lo[1], x - self.mid[1]); self.e[0] += l * l; self.e[1] += m * m; self.e[2] += h * h; self.n += 1; self.level += (x.abs() - self.level) / (1.5 * self.rate);
        if self.n < self.frame { return false } let mut g = 0.0; for i in 0..3 { let v = (self.e[i] / self.n as f32 + 1e-8).ln(); g += (v - self.old[i]).max(0.0) * [1.3, 0.8, 0.8][i]; self.old[i] += (v - self.old[i]) * 0.6; self.e[i] = 0.0; } self.n = 0;
        self.flux[self.at] = g; self.at = (self.at + 1) % FRAMES; self.filled = (self.filled + 1).min(FRAMES); self.since += 1; if self.since < 50 || self.filled < 300 { return false } self.since = 0; self.measure(); true
    }
    fn measure(&mut self) {
        let n = self.filled; let mut v: Vec<f32> = (0..n).map(|i| self.flux[(self.at + FRAMES - n + i) % FRAMES]).collect(); let mean = v.iter().sum::<f32>() / n as f32; for x in &mut v { *x -= mean } let zero: f32 = v.iter().map(|x| x * x).sum::<f32>() + 1e-6;
        let ac = |lag: f32| -> f32 { let l = lag as usize; let r = lag - l as f32; let mut s = 0.0; for i in l + 1..n { s += v[i] * (v[i - l] * (1.0 - r) + v[i - l - 1] * r) } s / zero * n as f32 / (n - l) as f32 };
        let mut best = (0.0f32, 0.0f32); let (mut p, slow) = self.span; while p <= slow { let s = ac(p) + 0.8 * ac(2.0 * p) + 0.6 * ac(4.0 * p) - 0.25 * ac(1.5 * p); let s = s * (1.0 - 0.10 * ((p - 47.0) / 20.0).abs()) * if self.pulse.is_some_and(|q| (q.0 * 100.0 - p).abs() < 1.2) { 1.35 } else { 1.0 }; if s > best.1 { best = (p, s) } p += 0.25 }
        self.sure = best.1; if best.1 < 0.32 { self.pulse = None; return } let p = best.0; let mut top = (0.0, f32::MIN); let mut a = 0.0; while a < p { let mut s = 0.0; let mut w = 1.0; let mut q = a; while (q as usize) + 2 < n && w > 0.05 { let i = n - 1 - q as usize; let r = q.fract(); s += w * (v[i] * (1.0 - r) + v[i - 1] * r); q += p; w *= 0.88 } if s > top.1 { top = (a, s) } a += 0.5 }
        self.pulse = Some((p / 100.0, top.0 / 100.0));
    }
}
/// The show's clock: glides onto the music's pulse while there is one, goes on by itself at 126 beats a minute when there is none.
#[derive(Debug)] pub struct Clock { pub beat: u32, pub since: f32, pub every: f32 }
impl Clock {
    pub fn new() -> Clock { Clock { beat: 0, since: 0.0, every: 60.0 / 126.0 } }
    /// `heard`: (seconds between beats, seconds since the last one), as of now
    pub fn step(&mut self, dt: f32, heard: Option<(f32, f32)>) -> bool {
        self.since += dt; if let Some((p, age)) = heard { let p = p.clamp(0.3, 0.9); self.every += (p - self.every) * (dt * 4.0).min(1.0); let mut e = (age - self.since).rem_euclid(p); if e > p / 2.0 { e -= p } self.since += e * (dt * 3.0).min(0.5); }
        if self.since >= self.every { self.beat = self.beat.wrapping_add(1); self.since -= self.every; if self.since > self.every { self.since = 0.0 } return true } if self.since < 0.0 { self.since = 0.0 } false
    }
    pub fn kick(&self) -> f32 { (-self.since / 0.13).exp() }
    pub fn half(&self) -> u32 { self.beat * 2 + (self.since > self.every * 0.5) as u32 }
}
/// The styles he can ask the DJ for: name, the game's own station without talk, one with talk should the first be missing.
pub const STYLES: [(&str, u32, u32); 5] = [("House", 0x8F9989F8, 0xE3D4F136), ("Dance hits", 0xC2FAF71C, 0x89290E4E), ("Indie dance", 0x9C27704B, 0xCBECB4F9), ("Reggaeton", 0xC842379E, 0xA9A65866), ("Hip-hop", 0xD1394ACD, 0xA7E557A1)];
/// Slowest and fastest beats a minute of those styles.
/// The rooms with music of the house: where they are (x, d, z from-to, in the order they are asked), where the loudspeakers hang, how loud, and a
/// station of their own or none (what the DJ plays).
pub struct Room { pub name: &'static str, pub zones: &'static [[f32; 6]], pub at: &'static [V], pub volume: f32, pub own: Option<[u32; 2]> }
pub const HOUSE: [Room; 6] = [
    Room { name: "bowling", zones: &[[-43., -13., 195., 229.2, 4.0, 10.2]], at: &[[-35., 206., 9.2], [-20., 216., 9.2]], volume: 0.70, own: Some([0xC2FAF71C, 0x89290E4E]) },
    Room { name: "high limit rooms", zones: &[[43., 91., -10., 10., 10.70, 18.7]], at: &[[58., 0., 16.6], [80., 0., 16.6]], volume: 0.50, own: Some([0x9AA7EDD0, 0x73867254]) },
    Room { name: "lounge", zones: &[[76., 110., 17., 28., 10.70, 18.5]], at: &[[93., 22., 16.4]], volume: 0.85, own: None },
    Room { name: "gym", zones: &[[18.73, 30.87, 20.38, 32.60, 6.69, 11.15], [23.97, 26.40, 14.62, 21.23, 6.73, 9.93]], at: &[[22.4, 26.5, 10.6], [27.4, 26.5, 10.6]], volume: 0.72, own: Some([0xD1394ACD, 0xA7E557A1]) },
    // Six loudspeakers since 31 December 2026: with three down the middle the machines were louder than the music at the walls (the owner: "more of the ingames upbeat music and it be louder").
    Room { name: "casino", zones: &[[45., 112., -11., 30., 5.90, 10.70]], at: &[[55., 0., 11.7], [55., 17., 11.7], [77., 0., 11.7], [77., 17., 11.7], [99., 0., 11.7], [99., 17., 11.7]], volume: 1.00, own: None },
    // The same song as on the casino floor, about half as loud (the owner: "you should hear the same in game music that's playing on the casino floor.. just quieter").
    Room { name: "lobby", zones: &[[-17., 17., -21., 8., 1.55, 12.], [-11., 15., 7., 23., 5.90, 12.], [3., 51., 10., 18., 5.90, 10.70]], at: &[[-10., -14., 11.2], [10., -14., 11.2], [0., 1., 11.6], [0., 15., 11.7], [22., 14., 10.6], [42., 14., 10.6]], volume: 0.50, own: None },
];
/// The spa keeps its own quiet music.
const QUIET: [[f32; 6]; 2] = [[9.30, 30.75, 1., 12.50, 6.69, 10.56], [23.97, 26.40, 11.67, 13.38, 6.73, 9.93]];
pub fn house_room(p: V) -> Option<usize> { let in_ = |z: &[f32; 6]| p[0] >= z[0] && p[0] <= z[1] && p[1] >= z[2] && p[1] <= z[3] && p[2] >= z[4] && p[2] <= z[5]; if QUIET.iter().any(in_) { return None } HOUSE.iter().position(|r| r.zones.iter().any(in_)) }
pub const TEMPO: [(f32, f32); 5] = [(114., 136.), (96., 134.), (108., 138.), (84., 114.), (80., 164.)];
pub fn span(s: usize) -> (f32, f32) { let (a, b) = TEMPO[s % TEMPO.len()]; (6000.0 / b, 6000.0 / a) }
/// What the DJ plays by himself: hits by day, house at night.
pub fn style(h: u32) -> usize { match h { 10..=15 => 1, 16..=18 => 2, 7..=9 => 3, _ => 0 } }

pub const POWER: f32 = 9000.0;
#[derive(Clone, Debug, PartialEq)] pub struct Settings { pub on: bool, pub music: f32, pub lamps: f32, pub day: usize, pub night: usize, pub listen: bool, pub speaker: u32, pub say: bool, /** the house's own music indoors, 0 to 1 */ pub house: f32, /** 0 to 15: this picture stays on the light wall */ pub hold: i32, pub power: f32, /** the DJ: so much nearer to the desk, so much higher (m) */ pub dj: [f32; 2] }
impl Default for Settings { fn default() -> Self { Settings { on: true, music: 1.0, lamps: 1.0, day: 16, night: 22, listen: true, speaker: 0xAB09F043, say: false, house: 1.0, hold: -1, power: POWER, dj: [0.0, 0.0] } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or(""); let mut w = l.split_whitespace(); let (Some(k), Some(v)) = (w.next(), w.next()) else { continue }; let n = v.parse::<f32>().ok().filter(|n| n.is_finite());
        match (k, n) { ("enabled", Some(n)) => s.on = n != 0.0, ("music", Some(n)) => s.music = n.clamp(0.0, 1.0), ("house", Some(n)) => s.house = n.clamp(0.0, 2.0), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 4.0), ("hold", Some(n)) => s.hold = n as i32, ("power", Some(n)) => s.power = n.clamp(0.0, 60000.0), ("guests_day", Some(n)) => s.day = (n.max(0.0) as usize).min(GUESTS), ("guests_night", Some(n)) => s.night = (n.max(0.0) as usize).min(GUESTS), ("listen", Some(n)) => s.listen = n != 0.0, ("say", Some(n)) => s.say = n != 0.0, ("dj", Some(n)) => s.dj = [n.clamp(-1.0, 1.0), w.next().and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0).clamp(-0.5, 0.5)], ("speaker", _) => if let Ok(h) = u32::from_str_radix(v.trim_start_matches("0x"), 16) { s.speaker = h }, _ => {} } } s } }

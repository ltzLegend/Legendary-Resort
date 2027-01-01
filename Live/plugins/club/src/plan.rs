//! BACKSTAGE, the club inside the hotel wing at the pool deck: where everybody and everything stands and when it moves. No game in here.
//! Site metres everywhere: x along the hall, d toward the pool, z above the sea.
pub type V = [f32; 3];
const C: f32 = 0.9396926; const S: f32 = 0.3420201;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The game's heading, in radians, of somebody who looks along (dx, dd).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
include!("people.in"); include!("lamps.in");
pub const FLOOR: f32 = 4.47; pub const STAGE: f32 = 5.07;
/// The middle of the way in, on the deck.
pub const DOOR: [f32; 2] = [-54.9, 97.6];
pub fn inside(p: V) -> bool { (-66.9..=-55.5).contains(&p[0]) && (90.3..=110.3).contains(&p[1]) && (4.2..=10.9).contains(&p[2]) }
/// How far he is from the door, on foot at the height of the deck; far away on every other floor of the hotel.
pub fn off(p: V) -> f32 { if inside(p) { 0.0 } else if (3.6..=9.5).contains(&p[2]) { (p[0] - DOOR[0]).hypot(p[1] - DOOR[1]) } else { 999.0 } }
// ---- who is there
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Dance, Booth, Stool, Barman, Door, Decks }
pub const PEOPLE: usize = 26 + 24 + 8 + 2 + 2 + 1;
/// Places that stay his: the middle of the floor, a booth of his own beside the door, two stools at the bar (numbers of the markers, from 0).
pub const HIS_DANCE: usize = 13; pub const HIS_BOOTH: [usize; 4] = [12, 13, 14, 15]; pub const HIS_STOOLS: [usize; 2] = [3, 4];
/// The DJ's hands lie on the mixer when he stands three quarters of a metre behind the middle of the desk (seen live in suite 602).
pub const DESK: V = [-61.75, 107.62, STAGE]; pub const DJ_AT: V = [-61.75, 108.38, STAGE];
pub fn who(i: usize) -> (V, [f32; 2], Does) {
    match i { 0..=25 => (DANCERS[i].0, DANCERS[i].1, Does::Dance), 26..=49 => (BOOTHS[i - 26].0, BOOTHS[i - 26].1, Does::Booth), 50..=57 => (STOOLS[i - 50].0, STOOLS[i - 50].1, Does::Stool), 58 | 59 => (BARMEN[i - 58].0, BARMEN[i - 58].1, Does::Barman), 60 | 61 => (DOORMEN[i - 60].0, DOORMEN[i - 60].1, Does::Door), _ => (DJ_AT, [0.0, -1.0], Does::Decks) }
}
/// Mixes two numbers into one that looks like chance and is always the same.
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^= h >> 13; h.wrapping_mul(0x27D4_EB2F) ^ h >> 16 }
/// How many dance, sit in the booths, sit at the bar.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Crowd { pub dance: usize, pub booth: usize, pub stool: usize }
/// Everybody who is there on this visit, those one sees first through the door in front.
pub fn list(visit: u32, c: Crowd) -> Vec<usize> {
    let mut v = vec![60, 61, 62, 58, 59]; let mut d: Vec<usize> = (0..26).filter(|&i| i != HIS_DANCE).collect(); d.sort_by_key(|&i| mix(visit, i as u32)); d.truncate(c.dance);
    let mut b: Vec<usize> = (26..50).filter(|&i| !HIS_BOOTH.contains(&(i - 26))).collect(); b.sort_by_key(|&i| (mix(visit, (i as u32 - 26) / 4 + 70) % 3, mix(visit, i as u32))); b.truncate(c.booth);
    let mut s: Vec<usize> = (50..58).filter(|&i| !HIS_STOOLS.contains(&(i - 50))).collect(); s.sort_by_key(|&i| mix(visit, i as u32)); s.truncate(c.stool);
    let (mut d, mut b, mut s) = (d.into_iter(), b.into_iter(), s.into_iter()); loop { let n = v.len(); v.extend(d.by_ref().take(3)); v.extend(b.by_ref().take(1)); v.extend(s.by_ref().take(1)); if v.len() == n { return v } }
}
/// Who is made while he only stands before the door: the bouncers, the DJ, the bar and the first of the crowd.
pub const GLIMPSE: usize = 6;
const WARM: [&str; 7] = ["stand_dance_techno_med", "stand_dance_techno_handsinair_low", "stand_dance_techno_sexy_med", "stand_dance_techno_handsinair_med", "stand_dance_hiphop_sexy_med", "stand_dance_rock_drink_med", "stand_cheer_drink"];
const WILD: [&str; 8] = ["stand_dance_techno_high", "stand_dance_techno_handsinair_high", "stand_dance_techno_max", "stand_dance_techno_handsinair_max", "stand_dance_hiphop_sexy_high", "stand_dance_techno_handsinair_med", "stand_dance_techno_high", "stand_dance_techno_med"];
pub const UP: [&str; 3] = ["stand_dance_techno_handsinair_max", "stand_cheer", "stand_dance_techno_max"];
pub fn act(i: usize, turn: u32, night: bool) -> &'static str {
    let k = i * 7 + turn as usize * 5; match who(i).2 { Does::Dance => if night && (i + turn as usize) % 4 != 0 { WILD[k % WILD.len()] } else { WARM[k % WARM.len()] }, Does::Booth => ["sit_sofa_middle_drink", "sit_sofa_middle", "sit_armchair_drink", "sit_chair_cellphone", "sit_sofa_middle_drink"][k % 5],
        Does::Stool => ["sit_barstool_atbar_drink", "sit_barstool_atbar_waiting", "sit_barstool_atbar_drink", "sit_barstool_atbar_cellphone"][k % 4], Does::Barman => "stand_clean_bar", Does::Door => ["stand_guard_unarmed", "stand_armscrossed"][k % 2], Does::Decks => "stand_dance_techno_low" }
}
/// Seconds one keeps to it.
pub fn stay(i: usize, turn: u32) -> f32 { let r = (i as u32 * 37 + turn * 53) % 31; match who(i).2 { Does::Dance => 22.0 + r as f32, Does::Booth | Does::Stool => 60.0 + 3.0 * r as f32, _ => 1.0e9 } }
// ---- the show
pub fn drop(beat: u32) -> bool { beat >= 64 && beat % 64 < 8 }
pub fn jets(beat: u32) -> bool { beat >= 32 && beat % 32 < 4 }
/// Which of the four floors and pictures shows: two of them take turns on the beat, every 32 beats another pair; in the big moments all four race on the half beats.
pub fn cue(half: u32) -> usize { const SETS: [[usize; 2]; 6] = [[0, 1], [2, 3], [0, 2], [1, 3], [2, 0], [3, 1]]; if drop(half / 2) { return half as usize % 4 } SETS[(half / 64) as usize % 6][(half / 4) as usize % 2] }
/// The picture keeps a name on the wall longer than the floor its pattern.
pub fn picture(half: u32) -> usize { const SETS: [[usize; 2]; 6] = [[0, 1], [2, 3], [0, 2], [1, 3], [2, 0], [3, 1]]; if drop(half / 2) { return half as usize % 4 } SETS[(half / 64) as usize % 6][(half / 16) as usize % 2] }
pub const RINGS: V = [8.91, 8.48, 8.09]; pub const SWING: f32 = 0.52;
/// How far a ring hangs from its place of rest: slow waves from the outer to the inner one, all of them down over the heads in the big moments.
pub fn ring(i: usize, beats: f32) -> f32 { let b = beats as u32; if drop(b) { return -0.46 + 0.07 * i as f32 } let w = beats / 24.0 * std::f32::consts::TAU - i as f32 * 1.35; (0.36 * w.sin() + 0.10 * (beats / 4.0 * std::f32::consts::TAU - i as f32 * 0.8).sin()).clamp(-SWING, SWING) }
const PINK: [f32; 3] = [255., 40., 150.]; const CYAN: [f32; 3] = [30., 215., 255.]; const VIOLET: [f32; 3] = [140., 60., 255.]; const GOLD: [f32; 3] = [255., 180., 80.]; const BLUE: [f32; 3] = [40., 95., 255.];
/// Lamps of the show besides those of the room: four that travel round the floor.
pub const MOVERS: usize = 4;
#[derive(Clone, Copy, Debug)] pub struct Light { pub at: V, pub rgb: [f32; 3], pub reach: f32, pub power: f32 }
pub fn light(i: usize, beat: u32, t: f32, kick: f32) -> Light {
    let five = [PINK, CYAN, VIOLET, GOLD, BLUE]; let c = |k: u32| five[((beat / 4 + k) % 5) as usize]; let big = drop(beat);
    if i >= LAMPS.len() { let k = i - LAMPS.len(); let a = t * 0.7 + k as f32 * std::f32::consts::FRAC_PI_2; return Light { at: [-61.75 + 2.05 * a.cos(), 102.22 + 2.15 * a.sin(), 6.55], rgb: c(k as u32 * 2), reach: 4.2, power: (if big { 0.7 } else { 0.35 }) + 0.95 * kick } }
    let (_, mut at, rgb, mut reach) = LAMPS[i]; let (rgb, power) = match i { 0..=4 | 15 => (rgb, 1.0),
        // the booths: a soft light over the table (hung high it stood as a white blot on the shining wall behind the sofas: seen live on 23 Dec 2026)
        5..=10 => { at[2] = 5.95; reach = 2.6; (rgb, 0.55 + if (beat as usize + i) % 2 == 0 { 0.25 * kick } else { 0.0 }) }
        11 | 12 => { at[2] = 7.9; reach = 5.2; (c(i as u32), 0.40 + 0.65 * kick) }
        // over the front of the stage, further from the side walls and higher
        _ => { at[0] = if i == 13 { -63.0 } else { -60.5 }; at[2] = 8.3; reach = 4.4; (c(i as u32 + beat % 2), 0.40 + 0.55 * kick) } };
    Light { at, rgb, reach, power }
}
#[derive(Clone, Debug, PartialEq)] pub struct Settings { pub on: bool, pub music: f32, pub lamps: f32, pub power: f32, pub day: Crowd, pub night: Crowd, pub listen: bool, pub speaker: u32, pub say: bool, /** the DJ: so much nearer to the desk, so much higher (m) */ pub dj: [f32; 2], /** seated people: higher, further forward (m): booths, stools */ pub booth: [f32; 2], pub stool: [f32; 2], /** -1: the show; 0 to 3: this floor and picture stay */ pub hold: i32, /** strength of the lamps by day */ pub power_day: f32, /** a test: only this lamp */ pub only: i32, /** a test: drop, next */ pub todo: String, /** rings: 0 still, 1 the whole way */ pub rings: f32 }
impl Default for Settings { fn default() -> Self { Settings { on: true, music: 1.0, lamps: 1.0, power: 34.0, day: Crowd { dance: 11, booth: 6, stool: 2 }, night: Crowd { dance: 19, booth: 12, stool: 4 }, listen: true, speaker: 0xAB09F043, say: false, dj: [0.0; 2], booth: [0.0; 2], stool: [0.0; 2], hold: -1, power_day: 34.0, only: -1, todo: String::new(), rings: 1.0 } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let w: Vec<&str> = l.split('#').next().unwrap_or("").split_whitespace().collect(); if w.len() < 2 { continue } let v: Vec<f32> = w[1..].iter().filter_map(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).collect(); let n = v.first().copied(); let two = |a: f32| [n.unwrap_or(0.0).clamp(-a, a), v.get(1).copied().unwrap_or(0.0).clamp(-a, a)];
        let crowd = |c: &mut Crowd| if v.len() == 3 { *c = Crowd { dance: (v[0].max(0.0) as usize).min(25), booth: (v[1].max(0.0) as usize).min(20), stool: (v[2].max(0.0) as usize).min(6) } };
        match (w[0], n) { ("enabled", Some(n)) => s.on = n != 0.0, ("music", Some(n)) => s.music = n.clamp(0.0, 1.0), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 6.0), ("power", Some(n)) => s.power = n.clamp(0.0, 20000.0), ("power_day", Some(n)) => s.power_day = n.clamp(0.0, 60000.0), ("only", Some(n)) => s.only = n as i32, ("guests_day", _) => crowd(&mut s.day), ("guests_night", _) => crowd(&mut s.night), ("listen", Some(n)) => s.listen = n != 0.0, ("say", Some(n)) => s.say = n != 0.0, ("dj", _) => s.dj = two(1.0), ("booth", _) => s.booth = two(0.6), ("stool", _) => s.stool = two(0.6), ("hold", Some(n)) => s.hold = n as i32, ("do", _) => s.todo = w[1..].join(" "), ("rings", Some(n)) => s.rings = n.clamp(0.0, 1.0), ("speaker", _) => if let Ok(h) = u32::from_str_radix(w[1].trim_start_matches("0x"), 16) { s.speaker = h }, _ => {} } } s } }

//! New Year's Eve without the game: when it is up, the ten seconds, what the lamps and the board show, and the score of the fireworks.
pub type V = [f32; 3];
include!("lists.in"); include!("fire.in");
const C: f32 = 0.9396926; const S: f32 = 0.3420201; pub const DECK: f32 = 4.45;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^ h >> 14 }
pub fn part(a: u32, b: u32) -> f32 { (mix(a, b) & 0xFFFF) as f32 / 65536.0 }
pub fn dark(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; let up = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0); if t >= 12.0 { up(18.3, 19.3) } else { 1.0 - up(5.2, 6.2) } }
/// It is up from the 24th of December to the 2nd of January.
pub fn season(month: u32, day: u32) -> bool { month == 12 && day >= 24 || month == 1 && day <= 2 }

// ---- the show: ten seconds, then midnight (t = TEN), the fireworks, and a last while
pub const TEN: f32 = 10.0; pub const FIRE: f32 = 43.5; pub const OVER: f32 = TEN + FIRE + 5.0;
/// Between midnight and the morning the chip is down and everything is lit.
pub fn past(h: u32) -> bool { h < 5 }
/// How far the chip has come down (m), and which of its colours it wears: 0 gold, 1 white, 2 sapphire, 3 dark.
pub fn chip(show: Option<f32>, night: bool, down: bool) -> (f32, usize) { match show { Some(t) if t < TEN => (FALL * (t / TEN).clamp(0.0, 1.0), if t as u32 % 2 == 0 { 2 } else { 1 }), Some(_) => (FALL, 0), None if down => (FALL, 0), None => (0.0, if night { 2 } else { 3 }) } }
/// How many of the ten lamps on the mast burn; they come on from the top.
pub fn lamps(show: Option<f32>, down: bool) -> usize { match show { Some(t) => (t as usize).min(10), None => if down { 10 } else { 0 } } }
pub fn year(show: Option<f32>, down: bool) -> bool { show.map_or(down, |t| t >= TEN) }
/// The big letters: 0 dark, 1 lit, 2 and 3 the two halves of the running lights.
pub fn letters(clock: f32, show: Option<f32>, night: bool) -> usize { match show { Some(t) if t < TEN => 2 + (t as usize) % 2, Some(t) if t < OVER - 3.0 => 2 + (t / 0.22) as usize % 2, _ if night => if (clock / 24.0).fract() < 0.17 { 2 + (clock / 0.30) as usize % 2 } else { 1 }, _ => 0 } }
/// What the board shows, four places from the left: the seconds that are left, midnight, or the time of the day.
pub fn board(h: u32, m: u32, show: Option<f32>) -> [Option<usize>; 4] { match show {
    Some(t) if t < TEN => { let n = (TEN - t).ceil().clamp(1.0, 10.0) as usize; [Some(0), Some(0), Some(n / 10), Some(n % 10)] }
    Some(t) if t < OVER => if t > TEN + 7.0 || ((t - TEN) / 0.8).fract() < 0.62 { [Some(1), Some(2), Some(0), Some(0)] } else { [None; 4] },
    _ => { let h = (h as usize + 11) % 12 + 1; let m = m as usize; [(h > 9).then_some(1), Some(h % 10), Some(m / 10), Some(m % 10)] } } }
/// The tower of coupes: (does it pour, 0 empty / 1 half / 2 full).
pub fn toast(show: Option<f32>, down: bool) -> (bool, usize) { match show { Some(t) => { let t = t - TEN; (t > 1.2 && t < 9.0, if t < 4.4 { 0 } else if t < 8.6 { 1 } else { 2 }) } None => (false, if down { 2 } else { 0 }) } }

// ---- the fireworks
/// One burst: when it opens after midnight, where, which of the four kinds, from which tube, how it is turned, and which of the two sets of that kind it uses.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Burst { pub at: f32, pub place: V, pub kind: usize, pub tube: usize, pub turn: f32, pub set: usize }
pub const RISE: f32 = 1.35; pub const LIFE: f32 = 3.75; pub const SETS: usize = 4; pub const ROCKETS: usize = 10;
/// The whole score, always the same one: three at the stroke of twelve and two behind them, then three or four in the sky at a time in all colours, a breath, and a finale that fills it.
pub fn score() -> Vec<Burst> {
    let mut free = [[-9.0f32; SETS]; 4]; let mut v: Vec<Burst> = vec![]; let mut add = |at: f32, x: f32, d: f32, z: f32, want: usize, v: &mut Vec<Burst>| { let n = v.len() as u32; let Some((k, s)) = (0..4).map(|k| (want + k) % 4).flat_map(|k| (0..SETS).map(move |s| (k, s))).find(|(k, s)| free[*k][*s] <= at - LIFE - RISE - 0.1) else { return }; free[k][s] = at; v.push(Burst { at, place: [x, d, z], kind: k, tube: n as usize % TUBES.len(), turn: std::f32::consts::TAU * part(n, 5), set: s }); };
    for (at, x, z, k) in [(0.0, -9.0, 53.0, 0), (0.0, -33.0, 45.0, 1), (0.0, 15.0, 45.0, 1), (0.5, -22.0, 57.0, 2), (0.5, 4.0, 57.0, 3)] { add(at, x, 134.0, z, k, &mut v); }
    let mut t = 2.4; let mut i = 0u32; while t < 30.0 { let side = if i % 2 == 0 { -1.0 } else { 1.0 }; add(t, -9.0 + side * (5.0 + 24.0 * part(i, 1)), 130.0 + 18.0 * part(i, 2), 40.0 + 16.0 * part(i, 3), (i as usize * 3 + 2) % 4, &mut v); t += if i % 6 == 5 { 0.25 } else { 0.60 + 0.55 * part(i, 4) }; i += 1; }
    for j in 0..14 { add(35.0 + 0.40 * j as f32, [-9.0, -34.0, 16.0, -21.0, 3.0, -40.0, 22.0, -9.0, -28.0, 10.0, -16.0, -2.0, -36.0, 18.0][j], 131.0 + 10.0 * part(j as u32, 7), [57.0, 45.0, 46.0, 54.0, 53.0, 41.0, 42.0, 48.0, 56.0, 55.0, 44.0, 45.0, 52.0, 51.0][j], [0, 1, 1, 2, 3, 3, 2, 0, 1, 2, 3, 0, 2, 1][j], &mut v); }
    v.sort_by(|a, b| a.at.total_cmp(&b.at)); v
}
/// Which of the steps of a burst is seen `age` seconds after it opened.
pub fn step(age: f32) -> Option<usize> { if !(0.0..LIFE).contains(&age) { return None } Some(STEPS_OF.iter().rposition(|s| age >= *s).unwrap_or(0)) }
/// Where the rocket is `t` seconds after it left its tube (it slows down as it climbs).
pub fn rocket(b: &Burst, t: f32) -> V { let k = (t / RISE).clamp(0.0, 1.0); let a = TUBES[b.tube]; let e = 1.0 - (1.0 - k) * (1.0 - k); [a[0] + (b.place[0] - a[0]) * k, a[1] + (b.place[1] - a[1]) * k, a[2] + (b.place[2] - 1.0 - a[2]) * e] }
pub fn glow(kind: usize, age: f32) -> ([f32; 3], f32) { let c = [[255.0, 190.0, 96.0], [120.0, 160.0, 255.0], [255.0, 110.0, 200.0], [190.0, 255.0, 244.0]][kind]; (c, if age < 0.0 { 0.0 } else { (age / 0.06).min(1.0) * (-age * 1.7).exp() }) }

// ---- paper from the cannons: each scrap by itself, in screen parts (as wide as high), its half length, its turn, its colour and how much of it one sees
pub fn scrap(i: u32, t: f32) -> (f32, f32, f32, f32, usize, f32) { let h = |k: u32| part(i + 1, k); let far = h(1); let fall = 0.075 + 0.13 * far; let y = -0.08 - 0.55 * h(2) + t * fall; let x = h(3) + 0.03 * (t * (0.7 + h(4)) + 6.3 * h(5)).sin(); (x, y, 0.0035 + 0.0065 * far * far, t * (2.0 + 5.0 * h(6)) + 6.3 * h(7), (h(8) * 5.0) as usize, ((t * (3.0 + 4.0 * h(9)) + 6.3 * h(5)).sin().abs() * 0.75 + 0.25)) }
pub const PAPERS: [u32; 5] = [0xE8BC4E00, 0xF7F3E800, 0x3C78FF00, 0xF0409C00, 0x39E0D000];

// ---- those who celebrate: at the tables and before the mast
/// dressed for the night, those of the club
pub const CROWD: [u64; 16] = [0x42F8BE656D5B90EA, 0x6BF4635CB7E301F1, 0xFBC6586561543E14, 0xF404154F7CFDECAE, 0x46F6AEB31BF1C3B7, 0x462CA4008CE9CB29, 0x2EDCE3B2640C2E2D, 0x8050969BEB47098F, 0xA5899E852304550D, 0x2F494440329FBCE4, 0x8722B2CE665EBC7D, 0x2EBA96A1A9CA9C32, 0xD7BEF0BF9AEDC957, 0xB197486AB760EB5D, 0x307FDBB5E2D7B09B, 0x5811C7659F82FBAB];
/// place, what he or she looks at
pub const GUESTS: [(V, [f32; 2]); 12] = [([1.15, 82.45, DECK], [1.15, 83.35]), ([2.03, 83.55, DECK], [1.15, 83.35]), ([-1.05, 81.05, DECK], [-1.05, 81.95]), ([-1.90, 82.25, DECK], [-1.05, 81.95]), ([-8.10, 88.12, DECK], [-8.1, 87.2]), ([-9.00, 87.0, DECK], [-8.1, 87.2]),
    ([4.30, 84.00, DECK], [4.3, 84.9]), ([5.18, 85.15, DECK], [4.3, 84.9]), ([-3.30, 81.30, DECK], [-2.54, 86.05]), ([-4.35, 81.75, DECK], [-2.54, 86.05]), ([-13.0, 76.05, DECK], [-13.0, 77.0]), ([-12.1, 77.3, DECK], [-13.0, 77.0])];
/// What guest `i` does: 0 before, 1 while it is counted down, 2 after midnight.
pub fn act(i: usize, when: usize, turn: u32) -> &'static str { let n = i + turn as usize; match when { 1 => ["stand_cheer_drink", "stand_cheer", "stand_cellphone_camera_overhead", "stand_cheer_drink"][n % 4], 2 => ["stand_cheer", "stand_dance_techno_handsinair_high", "stand_dance_latin_drink_med", "stand_cheer_drink", "stand_dance_latin_sexy_high", "stand_dance_techno_high"][n % 6], _ => ["stand_drink", "stand_dance_latin_drink_low", "stand_generic", "stand_dance_techno_low", "stand_drink", "stand_dance_rock_drink_low", "stand_cellphone_camera_selfie"][n % 7] } }

/// A warm lamp over every table and before the mast, so that one sees the faces.
pub fn warm(i: usize) -> V { if i < TABLES.len() { [TABLES[i][0], TABLES[i][1], 7.1] } else { [-3.0, 81.6, 7.6] } }

// ---- what he can do
pub fn at_drop(p: V) -> bool { (p[2] - DECK).abs() < 0.8 && gap(p, MAST.1) < 4.6 }
pub fn at_letters(p: V) -> bool { (p[2] - DECK).abs() < 0.8 && gap(p, POSE) < 1.7 }
#[derive(Clone, PartialEq, Debug)] pub struct Settings { pub on: Option<bool>, pub lamps: f32, pub power: f32, pub flash: f32, pub sound: f32, pub guests: usize, pub fov: f32, pub hat: [f32; 6], pub say: bool, pub todo: String }
impl Default for Settings { fn default() -> Self { Settings { on: None, lamps: 1.0, power: 240.0, flash: 9000.0, sound: 1.0, guests: GUESTS.len(), fov: 40.0, hat: [0.0; 6], say: false, todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings { let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(' ') else { continue }; let v = v.trim(); let n = v.split_whitespace().next().and_then(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite());
    match (k, n) { ("on", _) => s.on = match v { "yes" | "1" | "on" => Some(true), "no" | "0" | "off" => Some(false), _ => None }, ("say", _) => s.say = matches!(v, "1" | "yes" | "on"), ("do", _) => s.todo = v.into(), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 4.0), ("power", Some(n)) => s.power = n.clamp(0.0, 4000.0), ("flash", Some(n)) => s.flash = n.clamp(0.0, 1e6), ("sound", Some(n)) => s.sound = n.clamp(0.0, 1.0), ("guests", Some(n)) => s.guests = (n.max(0.0) as usize).min(GUESTS.len()), ("fov", Some(n)) => s.fov = n.clamp(15.0, 90.0),
        ("hat", _) => for (i, x) in v.split_whitespace().take(6).enumerate() { if let Ok(x) = x.parse::<f32>() { let most = if i < 3 { 1.0 } else { 360.0 }; s.hat[i] = x.clamp(-most, most); } }, _ => {} } } s } }

#[cfg(test)] mod tests { use super::*;
    #[test] fn the_season() { assert!(season(12, 24) && season(12, 31) && season(1, 2)); assert!(!season(12, 23) && !season(1, 3) && !season(7, 28)); }
    #[test] fn the_ten_seconds() {
        assert_eq!(board(23, 55, Some(0.0)), [Some(0), Some(0), Some(1), Some(0)]); assert_eq!(board(23, 57, Some(5.0)), [Some(0), Some(0), Some(0), Some(5)]); assert_eq!(board(23, 59, Some(9.99)), [Some(0), Some(0), Some(0), Some(1)]); assert_eq!(board(0, 0, Some(TEN)), [Some(1), Some(2), Some(0), Some(0)]);
        assert_eq!(board(23, 7, None), [Some(1), Some(1), Some(0), Some(7)]); assert_eq!(board(0, 30, None), [Some(1), Some(2), Some(3), Some(0)]); assert_eq!(board(15, 41, None), [None, Some(3), Some(4), Some(1)]);
        assert_eq!(chip(Some(5.0), true, false), (FALL / 2.0, 1)); assert_eq!(chip(Some(TEN), true, false), (FALL, 0)); assert_eq!(chip(None, false, false), (0.0, 3)); assert_eq!(chip(None, true, true), (FALL, 0)); assert_eq!((lamps(Some(0.4), false), lamps(Some(5.0), false), lamps(Some(30.0), false), lamps(None, true)), (0, 5, 10, 10));
        assert!(!year(Some(9.9), false) && year(Some(10.0), false) && year(None, true)); assert_eq!((toast(Some(9.0), false), toast(Some(12.0), false), toast(Some(15.0), false), toast(Some(30.0), false), toast(None, false)), ((false, 0), (true, 0), (true, 1), (false, 2), (false, 0))); for k in 0..600 { assert!(letters(k as f32 * 0.1, Some(k as f32 * 0.1), true) < 4); } }
    #[test] fn the_fireworks() {
        let s = score(); assert!(s.len() >= 44 && s.len() <= 64, "{}", s.len()); // the plugin keeps a bit for each: 64 at most
        let most = (0..450).map(|k| s.iter().filter(|b| (0.0..LIFE).contains(&(k as f32 * 0.1 - b.at))).count()).max().unwrap(); assert!((8..=4 * SETS).contains(&most), "{most}");
         assert_eq!(s.iter().filter(|b| b.at == 0.0).count(), 3); assert!(s.iter().filter(|b| b.at >= 34.9).count() == 14, "{:?}", s.iter().filter(|b| b.at >= 34.9).count()); assert!(s.last().unwrap().at + LIFE < FIRE + 3.0);
        for (i, a) in s.iter().enumerate() { assert!(a.place[2] > 39.0 && a.place[2] < 60.0 && a.place[1] > 128.0); for b in &s[..i] { if a.kind == b.kind && a.set == b.set { assert!(a.at - b.at > LIFE + RISE, "{a:?} {b:?}"); } } let e = rocket(a, RISE); assert!((e[2] - a.place[2] + 1.0).abs() < 0.01 && gap(e, a.place) < 0.01); assert_eq!(rocket(a, 0.0), TUBES[a.tube]); }
        let mut gaps: Vec<f32> = s.windows(2).map(|w| w[1].at - w[0].at).collect(); gaps.sort_by(f32::total_cmp); assert!(*gaps.last().unwrap() < 7.0, "{gaps:?}"); assert_eq!((step(-0.1), step(0.0), step(LIFE), step(LIFE - 0.01)), (None, Some(0), None, Some(STEPS_OF.len() - 1))); for w in STEPS_OF.windows(2) { assert!(w[1] > w[0]); } }
    #[test] fn the_guests() { for (i, (p, l)) in GUESTS.iter().enumerate() { for (q, _) in &GUESTS[..i] { assert!(gap(*p, *q) > 0.95, "{p:?} {q:?}"); } assert!(gap(*p, [l[0], l[1], 0.0]) > 0.7); assert!(gap(*p, MAST.1) > 2.4 && gap(*p, TOAST.1) > 1.4, "{p:?}"); }
        let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; for i in 0..12 { for w in 0..3 { for n in 0..7 { let a = act(i, w, n); assert!(t.lines().any(|l| l.trim() == a), "{a}"); } } } }
    #[test] fn paper_and_settings() { for i in 0..300 { for k in 0..80 { let (x, _, s, _, c, a) = scrap(i, k as f32 * 0.2); assert!((-0.04..1.04).contains(&x) && s < 0.011 && c < 5 && (0.2..=1.01).contains(&a)); } } let s = Settings::read("on auto\nflash 500\nhat 0.1 0.2 0 0 1.57 0\nguests 99\ndo show"); assert_eq!((s.on, s.flash, s.hat[4], s.guests, s.todo.as_str()), (None, 500.0, 1.57, 12, "show")); assert!(at_drop([-2.5, 82.0, DECK]) && !at_drop([-2.5, 80.0, DECK]) && at_letters(POSE)); let l = local(world([-9.0, 118.0, 4.3])); assert!((l[0] + 9.0).abs() < 0.01 && (l[1] - 118.0).abs() < 0.01); }
}

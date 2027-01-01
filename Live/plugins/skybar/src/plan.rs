//! The Sky Bar on the roof of the west wing (SKY-107) and the helipad on the roof of the casino (HELI-108): where everybody stands, what the lamps do, when the helicopter is there. No game in here.
//! Site metres everywhere: x along the hall, d toward the lagoon, z above the sea.
pub type V = [f32; 3];
const C: f32 = 0.9396926; const S: f32 = 0.3420201;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The game's heading, in radians, of somebody who looks along (dx, dd).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
include!("places.in");
pub const FLOOR: f32 = 31.26;
/// Out of the lift.
pub const DOOR: [f32; 2] = [-64.80, 88.90];
pub fn inside(p: V) -> bool { (-66.9..=-55.2).contains(&p[0]) && (84.8..=114.2).contains(&p[1]) && (30.6..=36.0).contains(&p[2]) }
/// How far he is from the bar: only somebody up here sees it.
pub fn off(p: V) -> f32 { if inside(p) { 0.0 } else if p[2] > 29.5 { (p[0] + 61.05).hypot(p[1] - 99.5) } else { 999.0 } }
// ---- who is there
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Dance, Pit, Stool, Bed, Edge, Rail, Drink, Barman, Decks }
impl Does { pub fn sits(self) -> bool { matches!(self, Does::Pit | Does::Stool | Does::Bed | Does::Edge) } }
const N_D: usize = DANCERS.len(); const N_P: usize = N_D + PIT.len(); const N_S: usize = N_P + STOOLS.len(); const N_B: usize = N_S + BEDS.len(); const N_E: usize = N_B + EDGE.len(); const N_R: usize = N_E + RAIL.len(); const N_G: usize = N_R + GROUPS.len(); const N_M: usize = N_G + BARMEN.len();
pub const PEOPLE: usize = N_M + 1; pub const DJ: usize = PEOPLE - 1;
/// Places that stay his: the middle of the floor, two stools, two seats at the fire, the glass at the end of the roof.
pub const HIS: [usize; 6] = [7, N_P + 3, N_P + 4, N_D + 4, N_D + 5, N_E + 1];
/// The desk's middle, and where the DJ stands: so far behind it that his hands lie on the mixer (seen live in the club: 0.76 m).
pub const DESK: V = [-60.89, 91.77, FLOOR]; pub const DJ_AT: V = [-60.89, 91.00, FLOOR];
pub fn who(i: usize) -> (V, [f32; 2], Does) {
    let g = |l: &[(V, [f32; 2])], k: usize, d: Does| (l[k].0, l[k].1, d);
    if i < N_D { g(&DANCERS, i, Does::Dance) } else if i < N_P { g(&PIT, i - N_D, Does::Pit) } else if i < N_S { g(&STOOLS, i - N_P, Does::Stool) } else if i < N_B { g(&BEDS, i - N_S, Does::Bed) } else if i < N_E { g(&EDGE, i - N_B, Does::Edge) } else if i < N_R { g(&RAIL, i - N_E, Does::Rail) } else if i < N_G { g(&GROUPS, i - N_R, Does::Drink) } else if i < N_M { g(&BARMEN, i - N_G, Does::Barman) } else { (DJ_AT, [0.0, 1.0], Does::Decks) }
}
/// Mixes two numbers into one that looks like chance and is always the same.
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^= h >> 13; h.wrapping_mul(0x27D4_EB2F) ^ h >> 16 }
/// How many of each sort: on the floor, at the fire, at the bar, on the beds, at the pool's edge, at the glass, standing with a drink.
pub type Crowd = [usize; 7];
/// Everybody who is there on this visit; first the staff, then those one sees first out of the lift.
pub fn list(visit: u32, c: Crowd) -> Vec<usize> {
    let mut v = vec![DJ, N_G, N_G + 1]; let mut sorts: Vec<Vec<usize>> = vec![]; let ends = [0, N_D, N_P, N_S, N_B, N_E, N_R, N_G];
    for k in 0..7 { let mut l: Vec<usize> = (ends[k]..ends[k + 1]).filter(|i| !HIS.contains(i)).collect(); l.sort_by_key(|&i| mix(visit, i as u32)); if k == 6 { // two who talk to each other are both there or neither
            let mut p: Vec<usize> = (0..GROUPS.len() / 2).collect(); p.sort_by_key(|&q| mix(visit, 500 + q as u32)); l = p.iter().flat_map(|q| [N_R + 2 * q, N_R + 2 * q + 1]).collect(); } l.truncate(c[k]); sorts.push(l); }
    let mut i = 0; loop { let n = v.len(); for (k, l) in sorts.iter().enumerate() { let m = if k == 0 { 3 } else { 1 }; v.extend(l.iter().skip(i * m).take(m)); } if v.len() == n { return v } i += 1; }
}
const WARM: [&str; 7] = ["stand_dance_techno_med", "stand_dance_latin_drink_med", "stand_dance_techno_sexy_med", "stand_dance_techno_handsinair_med", "stand_dance_hiphop_sexy_med", "stand_dance_rock_drink_med", "stand_dance_latin_med"];
const WILD: [&str; 8] = ["stand_dance_techno_high", "stand_dance_techno_handsinair_high", "stand_dance_techno_med", "stand_dance_techno_handsinair_max", "stand_dance_hiphop_sexy_high", "stand_dance_techno_handsinair_med", "stand_dance_latin_drink_med", "stand_dance_techno_sexy_med"];
pub const UP: [&str; 3] = ["stand_dance_techno_handsinair_max", "stand_cheer", "stand_dance_techno_max"];
pub fn act(i: usize, turn: u32, night: bool) -> &'static str {
    let k = i * 7 + turn as usize * 5; match who(i).2 { Does::Dance => if night && (i + turn as usize) % 3 != 0 { WILD[k % WILD.len()] } else { WARM[k % WARM.len()] }, Does::Pit => ["sit_sofa_middle_drink", "sit_sofa_middle", "sit_sofa_middle_drink", "sit_chair_cellphone"][k % 4], Does::Bed => ["sit_bench", "sit_chair_cellphone", "sit_chair"][k % 3],
        Does::Stool => ["sit_barstool_atbar_drink", "sit_barstool_atbar_waiting", "sit_barstool_atbar_drink", "sit_barstool_atbar_cellphone"][k % 4], Does::Edge => ["sit_bench", "sit_chair", "sit_chair_cellphone"][k % 3], Does::Rail => ["lean_railing_front_drink", "lean_railing_front", "lean_railing_front_cellphone_camera"][k % 3],
        Does::Drink => ["stand_drink", "stand_cheer_drink", "stand_drink", "stand_generic"][k % 4], Does::Barman => ["stand_clean_bar", "stand_counter_shopkeeper"][k % 2], Does::Decks => "stand_dance_techno_low" }
}
/// Seconds one keeps to it.
pub fn stay(i: usize, turn: u32) -> f32 { let r = (i as u32 * 37 + turn * 53) % 31; match who(i).2 { Does::Dance => 22.0 + r as f32, Does::Barman => 50.0 + r as f32, Does::Decks => 1.0e9, _ => 60.0 + 3.0 * r as f32 } }
// ---- the show
pub fn drop(beat: u32) -> bool { beat >= 64 && beat % 64 < 8 }
pub fn jets(beat: u32) -> bool { beat >= 32 && beat % 32 < 4 }
const PINK: [f32; 3] = [255., 40., 150.]; const CYAN: [f32; 3] = [30., 215., 255.]; const VIOLET: [f32; 3] = [140., 60., 255.]; const GOLD: [f32; 3] = [255., 180., 80.]; const BLUE: [f32; 3] = [40., 95., 255.];
/// The lamps of the pad on the other roof (HELI-108), and four floodlights for the machine: place, colour, reach, part of the power.
/// Two lamps for whoever plays: a warm one on his face, a pink one that beats with the music.
pub const DESK_LAMPS: [(V, [f32; 3], f32, f32); 2] = [([-61.900, 92.350, 33.560], [255., 208., 172.], 3.6, 0.24), ([-59.850, 92.350, 33.460], [255., 66., 186.], 3.4, 0.22)];
/// The last one hangs over the way out of the lift: whoever came up stood there as a black shape (29 December 2026).
pub const PAD_LAMPS: [(V, [f32; 3], f32, f32); 18] = [([78.280, 5.500, 21.280], [142., 214., 255.], 3.4, 0.45), ([75.708, 11.708, 21.280], [142., 214., 255.], 3.4, 0.45), ([69.500, 14.280, 21.280], [142., 214., 255.], 3.4, 0.45), ([63.292, 11.708, 21.280], [142., 214., 255.], 3.4, 0.45), ([60.720, 5.500, 21.280], [142., 214., 255.], 3.4, 0.45), ([63.292, -0.708, 21.280], [142., 214., 255.], 3.4, 0.45), ([69.500, -3.280, 21.280], [142., 214., 255.], 3.4, 0.45), ([75.708, -0.708, 21.280], [142., 214., 255.], 3.4, 0.45), ([63.940, 25.050, 22.878], [255., 209., 152.], 3.6, 0.55), ([66.560, 25.050, 22.878], [255., 209., 152.], 3.6, 0.55), ([72.750, 24.370, 22.320], [255., 194., 116.], 3.4, 0.45), ([69.500, 20.650, 21.800], [255., 212., 148.], 4.4, 0.50), ([81.100, 21.250, 24.790], [255., 115., 64.], 3.0, 0.50), ([62.600, -1.400, 25.900], [255., 236., 205.], 15.0, 3.60), ([76.400, -1.400, 25.900], [255., 236., 205.], 15.0, 3.60), ([62.600, 12.400, 25.900], [255., 236., 205.], 15.0, 3.60), ([76.400, 12.400, 25.900], [255., 236., 205.], 15.0, 3.60), ([65.250, 21.600, 23.900], [255., 214., 165.], 6.0, 1.10)];
/// Lamps of the show besides those of the place: four that travel over the jewelled floor.
pub const MOVERS: usize = 4;
#[derive(Clone, Copy, Debug)] pub struct Light { pub at: V, pub rgb: [f32; 3], pub reach: f32, pub power: f32 }
pub fn light(i: usize, beat: u32, t: f32, kick: f32) -> Light {
    let five = [PINK, CYAN, VIOLET, GOLD, BLUE]; let c = |k: u32| five[((beat / 4 + k) % 5) as usize]; let big = drop(beat);
    if i >= LAMPS.len() { let k = i - LAMPS.len(); let a = t * 0.7 + k as f32 * std::f32::consts::FRAC_PI_2; return Light { at: [-60.62 + 1.35 * a.cos(), 96.33 + 2.35 * a.sin(), 34.1], rgb: c(k as u32 * 2), reach: 4.4, power: (if big { 0.8 } else { 0.4 }) + 0.95 * kick } }
    let (at, rgb, reach) = LAMPS[i]; let (rgb, power) = match i { 3 => (rgb, 0.7 + 0.5 * kick), 4 | 5 => (c(i as u32 + beat % 2), 0.45 + 0.75 * kick), 9 => (rgb, 0.8 + 0.12 * (t * 7.3).sin() + 0.08 * (t * 17.1).sin()), _ => (rgb, 1.0) }; Light { at, rgb, reach, power }
}
// ---- the wind, the pad and what stands on it
pub const PAD: V = [69.50, 5.50, 21.00]; pub const SOCK: V = [81.10, 21.25, 23.93];
/// Where the windsock points, in degrees of the site (0: toward the lagoon): the wind turns slowly and is never quite still.
pub fn wind(t: f32) -> f32 { 34.0 * (t * 0.021).sin() + 13.0 * (t * 0.13 + 1.0).sin() + 4.0 * (t * 0.91).sin() + 1.6 * (t * 2.7).sin() }
/// The helicopter: there when he comes near, forgotten when it has gone.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Bird { None, Parked, Gone }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Order { Nothing, Make, Forget, Delete }
/// `him`: metres on the map from the pad to him; `bird`: from the pad to the machine, when it exists; `aboard`: he sits in it.
pub fn bird(now: Bird, him: f32, bird: Option<f32>, aboard: bool) -> (Bird, Order) {
    match (now, bird) { (Bird::None, _) => if him < 150.0 { (Bird::Parked, Order::Make) } else { (Bird::None, Order::Nothing) }, (Bird::Parked, None) => (Bird::None, Order::Nothing), (Bird::Parked, Some(_)) if him > 190.0 && !aboard => (Bird::None, Order::Delete), (Bird::Parked, Some(b)) if b > 14.0 => (Bird::Gone, Order::Nothing), (Bird::Parked, _) => (Bird::Parked, Order::Nothing),
        // he took it: it is his now. A new one stands there when he is back without it, or when the old one is far away
        (Bird::Gone, None) => if him > 60.0 { (Bird::None, Order::Nothing) } else { (Bird::Gone, Order::Nothing) }, (Bird::Gone, Some(b)) => if !aboard && b < 12.0 { (Bird::Parked, Order::Nothing) } else if !aboard && b > 220.0 && him > 60.0 { (Bird::None, Order::Forget) } else { (Bird::Gone, Order::Nothing) } }
}
#[derive(Clone, Debug, PartialEq)] pub struct Settings { pub on: bool, pub music: f32, pub lamps: f32, pub power: f32, pub power_day: f32, pub day: Crowd, pub night: Crowd, pub listen: bool, pub speaker: u32, pub say: bool, /** the DJ: so much nearer to the desk, so much higher (m) */ pub dj: [f32; 2], /** seated people: higher, further forward (m): fire, stools, beds, the pool's edge */ pub pit: [f32; 2], pub stool: [f32; 2], pub bed: [f32; 2], pub edge: [f32; 2], pub rail: [f32; 2], pub flame: f32, pub copter: bool, pub todo: String }
impl Default for Settings { fn default() -> Self { Settings { on: true, music: 1.0, lamps: 1.0, power: 280.0, power_day: 0.0, day: [5, 4, 3, 5, 4, 1, 4], night: [12, 6, 4, 6, 4, 2, 6], listen: true, speaker: 0xAB09F043, say: false, dj: [0.0; 2], pit: [0.0; 2], stool: [0.0; 2], bed: [0.0, 0.42], edge: [0.0; 2], rail: [0.0; 2], flame: 0.9, copter: true, todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let w: Vec<&str> = l.split('#').next().unwrap_or("").split_whitespace().collect(); if w.len() < 2 { continue } let v: Vec<f32> = w[1..].iter().filter_map(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).collect(); let n = v.first().copied(); let two = |a: f32| [n.unwrap_or(0.0).clamp(-a, a), v.get(1).copied().unwrap_or(0.0).clamp(-a, a)];
        let crowd = |c: &mut Crowd| if v.len() == 7 { for k in 0..7 { c[k] = (v[k].max(0.0) as usize).min([14, 8, 5, 10, 12, 2, 6][k]); } };
        match (w[0], n) { ("on", _) => s.on = !matches!(w[1], "0" | "no" | "off"), ("say", _) => s.say = matches!(w[1], "1" | "yes" | "on"), ("copter", _) => s.copter = !matches!(w[1], "0" | "no" | "off"), ("music", Some(n)) => s.music = n.clamp(0.0, 1.0), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 6.0), ("power", Some(n)) => s.power = n.clamp(0.0, 20000.0), ("power_day", Some(n)) => s.power_day = n.clamp(0.0, 60000.0), ("flame", Some(n)) => s.flame = n.clamp(0.0, 2.0),
            ("guests_day", _) => crowd(&mut s.day), ("guests_night", _) => crowd(&mut s.night), ("listen", Some(n)) => s.listen = n != 0.0, ("dj", _) => s.dj = two(1.0), ("pit", _) => s.pit = two(0.6), ("stool", _) => s.stool = two(0.6), ("bed", _) => s.bed = two(0.8), ("edge", _) => s.edge = two(0.6), ("rail", _) => s.rail = two(0.6), ("do", _) => s.todo = w[1..].join(" "), ("speaker", _) => if let Ok(h) = u32::from_str_radix(w[1].trim_start_matches("0x"), 16) { s.speaker = h }, _ => {} } } s } }

//! THE BOARD, the sportsbook inside the hotel wing at the pool deck: where everybody stands and what he does there. No game in here.
//! Site metres everywhere: x along the hall, d toward the pool, z above the sea. The room has its own directions: s along the wall of the deck, t into the house.
pub type V = [f32; 3];
const C: f32 = 0.9396926; const S: f32 = 0.3420201; const O: [f32; 2] = [-44.42, 57.41]; const A: [f32; 2] = [-0.4274, 0.9041];
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The game's heading, in radians, of somebody who looks along (dx, dd).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn st(p: V) -> [f32; 2] { let (x, d) = (p[0] - O[0], p[1] - O[1]); [x * A[0] + d * A[1], -x * A[1] + d * A[0]] }
pub fn at(s: f32, t: f32, z: f32) -> V { [O[0] + s * A[0] - t * A[1], O[1] + s * A[1] + t * A[0], z] }
include!("people.in"); include!("lamps.in"); include!("keys.in"); include!("reel.in");
/// The moving picture of the big wall (tv138.py): 28 frames for each sport, twelve a second; the point falls in the fourteenth.
pub const FRAMES: usize = 28; pub const AT_THE_GOAL: f32 = 13.0 / 12.0;
pub fn frame(t: f32) -> usize { (t.max(0.0) * 12.0) as usize % FRAMES }
pub const FLOOR: f32 = 4.47; pub const DOOR: [f32; 2] = [-46.715, 62.265];
pub fn inside(p: V) -> bool { let [s, t] = st(p); (0.75..=13.0).contains(&t) && (-0.5..=12.5).contains(&s) && (s > 4.0 || t < 7.4) && (4.2..=9.9).contains(&p[2]) }
/// How far he is from the door, on foot at the height of the deck; far away on every other floor of the hotel.
pub fn off(p: V) -> f32 { if inside(p) { 0.0 } else if (3.6..=9.5).contains(&p[2]) { (p[0] - DOOR[0]).hypot(p[1] - DOOR[1]) } else { 999.0 } }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Recliner, Stool, Clerk, Barman, Door, Guest, Machine, Window }
pub const PEOPLE: usize = 12 + 6 + 3 + 2 + 1 + 10 + 3 + 3;
/// Kept free for him: a recliner in the middle of the front row, a stool, two windows, a machine.
pub const HIS: [usize; 5] = [8, 12 + 2, 37 + 1, 37 + 2, 34 + 1];
pub fn who(i: usize) -> (V, [f32; 2], Does) { match i { 0..=11 => (RECLINERS[i].0, RECLINERS[i].1, Does::Recliner), 12..=17 => (STOOLS[i - 12].0, STOOLS[i - 12].1, Does::Stool), 18..=20 => (CLERKS[i - 18].0, CLERKS[i - 18].1, Does::Clerk), 21 | 22 => (BARMEN[i - 21].0, BARMEN[i - 21].1, Does::Barman), 23 => (DOORMAN[0].0, DOORMAN[0].1, Does::Door), 24..=33 => (GUESTS[i - 24].0, GUESTS[i - 24].1, Does::Guest), 34..=36 => (MACHINES[i - 34].0, MACHINES[i - 34].1, Does::Machine), _ => (WINDOWS[(i - 37) % 3].0, WINDOWS[(i - 37) % 3].1, Does::Window) } }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^= h >> 13; h.wrapping_mul(0x27D4_EB2F) ^ h >> 16 }
/// How many lie in the recliners, sit at the bar, stand about, are at machines and windows.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Crowd { pub recliner: usize, pub stool: usize, pub guest: usize, pub other: usize }
pub fn list(visit: u32, c: Crowd) -> Vec<usize> {
    let some = |from: usize, to: usize, n: usize| { let mut v: Vec<usize> = (from..to).filter(|i| !HIS.contains(i)).collect(); v.sort_by_key(|&i| mix(visit, i as u32)); v.truncate(n); v };
    let mut v = vec![23, 19, 18, 20, 21, 22]; let mut parts = [some(0, 12, c.recliner), some(24, 34, c.guest), some(12, 18, c.stool), some(34, 40, c.other)]; loop { let n = v.len(); for p in &mut parts { if !p.is_empty() { v.push(p.remove(0)); } } if v.len() == n { return v } }
}
/// Who is made while he only stands before the door.
pub const GLIMPSE: usize = 6;
pub fn act(i: usize, turn: u32) -> &'static str { let k = i * 7 + turn as usize * 5; match who(i).2 {
    Does::Recliner => ["sit_sofa_middle_watchtv", "sit_sofa_middle_drink", "sit_sofa_middle_watchtv", "sit_sofa_middle", "sit_sofa_middle_drink"][k % 5], Does::Stool => ["sit_barstool_atbar_drink", "sit_barstool_atbar_waiting", "sit_barstool_atbar_cellphone"][k % 3],
    Does::Clerk => ["stand_counter_shopkeeper", "stand_wait"][(turn % 2) as usize], Does::Barman => ["stand_clean_bar", "stand_clean_counter"][(turn % 2) as usize], Does::Door => ["stand_guard_unarmed", "stand_armscrossed"][k % 2],
    Does::Guest => ["stand_drink", "stand_armscrossed", "stand_drink_cellphone", "stand_wait", "stand_drink"][k % 5], Does::Machine => ["prop_atm_withdrawal", "stand_cellphone"][(turn % 2) as usize], Does::Window => ["stand_wait", "stand_armscrossed"][k % 2] } }
pub fn stay(i: usize, turn: u32) -> f32 { let r = ((i as u32 * 37 + turn * 53) % 31) as f32; match who(i).2 { Does::Guest => 30.0 + r, Does::Recliner | Does::Stool => 70.0 + 3.0 * r, Does::Machine | Does::Window => 45.0 + r, _ => 1.0e9 } }
/// Where he can bet: the two free windows and the free machine. (number of the clerk who serves him, or none at the machine)
pub const DESKS: usize = 3;
pub fn desk(k: usize) -> (V, [f32; 2], Option<usize>) { match k { 0 => (WINDOWS[1].0, WINDOWS[1].1, Some(1)), 1 => (WINDOWS[2].0, WINDOWS[2].1, Some(2)), _ => (MACHINES[1].0, MACHINES[1].1, None) } }
pub fn near_desk(p: V) -> Option<usize> { (0..DESKS).map(|k| { let q = desk(k).0; (k, (p[0] - q[0]).hypot(p[1] - q[1])) }).filter(|q| q.1 < 0.85 && (p[2] - FLOOR).abs() < 1.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0) }
/// A point of the odds board, in the picture's own dots (820 across, 400 down), a finger's breadth before it.
pub fn on_odds(x: f32, y: f32) -> V { let (u, o) = ((x / 820.0 - 0.5) * 3.74, ODDS.1); [o[0] + 0.4274 * u + 0.9041 * 0.04, o[1] - 0.9041 * u + 0.4274 * 0.04, o[2] + 0.912 - y / 400.0 * 1.824] }
/// Left, right, top, bottom of the price he is choosing (bets in the order of PICKS), and of the row of its game.
pub fn cell(game: usize, pick: usize) -> ([f32; 4], [f32; 4]) { let top = 76.0 + 53.0 * (game % 6) as f32; let (l, r, second) = match pick { 0 => (322.0, 460.0, false), 1 => (322.0, 460.0, true), 2 => (664.0, 766.0, false), 3 => (664.0, 766.0, true), 4 => (478.0, 590.0, false), _ => (478.0, 590.0, true) }; let y = top + if second { 26.5 } else { 2.0 }; ([l, r, y, y + 24.5], [2.0, 818.0, top + 0.5, top + 52.5]) }
/// The camera while he picks: over his shoulder, the board of odds above the clerk; at the machine its screen. (eye, aim, field of view)
pub fn view(k: usize) -> (V, V, f32) { let (p, l, clerk) = desk(k); if clerk.is_some() { let [s, t] = st(p); (at(s * 0.45 + 1.956 * 0.55 + 0.25, t - 1.15, 6.62), at(1.956, 7.0, 7.28), 58.0) } else { let r = [-l[1], l[0]]; ([p[0] - l[0] * 0.62 + r[0] * 0.42, p[1] - l[1] * 0.62 + r[1] * 0.42, 6.32], [p[0] + l[0] * 1.0, p[1] + l[1] * 1.0, 6.02], 46.0) } }
/// Where a lamp really hangs. As drawn, some stood a hand's breadth before glossy walls and showed as white dots: those of the walls hang up at the light
/// strip under the ceiling now, the one of the big picture inside the wall (it lights the faces, not the picture), the two at the door lower.
pub fn hang(name: &str, p: V, reach: f32) -> (V, f32) { let [s, t] = st(p); match name { "Screen bounce" => (at(s, 12.62, 7.40), 5.2), "Side trim" => (at(if s < 8.0 { s + 0.10 } else { s - 0.10 }, t, 9.15), 4.2), "Reading light" => (at(s, t, 8.95), 4.4),
    "Cashiers" => (at(2.0, 5.45, 6.30), 2.6), "Counter" => (at(s, t, 6.25), 3.0), "Marquee" => (at(s, -0.55, 6.10), 2.9), "Vestibule" => (at(s, 1.7, 6.15), 3.0), _ => (p, reach) } }
/// Outside, before the door, at night only: the green of the house on the paving and a warm one over the way to it. (s, t, z, colour, reach, share)
pub const OUTSIDE: [(f32, f32, f32, [f32; 3], f32, f32); 3] = [(5.4, -1.9, 7.30, [70., 255., 150.], 5.2, 7.0), (5.4, -4.6, 7.60, [255., 196., 128.], 7.0, 9.0), (5.4, -9.4, 7.60, [255., 178., 96.], 7.5, 7.0)];
#[derive(Clone, Copy, Debug)] pub struct Light { pub at: V, pub rgb: [f32; 3], pub reach: f32, pub power: f32 }
/// `glow`: 1 in the moment somebody scores, falling to 0. The screens lend their colour to the room.
pub fn light(i: usize, picture: usize, t: f32, glow: f32) -> Light {
    let (name, at, rgb, reach) = LAMPS[i]; let (at, reach) = hang(name, at, reach); let screen = [[120., 235., 150.], [255., 170., 90.], [150., 215., 255.], [205., 235., 255.], [255., 120., 100.], [170., 230., 130.]][picture % 6];
    let (rgb, power) = match name { "Vestibule" => (rgb, 0.45), "Screen bounce" => (screen, 0.85 + 0.12 * (t * 5.3).sin() * (t * 2.1).cos() + 0.9 * glow), "Side trim" => (rgb, 0.8 + 1.1 * glow), "Reading light" => (rgb, 0.70), _ => (rgb, 1.0) }; Light { at, rgb, reach, power }
}
#[derive(Clone, Debug, PartialEq)] pub struct Settings { pub on: bool, pub sound: f32, pub lamps: f32, pub power: f32, pub power_day: f32, pub day: Crowd, pub night: Crowd, pub say: bool, /** seated people: higher, further forward (m) */ pub recliner: [f32; 2], pub stool: [f32; 2], pub only: i32, pub todo: String }
impl Default for Settings { fn default() -> Self { Settings { on: true, sound: 1.0, lamps: 1.0, power: 30.0, power_day: 480.0, day: Crowd { recliner: 5, stool: 2, guest: 3, other: 2 }, night: Crowd { recliner: 9, stool: 4, guest: 7, other: 3 }, say: false, recliner: [0.0; 2], stool: [0.0; 2], only: -1, todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let w: Vec<&str> = l.split('#').next().unwrap_or("").split_whitespace().collect(); if w.len() < 2 { continue } let v: Vec<f32> = w[1..].iter().filter_map(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).collect(); let n = v.first().copied(); let two = [n.unwrap_or(0.0).clamp(-0.8, 0.8), v.get(1).copied().unwrap_or(0.0).clamp(-0.8, 0.8)];
        let crowd = |c: &mut Crowd| if v.len() == 4 { let k = |i: usize, m: usize| (v[i].max(0.0) as usize).min(m); *c = Crowd { recliner: k(0, 11), stool: k(1, 5), guest: k(2, 10), other: k(3, 3) } };
        match (w[0], n) { ("enabled", Some(n)) => s.on = n != 0.0, ("sound", Some(n)) => s.sound = n.clamp(0.0, 1.0), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 6.0), ("power", Some(n)) => s.power = n.clamp(0.0, 20000.0), ("power_day", Some(n)) => s.power_day = n.clamp(0.0, 60000.0), ("guests_day", _) => crowd(&mut s.day), ("guests_night", _) => crowd(&mut s.night), ("say", Some(n)) => s.say = n != 0.0, ("recliner", _) => s.recliner = two, ("stool", _) => s.stool = two, ("only", Some(n)) => s.only = n as i32, ("do", _) => s.todo = w[1..].join(" "), _ => {} } } s } }

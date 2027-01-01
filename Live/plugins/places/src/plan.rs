//! Four new places of the resort: the slides on the north bank (SPLASH-130), golf on the lagoon (TEE-127), the garage "The Collection" beside the drive (GARAGE-128) and the barber "CUT"
//! by the brick path (CUT-129); since 29 December 2026 also the people who train on the gym's floor outdoors (gym142/deck142.py; the machines there are the game's own, in its map). Who is where and does what, the lamps, the garage's door, the list of his cars. No game in here. Site metres everywhere: x along the hall, d toward
//! the lagoon, z above the sea.
use crate::ride::Flume;
pub type V = [f32; 3];
pub const C: f32 = 0.9396926; pub const S: f32 = 0.3420201;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The game's heading, in radians, of somebody who looks along (dx, dd).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// Mixes two numbers into one that looks like chance and is always the same.
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^= h >> 13; h.wrapping_mul(0x27D4_EB2F) ^ h >> 16 }
pub const SLIDES: usize = 0; pub const GOLF: usize = 1; pub const GARAGE: usize = 2; pub const BARBER: usize = 3; pub const FRONT: usize = 4; pub const TRAIN: usize = 5; pub const VENUES: usize = 6;
pub const WATER: f32 = 4.30;
pub const MIDDLE: [V; VENUES] = [[41.0, 175.0, 9.0], [-33.0, 128.6, 4.5], [-60.0, -13.0, 2.6], [-56.0, 147.0, 4.6], [-20.0, -55.0, 2.6], [25.0, 35.5, 4.5]];
/// The front is long: the gate, the drive, the court with the fountain, the way out in the east, the guests' parking.
pub const HUBS: [[f32; 2]; 11] = [[-162.0, -42.0], [-66.0, -96.0], [-66.0, -66.0], [-66.0, -38.0], [-30.0, -28.0], [-15.0, -59.0], [14.0, -50.0], [44.0, -36.0], [74.0, -30.0], [98.0, -30.0], [-118.0, -64.0]];
/// How far he is from a place. Somebody high up in the tower or under the ground is far away.
pub fn off(v: usize, p: V) -> f32 { let g = if v == FRONT { HUBS.iter().map(|h| gap(p, [h[0], h[1], 0.0])).fold(9999.0, f32::min) } else { gap(p, MIDDLE[v]) }; g + if (0.5..=if v == SLIDES { 24.0 } else { 14.0 }).contains(&p[2]) { 0.0 } else { 300.0 } }
/// So near he must be for the things and the lamps, and so far away he has gone when they do; and the same for the people.
pub const COME: [f32; VENUES] = [120.0, 130.0, 62.0, 60.0, 90.0, 62.0]; pub const GO: [f32; VENUES] = [135.0, 145.0, 72.0, 70.0, 104.0, 72.0];
pub const PEOPLE_COME: [f32; VENUES] = [62.0, 48.0, 34.0, 30.0, 46.0, 44.0]; pub const PEOPLE_GO: [f32; VENUES] = [74.0, 58.0, 42.0, 38.0, 60.0, 54.0];
// ---- who is there
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)] pub enum Does { Queue, Guide, Lifeguard, Watch, Golfer, Sofa, Barman, Stool, Mechanic, Washer, Barber, Customer, Waiting, Shined, Shiner, Valet, Photo, Bench, Admire, /** a man, a woman who trains, and their coach */ Train, Stretch, Coach }
impl Does { pub fn sits(self) -> bool { matches!(self, Does::Lifeguard | Does::Sofa | Does::Stool | Does::Customer | Does::Waiting | Does::Shined | Does::Bench) } pub fn staff(self) -> bool { matches!(self, Does::Guide | Does::Lifeguard | Does::Barman | Does::Mechanic | Does::Washer | Does::Barber | Does::Shiner | Does::Valet | Does::Coach) } }
#[derive(Clone, Copy, Debug)] pub struct Place { pub venue: usize, pub does: Does, pub at: V, pub look: [f32; 2] }
include!("places.in");
/// The how-manieth of its kind at its place.
pub fn rank(i: usize) -> usize { PEOPLE[..i].iter().filter(|p| p.does == PEOPLE[i].does && p.venue == PEOPLE[i].venue).count() }
/// Bays where guests strike: the second, the fourth and the sixth stay free for him.
pub fn guests_bay(bay: usize) -> bool { bay % 2 == 0 }
/// Places that stay his.
pub fn his(i: usize) -> bool { let r = rank(i); match PEOPLE[i].does { Does::Golfer => !guests_bay(r), Does::Sofa if PEOPLE[i].venue == GOLF => !guests_bay(r / 2), Does::Sofa => r == 1 || r == 2, Does::Stool => r == 1, _ => false } }
/// How many of a kind there are by day and by night.
fn crowd(d: Does, venue: usize, night: bool) -> usize { let (a, b) = match d { Does::Queue => (4, 2), Does::Watch => (3, 2), Does::Golfer => (3, 3), Does::Sofa if venue == GOLF => (3, 4), Does::Sofa => (1, 2), Does::Stool => (1, 2), Does::Waiting => (2, 1), Does::Photo => (1, 1), Does::Bench => (3, 3), Does::Admire => (3, 3), _ => (9, 9) }; if night { b } else { a } }
/// Everybody who is there on this visit; first those one sees first.
pub fn list(venue: usize, visit: u32, night: bool) -> Vec<usize> {
    const ORDER: [Does; 22] = [Does::Train, Does::Stretch, Does::Coach, Does::Valet, Does::Photo, Does::Admire, Does::Bench, Does::Barber, Does::Golfer, Does::Guide, Does::Lifeguard, Does::Barman, Does::Mechanic, Does::Washer, Does::Customer, Does::Queue, Does::Shiner, Does::Shined, Does::Sofa, Does::Stool, Does::Waiting, Does::Watch];
    let mut v = vec![]; for d in ORDER { let mut l: Vec<usize> = (0..PEOPLE.len()).filter(|&i| PEOPLE[i].venue == venue && PEOPLE[i].does == d && !his(i)).collect(); if d != Does::Queue { l.sort_by_key(|&i| mix(visit, i as u32)); } l.truncate(crowd(d, venue, night)); v.extend(l); } v
}
pub fn act(i: usize, turn: u32, _night: bool) -> &'static str {
    let k = i * 7 + turn as usize * 5; let of = |l: &[&'static str]| l[k % l.len()]; match PEOPLE[i].does {
        Does::Queue => of(&["stand_wait", "stand_generic", "stand_cellphone", "stand_wait"]), Does::Guide => of(&["stand_guard_unarmed", "stand_clipboard_inventory"]), Does::Lifeguard => of(&["sit_chair", "sit_chair", "sit_armchair"]), Does::Watch => of(&["stand_drink", "stand_cheer", "stand_generic", "stand_cellphone"]),
        Does::Golfer => of(&["stand_generic", "stand_wait"]), Does::Sofa => of(&["sit_sofa_middle_drink", "sit_sofa_middle", "sit_sofa_middle_drink"]), Does::Barman => of(&["stand_clean_bar", "stand_counter_shopkeeper"]), Does::Stool => of(&["sit_barstool_atbar_drink", "sit_barstool_atbar_waiting", "sit_barstool_atbar_cellphone"]),
        Does::Mechanic => of(&["stand_workbench_clean_carpart", "stand_clipboard_inventory", "stand_workbench_clean_carpart"]), Does::Washer => of(&["stand_hose_driveway", "stand_clean_window"]), Does::Barber => of(&["stand_clean_counter", "stand_generic"]), Does::Customer => of(&["sit_armchair", "sit_armchair_bored"]),
        Does::Waiting => of(&["sit_chair", "sit_chair_cellphone", "sit_chair"]), Does::Shined => of(&["sit_armchair", "sit_chair_cellphone"]), Does::Shiner => of(&["kneel_inspect"]),
        Does::Valet => of(&["stand_guard_unarmed", "stand_clipboard_inventory", "stand_wait"]), Does::Train => of(&["kneel_pushups", "stand_squats", "lying_plank", "stand_burpee", "lying_ground_situps", "stand_stretch_arms"]), Does::Stretch => of(&["stand_stretch", "lying_ground_situps", "lying_plank"]),
        Does::Coach => of(&["stand_armscrossed", "stand_clipboard_inventory", "stand_cheer"]), Does::Photo => of(&["stand_camera_takephoto"]), Does::Bench => of(&["sit_bench_noback", "sit_bench_noback_cellphone", "sit_bench_noback_drink"]), Does::Admire => of(&["stand_cellphone_camera", "stand_generic", "stand_cellphone_camera_selfie", "stand_drink"]) }
}
/// Seconds one keeps to it.
pub fn stay(i: usize, turn: u32) -> f32 { let r = ((i as u32 * 37 + turn * 53) % 31) as f32; if PEOPLE[i].does.staff() { 50.0 + r } else { 60.0 + 3.0 * r } }
/// The flume whose mouth he walks into on the upper deck (or has just fallen through): the trough has no floor of its own, so stepping in must be the start of a ride.
pub fn into_the_mouth(feet: V) -> Option<usize> { const GO: [f32; 2] = [0.4226, -0.9063]; (0..2).find(|&k| { let v = [feet[0] - LAUNCH[k][0], feet[1] - LAUNCH[k][1]]; let along = v[0] * GO[0] + v[1] * GO[1]; let side = (v[0] * GO[1] - v[1] * GO[0]).abs(); side < 1.30 && ((0.22..3.2).contains(&along) && feet[2] > 13.7 || (0.1..4.0).contains(&along) && (6.8..=13.7).contains(&feet[2])) }) }
/// How dark it is, 0 to 1, by the game's clock.
pub fn dark(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; let up = ((t - 18.3) / 1.1).clamp(0.0, 1.0); let off = ((6.9 - t) / 1.0).clamp(0.0, 1.0); if t > 12.0 { up } else { off } }
// ---- the garage's door
/// The slats after `t` seconds of opening: place along d, height, tilt in degrees.
pub fn slats(t: f32) -> [[f32; 3]; 12] { let k = (t / DOOR_S).clamp(0.0, 1.0) * (SLATS.len() - 1) as f32; let i = (k as usize).min(SLATS.len() - 2); let u = k - i as f32; std::array::from_fn(|n| std::array::from_fn(|q| SLATS[i][n][q] + (SLATS[i + 1][n][q] - SLATS[i][n][q]) * u)) }
/// He stands or drives where the door must be open: before it, under it, or inside near it.
pub fn at_door(p: V, open: bool) -> bool { let k = if open { 3.0 } else { 0.0 }; (-67.0 - k..=-53.0 + k).contains(&p[0]) && (-36.0 - k..=-15.5 + k).contains(&p[1]) && (1.0..=6.5).contains(&p[2]) }
pub fn inside(p: V) -> bool { (-71.0..=-49.0).contains(&p[0]) && (-21.6..=-3.8).contains(&p[1]) && (1.5..=6.5).contains(&p[2]) }
pub fn turntable(p: V) -> bool { gap(p, ROUND) < 5.2 && inside(p) }
/// The middle of the turning disc.
pub const ROUND: V = [-60.0, -14.5, 2.57];
/// Cars of the house: the one on the disc, then those in the bays 1 to 6 and the one that is washed in bay 8.
pub const CARS: [(&str, u64); 8] = [("the Thrax", 0x98616824B640027A), ("the Itali RSX", 0xFC18EF4CCE88602D), ("the Furia", 0x53A3F4AE497E0C3B), ("the Coquette D10", 0x96F79E5E3405B7E9), ("the Cheetah Classic", 0xA7F6AF9F0637077C), ("the Infernus Classic", 0x541613F9417C82BA), ("the Carbonizzare", 0xAB50F48174204E80), ("the Windsor Drop", 0xE35F4C932B2E9C3F)];
/// Where each of them stands: 0 the disc, else the bay.
pub const HOUSE: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 8];
/// Bays his own cars take, the first one first; those of the house make room from the fourth on.
pub const HIS: [usize; 5] = [7, 6, 5, 4, 3];
/// One of his own: the model and every part of it, paint among them.
#[derive(Clone, Debug, PartialEq)] pub struct Kept { pub key: u64, pub parts: Vec<u32> }
pub fn write(l: &[Kept]) -> String { let mut s = String::from("# The Collection: his own cars (model, then every part). Written by the game's garage; delete a line and the car is gone.\n"); for k in l { s.push_str(&format!("car {:016X}", k.key)); for p in &k.parts { s.push_str(&format!(" {p:08X}")); } s.push('\n'); } s }
pub fn read(t: &str) -> Vec<Kept> { t.lines().filter_map(|l| { let mut w = l.split_whitespace(); if w.next() != Some("car") { return None } let key = u64::from_str_radix(w.next()?, 16).ok().filter(|k| *k != 0)?; Some(Kept { key, parts: w.filter_map(|p| u32::from_str_radix(p, 16).ok()).take(512).collect() }) }).take(HIS.len()).collect() }
/// What stands in a bay (1 to 8) on this visit: one of his, one of the house, or nothing.
#[derive(Clone, Copy, Debug, PartialEq)] pub enum In { His(usize), House(usize), Free }
pub fn bay(n: usize, his: usize) -> In { if let Some(k) = HIS.iter().position(|b| *b == n) { if k < his { return In::His(k) } } HOUSE.iter().position(|b| *b == n).map_or(In::Free, In::House) }
// ---- settings
#[derive(Clone, Debug, PartialEq)] pub struct Settings { pub on: [bool; VENUES], pub sound: f32, pub lamps: f32, /** the small lamps at the palms and posts before the house */ pub small: f32, /** by day and by night, for each place */ pub power: [[f32; 2]; VENUES], pub shift: [[f32; 2]; 8], /** the rider over the raft: up, ahead, leaning back (degrees) */ pub rider: [f32; 3], /** he on his chair at the barber's: up, ahead */ pub seat: [f32; 2], /** the golfer beside his ball: so far from it, so far behind it */ pub stance: [f32; 2], /** he on his putting green: farther from the ball, farther behind it, when in the stroke the ball goes */ pub putt: [f32; 3], /** the swing: the strike sooner or later (of the clip), and how many pictures ahead the club is laid */ pub swing: [f32; 2], pub car: f32, pub say: bool, pub todo: String }
/// Whose place the settings can move (higher, and so far ahead of the marker, in metres).
pub const MOVES: [(&str, Does); 8] = [("lifeguard", Does::Lifeguard), ("sofa", Does::Sofa), ("stool", Does::Stool), ("customer", Does::Customer), ("waiting", Does::Waiting), ("shined", Does::Shined), ("shiner", Does::Shiner), ("golfer", Does::Golfer)];
impl Default for Settings { fn default() -> Self { Settings { on: [true; VENUES], sound: 1.0, lamps: 1.0, small: 1.0, power: [[0.0, 260.0], [0.0, 260.0], [34000.0, 1000.0], [12000.0, 450.0], [0.0, 9000.0], [0.0, 20000.0]], shift: [[0.0; 2]; 8], rider: [0.0; 3], seat: [0.0; 2], stance: [0.0; 2], putt: [0.0; 3], swing: [0.0, 1.0], car: 0.0, say: false, todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(char::is_whitespace) else { continue }; let v = v.trim(); let yes = !matches!(v, "0" | "no" | "off"); let n: Vec<f32> = v.split_whitespace().filter_map(|q| q.parse::<f32>().ok()).filter(|x| x.is_finite()).collect();
        if let Some(i) = MOVES.iter().position(|m| m.0 == k) { if let [a, b, ..] = n[..] { s.shift[i] = [a.clamp(-1.0, 1.0), b.clamp(-1.5, 1.5)]; } continue }
        if let Some(i) = ["slides", "golf", "garage", "barber", "front", "train"].iter().position(|m| *m == k) { s.on[i] = yes; continue }
        if let Some(i) = ["slides_power", "golf_power", "garage_power", "barber_power", "front_power", "train_power"].iter().position(|m| *m == k) { if let [a, b, ..] = n[..] { s.power[i] = [a.clamp(0.0, 250000.0), b.clamp(0.0, 250000.0)]; } continue }
        match (k, n.as_slice()) { ("say", _) => s.say = matches!(v, "1" | "yes" | "on"), ("do", _) => s.todo = v.into(), ("sound", [a, ..]) => s.sound = a.clamp(0.0, 1.0), ("lamps", [a, ..]) => s.lamps = a.clamp(0.0, 6.0), ("front_small", [a, ..]) => s.small = a.clamp(0.0, 40.0), ("rider", [a, b, c, ..]) => s.rider = [a.clamp(-2.0, 2.0), b.clamp(-2.0, 2.0), c.clamp(-90.0, 90.0)], ("seat", [a, b, ..]) => s.seat = [a.clamp(-2.0, 2.0), b.clamp(-2.0, 2.0)], ("stance", [a, b, ..]) => s.stance = [a.clamp(-1.0, 1.0), b.clamp(-1.0, 1.0)], ("swing", [a, b, ..]) => s.swing = [a.clamp(-0.05, 0.05), b.clamp(0.0, 3.0)], ("putt", [a, b, c, ..]) => s.putt = [a.clamp(-1.0, 1.0), b.clamp(-1.0, 1.0), c.clamp(-0.5, 0.5)], ("car", [a, ..]) => s.car = a.clamp(-1.0, 1.0), _ => {} } } s } }

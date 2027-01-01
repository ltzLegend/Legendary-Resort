//! The yacht "The Legend" at Pier 08 (YACHT-111), the chapel "The Little Legend" on the promenade (CHAPEL-113) and the car on the podium in the casino, "Win this ride" (PRIZE-112): who is
//! where and does what, what the lamps do, how the draw for the car goes. No game in here. Site metres everywhere: x along the hall, d toward the lagoon, z above the sea.
pub type V = [f32; 3];
const C: f32 = 0.9396926; const S: f32 = 0.3420201;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The game's heading, in radians, of somebody who looks along (dx, dd).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// Mixes two numbers into one that looks like chance and is always the same.
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^= h >> 13; h.wrapping_mul(0x27D4_EB2F) ^ h >> 16 }
// ---- who is there
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Decks, Barman, Stool, Cards, Sofa, Sun, Lounger, Spa, Dance, Rail, Drink, Bar, Captain, Crew, Officiant, Bride, Groom, Pew, Camera }
impl Does { pub fn sits(self) -> bool { matches!(self, Does::Stool | Does::Cards | Does::Sofa | Does::Sun | Does::Lounger | Does::Spa | Does::Pew) } }
#[derive(Clone, Copy, Debug)] pub struct Place { pub venue: usize, pub does: Does, pub at: V, pub look: [f32; 2] }
include!("places.in");
pub const YACHT: usize = 0; pub const CHAPEL: usize = 1;
pub const MIDDLE: [V; 2] = [[87.75, 103.0, 4.85], [-63.0, 159.8, 4.48]];
/// How far he is from a place. Somebody high up in the tower or under the ground is far away.
pub fn off(v: usize, p: V) -> f32 { gap(p, MIDDLE[v]) + if (2.0..=24.0).contains(&p[2]) { 0.0 } else { 300.0 } }
/// So near he must be for the people, and so far away he has gone when they do.
pub const COME: [f32; 2] = [58.0, 48.0]; pub const GO: [f32; 2] = [72.0, 60.0];
pub fn aboard(p: V) -> bool { (83.2..=92.4).contains(&p[0]) && (90.8..=113.1).contains(&p[1]) && (4.2..=12.0).contains(&p[2]) }
/// The how-manieth of its kind.
pub fn rank(i: usize) -> usize { PEOPLE[..i].iter().filter(|p| p.does == PEOPLE[i].does && p.venue == PEOPLE[i].venue).count() }
/// Places that stay his.
pub fn his(i: usize) -> bool { let r = rank(i); match PEOPLE[i].does { Does::Stool => r == 2, Does::Cards => r == 2, Does::Sofa => r == 1, Does::Sun => r == 1, Does::Lounger => r == 0, Does::Spa => r == 0 || r == 3, Does::Pew => matches!(r, 5 | 8 | 11), _ => false } }
/// How many of a kind there are by day and by night.
fn crowd(d: Does, night: bool) -> usize { let (a, b) = match d { Does::Stool => (1, 3), Does::Cards => (1, 3), Does::Sofa => (1, 2), Does::Sun => (3, 2), Does::Lounger => (1, 0), Does::Spa => (3, 4), Does::Dance => (2, 4), Does::Rail => (1, 2), Does::Drink => (2, 2), Does::Pew => (8, 9), _ => (9, 9) }; if night { b } else { a } }
/// Everybody who is there on this visit; first those one sees first.
pub fn list(venue: usize, visit: u32, night: bool) -> Vec<usize> {
    const ORDER: [Does; 19] = [Does::Officiant, Does::Bride, Does::Groom, Does::Decks, Does::Barman, Does::Crew, Does::Dance, Does::Camera, Does::Pew, Does::Stool, Does::Spa, Does::Captain, Does::Drink, Does::Sun, Does::Rail, Does::Cards, Does::Sofa, Does::Bar, Does::Lounger];
    let mut v = vec![]; for d in ORDER { let mut l: Vec<usize> = (0..PEOPLE.len()).filter(|&i| PEOPLE[i].venue == venue && PEOPLE[i].does == d && !his(i)).collect(); l.sort_by_key(|&i| mix(visit, i as u32)); l.truncate(crowd(d, night)); v.extend(l); } v
}
const WARM: [&str; 6] = ["stand_dance_latin_drink_med", "stand_dance_latin_med", "stand_dance_techno_sexy_med", "stand_dance_hiphop_sexy_med", "stand_dance_rock_drink_med", "stand_dance_techno_handsinair_med"];
const WILD: [&str; 6] = ["stand_dance_latin_drink_med", "stand_dance_techno_handsinair_high", "stand_dance_latin_med", "stand_dance_hiphop_sexy_high", "stand_dance_techno_high", "stand_dance_techno_sexy_med"];
pub fn act(i: usize, turn: u32, night: bool) -> &'static str {
    let k = i * 7 + turn as usize * 5; let of = |l: &[&'static str]| l[k % l.len()]; match PEOPLE[i].does {
        Does::Dance => if night { of(&WILD) } else { of(&WARM) }, Does::Stool => of(&["sit_barstool_atbar_drink", "sit_barstool_atbar_waiting", "sit_barstool_atbar_drink", "sit_barstool_atbar_cellphone"]), Does::Cards => of(&["sit_chair_attable_drink", "sit_chair_attable_interested_left", "sit_chair_attable_drink", "sit_chair_attable_interested_right"]),
        Does::Sofa => of(&["sit_sofa_middle_drink", "sit_sofa_middle"]), Does::Sun | Does::Lounger => of(&["sit_bench_noback_drink", "sit_bench_noback", "sit_bench_noback_cellphone"]), Does::Spa => of(&["sit_bench", "sit_bench_drink", "sit_bench_bored"]), Does::Rail => of(&["lean_railing_front_drink", "lean_railing_front", "lean_railing_front_cellphone_camera"]),
        Does::Drink => of(&["stand_drink", "stand_cheer_drink", "stand_drink", "stand_generic"]), Does::Bar => of(&["lean_bar_front", "stand_drink"]), Does::Barman => of(&["stand_clean_glass", "stand_counter_shopkeeper", "stand_clean_bar"]), Does::Captain => of(&["stand_binoculars", "stand_generic", "stand_guard_unarmed"]), Does::Crew => of(&["stand_guard_unarmed", "stand_clipboard_inventory"]),
        Does::Officiant => of(&["stand_clipboard_inventory", "stand_generic"]), Does::Bride => of(&["stand_wait", "stand_generic"]), Does::Groom => of(&["stand_generic", "stand_wait"]), Does::Pew => of(&["sit_chair", "sit_chair_cellphone", "sit_chair", "sit_armchair", "sit_chair"]), Does::Camera => "stand_camera_takephoto", Does::Decks => "stand_dance_techno_low" }
}
/// Seconds one keeps to it.
pub fn stay(i: usize, turn: u32) -> f32 { let r = ((i as u32 * 37 + turn * 53) % 31) as f32; match PEOPLE[i].does { Does::Dance => 22.0 + r, Does::Decks => 1.0e9, Does::Barman | Does::Captain | Does::Crew => 45.0 + r, _ => 60.0 + 3.0 * r } }
// ---- the lamps
pub fn dark(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; let up = ((t - 18.3) / 1.1).clamp(0.0, 1.0); let off = ((6.9 - t) / 1.0).clamp(0.0, 1.0); if t > 12.0 { up } else { off } }
/// Lamps of the show on the deck, besides those of the yacht: three that travel over the dancers.
pub const MOVERS: usize = 3;
#[derive(Clone, Copy, Debug)] pub struct Light { pub at: V, pub rgb: [f32; 3], pub reach: f32, pub power: f32 }
pub fn drop(beat: u32) -> bool { beat >= 64 && beat % 64 < 8 }
pub fn light(i: usize, beat: u32, t: f32, kick: f32) -> Light {
    let five = [[255., 40., 150.], [30., 215., 255.], [140., 60., 255.], [255., 180., 80.], [40., 95., 255.]];
    if i >= YACHT_LAMPS.len() { let k = i - YACHT_LAMPS.len(); let a = t * 0.8 + k as f32 * 2.0944; return Light { at: [87.75 + 1.1 * a.cos(), 108.45 + 0.9 * a.sin(), 7.55], rgb: five[((beat / 4 + 2 * k as u32) % 5) as usize], reach: 4.2, power: (if drop(beat) { 0.9 } else { 0.35 }) + 0.9 * kick } }
    let (at, rgb, reach) = YACHT_LAMPS[i]; Light { at, rgb: if i == 4 { five[((beat / 2) % 5) as usize] } else { rgb }, reach, power: if i == 4 { 0.6 + 0.8 * kick } else { 1.0 } }
}
// ---- the car on the podium
pub const PODIUM: V = [77.30, 14.95, 7.03];
/// Where he can take a ticket: at the ropes, all round.
pub fn at_ropes(p: V) -> bool { let g = gap(p, PODIUM); (3.0..=4.55).contains(&g) && (p[2] - PODIUM[2]).abs() < 0.8 }
/// The table turns five degrees a second, in degrees of the site.
pub fn turned(t: f32) -> f32 { (t * 5.0) % 360.0 }
/// One ticket in so many wins.
pub const TICKETS: u32 = 40;
/// The number that wins, another one every night.
pub fn number(day: u32) -> u32 { 1 + mix(day, 777) % TICKETS }
/// What a draw shows after so many seconds: the numbers run, slower and slower, and stop on his own at `ROLL`.
pub const ROLL: f32 = 4.2;
pub fn shown(t: f32, his: u32) -> u32 { if t >= ROLL { return his } let k = (t / ROLL).clamp(0.0, 1.0); let left = (26.0 * (1.0 - k) * (1.0 - k)) as u32; (his - 1 + left * 7) % TICKETS + 1 }
/// The confetti: shot up, then sinking, turning; higher by so much after `t` seconds, how far it has spread, how much of it is still to be seen.
pub const FLIGHT: f32 = 8.5;
pub fn flight(t: f32) -> (f32, f32, f32) { let up = 2.6 * (1.0 - (-t / 0.16).exp()); let fall = 0.62 * (t - 0.45).max(0.0); (up - fall, 1.0, ((FLIGHT - t) / 1.6).clamp(0.0, 1.0)) }
/// The figures of a sum in cents on so many places, the last one first; before the first one that counts stands the dollar (10), then nothing (11).
pub fn figures(cents: u64, places: usize) -> Vec<u8> { let c = cents.min(10u64.pow(places as u32 - 1) - 1); let mut n = 3; while n + 1 < places && c >= 10u64.pow(n as u32) { n += 1; } (0..places).map(|k| if k < n { (c / 10u64.pow(k as u32) % 10) as u8 } else { 10 + (k > n) as u8 }).collect() }
/// Where a point of a tall screen is on the site: `p` along the screen and over the floor, `out` the plane's place (negative: before the pole), on the side of the
/// guests or on the other one; and how far a tile there is turned.
pub fn on_stand(foot: V, turn: f32, p: [f32; 2], out: f32, back: bool) -> (V, f32) { let (s, c) = turn.to_radians().sin_cos(); let k = if back { -1.0 } else { 1.0 }; ([foot[0] + k * (p[0] * c + out * s), foot[1] + k * (p[0] * s - out * c), foot[2] + p[1]], turn + if back { 180.0 } else { 0.0 }) }
/// He stands on the side that looks away from the guests.
pub fn behind(foot: V, turn: f32, him: V) -> bool { let (s, c) = turn.to_radians().sin_cos(); (him[0] - foot[0]) * -s + (him[1] - foot[1]) * c < 0.0 }
include!("wheel_plan.rs");
// ---- settings
#[derive(Clone, Debug, PartialEq)] pub struct Settings { pub on: [bool; 3], pub music: f32, pub sound: f32, pub lamps: f32, pub yacht: [f32; 2], pub chapel: [f32; 2], pub podium: f32, /** the progressive's figures at the Ultimate table */ pub meter: bool, /** its red sensors */ pub sensor: f32, pub price: u64, pub speaker: u32, pub listen: bool, pub shift: [[f32; 2]; 8], pub car: [f32; 3], /** the veil on the head's bone, the flowers in the hand: up, ahead, to her left (m), and turns (degrees) */ pub bridal: [[f32; 6]; 2], pub say: bool, pub todo: String }
/// Whose place the settings can move (higher, and so far ahead of the marker, in metres).
pub const MOVES: [(&str, Does); 8] = [("dj", Does::Decks), ("stool", Does::Stool), ("cards", Does::Cards), ("sofa", Does::Sofa), ("sun", Does::Sun), ("lounger", Does::Lounger), ("spa", Does::Spa), ("pew", Does::Pew)];
impl Default for Settings { fn default() -> Self { Settings { on: [true; 3], music: 1.0, sound: 1.0, lamps: 1.0, yacht: [0.0, 280.0], chapel: [110.0, 240.0], podium: 200.0, meter: true, sensor: 0.25, price: 500, speaker: 0xAB09F043, listen: true, shift: [[0.0; 2], [0.0; 2], [0.0; 2], [0.0; 2], [0.0, 0.85], [0.0, 0.0], [0.0; 2], [0.0, 0.20]], car: [0.0; 3], bridal: [[0.0; 6], [0.085, 0.045, 0.0, 0.0, 0.0, 0.0]], say: false, todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(char::is_whitespace) else { continue }; let v = v.trim(); let yes = !matches!(v, "0" | "no" | "off"); let n: Vec<f32> = v.split_whitespace().filter_map(|q| q.parse::<f32>().ok()).filter(|x| x.is_finite()).collect();
        if let Some(i) = MOVES.iter().position(|m| m.0 == k) { if let [a, b, ..] = n[..] { s.shift[i] = [a.clamp(-1.0, 1.0), b.clamp(-1.5, 1.5)]; } continue }
        match (k, n.as_slice()) { ("yacht", []) => s.on[0] = yes, ("chapel", []) => s.on[1] = yes, ("podium", []) => s.on[2] = yes, ("meter", _) => s.meter = yes, ("sensor_power", [a, ..]) => s.sensor = a.clamp(0.0, 900.0), ("say", _) => s.say = matches!(v, "1" | "yes" | "on"), ("do", _) => s.todo = v.into(), ("listen", _) => s.listen = yes, ("music", [a, ..]) => s.music = a.clamp(0.0, 1.0), ("sound", [a, ..]) => s.sound = a.clamp(0.0, 1.0), ("lamps", [a, ..]) => s.lamps = a.clamp(0.0, 6.0),
            ("yacht_power", [a, b, ..]) => s.yacht = [a.clamp(0.0, 9000.0), b.clamp(0.0, 9000.0)], ("chapel_power", [a, b, ..]) => s.chapel = [a.clamp(0.0, 9000.0), b.clamp(0.0, 9000.0)], ("podium_power", [a, ..]) => s.podium = a.clamp(0.0, 9000.0), ("price", [a, ..]) => s.price = a.clamp(1.0, 100000.0) as u64, ("car", [a, b, c, ..]) => s.car = [*a, *b, *c].map(|q| q.clamp(-2.0, 2.0)),
            ("veil", q) if q.len() == 6 => s.bridal[0].copy_from_slice(q), ("flowers", q) if q.len() == 6 => s.bridal[1].copy_from_slice(q),
            ("speaker", _) => if let Ok(x) = u32::from_str_radix(v, 16) { s.speaker = x }, _ => {} } } s } }

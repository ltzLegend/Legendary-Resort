//! Who sits where: the bar of the grand lobby, the loveseat and the supper tables by the lifts, the bar and the sofas of the lounge
//! upstairs, the sports lounge. All of it can be tested without the game.
pub type V = [f32; 3];
const C: f32 = 0.9396926; const S: f32 = 0.3420201;
/// Resort metres (x along the hall, d toward the pool, height) to the world and back.
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The heading of someone at `a` who looks at `b`, both in resort metres.
pub fn facing(a: [f32; 2], b: [f32; 2]) -> f32 { let (u, d) = (b[0] - a[0], b[1] - a[1]); let (x, y) = (C * u - S * d, -S * u - C * d); (-x).atan2(y) }
pub fn joaat(s: &str) -> u32 { let mut h = 0u32; for c in s.to_ascii_lowercase().bytes() { h = h.wrapping_add(c as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) }

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Stool, Low, Club, Sofa, Table, Staff }
pub const KINDS: usize = 6;
#[derive(Clone, Copy, Debug)] pub struct Seat { pub at: V, pub look: f32, pub kind: Kind, pub room: usize }
/// A room: its name, its middle, how near he has to be, how far on the same floor, how many sit there at most, by day and at night.
pub struct Room { pub name: &'static str, pub mid: [f32; 2], pub floor: f32, pub near: f32, pub day: usize, pub night: usize, pub dress: Dress }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Dress { Evening, Easy, Beach }
/// The five round bars on the deck: ten stools each, the same ring.
const DECK_BARS: [[f32; 2]; 5] = [[-45.00, 109.60], [-19.44, 122.40], [18.14, 107.10], [36.29, 74.21], [76.46, 100.98]];
const RING: [[f32; 2]; 5] = [[3.40, -0.55], [3.07, 1.55], [2.43, -2.44], [1.57, 3.06], [0.53, -3.40]];
const fn deck(name: &'static str, i: usize) -> Room { Room { name, mid: DECK_BARS[i], floor: 4.45, near: 21.0, day: 4, night: 5, dress: Dress::Beach } }
pub const ROOMS: [Room; 10] = [
    Room { name: "lobby bar", mid: [0.0, -12.95], floor: 2.30, near: 24.0, day: 7, night: 11, dress: Dress::Evening },
    Room { name: "lobby", mid: [0.0, 22.0], floor: 7.03, near: 22.0, day: 5, night: 6, dress: Dress::Evening },
    Room { name: "lounge", mid: [94.0, 22.5], floor: 12.03, near: 24.0, day: 5, night: 8, dress: Dress::Evening },
    Room { name: "sports", mid: [100.0, 2.5], floor: 7.03, near: 26.0, day: 0, night: 0, dress: Dress::Easy },   // nobody: The Final Table stands there now (LegendaryFinal87)
    deck("deck bar 1", 0), deck("deck bar 2", 1), deck("deck bar 3", 2), deck("deck bar 4", 3), deck("deck bar 5", 4),
    Room { name: "beach club", mid: [-31.1, 78.0], floor: 4.55, near: 22.0, day: 7, night: 10, dress: Dress::Beach },   // the open pavilion (QUALITY-136)
];
const DOWN: f32 = -1.0;   // toward the street
/// The hall with its bar and the lobby up the stairs belong together: whoever comes in finds both with their people.
pub fn mate(room: usize) -> Option<usize> { match room { 0 => Some(1), 1 => Some(0), _ => None } }
/// Seats kept free for him (moves78/barseats136.py).
pub const HIS: [[f32; 2]; 17] = [[0.740, -16.360], [-3.610, -13.280], [-41.600, 109.050], [-46.570, 106.540], [-16.040, 121.850], [-21.010, 119.340], [21.540, 106.550], [16.570, 104.040], [39.690, 73.660], [34.720, 71.150], [79.860, 100.430], [74.890, 97.920], [-31.555, 79.770], [-28.825, 79.770], [-32.814, 73.293], [92.890, 23.100], [94.100, 23.100]];
pub fn seats() -> Vec<Seat> {
    let mut v = Vec::new(); let mut put = |x: f32, d: f32, z: f32, to: [f32; 2], kind: Kind, room: usize| if !HIS.iter().any(|h| (h[0] - x).abs() < 0.02 && (h[1] - d).abs() < 0.02) { v.push(Seat { at: [x, d, z], look: facing([x, d], to), kind, room }) };
    for (x, d) in [(3.61f32, -13.28f32), (3.50, -11.79), (3.12, -14.68), (2.80, -10.48), (2.11, -15.77), (1.64, -9.55), (0.74, -16.36)] { for s in [-1.0, 1.0] { put(s * x, d, 3.10, [0.0, -12.95], Kind::Stool, 0); } }
    // the four round sofas beside the bar: open toward the room, everybody looks to the middle
    for (sx, d) in [(-1.0f32, -9.15f32), (-1.0, -3.12), (1.0, -9.15), (1.0, -3.12)] { let c = [sx * 12.87, d]; for deg in [-54.0f32, -19.0, 19.0, 54.0] { let (s, k) = deg.to_radians().sin_cos(); put(c[0] + sx * 1.63 * k, d + 1.63 * s, 2.84, c, Kind::Sofa, 0); } }
    for x in [5.09, 5.80] { put(x, 18.65, 7.54, [x, 18.65 + DOWN], Kind::Sofa, 1); }
    for x in [-12.69, -10.12, -7.57, 7.57, 10.12, 12.69] { put(x, 26.21, 7.60, [x, 27.21], Kind::Table, 1); put(x, 27.99, 7.60, [x, 26.99], Kind::Table, 1); }
    for x in [88.02, 89.24, 90.45, 91.67, 92.89, 94.10, 95.32, 96.54, 97.76, 98.97] { put(x, 23.10, 12.60, [x, 24.10], Kind::Low, 2); }
    for x in [79.14, 80.36, 101.69, 102.91, 105.29, 106.51] { put(x, 25.30, 12.54, [x, 25.30 + DOWN], Kind::Sofa, 2); }
    for x in [82.28, 82.99] { put(x, 24.85, 12.55, [x, 24.85 + DOWN], Kind::Sofa, 2); }
    put(93.50, 24.74, 12.03, [93.50, 23.74], Kind::Staff, 2);   // the second bartender, where the guests sit
    for (i, c) in DECK_BARS.iter().enumerate() { for r in RING { for s in [-1.0, 1.0] { put(c[0] + s * r[0], c[1] + s * r[1], 5.25, *c, Kind::Stool, 4 + i); } } }
    for b in [93.5, 98.5, 103.5] { for k in 0..4 { for d in [-1.0f32, 1.3, 3.6, 5.9] { let x = b + k as f32; put(x, d + 0.05, 7.59, [x, d + 0.05 + DOWN], Kind::Club, 3); } } }
    for x in [-33.375, -32.465, -31.555, -30.645, -29.735, -28.825] { put(x, 79.77, 5.3445, [x, 80.77], Kind::Stool, 9); }
    for x in [-33.786, -32.814, -29.386, -28.414] { put(x, 73.293, 5.018, [x, 74.293], Kind::Sofa, 9); }
    for d in [74.744, 75.716] { put(-35.187, d, 5.018, [-34.187, d], Kind::Sofa, 9); put(-27.013, d, 5.018, [-28.013, d], Kind::Sofa, 9); }
    put(-32.351, 81.888, 4.55, [-32.351, 80.888], Kind::Staff, 9); put(-29.849, 81.888, 4.55, [-29.849, 80.888], Kind::Staff, 9);
    v
}
/// What one does there. Two who sit side by side turn to each other now and then.
pub fn acts(k: Kind) -> &'static [&'static str] {
    match k {
        Kind::Stool => &["sit_barstool_atbar_drink", "sit_barstool_atbar_cellphone", "sit_barstool_atbar_waiting", "sit_barstool_atbar_drink", "sit_barstool_atbar_interested_left_drink", "sit_barstool_atbar_interested_right_drink"],
        Kind::Low => &["sit_chair_drink", "sit_chair_cellphone", "sit_chair_drink_cocktailglass_posh", "sit_chair_drink"],
        Kind::Club => &["sit_armchair_drink", "sit_armchair", "sit_chair_cellphone", "sit_armchair_drink", "sit_armchair", "sit_chair_drink"],
        Kind::Sofa => &["sit_sofa_middle_drink", "sit_sofa_middle", "sit_armchair_drink", "sit_chair_cellphone"],
        Kind::Staff => &["stand_clean_bar"],
        Kind::Table => &["sit_chair_attable_drink", "sit_chair_attable_wait", "sit_chair_attable_cellphone", "sit_chair_attable_read_menu"],
    }
}
/// Evening clothes at the bars and in the lounge, visitors' clothes before the big screens (model keys of the game's own people).
pub const SMART: [u64; 9] = [0x7059B405E39238C3, 0x2F494440329FBCE4, 0x14025792E77E3CF0, 0xF383E91505DB5484, 0x05FE32FB3876D61D, 0x37E46824DE0001A9, 0x2F494440329FBCE4, 0x7059B405E39238C3, 0x9E64B8BEF9416991];
pub const EASY: [u64; 8] = [0x57E4F75D5A2B348A, 0x7834B50D7FF3A5D5, 0xFD8BE3600D59CC8B, 0x91D8F38C82134E06, 0x7CA631FEDD1F9B70, 0x435EA93D343CEADF, 0xD4CB29AF7A2C9401, 0x6BF4635CB7E301F1];
/// By the pools.
pub const BEACH: [u64; 8] = [0xAC4BAF73C30F4990, 0x6711F5ABD530E273, 0x501AD647ECB69ED3, 0xF65CF1AC7DC16C98, 0x88CAB7C4D35409AE, 0xE1CDD04DE0213000, 0x21B70666A2511C22, 0x713815A915DB4A0A];
/// The house's own people behind the bars.
pub const HOUSE: [u64; 2] = [0xAC97ADEDD3E53F90, 0xF1A4A15A3C5F920C];
/// A fixed order that looks like chance: the same visit, the same seats.
/// The one whose turn it is, or the next one who does not sit there already: two men with one face and one shirt side by side look odd (29 December 2026).
pub fn somebody(who: &[u64], turn: usize, beside: &[u64]) -> u64 { (0..who.len()).map(|k| who[(turn + k) % who.len()]).find(|m| !beside.contains(m)).unwrap_or(who[turn % who.len()]) }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^= h >> 13; h.wrapping_mul(0x27D4_EB2F) ^ h >> 16 }
/// The seats taken in a room on this visit: at the bars and before the screens pairs are likely, never more than `most`.
pub fn chosen(all: &[Seat], room: usize, visit: u32, most: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..all.len()).filter(|&i| all[i].room == room && all[i].kind != Kind::Staff).collect(); v.sort_by_key(|&i| mix(visit * 31 + room as u32, i as u32)); let mut out: Vec<usize> = Vec::new();
    for &i in &v { if out.len() >= most { break } if out.contains(&i) { continue } out.push(i);
        // every other time somebody takes the seat beside
        if out.len() < most && mix(visit, i as u32 + 99) % 2 == 0 { if let Some(j) = v.iter().copied().filter(|j| *j != i && !out.contains(j)).find(|&j| { let (a, b) = (all[i].at, all[j].at); (a[0] - b[0]).hypot(a[1] - b[1]) < 1.95 }) { out.push(j); } } }
    // the staff is always there and does not count
    let house: Vec<usize> = (0..all.len()).filter(|&i| all[i].room == room && all[i].kind == Kind::Staff).collect(); if most > 0 { house.into_iter().chain(out).collect() } else { out }
}
pub fn dark(hour: u32) -> bool { hour >= 18 || hour < 5 }

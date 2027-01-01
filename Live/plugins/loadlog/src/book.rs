//! What the log says: places, frame rates, rows. Nothing here talks to the game.
/// The resort's places in site metres (x, d, height): the first that fits.
pub const PLACES: [(&str, [f32; 6]); 19] = [
    ("Penthouse", [-70.0, -44.0, 84.0, 114.0, 25.5, 30.5]), ("Sky Bar", [-75.0, -40.0, 80.0, 118.0, 30.5, 40.0]), ("Suites", [-75.0, -40.0, 80.0, 118.0, 22.5, 25.5]),
    ("High limit", [60.0, 110.0, 10.0, 40.0, 11.0, 16.0]), ("Gym", [17.0, 35.0, 16.0, 30.0, 6.0, 10.5]), ("Spa", [17.0, 35.0, 0.0, 16.0, 6.0, 10.5]), ("Slots", [40.0, 66.0, -2.0, 30.0, 6.0, 11.0]), ("Table games", [66.0, 110.0, -20.0, 30.0, 6.0, 11.0]),
    ("Vault", [60.0, 110.0, 0.0, 30.0, 3.0, 6.0]), ("Casino floor", [12.0, 120.0, -40.0, 60.0, 6.0, 12.0]), ("Lobby", [-14.0, 14.0, -27.0, 40.0, 1.5, 14.0]), ("Front drive", [-60.0, 60.0, -90.0, -27.0, 0.0, 12.0]),
    ("Garage", [-80.0, -30.0, -40.0, 20.0, 1.5, 5.0]), ("Yacht", [66.0, 112.0, 84.0, 125.0, 3.0, 14.0]), ("Pool deck", [-56.0, 66.0, 50.0, 150.0, 3.0, 12.0]), ("Club and theatre", [-80.0, -44.0, 60.0, 118.0, 3.0, 12.0]),
    ("Promenade", [-75.0, -44.0, 118.0, 180.0, 3.0, 12.0]), ("Arcade and lanes", [-60.0, 40.0, 180.0, 260.0, 3.0, 12.0]), ("Resort grounds", [-160.0, 160.0, -140.0, 280.0, -5.0, 200.0])];
pub fn place(p: [f32; 3]) -> &'static str { PLACES.iter().find(|(_, b)| p[0] >= b[0] && p[0] < b[1] && p[1] >= b[2] && p[1] < b[3] && p[2] >= b[4] && p[2] < b[5]).map_or("Away", |q| q.0) }
/// The 64-bit number the game knows a model by: MurmurHash3 (x64, 128 bits, the first half) of its name in small letters.
pub fn key(name: &str) -> u64 {
    let n = name.to_lowercase(); let b = n.as_bytes(); let (c1, c2) = (0x87c37b91114253d5u64, 0x4cf5ad432745937fu64); let (mut h1, mut h2) = (0u64, 0u64); let mut it = b.chunks_exact(16);
    for c in &mut it { let k1 = u64::from_le_bytes(c[..8].try_into().unwrap()); let k2 = u64::from_le_bytes(c[8..].try_into().unwrap()); h1 ^= k1.wrapping_mul(c1).rotate_left(31).wrapping_mul(c2); h1 = h1.rotate_left(27).wrapping_add(h2).wrapping_mul(5).wrapping_add(0x52dce729); h2 ^= k2.wrapping_mul(c2).rotate_left(33).wrapping_mul(c1); h2 = h2.rotate_left(31).wrapping_add(h1).wrapping_mul(5).wrapping_add(0x38495ab5); }
    let r = it.remainder(); let (mut k1, mut k2) = (0u64, 0u64); for (i, v) in r.iter().enumerate() { if i < 8 { k1 |= (*v as u64) << (8 * i); } else { k2 |= (*v as u64) << (8 * (i - 8)); } } if r.len() > 8 { h2 ^= k2.wrapping_mul(c2).rotate_left(33).wrapping_mul(c1); } if !r.is_empty() { h1 ^= k1.wrapping_mul(c1).rotate_left(31).wrapping_mul(c2); }
    let mix = |mut k: u64| { k ^= k >> 33; k = k.wrapping_mul(0xff51afd7ed558ccd); k ^= k >> 33; k = k.wrapping_mul(0xc4ceb9fe1a85ec53); k ^ k >> 33 }; let l = b.len() as u64; h1 ^= l; h2 ^= l; h1 = h1.wrapping_add(h2); h2 = h2.wrapping_add(h1); h1 = mix(h1); h2 = mix(h2); h1.wrapping_add(h2)
}
/// Frames of one stretch of time, in milliseconds each.
#[derive(Default, Clone)] pub struct Frames { ms: Vec<f32> }
impl Frames {
    pub fn add(&mut self, ms: f32) { if ms.is_finite() && ms > 0.0 && self.ms.len() < 400_000 { self.ms.push(ms); } }
    pub fn len(&self) -> usize { self.ms.len() }
    pub fn seconds(&self) -> f32 { self.ms.iter().sum::<f32>() / 1000.0 }
    pub fn take(&mut self, o: &Frames) { let room = 400_000usize.saturating_sub(self.ms.len()); self.ms.extend(o.ms.iter().take(room)); }
    /// Average, the slowest hundredth (as frames a second) and the longest single frame in milliseconds.
    pub fn told(&self) -> Option<(f32, f32, f32)> {
        if self.ms.len() < 10 { return None } let all: f32 = self.ms.iter().sum(); let mut s = self.ms.clone(); s.sort_by(|a, b| b.total_cmp(a)); let n = (s.len() / 100).max(1); let slow = s[..n].iter().sum::<f32>() / n as f32;
        Some((1000.0 * self.ms.len() as f32 / all, 1000.0 / slow, s[0]))
    }
}
pub fn row(time: &str, what: &str, name: &str, bytes: u64, place: &str, fps: f32) -> String { let size = if bytes > 0 { format!("{:.2} MB", bytes as f64 / 1048576.0) } else { String::new() }; format!("{time:<13}{what:<10}{name:<58}{size:>11}   {place:<18}{fps:>4.0} fps") }
pub fn frames(time: &str, place: &str, f: &Frames) -> Option<String> { f.told().map(|(a, s, l)| format!("{time:<13}{:<10}{:<58}{:>11}   {place:<18}{a:>4.0} fps", "frames", format!("slowest hundredth {s:.0} fps, longest frame {l:.0} ms"), "")) }
/// The table at the end: every place with its time and its frame rates, the slowest first.
pub fn table(all: &[(&'static str, Frames)]) -> Vec<String> {
    let mut v: Vec<_> = all.iter().filter_map(|(n, f)| f.told().map(|t| (*n, f.seconds(), t))).filter(|q| q.1 >= 3.0).collect(); v.sort_by(|a, b| a.2.0.total_cmp(&b.2.0));
    let mut o = vec![format!("{:<20}{:>9}{:>12}{:>22}{:>16}", "place", "seconds", "average fps", "slowest hundredth fps", "longest ms")]; o.extend(v.iter().map(|(n, s, (a, l, m))| format!("{n:<20}{s:>9.0}{a:>12.1}{l:>22.1}{m:>16.1}"))); o
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn a_name_gives_its_number() { for (n, k) in NUMBERS { assert_eq!(key(n), k, "{n}"); } }
    #[test] fn places_are_found() { for (p, n) in [([0.0, 15.6, 7.03], "Lobby"), ([53.0, 9.6, 7.03], "Slots"), ([84.0, -3.0, 7.03], "Table games"), ([84.0, 24.6, 12.03], "High limit"), ([-59.4, 100.0, 26.8], "Penthouse"), ([-57.6, 100.0, 31.28], "Sky Bar"), ([28.5, 22.8, 7.03], "Gym"), ([21.5, 6.0, 7.03], "Spa"), ([88.0, 98.0, 5.77], "Yacht"), ([-30.0, 92.0, 4.47], "Pool deck"), ([-57.6, 75.0, 4.47], "Club and theatre"), ([-23.0, 222.0, 4.47], "Arcade and lanes"), ([0.5, -31.0, 2.3], "Front drive"), ([-57.0, -11.0, 2.53], "Garage"), ([900.0, 0.0, 0.0], "Away")] { assert_eq!(place(p), n, "{p:?}"); } }
    #[test] fn the_slowest_hundredth_and_the_longest_frame() { let mut f = Frames::default(); assert!(f.told().is_none()); for i in 0..1000 { f.add(if i % 100 == 0 { 50.0 } else { 10.0 }); } let (a, s, l) = f.told().unwrap(); assert!((a - 96.15).abs() < 0.1, "{a}"); assert!((s - 20.0).abs() < 0.01 && l == 50.0); assert_eq!(f.len(), 1000); f.add(f32::NAN); f.add(-1.0); assert_eq!(f.len(), 1000); }
    #[test] fn rows_stand_under_each_other() { let r = row("01:02:03.4", "loaded", "legendary_hall138_floor", 3 << 20, "Lobby", 61.2); assert!(r.contains("3.00 MB") && r.ends_with("61 fps"), "{r}"); let mut f = Frames::default(); for _ in 0..500 { f.add(16.0); } assert_eq!(frames("01:02:03.4", "Lobby", &f).unwrap().len(), r.len()); let t = table(&[("Lobby", f.clone()), ("Gym", Frames::default())]); assert_eq!(t.len(), 2); assert!(t[1].starts_with("Lobby")); }
}
#[cfg(test)] const NUMBERS: [(&str, u64); 6] = [("", 0x0000000000000000), ("a", 0x85555565F6597889), ("legendary_41q", 0x43EF24CE2C793EC7), ("legendary_hall138_x", 0xC624DD67D6502A3B), ("legendary_far138_hotel_wing_long_name_01", 0xBA10634679CDD4BA), ("Legendary_Upper", 0xB5B6F402C88D70CA)];

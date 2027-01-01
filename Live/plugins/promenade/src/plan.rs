//! The promenade before the hotel wing without the game: who waits, who sits, how the lamps and the letters burn, where the picture is taken.
pub type V = [f32; 3];
include!("lists.in");
const C: f32 = 0.9396926; const S: f32 = 0.3420201;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The heading of somebody who looks along `l` (x, d).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// How far he is from the promenade's middle line (999: on another floor).
pub fn off(p: V) -> f32 { if !(3.2..=7.2).contains(&p[2]) { return 999.0 } let (a, b): (V, V) = ([-42.0, 66.0, 0.0], [-43.5, 100.0, 0.0]); let (u, v) = (b[0] - a[0], b[1] - a[1]); let k = (((p[0] - a[0]) * u + (p[1] - a[1]) * v) / (u * u + v * v)).clamp(0.0, 1.0); (p[0] - a[0] - u * k).hypot(p[1] - a[1] - v * k) }
/// 0 by day, 1 at night, an hour between them.
pub fn dark(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; let up = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0); if t >= 12.0 { up(18.3, 19.3) } else { 1.0 - up(5.2, 6.2) } }

// ---- the people
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Host, Wait, Lounge, Bench, Pose, Shoot }
/// Seats that stay free for him.
pub const HIS: [usize; 4] = [1, 6, 10, 12];
pub const PEOPLE: usize = 2 + 8 + 14 + 2;
pub fn who(i: usize) -> (V, [f32; 2], Does) { match i { 0 | 1 => (HOSTS[i].0, HOSTS[i].1, Does::Host), 2..=9 => (QUEUE[i - 2].0, QUEUE[i - 2].1, Does::Wait), 10..=23 => { let s = SEATS[i - 10]; (s.0, s.1, if i < 20 { Does::Lounge } else { Does::Bench }) }
    24 => { let l = PHOTO.1; let v = [2.5 * l[0] + 1.5 * l[1], 2.5 * l[1] - 1.5 * l[0]]; let n = v[0].hypot(v[1]); (PHOTO.0, [v[0] / n, v[1] / n], Does::Pose) } _ => { let l = PHOTO.1; { let (a, b) = (2.5, 1.5); let v = [a * l[0] + b * l[1], a * l[1] - b * l[0]]; let n = v[0].hypot(v[1]); ([PHOTO.0[0] + v[0], PHOTO.0[1] + v[1], PHOTO.0[2]], [-v[0] / n, -v[1] / n], Does::Shoot) } } } }
pub fn sits(d: Does) -> bool { matches!(d, Does::Lounge | Does::Bench) }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^ h >> 14 }
/// Who is here: the hosts and the front of the queue always, the longer the later it gets; the lounges fill at night; the pair with the camera on most visits.
pub fn list(visit: u32, night: bool, queue: usize, lounge: usize) -> Vec<usize> {
    let mut v = vec![0, 1]; let q = if night { queue } else { queue / 3 }.min(8); const ROW: [usize; 8] = [0, 4, 1, 5, 2, 6, 3, 7]; v.extend(ROW[..q].iter().map(|k| 2 + k));
    let mut s: Vec<usize> = (0..14).filter(|k| !HIS.contains(k)).collect(); s.sort_by_key(|&k| mix(k as u32 + 5, visit)); v.extend(s.into_iter().take(if night { lounge } else { lounge / 2 }).map(|k| 10 + k));
    if visit % 4 != 3 { v.push(24); v.push(25); } v
}
pub fn act(i: usize, turn: u32) -> &'static str { let k = i * 7 + turn as usize * 5; let chair = i >= 10 && i < 20 && (i - 10) % 5 >= 3; match who(i).2 {
    Does::Host => if i == 0 { "stand_clipboard_inventory" } else { ["stand_guard_unarmed", "stand_armscrossed"][k % 2] },
    Does::Wait => ["stand_wait", "stand_cellphone", "stand_armscrossed", "stand_drink", "stand_wait", "stand_cellphone_camera"][k % 6],
    Does::Lounge => if chair { ["sit_armchair_drink", "sit_chair_drink_cocktailglass_posh", "sit_armchair", "sit_chair_cellphone"][k % 4] } else { ["sit_sofa_middle_drink", "sit_sofa_middle", "sit_sofa_middle_drink"][k % 3] },
    Does::Bench => ["sit_bench", "sit_bench_drink", "sit_bench_cellphone"][k % 3], Does::Pose => ["stand_cheer", "stand_armscrossed", "stand_wait", "stand_cheer"][k % 4], Does::Shoot => "stand_camera_takephoto" } }
pub fn stay(i: usize, turn: u32) -> f32 { let r = (mix(i as u32, turn) % 31) as f32; match who(i).2 { Does::Host => 120.0 + r, Does::Wait => 26.0 + r, Does::Pose => 6.0 + 0.2 * r, Does::Shoot => 60.0, _ => 70.0 + 2.0 * r } }

// ---- lights that change
/// The arches shine up for this long on every beat (seconds).
pub const PULSE: f32 = 0.175;
/// Which letters burn: at night the light runs along them, by day they burn steadily; for his picture it always runs.
pub fn letters(t: f32, runs: bool) -> usize { if runs { 1 + (t / 0.122) as usize % 4 } else { 0 } }
pub fn page(t: f32) -> usize { (t / 4.2) as usize % 4 }
/// How strongly a lamp burns now. `beat`: seconds since the last beat of the club.
pub fn lamp(i: usize, t: f32, beat: f32) -> f32 {
    let (name, at, _, _, p) = LAMPS[i]; match name { "backstage_calm" => p * (0.75 + 1.1 * (1.0 - beat / 0.45).clamp(0.0, 1.0)), "bowl_s" | "bowl_l" => p * (1.0 + 0.16 * (t * 9.1 + at[0]).sin() + 0.12 * (t * 14.7 + at[1]).sin() + 0.08 * (t * 23.3).sin()), "letters_steady" => p * (0.92 + 0.08 * (t * 6.0).sin()), _ => p }
}
#[derive(Clone, PartialEq, Debug)] pub struct Settings { pub on: bool, pub lamps: f32, pub power: f32, pub queue: usize, pub lounge: usize, pub flame: f32, pub wide: f32, pub cushion: f32, pub back: f32, pub say: bool }
impl Default for Settings { fn default() -> Self { Settings { on: true, lamps: 1.0, power: 260.0, queue: 6, lounge: 7, flame: 1.0, wide: 0.10, cushion: 0.0, back: 0.0, say: false } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(' ') else { continue }; let v = v.trim(); let n = v.split_whitespace().next().and_then(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite());
        match (k, n) { ("on", _) => s.on = !matches!(v, "0" | "no" | "off"), ("say", _) => s.say = matches!(v, "1" | "yes" | "on"), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 4.0), ("power", Some(n)) => s.power = n.clamp(0.0, 4000.0), ("queue", Some(n)) => s.queue = n.clamp(0.0, 8.0) as usize, ("lounge", Some(n)) => s.lounge = n.clamp(0.0, 10.0) as usize,
            ("flame", Some(n)) => s.flame = n.clamp(0.0, 4.0), ("wide", Some(n)) => s.wide = n.clamp(0.0, 1.0), ("cushion", Some(n)) => s.cushion = n.clamp(-0.6, 0.6), ("back", Some(n)) => s.back = n.clamp(-0.6, 0.6), _ => {} } } s } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn there_and_back() { let p = [-43.2, 95.2, 5.0]; let q = local(world(p)); assert!((0..3).all(|k| (p[k] - q[k]).abs() < 0.01)); assert!((heading([0.0, -1.0]).to_degrees().rem_euclid(360.0) - 340.0).abs() < 0.01); }
    #[test] fn everybody_has_a_place_and_looks_somewhere() { for v in 0..40 { for n in [true, false] { let l = list(v, n, 8, 10); let mut u = l.clone(); u.sort(); u.dedup(); assert_eq!(u.len(), l.len()); assert!(l.iter().all(|&i| i < PEOPLE)); assert!(HIS.iter().all(|h| !l.contains(&(10 + h)))); } }
        for i in 0..PEOPLE { let (p, l, _) = who(i); assert!(off(p) < 32.0, "{i} {p:?}"); assert!((l[0].hypot(l[1]) - 1.0).abs() < 0.01, "{i}"); for j in 0..i { assert!(gap(p, who(j).0) > 0.55, "{i} {j}"); } }
        let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let known: Vec<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..PEOPLE { for t in 0..12 { assert!(known.contains(&act(i, t)), "{}", act(i, t)); } } }
    #[test] fn the_queue_looks_at_the_hosts() { for i in 2..10 { let (p, l, _) = who(i); let h = who(0).0; let to = [h[0] - p[0], h[1] - p[1]]; assert!(to[0] * l[0] + to[1] * l[1] > 0.0, "{i}"); } let (p, l, _) = who(25); let to = [PHOTO.0[0] - p[0], PHOTO.0[1] - p[1]]; assert!(to[0] * l[0] + to[1] * l[1] > 2.4); assert!(gap(PHOTO.2, LETTERS.0) > 8.5 && gap(PHOTO.2, LETTERS.0) < 9.5); }
    #[test] fn day_and_night() { assert_eq!((dark(12, 0), dark(23, 0), dark(3, 0), dark(7, 0)), (0.0, 1.0, 1.0, 0.0)); let mut last = dark(17, 0); for m in 1..180 { let n = dark(17 + m / 60, m % 60); assert!(n >= last); last = n; } }
    #[test] fn the_light_runs() { let mut seen = [false; 5]; for k in 0..200 { seen[letters(k as f32 * 0.05, true)] = true; } assert_eq!(seen, [false, true, true, true, true]); assert_eq!(letters(9.0, false), 0); assert_eq!((page(0.0), page(4.3), page(16.7), page(16.9)), (0, 1, 3, 0)); for i in 0..LAMPS.len() { for k in 0..100 { let p = lamp(i, k as f32 * 0.13, (k % 10) as f32 * 0.05); assert!(p > 0.0 && p < 5.0, "{i} {p}"); } } }
    #[test] fn the_settings_are_read() { let s = Settings::read("power 300 # strong\nqueue 9\nflame x\nwide 0.2\non no"); assert_eq!((s.power, s.queue, s.flame, s.wide, s.on), (300.0, 8, 1.0, 0.2, false)); assert_eq!(Settings::read(""), Settings::default()); }
}

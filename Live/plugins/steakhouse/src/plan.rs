//! HEADLINER without the game: who is here, who sits where, how the waiters go, where he sits and what he sees, how the lamps and the marquee burn.
pub type V = [f32; 3];
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Chef, Bar, Booth, Chair }
include!("lists.in"); include!("hands.in");
const C: f32 = 0.9396926; const S: f32 = 0.3420201; pub const FLOOR: f32 = 4.47;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The heading of somebody who looks along `l` (x, d).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// What lies to the right of a look.
pub fn right(l: [f32; 2]) -> [f32; 2] { [-l[1], l[0]] }
pub fn go(p: V, l: [f32; 2], ahead: f32, side: f32, up: f32) -> V { let r = right(l); [p[0] + l[0] * ahead + r[0] * side, p[1] + l[1] * ahead + r[1] * side, p[2] + up] }
/// In the room's own frame: u along the hotel, v toward the water.
pub fn room(p: V) -> [f32; 2] { let (x, d) = (p[0] + 57.756, p[1] - 77.191); [0.24597 * x - 0.96928 * d, 0.96928 * x + 0.24597 * d] }
/// How far he is from the room (0 inside); 999 on another floor.
pub fn off(p: V) -> f32 { if !(3.4..=7.0).contains(&p[2]) { return 999.0 } let q = room(p); let front = 5.4; let (a, b) = ((q[0].abs() - 9.95).max(0.0), (q[1] - front).max(-6.8 - q[1]).max(0.0)); a.hypot(b) }
pub fn inside(p: V) -> bool { off(p) <= 0.01 }
pub const MIDDLE: V = [-57.0, 77.4, 6.2]; pub const PIANO: V = [-55.30, 69.80, 4.62]; pub const GRILL: V = [-63.07, 74.14, 5.7];
/// 0 by day, 1 at night, an hour between them.
pub fn dark(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; let up = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0); if t >= 12.0 { up(18.3, 19.3) } else { 1.0 - up(5.2, 6.2) } }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^ h >> 14 }

// ---- the people: 0..2 chefs, 3 the barman, 4 the pianist, 5 the hostess, then the 44 seats, then the ten places to stand
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Chef, Barman, Pianist, Hostess, Sit(Kind), Stand }
pub const STAFF: usize = 6; pub const PEOPLE: usize = STAFF + 44 + 10;
pub fn who(i: usize) -> (V, [f32; 2], Does) { match i { 0..=2 => (CHEFS[i].0, CHEFS[i].1, Does::Chef), 3 => (BARMAN[0].0, BARMAN[0].1, Does::Barman), 4 => (PIANIST[0].0, PIANIST[0].1, Does::Pianist), 5 => (HOST[0].0, HOST[0].1, Does::Hostess), 6..=49 => { let s = SEATS[i - STAFF]; (s.2, s.3, Does::Sit(s.0)) } _ => { let s = STANDING[i - STAFF - 44]; (s.0, s.1, Does::Stand) } } }
pub fn sits(d: Does) -> bool { matches!(d, Does::Sit(_) | Does::Pianist) }
pub fn mine(seat: usize) -> bool { HIS.iter().any(|h| h.0 == seat) }
/// Who is here on this visit: the staff, two tables that are seen from outside, then pairs at the tables and single guests at the bar and at the fire.
pub fn list(visit: u32, guests: usize) -> Vec<usize> {
    let mut v = vec![5, 1, 3, 4, 0, 2]; let mut n = 0; let twos: [[usize; 2]; 9] = [[17, 18], [29, 30], [21, 22], [13, 14], [32, 33], [34, 35], [38, 39], [42, 43], [12, 15]]; let mut order: Vec<usize> = (2..9).collect(); order.sort_by_key(|&k| mix(k as u32 + 3, visit)); let mut lone: Vec<usize> = [0, 1, 4, 5, 6, 7, 10, 11].into_iter().filter(|&s| !mine(s)).collect(); lone.sort_by_key(|&k| mix(k as u32 + 40, visit)); lone.truncate(4);
    let mut pairs: Vec<[usize; 2]> = vec![twos[0], twos[1]]; pairs.extend(order.iter().map(|&k| twos[k])); let mut at_bar = lone.into_iter();
    for (k, p) in pairs.iter().enumerate() { if n + 2 > guests { break } v.extend(p.iter().map(|s| STAFF + s)); n += 2; if k % 2 == 1 { for _ in 0..2 { if n < guests { if let Some(s) = at_bar.next() { v.push(STAFF + s); n += 1; } } } } if k == 3 && n + 2 <= guests { let q = 2 * (visit as usize % 2); v.extend([STAFF + 44 + q, STAFF + 45 + q]); n += 2; } } v
}
pub fn act(i: usize, turn: u32) -> &'static str { let k = i * 5 + turn as usize * 3; match who(i).2 {
    Does::Chef => ["prop_flattopgrill_cook_meat", "prop_flattopgrill_cook_veggies"][k % 2], Does::Barman => "stand_clean_bar", Does::Pianist => "sit_officechair_atdesk_computer", Does::Hostess => "prop_hostessbooth_stand",
    Does::Sit(Kind::Chair) => ["sit_chair_attable_drink", "sit_chair_attable_wait", "sit_chair_attable_drink", "sit_chair_attable_read_menu"][k % 4], Does::Sit(Kind::Booth) => ["sit_chair_attable_drink", "sit_chair_attable_wait", "sit_chair_attable_cellphone", "sit_chair_attable_drink"][k % 4],
    Does::Sit(Kind::Bar) => ["sit_barstool_withback_atbar_drink", "sit_barstool_withback_atbar_drink", "sit_barstool_withback_atbar_cellphone"][k % 3], Does::Sit(Kind::Chef) => ["sit_barstool_withback_atbar_drink", "sit_barstool_withback_atbar_eat_handheldfood"][k % 2], Does::Stand => ["stand_drink", "stand_drink", "stand_wait"][k % 3] } }
pub fn stay(i: usize, turn: u32) -> f32 { let r = (mix(i as u32, turn) % 31) as f32; if i < STAFF { 150.0 + r } else { 65.0 + 2.0 * r } }

// ---- the waiters' ways
/// Where a way comes nearest to a place: which stretch, how far along it (0 to 1), the point, the distance.
pub fn nearest(way: &[V], p: V) -> (usize, f32, V, f32) { let mut best = (0, 0.0, way[0], f32::MAX); for i in 0..way.len() - 1 { let (a, b) = (way[i], way[i + 1]); let (u, v) = (b[0] - a[0], b[1] - a[1]); let l = u * u + v * v; let k = if l < 1e-6 { 0.0 } else { (((p[0] - a[0]) * u + (p[1] - a[1]) * v) / l).clamp(0.0, 1.0) }; let q = [a[0] + u * k, a[1] + v * k, a[2]]; let g = gap(q, p); if g < best.3 - 0.01 { best = (i, k, q, g); } } best }
/// The waiter who serves a seat and the point where he stands for it. None: the seat is served over the counter.
pub fn server(seat: usize) -> Option<(usize, usize, V)> { let s = &SEATS[seat]; if matches!(s.0, Kind::Chef | Kind::Bar) { return None } (0..ROUTES.len()).map(|r| { let n = nearest(ROUTES[r], s.4); (r, n) }).min_by(|a, b| a.1 .3.total_cmp(&b.1 .3)).map(|(r, n)| (r, n.0, n.2)) }

// ---- where he sits, and his pictures of it
#[derive(Clone, Copy, PartialEq, Debug)] pub struct View { pub eye: V, pub aim: V, pub fov: f32 }
pub fn views(seat: usize) -> [View; 3] {
    let (kind, table, c, l, p, _) = SEATS[seat]; let head = go(c, l, 0.12, 0.0, 0.64); let top = View { eye: go(p, l, -0.05, 0.0, 0.90), aim: go(p, l, 0.08, 0.0, 0.0), fov: 52.0 };
    match kind {
        Kind::Booth => { let (e, _) = VIEWS[table]; let m = [(e[0] - p[0]) * 0.92 + p[0], (e[1] - p[1]) * 0.92 + p[1], e[2] + 0.06]; [View { eye: m, aim: [(p[0] + head[0]) / 2.0, (p[1] + head[1]) / 2.0, (p[2] + head[2]) / 2.0 + 0.05], fov: 46.0 }, View { eye: go(p, l, 0.98, 0.42, 0.52), aim: go(c, l, 0.16, 0.0, 0.52), fov: 48.0 }, top] }
        Kind::Chair => [View { eye: go(c, l, -0.38, 0.95, 1.02), aim: go(p, l, 0.02, -0.15, 0.10), fov: 52.0 }, View { eye: go(p, l, 0.98, 0.46, 0.55), aim: go(c, l, 0.16, 0.0, 0.52), fov: 46.0 }, top],
        _ => [View { eye: go(c, l, -1.10, 0.80, 1.02), aim: go(p, l, 0.35, -0.05, 0.15), fov: 52.0 }, View { eye: go(p, l, 0.62, 0.60, 0.50), aim: go(c, l, 0.18, 0.0, 0.52), fov: 52.0 }, top],
    }
}
/// At the piano: beside him, over his shoulder on the keys, from the first table.
pub const AT_PIANO_VIEWS: [View; 3] = [View { eye: [-53.55, 70.95, 6.02], aim: [-55.24, 70.40, 5.52], fov: 46.0 }, View { eye: [-54.42, 71.02, 6.10], aim: [-55.22, 70.12, 5.36], fov: 52.0 }, View { eye: [-52.35, 73.75, 6.20], aim: [-55.30, 70.25, 5.55], fov: 40.0 }];
/// The eye turned about what it looks at (the right stick): so many radians round, so many up.
pub fn turned(v: View, a: [f32; 2]) -> View { let d = [v.eye[0] - v.aim[0], v.eye[1] - v.aim[1], v.eye[2] - v.aim[2]]; let h = d[0].hypot(d[1]).max(0.05); let r = (h * h + d[2] * d[2]).sqrt(); let yaw = d[1].atan2(d[0]) + a[0]; let up = (d[2].atan2(h) + a[1]).clamp(0.05, 1.35); View { eye: [v.aim[0] + r * up.cos() * yaw.cos(), v.aim[1] + r * up.cos() * yaw.sin(), v.aim[2] + r * up.sin()], ..v } }
pub fn between(a: View, b: View, k: f32) -> View { let k = k.clamp(0.0, 1.0); let k = k * k * (3.0 - 2.0 * k); let m = |p: V, q: V| [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k, p[2] + (q[2] - p[2]) * k]; View { eye: m(a.eye, b.eye), aim: m(a.aim, b.aim), fov: a.fov + (b.fov - a.fov) * k } }
/// The place of his plate, of the dessert, of the glass.
pub fn dish_at(seat: usize) -> V { SEATS[seat].4 }
pub fn sweet_at(seat: usize) -> V { let s = &SEATS[seat]; go(s.4, s.3, 0.09, -0.32, -0.010) }
pub fn drink_at(seat: usize) -> V { let s = &SEATS[seat]; go(s.4, s.3, 0.10, 0.275, -0.010) }

// ---- the bad tube of the marquee, the lamps
/// True while the marquee flickers: a pulse of 136 ms, then steady for a third to four fifths of a second; every ninth time it rests for some seconds.
pub fn flicker(t: f32) -> bool { let (mut at, mut k) = ((t / 30.0).floor() * 30.0, (t / 30.0) as u32 * 64); loop { let hold = if mix(k, 7) % 9 < 2 { 3.2 } else { 0.327 + (mix(k, 3) % 501) as f32 / 1000.0 }; if t < at + hold { return false } at += hold; if t < at + 0.136 { return true } at += 0.136; k += 1; } }
/// The light of a candle on the faces round its table.
pub fn candle(i: usize, t: f32) -> f32 { let a = i as f32 * 2.4; 1.0 + 0.10 * (t * 5.1 + a).sin() + 0.07 * (t * 11.3 + a * 1.7).sin() }
pub fn lamp(i: usize, t: f32, tube: bool) -> f32 { let (name, at, _, _, p) = LAMPS[i]; match name { "Hearth" => p * (1.0 + 0.15 * (t * 8.3 + at[1]).sin() + 0.10 * (t * 13.9 + at[0]).sin() + 0.06 * (t * 21.7).sin()), "Marquee" => if tube { p * 0.35 } else { p }, _ => p } }

#[derive(Clone, PartialEq, Debug)] pub struct Settings { pub on: bool, pub lamps: f32, pub power: f32, pub power_day: f32, pub night: usize, pub day: usize, pub waiters: usize, pub flame: f32, pub wide: f32, pub candle: f32, pub glow: f32, pub table: f32, pub music: f32, pub sound: f32, pub say: bool,
    /** how he sits: higher, further forward (m), at a table and on a stool */ pub sit: [f32; 2], pub stool: [f32; 2], /** how the guests sit */ pub chair: [f32; 2], pub booth: [f32; 2], pub bar: [f32; 2],
    /** a thing in his hand: ahead, aside, up (m), then turned (degrees) */ pub fork: [f32; 6], pub sticks: [f32; 6], pub burger: [f32; 6], pub glass: [f32; 6], pub menu: [f32; 6], pub tray: [f32; 6], pub todo: String }
impl Default for Settings { fn default() -> Self { Settings { on: true, lamps: 1.0, power: 80.0, power_day: 140.0, night: 14, day: 7, waiters: 3, flame: 0.42, wide: 0.22, candle: 0.10, glow: 1.3, table: 2.2, music: 0.9, sound: 1.0, say: false, sit: [0.03, -0.05], stool: [0.0, 0.0], chair: [0.0, 0.0], booth: [0.0, 0.0], bar: [0.0, 0.0],
    fork: [0.0; 6], sticks: [0.0; 6], burger: [0.0; 6], glass: [0.0; 6], menu: [0.0; 6], tray: [0.10, 0.02, 0.08, 0.0, 90.0, 0.0], todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(' ') else { continue }; let v = v.trim(); let q: Vec<f32> = v.split_whitespace().map_while(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).collect(); let n = q.first().copied(); let two = |o: &mut [f32; 2]| if q.len() >= 2 { *o = [q[0].clamp(-0.8, 0.8), q[1].clamp(-0.8, 0.8)]; }; let six = |o: &mut [f32; 6]| if q.len() >= 6 { o.copy_from_slice(&q[..6]); };
        match (k, n) { ("on", _) => s.on = !matches!(v, "0" | "no" | "off"), ("say", _) => s.say = matches!(v, "1" | "yes" | "on"), ("do", _) => s.todo = v.into(), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 4.0), ("power", Some(n)) => s.power = n.clamp(0.0, 40000.0), ("power_day", Some(n)) => s.power_day = n.clamp(0.0, 40000.0), ("night", Some(n)) => s.night = n.clamp(0.0, 24.0) as usize, ("day", Some(n)) => s.day = n.clamp(0.0, 24.0) as usize, ("waiters", Some(n)) => s.waiters = n.clamp(0.0, 3.0) as usize,
            ("flame", Some(n)) => s.flame = n.clamp(0.0, 4.0), ("wide", Some(n)) => s.wide = n.clamp(0.0, 1.0), ("candle", Some(n)) => s.candle = n.clamp(0.0, 1.0), ("glow", Some(n)) => s.glow = n.clamp(0.0, 8.0), ("table", Some(n)) => s.table = n.clamp(0.0, 8.0), ("music", Some(n)) => s.music = n.clamp(0.0, 1.0), ("sound", Some(n)) => s.sound = n.clamp(0.0, 1.0), ("sit", _) => two(&mut s.sit), ("stool", _) => two(&mut s.stool), ("chair", _) => two(&mut s.chair), ("booth", _) => two(&mut s.booth), ("bar", _) => two(&mut s.bar),
            ("fork", _) => six(&mut s.fork), ("sticks", _) => six(&mut s.sticks), ("burger", _) => six(&mut s.burger), ("glass", _) => six(&mut s.glass), ("menu", _) => six(&mut s.menu), ("tray", _) => six(&mut s.tray), _ => {} } } s } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn the_room() { let q = local(world([-57.0, 77.0, 5.0])); assert!((q[0] + 57.0).abs() < 0.01 && (q[1] - 77.0).abs() < 0.01); for s in &SEATS { assert!(inside(s.2), "{:?} {:?}", s.2, room(s.2)); assert!((s.3[0].hypot(s.3[1]) - 1.0).abs() < 0.01); } for r in ROUTES { for p in r { assert!(inside(*p), "{p:?} {:?}", room(*p)); } } assert!(!inside([-49.0, 76.0, 4.45])); assert!(off([-46.0, 78.0, 4.45]) > 3.0 && off([-46.0, 78.0, 4.45]) < 12.0); assert_eq!(off([-57.0, 77.0, 12.0]), 999.0); let (p, l, _) = who(5); assert!(l[0] * (-46.0 - p[0]) > 0.0); }
    #[test] fn the_guests_leave_his_places_free() { for v in 0..60 { for n in [0, 3, 7, 14, 20] { let l = list(v, n); let mut u = l.clone(); u.sort(); u.dedup(); assert_eq!(u.len(), l.len(), "{v} {n} {l:?}"); assert!(l.len() <= STAFF + n && l.len() + 3 >= STAFF + n, "{} {n}", l.len()); for i in l { assert!(i < PEOPLE); if (STAFF..STAFF + 44).contains(&i) { assert!(!mine(i - STAFF), "{i}"); } } } }
        let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let known: Vec<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..PEOPLE { for t in 0..12 { assert!(known.contains(&act(i, t)), "{}", act(i, t)); } } }
    #[test] fn somebody_brings_it() { for (s, _) in HIS { match server(s) { Some((r, _, p)) => { let g = gap(p, SEATS[s].4); println!("seat {s}: waiter {r}, stands {g:.2} m from the plate at {:.2} {:.2}, {:.2} m from his seat", p[0], p[1], gap(p, SEATS[s].2)); assert!((0.55..2.0).contains(&g), "{s} {g}"); assert!(gap(p, SEATS[s].2) > 0.6); } None => assert!(matches!(SEATS[s].0, Kind::Bar | Kind::Chef)) } } }
    #[test] fn his_pictures() { for (s, _) in HIS { for (k, v) in views(s).iter().enumerate() { assert!((0.5..2.6).contains(&gap(v.eye, SEATS[s].4)) || k == 2, "{s} {k} {}", gap(v.eye, SEATS[s].4)); assert!(v.eye[2] > 5.6 && v.eye[2] < 7.2); let q = room(v.eye); println!("seat {s} view {k}: eye {:.2} {:.2} {:.2}, in the room {:.1} {:.1}", v.eye[0], v.eye[1], v.eye[2], q[0], q[1]); } let v = views(s)[0]; let w = turned(v, [0.0, 0.0]); assert!((0..3).all(|k| (w.eye[k] - v.eye[k]).abs() < 0.02), "{s}"); let w = turned(v, [1.0, 0.3]); assert!((0..3).map(|k| (w.eye[k] - w.aim[k]).powi(2)).sum::<f32>().sqrt() > 0.5); } let v = views(24); assert_eq!(between(v[0], v[1], 0.0), v[0]); assert!((between(v[0], v[1], 1.0).eye[0] - v[1].eye[0]).abs() < 1e-4); }
    #[test] fn the_tube() { let n = (0..60000).filter(|&k| flicker(k as f32 * 0.005)).count() as f32 / 60000.0; assert!((0.05..0.25).contains(&n), "{n}"); for i in 0..LAMPS.len() { for k in 0..60 { assert!(lamp(i, k as f32 * 0.21, k % 2 == 0) > 0.0); } } }
    #[test] fn the_settings_are_read() { let s = Settings::read("power 90 # x\nfork 0 0.01 0 10 20 30\nnight 99\nsit 0.05\nsit 0.05 -0.1\ndo sit 36\non no"); assert_eq!((s.power, s.night, s.sit, s.on), (90.0, 24, [0.05, -0.1], false)); assert_eq!(s.fork, [0.0, 0.01, 0.0, 10.0, 20.0, 30.0]); assert_eq!(s.todo, "sit 36"); assert_eq!(Settings::read(""), Settings::default()); }
}

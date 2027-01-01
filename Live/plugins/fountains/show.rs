//! The water show on the lagoon and the small jets of the gate signs: where the nozzles are, how high each one stands at any moment of the
//! programme, what light falls on it, when it plays. No game in here.
//! Seen live on 22 Dec 2026: the game's own "ent_amb_fountain_jet" rises about 14 m times the size times the square of its "pressure".
/// Site metres: x, d, height above sea.
pub type V = [f32; 3];
pub const WATER: f32 = 4.30;
/// The bow of the lagoon follows a circle about this point; the row of jets keeps clear of the cabanas on the outer shore and the bank inside.
pub const HUB: [f32; 2] = [29.4, 94.3];
pub const REACH: f32 = 57.0;
pub const ROW: usize = 20; pub const RING: usize = 8; pub const JETS: usize = ROW + RING + 1;
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Kind { Row, Ring, Tall }
/// One nozzle: its place, its size (a wide one with the tap a little closed throws a fuller jet of the same height), and u from -1 (the hotel's side) to 1 (the casino's side) along the row.
#[derive(Clone, Copy, Debug)] pub struct Nozzle { pub kind: Kind, pub at: V, pub u: f32, pub size: f32, pub nr: usize, pub tap: f32 }
pub fn nozzle(i: usize) -> Nozzle {
    if i < ROW {
        let k = if i < ROW / 2 { i as f32 - 10.0 } else { i as f32 - 9.0 }; let a = (k * 4.0).to_radians();       // the place in the middle belongs to the tall one
        Nozzle { kind: Kind::Row, at: [HUB[0] + REACH * a.sin(), HUB[1] + REACH * a.cos(), WATER], u: k / 10.0, size: 2.5, nr: i, tap: 0.82 }
    } else if i < ROW + RING {
        let a = (i - ROW) as f32 / RING as f32 * std::f32::consts::TAU + 0.39;
        Nozzle { kind: Kind::Ring, at: [HUB[0] + 6.5 * a.cos(), HUB[1] + REACH + 7.0 + 5.0 * a.sin(), WATER], u: 0.13 * a.cos(), size: 1.9, nr: i - ROW, tap: 0.83 }
    } else { Nozzle { kind: Kind::Tall, at: [HUB[0], HUB[1] + REACH + 7.0, WATER], u: 0.0, size: 3.4, nr: 0, tap: 0.82 } }
}
/// The gate signs' basins: five thin jets each, below the letters. Local x along the sign, y towards the street, z.
pub const GATES: [V; 2] = [[-77.7, -87.0, 3.8375], [-55.1, -87.0, 3.6387]];
pub const THIN: usize = 5; pub const GATE_JETS: usize = 2 * THIN;
pub fn thin(i: usize) -> V { let (g, k) = (GATES[i / THIN], (i % THIN) as f32 - 2.0); let u = k * 1.0; [g[0] + u, g[1] - (0.72 - 0.035 * k * k), g[2] + 0.62] }

pub const LENGTH: f32 = 104.0;
fn ease(a: f32, b: f32, t: f32) -> f32 { let x = ((t - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn swell(x: f32) -> f32 { 0.5 + 0.5 * (x * std::f32::consts::TAU).sin() }
fn bell(x: f32) -> f32 { (-x * x).exp() }
/// Between shows the lagoon breathes: a low row, the tall one in the middle a little higher.
pub fn idle(n: &Nozzle, t: f32) -> f32 {
    match n.kind { Kind::Row => 0.29 + 0.07 * swell(t * 0.09 + n.u * 0.9), Kind::Ring => 0.33 + 0.04 * swell(t * 0.13 + n.nr as f32 * 0.125), Kind::Tall => 0.44 + 0.07 * swell(t * 0.07) }
}
const BEAT: f32 = 1.3;
/// The movements of the programme one after the other: (begins at, what every nozzle does then).
const PARTS: [(f32, fn(&Nozzle, f32) -> f32); 9] = [(0.0, hush), (6.0, dawn), (22.0, waves), (39.0, meeting), (53.0, answers), (66.0, crown), (78.0, volley), (86.0, finale), (96.0, fall)];
fn hush(n: &Nozzle, _: f32) -> f32 { if n.kind == Kind::Tall { 0.16 } else { 0.08 } }
fn dawn(n: &Nozzle, s: f32) -> f32 {
    match n.kind { Kind::Tall => mix(0.16, 0.80, ease(0.0, 6.0, s)), Kind::Ring => mix(0.08, 0.62, ease(3.5, 7.0, s)), Kind::Row => mix(0.08, 0.58 - 0.12 * n.u.abs(), ease(5.0 + 7.0 * n.u.abs(), 7.5 + 7.0 * n.u.abs(), s)) }
}
fn waves(n: &Nozzle, s: f32) -> f32 {
    match n.kind { Kind::Row => 0.34 + 0.44 * swell(n.u * 1.1 - s * 0.26), Kind::Ring => 0.42 + 0.24 * swell(n.nr as f32 / 8.0 - s * 0.35), Kind::Tall => 0.70 + 0.08 * swell(s * 0.26) }
}
/// Two waves start at the ends and meet in the middle, where the tall one answers.
fn meeting(n: &Nozzle, s: f32) -> f32 {
    let far = 1.05 - (s / 3.5).fract() * 1.35;
    match n.kind { Kind::Row => 0.26 + 0.62 * bell((n.u.abs() - far) / 0.17), Kind::Ring => 0.34 + 0.40 * bell((far + 0.02) / 0.16), Kind::Tall => 0.46 + 0.54 * bell((far + 0.10) / 0.18) }
}
fn answers(n: &Nozzle, s: f32) -> f32 {
    let on = ((s / BEAT) as usize + n.nr) % 2 == 0;
    match n.kind { Kind::Row => if on { 0.74 } else { 0.30 }, Kind::Ring => if on { 0.34 } else { 0.70 }, Kind::Tall => 0.66 }
}
fn crown(n: &Nozzle, s: f32) -> f32 {
    let b = 0.82 + 0.18 * swell(s * 0.30 - 0.25);
    match n.kind { Kind::Row => (0.34 + 0.52 * (1.0 - n.u.abs()).powf(0.8)) * b, Kind::Ring => 0.62 * b, Kind::Tall => 0.92 * b }
}
/// Shots run through the row, faster and faster.
fn volley(n: &Nozzle, s: f32) -> f32 {
    let run = (s * (0.55 + 0.05 * s)).fract() * 2.6 - 1.3;
    match n.kind { Kind::Row => 0.28 + 0.66 * bell((n.u - run) / 0.20), Kind::Ring => 0.50, Kind::Tall => 0.55 + 0.03 * s }
}
fn finale(n: &Nozzle, s: f32) -> f32 {
    match n.kind { Kind::Row => mix(0.60, 1.0, ease(2.6 * n.u.abs(), 1.4 + 2.6 * n.u.abs(), s)), Kind::Ring => mix(0.5, 1.0, ease(0.0, 1.5, s)), Kind::Tall => mix(0.79, 1.0, ease(0.0, 1.2, s)) }
}
fn fall(n: &Nozzle, s: f32) -> f32 { mix(0.10, 0.30, ease(3.0, 8.0, s)) * if n.kind == Kind::Tall { 1.5 } else { 1.0 } }
/// The pressure a nozzle should have at a moment of the show.
pub fn show(n: &Nozzle, t: f32) -> f32 { let k = PARTS.iter().rposition(|p| t >= p.0).unwrap_or(0); PARTS[k].1(n, t - PARTS[k].0).clamp(0.0, 1.0) }
pub fn movement(t: f32) -> usize { PARTS.iter().rposition(|p| t >= p.0).unwrap_or(0) }

/// Water has weight: pressure comes fast and goes a little slower.
pub fn follow(now: f32, want: f32, dt: f32) -> f32 { let d = want - now; now + d.clamp(-1.5 * dt, 2.6 * dt) }

pub type Rgb = [u8; 3];
const AMBER: [f32; 3] = [255.0, 140.0, 46.0]; const PEARL: [f32; 3] = [255.0, 214.0, 196.0]; const MAGENTA: [f32; 3] = [255.0, 18.0, 140.0]; const VIOLET: [f32; 3] = [116.0, 26.0, 255.0]; const INDIGO: [f32; 3] = [36.0, 34.0, 255.0]; const PINK: [f32; 3] = [255.0, 60.0, 120.0];
fn blend(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { let k = k.clamp(0.0, 1.0); [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)] }
/// The light at the foot of a jet: its colour, and how much of it (0 to 1). `t`: None between the shows.
pub fn light(n: &Nozzle, t: Option<f32>, clock: f32, pressure: f32) -> (Rgb, f32) {
    let (c, k) = match t {
        None => (blend(VIOLET, PINK, swell(clock * 0.05 + n.u * 0.4)), 0.55),
        Some(t) => { let p = movement(t); let s = t - PARTS[p].0; match p {
            0 => (INDIGO, 0.35), 1 => (blend(INDIGO, AMBER, ease(1.0, 8.0, s)), 0.9),
            2 => (blend(MAGENTA, VIOLET, swell(n.u * 0.8 - s * 0.13)), 1.0), 3 => (blend(INDIGO, PINK, ((pressure - 0.3) / 0.45).clamp(0.0, 1.0)), 1.0),
            4 => (if ((s / BEAT) as usize + n.nr) % 2 == 0 { MAGENTA } else { AMBER }, 1.0), 5 => (blend(AMBER, PEARL, 1.0 - n.u.abs()), 1.0),
            6 => (blend(VIOLET, PEARL, ((pressure - 0.3) / 0.4).clamp(0.0, 1.0)), 1.0), 7 => (blend(PEARL, AMBER, swell(s * 0.35 + n.u.abs() * 0.5)), 1.15), _ => (blend(AMBER, VIOLET, ease(0.0, 6.0, s)), 0.6) } }
    };
    ([c[0] as u8, c[1] as u8, c[2] as u8], k * (0.25 + 0.75 * pressure.min(1.0)))
}
/// Every second nozzle of the row, two of the ring and the tall one carry a light.
pub fn lit(i: usize) -> bool { let n = nozzle(i); match n.kind { Kind::Row => n.nr % 2 == 0, Kind::Ring => n.nr % 4 == 1, Kind::Tall => true } }

/// How loud the water is, 0 to 1: the mean of what the nozzles throw.
pub fn roar(p: &[f32]) -> f32 { if p.is_empty() { 0.0 } else { (p.iter().map(|v| v * v).sum::<f32>() / p.len() as f32).min(1.0) } }

/// When it plays by itself, and when somebody asked for it.
#[derive(Clone, Debug)] pub struct Watch { pub hours: Vec<u32>, last: Option<u32>, pub since: Option<f32> }
impl Watch {
    pub fn new(hours: &[u32]) -> Watch { Watch { hours: hours.to_vec(), last: None, since: None } }
    /// One picture later: the time of the show, None between the shows. A new hour starts it once; coming in the middle of an hour does not.
    pub fn step(&mut self, hour: u32, dt: f32) -> Option<f32> {
        if let Some(s) = &mut self.since { *s += dt; if *s >= LENGTH { self.since = None; } }
        else if self.last.is_some_and(|l| l != hour) && self.hours.contains(&hour) { self.since = Some(0.0); }
        self.last = Some(hour); self.since
    }
    pub fn ask(&mut self) { if self.since.is_none() { self.since = Some(0.0); } }
}
/// Dark enough for the lights (0 to 1).
pub fn dark(hour: u32, minute: u32) -> f32 { let h = hour as f32 + minute as f32 / 60.0; if h >= 12.0 { ease(18.3, 19.5, h) } else { 1.0 - ease(5.6, 6.8, h) } }

pub fn gap(a: V, b: V) -> f32 { ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() }
/// How much of the water's voice reaches him: all of it outdoors, a quarter before the house, nothing in its halls, a little behind the glass of the penthouse. Until 31 December 2026
/// the roar of a show was as loud at the blackjack tables as on the pool deck (a recording of the casino floor without its music was mostly fountain).
pub fn through(p: V) -> f32 {
    const ROOMS: [([f32; 6], f32); 6] = [([-20.0, 112.5, -22.0, 30.0, 1.5, 19.0], 0.0), ([-67.5, -55.4, 88.5, 110.6, 4.0, 11.5], 0.0), ([-67.5, -55.4, 88.5, 110.6, 25.8, 30.4], 0.18), ([-43.0, -13.0, 195.0, 229.5, 3.8, 10.5], 0.0), ([-75.0, -45.0, 60.0, 135.0, 11.5, 25.8], 0.10), ([-76.0, -44.0, -40.0, -6.0, 1.5, 9.0], 0.1)];
    ROOMS.iter().find(|r| (0..3).all(|k| p[k] >= r.0[2 * k] && p[k] <= r.0[2 * k + 1])).map_or(if p[1] < -22.0 { 0.25 } else { 1.0 }, |r| r.1)
}
/// Two places to start it from: the rail of the penthouse terrace before the glass doors, and the bank of the lagoon in the middle of the bow.
pub fn at_start(p: V) -> bool {
    (-55.6..-53.0).contains(&p[0]) && (94.2..96.3).contains(&p[1]) && (p[2] - 26.79).abs() < 1.5 || { let (x, d) = (p[0] - HUB[0], p[1] - HUB[1]); let r = (x * x + d * d).sqrt(); d > 0.0 && x.abs() < 5.0 && (38.6..43.5).contains(&r) && (p[2] - 4.6).abs() < 1.6 }
}

/// LegendaryFountains68.txt: a word and its numbers on each line; what is wrong or missing keeps its value.
#[derive(Clone, Debug, PartialEq)] pub struct Settings { pub strength: f32, pub light: f32, pub range: f32, pub volume: f32, pub gate: f32, pub reach: f32, pub now: u32, pub hours: Vec<u32> }
impl Default for Settings { fn default() -> Self { Settings { strength: 1.0, light: 400.0, range: 45.0, volume: 0.55, gate: 0.56, reach: 330.0, now: 0, hours: vec![12, 15, 18, 20, 22, 0, 2] } } }
impl Settings {
    pub fn read(text: &str) -> Settings {
        let mut s = Settings::default();
        for l in text.lines() { let l = l.split('#').next().unwrap_or(""); let mut w = l.split_whitespace(); let Some(k) = w.next() else { continue }; let v: Vec<f32> = w.filter_map(|x| x.parse().ok()).filter(|x: &f32| x.is_finite()).collect(); let Some(&a) = v.first() else { continue };
            match k { "strength" => s.strength = a.clamp(0.0, 1.0), "light" => s.light = a.clamp(0.0, 20000.0), "range" => s.range = a.clamp(1.0, 200.0), "volume" => s.volume = a.clamp(0.0, 1.0), "gate" => s.gate = a.clamp(0.0, 1.0), "reach" => s.reach = a.clamp(50.0, 600.0), "now" => s.now = a.max(0.0) as u32,
                "hours" => s.hours = v.iter().filter(|h| (0.0..24.0).contains(*h)).map(|h| *h as u32).collect(), _ => {} }
        }
        s
    }
}

//! The Reserve without the game: where things and people are, how the round door moves, what it costs to be seen, what fits in a bag.
use crate::setup::{Edge, Setup};
pub type V = [f32; 3];
include!("lists.in"); include!("annex.in");
const C: f32 = 0.9396926; const S: f32 = 0.3420201; pub const FLOOR: f32 = 4.45;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The heading of somebody who looks along `l` (x, d).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
pub fn right(l: [f32; 2]) -> [f32; 2] { [-l[1], l[0]] }
pub fn go(p: V, l: [f32; 2], ahead: f32, side: f32, up: f32) -> V { let r = right(l); [p[0] + l[0] * ahead + r[0] * side, p[1] + l[1] * ahead + r[1] * side, p[2] + up] }
pub fn ease(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
/// He is on the vault's level (the empty level under the casino, with some air round it).
pub fn below(p: V) -> bool { (3.6..6.4).contains(&p[2]) && (52.0..94.0).contains(&p[0]) && (0.0..31.0).contains(&p[1]) || annex(p) }

// ---- the long way in (HEIST-98): a planning room under the casino's front, the plant room beside it, and a gallery to the corridor of the vault
pub fn annex(p: V) -> bool { (3.6..6.4).contains(&p[2]) && (71.6..80.2).contains(&p[0]) && (-11.2..11.5).contains(&p[1]) }
pub fn office(p: V) -> bool { annex(p) && p[0] > 74.9 && (-7.1..1.1).contains(&p[1]) }
/// Where he comes in, the bench with the gear and the masks over it, the table with the model of the house, the pad beside the grille, the plant door.
pub const OFFICE: (V, [f32; 2]) = ([75.75, -5.00, FLOOR + 0.02], [1.0, 0.0]); pub const BENCH: V = [76.95, -5.62, FLOOR]; pub const TABLE: V = [76.88, -4.62, FLOOR]; pub const PAD: V = [72.78, 1.20, FLOOR]; pub const HATCH: V = [73.20, -9.50, FLOOR];
/// The porter goes to and fro between the plant door and the duct; he looks at the wall for a while at each end.
pub const PORTER: [V; 2] = [[73.20, -9.20, FLOOR], [73.20, -2.95, FLOOR]];
/// The three beams of the gallery burn for so long, then they are out until the next turn (seconds); how far down the gallery each hangs, and how high.
pub const RAY_TURN: f32 = 6.5; pub const RAY_ON: f32 = 4.15; pub const RAY: [(f32, f32); 3] = [(4.30, 4.69), (4.93, 5.33), (5.60, 5.75)];
pub fn rays(t: f32) -> bool { t.rem_euclid(RAY_TURN) < RAY_ON }
pub fn ray(man: V, low: bool, t: f32) -> bool { let top = man[2] + if low { 1.10 } else { 1.78 }; rays(t) && annex(man) && RAY.iter().any(|r| (man[1] - r.0).abs() < 0.24 && r.1 < top) }
/// The cameras under the ceiling of the gallery: place, which way it looks at rest (degrees of the site, 0 = -d), how far it swings, how long a swing takes, where in it it begins.
pub const SPIES: [(V, f32, f32, f32, f32); 2] = [([73.537, -2.510, 6.474], -10.0, 36.0, 9.0, 0.30), ([72.970, 10.696, 6.474], 4.0, 42.0, 7.5, 0.41)];
pub fn eye(i: usize, t: f32) -> f32 { let e = SPIES[i]; e.1 + e.2 * ((t / e.3 + e.4) * std::f32::consts::TAU).sin() }
/// How fast a camera makes him out (by the second).
pub fn watched_by(i: usize, t: f32, man: V, low: bool) -> f32 { let (at, a) = (SPIES[i].0, eye(i, t).to_radians()); let g = gap(at, man); if g < 1.3 || g > if low { 5.2 } else { 8.5 } { return 0.0 } let look = [a.sin(), -a.cos()]; if ((man[0] - at[0]) * look[0] + (man[1] - at[1]) * look[1]) / g < 0.883 || !clear([at[0], at[1], 0.0], man, true) { return 0.0 } 0.95 - 0.045 * g }
pub const JAMS: u8 = 2; pub const JAM: f32 = 9.0;
/// The other way through the round door: the drill needs so many seconds, in pieces if need be, and the beams inside burn on. Where it stands, where he sets it up; and whether a guard sees it.
pub const BORE_AT: (V, [f32; 2]) = ([85.00, 15.98, FLOOR + 0.012], [0.0, 1.0]); pub const BORE_BY: V = [84.20, 15.50, FLOOR]; pub const BORE: f32 = 24.0;
pub fn finds(guard: V, look: [f32; 2]) -> bool { let at = BORE_AT.0; let g = gap(guard, at); g < 8.0 && (g < 1.5 || ((at[0] - guard[0]) * look[0] + (at[1] - guard[1]) * look[1]) / g > 0.34) && clear([guard[0], guard[1], 0.0], [at[0], at[1] - 0.4, 0.0], true) }
// ---- the getaway (the owner's wish of 24 Dec 2026): out with the bag to a car behind the wall or up to the helicopter; the police come after him; the buyer
// waits on a private airfield a mile to the west and does not show himself before nobody is after him any more
/// Where the ladder ends on the roof, beside the helicopter's pad; where he comes out behind the wall, and the car there with its nose to the street.
pub const ROOF: (V, [f32; 2]) = ([65.25, 21.80, 20.47], [0.0, -1.0]); pub const PAD_ROOF: V = [69.50, 5.50, 21.00];
pub const YARD: (V, [f32; 2]) = ([80.20, -16.30, 1.95], [0.6, -0.8]); pub const CAR: (V, [f32; 2]) = ([84.40, -21.40, 1.95], [1.0, 0.0]);
/// On the way between the hangar and the runway: the man who buys it, and his car behind him with the lamps on.
pub const BUYER: (V, [f32; 2]) = ([-1458.30, 320.20, 27.87], [0.900, -0.436]); pub const HIS: (V, [f32; 2]) = ([-1462.80, 324.60, 27.76], [0.900, -0.436]);
/// Two red lamps where the way meets the runway: seen from the air.
pub const FLARES: [V; 4] = [[-1444.0, 308.6, 28.45], [-1441.6, 316.6, 28.42], [-1452.6, 325.6, 28.05], [-1455.4, 315.4, 28.10]];
/// The way over the airfield pays twice what the lift pays.
pub fn fence(value: u64) -> u64 { value / 500 * 100 }
/// How badly they want him: when nobody has noticed anything, and when the alarm went.
pub fn stars(loud: bool) -> u64 { if loud { 4 } else { 2 } }
/// Whoever comes out of the vent and was never seen leaves an empty case behind that is found in the morning.
pub fn stars_vent(loud: bool) -> u64 { if loud { 4 } else { 0 } }
/// How long the buyer waits.
pub const WAITS: f32 = 1500.0;
/// The bag on its way.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Away { pub worth: u64, pub t: f32, pub hot: bool, pub cold: f32, pub ever: bool, pub air: bool }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Turn { Hot, Lost, Late }
impl Away {
    pub fn new(worth: u64, air: bool) -> Away { Away { worth, t: 0.0, hot: false, cold: 0.0, ever: false, air } }
    /// A step on the way: `wanted` is how much the police want him now.
    pub fn step(&mut self, dt: f32, wanted: i32) -> Option<Turn> {
        self.t += dt; if self.t > WAITS && !self.hot { return Some(Turn::Late) }
        if wanted > 0 { self.cold = 0.0; self.ever = true; let new = !self.hot; self.hot = true; return new.then_some(Turn::Hot) }
        self.cold += dt; if self.hot && self.cold > 3.0 { self.hot = false; return Some(Turn::Lost) } None
    }
    /// The buyer comes: nobody is after him, and it is not only that they have not begun yet.
    pub fn deal(&self) -> bool { !self.hot && (self.ever || self.t > 15.0) }
}
/// A distance as he reads it.
pub fn miles(m: f32) -> String { let ft = m * 3.28084; if ft < 1000.0 { format!("{:.0} ft", (ft / 50.0).round() * 50.0) } else { format!("{:.1} mi", (m / 1609.344).max(0.2)) } }
/// What the crew keeps under the casino, kept in a file of its own: (jobs, dollars, the stone)
#[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Stash { pub jobs: u32, pub total: u64, pub stone: bool, /** what is prepared for the next night (setup.rs) */ pub setup: Setup }
impl Stash { pub fn read(t: &str) -> Stash { let mut s = Stash::default(); for l in t.lines() { let w: Vec<&str> = l.split_whitespace().collect(); match (w.first(), w.get(1)) { (Some(&"jobs"), Some(n)) => s.jobs = n.parse().unwrap_or(0), (Some(&"total"), Some(n)) => s.total = n.parse().unwrap_or(0), (Some(&"stone"), Some(n)) => s.stone = *n == "yes", _ => s.setup.line(&w) } } s }
    pub fn text(&self) -> String { format!("# What the crew has brought home from The Reserve.\njobs {}\ntotal {}\nstone {}\n{}", self.jobs, self.total, if self.stone { "yes" } else { "no" }, self.setup.text()) }
    /// Layers on the trolley (0 to 4) and on the skid (0 to 3).
    pub fn cart(&self) -> usize { match self.total { 0 => 0, 1..=499_999 => 1, 500_000..=1_499_999 => 2, 1_500_000..=3_999_999 => 3, _ => 4 } } pub fn skid(&self) -> usize { (self.jobs as usize).min(3) } }

// ---- the round door: first the wheel turns once and the bolts are drawn, then the leaf swings with everything on it
pub const DRAW: f32 = 1.3; pub const SWING: f32 = 2.6; pub const DOOR_TIME: f32 = DRAW + SWING;
/// Where part `i` of the door is after `t` seconds of opening: its place, its turn against the closed door (site, radians), and how far the wheel has gone round.
pub fn door(i: usize, t: f32) -> (V, f32, f32) {
    let (_, shut, drawn) = DOOR[i]; let k = ease(t / DRAW); let p = [shut[0] + (drawn[0] - shut[0]) * k, shut[1] + (drawn[1] - shut[1]) * k, shut[2] + (drawn[2] - shut[2]) * k];
    let s = ((t - DRAW) / SWING).clamp(0.0, 1.0); let a = -std::f32::consts::FRAC_PI_2 * (s * s * s * (s * (6.0 * s - 15.0) + 10.0)); let (u, v) = (p[0] - HINGE[0], p[1] - HINGE[1]); let (sn, cs) = a.sin_cos();
    ([HINGE[0] + u * cs - v * sn, HINGE[1] + u * sn + v * cs, p[2]], a, if i == 2 { std::f32::consts::TAU * k } else { 0.0 })
}
/// The game counts a turn the other way round than the site's plan, and the site lies 20 degrees off north.
pub fn turn(site: f32) -> f32 { -20f32.to_radians() - site }

// ---- who is down here
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Guard, Clerk }
/// Those who stay at one place: the guard at the lift, at the count room, two before the vault, and three who count.
pub const STAFF: [(V, [f32; 2], Does); 7] = [(GUARDS[0].0, GUARDS[0].1, Does::Guard), (GUARDS[1].0, GUARDS[1].1, Does::Guard), (GUARDS[2].0, GUARDS[2].1, Does::Guard), (GUARDS[3].0, GUARDS[3].1, Does::Guard),
    ([69.25, 18.66, FLOOR], [0.0, -1.0], Does::Clerk), ([74.10, 18.66, FLOOR], [0.0, -1.0], Does::Clerk), ([71.60, 20.78, FLOOR], [0.0, 1.0], Does::Clerk)];
/// On the night of the job only the man at the lift and the two who walk are on duty, and the clerks have gone home.
pub const NIGHT: [usize; 1] = [0];
pub const WAYS: [&[V]; 2] = [&ROUND_CASH_TRANSFER, &ROUND_THRESHOLD];
/// The man at the lift goes to and fro there and looks at the wall for a while at each end: behind his back is the way in.
pub const LANDING: [V; 2] = [[60.05, 10.25, FLOOR], [60.05, 15.55, FLOOR]];
pub const LIFT: (V, [f32; 2]) = ([55.60, 12.70, FLOOR], [1.0, 0.0]); pub const LOCKERS: V = [57.30, 11.40, FLOOR]; pub const KEYPAD: V = [86.366, 16.10, FLOOR]; pub const TERMINAL: V = [88.43, 16.10, FLOOR];
/// The staff door beside the cashier upstairs: where it stands (its turn is 90 degrees), and where one comes out of it.
pub const UPSTAIRS: (V, V, [f32; 2]) = ([107.36, 17.95, 7.03], [106.05, 17.95, 7.03], [-1.0, 0.0]);
pub fn above(p: V) -> bool { (6.4..10.5).contains(&p[2]) && (58.0..109.0).contains(&p[0]) && (-11.5..34.5).contains(&p[1]) }
/// Ten cents on the dollar, in whole hundreds.
pub fn buyer(value: u64) -> u64 { value / 1000 * 100 }
/// The guards need a while to count everything again (seconds).
pub const REST: f32 = 1200.0;
pub fn act(i: usize, turn: u32) -> &'static str { match STAFF[i].2 { Does::Guard => ["stand_guard_unarmed", "stand_guard_unarmed", "stand_police_guard"][(i + turn as usize) % 3], Does::Clerk => "stand_clean_bar" } }

// ---- being seen
fn cuts(a: [f32; 2], b: [f32; 2], r: &[f32; 4]) -> bool { let (mut t0, mut t1) = (0.0f32, 1.0f32); for k in 0..2 { let (p, d, lo, hi) = (a[k], b[k] - a[k], r[2 * k], r[2 * k + 1]); if d.abs() < 1e-6 { if p <= lo || p >= hi { return false } continue } let (u, v) = ((lo - p) / d, (hi - p) / d); t0 = t0.max(u.min(v)); t1 = t1.min(u.max(v)); if t0 >= t1 { return false } } true }
/// Nothing stands between the two (the glass of the count room hides nobody).
pub fn clear(a: V, b: V, shut: bool) -> bool { let (p, q) = ([a[0], a[1]], [b[0], b[1]]); !WALLS.iter().any(|r| cuts(p, q, r)) && !(shut && cuts(p, q, &[83.3, 86.7, 17.0, 17.9])) }
// ---- the way to him
include!("walk.in");
const LEAF: [f32; 4] = [83.15, 83.80, 14.75, 17.10]; const HOLE: [f32; 4] = [83.3, 86.7, 17.0, 17.9];
/// A man `wide` metres to each side of the line gets from one to the other; the round door is a wall when it is shut, and its leaf stands in the hall when it is not.
fn walks(a: [f32; 2], b: [f32; 2], wide: f32, shut: bool) -> bool { let blocked = |r: &[f32; 4]| cuts(a, b, &[r[0] - wide, r[1] + wide, r[2] - wide, r[3] + wide]); !SOLIDS.iter().any(|r| blocked(r)) && !blocked(if shut { &HOLE } else { &LEAF }) }
fn grid(shut: bool) -> &'static Vec<(usize, usize, f32)> { static G: [std::sync::OnceLock<Vec<(usize, usize, f32)>>; 2] = [const { std::sync::OnceLock::new() }; 2]; G[shut as usize].get_or_init(|| { let mut v = Vec::new(); for i in 0..NODES.len() { for j in 0..i { if walks(NODES[i], NODES[j], 0.24, shut) { v.push((i, j, (NODES[i][0] - NODES[j][0]).hypot(NODES[i][1] - NODES[j][1]))); } } } v }) }
/// Where somebody at `a` goes next to get to `b`: `b` itself when nothing is between, else the first place on the shortest way round; none when there is no way.
pub fn next(a: V, b: V, shut: bool) -> Option<V> {
    let (p, q) = ([a[0], a[1]], [b[0], b[1]]); let len = |u: [f32; 2], v: [f32; 2]| (u[0] - v[0]).hypot(u[1] - v[1]); if [0.24, 0.10].iter().any(|w| walks(p, q, *w, shut)) { return Some(b) }
    let mut far = [f32::MAX; NODES.len()]; let mut last = false; for w in [0.24, 0.10, 0.02] { for (i, n) in NODES.iter().enumerate() { if walks(*n, q, w, shut) { far[i] = len(*n, q); last = true; } } if last { break } } if !last { return None }
    for _ in 0..NODES.len() { let mut better = false; for (i, j, l) in grid(shut) { for (u, v) in [(*i, *j), (*j, *i)] { if far[u] < f32::MAX && far[u] + l < far[v] - 1e-4 { far[v] = far[u] + l; better = true; } } } if !better { break } }
    for w in [0.24, 0.10, 0.02] { let best = NODES.iter().enumerate().filter(|(i, n)| far[*i] < f32::MAX && len(p, **n) > 0.45 && walks(p, **n, w, shut)).min_by(|x, y| (far[x.0] + len(p, *x.1)).total_cmp(&(far[y.0] + len(p, *y.1)))); if let Some((_, n)) = best { return Some([n[0], n[1], FLOOR]) } } None
}
/// How fast a guard becomes sure of him (1 = sure), by the second; 0 when he does not see him.
pub fn notice(eye: V, look: [f32; 2], man: V, low: bool, shut: bool) -> f32 {
    let g = gap(eye, man); let reach = if low { 5.5 } else { 10.0 }; if g > reach || (eye[2] - man[2]).abs() > 1.6 { return 0.0 } let ahead = if g < 0.05 { 1.0 } else { ((man[0] - eye[0]) * look[0] + (man[1] - eye[1]) * look[1]) / g };
    let near = g < 1.0; if !near && ahead < if g < 3.0 { 0.42 } else { 0.72 } { return 0.0 } if !clear(eye, man, shut) || duct(eye, man) { return 0.0 } let k = (g / reach).clamp(0.0, 1.0); (2.8 - 2.35 * k) * if near && ahead < 0.0 { 0.45 } else { 1.0 }
}
/// The duct over the gallery hangs so low that nobody looks past it who does not lie on the floor: from its far side a man is seen again only when he has come out from under it.
pub fn duct(a: V, b: V) -> bool { let (lo, hi) = (a[1].min(b[1]), a[1].max(b[1])); annex(a) && annex(b) && lo < -2.0 && hi > -0.9 }
/// The bank of beams he stands in (1 to 3): a man is 0.26 m thick, and one who ducks is 1.15 m high.
pub fn beam(man: V, low: bool, lit: [bool; 3]) -> Option<u8> { let top = man[2] + if low { 1.10 } else { 1.78 }; BEAMS.iter().find(|(bank, a, b)| { if !lit[*bank as usize - 1] || (man[1] - a[1]).abs() > 0.24 { return false } let k = (man[0] - a[0]) / (b[0] - a[0]); if !(0.0..=1.0).contains(&k) { return false } let z = a[2] + (b[2] - a[2]) * k; z > man[2] + 0.02 && z < top }).map(|q| q.0) }

// ---- the job
pub const BAG_ROOM: u32 = 100; pub const WINDOW: f32 = 90.0; pub const LOUD: f32 = 42.0;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Take { Pile(usize), Drawer(usize), Tray(usize), Stone }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^ h >> 14 }
#[derive(Clone, PartialEq, Debug)] pub struct Job { pub t: f32, pub seen: f32, /** seconds since the alarm */ pub loud: Option<f32>, /** seconds since the round door was unlocked */ pub open: Option<f32>, pub lit: [bool; 3], pub strikes: u8, pub bag: u32, pub value: u64, pub piles: [u16; 4], pub drawers: [bool; 24], pub trays: [bool; 2], pub stone: bool, pub spotted: bool, pub seed: u32, /** he came the long way */ pub long: bool, /** seconds since the grille opened */ pub grille: Option<f32>, pub jams: u8, /** so long the cameras stay blind */ pub blind: f32, /** the drill stands before the round door, has bored for so many seconds, and a guard has looked at it for so long */ pub rig: bool, pub bored: f32, pub found: f32, /** what he has prepared */ pub edge: Edge }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum News { Spotted, Beam, Shift, Caught, /** a guard has found the drill */ Rig, /** the drill is through */ Through }
impl Job {
    pub fn new(seed: u32) -> Job { Job { t: 0.0, seen: 0.0, loud: None, open: None, lit: [true; 3], strikes: 0, bag: 0, value: 0, piles: [90; 4], drawers: [false; 24], trays: [false; 2], stone: false, spotted: false, seed, long: false, grille: None, jams: JAMS, blind: 0.0, rig: false, bored: 0.0, found: 0.0, edge: Edge::default() } }
    /// Weight and worth of the next handful; None when there is nothing left of it.
    pub fn worth(&self, w: Take) -> Option<(u32, u64)> { match w {
        Take::Pile(i) => if self.piles[i] >= 15 { Some(if STACKS[i].3 { (12, 60_000) } else { (6, 25_000) }) } else { None },
        Take::Drawer(i) => if self.drawers[i] { None } else { Some((2, match mix(i as u32 + 7, self.seed) % 100 { 0..=29 => 0, 30..=69 => 6_000 + (mix(i as u32, self.seed ^ 5) % 19) as u64 * 1000, 70..=93 => 30_000 + (mix(i as u32, self.seed ^ 9) % 31) as u64 * 1000, _ => 120_000 })) },
        Take::Tray(i) => if self.trays[i] { None } else { Some((8, 150_000)) }, Take::Stone => if self.stone { None } else { Some((4, 750_000)) } } }
    /// How long his hands need for it.
    pub fn time(w: Take) -> f32 { match w { Take::Pile(_) => 1.9, Take::Drawer(_) => 1.5, Take::Tray(_) => 2.0, Take::Stone => 4.2 } }
    pub fn fits(&self, w: Take) -> bool { self.worth(w).is_some_and(|q| self.bag + q.0 <= BAG_ROOM) }
    pub fn take(&mut self, w: Take) -> Option<u64> { let (kg, money) = self.worth(w)?; if self.bag + kg > BAG_ROOM { return None } self.bag += kg; self.value += money; match w { Take::Pile(i) => self.piles[i] -= 15, Take::Drawer(i) => self.drawers[i] = true, Take::Tray(i) => self.trays[i] = true, Take::Stone => self.stone = true } Some(money) }
    /// 0 full, 1 half, 2 nothing.
    pub fn pile(&self, i: usize) -> usize { match self.piles[i] { 46..=90 => 0, 15..=45 => 1, _ => 2 } }
    pub fn alarm(&mut self) -> bool { if self.loud.is_some() { return false } self.loud = Some(0.0); true }
    /// Time goes by: `notice` is what the sharpest eye makes of him, `cross` a beam he stands in, `held` a guard has him by the arm.
    pub fn step(&mut self, dt: f32, notice: f32, cross: bool, held: bool) -> Option<News> {
        self.t += dt; self.edge.step(dt); self.blind = (self.blind - dt).max(0.0).max(self.edge.dark); if let Some(o) = &mut self.open { *o += dt; } if let Some(g) = &mut self.grille { *g += dt; } if held { return Some(News::Caught) }
        if let Some(l) = &mut self.loud { *l += dt; return if *l > LOUD { Some(News::Caught) } else { None } }
        self.seen = if notice > 0.0 { (self.seen + notice * dt).min(1.0) } else { (self.seen - dt / 2.6).max(0.0) };
        if self.seen >= 1.0 { self.spotted = true; self.alarm(); return Some(News::Spotted) } if cross { self.alarm(); return Some(News::Beam) } if self.open.is_some_and(|o| o > self.edge.window()) { self.alarm(); return Some(News::Shift) } None
    }
    /// The drill bores on by itself while nobody finds it.
    pub fn drill(&mut self, dt: f32, seen: bool) -> Option<News> {
        if !self.rig || self.open.is_some() || self.loud.is_some() { self.found = 0.0; return None } self.bored += dt; self.found = if seen { self.found + dt } else { 0.0 };
        if self.found > 0.7 { self.spotted = true; self.alarm(); return Some(News::Rig) } if self.bored >= BORE { self.rig = false; return Some(News::Through) } None
    }
    pub fn left(&self) -> Option<f32> { if let Some(l) = self.loud { Some((LOUD - l).max(0.0)) } else { self.open.map(|o| (self.edge.window() - o).max(0.0)) } }
}
pub fn money(n: u64) -> String { let s = n.to_string(); let mut o = String::from("$"); for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push(','); } o.push(c); } o }

// ---- the terminal: four short rows of buttons, each against the clock; the first three put out a bank of beams, the last one unlocks the door
pub const LEVELS: usize = 4;
#[derive(Clone, PartialEq, Debug)] pub struct Trace { pub level: usize, pub row: Vec<u8>, pub at: usize, pub time: f32, pub limit: f32, turn: u32, seed: u32 }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Hit { Right, Row(usize), Done, Wrong, Late }
impl Trace {
    pub fn new(seed: u32) -> Trace { let mut t = Trace { level: 0, row: vec![], at: 0, time: 0.0, limit: 0.0, turn: 0, seed }; t.deal(); t }
    /// One row only: the pad beside the grille.
    pub fn short(seed: u32) -> Trace { let mut t = Trace { level: LEVELS - 1, row: vec![], at: 0, time: 0.0, limit: 0.0, turn: 0, seed }; t.deal(); t }
    /// 0 up, 1 down, 2 A, 3 X; never the same button three times running.
    fn deal(&mut self) { self.turn += 1; let n = 4 + self.level; let mut v: Vec<u8> = vec![]; let mut k = 0; while v.len() < n { k += 1; let b = (mix(self.turn * 40 + k, self.seed) % 4) as u8; if v.len() > 1 && v[v.len() - 1] == b && v[v.len() - 2] == b { continue } v.push(b); } self.row = v; self.at = 0; self.time = 0.0; self.limit = 5.6 + 0.25 * self.level as f32; }
    pub fn tick(&mut self, dt: f32) -> Option<Hit> { if self.level >= LEVELS { return None } self.time += dt; if self.time > self.limit { self.deal(); return Some(Hit::Late) } None }
    pub fn press(&mut self, b: u8) -> Hit { if self.level >= LEVELS { return Hit::Done } if self.row[self.at] != b { self.deal(); return Hit::Wrong } self.at += 1; if self.at < self.row.len() { return Hit::Right } let was = self.level; self.level += 1; if self.level >= LEVELS { return Hit::Done } self.deal(); Hit::Row(was) }
}

#[derive(Clone, PartialEq, Debug)] pub struct Settings { pub on: bool, pub lamps: f32, pub power: f32, pub sound: f32, /** how fast the guards come after the alarm (1 = a walk) */ pub pace: f32, pub say: bool, /** how a mask sits on his head: along the bone, forward, aside (m), and three turns (degrees) */ pub mask: [f32; 6], /** in a watched run nobody sees him */ pub ghost: bool, /** how he lies in the vent, crawls, crawls back and hangs on the line */ pub poses: [Pose; 4], pub todo: String }
/// One of the game's own clips and how it sits: higher and further ahead (m), how it leans (degrees), and for how many metres a second it is made.
#[derive(Clone, PartialEq, Debug)] pub struct Pose { pub folder: String, pub clip: String, pub up: f32, pub ahead: f32, pub lean: f32, pub pace: f32 }
impl Pose { fn new(folder: &str, clip: &str, up: f32, ahead: f32, lean: f32, pace: f32) -> Pose { Pose { folder: folder.into(), clip: clip.into(), up, ahead, lean, pace } } }
const PRONE: &str = "gameplay@locomotion@male_generic@normal@prone"; const FALL: &str = "gameplay@locomotion@airborne@skydive@freefall@normal@unarmed";
pub fn poses() -> [Pose; 4] { [Pose::new(&format!("{PRONE}@idle"), "idle", 1.0, 0.0, 0.0, 0.0), Pose::new(&format!("{PRONE}@walk"), "move", 1.0, 0.0, 0.0, 0.80), Pose::new(&format!("{PRONE}@walk_backwards"), "move", 1.0, 0.0, 0.0, 0.80), Pose::new(&format!("{FALL}@idle"), "idle", 0.07, 0.0, 0.0, 0.0)] }
impl Default for Settings { fn default() -> Self { Settings { on: true, lamps: 1.0, power: 420.0, sound: 1.0, pace: 2.0, say: false, mask: [0.030, -0.008, 0.0, 0.0, 90.0, 0.0], ghost: false, poses: poses(), todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings { let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(' ') else { continue }; let v = v.trim(); let n = v.split_whitespace().next().and_then(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite());
    match (k, n) { ("on", _) => s.on = !matches!(v, "0" | "no" | "off"), ("say", _) => s.say = matches!(v, "1" | "yes" | "on"), ("do", _) => s.todo = v.into(), ("ghost", _) => s.ghost = v == "yes", ("pose", _) => { let w: Vec<&str> = v.split_whitespace().collect(); if let (Some(i), 7) = (w.first().and_then(|n| n.parse::<usize>().ok()).filter(|i| *i < 4), w.len()) { let n: Vec<f32> = w[3..].iter().filter_map(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).collect(); if n.len() == 4 { s.poses[i] = Pose::new(w[1], w[2], n[0], n[1], n[2], n[3]); } } } ("mask", _) => { let l: Vec<f32> = v.split_whitespace().filter_map(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).collect(); if l.len() == 6 { s.mask.copy_from_slice(&l); } } ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 4.0), ("power", Some(n)) => s.power = n.clamp(0.0, 4000.0), ("sound", Some(n)) => s.sound = n.clamp(0.0, 1.0), ("pace", Some(n)) => s.pace = n.clamp(0.8, 3.0), _ => {} } } s } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn the_door_goes_where_the_set_says() { let end = |i: usize| door(i, DOOR_TIME); assert!(gap(end(0).0, [83.49, 16.948, 0.0]) < 0.002); let w = end(2).0; assert!(gap(w, [83.185, 15.438, 0.0]) < 0.002, "{w:?}"); let b = end(3).0; assert!(gap(b, [83.873, 14.717, 0.0]) < 0.003 && (b[2] - 5.7925).abs() < 0.001, "{b:?}"); assert!((end(0).1 + std::f32::consts::FRAC_PI_2).abs() < 1e-4); assert!((end(2).2 - std::f32::consts::TAU).abs() < 1e-4);
        for i in 0..DOOR.len() { assert_eq!(door(i, 0.0).0, DOOR[i].1); let m = door(i, DRAW).0; assert!(gap(m, DOOR[i].2) < 1e-3); let mut was = door(i, 0.0).0; for k in 1..400 { let p = door(i, k as f32 * 0.01).0; assert!(gap(p, was) < 0.06, "{i} {k}"); was = p; } } }
    #[test] fn a_guard_sees_what_is_before_him() { let g = [70.4, 12.7, FLOOR]; assert!(notice(g, [1.0, 0.0], [74.0, 12.7, FLOOR], false, true) > 1.0); assert_eq!(notice(g, [-1.0, 0.0], [74.0, 12.7, FLOOR], false, true), 0.0); assert_eq!(notice(g, [1.0, 0.0], [77.6, 12.7, FLOOR], true, true), 0.0, "ducked"); assert!(notice(g, [1.0, 0.0], [77.6, 12.7, FLOOR], false, true) > 0.3);
        assert_eq!(notice([80.0, 12.7, FLOOR], [1.0, 0.0], [80.38, 24.32, FLOOR], false, true), 0.0); assert!(clear([70.0, 12.7, 0.0], [71.6, 18.0, 0.0], true), "through the glass"); assert!(!clear([60.0, 12.7, 0.0], [60.0, 20.0, 0.0], true)); assert!(!clear([85.0, 14.0, 0.0], [85.0, 21.0, 0.0], true) && clear([85.0, 14.0, 0.0], [85.0, 21.0, 0.0], false));
        // the four places to hide do hide from the man at the lift and from the way of the walks near them
        for (h, _) in HIDES { assert!(below(h)); } assert!(notice(GUARDS[0].0, GUARDS[0].1, HIDES[0].0, false, true) == 0.0); }
    #[test] fn nobody_stands_in_a_wall() { for (p, l, _) in STAFF { assert!((l[0].hypot(l[1]) - 1.0).abs() < 1e-3); for w in WALLS { assert!(!(p[0] > w[0] - 0.2 && p[0] < w[1] + 0.2 && p[1] > w[2] - 0.2 && p[1] < w[3] + 0.2), "{p:?} {w:?}"); } } for way in WAYS { for k in way.windows(2) { assert!(clear(k[0], k[1], true), "{k:?}"); } } }
    #[test] fn the_beams() { assert_eq!(beam([85.0, 19.39, FLOOR], false, [true; 3]), Some(1)); assert_eq!(beam([85.0, 19.39, FLOOR], false, [false, true, true]), None); assert_eq!(beam([85.0, 21.0, FLOOR], false, [true; 3]), None); assert_eq!(beam([85.0, 25.77, FLOOR], false, [true; 3]), Some(3)); }
    #[test] fn a_quiet_job() { let mut j = Job::new(3); for _ in 0..200 { assert_eq!(j.step(0.05, 0.0, false, false), None); } j.open = Some(0.0); j.lit = [false; 3]; let mut n = 0; while j.fits(Take::Pile(0)) { j.take(Take::Pile(0)); n += 1; } assert_eq!((n, j.pile(0), j.value, j.bag), (6, 2, 360_000, 72)); assert_eq!(j.take(Take::Stone), Some(750_000)); assert_eq!(j.take(Take::Stone), None); assert!(j.take(Take::Tray(0)).is_some() && j.take(Take::Tray(1)).is_some()); assert_eq!(j.bag, 92); assert!(j.fits(Take::Pile(2)) == (92 + if STACKS[2].3 { 12 } else { 6 } <= BAG_ROOM));
        let mut k = 0; loop { k += 1; match j.step(0.05, 0.0, false, false) { None => {} Some(x) => { assert_eq!(x, News::Shift); break } } } assert!((k as f32 * 0.05 - WINDOW).abs() < 0.2); let mut k = 0; while j.step(0.05, 0.0, false, false).is_none() { k += 1; } assert!((k as f32 * 0.05 - LOUD).abs() < 0.2); }
    #[test] fn seen_and_heard() { let mut j = Job::new(3); let mut k = 0; while j.step(0.05, 1.0, false, false).is_none() { k += 1; } assert!((18..=21).contains(&k) && j.spotted && j.loud.is_some()); let mut j = Job::new(3); for _ in 0..8 { j.step(0.05, 1.0, false, false); } for _ in 0..40 { j.step(0.05, 0.0, false, false); } assert_eq!(j.seen, 0.0); assert_eq!(j.step(0.05, 0.0, true, false), Some(News::Beam)); assert_eq!(j.step(0.05, 0.0, true, false), None); assert_eq!(j.step(0.05, 0.0, false, true), Some(News::Caught)); }
    #[test] fn what_the_drawers_hold() { let mut all = vec![]; for s in 0..60 { let j = Job::new(s); let v: u64 = (0..24).map(|i| j.worth(Take::Drawer(i)).unwrap().1).sum(); all.push(v); } all.sort(); println!("all 24 drawers: {} to {}, usual {}", money(all[0]), money(all[59]), money(all[30])); assert!(all[0] > 150_000 && all[59] < 1_400_000); assert_eq!(money(1234567), "$1,234,567"); assert_eq!(money(950), "$950"); }
    #[test] fn the_terminal() { let mut t = Trace::new(5); let mut rows = vec![]; for _ in 0..200 { let b = t.row[t.at.min(t.row.len() - 1)]; match t.press(b) { Hit::Row(n) => rows.push(n), Hit::Done => { rows.push(9); break } Hit::Right => {} x => panic!("{x:?}") } } assert_eq!(rows, [0, 1, 2, 9]); let mut t = Trace::new(5); let b = (t.row[0] + 1) % 4; assert_eq!(t.press(b), Hit::Wrong); assert_eq!((t.at, t.level), (0, 0)); let mut n = 0; while t.tick(0.05).is_none() { n += 1; } assert!((100..130).contains(&n)); for s in 0..300 { let t = Trace::new(s); for w in t.row.windows(3) { assert!(!(w[0] == w[1] && w[1] == w[2])); } } }
    #[test] fn the_way_in() { // from behind the lockers past the man at the lift while he looks at the wall at either end
        assert!(clear(LANDING[0], LANDING[1], true)); let lift = HIDES[0].0; for (g, l) in [(LANDING[0], [0.0, -1.0]), (LANDING[1], [0.0, 1.0])] { let mut worst = 0.0f32; for k in 0..=40 { let t = k as f32 / 40.0; let q = if t < 0.5 { let u = t * 2.0; [lift[0] + (59.0 - lift[0]) * u, lift[1] + (12.7 - lift[1]) * u, FLOOR] } else { let u = t * 2.0 - 1.0; [59.0 + 4.5 * u, 12.7, FLOOR] }; worst = worst.max(notice(g, l, q, true, true)); } if g == LANDING[1] { assert_eq!(worst, 0.0, "{g:?}"); } }
        assert_eq!(buyer(480_000), 48_000); assert_eq!(buyer(1_234_567), 123_400); assert!(above([100.0, 14.0, 7.03]) && !above([57.0, 12.7, 4.45])); for p in [LIFT.0, LOCKERS, KEYPAD, TERMINAL] { assert!(below(p)); for w in WALLS { assert!(!(p[0] > w[0] - 0.12 && p[0] < w[1] + 0.12 && p[1] > w[2] - 0.12 && p[1] < w[3] + 0.12), "{p:?} {w:?}"); } } }
    #[test] fn the_long_way() {
        assert!(below(OFFICE.0) && annex(OFFICE.0) && office(OFFICE.0) && !office(HATCH) && annex(HATCH) && !annex([73.2, 12.7, FLOOR]) && !below([73.2, -12.5, 2.0]) && !annex([73.2, 0.0, 7.03]));
        for p in [OFFICE.0, BENCH, TABLE, PAD, HATCH, PORTER[0], PORTER[1], BORE_BY] { for w in SOLIDS { assert!(!(p[0] > w[0] - 0.10 && p[0] < w[1] + 0.10 && p[1] > w[2] - 0.10 && p[1] < w[3] + 0.10), "{p:?} {w:?}"); } }
        assert!(clear([73.2, 12.7, 0.0], [73.2, -8.0, 0.0], true), "down the gallery"); assert!(clear([73.2, -5.0, 0.0], [78.0, -5.0, 0.0], true), "through the door of the office"); assert!(!clear([73.2, -8.5, 0.0], [77.0, -1.0, 0.0], true) && !clear([70.0, 12.7, 0.0], [73.2, 6.0, 0.0], true));
        // the porter does not see him in the office from either end, and there is time to slip out behind his back and under the duct
        for (g, l) in [(PORTER[0], [0.0f32, -1.0f32]), (PORTER[1], [0.0, 1.0])] { for q in [OFFICE.0, BENCH, TABLE] { assert_eq!(notice(g, l, q, false, true), 0.0, "{g:?} {q:?}"); } } let mut worst = 0.0f32; for k in 0..40 { let d = -5.0 + k as f32 * 0.14; worst = worst.max(notice(PORTER[0], [0.0, -1.0], [73.2, d, FLOOR], true, true)); } assert_eq!(worst, 0.0);
        assert_eq!(notice(PORTER[1], [0.0, 1.0], PAD, false, true), 0.0, "past the duct"); assert!(notice(PORTER[1], [0.0, 1.0], [73.2, -1.5, FLOOR], true, true) > 0.0); assert_eq!(notice([73.2, 5.0, FLOOR], [0.0, -1.0], [73.2, -4.0, FLOOR], false, true), 0.0); assert!(notice([73.2, 12.0, FLOOR], [0.0, -1.0], [73.2, 6.0, FLOOR], false, true) > 0.0);
        assert!(ray([73.2, 4.3, FLOOR], false, 1.0) && !ray([73.2, 4.3, FLOOR], false, 5.0) && !ray([73.2, 3.6, FLOOR], false, 1.0) && !ray([73.2, 5.6, FLOOR], true, 1.0)); assert!((RAY[2].0 - RAY[0].0 + 0.5) / 3.0 < RAY_TURN - RAY_ON, "he can run through");
        for i in 0..2 { let mut blind = 0; for k in 0..900 { let t = k as f32 * 0.02; if watched_by(i, t, [73.2, SPIES[i].0[1] - 4.0, FLOOR], false) == 0.0 { blind += 1; } } println!("camera {i} looks away {:.0} percent of the time", blind as f32 / 9.0); assert!(blind > 90 && blind < 700, "{blind}"); }
        let walk = |from: V, to: V| -> Option<usize> { let (mut at, mut k) = (from, 0); loop { let n = next(at, to, true)?; k += 1; if n == to { return Some(k) } if k > 40 { return None } at = n; } }; for h in [OFFICE.0, BENCH, PAD, HATCH, [78.4, -2.6, FLOOR]] { for g in [LANDING[0], PORTER[0], PORTER[1], [70.4, 12.7, FLOOR]] { assert!(walk(g, h).is_some(), "{g:?} {h:?}"); } }
        let mut j = Job::new(4); j.grille = Some(0.0); j.blind = 1.0; j.step(0.5, 0.0, false, false); assert_eq!((j.grille, j.blind), (Some(0.5), 0.5)); let mut t = Trace::short(9); let mut n = 0; loop { n += 1; match t.press(t.row[t.at]) { Hit::Done => break, Hit::Right => {} x => panic!("{x:?}") } } assert_eq!(n, 7);
        // the drill: between two rounds of the guard there is time to bore, but not for all of it
        { let way = ROUND_THRESHOLD; let len = |a: V, b: V| gap(a, b); let total: f32 = (0..way.len()).map(|i| len(way[i], way[(i + 1) % way.len()])).sum(); let (mut quiet, mut best, mut all) = (0.0f32, 0.0f32, 0.0f32); for k in 0..2 * (total / 0.05) as usize { let mut s = (k as f32 * 0.05) % total; let mut i = 0; while s > len(way[i], way[(i + 1) % way.len()]) { s -= len(way[i], way[(i + 1) % way.len()]); i = (i + 1) % way.len(); } let (a, b) = (way[i], way[(i + 1) % way.len()]); let l = len(a, b).max(0.01); let f = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; if finds([a[0] + f[0] * s, a[1] + f[1] * s, FLOOR], f) { quiet = 0.0; } else { quiet += 0.05 / 1.25; all += 0.05 / 1.25; best = best.max(quiet); } } println!("the drill has {best:.1} s in one go, {:.0} percent of the round", 50.0 * all / (total / 1.25)); assert!(best > 8.0 && best < BORE); }
        { let mut j = Job::new(4); j.rig = true; let mut n = 0; while j.drill(0.1, false).is_none() { n += 1; } assert!((n as f32 * 0.1 - BORE).abs() < 0.3 && !j.rig); let mut j = Job::new(4); j.rig = true; for _ in 0..5 { assert_eq!(j.drill(0.1, true), None); } j.drill(0.1, false); assert_eq!(j.found, 0.0); for _ in 0..7 { j.drill(0.1, true); } assert_eq!(j.drill(0.1, true), Some(News::Rig).filter(|_| j.loud.is_none())); assert!(j.loud.is_some()); let mut j = Job::new(4); assert_eq!(j.drill(9.0, true), None); }
        assert_eq!(fence(1_234_567), 246_900); let s = Stash { jobs: 2, total: 900_000, stone: true, setup: Setup { on: true, done: [true, false, false, true, false, false], talks: false } }; assert_eq!(Stash::read(&s.text()), s); assert_eq!((s.cart(), s.skid(), Stash::default().cart()), (2, 2, 0));
    }
    #[test] fn the_buyer_comes_when_they_are_lost() {
        let mut a = Away::new(100, false); assert!(!a.deal()); assert_eq!(a.step(0.1, 0), None); assert_eq!(a.step(0.1, 2), Some(Turn::Hot)); for _ in 0..50 { assert_eq!(a.step(0.1, 2), None); assert!(!a.deal()); }
        for _ in 0..29 { assert_eq!(a.step(0.1, 0), None); } assert!(!a.deal()); let mut n = 0; while a.step(0.1, 0) != Some(Turn::Lost) { n += 1; assert!(n < 5); } assert!(a.deal()); assert_eq!(a.step(0.1, 1), Some(Turn::Hot)); assert!(!a.deal());
        for _ in 0..40 { a.step(0.1, 0); } assert!(a.deal()); let mut late = None; for _ in 0..20000 { late = late.or(a.step(0.1, 0)); } assert_eq!(late, Some(Turn::Late));
        // a game that knows no police: he is not kept waiting for ever
        let mut b = Away::new(100, true); for _ in 0..149 { b.step(0.1, 0); } assert!(!b.deal()); for _ in 0..4 { b.step(0.1, 0); } assert!(b.deal());
        assert_eq!((miles(1470.0).as_str(), miles(60.0).as_str(), miles(400.0).as_str()), ("0.9 mi", "200 ft", "0.2 mi")); assert_eq!((stars(false), stars(true)), (2, 4));
        let far = gap(BUYER.0, CAR.0); assert!((1400.0..1700.0).contains(&far), "{far}"); for l in [BUYER.1, HIS.1, YARD.1, CAR.1, ROOF.1] { assert!((l[0].hypot(l[1]) - 1.0).abs() < 0.01); }
    }
    #[test] fn the_words_are_known() { let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let known: Vec<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..STAFF.len() { for k in 0..6 { assert!(known.contains(&act(i, k)), "{}", act(i, k)); } } }
    #[test] fn the_site() { let q = local(world([85.0, 17.7, 5.0])); assert!((q[0] - 85.0).abs() < 1e-3 && (q[1] - 17.7).abs() < 1e-3); assert!(below([55.2, 12.7, 4.45]) && !below([55.2, 12.7, 7.03]) && !below([30.0, 12.7, 4.45])); assert!(turn(0.0).to_degrees() + 20.0 < 1e-3); }
    #[test] fn guards_find_the_way_to_him() {
        let walk = |from: V, to: V, shut: bool| -> Option<(f32, usize)> { let (mut at, mut l, mut k) = (from, 0.0, 0); loop { let n = next(at, to, shut)?; l += gap(at, n); k += 1; if n == to { return Some((l, k)) } if k > 30 { return None } at = n; } };
        for n in NODES { for r in SOLIDS { assert!(!(n[0] > r[0] - 0.24 && n[0] < r[1] + 0.24 && n[1] > r[2] - 0.24 && n[1] < r[3] + 0.24), "{n:?} stands in {r:?}"); } }
        let him = [TERMINAL, LIFT.0, HIDES[0].0, HIDES[1].0, HIDES[2].0, [88.0, 19.9, FLOOR], [82.0, 25.6, FLOOR], [85.0, 24.8, FLOOR], [80.0, 27.0, FLOOR]];
        for g in [LANDING[0], LANDING[1], [70.4, 12.7, FLOOR], [71.67, 19.57, FLOOR], [89.42, 14.4, FLOOR]] { for h in him { let w = walk(g, h, false); assert!(w.is_some_and(|w| w.0 < 75.0 && w.1 < 17), "{g:?} to {h:?}: {w:?}"); if h[1] < 17.0 { assert!(walk(g, h, true).is_some(), "{g:?} to {h:?}"); } } }
        for a in NODES { for b in NODES { let (a, b) = ([a[0], a[1], FLOOR], [b[0], b[1], FLOOR]); assert!(walk(a, b, false).is_some(), "{a:?} {b:?}"); } } assert!(walk(LANDING[0], [85.0, 21.0, FLOOR], true).is_none());
    }
}

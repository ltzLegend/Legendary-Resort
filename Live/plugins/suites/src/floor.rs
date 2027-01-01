//! The 6th floor without the game: where he is, the three doors, the lamps and their scenes, the after-party's places and its beat.
pub type V = [f32; 3];
pub const FL: f32 = 23.60; const C: f32 = 0.9396926; const S: f32 = 0.3420201;
/// Site metres (x across the front, d toward the pools, height above the sea) to the world and back.
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The world's heading for a way to look: 0 = toward -d (out to the street), a quarter = toward -x, half a turn = to the pools' side (+d).
pub fn heading(look: f32) -> f32 { let h = -0.349_065_85 + look; let two = std::f32::consts::TAU; (h + std::f32::consts::PI).rem_euclid(two) - std::f32::consts::PI }
/// The way to look from one place of the site to another.
pub fn toward(a: [f32; 2], b: [f32; 2]) -> f32 { let (x, d) = (b[0] - a[0], b[1] - a[1]); (-x).atan2(-d) }
pub const D0: [f32; 3] = [89.10, 96.10, 103.10]; pub const XS: f32 = -64.80; pub const XC: f32 = -64.95; pub const DEEP: f32 = 8.75; pub const WIDE: f32 = 6.85;
/// A place in suite k: u from the corridor's wall toward the glass, v from the suite's first wall, z over the floor.
pub const fn at(k: usize, u: f32, v: f32, z: f32) -> V { [XS + u, D0[k] + v, FL + z] }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Where { Away, Hall, Suite(usize) }
pub fn whereis(p: V) -> Where {
    if p[2] < FL - 0.7 || p[2] > FL + 1.9 || p[0] < -67.1 || p[0] > -53.2 || p[1] < 88.8 || p[1] > 110.3 { return Where::Away }
    if p[0] < XC + 0.08 { return Where::Hall } Where::Suite(if p[1] < 96.02 { 0 } else if p[1] < 103.02 { 1 } else { 2 })
}
pub const DOOR_MID: f32 = 0.85; pub const HINGE: f32 = 0.356;
pub fn door_at(k: usize) -> V { [XC + 0.075, D0[k] + DOOR_MID, FL] }
pub fn hinge(k: usize) -> V { [XC + 0.075, D0[k] + HINGE, FL] }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Said { Nothing, Opens, Shuts }
/// A door that opens before him and falls shut behind him.
#[derive(Clone, Copy, Default, Debug)] pub struct Door { pub a: f32, pub open: bool, left: f32 }
impl Door {
    pub fn step(&mut self, dt: f32, far: f32) -> Said {
        let was = self.open; if far < 1.75 { self.open = true; self.left = 0.0; } else if self.open && far > 2.4 { self.left += dt; if self.left > 0.7 { self.open = false; } } else { self.left = 0.0; }
        self.a = (self.a + if self.open { dt / 0.70 } else { -dt / 1.05 }).clamp(0.0, 1.0);
        if self.open && !was { Said::Opens } else if !self.open && was { Said::Shuts } else { Said::Nothing }
    }
    pub fn turn(&self) -> f32 { let a = self.a; 88.0f32.to_radians() * a * a * (3.0 - 2.0 * a) }
}
// ---- lamps
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Bed, Middle, Sofa, Wall, Entry, Bath, Hall, Candle }
#[derive(Clone, Copy, Debug)] pub struct Lamp { pub name: &'static str, pub room: usize, pub kind: Kind, pub at: V, pub rgb: [f32; 3], pub reach: f32, pub day: f32, pub night: f32 }
use Kind::*;
pub const LAMPS: &[Lamp] = &include!("lamps.in");
/// 0 by day, 1 at night, an hour of dusk and of dawn.
pub fn dark(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; if t < 5.0 || t >= 19.0 { 1.0 } else if t < 6.0 { 6.0 - t } else if t < 18.0 { 0.0 } else { t - 18.0 } }
/// What scene two of a suite makes of a lamp, and its colour: 601 the stars, 602 the after-party (its own lamps come then), 603 candles.
pub fn scene(l: &Lamp, on: f32, clock: f32) -> (f32, [f32; 3]) {
    let (k, rgb) = match (l.room, l.kind) {
        (0, Middle) => (0.30, [70., 110., 255.]), (0, Wall) => (0.55, [40., 90., 255.]), (0, Bed) => (0.10, l.rgb), (0, Sofa) => (0.0, l.rgb), (0, Entry) => (0.12, l.rgb), (0, Bath) => (0.45, l.rgb),
        (1, Middle) => (0.0, l.rgb), (1, Sofa) => (0.25, l.rgb), (1, Bed) => (0.30, l.rgb), (1, Entry) => (0.35, [200., 60., 255.]), (1, _) => (0.6, l.rgb),
        (2, Middle) => (0.10, [255., 170., 90.]), (2, Candle) => (3.2 * (1.0 + 0.16 * (clock * 9.1).sin() * (clock * 3.7).sin() + 0.08 * (clock * 17.3).sin()), l.rgb), (2, Bed) => (0.35, l.rgb), (2, Sofa) => (0.16, [255., 170., 90.]), (2, Wall) => (0.16, l.rgb), (2, Entry) => (0.12, l.rgb), (2, Bath) => (0.4, l.rgb),
        _ => (1.0, l.rgb) };
    let m = |a: f32, b: f32| a + (b - a) * on; (m(1.0, k), [m(l.rgb[0], rgb[0]), m(l.rgb[1], rgb[1]), m(l.rgb[2], rgb[2])])
}
// ---- the after-party in 602
/// (u, v, height, look at) and what he does: dancing, sitting on the sofa, at the small bar
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Dance, Sit, Drink, Decks, /** those who belong to the corridor */ Crew }
pub const GUESTS: usize = 14;
/// The corridor's own people: the housekeeper with her list, the bellman beside the lift, a guest on the phone at the far end.
pub const CREW: usize = 3;
pub fn guest(i: usize) -> (V, f32, Does) {
    const M: [f32; 2] = [6.97, 3.45]; let to = |u: f32, v: f32, a: [f32; 2]| toward([u, v], a);
    let d = |u: f32, v: f32| (at(1, u, v, 0.018), to(u, v, M), Does::Dance);
    match i {
        0 => (at(1, 7.72, 0.42, 0.16), std::f32::consts::PI, Does::Decks),
        1 => d(6.20, 2.62), 2 => d(7.38, 2.48), 3 => d(8.18, 3.30), 4 => d(6.15, 3.95), 5 => d(7.12, 3.62), 6 => d(8.06, 4.50), 7 => d(6.72, 4.86), 8 => d(5.05, 2.70), 9 => d(4.90, 1.35),
        10 => (at(1, 5.95, 6.18, 0.46), 0.0, Does::Sit), 11 => (at(1, 6.82, 6.18, 0.46), 0.0, Does::Sit), 12 => (at(1, 7.70, 6.18, 0.46), 0.0, Does::Sit),
        13 => (at(1, 2.05, 0.95, 0.0), 0.0, Does::Drink),
        14 => ([-65.78, 101.45, FL], toward([-65.78, 101.45], [-66.32, 101.70]), Does::Crew), 15 => ([-66.38, 93.72, FL], toward([-66.38, 93.72], [-64.9, 95.0]), Does::Crew), _ => ([-65.55, 108.6, FL], toward([-65.55, 108.6], [-66.7, 107.2]), Does::Crew),
    }
}
const STEPS: [&str; 12] = ["stand_dance_techno_med", "stand_dance_techno_handsinair_med", "stand_dance_hiphop_sexy_med", "stand_dance_techno_high", "stand_dance_techno_sexy_med", "stand_dance_techno_handsinair_high", "stand_dance_hiphop_med", "stand_dance_techno_max", "stand_dance_rock_drink_med", "stand_dance_hiphop_sexy_high", "stand_dance_latin_med", "stand_cheer_drink"];
pub fn act(i: usize, turn: u32) -> &'static str { match guest(i).2 { Does::Decks => "stand_dance_techno_low", Does::Sit => ["sit_sofa_middle_drink", "sit_sofa_middle", "sit_armchair_drink"][(i + turn as usize) % 3], Does::Drink => ["stand_drink", "stand_dance_latin_drink_med"][turn as usize % 2], Does::Crew => ["stand_clipboard_inventory", "stand_wait", "stand_cellphone"][i % 14 % 3], Does::Dance => STEPS[(i * 5 + turn as usize * 7) % STEPS.len()] } }
pub fn stay(i: usize, turn: u32) -> f32 { 20.0 + ((i as u32 * 37 + turn * 53) % 27) as f32 }
pub const BEAT: f32 = 60.0 / 126.0;
/// Which of the four floors is lit, and how fresh the beat is (1 on it, falling to 0).
pub fn beat(clock: f32) -> (u32, f32) { let b = clock / BEAT; ((b as u32), 1.0 - b.fract()) }
pub fn tiles(b: u32) -> usize { const T: [usize; 8] = [0, 2, 0, 2, 1, 3, 1, 3]; T[(b % 8) as usize] }
pub const SHOW: usize = 6;
/// The party's own lamps: four travel round the floor in the colours of the hour, one over it, one behind the DJ.
pub fn show(i: usize, clock: f32) -> (V, [f32; 3], f32, f32) {
    const COL: [[f32; 3]; 5] = [[255., 40., 150.], [30., 215., 255.], [140., 60., 255.], [255., 170., 70.], [40., 95., 255.]]; let (b, kick) = beat(clock); let c = |k: u32| COL[((b / 4 + k) % 5) as usize];
    match i { 0..=3 => { let a = clock * 0.8 + i as f32 * std::f32::consts::FRAC_PI_2; (at(1, 6.97 + 1.15 * a.cos(), 3.45 + 1.15 * a.sin(), 1.95), c(i as u32 * 2), 3.6, 0.35 + 0.95 * kick) }
        4 => (at(1, 6.97, 3.45, 2.15), [255., 210., 235.], 4.6, 0.15 + 0.35 * kick), _ => (at(1, 7.72, 0.45, 1.9), c(1), 2.8, 0.5 + 0.5 * kick) }
}
// ---- his bed
pub const BEDS: [[f32; 4]; 3] = [[3.22, 5.76, 3.57, 5.43], [3.22, 5.72, 3.32, 5.69], [3.22, 5.76, 3.57, 5.43]];
/// Where he stands when he wakes up: beside the bed, before him the window.
pub const WAKE: [f32; 2] = [4.60, 2.62];
pub fn by_bed(p: V) -> Option<usize> { let Where::Suite(k) = whereis(p) else { return None }; let (u, v) = (p[0] - XS, p[1] - D0[k]); let bed = BEDS[k]; let (a, b) = ((bed[0] - u).max(u - bed[1]).max(0.0), (bed[2] - v).max(v - bed[3]).max(0.0)); (a.hypot(b) < 0.62 && u > 3.2).then_some(k) }
/// How long he sleeps: until eight in the morning, or in the daytime until eight in the evening. (hours, minutes, is it the night)
pub fn sleep(h: u32, m: u32) -> (u32, u32, bool) { let now = h * 60 + m; let night = h >= 18 || h < 7; let to = if night { 8 * 60 } else { 20 * 60 }; let d = (to + 1440 - now) % 1440; (d / 60, d % 60, night) }
/// The place where the light of a suite is changed: before the wall with the screen; in the party suite before the DJ's step.
pub fn by_switch(p: V) -> Option<usize> { let Where::Suite(k) = whereis(p) else { return None }; let (u, v) = (p[0] - XS, p[1] - D0[k]); let r: [f32; 4] = match k { 1 => [6.6, 8.6, 1.70, 2.55], 0 => [3.8, 6.9, 0.40, 1.35], _ => [3.4, 6.3, 0.40, 1.35] }; (u > r[0] && u < r[1] && v > r[2] && v < r[3]).then_some(k) }

//! Water, steam, fire and foam of the penthouse: where they are, how strong, and how they come and go. No game in here.
//! What was measured live on 22 Dec 2026: the shower's water runs only with "pressure" above 0 and falls straight down when turned by half a
//! turn; "spread" widens it, the size makes it lush. The steam is the game's own from a vent. The fireplace flames burn whoever stands in them,
//! so they lie behind the wall's edge and inside the terrace table.
/// Site metres: x, d, height above sea.
pub type V = [f32; 3];
pub const FLOOR: f32 = 26.787;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part { Fire, Brazier, Spa, Water, Steam }
/// One effect. `set`: the settings it gets once; `flow`: the setting that follows the part's strength, and what it is at full strength.
pub struct Jet { pub part: Part, pub pack: &'static str, pub name: &'static str, pub at: V, pub turn: V, pub scale: f32, pub set: &'static [(&'static str, f32)], pub flow: Option<(&'static str, f32)> }
const HALF: f32 = std::f32::consts::PI;
const CORE: &str = "ent_core_amb";
const fn water(x: f32, d: f32) -> Jet { Jet { part: Part::Water, pack: "scr_water", name: "scr_liquid_water_shower", at: [x, d, FLOOR + 2.385], turn: [HALF, 0.0, 0.0], scale: 1.0, set: &[], flow: Some(("pressure", 1.0)) } }
const fn steam(x: f32, d: f32, z: f32, scale: f32) -> Jet { Jet { part: Part::Steam, pack: CORE, name: "ent_amb_steam_vent", at: [x, d, FLOOR + z], turn: [0.0; 3], scale, set: &[("lifetime", 1.0), ("radius", 1.0), ("speed", 0.05)], flow: Some(("opacity", 0.9)) } }
const fn flame(part: Part, x: f32, d: f32, z: f32, scale: f32, wide: &'static [(&'static str, f32)]) -> Jet { Jet { part, pack: CORE, name: "ent_amb_fire_int_fireplace", at: [x, d, z], turn: [0.0; 3], scale, set: wide, flow: None } }
const fn foam(x: f32, d: f32, scale: f32) -> Jet { Jet { part: Part::Spa, pack: CORE, name: "ent_amb_water_jacuzzi", at: [x, d, 27.425], turn: [0.0; 3], scale, set: &[], flow: Some(("pressure", 1.0)) } }
const HEARTH: &[(&str, f32)] = &[("width", 0.30), ("embercount", 0.0)];
const BOWL: &[(&str, f32)] = &[("width", 0.06), ("embercount", 0.12)];
pub const RAIN: usize = 21;
pub const JETS: [Jet; 13 + RAIN] = [
    flame(Part::Fire, -60.27, 89.45, FLOOR + 0.450, 0.60, HEARTH), flame(Part::Fire, -59.55, 89.45, FLOOR + 0.450, 0.66, HEARTH), flame(Part::Fire, -58.83, 89.45, FLOOR + 0.450, 0.60, HEARTH),
    flame(Part::Brazier, -54.80, 98.70, 27.275, 0.62, BOWL), flame(Part::Brazier, -54.38, 98.70, 27.275, 0.62, BOWL),
    foam(-54.59, 91.05, 1.2), foam(-54.23, 91.22, 0.9), foam(-54.92, 91.28, 0.9), foam(-54.72, 90.68, 0.9), foam(-54.30, 90.70, 0.8),
    // the rain panel: three rows of seven
    water(-65.71, 108.58), water(-65.44, 108.58), water(-65.17, 108.58), water(-64.90, 108.58), water(-64.63, 108.58), water(-64.36, 108.58), water(-64.09, 108.58),
    water(-65.71, 108.82), water(-65.44, 108.82), water(-65.17, 108.82), water(-64.90, 108.82), water(-64.63, 108.82), water(-64.36, 108.82), water(-64.09, 108.82),
    water(-65.71, 109.06), water(-65.44, 109.06), water(-65.17, 109.06), water(-64.90, 109.06), water(-64.63, 109.06), water(-64.36, 109.06), water(-64.09, 109.06),
    steam(-65.55, 108.65, 0.10, 2.0), steam(-64.25, 108.65, 0.10, 2.0), steam(-64.90, 108.30, 1.30, 1.6),
];
/// How long a part takes to come and to go (seconds), and how long it waits before it comes.
fn pace(p: Part) -> (f32, f32, f32) { match p { Part::Water => (1.3, 0.7, 0.15), Part::Steam => (9.0, 10.0, 2.5), _ => (0.6, 0.6, 0.0) } }
pub const PARTS: [Part; 5] = [Part::Fire, Part::Brazier, Part::Spa, Part::Water, Part::Steam];
/// The colour of the light in the shower: what the small prompt calls it, the light it throws. The glowing pieces of the same number belong to it.
pub const COLOURS: [(&str, [u8; 3]); 5] = [("Sapphire", [10, 40, 255]), ("Violet", [104, 14, 255]), ("Rose", [255, 10, 74]), ("Emerald", [4, 255, 96]), ("Gold", [255, 128, 34])];
/// Where that light comes from (site metres), and how much of it: under the panel, twice, and over the bench.
pub const GLOWS: [(V, f32); 3] = [([-65.35, 108.82, FLOOR + 2.15], 1.0), ([-64.45, 108.82, FLOOR + 2.15], 1.0), ([-66.10, 108.70, FLOOR + 0.30], 0.35)];
/// LegendaryPenthouse62.txt beside the plugin: a word and a number on each line. What is wrong or missing keeps its value.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Tuning { pub scale: f32, pub spread: f32, pub count: f32, pub pressure: f32, pub glow: f32, pub day: f32, pub range: f32 }
impl Default for Tuning { fn default() -> Self { Tuning { scale: 1.1, spread: 0.30, count: 1.0, pressure: 0.7, glow: 400.0, day: 2.0, range: 3.8 } } }
impl Tuning {
    pub fn read(t: &str) -> Tuning {
        let mut s = Tuning::default();
        for l in t.lines() { let mut w = l.split('#').next().unwrap_or("").split_whitespace(); let (Some(k), Some(v)) = (w.next(), w.next().and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite())) else { continue };
            match k { "rain_scale" => s.scale = v.clamp(0.2, 4.0), "rain_spread" => s.spread = v.clamp(0.0, 1.0), "rain_count" => s.count = v.clamp(0.0, 1.0), "rain_pressure" => s.pressure = v.clamp(0.05, 1.0), "glow" => s.glow = v.clamp(0.0, 5000.0), "glow_day" => s.day = v.clamp(0.0, 50.0), "glow_range" => s.range = v.clamp(0.5, 20.0), _ => {} } }
        s
    }
}
/// Strengths 0 to 1 of all parts, and what is switched on.
#[derive(Clone, Debug)]
pub struct Fixtures { pub level: [f32; 5], wait: [f32; 5], pub shower: bool, idle: f32 }
impl Default for Fixtures { fn default() -> Self { Fixtures { level: [0.0; 5], wait: [0.0; 5], shower: false, idle: 0.0 } } }
pub fn index(p: Part) -> usize { PARTS.iter().position(|&q| q == p).unwrap() }
fn gap(a: V, b: V) -> f32 { ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() }
/// Up here at all: the suite and its terrace, with some room round them for the camera.
pub fn up_here(p: V) -> bool { (-75.0..-46.0).contains(&p[0]) && (82.0..117.0).contains(&p[1]) && (24.0..36.0).contains(&p[2]) }
/// Before or under the shower.
pub fn at_shower(p: V) -> bool { (-66.7..-63.1).contains(&p[0]) && (106.55..109.7).contains(&p[1]) && (p[2] - FLOOR).abs() < 1.4 }
/// Before the fire and the big screen: the music up here is chosen there.
pub fn at_music(p: V) -> bool { (-61.4..-57.0).contains(&p[0]) && (89.6..90.95).contains(&p[1]) && (p[2] - FLOOR).abs() < 1.4 }
/// What can be heard up here: the name the small prompt says, and the track the resort's music plugin (LegendarySound67) knows.
pub const SONGS: [(&str, &str); 5] = [("Velvet Lounge", "velvet"), ("Latin Night", "latin"), ("Sunset Deck", "sunset"), ("Pulse", "pulse"), ("Casino Floor", "casino")];
#[derive(Default)] pub struct Radio { pub on: Option<usize>, last: usize }
impl Radio {
    pub fn next(&mut self) -> String { let k = self.on.map_or(self.last, |k| (k + 1) % SONGS.len()); self.on = Some(k); self.last = k; self.word() }
    pub fn off(&mut self) -> String { self.on = None; self.word() }
    /// What the music plugin is told.
    pub fn word(&self) -> String { match self.on { Some(k) => format!("{{\"room\":\"penthouse\",\"track\":\"{}\",\"on\":1}}", SONGS[k].1), None => "{\"room\":\"penthouse\",\"on\":0}".into() } }
    pub fn asks(&self) -> (String, bool) { match self.on { Some(k) => (format!("Next song   (now {})", SONGS[k].0), true), None => ("Play music".into(), false) } }
}
impl Fixtures {
    /// One picture later. `me`: where he stands (site metres), None when he is not to be found.
    pub fn step(&mut self, me: Option<V>, dt: f32) {
        let here = me.is_some_and(up_here);
        // the water stops by itself some time after he has gone
        if self.shower { if me.is_some_and(|p| up_here(p) && gap(p, [-64.9, 108.0, FLOOR]) < 14.0) { self.idle = 0.0; } else { self.idle += dt; if self.idle > 25.0 { self.shower = false; self.idle = 0.0; } } }
        for (i, &p) in PARTS.iter().enumerate() {
            let want = here && match p { Part::Water | Part::Steam => self.shower, _ => true };
            let (come, go, late) = pace(p);
            if want { self.wait[i] += dt; if self.wait[i] >= late { self.level[i] = (self.level[i] + dt / come).min(1.0); } } else { self.wait[i] = 0.0; self.level[i] = if here { (self.level[i] - dt / go).max(0.0) } else { 0.0 }; }
        }
    }
    pub fn busy(&self) -> bool { self.level[index(Part::Water)] > 0.0 || self.level[index(Part::Steam)] > 0.0 && self.level[index(Part::Steam)] < 1.0 || self.shower }
    /// What the small prompt says there.
    pub fn words(&self) -> &'static str { if self.shower { "Turn off the water" } else { "Turn on the water" } }
}
/// Sounds that go on as long as a part does: file, where, how far it carries, how loud at full strength.
pub const HUMS: [(Part, &str, V, f32, f32); 4] = [
    (Part::Fire, "home/fire_loop", [-59.55, 89.6, FLOOR + 0.6], 7.0, 0.50), (Part::Brazier, "home/brazier_loop", [-54.59, 98.70, 27.4], 7.0, 0.45),
    (Part::Spa, "home/spa_loop", [-54.59, 91.05, 27.45], 8.0, 0.55), (Part::Water, "home/shower_loop", [-64.90, 108.80, FLOOR + 0.9], 11.0, 0.80)];
#[cfg(test)]
mod tests {
    use super::*;
    const F: f32 = 1.0 / 60.0;
    const HERE: Option<V> = Some([-64.7, 107.4, 26.79]);
    #[test] fn fire_and_spa_burn_while_he_is_up_here_and_nothing_downstairs() {
        let mut f = Fixtures::default(); for _ in 0..300 { f.step(Some([4.6, 14.0, 7.03]), F); } assert_eq!(f.level, [0.0; 5]);
        for _ in 0..60 { f.step(HERE, F); } assert_eq!(&f.level[..3], &[1.0; 3]); assert_eq!(&f.level[3..], &[0.0; 2]); f.step(None, F); assert_eq!(f.level, [0.0; 5]);
    }
    #[test] fn water_first_then_steam_and_away_again() {
        let mut f = Fixtures::default(); f.shower = true; let (w, s) = (index(Part::Water), index(Part::Steam)); let mut t = 0.0; let mut full = None; let mut veil = None;
        while t < 20.0 { f.step(HERE, F); t += F; if full.is_none() && f.level[w] >= 1.0 { full = Some(t); } if veil.is_none() && f.level[s] > 0.0 { veil = Some(t); } }
        assert!((1.2..1.8).contains(&full.unwrap()) && (2.3..2.8).contains(&veil.unwrap())); assert_eq!(f.level[s], 1.0); assert!(f.busy());
        f.shower = false; let mut dry = None; for i in 0..1200 { f.step(HERE, F); if dry.is_none() && f.level[w] == 0.0 { dry = Some(i as f32 * F); } } assert!(dry.unwrap() < 0.8); assert_eq!(f.level[s], 0.0); assert!(!f.busy());
    }
    #[test] fn forgotten_water_is_turned_off() { let mut f = Fixtures::default(); f.shower = true; for _ in 0..(20.0 / F) as usize { f.step(Some([-54.0, 92.0, 26.8]), F); } assert!(f.shower); for _ in 0..(8.0 / F) as usize { f.step(Some([-54.0, 92.0, 26.8]), F); } assert!(!f.shower); }
    #[test] fn music_goes_round_and_comes_back_with_the_last_song() {
        let mut r = Radio::default(); assert_eq!(r.asks(), ("Play music".into(), false)); assert_eq!(r.next(), "{\"room\":\"penthouse\",\"track\":\"velvet\",\"on\":1}"); assert_eq!(r.asks().0, "Next song   (now Velvet Lounge)");
        for k in 1..SONGS.len() { assert!(r.next().contains(SONGS[k].1)); } assert!(r.next().contains("velvet")); r.next(); assert_eq!(r.off(), "{\"room\":\"penthouse\",\"on\":0}"); assert!(r.next().contains("latin"));
        assert!(at_music([-60.3, 90.3, 26.79]) && !at_music([-63.9, 93.2, 26.79]) && !at_music([-60.3, 90.3, 7.0]));
        for x in 0..60 { for d in 0..60 { let p = [-67.0 + x as f32 * 0.18, 89.0 + d as f32 * 0.12, 26.79]; assert!(!(at_music(p) && (at_shower(p) || crate::board::asked(p))), "two prompts at {p:?}"); } }
    }
    #[test] fn the_rain_panel_has_all_its_nozzles_and_settings_hold() {
        assert_eq!(JETS.iter().filter(|j| j.part == Part::Water).count(), RAIN); let t = Tuning::read("rain_scale 2 # wide\nglow 30\nrain_count x\nglow_day nan\nrain_spread 9"); assert_eq!((t.scale, t.glow, t.count, t.day, t.spread), (2.0, 30.0, 1.0, 2.0, 1.0)); assert_eq!(Tuning::read(""), Tuning::default());
        for (n, c) in COLOURS { assert!(n.len() < 10 && c.iter().any(|&v| v > 200)); }
    }
    #[test] fn everything_is_where_it_belongs() {
        for j in &JETS { assert!(up_here(j.at), "{}", j.name); match j.part {
            Part::Water => assert!((-65.80..-64.0).contains(&j.at[0]) && (108.44..109.20).contains(&j.at[1]) && (j.at[2] - FLOOR - 2.385).abs() < 0.02), Part::Steam => assert!(at_shower([j.at[0], j.at[1], FLOOR])),
            // no flame reaches out of the wall's slot or the table's mouth
            Part::Fire => assert!(j.at[1] < 89.55 && (j.at[0] + 59.55).abs() < 0.9 && (0.42..0.5).contains(&(j.at[2] - FLOOR))), Part::Brazier => assert!((j.at[0] + 54.59).abs() < 0.41 && j.at[1] == 98.70),
            Part::Spa => assert!((j.at[0] + 54.59).hypot(j.at[1] - 91.05) < 0.6) } }
        assert!(at_shower([-64.7, 107.2, 26.79]) && !at_shower([-64.0, 105.0, 26.79]) && !at_shower([-60.0, 108.0, 26.79]));
    }
}

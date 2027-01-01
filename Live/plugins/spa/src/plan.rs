//! The spa without the game: its places, what he is asked where, the order of things when he uses one, how strong water and steam are, and who else is there.
pub type V = [f32; 3];
include!("lists.in");
const C: f32 = 0.9396926; const S: f32 = 0.3420201; pub const FLOOR: f32 = 7.03; pub const MIDDLE: V = [20.0, 6.6, FLOOR];
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^ h >> 14 }
/// In the spa at all, its door included.
pub fn inside(p: V) -> bool { (9.2..30.9).contains(&p[0]) && (0.9..12.7).contains(&p[1]) && (6.4..9.4).contains(&p[2]) }
// ---- what he can do here
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Use { Pool(usize), Cold, Cedar(usize), Steam(usize), Bed(usize), Table, Rain(usize), Juice }
pub const NAMES: [&str; 3] = ["Aube", "Brume", "Lune"];
/// From the pool a man looks at the wall of waves: his seats in this order.
const HIS: [usize; 4] = [4, 5, 1, 2];
impl Use {
    pub fn say(self) -> String { match self { Use::Pool(_) => "Slip into the warm pool".into(), Use::Cold => "Take the cold plunge".into(), Use::Cedar(_) => "Sit in the sauna".into(), Use::Steam(_) => "Sit in the steam".into(), Use::Bed(_) => "Lie down".into(), Use::Table => "Get a massage".into(), Use::Rain(i) => format!("Shower   {}", NAMES[i]), Use::Juice => "A fresh juice, with our compliments".into() } }
    pub fn done(self) -> &'static str { match self { Use::Pool(_) | Use::Cold => "Get out", Use::Rain(_) => "Step out", Use::Juice => "Put the glass down", _ => "Get up" } }
    pub fn act(self) -> &'static str { match self { Use::Pool(_) | Use::Cold => "prop_hottub_sitin", Use::Cedar(_) | Use::Steam(_) => "sit_bench", Use::Bed(_) => "lying_beachchair_sunbathe", Use::Table => "lying_beachchair_flat_sunbathe_facedown", Use::Rain(_) => "prop_beachshower_wash", Use::Juice => "stand_drink" } }
    /// Where he is and what he faces while he uses it.
    pub fn spot(self, s: &Settings) -> (V, [f32; 2]) {
        let up = |(p, l): (V, [f32; 2]), h: f32, back: f32| ([p[0] - l[0] * back, p[1] - l[1] * back, p[2] + h], l);
        match self { Use::Pool(i) => up(SOAK[i], s.tub, 0.0), Use::Cold => up(COLD, s.tub, 0.0), Use::Cedar(i) => up((CEDAR[i].0, CEDAR[i].1), s.bench, 0.0), Use::Steam(i) => up((STEAM[i].0, STEAM[i].1), s.bench, 0.0), Use::Bed(i) => up((BEDS[i].0, BEDS[i].1), s.bed, s.back), Use::Table => up((TABLE.0, TABLE.1), s.table, s.lie), Use::Rain(i) => ([RAIN[i][0], RAIN[i][1] - 0.02, RAIN[i][2]], [0.0, -1.0]), Use::Juice => (ORDER, [0.0, 1.0]) }
    }
    /// Where he stands when he has had enough.
    pub fn out(self) -> (V, [f32; 2]) { match self { Use::Pool(_) => (POOL_STEP, [0.0, 1.0]), Use::Cold => (COLD_STEP, [0.0, -1.0]), Use::Cedar(i) => (CEDAR[i].2, [0.0, 1.0]), Use::Steam(i) => (STEAM[i].2, [0.0, 1.0]), Use::Bed(i) => (BEDS[i].2, [-1.0, 0.0]), Use::Table => (TABLE.2, [0.0, 1.0]), Use::Rain(i) => ([RAIN[i][0], 9.55, FLOOR], [0.0, -1.0]), Use::Juice => (ORDER, [0.0, 1.0]) } }
    /// How high the water comes above his feet, in metres.
    pub fn wet(self) -> f32 { match self { Use::Pool(_) | Use::Cold => 1.35, Use::Rain(_) => 2.0, Use::Cedar(_) => 0.0, Use::Steam(_) => 0.9, _ => 0.0 } }
    /// Is he moved, so that the picture goes dark for a moment?
    pub fn moved(self) -> bool { self != Use::Juice }
}
/// What he is asked where he stands: `taken` says whether somebody has it.
pub fn asks(p: V, taken: impl Fn(Use) -> bool) -> Option<Use> {
    if !inside(p) { return None } let on = (p[2] - FLOOR).abs() < 0.9; if !on { return None }
    for i in 0..3 { if (p[0] - RAIN[i][0]).abs() < 0.72 && (9.55..12.0).contains(&p[1]) && !taken(Use::Rain(i)) { return Some(Use::Rain(i)) } }
    if gap(p, COLD_STEP) < 0.95 && !taken(Use::Cold) { return Some(Use::Cold) }
    if gap(p, POOL_STEP) < 1.25 { if let Some(&i) = HIS.iter().find(|&&i| !taken(Use::Pool(i))) { return Some(Use::Pool(i)) } }
    let near = |l: &[(V, [f32; 2], V)], most: f32, make: &dyn Fn(usize) -> Use| (0..l.len()).filter(|&i| !taken(make(i))).map(|i| (gap(p, l[i].2), i)).filter(|g| g.0 < most).min_by(|a, b| a.0.total_cmp(&b.0)).map(|g| make(g.1));
    if (17.5..21.15).contains(&p[0]) && (1.9..4.95).contains(&p[1]) { return near(&CEDAR, 1.6, &Use::Cedar) }
    if (21.3..25.1).contains(&p[0]) && (1.9..4.95).contains(&p[1]) { return near(&STEAM, 1.6, &Use::Steam) }
    if (25.35..30.5).contains(&p[0]) && (1.9..5.9).contains(&p[1]) { return (!taken(Use::Table)).then_some(Use::Table) }
    if (25.9..27.75).contains(&p[0]) && (7.2..12.0).contains(&p[1]) { return near(&BEDS, 0.85, &Use::Bed) }
    if (17.6..20.0).contains(&p[0]) && (9.35..10.45).contains(&p[1]) { return Some(Use::Juice) }
    None
}
// ---- the order of things
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Step { Closing, In, Shutting, Opening }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Do { Nothing, Enter, Again, Leave, Done }
/// One visit to one place: a short dark moment, he is there, and back again.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Stay { pub of: Use, pub step: Step, pub t: f32, idle: f32, tries: u8, pub wet: f32 }
impl Stay {
    pub fn new(of: Use) -> Stay { Stay { of, step: Step::Closing, t: 0.0, idle: 0.0, tries: 0, wet: 0.0 } }
    /// One picture later. `busy`: the game says that he is at it. `enough`: he wants out.
    pub fn tick(&mut self, dt: f32, busy: bool, enough: bool) -> Do {
        self.t += dt;
        match self.step {
            Step::Closing => if self.t >= if self.of.moved() { 0.28 } else { 0.0 } { self.step = Step::In; self.t = 0.0; Do::Enter } else { Do::Nothing },
            Step::In => {
                if self.of.wet() > 0.0 { self.wet = (self.wet + dt / 4.0).min(1.0); } if busy { self.idle = 0.0; } else { self.idle += dt; }
                if enough && self.t > 0.7 { self.step = Step::Shutting; self.t = 0.0; return Do::Nothing }
                if self.idle > 2.8 && self.tries < 2 { self.tries += 1; self.idle = 0.0; return Do::Again } Do::Nothing }
            Step::Shutting => if self.t >= if self.of.moved() { 0.26 } else { 0.0 } { self.step = Step::Opening; self.t = 0.0; Do::Leave } else { Do::Nothing },
            Step::Opening => if self.t > 0.55 { Do::Done } else { Do::Nothing },
        }
    }
    pub fn dark(&self) -> f32 { if !self.of.moved() { return 0.0 } match self.step { Step::Closing => (self.t / 0.24).clamp(0.0, 1.0), Step::In => (1.0 - (self.t - 0.55) / 0.5).clamp(0.0, 1.0), Step::Shutting => (self.t / 0.22).clamp(0.0, 1.0), Step::Opening => (1.0 - (self.t - 0.12) / 0.4).clamp(0.0, 1.0) } }
}
// ---- water and steam
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Part { Vapour, Mist, Foam, Burst, Rain(usize), Veil(usize) }
/// One effect of the game: `flow` is the number that follows its strength.
pub struct Jet { pub part: Part, pub pack: &'static str, pub name: &'static str, pub at: V, pub turn: V, pub scale: f32, pub set: &'static [(&'static str, f32)], pub flow: (&'static str, f32) }
const HALF: f32 = std::f32::consts::PI;
const fn drops(i: usize, x: f32, d: f32) -> Jet { Jet { part: Part::Rain(i), pack: "scr_water", name: "scr_liquid_water_shower", at: [RAIN[i][0] + x, RAIN[i][1] + d, 9.545], turn: [HALF, 0.0, 0.0], scale: 1.0, set: &[], flow: ("pressure", 1.0) } }
const fn steam(part: Part, at: V, scale: f32) -> Jet { Jet { part, pack: "ent_core_amb", name: "ent_amb_steam_vent", at, turn: [0.0; 3], scale, set: &[("lifetime", 1.0), ("radius", 1.0), ("speed", 0.05)], flow: ("opacity", 0.9) } }
/// The thick kind (seen 23 Dec 22:36: the other one hardly shows in a room; this one also comes through the floor, in slow folds with the shimmer of heat).
const fn cloud(part: Part, at: V, scale: f32) -> Jet { Jet { part, pack: "ent_core_amb", name: "ent_amb_steam_manhole", at, turn: [0.0; 3], scale, set: &[("lifetime", 1.0), ("opacity", 1.0)], flow: ("density", 1.0) } }
const fn foam(x: f32, d: f32, scale: f32) -> Jet { Jet { part: Part::Foam, pack: "ent_core_amb", name: "ent_amb_water_jacuzzi", at: [x, d, 7.632], turn: [0.0; 3], scale, set: &[], flow: ("pressure", 1.0) } }
/// What shall be seen at the knees begins under the floor: a plume shows only from about 1.2 m above its source.
pub const JETS: [Jet; 40] = [
    cloud(Part::Vapour, [22.30, 2.60, 5.90], 3.0), cloud(Part::Vapour, [23.30, 3.60, 5.90], 3.0), cloud(Part::Vapour, [24.30, 2.60, 5.90], 3.0), cloud(Part::Vapour, [22.40, 4.20, 6.50], 3.0), cloud(Part::Vapour, [24.20, 4.30, 6.50], 3.0),
    cloud(Part::Vapour, [23.20, 2.20, 7.05], 3.0), cloud(Part::Vapour, [24.10, 3.40, 7.05], 2.5),
    steam(Part::Mist, [12.05, 4.40, 7.62], 1.5), steam(Part::Mist, [14.70, 3.70, 7.62], 1.5), steam(Part::Mist, [13.37, 4.90, 7.62], 1.3),
    foam(11.20, 3.05, 0.85), foam(15.54, 3.05, 0.85), foam(13.37, 4.05, 0.60),
    cloud(Part::Burst, [18.09, 3.59, 6.90], 2.4), cloud(Part::Burst, [18.20, 3.45, 7.50], 2.2), cloud(Part::Burst, [18.50, 3.20, 7.90], 2.0),
    cloud(Part::Veil(0), [13.26, 11.10, 6.20], 1.6), cloud(Part::Veil(1), [14.80, 11.10, 6.20], 1.6), cloud(Part::Veil(2), [16.33, 11.10, 6.20], 1.6),
    drops(0, 0.0, 0.0), drops(0, 0.26, 0.0), drops(0, -0.26, 0.0), drops(0, 0.13, 0.225), drops(0, -0.13, 0.225), drops(0, 0.13, -0.225), drops(0, -0.13, -0.225),
    drops(1, 0.0, 0.0), drops(1, 0.26, 0.0), drops(1, -0.26, 0.0), drops(1, 0.13, 0.225), drops(1, -0.13, 0.225), drops(1, 0.13, -0.225), drops(1, -0.13, -0.225),
    drops(2, 0.0, 0.0), drops(2, 0.26, 0.0), drops(2, -0.26, 0.0), drops(2, 0.13, 0.225), drops(2, -0.13, 0.225), drops(2, 0.13, -0.225), drops(2, -0.13, -0.225)];
/// How strong each part is, 0 to 1.
#[derive(Clone, Copy, Default, Debug)] pub struct Flow { pub here: f32, pub burst: f32, pub rain: [f32; 3], pub veil: [f32; 3], gone: [f32; 3], pub on: [bool; 3] }
impl Flow {
    /// `him`: where he stands (None: not here); `under`: the shower he washes in.
    pub fn step(&mut self, him: Option<V>, under: Option<usize>, dt: f32) {
        let near = him.is_some_and(|p| gap(p, MIDDLE) < 19.0 && (p[2] - FLOOR).abs() < 3.0); let to = |v: &mut f32, up: bool, come: f32, go: f32| { *v = if up { (*v + dt / come).min(1.0) } else { (*v - dt / go).max(0.0) }; };
        to(&mut self.here, near, 1.5, 0.8); to(&mut self.burst, false, 1.0, 16.0);
        for i in 0..3 { let stands = under == Some(i) || him.is_some_and(|p| (p[0] - RAIN[i][0]).abs() < 0.70 && (10.25..12.0).contains(&p[1]) && (p[2] - FLOOR).abs() < 0.8); self.gone[i] = if stands { 0.0 } else { self.gone[i] + dt }; self.on[i] = stands || self.on[i] && self.gone[i] < 1.2; to(&mut self.rain[i], self.on[i], 0.7, 0.5); to(&mut self.veil[i], self.on[i], 7.0, 8.0); }
    }
    pub fn pour(&mut self) { self.burst = 1.0; }
    pub fn of(&self, p: Part, s: &Settings) -> f32 { match p { Part::Vapour => self.here * s.steam, Part::Mist => self.here * s.mist, Part::Foam => self.here * s.foam, Part::Burst => (self.burst * 1.15).min(1.0) * s.steam.max(0.4), Part::Rain(i) => self.rain[i] * s.rain, Part::Veil(i) => self.veil[i] * (s.mist * 2.0).min(1.0) } }
}
// ---- who else is there
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Role { Guest(Use), Hands, Juicer }
pub const ROLES: [Role; 8] = [Role::Juicer, Role::Guest(Use::Pool(0)), Role::Guest(Use::Bed(2)), Role::Hands, Role::Guest(Use::Pool(3)), Role::Guest(Use::Steam(2)), Role::Guest(Use::Bed(0)), Role::Guest(Use::Cedar(0))];
/// Not an activity of the game but its recordings of somebody who rubs a thing before him with both hands (its own activity does not begin here).
pub const KNEAD: &str = "knead";
/// What one of them does; `client`: he lies on the table.
pub fn does(r: Role, woman: bool, turn: u32, client: bool) -> &'static str { match r { Role::Juicer => ["stand_shopkeeper", "stand_wait"][(turn % 2) as usize], Role::Hands => if client { KNEAD } else { "stand_wait" }, Role::Guest(Use::Pool(_)) => if woman != (turn % 2 == 0) { "prop_hottub_sitin" } else { "prop_hottub_sitin_drink" }, Role::Guest(u) => u.act() } }
/// Where they stand: while he lies on the table she goes to his shoulders.
pub fn stands(r: Role, s: &Settings, client: bool) -> (V, [f32; 2]) { match r { Role::Juicer => JUICER, Role::Hands => { let (p, l) = HANDS; ([p[0] - l[0] * if client { s.reach } else { 0.0 }, p[1] - if client { 0.50 } else { 0.0 }, p[2]], l) } Role::Guest(u) => u.spot(s) } }
/// People of the pool deck: the first ones of each list are dressed for water, the last ones have a shirt or a cap on.
pub const WOMEN: [u64; 6] = [0xAC4BAF73C30F4990, 0x21B70666A2511C22, 0xE81F045CEE8719B0, 0xA6FFE863FF226DFF, 0x501AD647ECB69ED3, 0x88CAB7C4D35409AE];
pub const MEN: [u64; 5] = [0x6711F5ABD530E273, 0x713815A915DB4A0A, 0xAD10AAE9DA5F8EBE, 0xF65CF1AC7DC16C98, 0xE1CDD04DE0213000];
pub const STAFF: u64 = 0xEE01AF7D857B53A9;
/// Who comes to a place; `here`: the looks that are here already (nobody meets a twin).
pub fn looks(i: usize, turn: u32, here: &[u64]) -> (u64, bool) {
    let Role::Guest(u) = ROLES[i] else { return (STAFF, false) }; let wet = matches!(u, Use::Pool(_) | Use::Steam(_) | Use::Cedar(_) | Use::Cold); let k = mix(i as u32 + 3, turn) as usize; let woman = (i + turn as usize) % 2 == 0;
    let of = |l: &[u64], n: usize| { let n = if wet { n } else { l.len() }; (0..n).map(|j| l[(k + j) % n]).find(|m| !here.contains(m)) };
    let (a, b) = (of(&WOMEN, 4), of(&MEN, 3)); match (woman, a, b) { (true, Some(m), _) | (false, Some(m), None) => (m, true), (_, _, Some(m)) => (m, false), _ => (if woman { WOMEN[k % 4] } else { MEN[k % 3] }, woman) }
}
// ---- settings
#[derive(Clone, PartialEq, Debug)] pub struct Settings { pub on: bool, pub steam: f32, pub mist: f32, pub foam: f32, pub rain: f32, pub drop: f32, pub spread: f32, pub guests: usize, pub sound: f32, pub tub: f32, pub bench: f32, pub bed: f32, pub back: f32, pub table: f32, pub lie: f32, pub reach: f32, pub lines: bool, pub say: bool, pub todo: String }
impl Default for Settings { fn default() -> Self { Settings { on: true, steam: 0.9, mist: 0.22, foam: 0.7, rain: 0.42, drop: 0.8, spread: 0.2, guests: 8, sound: 1.0, tub: 0.0, bench: 0.0, bed: 0.0, back: 0.0, table: 0.0, lie: -0.2, reach: -0.24, lines: false, say: false, todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings { let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(char::is_whitespace) else { continue }; let v = v.trim(); let n = v.parse::<f32>().ok().filter(|n| n.is_finite()); let yes = matches!(v, "1" | "yes" | "on");
    match (k, n) { ("on", _) => s.on = yes, ("say", _) => s.say = yes, ("lines", _) => s.lines = yes, ("do", _) => s.todo = v.into(), ("steam", Some(n)) => s.steam = n.clamp(0.0, 1.0), ("mist", Some(n)) => s.mist = n.clamp(0.0, 1.0), ("foam", Some(n)) => s.foam = n.clamp(0.0, 1.0), ("rain", Some(n)) => s.rain = n.clamp(0.05, 1.0), ("drop", Some(n)) => s.drop = n.clamp(0.2, 4.0), ("spread", Some(n)) => s.spread = n.clamp(0.0, 1.0), ("guests", Some(n)) => s.guests = (n.max(0.0) as usize).min(ROLES.len()), ("sound", Some(n)) => s.sound = n.clamp(0.0, 1.0),
        ("tub", Some(n)) => s.tub = n.clamp(-0.6, 0.6), ("bench", Some(n)) => s.bench = n.clamp(-0.6, 0.6), ("bed", Some(n)) => s.bed = n.clamp(-0.6, 0.6), ("back", Some(n)) => s.back = n.clamp(-0.8, 0.8), ("table", Some(n)) => s.table = n.clamp(-0.6, 0.6), ("lie", Some(n)) => s.lie = n.clamp(-0.6, 0.6), ("reach", Some(n)) => s.reach = n.clamp(-0.5, 0.5), _ => {} } } s } }
/// An order of a test run: "pool 4", "cold", "sauna 1", "steam 2", "bed 1", "table", "shower 2", "juice".
pub fn order(w: &[&str]) -> Option<Use> { let n = w.get(1).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0); Some(match *w.first()? { "pool" => Use::Pool(n.min(5)), "cold" => Use::Cold, "sauna" => Use::Cedar(n.min(4)), "steam" => Use::Steam(n.min(4)), "bed" => Use::Bed(n.min(3)), "table" => Use::Table, "shower" => Use::Rain(n.min(2)), "juice" => Use::Juice, _ => return None }) }
#[cfg(test)]
mod tests {
    use super::*; const F: f32 = 1.0 / 60.0; const NOBODY: fn(Use) -> bool = |_| false;
    fn all() -> Vec<Use> { let mut v = vec![Use::Cold, Use::Table, Use::Juice]; for i in 0..6 { v.push(Use::Pool(i)); } for i in 0..5 { v.push(Use::Cedar(i)); v.push(Use::Steam(i)); } for i in 0..4 { v.push(Use::Bed(i)); } for i in 0..3 { v.push(Use::Rain(i)); } v }
    #[test] fn every_place_is_offered_where_one_gets_up_from_it() {
        for u in all() { let (o, _) = u.out(); assert!(inside(o), "{u:?}"); let a = asks(o, NOBODY); match u { Use::Pool(_) => assert!(matches!(a, Some(Use::Pool(_)))), Use::Cedar(_) => assert!(matches!(a, Some(Use::Cedar(_)))), Use::Steam(_) => assert!(matches!(a, Some(Use::Steam(_)))), _ => assert_eq!(a, Some(u)) } let (p, l) = u.spot(&Settings::default()); assert!(inside(p) && (l[0].hypot(l[1]) - 1.0).abs() < 0.01, "{u:?}"); }
        assert_eq!(asks([25.19, 11.0, FLOOR], NOBODY), None); assert_eq!(asks([20.3, 9.9, 12.0], NOBODY), None); assert_eq!(asks([5.0, 14.0, FLOOR], NOBODY), None);
    }
    #[test] fn a_taken_place_is_not_offered() {
        let t = |u: Use| matches!(u, Use::Pool(4) | Use::Bed(1) | Use::Table | Use::Cold); assert_eq!(asks(POOL_STEP, t), Some(Use::Pool(5))); assert_eq!(asks(TABLE.2, t), None); assert_eq!(asks(COLD_STEP, t), None); assert_ne!(asks(BEDS[1].2, t), Some(Use::Bed(1))); assert_eq!(asks(POOL_STEP, |u| matches!(u, Use::Pool(_))), None);
        // the guests leave him a place of every kind
        let g = |u: Use| ROLES.contains(&Role::Guest(u)); for p in [POOL_STEP, CEDAR[1].2, STEAM[1].2, BEDS[1].2, BEDS[3].2] { assert!(asks(p, g).is_some(), "{p:?}"); }
    }
    #[test] fn he_goes_in_stays_and_comes_out() {
        for u in all() { let mut s = Stay::new(u); let mut said = vec![]; let mut t = 0.0; let mut most = 0f32; loop { let d = s.tick(F, t > 1.0 && t < 12.0, t > 10.0 && t < 10.1); t += F; most = most.max(s.dark()); if t > 2.0 && t < 9.9 { assert_eq!((s.dark(), s.step), (0.0, Step::In)); } if d != Do::Nothing { said.push(d); } if d == Do::Done { break } assert!(t < 14.0); } assert_eq!(said, [Do::Enter, Do::Leave, Do::Done]); assert_eq!(most >= 1.0, u.moved()); assert_eq!(s.wet > 0.9, u.wet() > 0.0); }
        let mut s = Stay::new(Use::Cold); let n = (0..1200).filter(|_| s.tick(F, false, false) == Do::Again).count(); assert_eq!(n, 2);
    }
    #[test] fn the_rain_begins_when_he_steps_in_and_stops_behind_him() {
        let mut w = Flow::default(); for _ in 0..240 { w.step(Some([14.8, 9.6, FLOOR]), None, F); } assert_eq!((w.rain, w.here), ([0.0; 3], 1.0)); for _ in 0..60 { w.step(Some([14.9, 10.9, FLOOR]), None, F); } assert_eq!(w.rain, [0.0, 1.0, 0.0]); for _ in 0..60 { w.step(Some([14.8, 9.6, FLOOR]), None, F); } assert_eq!(w.rain[1], 1.0); for _ in 0..80 { w.step(Some([14.8, 9.6, FLOOR]), None, F); } assert_eq!(w.rain[1], 0.0);
        w.pour(); w.step(Some(CEDAR[0].2), None, F); assert!(w.of(Part::Burst, &Settings::default()) > 0.5); for _ in 0..1200 { w.step(None, None, F); } assert_eq!((w.burst, w.here), (0.0, 0.0));
        for j in &JETS { assert!(inside([j.at[0], j.at[1], 8.0]) && (5.9..9.6).contains(&j.at[2]), "{:?}", j.part); }
    }
    #[test] fn nobody_meets_a_twin_and_the_water_is_for_swimmers() {
        for t0 in 0..40u32 { let mut here: Vec<u64> = vec![]; for (i, r) in ROLES.iter().enumerate() { if !matches!(r, Role::Guest(_)) { continue } let (k, w) = looks(i, mix(t0, i as u32) % 50, &here); assert!(!here.contains(&k), "{t0} {i}"); assert_eq!(w, WOMEN.contains(&k)); if matches!(r, Role::Guest(Use::Pool(_) | Use::Steam(_) | Use::Cedar(_))) { assert!(WOMEN[..4].contains(&k) || MEN[..3].contains(&k)); } here.push(k); } }
    }
    #[test] fn the_settings_hold_and_orders_are_understood() {
        let s = Settings::read("on yes\nsteam 3\nguests 99\nbench -0.05 # lower\ndo pool 4\nsay yes\nlines no"); assert_eq!((s.steam, s.guests, s.bench, s.say, s.lines, s.todo.as_str()), (1.0, 8, -0.05, true, false, "pool 4")); assert_eq!(order(&["shower", "2"]), Some(Use::Rain(2))); assert_eq!(order(&["nothing"]), None); assert_eq!(Settings::read(""), Settings::default());
        for i in 0..ROLES.len() { for t in 0..4 { let (k, w) = looks(i, t, &[]); assert!(k != 0); assert!(!does(ROLES[i], w, t, t % 2 == 0).is_empty()); let (p, _) = stands(ROLES[i], &s, t % 2 == 0); assert!(inside(p)); } }
        let p = [19.3, 4.1, 7.03]; let q = local(world(p)); assert!((0..3).all(|i| (p[i] - q[i]).abs() < 0.01));
    }
}

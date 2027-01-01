//! His wardrobe in the penthouse ("I have no access to my closet in my penthouse", 31 December 2026), without the game: where it stands and how its doors swing, what hangs in it, the order of
//! things when he opens it, and the lines in the corner. The wardrobe is the other agent's HOME-152 (models/home152); whatever he buys in the shop downstairs hangs in it from then on.
use crate::plan::{gap, Item, Rail, V};
/// The middle of it on the floor; its front looks to the bed. A model whose y looks into it has this turn in the world.
pub const STANDS: V = [-62.39, 106.09, 26.796]; pub const TURN: f32 = 1.221_730_5;
/// The two leaves: model, hinge, which way they swing out; and all its lights.
pub const LEAVES: [(u64, V, f32); 2] = [(0xCC441AA00283DDB8, [-61.852, 107.135, 26.831], -1.0), (0x618BF2F386A62B52, [-61.852, 105.045, 26.831], 1.0)];
/** what hangs and lies in it: put up with the doors, and only to be seen while they stand open */ pub const HANGS: u64 = 0x506ADFA15BC80A1A; pub const LIGHTS: u64 = 0x7942D22CAAE8B55F;
/// How far they open (a right angle and no more), and how long that takes.
pub const WIDE: f32 = 1.55; pub const SWING: f32 = 1.25;
/// Where he stands before it.
pub const MARK: V = [-61.02, 106.09, 26.790];
/// Near enough to open it.
pub fn before(p: V) -> bool { (-61.80..-60.25).contains(&p[0]) && (p[1] - STANDS[1]).abs() < 1.20 && (p[2] - STANDS[2]).abs() < 0.9 }
pub fn far(p: V) -> f32 { gap(p, STANDS) + 2.0 * (p[2] - STANDS[2]).abs() }
/// From nothing to all of it without a jerk.
pub fn ease(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Rack { /** whole outfits: as he came, and those he has put away here */ Outfits, Of(Rail) }
pub const RACKS: [Rack; 9] = [Rack::Outfits, Rack::Of(Rail::Suits), Rack::Of(Rail::Jackets), Rack::Of(Rail::Hoods), Rack::Of(Rail::Caps), Rack::Of(Rail::Shades), Rack::Of(Rail::Watches), Rack::Of(Rail::Sneakers), Rack::Of(Rail::Loafers)];
impl Rack { pub fn say(self) -> &'static str { match self { Rack::Outfits => "Outfits", Rack::Of(r) => r.say() } } }
/// What hangs there from the first day, a present of the house.
pub const HOUSE: [&str; 17] = ["The Champ's hoodie, white", "House hoodie, midnight", "Zip hoodie, black", "Leather jacket, black", "Satin bomber, black", "Denim jacket, washed", "Evening suit, black", "Velvet suit, midnight", "Smoking robe, black velvet", "House cap, black", "Panama hat, cream", "Aviators, black", "Classics, black", "Steel diver, silver dial", "Court low, white", "Runner, silver", "Derby, dark brown"];
/// What hangs on a rack: his own things and the house's.
pub fn hangs(r: Rail, have: &[String]) -> Vec<&'static Item> { r.goods().iter().filter(|i| HOUSE.contains(&i.name) || have.iter().any(|h| h == i.name)).collect() }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Step { /** the picture goes dark */ Dark, /** he stands before it, the doors swing open */ Opening, /** he has turned round, the clothes behind him */ Choosing, /** dark again */ Away, /** he is his own man again, the doors swing shut behind him */ Back }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Key { Left, Right, Up, Down, Yes, Back, Keep }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Do { Nothing, /** put him before it */ Enter, /** he turns round to the room */ Face, /** something else is chosen */ Wear, /** this outfit is put away */ Keep, /** out of it; with what he has chosen, or as he was */ Leave(bool), Done }
/// One visit. `at`: what is chosen on every rack, 0 for nothing (on the first: as he came).
#[derive(Clone, PartialEq, Debug)] pub struct Visit { pub rack: usize, pub at: [usize; RACKS.len()], pub step: Step, pub t: f32, pub turn: f32, pub kept: f32, wears: bool }
const DARK: f32 = 0.28; const LOOKS_IN: f32 = 1.75;
impl Visit {
    pub fn new(rack: usize) -> Visit { Visit { rack: rack % RACKS.len(), at: [0; RACKS.len()], step: Step::Dark, t: 0.0, turn: 0.0, kept: 9.0, wears: false } }
    fn to(&mut self, s: Step) { self.step = s; self.t = 0.0; }
    /// What he has just taken goes over what he took before: a suit takes the place of a jacket or a hoodie, a jacket of a hoodie, a hoodie of a jacket (a suit's trousers stay under both), an outfit of
    /// everything. Until 31 December 2026 a hoodie chosen first stayed on over every suit.
    fn over(&mut self) {
        if self.at[self.rack] == 0 { return }
        let gone: &[Rail] = match RACKS[self.rack] { Rack::Outfits => &crate::plan::RAILS, Rack::Of(Rail::Suits) => &[Rail::Jackets, Rail::Hoods], Rack::Of(Rail::Jackets) => &[Rail::Hoods], Rack::Of(Rail::Hoods) => &[Rail::Jackets], _ => &[] };
        for (k, r) in RACKS.iter().enumerate() { if matches!(r, Rack::Of(r) if gone.contains(r)) { self.at[k] = 0; } }
    }
    /// Are the doors open, or on their way?
    pub fn open(&self) -> bool { matches!(self.step, Step::Opening | Step::Choosing | Step::Away) }
    /// `many`: how many things each rack has beside "nothing". `full`: no more outfits can be put away.
    pub fn tick(&mut self, dt: f32, many: &[usize; RACKS.len()], full: bool, key: Option<Key>, stick: f32) -> Do {
        self.t += dt; self.kept += dt;
        match self.step {
            Step::Dark => if self.t > DARK { self.to(Step::Opening); Do::Enter } else { Do::Nothing },
            Step::Opening => if self.t > LOOKS_IN + DARK { self.to(Step::Choosing); self.turn = 0.0; Do::Face } else { Do::Nothing },
            Step::Choosing => {
                self.turn += stick * dt * 2.6; let n = many[self.rack] + 1;
                match key {
                    Some(Key::Right) if n > 1 => { self.at[self.rack] = (self.at[self.rack] + 1) % n; self.over(); Do::Wear }
                    Some(Key::Left) if n > 1 => { self.at[self.rack] = (self.at[self.rack] + n - 1) % n; self.over(); Do::Wear }
                    Some(k @ (Key::Up | Key::Down)) => { let l = RACKS.len(); for _ in 0..l { self.rack = if k == Key::Down { (self.rack + 1) % l } else { (self.rack + l - 1) % l }; if self.rack == 0 || many[self.rack] > 0 { break } } Do::Nothing }
                    Some(Key::Keep) if !full => { self.kept = 0.0; Do::Keep }
                    Some(Key::Yes) => { self.wears = true; self.to(Step::Away); Do::Nothing }
                    Some(Key::Back) => { self.wears = false; self.to(Step::Away); Do::Nothing }
                    _ => Do::Nothing }
            }
            Step::Away => if self.t > DARK { self.to(Step::Back); Do::Leave(self.wears) } else { Do::Nothing },
            Step::Back => if self.t > 0.55 { Do::Done } else { Do::Nothing },
        }
    }
    /// How dark the picture is.
    pub fn dark(&self) -> f32 { let up = |t: f32| (t / 0.25).clamp(0.0, 1.0); match self.step { Step::Dark | Step::Away => up(self.t), Step::Opening => (1.0 - (self.t - 0.12) / 0.35).clamp(0.0, 1.0).max(up(self.t - LOOKS_IN)), Step::Choosing => (1.0 - (self.t - 0.10) / 0.35).clamp(0.0, 1.0), Step::Back => (1.0 - (self.t - 0.10) / 0.4).clamp(0.0, 1.0) } }
    /// The lines at the lower right: the buttons (lowest), where he is, and the name of what he has on there.
    pub fn rows(&self, many: &[usize; RACKS.len()], name: &str, full: bool) -> (Vec<(&'static str, &'static str)>, String, String) {
        if self.step != Step::Choosing { return (vec![], String::new(), String::new()) }
        let mut k = vec![("A", "Wear it"), ("B", "As I was")]; if !full && self.at.iter().any(|&a| a > 0) { k.push(("X", "Put this outfit away")); } k.push(("+", "Choose"));
        let (i, n) = (self.at[self.rack], many[self.rack]); let line = if self.kept < 2.5 { "Put away in your closet".to_string() } else if i == 0 { format!("{}   {n} here", RACKS[self.rack].say()) } else { format!("{}   {i} of {n}", RACKS[self.rack].say()) };
        (k, line, name.into())
    }
}
/// The camera before him: how far off, how high the eye, how high it looks, how wide, how far to his left.
pub fn view(r: Rack) -> [f32; 5] { match r { Rack::Outfits => [2.60, 1.38, 1.02, 43.0, 0.0], Rack::Of(r) => { let mut v = r.view(); v[0] = v[0].min(2.60); if v[3] > 38.0 { v[3] = 43.0; } v } } }
/// An outfit as it stands in the file: the numbers of its pieces.
pub fn written(l: &[u32]) -> String { format!("# outfit {}", l.iter().map(|p| format!("{p:08X}")).collect::<Vec<_>>().join(" ")) }
pub fn outfits(t: &str) -> Vec<Vec<u32>> { t.lines().filter_map(|l| l.trim().strip_prefix("# outfit ")).map(|l| l.split_whitespace().filter_map(|w| u32::from_str_radix(w, 16).ok()).collect::<Vec<_>>()).filter(|v: &Vec<u32>| (1..40).contains(&v.len())).take(MOST).collect() }
/// So many outfits can be put away.
pub const MOST: usize = 8;
#[cfg(test)]
mod tests {
    use super::*; const F: f32 = 1.0 / 60.0; use crate::plan::RAILS;
    fn many() -> [usize; 9] { std::array::from_fn(|k| match RACKS[k] { Rack::Outfits => 0, Rack::Of(r) => hangs(r, &[]).len() }) }
    fn run(v: &mut Visit, secs: f32, key: Option<Key>) -> Vec<Do> { let m = many(); let mut o = vec![]; let mut k = key; let mut t = 0.0; while t < secs { let d = v.tick(F, &m, false, k.take(), 0.0); if d != Do::Nothing { o.push(d); } if d == Do::Done { break } t += F; } o }
    #[test] fn it_stands_where_the_old_one_stood_and_its_doors_miss_the_bed() {
        assert!(before(MARK)); assert!(!before([-58.0, 106.09, 26.79]) && !before([-61.0, 108.9, 26.79]) && !before([-61.0, 106.09, 4.5]));
        // the leaves are 1.04 m wide and swing about their hinges: their tips when shut meet in the middle, and when open they stand before the hinges, short of the bed (its side is at x -60.3)
        for (_, h, s) in LEAVES { assert!(((h[1] - STANDS[1]).abs() - 1.045).abs() < 1e-3); assert!((h[1] - STANDS[1]).signum() == -s); let tip = h[0] + 1.041 * WIDE.sin(); assert!(tip < -60.75, "{tip}"); } assert!(MARK[0] > LEAVES[0].1[0] + 0.6);
    }
    #[test] fn the_house_has_hung_something_on_every_rack() { for r in RAILS { assert!(!hangs(r, &[]).is_empty(), "{r:?}"); } let all: Vec<&str> = RAILS.iter().flat_map(|r| r.goods()).map(|i| i.name).collect(); for h in HOUSE { assert!(all.contains(&h), "{h}"); } let n = hangs(Rail::Jackets, &[]).len(); assert_eq!(hangs(Rail::Jackets, &["Suede bomber, sand".into(), "nothing".into()]).len(), n + 1); }
    #[test] fn he_opens_chooses_and_leaves() {
        let mut v = Visit::new(0); assert!(!v.open()); assert_eq!(run(&mut v, 2.6, None), [Do::Enter, Do::Face]); assert_eq!((v.step, v.open()), (Step::Choosing, true)); run(&mut v, 0.6, None); assert_eq!(v.dark(), 0.0);
        // no outfit is put away yet: right does nothing there; down goes to the suits
        assert_eq!(run(&mut v, 0.1, Some(Key::Right)), []); assert_eq!(run(&mut v, 0.1, Some(Key::Down)), []); assert_eq!(RACKS[v.rack], Rack::Of(Rail::Suits)); assert_eq!(run(&mut v, 0.1, Some(Key::Right)), [Do::Wear]); assert_eq!(v.at[1], 1); let (k, line, _) = v.rows(&many(), "x", false); assert!(k.iter().any(|k| k.0 == "X") && line.starts_with("Evening wear   1 of"));
        assert_eq!(run(&mut v, 0.1, Some(Key::Left)), [Do::Wear]); assert_eq!(v.at[1], 0); run(&mut v, 0.1, Some(Key::Up)); assert_eq!(v.rack, 0); run(&mut v, 0.1, Some(Key::Up)); assert_eq!(RACKS[v.rack], Rack::Of(Rail::Loafers)); assert_eq!(run(&mut v, 0.1, Some(Key::Keep)), [Do::Keep]); assert!(v.rows(&many(), "x", false).1.starts_with("Put away"));
        assert_eq!(run(&mut v, 3.0, Some(Key::Yes)), [Do::Leave(true), Do::Done]); assert!(!v.open());
        let mut v = Visit::new(3); run(&mut v, 3.0, None); assert_eq!(run(&mut v, 3.0, Some(Key::Back)), [Do::Leave(false), Do::Done]);
    }
    #[test] fn what_he_takes_last_is_what_he_wears() {
        let mut v = Visit::new(1); run(&mut v, 3.0, None); let at = |v: &Visit, r: Rail| v.at[RACKS.iter().position(|q| *q == Rack::Of(r)).unwrap()];
        run(&mut v, 0.1, Some(Key::Right)); run(&mut v, 0.1, Some(Key::Down)); run(&mut v, 0.1, Some(Key::Right)); assert_eq!((at(&v, Rail::Suits), at(&v, Rail::Jackets), at(&v, Rail::Hoods)), (1, 1, 0));
        run(&mut v, 0.1, Some(Key::Down)); run(&mut v, 0.1, Some(Key::Right)); assert_eq!((at(&v, Rail::Suits), at(&v, Rail::Jackets), at(&v, Rail::Hoods)), (1, 0, 1));
        // back to the suits: the next one, and nothing over it; what is on the other racks stays
        run(&mut v, 0.1, Some(Key::Down)); run(&mut v, 0.1, Some(Key::Right)); for _ in 0..3 { run(&mut v, 0.1, Some(Key::Up)); } assert_eq!(RACKS[v.rack], Rack::Of(Rail::Suits)); run(&mut v, 0.1, Some(Key::Right)); assert_eq!((at(&v, Rail::Suits), at(&v, Rail::Jackets), at(&v, Rail::Hoods), at(&v, Rail::Caps)), (2, 0, 0, 1));
        let mut m = many(); m[0] = 2; run(&mut v, 0.1, Some(Key::Up)); assert_eq!(v.rack, 0); v.tick(F, &m, false, Some(Key::Right), 0.0); assert_eq!(v.at, [1, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
    #[test] fn it_is_dark_whenever_he_is_moved() { let mut v = Visit::new(0); let m = many(); let mut t = 0.0; while t < 6.0 { let was = v.dark(); let d = v.tick(F, &m, false, if (4.0..4.02).contains(&t) { Some(Key::Yes) } else { None }, 0.0); if matches!(d, Do::Enter | Do::Face | Do::Leave(_)) { assert!(was > 0.99 && v.dark() > 0.99, "{d:?} {was} {}", v.dark()); } assert!((v.dark() - was).abs() < 0.12); t += F; } }
    #[test] fn outfits_are_read_as_they_were_written() { let a = vec![0x51630872u32, 0xB92DC8D9]; let t = format!("# what he bought\nLeather jacket, black\n{}\n# outfit\n# outfit zz\n", written(&a)); assert_eq!(outfits(&t), [a]); assert_eq!(ease(0.0), 0.0); assert_eq!(ease(1.0), 1.0); }
}

//! The shop without the game: where one tries on what, the order of things in the private room, what it costs, and who else is there.
pub type V = [f32; 3];
include!("lists.in");

// The six display figures are two unanimated objects authored on the runway pivot.
// Keep them in the ordinary shop lifecycle and outside the guest headcount.
const RUNWAY_MODEL: u64 = 0x1B35A6785329CE64;
const FORM_MODELS: [u64; 2] = [0x3311C2EDB1DC305A, 0xCECA262819420510];
pub fn static_forms() -> impl Iterator<Item=(u64, V, f32)> {
    FIXED.iter().find(|q| q.0 == RUNWAY_MODEL).into_iter().flat_map(|&(_, at, turn)| {
        FORM_MODELS.into_iter().map(move |key| (key, at, turn))
    })
}

#[test]
fn runway_owns_one_pair_of_static_form_groups() {
    let panels: Vec<_> = static_forms().collect();
    assert_eq!(FIXED.iter().filter(|q| q.0 == RUNWAY_MODEL).count(), 1);
    assert_eq!(panels.len(), 2);
    assert_ne!(panels[0].0, panels[1].0);
    for (model, at, turn) in panels {
        assert!(!FIXED.iter().any(|q| q.0 == model));
        assert_eq!(at, [-57.8970, 122.3619, 4.4700]);
        assert_eq!(turn, -0.100712);
    }
}

const C: f32 = 0.9396926; const S: f32 = 0.3420201; pub const FLOOR: f32 = 4.47; pub const MIDDLE: V = [-57.90, 122.36, FLOOR];
/// The shop's own directions: along the front (towards the salons), and from the front into the room.
pub const ALONG: [f32; 2] = [0.2458, 0.9693]; pub const IN: [f32; 2] = [-0.9693, 0.2458];
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^ h >> 14 }
/// (along the front, into the room) from the middle.
pub fn own(p: V) -> [f32; 2] { let (x, d) = (p[0] - MIDDLE[0], p[1] - MIDDLE[1]); [x * ALONG[0] + d * ALONG[1], x * IN[0] + d * IN[1]] }
pub fn inside(p: V) -> bool { let q = own(p); q[0].abs() < 11.6 && q[1].abs() < 6.2 && (FLOOR - 0.6..FLOOR + 2.6).contains(&p[2]) }
// ---- what can be tried on, and where
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Rail { Hoods, Jackets, Suits, Caps, Shades, Watches, Sneakers, Loafers }
pub const RAILS: [Rail; 8] = [Rail::Hoods, Rail::Jackets, Rail::Suits, Rail::Caps, Rail::Shades, Rail::Watches, Rail::Sneakers, Rail::Loafers];
impl Rail {
    pub fn say(self) -> &'static str { match self { Rail::Hoods => "Hoodies", Rail::Jackets => "Jackets", Rail::Suits => "Evening wear", Rail::Caps => "Caps", Rail::Shades => "Sunglasses", Rail::Watches => "Watches", Rail::Sneakers => "Sneakers", Rail::Loafers => "Leather shoes" } }
    /// What hangs or stands there now.
    pub fn goods(self) -> &'static [Item] { shelves()[self as usize] }
    /// Where he stands before it, and what he looks at.
    pub fn at(self) -> (V, [f32; 2]) { let w = |i: usize| (WARES[i].2, WARES[i].3); match self { Rail::Hoods => w(0), Rail::Jackets => w(1), Rail::Caps => w(2), Rail::Suits => w(3), Rail::Watches => w(11), Rail::Shades => w(13), Rail::Sneakers => w(22), Rail::Loafers => w(23) } }
    /// How the camera sees him in the private room: how far away, how high the eye, how high it looks, how wide, and how far to the side (his left).
    pub fn view(self) -> [f32; 5] { match self { Rail::Hoods | Rail::Jackets | Rail::Suits => [2.75, 1.36, 1.08, 40.0, 0.0], Rail::Caps | Rail::Shades => [1.55, 1.68, 1.62, 26.0, 0.0], Rail::Watches => [1.10, 1.04, 0.92, 24.0, 0.27], Rail::Sneakers | Rail::Loafers => [1.95, 0.72, 0.22, 34.0, 0.0] } }
}
// ---- the shelves: a list of words, so that they can be filled anew while the game runs (what was read once stays in memory, for he may just be wearing it)
static SHELVES: std::sync::Mutex<Option<[&'static [Item]; 8]>> = std::sync::Mutex::new(None);
fn shelves() -> [&'static [Item]; 8] { let mut s = SHELVES.lock().unwrap_or_else(|e| e.into_inner()); *s.get_or_insert_with(|| filled(include_str!("goods.txt")).0) }
/// Reads the lines that begin with "piece" or "tied"; how many of them could not be read.
fn filled(t: &str) -> ([&'static [Item]; 8], usize) {
    let mut v: [Vec<Item>; 8] = Default::default(); let mut bad = 0;
    for l in t.lines() { let l = l.trim(); let mut w = l.splitn(5, char::is_whitespace); let kind = w.next().unwrap_or(""); if kind != "piece" && kind != "tied" { continue }
        let made = (|| { let r = w.next()?; let r = RAILS.iter().position(|q| format!("{q:?}").eq_ignore_ascii_case(r))?; let n = w.next()?; let price = w.next()?.parse::<u32>().ok()?; let name: &'static str = Box::leak(w.next()?.trim().to_string().into_boxed_str()); let mut n = n.split('+'); let first = n.next()?; let mut with = [0; 3]; for (k, c) in n.enumerate() { *with.get_mut(k)? = u32::from_str_radix(c, 16).ok()?; } let (id, pack) = first.split_once('/').unwrap_or((first, "0")); Some((r, if kind == "tied" { Item { id: 0, pack: 0, tied: u64::from_str_radix(id, 16).ok()?, with, name, price } } else { Item { id: u32::from_str_radix(id, 16).ok()?, pack: u32::from_str_radix(pack, 16).ok()?, tied: 0, with, name, price } })) })();
        match made { Some((r, i)) => v[r].push(i), None => bad += 1 } }
    (v.map(|l| &*Box::leak(l.into_boxed_slice())), bad)
}
/// What the game cannot bring today stays in the back of the shop. Returns what is to be said about it, if anything changed.
static AWAY: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new()); static WHOLE: std::sync::Mutex<Option<[&'static [Item]; 8]>> = std::sync::Mutex::new(None);
pub fn without(can: impl Fn(u32) -> bool) -> Option<String> {
    let now = shelves(); let mut w = WHOLE.lock().unwrap_or_else(|e| e.into_inner()); let whole = *w.get_or_insert(now); let away: Vec<u32> = whole.iter().flat_map(|l| l.iter()).filter(|i| i.id != 0 && !can(i.id)).map(|i| i.id).collect(); let mut a = AWAY.lock().unwrap_or_else(|e| e.into_inner()); if *a == away { return None }
    let new: [&'static [Item]; 8] = std::array::from_fn(|k| { let l: Vec<Item> = whole[k].iter().copied().filter(|i| !away.contains(&i.id)).collect(); if l.len() == whole[k].len() || l.is_empty() { whole[k] } else { &*Box::leak(l.into_boxed_slice()) } }); *SHELVES.lock().unwrap_or_else(|e| e.into_inner()) = Some(new); let n = away.len(); *a = away; Some(format!("{n} pieces are not to be had today: {:08X?}", *a))
}
/// New lists from the settings; without any the shelves stay as they are. Returns what is to be said about it.
pub fn fill(t: &str) -> Option<String> { if !t.lines().any(|l| matches!(l.trim().split(' ').next(), Some("piece") | Some("tied"))) { return None } let (n, bad) = filled(t); let mut s = SHELVES.lock().unwrap_or_else(|e| e.into_inner()); let old = s.unwrap_or_else(|| filled(include_str!("goods.txt")).0); let k = |i: usize| if n[i].is_empty() { old[i] } else { n[i] }; let new: [&'static [Item]; 8] = std::array::from_fn(k); if s.is_some_and(|q| q == new) { return None } *s = Some(new); *WHOLE.lock().unwrap_or_else(|e| e.into_inner()) = None; AWAY.lock().unwrap_or_else(|e| e.into_inner()).clear(); Some(format!("the shelves are filled: {:?}, {bad} lines not understood", new.map(|l| l.len()))) }
/// How much of the evening it is: 0 by day, 1 at night.
pub fn evening(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; let up = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0); if t >= 12.0 { up(18.3, 19.3) } else { 1.0 - up(5.2, 6.2) } }
/// A piece of the shop. `tied`: not a piece of the game's clothes but a thing of the house that is tied to his head.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Item { pub id: u32, pub pack: u32, pub tied: u64, /** what comes with it: the shirt beneath, the trousers, the shoes */ pub with: [u32; 3], pub name: &'static str, pub price: u32 }
/// What he is offered where he stands.
pub fn asks(p: V) -> Option<Rail> { if !inside(p) { return None } RAILS.iter().map(|&r| (gap(p, r.at().0), r)).filter(|q| q.0 < 1.05).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1) }
pub fn money(n: u32) -> String { let s = n.to_string(); let mut o = String::new(); for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push(','); } o.push(c); } format!("${o}") }
// ---- one visit to a private room
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Step { /** the picture goes dark */ Dark, /** the curtain is shut, he changes */ Changing, /** it opens */ Opening, Shown, /** it shuts */ Shutting, /** dark again */ Away, /** he is back in the shop */ Back }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Key { Left, Right, Yes, Back }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Do { Nothing, /** put him into the room */ Enter, /** this one on */ Wear(usize), Curtain(bool), Pay(usize), /** he wears it out of the shop, or gives back what is not paid */ Leave, Done }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Bill { None, Asked, Paid, Short }
#[derive(Clone, PartialEq, Debug)] pub struct Fit { pub rail: Rail, pub at: usize, next: usize, pub step: Step, pub t: f32, pub bill: Bill, pub said: f32, pub turn: f32, go: bool }
impl Fit {
    pub fn new(rail: Rail, at: usize) -> Fit { let n = rail.goods().len().max(1); Fit { rail, at: at % n, next: at % n, step: Step::Dark, t: 0.0, bill: Bill::None, said: 9.0, turn: 0.0, go: false } }
    pub fn item(&self) -> &'static Item { &self.rail.goods()[self.at] }
    fn to(&mut self, s: Step) { self.step = s; self.t = 0.0; }
    /// One picture later. `ready`: the piece is on. `mine`: he owns the one that is shown. `stick`: he turns before the mirror.
    pub fn tick(&mut self, dt: f32, ready: bool, mine: bool, key: Option<Key>, stick: f32) -> Do {
        self.t += dt; self.said += dt; let n = self.rail.goods().len(); if self.step == Step::Shown { self.turn += stick * dt * 2.6; } else if self.step == Step::Changing { self.turn = 0.0; }
        match self.step {
            Step::Dark => if self.t > 0.30 { self.to(Step::Changing); Do::Enter } else { Do::Nothing },
            Step::Changing => if self.go { self.to(Step::Away); Do::Nothing } else if self.t > 0.55 && (ready || self.t > 6.0) { self.to(Step::Opening); self.bill = if mine { Bill::Paid } else { Bill::None }; self.said = 9.0; Do::Curtain(true) } else { Do::Nothing },
            Step::Opening => if self.t > 0.35 { self.to(Step::Shown); Do::Nothing } else { Do::Nothing },
            Step::Shown => match key {
                Some(Key::Left) | Some(Key::Right) if n > 1 && self.bill != Bill::Asked => { self.next = if key == Some(Key::Right) { (self.at + 1) % n } else { (self.at + n - 1) % n }; self.to(Step::Shutting); Do::Curtain(false) }
                Some(Key::Yes) if self.bill == Bill::Paid || mine => { self.go = true; self.to(Step::Away); Do::Nothing }
                Some(Key::Yes) if self.bill != Bill::Asked => { self.bill = Bill::Asked; self.said = 0.0; Do::Pay(self.at) }
                Some(Key::Back) if self.bill != Bill::Asked => { self.go = true; self.to(Step::Away); Do::Nothing }
                _ => { if self.bill == Bill::Short && self.said > 3.0 { self.bill = Bill::None; } Do::Nothing } },
            Step::Shutting => if self.t > 0.30 { self.at = self.next; self.to(Step::Changing); Do::Wear(self.at) } else { Do::Nothing },
            Step::Away => if self.t > 0.30 { self.to(Step::Back); Do::Leave } else { Do::Nothing },
            Step::Back => if self.t > 0.55 { Do::Done } else { Do::Nothing },
        }
    }
    pub fn answer(&mut self, ok: bool) { if self.bill == Bill::Asked { self.bill = if ok { Bill::Paid } else { Bill::Short }; self.said = 0.0; } }
    pub fn dark(&self) -> f32 { match self.step { Step::Dark => (self.t / 0.26).clamp(0.0, 1.0), Step::Changing if !self.go => 0.0, Step::Away => (self.t / 0.26).clamp(0.0, 1.0), Step::Back => (1.0 - (self.t - 0.10) / 0.4).clamp(0.0, 1.0), _ => 0.0 } }
    /// The small rows at the lower right, the lowest first: (text, bright).
    pub fn rows(&self, mine: bool) -> (Vec<(&'static str, String)>, String, String) {
        let i = self.item(); let keys = if self.step != Step::Shown || self.bill == Bill::Asked { vec![] } else { let yes = if mine || self.bill == Bill::Paid { "Wear it out".to_string() } else { format!("Buy   {}", money(i.price)) }; vec![("A", yes), ("B", if mine || self.bill == Bill::Paid { "Put it back".into() } else { "Leave it".into() }), ("+", "Next".into())] };
        let line = match self.bill { Bill::Asked => "One moment, please".into(), Bill::Paid if self.said < 3.0 => "It suits you. It is yours".into(), Bill::Short => "Not enough on you".into(), Bill::Paid => "Yours".into(), _ if mine => "Yours".into(), _ => money(i.price) };
        (keys, i.name.into(), format!("{line}   {} of {}", self.at + 1, self.rail.goods().len()))
    }
}
// ---- who else is there
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Role { /** behind the desk */ Desk, /** behind the champagne bar */ Bar, Shopper(usize), Seat(usize) }
pub const ROLES: [Role; 8] = [Role::Desk, Role::Bar, Role::Shopper(4), Role::Shopper(12), Role::Seat(0), Role::Shopper(24), Role::Shopper(9), Role::Seat(3)];
pub fn stands(r: Role) -> (V, [f32; 2]) { match r { Role::Desk => STAFF[0], Role::Bar => STAFF[1], Role::Shopper(i) => (WARES[i].2, WARES[i].3), Role::Seat(i) => (SEATS[i].0, SEATS[i].1) } }
pub fn does(r: Role, turn: u32) -> &'static str { let k = turn as usize; match r { Role::Desk => ["stand_counter_shopkeeper", "stand_wait"][k % 2], Role::Bar => ["stand_wait", "stand_counter_shopkeeper"][k % 2], Role::Shopper(11..=13) => "stand_counter_browse_glasscase", Role::Shopper(5..=10) => ["stand_browse_window", "stand_browse_armscrossed"][k % 2], Role::Shopper(_) => ["stand_browse_medshelf", "stand_browse_armscrossed"][k % 2], Role::Seat(_) => ["sit_sofa", "sit_bench"][k % 2] } }
#[derive(Clone, PartialEq, Debug)] pub struct Settings { pub on: bool, pub lamps: f32, pub sound: f32, pub guests: usize, pub free: bool, pub cap: [f32; 6], pub say: bool, pub todo: String }
impl Default for Settings { fn default() -> Self { Settings { on: true, lamps: 1.0, sound: 1.0, guests: ROLES.len(), free: false, cap: [0.077, -0.005, 0.0, 0.0, 90.0, 0.0], say: false, todo: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings { let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(char::is_whitespace) else { continue }; let v = v.trim(); let n = v.parse::<f32>().ok().filter(|n| n.is_finite()); let yes = matches!(v, "1" | "yes" | "on");
    match (k, n) { ("on", _) => s.on = yes, ("say", _) => s.say = yes, ("free", _) => s.free = yes, ("do", _) => s.todo = v.into(), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 4.0), ("sound", Some(n)) => s.sound = n.clamp(0.0, 1.0), ("guests", Some(n)) => s.guests = (n.max(0.0) as usize).min(ROLES.len()),
        ("cap", _) => { let q: Vec<f32> = v.split_whitespace().filter_map(|x| x.parse().ok()).collect(); if q.len() == 6 { s.cap.copy_from_slice(&q); } } _ => {} } } s } }
#[cfg(test)]
mod tests {
    use super::*; const F: f32 = 1.0 / 60.0;
    #[test] fn every_rail_is_offered_where_it_hangs() { for r in RAILS { let (p, _) = r.at(); assert!(inside(p), "{r:?}"); assert_eq!(asks(p), Some(r)); assert!(!r.goods().is_empty()); let mut n: Vec<_> = r.goods().iter().map(|i| i.name).collect(); n.sort(); n.dedup(); assert_eq!(n.len(), r.goods().len(), "{r:?}"); assert!(r.goods().iter().all(|i| (i.id != 0) != (i.tied != 0) && i.price >= 20 && i.price % 5 == 0 && i.name.len() < 44)); } assert_eq!(asks([-50.0, 100.0, FLOOR]), None); assert_eq!(asks(MIDDLE), None); for d in DOORS { assert!(inside(d) || gap(d, MIDDLE) < 12.0); } }
    fn run(f: &mut Fit, secs: f32, key: Option<Key>, mine: bool) -> Vec<Do> { let mut v = vec![]; let mut k = key; let mut t = 0.0; while t < secs { let d = f.tick(F, true, mine, k.take(), 0.0); if d != Do::Nothing { v.push(d); } if d == Do::Done { break } t += F; } v }
    #[test] fn he_tries_buys_and_leaves() {
        let mut f = Fit::new(Rail::Hoods, 0); assert_eq!(run(&mut f, 2.0, None, false), [Do::Enter, Do::Curtain(true)]); assert_eq!((f.step, f.dark()), (Step::Shown, 0.0));
        assert_eq!(run(&mut f, 2.0, Some(Key::Right), false), [Do::Curtain(false), Do::Wear(1), Do::Curtain(true)]); assert_eq!(f.at, 1); assert_eq!(run(&mut f, 0.5, Some(Key::Yes), false), [Do::Pay(1)]); assert_eq!(run(&mut f, 0.5, Some(Key::Right), false), []); f.answer(false); assert_eq!(f.bill, Bill::Short); run(&mut f, 3.2, None, false); assert_eq!(f.bill, Bill::None);
        run(&mut f, 0.1, Some(Key::Yes), false); f.answer(true); assert_eq!(f.bill, Bill::Paid); assert_eq!(run(&mut f, 2.0, Some(Key::Yes), true), [Do::Leave, Do::Done]);
        let mut f = Fit::new(Rail::Caps, 0); run(&mut f, 2.0, None, false); if Rail::Caps.goods().len() > 1 { assert_eq!(run(&mut f, 2.0, Some(Key::Left), false).len(), 3); assert_eq!(f.at, Rail::Caps.goods().len() - 1); } assert_eq!(run(&mut f, 2.0, Some(Key::Back), false), [Do::Leave, Do::Done]);
    }
    #[test] fn the_shelves_can_be_filled_anew() { let (n, bad) = filled(include_str!("goods.txt")); assert_eq!(bad, 0); assert!(n.iter().all(|l| !l.is_empty())); let mut all: Vec<u64> = n.iter().flat_map(|l| l.iter().map(|i| i.id as u64 | i.tied)).collect(); let k = all.len(); all.sort(); all.dedup(); assert_eq!(all.len(), k); let (m, bad) = filled("piece hoods 12AB/9ED83011 95 A hood, a thing\ntied caps FF 20 X\npiece nothing 1 2 3\nsay yes"); assert_eq!(bad, 1); assert_eq!((m[0][0].id, m[0][0].pack, m[0][0].name, m[3][0].tied), (0x12AB, 0x9ED83011, "A hood, a thing", 255)); }
    #[test] fn what_is_written() { assert_eq!(money(1250), "$1,250"); assert_eq!(money(95), "$95"); assert_eq!(money(1234567), "$1,234,567"); let mut f = Fit::new(Rail::Suits, 0); run(&mut f, 2.0, None, false); let (k, n, l) = f.rows(false); assert_eq!(k.len(), 3); assert!(!n.is_empty() && l.starts_with('$')); }
    #[test] fn places_and_people() { for r in ROLES { let (p, l) = stands(r); assert!(inside(p), "{r:?}"); assert!((l[0].hypot(l[1]) - 1.0).abs() < 0.01); for t in 0..3 { assert!(!does(r, t).is_empty()); } } for (i, a) in ROLES.iter().enumerate() { for b in &ROLES[..i] { assert!(gap(stands(*a).0, stands(*b).0) > 0.6, "{a:?} {b:?}"); } } let w = world([1.0, 2.0, 3.0]); let l = local(w); assert!((l[0] - 1.0).abs() < 1e-3 && (l[1] - 2.0).abs() < 1e-3); let s = Settings::read("free yes\ncap 1 2 3 4 5 6\nguests 3\ndo try hoods 2"); assert!(s.free && s.cap[5] == 6.0 && s.guests == 3 && s.todo == "try hoods 2"); }
}

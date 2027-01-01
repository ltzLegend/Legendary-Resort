//! His drink at the fire without the game (the dinner of the steakhouse with a shorter card): what is on the card, what stands on his table, what is on its way, what he can do now. Money and people are in game.rs.
/// The glasses of the steakhouse.
pub const COCKTAIL_1: u64 = 0xDF2437B7FF180449; pub const COCKTAIL_2: u64 = 0xAF9B8F090CA5BB8A; const NAPKIN: u64 = 0;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Sort { Dish, Sweet, Drink }
pub struct Card { pub name: &'static str, pub short: &'static str, pub price: u32, pub sort: Sort, /** full, half, empty */ pub plate: [u64; 3], /** seconds until the kitchen or the bar has it ready */ pub ready: f32 }
pub const CARD: [Card; 3] = [
    Card { name: "Sapphire martini", short: "martini", price: 24, sort: Sort::Drink, plate: [COCKTAIL_1; 3], ready: 3.2 },
    Card { name: "Golden hour old fashioned", short: "old fashioned", price: 26, sort: Sort::Drink, plate: [COCKTAIL_2; 3], ready: 3.2 },
    Card { name: "Lagoon sidecar", short: "sidecar", price: 22, sort: Sort::Drink, plate: [COCKTAIL_1; 3], ready: 3.2 },
];
pub const TIP: u32 = 20; pub const BITES: u8 = 4;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Do { Bite, Taste, Sip, Order(usize), Tip }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Key { Up, Down, Yes, Back, View }
/// What the game has to do for him.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Ask { Pay(Do, u32), Eat(usize), Drink(usize), View, Leave }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Way { /** the kitchen is at it, seconds left */ Fire(f32), /** ready at the pass, nobody carries it yet */ Pass, /** a waiter has it */ Carried, /** he stands at the table */ Here }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Coming { pub card: usize, pub way: Way, pub age: f32 }
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Served { pub card: usize, pub left: u8 }
#[derive(Default)] pub struct Dinner { pub coming: Vec<Coming>, pub dish: Option<Served>, pub sweet: Option<Served>, pub drink: Option<Served>, pub now: Option<Do>, pub paying: bool, pub busy: bool, pub tipped: bool, pub spent: u32, /** short words in the corner, seconds left */ pub words: Option<(String, u32, f32)>, pub touched: f32 }
const PALE: u32 = 0xC3BDAFFF; const GREEN: u32 = 0x7FE8A4FF; const WARM: u32 = 0xF3CC74FF;
impl Dinner {
    fn slot(&self, s: Sort) -> Option<Served> { match s { Sort::Dish => self.dish, Sort::Sweet => self.sweet, Sort::Drink => self.drink } }
    fn free(&self, c: usize) -> bool { let s = CARD[c].sort; !self.coming.iter().any(|w| CARD[w.card].sort == s) && self.slot(s).is_none_or(|v| v.left == 0) }
    /// All he can do now, in the order of the corner.
    pub fn list(&self) -> Vec<Do> { let mut v = vec![]; let has = |s: Sort| self.slot(s).is_some_and(|q| q.left > 0); if has(Sort::Dish) { v.push(Do::Bite); } if has(Sort::Sweet) { v.push(Do::Taste); } if has(Sort::Drink) { v.push(Do::Sip); } v.extend((0..CARD.len()).filter(|&c| self.free(c)).map(Do::Order)); if self.spent > 0 && !self.tipped && self.coming.is_empty() { v.push(Do::Tip); } v }
    pub fn chosen(&self) -> Option<Do> { let l = self.list(); self.now.filter(|n| l.contains(n)).or(l.first().copied()) }
    pub fn say(&mut self, s: &str, c: u32) { self.words = Some((s.into(), c, 5.0)); }
    pub fn key(&mut self, k: Key) -> Option<Ask> {
        match k { Key::Back => return Some(Ask::Leave), Key::View => return Some(Ask::View), _ => {} } let l = self.list(); let at = self.chosen().and_then(|n| l.iter().position(|v| *v == n)); let Some(i) = at else { return None };
        match k { Key::Up | Key::Down => { self.touched = 0.0; self.now = Some(l[if k == Key::Down { (i + 1) % l.len() } else { (i + l.len() - 1) % l.len() }]); None }
            Key::Yes if self.paying || self.busy => None,
            Key::Yes => match l[i] { Do::Bite => self.dish.map(|d| Ask::Eat(d.card)), Do::Taste => self.sweet.map(|d| Ask::Eat(d.card)), Do::Sip => self.drink.map(|d| Ask::Drink(d.card)), d @ Do::Order(c) => { self.paying = true; Some(Ask::Pay(d, CARD[c].price)) } d @ Do::Tip => { self.paying = true; Some(Ask::Pay(d, TIP)) } }, _ => None }
    }
    /// The money is there, or it is not.
    pub fn paid(&mut self, d: Do, ok: bool) { self.paying = false; if !ok { self.say("Your card does not go that far tonight", WARM); return } match d { Do::Order(c) => { self.spent += CARD[c].price; let s = CARD[c].sort; match s { Sort::Dish => if self.dish.is_some_and(|q| q.left == 0) { self.dish = None; }, Sort::Sweet => if self.sweet.is_some_and(|q| q.left == 0) { self.sweet = None; }, Sort::Drink => if self.drink.is_some_and(|q| q.left == 0) { self.drink = None; } } self.coming.push(Coming { card: c, way: Way::Fire(CARD[c].ready), age: 0.0 }); self.now = None; self.say(if s == Sort::Drink { "Coming right up" } else { "Excellent choice" }, GREEN); } Do::Tip => { self.tipped = true; self.spent += TIP; self.say("Thank you very much, sir!", GREEN); } _ => {} } }
    /// Time goes on; true once for everything that has just become ready (the bell).
    pub fn step(&mut self, dt: f32) -> bool { self.touched += dt; if let Some(w) = self.words.as_mut() { w.2 -= dt; if w.2 <= 0.0 { self.words = None; } } let mut bell = false; for c in &mut self.coming { c.age += dt; if let Way::Fire(t) = &mut c.way { *t -= dt; if *t <= 0.0 { c.way = Way::Pass; bell = true; } } } bell }
    /// It stands on the table now.
    pub fn served(&mut self, card: usize) { self.coming.retain(|c| c.card != card); let v = Some(Served { card, left: BITES }); let d = match CARD[card].sort { Sort::Dish => { self.dish = v; Do::Bite } Sort::Sweet => { self.sweet = v; Do::Taste } Sort::Drink => { self.drink = v; Do::Sip } }; if self.touched > 2.0 { self.now = Some(d); } self.say(match CARD[card].sort { Sort::Drink => "Cheers!", Sort::Sweet => "Compliments of the house band", _ => "Enjoy your dinner" }, GREEN); }
    /// A bite or a sip less.
    pub fn less(&mut self, card: usize) { let q = match CARD[card].sort { Sort::Dish => &mut self.dish, Sort::Sweet => &mut self.sweet, Sort::Drink => &mut self.drink }; if let Some(s) = q { if s.card == card { s.left = s.left.saturating_sub(1); } } }
    /// Which plate of the three is seen: full, half, empty. The dessert has one plate only and is taken away when it is eaten.
    pub fn plate(s: Served) -> Option<u64> { let c = &CARD[s.card]; match c.sort { Sort::Dish => Some(c.plate[if s.left > BITES / 2 { 0 } else if s.left > 0 { 1 } else { 2 }]), Sort::Sweet => (s.left > 0).then_some(c.plate[0]), Sort::Drink => Some(c.plate[0]) } }
    pub fn line(&self) -> (String, String) { match self.chosen() { Some(Do::Bite) => (format!("Take a bite{}", dots(self.dish)), "Eat".into()), Some(Do::Taste) => (format!("Taste the Encore{}", dots(self.sweet)), "Eat".into()), Some(Do::Sip) => (format!("Take a sip{}", dots(self.drink)), "Drink".into()), Some(Do::Order(c)) => (format!("{}   ${}", CARD[c].name, CARD[c].price), "Order".into()), Some(Do::Tip) => (format!("Leave a tip   ${TIP}"), "Leave it".into()), None => (String::new(), String::new()) } }
    /// The quiet line above: words, or what is on its way.
    pub fn status(&self) -> (String, u32) { if let Some((s, c, _)) = &self.words { return (s.clone(), *c) } if self.paying { return ("One moment".into(), PALE) }
        if let Some(c) = self.coming.first() { let n = CARD[c.card].short; let drink = CARD[c.card].sort == Sort::Drink; return (match c.way { Way::Fire(_) => if drink { format!("Your {n} is being mixed") } else { format!("Your {n} is on the fire") }, _ => format!("Your {n} is on its way") }, PALE) } ("Your own fire, right by the water".into(), PALE) }
}
fn dots(s: Option<Served>) -> String { s.map_or(String::new(), |s| format!("   {} left", s.left)) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn a_drink() { let mut d = Dinner::default(); assert_eq!(d.list().len(), 3); assert_eq!(d.key(Key::Yes), Some(Ask::Pay(Do::Order(0), 24))); d.paid(Do::Order(0), true); let mut bells = 0; for _ in 0..80 { bells += d.step(0.05) as i32; } assert_eq!((bells, d.coming[0].way), (1, Way::Pass)); d.touched = 9.0; d.served(0); assert_eq!(d.chosen(), Some(Do::Sip)); for _ in 0..4 { assert_eq!(d.key(Key::Yes), Some(Ask::Drink(0))); d.less(0); } assert!(!d.list().contains(&Do::Sip) && d.list().contains(&Do::Tip)); }
    #[test] fn no_money() { let mut d = Dinner::default(); d.key(Key::Yes); d.paid(Do::Order(0), false); assert!(d.coming.is_empty() && d.spent == 0); assert!(CARD.iter().all(|c| c.name.len() < 32)); }
}

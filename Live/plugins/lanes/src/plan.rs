//! Legendary Lanes: where everything is, who is there, and his game step by step. Site metres (x, d, z); a lane has its own: u to the bowler's left of its middle, y from the foul line to
//! the pins, z over the wood. No game in here.
use crate::{pins::{self, Shot, Throw}, score::{Call, Card}, swing};
pub type V = [f32; 3];
pub const C: f32 = 0.9396926; pub const S: f32 = 0.3420201; pub const FLOOR: f32 = 4.47;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (a, b) = (w[0] + 116.05, w[1] - 3119.125); [C * a - S * b, -S * a - C * b, w[2]] }
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
pub fn gap(a: V, b: V) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
include!("lists.in");
pub fn on_lane(lane: usize, u: f32, y: f32, z: f32) -> V { let l = &LANES[lane]; [l.x + u, l.foul[1] + y, FLOOR + z] }
/// How far he is from the house (0 inside), at the height of its floor.
pub fn off(p: V) -> f32 { let dx = (p[0] + 28.0).abs() - 15.2; let dd = (p[1] - 212.0).abs() - 17.2; let flat = dx.max(0.0).hypot(dd.max(0.0)); let up = (p[2] - FLOOR).abs() - 3.0; flat.max(up.max(0.0) * 2.0) }
pub fn inside(p: V) -> bool { p[0] > -43.0 && p[0] < -13.0 && p[1] > 197.0 && p[1] < 229.0 && (p[2] - FLOOR).abs() < 2.5 }
/// How much of the evening it is: 0 by day, 1 at night.
pub fn evening(h: u32, m: u32) -> f32 { let t = h as f32 + m as f32 / 60.0; let up = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0); if t >= 12.0 { up(18.3, 19.3) } else { 1.0 - up(5.2, 6.2) } }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E3779B1) ^ b.wrapping_mul(0x85EBCA77); h ^= h >> 15; h = h.wrapping_mul(0x2C1B3C6D); h ^ h >> 13 }
pub fn chance(a: u32, b: u32) -> f32 { (mix(a, b) >> 8) as f32 / 16777216.0 }
/// The lamps of the house are lit from noon until late; the lanes are open then.
pub fn open(h: u32) -> bool { !(4..10).contains(&h) }
// ---- who is there
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Role { /** behind a counter (number in STAFF) */ Staff(usize), /** sits (number in SEATS) */ Seat(usize), /** stands about: place, look, what */ Stands(V, [f32; 2], u8), /** throws on this lane by himself (number in SELF) */ Bowls(usize) }
/// The lanes where guests play by themselves, and who waits beside them.
pub const SELF: [usize; 3] = [6, 3, 1];
pub fn roles() -> Vec<Role> {
    let mut v = vec![Role::Bowls(0), Role::Staff(0), Role::Staff(2), Role::Bowls(1)]; let seats = |k: &str| SEATS.iter().enumerate().filter(move |s| s.1.0 == k).map(|s| s.0).collect::<Vec<_>>(); let (pair, out, stool) = (seats("pair"), seats("terrace"), seats("stool"));
    // on the benches behind the lanes that are played: two each; on the terrace every other seat; at the grill two
    for i in [9usize, 10, 4, 0] { if let Some(&s) = pair.get(i) { v.push(Role::Seat(s)); } } v.push(Role::Stands([-22.3, 218.6, FLOOR], [0.0, 1.0], 0)); for i in [0usize, 5, 7, 10] { if let Some(&s) = out.get(i) { v.push(Role::Seat(s)); } } v.push(Role::Bowls(2)); for i in [0usize, 2] { if let Some(&s) = stool.get(i) { v.push(Role::Seat(s)); } }
    for (i, c) in CABINETS.iter().enumerate() { if ["hoops", "claw", "dance"].contains(&c.0) && i % 2 == 0 { v.push(Role::Stands(c.3, c.2, 1)); } } v.push(Role::Stands([-29.6, 203.1, FLOOR], [-0.5, 0.86], 2)); v.push(Role::Staff(1)); v
}
/// Where he stands or sits (for a seat the cushion), and his look.
pub fn stands(r: Role) -> (V, [f32; 2]) { match r { Role::Staff(i) => (STAFF[i].1, STAFF[i].2), Role::Seat(i) => (SEATS[i].1, SEATS[i].2), Role::Stands(p, l, _) => (p, l), Role::Bowls(i) => (waits(SELF[i]), [-0.55, 0.835]) } }
/// Where a bowler waits for his ball: behind the approach, beside the return.
pub fn waits(lane: usize) -> V { let l = &LANES[lane]; [l.x + if lane % 2 == 0 { -0.05 } else { 0.05 }, 203.55, FLOOR] }
pub fn does(r: Role, turn: u32) -> &'static str { let k = |l: &[&'static str]| l[turn as usize % l.len()]; match r { Role::Staff(i) => if i < 2 { k(&["stand_counter_shopkeeper", "stand_clean_counter"]) } else { k(&["stand_clean_bar", "stand_counter_shopkeeper"]) },
    Role::Seat(i) => match SEATS[i].0 { "pair" => k(&["sit_sofa_middle_drink", "sit_sofa_middle", "sit_sofa_middle_watchtv"]), "terrace" => k(&["sit_chair_drink", "sit_chair", "sit_chair_cellphone"]), _ => k(&["sit_barstool_atbar_drink", "sit_barstool_atbar_cellphone", "sit_barstool_atbar_waiting"]) },
    Role::Stands(_, _, 0) => k(&["stand_cheer_drink", "stand_drink"]), Role::Stands(_, _, 1) => k(&["stand_cheer", "stand_wait"]), Role::Stands(..) => k(&["stand_drink", "stand_wait", "stand_cellphone"]), Role::Bowls(_) => k(&["stand_wait", "stand_armscrossed"]) } }
// ---- the machine at the end of a lane: rake, new pins
pub const CYCLE: f32 = 4.1; pub const STROKE: f32 = 1.88;
/// What the machine shows `t` seconds after it began.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Rig { pub rake_down: bool, /** how far the rake is pushed */ pub push: f32, pub setter_down: bool, /** pins that stood are lifted by so much */ pub lift: f32, /** the fallen ones are still there */ pub fallen: bool, /** the new ones hang so high over their spots; None: not there yet */ pub fresh: Option<f32> }
fn smooth(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn rig(t: f32) -> Rig { let up = 1.28; Rig { rake_down: t < 3.55, push: STROKE * (smooth((t - 0.75) / 0.85) - smooth((t - 1.7) / 0.6)), setter_down: (0.15..0.62).contains(&t) || (2.5..3.35).contains(&t), lift: up * (smooth((t - 0.30) / 0.45) - smooth((t - 2.35) / 0.65)), fallen: t < 1.68, fresh: (t > 2.2).then(|| up * (1.0 - smooth((t - 2.35) / 0.65))) } }
// ---- his game
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Key { Yes, Back, SpinLeft, SpinRight, Ball }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Step { /** the picture is dark, he takes his ball */ Dark, Aim, Power, Swing, Roll, Cheer, /** the last ball of the game was thrown */ Over, Away, Done }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Do { Nothing, /** he stands at his mark, ball before the chest */ Stand, /** this ball: work it out */ Send(Throw), /** what it was */ Tell(Call), /** the machine clears the lane; true: ten new pins */ Clear(bool), NewGame, Leave }
#[derive(Clone, Debug)] pub struct Game { pub lane: usize, pub step: Step, pub t: f32, pub card: Card, pub up: [bool; 10], pub from: f32, pub angle: f32, pub spin: f32, pub gauge: f32, pub colour: usize, pub shot: Option<Shot>, pub call: Option<Call>, pub fresh: bool, /** the machine is still at work */ pub busy: f32, seed: u32, stood: bool }
/// Where the pointer of the strength is after `t` seconds: up and down again.
pub fn gauge(t: f32) -> f32 { let x = (t / 1.15) % 2.0; let x = if x > 1.0 { 2.0 - x } else { x }; x.powf(1.25) }
pub const BEST: [f32; 2] = [0.74, 0.90];
impl Game {
    pub fn new(lane: usize, colour: usize, seed: u32) -> Game { Game { lane, step: Step::Dark, t: 0.0, card: Card::default(), up: [true; 10], from: -0.10, angle: 0.4, spin: 0.0, gauge: 0.0, colour, shot: None, call: None, fresh: true, busy: 0.0, seed, stood: false } }
    /// The throw he has in mind; `p`: how hard. Too hard goes astray.
    pub fn throw(&self, p: f32) -> Throw { let wild = ((p - BEST[1]) / (1.0 - BEST[1])).clamp(0.0, 1.0); let e = (chance(self.seed, self.card.rolls.len() as u32 * 7 + 1) - 0.5) * 2.0; Throw { from: self.from, speed: 5.4 + 3.1 * p, angle: self.angle + e * wild * 1.7, spin: self.spin } }
    pub fn go(&mut self, s: Step) { self.step = s; self.t = 0.0; }
    pub fn dark(&self) -> f32 { match self.step { Step::Dark => if self.stood { (1.0 - (self.t - 0.75) / 0.4).clamp(0.0, 1.0) } else { (self.t / 0.24).clamp(0.0, 1.0) }, Step::Away => (self.t / 0.24).clamp(0.0, 1.0), Step::Done => (1.0 - self.t / 0.4).clamp(0.0, 1.0), _ => 0.0 } }
    /// One picture later. `ready`: he stands at his mark, `move_`: left stick (+ to his left), `aim`: right stick (+ left).
    pub fn tick(&mut self, dt: f32, ready: bool, key: Option<Key>, move_: f32, aim: f32) -> Do {
        self.t += dt; self.busy = (self.busy - dt).max(0.0);
        match self.step {
            Step::Dark => { if !self.stood && self.t > 0.26 { self.stood = true; return Do::Stand } if self.stood && !ready { self.t = self.t.min(0.75); } if self.stood && ready && self.t > 1.15 { self.go(Step::Aim); } Do::Nothing }
            Step::Aim => { self.from = (self.from + move_ * 0.55 * dt).clamp(-0.42, 0.42); self.angle = (self.angle + aim * 1.5 * dt).clamp(-3.0, 3.0);
                match key { Some(Key::SpinLeft) => self.spin = (self.spin + 0.25).min(1.0), Some(Key::SpinRight) => self.spin = (self.spin - 0.25).max(-1.0), Some(Key::Ball) => self.colour = (self.colour + 1) % BALLS.len(), Some(Key::Yes) if self.busy <= 0.0 && ready => self.go(Step::Power), Some(Key::Back) => { self.go(Step::Away); } _ => {} } Do::Nothing }
            Step::Power => { self.gauge = gauge(self.t); match key { Some(Key::Yes) => { let t = self.throw(self.gauge); self.go(Step::Swing); Do::Send(t) } Some(Key::Back) => { self.go(Step::Aim); Do::Nothing } _ => Do::Nothing } }
            Step::Swing => { if self.t >= swing::RELEASE && self.shot.is_some() { let over = self.t - swing::RELEASE; self.go(Step::Roll); self.t = over; } Do::Nothing }
            Step::Roll => { let Some(s) = &self.shot else { return Do::Nothing }; if self.t < stays(s) { return Do::Nothing } let was = self.up; let down = (0..10).filter(|&i| was[i] && !s.stood[i]).count() as u8; let gutter = s.gutter; self.up = s.stood; let c = self.card.roll(down, gutter); self.call = Some(c); let n = self.card.next(); self.fresh = n.is_none_or(|n| n.fresh); self.go(Step::Cheer); Do::Tell(c) }
            Step::Cheer => { if self.t > 0.35 && self.busy == 0.0 && self.shot.is_some() { self.busy = CYCLE; self.shot = None; if self.fresh { self.up = [true; 10]; } return Do::Clear(self.fresh) } if self.t > 2.3 { self.call = None; if self.card.over() { self.go(Step::Over); } else { self.go(Step::Dark); self.stood = false; self.t = 0.0; } } Do::Nothing }
            Step::Over => match key { Some(Key::Yes) => { self.card = Card::default(); self.up = [true; 10]; self.seed = self.seed.wrapping_add(77); self.go(Step::Dark); self.stood = false; Do::NewGame } Some(Key::Back) => { self.go(Step::Away); Do::Nothing } _ => Do::Nothing },
            Step::Away => if self.t > 0.27 { self.go(Step::Done); Do::Leave } else { Do::Nothing },
            Step::Done => Do::Nothing,
        }
    }
    /// The picture goes dark after a throw; he still stands where he threw.
    pub fn after(&self) -> bool { self.step == Step::Dark && !self.stood && !self.card.rolls.is_empty() }
    /// Where the camera is and what it looks at (lane metres), its angle. `him`: how far ahead he is (y).
    pub fn view(&self, him: f32) -> ([f32; 3], [f32; 3], f32) {
        let u = self.from + 0.15; let behind = |back: f32| ([u - 0.72, him - back, 1.66], [self.from * 0.4 + 0.10, him + 7.0, 0.42], 46.0);
        match self.step {
            Step::Swing => behind(3.35 - 0.35 * smooth(self.t / swing::RELEASE)),
            Step::Roll => { let Some(s) = &self.shot else { return behind(3.0) }; let b = pins::when(&s.ball, self.t).map_or([0.0, 18.6, 0.1], |p| p.at); let y = (b[1] - 3.6).max(him - 3.0); let k = smooth((b[1] - 2.0) / 5.0); let end = smooth((y - 11.5) / 3.6); let y = y.min(15.1); let a = behind(3.0); let e = [b[0] * 0.35 + 0.30 + 0.25 * end, y, 1.05 + 0.30 * end]; let t = [b[0].clamp(-0.4, 0.4) * (1.0 - end * 0.7), (b[1] + 3.0).min(18.75), 0.16 + 0.05 * end]; let m = |p: [f32; 3], q: [f32; 3]| std::array::from_fn(|i| p[i] + (q[i] - p[i]) * k); (m(a.0, e), m(a.1, t), 45.0 - 3.0 * k) }
            _ if self.after() => ([u + 0.95, him + 2.55, 1.52], [u - 0.10, him, 1.28], 40.0),
            Step::Cheer | Step::Over => ([u + 0.95, him + 2.55, 1.52], [u - 0.10, him, 1.28], 40.0),
            _ => behind(3.35),
        }
    }
}
/// How long the camera stays with a shot: until all is quiet, but no longer than this after the crash.
pub fn stays(s: &Shot) -> f32 { (s.over + 0.35).min(s.at + if s.gutter { 0.9 } else { 3.4 }).max(s.at + 0.6) }
/// How a guest throws: `skill` 0 to 1. He aims for the pocket, or for what stands.
pub fn guest_throw(seed: u32, up: &[bool; 10], skill: f32) -> Throw {
    let r = |k: u32| chance(seed, k); let left: Vec<usize> = (0..10).filter(|&i| up[i]).collect(); let all = left.len() == 10; let aim = if all { 0.085 * if r(9) < 0.5 { 1.0 } else { -1.0 } } else { left.iter().map(|&i| pins::SPOTS[i][0]).sum::<f32>() / left.len().max(1) as f32 };
    let from = (-0.12 + (r(1) - 0.5) * 0.22).clamp(-0.4, 0.4); let miss = (r(2) + r(3) - 1.0) * (0.62 - 0.42 * skill); Throw { from, speed: 6.3 + 1.7 * r(4), angle: ((aim + miss - from) / 18.0).atan().to_degrees(), spin: 0.0 }
}
/// The small card at the lower right: ten boxes with their signs and sums.
pub fn boxes(c: &Card) -> Vec<(String, String)> { let t = c.totals(); (0..10).map(|f| (c.marks(f), t[f].map_or(String::new(), |x| x.to_string()))).collect() }
// ---- the settings
#[derive(Clone, PartialEq, Debug)] pub struct Settings { pub on: bool, pub lamps: f32, /** the lamps of the hall, those before the masks and those over the pins, each by itself */ pub hall: f32, pub masks: f32, pub pins: f32, pub sound: f32, pub guests: usize, pub bowlers: usize, pub say: bool, pub todo: String, /** how fast his game goes (a test looks closer at 0.2) */ pub pace: f32 }
impl Default for Settings { fn default() -> Self { Settings { on: true, lamps: 1.0, hall: 1.0, masks: 1.0, pins: 1.0, sound: 1.0, guests: 24, bowlers: 3, say: false, todo: String::new(), pace: 1.0 } } }
impl Settings { pub fn read(t: &str) -> Settings { let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(char::is_whitespace) else { continue }; let v = v.trim(); let n = v.parse::<f32>().ok().filter(|n| n.is_finite()); let yes = matches!(v, "1" | "yes" | "on");
    match (k, n) { ("on", _) => s.on = yes, ("say", _) => s.say = yes, ("do", _) => s.todo = v.into(), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 4.0), ("hall", Some(n)) => s.hall = n.clamp(0.0, 4.0), ("masks", Some(n)) => s.masks = n.clamp(0.0, 4.0), ("pins", Some(n)) => s.pins = n.clamp(0.0, 20.0), ("pace", Some(n)) => s.pace = n.clamp(0.05, 1.0), ("sound", Some(n)) => s.sound = n.clamp(0.0, 1.0), ("guests", Some(n)) => s.guests = n.max(0.0) as usize, ("bowlers", Some(n)) => s.bowlers = (n.max(0.0) as usize).min(SELF.len()), _ => {} } } s } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn places() { let p = [-28.0, 212.0, 4.47]; let q = local(world(p)); assert!((0..3).all(|i| (p[i] - q[i]).abs() < 1e-3)); assert_eq!(off(p), 0.0); assert!(inside(p)); assert!(off([-28.0, 187.0, 4.47]) > 7.0); for l in 0..8 { let w = waits(l); assert!(inside(w)); assert!((LANES[l].x - (-41.395 + 1.65 * l as f32)).abs() < 0.01); } for r in roles() { let (p, l) = stands(r); assert!(off(p) < 3.0, "{r:?} {p:?}"); assert!((l[0].hypot(l[1]) - 1.0).abs() < 0.03, "{r:?}"); for t in 0..3 { assert!(!does(r, t).is_empty()); } } assert!(roles().len() >= 17, "{}", roles().len()); }
    #[test] fn the_machine() { assert_eq!(rig(0.0).push, 0.0); assert!(rig(1.65).push > 1.85); assert!(rig(2.4).push < 0.02); assert!(!rig(CYCLE).rake_down && rig(CYCLE).lift < 0.001 && rig(CYCLE).fresh.unwrap() < 0.001 && !rig(CYCLE).setter_down); assert!(rig(1.2).lift > 1.2); assert!(!rig(1.8).fallen); }
    fn play(g: &mut Game, s: f32, key: Option<Key>) -> Vec<Do> { let mut v = vec![]; let mut k = key; for _ in 0..(s * 60.0) as usize { let d = g.tick(1.0 / 60.0, true, k.take(), 0.0, 0.0); if let Do::Send(t) = d { g.shot = Some(pins::roll(t, g.up)); } if d != Do::Nothing { v.push(d); } } v }
    #[test] fn a_whole_game() { let mut g = Game::new(2, 0, 5); let v = play(&mut g, 1.6, None); assert_eq!(v, vec![Do::Stand]); assert_eq!(g.step, Step::Aim); let mut thrown = 0; while !g.card.over() { assert!(thrown < 22); play(&mut g, 0.1, Some(Key::Yes)); assert_eq!(g.step, Step::Power, "{thrown}"); play(&mut g, 0.8, None); let v = play(&mut g, 0.02, Some(Key::Yes)); assert!(matches!(v[0], Do::Send(_)), "{v:?}"); thrown += 1; let v = play(&mut g, 14.0, None); assert!(v.iter().any(|d| matches!(d, Do::Tell(_))) && v.iter().any(|d| matches!(d, Do::Clear(_))), "{v:?}"); } assert_eq!(g.step, Step::Over); assert!(thrown >= 11); let v = play(&mut g, 2.0, Some(Key::Yes)); assert_eq!(v[0], Do::NewGame); assert_eq!(g.step, Step::Aim); let v = play(&mut g, 1.0, Some(Key::Back)); assert_eq!(v, vec![Do::Leave]); assert_eq!(g.step, Step::Done); }
    #[test] fn cameras() { let mut g = Game::new(0, 0, 1); g.go(Step::Aim); g.shot = Some(pins::roll(g.throw(0.8), [true; 10])); let mut last: Option<[f32; 3]> = None; for k in 0..500 { let t = k as f32 / 60.0; if t < swing::RELEASE { g.step = Step::Swing; g.t = t; } else { g.step = Step::Roll; g.t = t - swing::RELEASE; } let (e, a, _) = g.view(-swing::RUN + swing::RUN * (t / swing::RELEASE).min(1.0) * 0.9); assert!(e.iter().chain(&a).all(|x| x.is_finite())); assert!(e[0].abs() < 1.6 && e[2] > 0.8 && e[1] < 15.6, "{e:?}"); if let Some(l) = last { let v = ((e[0] - l[0]).powi(2) + (e[1] - l[1]).powi(2) + (e[2] - l[2]).powi(2)).sqrt() * 60.0; assert!(v < 17.0, "{k}: {v} m/s"); } last = Some(e); } }
    #[test] fn guests_play_like_people() { let mut sum = 0; let mut gutter = 0; for g in 0..30u32 { let mut c = Card::default(); let mut up = [true; 10]; let mut k = 0; while let Some(n) = c.next() { if n.fresh { up = [true; 10]; } let s = pins::roll(guest_throw(g * 100 + k, &up, 0.45), up); let d = (0..10).filter(|&i| up[i] && !s.stood[i]).count() as u8; gutter += s.gutter as u32; c.roll(d, s.gutter); up = s.stood; k += 1; } sum += c.now() as u32; } let m = sum / 30; eprintln!("guests score {m} on average, {gutter} gutters in 30 games"); assert!((85..190).contains(&m), "{m}"); }
    #[test] fn settings_are_read() { let s = Settings::read("on yes\nlamps 2 # twice\nguests 5\nbowlers 9\ndo bowl 3\n"); assert!(s.on && s.lamps == 2.0 && s.guests == 5 && s.bowlers == 3 && s.todo == "bowl 3"); }
}

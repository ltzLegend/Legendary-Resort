//! The part that talks to the game. The calls are those of ViceHook's sdk/inc/natives.h, in the form seen working in the resort's other plugins.
use crate::ask::{hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
use crate::{clubs, golf::{self, Shot}, hud_rows::*, plan::*, ride, splash};
use std::{ffi::{c_char, c_void, CStr, CString}, sync::{atomic::{AtomicBool, AtomicU32, Ordering::*}, Mutex}, time::{Duration, Instant}};
#[path = "../../common/room.rs"] mod room; #[path = "../../vault/src/hud.rs"] mod hud; #[path = "../../spa/src/clip.rs"] mod clip;
mod worn { include!("../../floor/code/worn.rs"); }
include!("frame.in"); include!("people.in"); include!("slides.in"); include!("garage.in"); include!("clubs.in"); include!("golf.in"); include!("putt.in"); include!("barber.in"); include!("cutter.in"); include!("water.in");
const CLUB_MODEL: u64 = DRIVER;
/// The upper deck of the tower, between the two mouths.
/// The lamps hang high: their light must come down to the floor.
const REACH: [f32; VENUES] = [1.5, 1.5, 1.6, 1.75, 1.6, 1.6];
const TOP: V = [39.57, 178.92, 15.01]; const DOWN_TO: [f32; 2] = [0.4226, -0.9063];
// ---- a dark moment in which he is somewhere else
struct Dark { to: Option<(V, [f32; 2])>, since: Instant, moved: bool }
impl Dark { fn step(&mut self, me: Id) { let Some((at, look)) = self.to else { return }; let t = self.since.elapsed().as_secs_f32(); let a = if t < 0.35 { t / 0.35 } else if t < 0.95 { 1.0 } else { 1.0 - (t - 0.95) / 0.55 }; unsafe { drawRect(0.0, 0.0, 1.0, 1.0, (a.clamp(0.0, 1.0) * 255.0) as u32); } if t > 0.45 && !self.moved { self.moved = true; let w = world(at); call(SET_POS, &[me.0, me.1, xy(w), f(w[2] + 1.03), 0, 0, 1, f(0.0)]); call(HEADING, &[me.0, me.1, f(heading(look))]); } if t > 1.5 { self.to = None; } }
    fn begin(&mut self, at: V, look: [f32; 2]) { self.to = Some((at, look)); self.since = Instant::now(); self.moved = false; } }
// ---- the whole
struct House { guests: Vec<Guest>, lists: [Vec<usize>; VENUES], near: [bool; VENUES], people: [bool; VENUES], visit: u32, asks: Vec<(u8, i32, String)>, rider: Option<Rider>, cam: u64, others: Option<Rider>, next: Instant, coming: Option<(u64, usize, Instant)>, rush: Hum, garage: Garage, range: Range, swingers: Vec<Option<Swinger>>, round: Option<Round>, putter: Option<Putter>, putts: u32, cut: Option<Cut>, cutters: Vec<(usize, Cutter)>, dark: Dark, count: u32, basin: Basin, front: Vec<Hum>, spoke: [Instant; 3] }
impl House {
    fn new() -> House { House { guests: (0..PEOPLE.len()).map(|_| Guest::new()).collect(), lists: Default::default(), near: [false; VENUES], people: [false; VENUES], visit: 0, asks: vec![], rider: None, cam: 0, others: None, next: Instant::now(), coming: None, rush: Hum::new("slides/rushing_loop", [43.0, 171.0, 8.0], 60.0), garage: Garage::new(), range: Range::new(), swingers: (0..golf::BAYS_N).map(|_| None).collect(), round: None, putter: None, putts: 0, cut: None, cutters: vec![], dark: Dark { to: None, since: Instant::now(), moved: true }, count: 0, basin: Basin::new(false), front: FRONT_HUMS.iter().map(|h| Hum::new(h.0, h.1, h.2)).collect(), spoke: [ago(600_000); 3] } }
    fn count_people(&self) -> usize { self.guests.iter().filter(|g| g.id.valid()).count() + self.others.is_some() as usize }
    fn hush(&mut self) { for (_, id, _) in self.asks.drain(..) { if id > 0 { unsafe { hudPromptDelete(id); } } } }
    /// The lines at the lower right: 0 on A, 1 on Y. The one that was pressed.
    fn ask(&mut self, want: &[(u8, String)]) -> Option<u8> {
        let hit = self.asks.iter().find(|a| unsafe { hudPromptPressed(a.1) } != 0).map(|a| a.0);
        if !self.asks.iter().map(|a| (a.0, a.2.as_str())).eq(want.iter().map(|w| (w.0, w.1.as_str()))) { self.hush(); for (n, t) in want { let c = CString::new(t.as_str()).unwrap_or_default(); let id = unsafe { if *n == 1 { hudPromptFor(c.as_ptr(), joaat("INPUT_CONTEXT_Y")) } else { hudPrompt(c.as_ptr()) } }; self.asks.push((*n, id, t.clone())); } } hit
    }
    fn empty(&mut self, v: usize) { for i in 0..PEOPLE.len() { if PEOPLE[i].venue == v { self.guests[i].end(); self.guests[i] = Guest::new(); } } if v == GOLF { for s in &mut self.swingers { if let Some(s) = s { s.end(); } *s = None; } } if v == SLIDES { if let Some(r) = &mut self.others { r.stop(&mut 0); } self.others = None; self.coming = None; } self.people[v] = false; self.visit += 1; }
    fn leave(&mut self, v: usize) { self.empty(v); match v { SLIDES => { self.rush.end(); adrift(true); } GOLF => self.range.leave(), GARAGE => self.garage.leave(), FRONT => { for h in &mut self.front { h.end(); } } _ => {} } self.near[v] = false; }
}
static mut HOUSE: Option<House> = None;
/// The valet has been asked for a car (LegendaryValet57).
type Heard = extern "C" fn(*const c_char, *const c_char, *mut c_void);
static CALLED: AtomicBool = AtomicBool::new(false);
extern "C" fn valet(_: *const c_char, _: *const c_char, _: *mut c_void) { CALLED.store(true, Release); }
extern "C" fn unload() { STOP.store(true, Release); unsafe { keyboardHandlerUnregister(typed); } if let Ok(mut e) = EARS.lock() { for i in e.drain(..) { unsafe { eventUnsubscribe(i); } } } unsafe { if let Some(c) = HOUSE.as_mut() { c.hush(); if let Some(r) = &mut c.rider { let mut cam = c.cam; r.stop(&mut cam); } if let Some(mut r) = c.round.take() { let me = raw(PLAYER, &[]).map_or(Id::default(), |e| Id(e[0], e[1])); r.end(me); } if let Some(mut r) = c.putter.take() { let me = raw(PLAYER, &[]).map_or(Id::default(), |e| Id(e[0], e[1])); r.end(me); } if let Some(mut r) = c.cut.take() { r.end(false); } for mut k in c.cutters.drain(..) { k.1.drop(); } for v in 0..5 { c.leave(v); } c.basin.off(); room::mine(room::PLACES, 0); } } }
extern "C" fn entry() {
    unsafe { unloadHandlerRegister(MODULE, unload); } let missing: Vec<u64> = NEEDED.iter().copied().filter(|&n| unsafe { nativeExists(n) } == 0).collect();
    if unsafe { getGameVersion() } != BUILD || !missing.is_empty() { log(&format!("inactive: another game build, or calls are missing {missing:X?}")); return }
    let file = mods().join("LegendaryVenues125.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut done = set.todo.clone(); let mut seen = watched();
    unsafe { HOUSE = Some(House::new()); keyboardHandlerRegister(typed); for (n, h) in [(c"legendary.cash", heard as Heard), (c"legendary.valet", valet as Heard)] { let i = eventSubscribe(MODULE, n.as_ptr(), h, std::ptr::null_mut()); if i > 0 { if let Ok(mut e) = EARS.lock() { e.push(i); } } } } let q = unsafe { HOUSE.as_mut().unwrap() }; log(&format!("ready: {} places, {} lamps", PEOPLE.len(), LAMPS.len()));
    let begun = Instant::now(); let mut again = false; let (mut last, mut looked, mut told, mut clock, mut turn, mut wait) = (Instant::now(), Instant::now(), Instant::now(), 0.0f32, 0usize, 400u32);
    loop {
        unsafe { scriptWait(wait); } if STOP.load(Acquire) { return } let dt = last.elapsed().as_secs_f32().min(0.25); last = Instant::now(); clock = (clock + dt) % 72000.0; turn = turn.wrapping_add(1);
        if looked.elapsed().as_millis() > 1300 { looked = Instant::now(); room::mine(room::PLACES, q.count_people()); seen = watched(); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { set = s; log("settings read"); } }
        let him = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).and_then(|e| place(Id(e[0], e[1])).map(|w| (Id(e[0], e[1]), local(w)))); let Some((me, body)) = him else { wait = 300; continue }; let feet = [body[0], body[1], body[2] - 1.03];
        let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let minute = raw(MINUTE, &[]).map_or(0, |r| r[0] as u32 % 60); let night = dark(hour, minute); let dead = yes(DEAD, &[me.0, me.1]); let foot = !yes(IN_CAR, &[me.0, me.1, 0, 0, 0]) && !dead; let view = unsafe { gameInView() } != 0;
        let order = if seen && set.todo != done { done = set.todo.clone(); log(&format!("order: {done}")); done.clone() } else { String::new() }; let mut made = false; let mut asks: Vec<(u8, String)> = vec![]; let d: [f32; VENUES] = std::array::from_fn(|v| off(v, feet)); let busy = q.rider.is_some() || q.round.is_some() || q.putter.is_some() || q.cut.is_some() || q.dark.to.is_some();
        for v in 0..VENUES {
            if q.near[v] && (d[v] > GO[v] || !set.on[v]) { if v == GOLF { if let Some(mut r) = q.round.take() { r.end(me); } } q.leave(v); log(["the slides are put away", "the golf is put away", "the garage is put away", "the barber is put away", "the front is put away", "the gym outdoors is put away"][v]); }
            if !set.on[v] || d[v] > if q.near[v] { GO[v] } else { COME[v] } { continue } q.near[v] = true; let n = night > 0.5;
            // ---- the lamps
            let p0 = set.lamps * (set.power[v][1] * night + set.power[v][0] * (1.0 - night)); if p0 > 0.0 { for l in LAMPS.iter().filter(|l| l.0 == v && (v != FRONT || gap(feet, l.1) < if l.3 < 6.0 { 46.0 } else { 88.0 })) { let w = world(l.1); let b = if v == SLIDES && l.3 < 4.0 { 0.75 + 0.25 * (clock * 2.0 + l.1[2]).sin() } else { 1.0 }; call(LIGHT, &[xy(w), f(w[2]), l.2[0] as u64, l.2[1] as u64, l.2[2] as u64, f(l.3 * REACH[v]), f(p0 * l.4 * b * if v == FRONT && l.3 < 6.0 { set.small } else { 1.0 })]); } }
            if v == GARAGE && p0 > 0.0 { for (x, k) in [(-67.2f32, 0.9f32), (-60.0, 1.0), (-52.8, 0.9)] { let w = world([x, -14.6, 5.75]); call(LIGHT, &[xy(w), f(w[2]), 255, 228, 196, f(14.0), f(p0 * 0.62 * k)]); } }      // soft light between the cars
            // ---- the people
            if q.people[v] && d[v] > PEOPLE_GO[v] { q.empty(v); } else if d[v] < if q.people[v] { PEOPLE_GO[v] } else { PEOPLE_COME[v] } {
                if !q.people[v] { q.people[v] = true; q.lists[v] = list(v, q.visit, n); log(["he comes to the slides", "he comes to the golf", "he comes into the garage", "he comes to the barber", "he comes to the front", "he comes to the gym outdoors"][v]); } else if turn % 240 == 0 { q.lists[v] = list(v, q.visit, n); } room::far(d[v]);
                for k in 0..q.lists[v].len() { if made { break } let i = q.lists[v][k]; let swings = PEOPLE[i].does == Does::Golfer && q.guests[i].life == Life::Shown; if swings && q.guests[i].until < 1.0e8 { q.guests[i].until = 1.0e9; } made |= q.guests[i].keep(i, true, q.visit, n, feet, &set); }
                for i in 0..PEOPLE.len() { if PEOPLE[i].venue == v && q.guests[i].life != Life::None && !q.lists[v].contains(&i) { q.guests[i].keep(i, false, q.visit, n, feet, &set); } }
            }
        }
        // ---- the front: water at the gate and in the court, the carts, a word at the gate and before the doors
        if q.near[FRONT] { for (h, w) in q.front.iter_mut().zip(FRONT_HUMS) { let far = gap(feet, w.1); h.step(if far < w.2 * 1.15 { w.3 * set.sound } else { 0.0 }, dt); }
            if q.people[FRONT] && view && !dead { for (k, (at, near, say, rest)) in WORDS.iter().enumerate() { if gap(feet, *at) < *near && q.spoke[k].elapsed().as_secs() > *rest && (k != 1 || !foot) { q.spoke[k] = Instant::now(); let n = say[(turn / 7) % say.len()]; noise(&format!("voice/{n}"), [at[0], at[1], at[2] + 1.6], 16.0, 0.9 * set.sound, false); if set.say { log(&format!("at the front: {n}")); } } } } }
        if CALLED.swap(false, AcqRel) { noise("voice/host_on_its_way", [10.6, -25.25, 3.8], 14.0, 0.9 * set.sound, false); }
        // ---- the slides
        if q.near[SLIDES] {
            adrift(false); q.rush.step(set.sound * if d[SLIDES] < 60.0 { 0.42 } else { 0.0 }, dt);
            if let Some(r) = &mut q.rider { AHEAD.store(q.others.as_ref().is_some_and(|o| o.which == r.which && o.before(14.0)), Relaxed); if dead { let mut c = q.cam; r.stop(&mut c); q.cam = 0; q.rider = None; } else { deaf(); if !r.step(dt, &set, &mut q.cam) { if set.say { log("he is down"); } q.rider = None; } } }
            else if let Some(k) = if busy || !foot { None } else { into_the_mouth(feet) } { q.hush(); q.rider = Some(Rider::new(me, true, k)); q.cam = 0; if set.say { log("he steps into the mouth: down he goes"); } }
            else if !busy && foot && view { for k in 0..2 { if gap(feet, LAUNCH[k]) < 1.15 && (feet[2] - LAUNCH[k][2]).abs() < 0.8 && q.others.as_ref().map_or(true, |o| o.which != k || o.s > 14.0) { asks.push((0, ["Slide down the spiral", "Slide down the tunnel"][k].into())); break } } if gap(feet, ENTRY) < 2.3 && feet[2] < 6.0 { asks.push((0, "Go up to the slides".into())); } }
            // guests go down as well, one after the other
            if let Some(r) = &mut q.others { if !r.step(dt, &set, &mut 0) { q.others = None; q.next = Instant::now(); } }
            else if q.people[SLIDES] && d[SLIDES] < 70.0 { let wait_s = 6 + mix(q.count, 3) % 11; if let Some((key, which, since)) = q.coming { if yes(LOADED, &[key]) { let l = [&SPIRAL, &TUNNEL][which].floor(0.0); let w = world(l.at); let mut e = Id::default(); let ok = unsafe { spawnPed(key, Xyz(w[0], w[1], w[2] + 0.3, 0.0), heading(DOWN_TO), &mut e) }; call(RELEASE, &[key]); q.coming = None; if ok == 0 || !e.valid() { room::refused("LegendaryVenues125"); q.next = Instant::now(); } else { call(BLOCK, &[e.0, e.1, 1]); call(FREEZE, &[e.0, e.1, 1]); q.others = Some(Rider::new(e, false, which)); } } else if since.elapsed().as_secs() > 8 { q.coming = None; q.next = Instant::now(); } }
                else if q.next.elapsed().as_secs() >= wait_s as u64 && room::room(3) { q.count += 1; let which = (mix(q.count, 11) % 2) as usize; if q.rider.as_ref().map_or(true, |r| r.which != which) { let key = WET[(mix(q.count, 5) as usize) % WET.len()]; call(REQUEST, &[key, 0]); q.coming = Some((key, which, Instant::now())); } } }
        }
        q.basin.step(me, feet, foot && !dead && q.rider.is_none(), dt, night, set.sound, &mut made, set.say);
        // ---- the golf
        if q.near[GOLF] {
            let came = q.range.step(clock, set.sound, &mut made);
            for i in 0..PEOPLE.len() { if PEOPLE[i].does != Does::Golfer { continue } let b = rank(i); let who = if q.guests[i].life == Life::Shown { q.guests[i].id } else { Id::default() }; if who.valid() { if q.swingers[b].is_none() { q.swingers[b] = Some(Swinger::new(b, q.visit)); } if let Some(s) = &mut q.swingers[b] { s.step(who, &mut q.range, &set, dt); } } else if let Some(mut s) = q.swingers[b].take() { s.end(); } }
            if let Some(mut r) = q.round.take() { if !dead && r.step(me, &mut q.range, came, &set, dt, &order) { q.round = Some(r); } else if dead { r.end(me); } }
            for b in 0..golf::BAYS_N { let mine = q.round.as_ref().is_some_and(|r| r.bay == b); let flying = q.range.balls.iter().any(|x| gap(x.shot.from, golf::tee(b)) < 0.1 && x.since.elapsed().as_millis() < 1500); let want = d[GOLF] < 60.0 && !flying && (guests_bay(b) || mine || gap(feet, golf::tee(b)) < 25.0); let p = &mut q.range.waiting[b]; if want { if !made { made |= p.keep(golf::tee(b), 0.0, 70); } p.show(true); } else { p.show(false); } }
            if !busy && foot && view { for b in 0..golf::BAYS_N { let t = golf::tee(b); if !guests_bay(b) && (t[0] - 3.2..t[0] + 0.7).contains(&feet[0]) && (feet[1] - t[1]).abs() < 1.5 && (4.0..5.5).contains(&feet[2]) { asks.push((0, format!("Play golf: ten balls for ${}", golf::BUCKET))); break } } }
        }
        // ---- the putting green of his penthouse
        if let Some(mut p) = q.putter.take() { if dead || !view { p.end(me); } else if p.step(me, &set, dt, &order) { q.putter = Some(p); } else { p.end(me); q.putts = p.n; } } else if !busy && foot && view && at_green(feet) { asks.push((0, "Practice your putting".into())); }
        // ---- the garage
        if q.near[GARAGE] {
            let car = if foot { Id::default() } else { raw(LAST_CAR, &[]).map_or(Id::default(), |r| Id(r[0], r[1])) }; let getting = yes(IN_CAR, &[me.0, me.1, 1, 0, 0]); q.garage.step(me, feet, foot, getting, car, clock, dt, turn, &set, &mut made, &order);
            if !busy && foot && view { if q.garage.stranger(feet, foot).is_some() { asks.push((0, "Keep this car in The Collection".into())); } else if !q.garage.his.is_empty() && gap(feet, [-58.0, -4.97, 2.53]) < 1.3 { asks.push((0, format!("Give away your car in bay {}", HIS[q.garage.his.len() - 1]))); } }
            if let Some((t, s)) = &q.garage.note { if s.elapsed().as_secs() < 5 { rows(&[(t.as_str(), BRIGHT)]); } else { q.garage.note = None; } }
        }
        // ---- the barber
        if q.near[BARBER] {
            for i in 0..PEOPLE.len() { if PEOPLE[i].does != Does::Barber { continue } let shown = q.guests[i].life == Life::Shown; let at = q.cutters.iter().position(|c| c.0 == i); if !shown { if let Some(k) = at { let mut c = q.cutters.remove(k); c.1.drop(); } continue } let k = at.unwrap_or_else(|| { q.cutters.push((i, Cutter::new())); q.cutters.len() - 1 });
                let p = PEOPLE[i]; let mine = gap(p.at, HIS_CHAIR.0) < 1.4; let work = if mine { q.cut.is_some() } else { (0..PEOPLE.len()).any(|j| PEOPLE[j].does == Does::Customer && q.guests[j].life == Life::Shown && gap(PEOPLE[j].at, p.at) < 1.4) }; if q.cutters[k].1.phase != 0 { q.guests[i].until = 1.0e9; } if q.cutters[k].1.step(q.guests[i].id, p.at, p.look, work, &set) { q.guests[i].until = 0.0; } }
            if let Some(mut c) = q.cut.take() { if dead { c.end(false); } else if c.step(&set, dt, &order) { q.cut = Some(c); } } else if !busy && foot && view && gap(feet, HIS_CHAIR.0) < 1.25 && (feet[2] - SHOP_DOOR[2]).abs() < 0.8 { asks.push((0, format!("Sit down for a cut: ${CUT_PRICE}"))); } }
        else if !q.cutters.is_empty() { for mut c in q.cutters.drain(..) { c.1.drop(); } }
        if !again && begun.elapsed().as_secs() > 14 && foot && view && d.iter().any(|x| *x < 420.0) { again = true; wear_again(me); }
        q.dark.step(me);
        // ---- what he presses, or a test orders
        let hit = if busy { q.hush(); None } else { q.ask(&asks) }; let mut w = order.split_whitespace(); let n = |s: Option<&str>| s.and_then(|x| x.parse::<usize>().ok()).unwrap_or(0);
        match w.next() { Some("ride") if !busy => { let k = n(w.next()).min(1); NO_EYE.store(w.next() == Some("blind"), Relaxed); q.rider = Some(Rider::new(me, true, k)); q.cam = 0; } Some("up") => q.dark.begin(TOP, DOWN_TO), Some("putt") if !busy => q.putter = Some(Putter::new(q.putts)), Some("golf") if !busy => { let b = n(w.next()).min(5); q.round = Some(Round::new(b)); } Some("keep") => { if let Some(c) = q.garage.stranger(feet, foot) { q.garage.take_in(c); } } Some("flags") => { GUEST_FLAGS.store(n(w.next()) as u32, Relaxed); for s in q.swingers.iter_mut().flatten() { s.go(9); } } Some("held") => { GUEST_HELD.store(n(w.next()) != 0, Relaxed); for s in q.swingers.iter_mut().flatten() { s.go(9); } } Some("stop") => { if let Some(mut c) = q.putter.take() { c.end(me); } if let Some(mut c) = q.round.take() { c.end(me); } if let Some(mut c) = q.cut.take() { c.end(false); } }  Some("cut") if !busy => q.cut = Some(Cut::new(me, feet)), Some("splash") => { let k = w.next().and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.0); let g = GLIDE[0].0; splashes([g[0], g[1], WATER], [0.4226, -0.9063, 0.0], 8.0 * k.min(1.0), k); } Some("press") => {} _ => {} }
        if hit == Some(0) || order == "press" { q.hush(); let on_top = feet[2] > 13.0; let k = (0..2).find(|&k| on_top && gap(feet, LAUNCH[k]) < 1.15);
            if at_green(feet) { q.putter = Some(Putter::new(q.putts)); } else if let (true, Some(k)) = (q.near[SLIDES], k) { q.rider = Some(Rider::new(me, true, k)); q.cam = 0; } else if q.near[SLIDES] && gap(feet, ENTRY) < 2.3 && feet[2] < 6.0 { q.dark.begin(TOP, DOWN_TO); }
            else if q.near[GOLF] && d[GOLF] < 16.0 { if let Some(b) = (0..golf::BAYS_N).filter(|b| !guests_bay(*b)).min_by(|a, b| gap(feet, golf::tee(*a)).total_cmp(&gap(feet, golf::tee(*b)))) { q.round = Some(Round::new(b)); } }
            else if q.near[BARBER] && gap(feet, HIS_CHAIR.0) < 1.25 { q.cut = Some(Cut::new(me, feet)); }
            else if q.near[GARAGE] && inside(feet) { if let Some(c) = q.garage.stranger(feet, foot) { if q.garage.take_in(c) { noise("garage/key", feet, 9.0, 0.8 * set.sound, false); q.garage.note = Some((format!("It has bay {} for good", HIS[q.garage.his.len() - 1]), Instant::now())); } } else if !q.garage.his.is_empty() { let b = HIS[q.garage.his.len() - 1]; q.garage.give_back(b); q.garage.note = Some((format!("Bay {b} is free again"), Instant::now())); } } }
        if set.say && told.elapsed().as_secs() >= 5 { told = Instant::now(); log(&format!("{} people, shown {}, slides {:.1} golf {:.1} garage {:.1} barber {:.1}, door {:.1}, balls {}, night {night:.2}, he is at {:.2} {:.2} {:.2}", q.count_people(), q.guests.iter().filter(|g| g.life == Life::Shown).count(), d[0], d[1], d[2], d[3], q.garage.t, q.range.balls.len(), feet[0], feet[1], feet[2])); }
        wait = if q.basin.near || q.near.iter().any(|n| *n) || !q.asks.is_empty() || busy || at_green(feet) { 0 } else { 350 };
    }
}
#[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }

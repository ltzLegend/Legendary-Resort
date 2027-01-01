//! LegendaryDoors41: the way into the resort from the street.
//!
//! The street entrance (canopy, drive, portal) is a closed front: its drum door has no room behind it, and the lobby is
//! 4.7 m higher on the other side of the tower. So the drum door and the two lifts beside the reception desk work as one
//! lift: walk up, press Space or A, the picture fades, and you stand at the other end. F7 pressed twice takes you to the
//! lobby from anywhere. The plugin moves only the player, and changes no file.
//!
//! 22 Dec 2026: with the grand entrance hall (Grand-Entrance-44) the way in is a walk. While the game knows that hall's
//! model, the drum door and the two lifts make no offer any more; F7 stays.
//!
//! 22 Dec 2026: the lift to the penthouse. Its doors stand in the lobby's back wall and in the entry of the suite on the west
//! wing's top floor. The offer is the game's own small prompt in the corner. While it is dark the floors count by. Who owns the
//! penthouse is said by the casino plugin (`legendary.home`), and only changes the words.
//!
//! 23 Dec 2026: the second lift goes to the three suites on the 6th floor, one floor below the penthouse.
//! 24 Dec 2026: the ride is to be seen: when the cabin's plugin (LegendaryLift114) says it is ready, he stands in the cabin while it goes; else it stays dark and the floors count by.
//! 24 Dec 2026: both lifts go higher: the first to the Sky Bar on the roof of the west wing, the second to the helipad on the roof of the casino (a second line, on Y).
#![no_std]
#![allow(non_snake_case)]
#[cfg(test)]
extern crate std;
use core::ffi::CStr;

/// A place in the resort's own metres (x across the front, d toward the lagoon) as a place in the world.
const fn at(x: f32, d: f32, z: f32) -> Spot { Spot { x: -116.05 + 0.9396926 * x - 0.3420201 * d, y: 3119.125 - 0.3420201 * x - 0.9396926 * d, z } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot { pub x: f32, pub y: f32, pub z: f32 }
impl Spot { fn d2(self, o: Spot) -> f32 { (self.x - o.x) * (self.x - o.x) + (self.y - o.y) * (self.y - o.y) } }

/// Headings in radians, 0 = north, counter-clockwise. The front of the resort looks 20 degrees east of north.
const TO_STREET: f32 = 5.934_119;
const TO_LAGOON: f32 = 2.792_527;
pub struct End { pub spot: Spot, pub heading: f32 }
/// `here`: the player's middle when he stands there. `near`: how close on the floor for the offer.
pub struct Door { pub here: Spot, pub near: f32, pub line: &'static CStr, pub to: usize }
/// The lifts: always there, whichever way one came in. The penthouse's: up is the first, down the second. The suites': up the third, down the fourth.
pub struct Lift { pub here: Spot, pub near: f32, pub words: [&'static CStr; 2], pub to: usize, /** where it goes on Y */ pub also: Option<([&'static CStr; 2], usize)> }
pub const NOWHERE: usize = usize::MAX;
pub const LIFTS: [Lift; 6] = [
    Lift { here: at(-4.16, 18.72, 8.06), near: 1.15, words: [c"Lift up to the Legend Penthouse", c"Lift up to your penthouse"], to: 3, also: Some(([c"Lift up to the Sky Bar"; 2], 7)) },
    Lift { here: at(-65.95, 95.20, 27.82), near: 1.15, words: [c"Lift down to the lobby", c"Lift down to the lobby"], to: 4, also: Some(([c"Lift up to the Sky Bar"; 2], 12)) },
    Lift { here: at(-6.44, 18.72, 8.06), near: 1.05, words: [c"Lift up to the Legend Suites", c"Lift up to the Legend Suites"], to: 5, also: Some(([c"Lift up to the helipad"; 2], 9)) },
    Lift { here: at(-65.95, 95.20, 24.63), near: 1.10, words: [c"Lift down to the lobby", c"Lift down to the lobby"], to: 6, also: None },
    Lift { here: at(-64.80, 89.05, 32.29), near: 1.05, words: [c"Lift down to the lobby", c"Lift down to the lobby"], to: 8, also: Some(([c"Lift down to the Legend Penthouse", c"Lift down to your penthouse"], 11)) },
    Lift { here: at(65.25, 23.05, 21.46), near: 0.95, words: [c"Lift down to the lobby", c"Lift down to the lobby"], to: 10, also: None },
];
pub const FLOORS: [&CStr; 9] = [c"L", c"2", c"3", c"4", c"5", c"6", c"PH", c"SKY", c"H"];
pub const RIDE_MS: u32 = 3300;    // so long it stays dark in the lift, while the floors count (the ride's sound comes to rest just after it)
pub const CABIN_MS: u32 = 5600;   // the ride in the cabin, as long as LegendaryLift114 makes it (RIDE)
pub const CHIME_MS: u32 = 2900;   // the bell, a moment before the doors open
const TO_WINDOWS: f32 = 4.363_323; // from the lift upstairs toward the balcony
pub const ENDS: [End; 13] = [
    End { spot: at(4.6, 14.0, 8.10), heading: TO_LAGOON },     // from the lift by the desk, a few steps into the lobby
    End { spot: at(3.7, -25.9, 3.40), heading: TO_STREET },    // beside the drum door, facing the drive (a bollard stands in the middle)
    End { spot: at(0.6, 15.4, 8.10), heading: TO_STREET },     // F7: the open middle of the lobby, facing the desk; by the lift the concierge stood before the camera
    End { spot: at(-64.10, 95.20, 27.86), heading: TO_WINDOWS }, // out of the lift in the penthouse
    End { spot: at(-4.16, 16.80, 8.10), heading: TO_STREET },  // out of the lift in the lobby
    End { spot: at(-65.25, 98.05, 24.68), heading: TO_LAGOON }, // out of the lift on the 6th floor, looking along the corridor
    End { spot: at(-6.44, 16.80, 8.10), heading: TO_STREET },  // out of the suites' lift in the lobby
    End { spot: at(-64.80, 90.25, 32.33), heading: TO_LAGOON },   // out of the lift on the roof of the wing: the Sky Bar
    End { spot: at(-4.16, 16.80, 8.10), heading: TO_STREET },  // from the Sky Bar into the lobby
    End { spot: at(65.25, 21.80, 21.50), heading: TO_STREET },  // the helipad on the casino's roof
    End { spot: at(-6.44, 16.80, 8.10), heading: TO_STREET },  // from the helipad into the lobby
    End { spot: at(-64.10, 95.20, 27.86), heading: TO_WINDOWS }, // from the Sky Bar down to the penthouse
    End { spot: at(-64.80, 90.25, 32.33), heading: TO_LAGOON },   // from the penthouse up to the Sky Bar
];
/// The five stops: 0 lobby, 1 the 6th floor, 2 penthouse, 3 Sky Bar, 4 helipad. Where each lift stands, where one comes out at a stop, and the end of him who chose nothing.
pub const STOP: [usize; 6] = [0, 2, 0, 1, 3, 4]; pub const ARRIVE: [usize; 5] = [4, 5, 3, 7, 9]; pub const BACK_AT: [usize; 6] = [4, 3, 6, 5, 7, 9];
pub const STOPS: [[&CStr; 2]; 5] = [[c"Lobby and casino"; 2], [c"Legend Suites, 6th floor"; 2], [c"Legend Penthouse", c"Your penthouse"], [c"Sky Bar"; 2], [c"Helipad"; 2]];
/// The four other stops, from the lowest up: on A, X, Y and B.
pub fn others(i: usize) -> [usize; 4] { let mut o = [0; 4]; let mut n = 0; for k in 0..5 { if k != STOP[i] { o[n] = k; n += 1; } } o }
pub const WAIT_MS: u32 = 45_000;  // so long the cabin waits for him to choose
/// The floors (in FLOORS) a lift passes on its way to that end.
pub const fn ride(to: usize) -> &'static [usize] { match to { 3 => &[0, 1, 2, 3, 4, 5, 6], 4 => &[6, 5, 4, 3, 2, 1, 0], 5 => &[0, 1, 2, 3, 4, 5], 7 => &[0, 1, 2, 3, 4, 5, 6, 7], 8 => &[7, 6, 5, 4, 3, 2, 1, 0], 9 => &[0, 1, 2, 3, 8], 10 => &[8, 3, 2, 1, 0], 11 => &[7, 6], 12 => &[6, 7], _ => &[5, 4, 3, 2, 1, 0] } }
pub const DOORS: [Door; 3] = [
    Door { here: at(0.0, -25.3, 3.36), near: 3.4, line: c"Up to the lobby", to: 0 },
    Door { here: at(7.4, 10.2, 8.06), near: 1.7, line: c"Down to the street entrance", to: 1 },
    Door { here: at(-7.4, 10.2, 8.06), near: 1.7, line: c"Down to the street entrance", to: 1 },
];
pub const LOBBY: usize = 2;
pub const HEIGHT: f32 = 1.2;      // the player's middle may be this much off the door's height
pub const OUT_MS: u32 = 350;      // picture goes dark
pub const IN_MS: u32 = 600;       // and comes back
pub const SHORT_MS: u32 = 700;    // dark at least this long inside the resort
pub const LONG_MS: u32 = 5000;    // and this long after a jump across the map: the area has to load
pub const LIMIT_MS: u32 = 15000;  // never dark longer than this
pub const FAR: f32 = 250.0;
pub const MIDDLE: f32 = 1.045;    // his middle over the ground he stands on
pub const REST_MS: u32 = 900;     // no new offer right after an arrival
pub const ASK_MS: u32 = 5000;     // the second F7 counts within this time

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key { None, Go, Jump, /** the second line, on Y */ Also, /** on X */ Third, /** on B */ Fourth }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Show { Nothing, Offer(usize), Lift(usize), /** the lift stands ready: one line */ Call(usize), /** in the cabin: the four other floors */ Choose(usize), AskJump, Dark(u8), Ride(usize), /** after a jump across the map: the house's name while the rooms come in, how far (0 to 1000) and how dark */ Welcome(u16, u8) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Nothing, Move(usize), /** into the cabin, on the way to that end */ Cabin(usize), /** into the cabin, the doors stay open until he has chosen */ Enter(usize), /** from this stop to that one, he is inside already */ Floor(usize, usize), Free }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase { Rest, Out(usize, bool, u32), Hold(bool, u32), Ride(usize, u32), Cabin(usize, u32, bool), Step(usize, u32), Choose(usize, u32), In(bool, u32) }
/// What the player is, this frame. `loaded`: the ground around him is in.
#[derive(Clone, Copy)]
pub struct Me { pub spot: Option<Spot>, pub walking: bool, pub loaded: bool, pub hall: bool, /** the inside of the lift stands ready */ pub cabin: bool }

/// All decisions, without the game, so they can be tested.
pub struct Plan { phase: Phase, quiet: Option<u32>, asked: Option<u32> }
fn since(now: u32, then: u32) -> u32 { now.wrapping_sub(then) }
/// The end of a ride for the other plugins (common/bound.rs): three whole numbers in centimetres, "-6512 299433 2786", with a zero at the end.
pub fn note(p: Spot) -> [u8; 48] {
    let mut out = [0u8; 48]; let mut at = 0;
    for v in [p.x, p.y, p.z] {
        let c = (v * 100.0) as i32; if at > 0 { out[at] = b' '; at += 1; } if c < 0 { out[at] = b'-'; at += 1; }
        let mut d = [0u8; 10]; let mut n = 0; let mut c = c.unsigned_abs(); loop { d[n] = b'0' + (c % 10) as u8; n += 1; c /= 10; if c == 0 { break } }
        while n > 0 { n -= 1; out[at] = d[n]; at += 1; }
    }
    out
}
pub fn door(me: Spot) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, d) in DOORS.iter().enumerate() {
        let q = d.here.d2(me);
        if (me.z - d.here.z).abs() < HEIGHT && q < d.near * d.near && best.map_or(true, |(_, b)| q < b) { best = Some((i, q)); }
    }
    best.map(|(i, _)| i)
}
pub fn lift(me: Spot) -> Option<usize> { LIFTS.iter().position(|l| (me.z - l.here.z).abs() < HEIGHT && l.here.d2(me) < l.near * l.near) }
/// Is that place on the resort's ground, inside or outside its houses?
pub fn on_site(p: Spot) -> bool {
    let (u, v) = (p.x + 116.05, p.y - 3119.125);
    let (x, d) = (0.939_692_6 * u - 0.342_020_1 * v, -0.342_020_1 * u - 0.939_692_6 * v);
    (-85.0..125.0).contains(&x) && (-105.0..225.0).contains(&d) && (0.0..45.0).contains(&p.z)
}
impl Plan {
    /// The game begins with him on the property (his save was made here): the same dark as after a jump, until the rooms are in.
    pub fn wake(&mut self, now: u32) { if self.phase == Phase::Rest { self.phase = Phase::Hold(true, now); self.asked = None; } }
    pub const fn new() -> Self { Plan { phase: Phase::Rest, quiet: None, asked: None } }
    pub fn busy(&self) -> bool { self.phase != Phase::Rest || self.asked.is_some() }
    /// Is a door so near that the offer may be needed next frame?
    pub fn close(me: &Me) -> bool { me.spot.map_or(false, |p| DOORS.iter().any(|d| d.here.d2(p) < 30.0 * 30.0) || LIFTS.iter().any(|d| d.here.d2(p) < 12.0 * 12.0)) }
    pub fn step(&mut self, me: Me, key: Key, now: u32) -> (Show, Act) {
        match self.phase {
            Phase::Rest => {
                if self.asked.map_or(false, |t| since(now, t) > ASK_MS) { self.asked = None; }
                if self.quiet.map_or(false, |t| since(now, t) > REST_MS) { self.quiet = None; }
                let Some(p) = me.spot else { return (Show::Nothing, Act::Nothing) };
                if key == Key::Jump {
                    if self.asked.is_some() { self.asked = None; return self.go(LOBBY, p, now); }
                    self.asked = Some(now);
                }
                if me.walking && self.quiet.is_none() {
                    if let Some(i) = lift(p) {
                        if me.cabin {
                            if key == Key::Go { self.asked = None; self.phase = Phase::Step(i, now); return (Show::Dark(0), Act::Nothing); }
                            if self.asked.is_none() { return (Show::Call(i), Act::Nothing); }
                        }
                        if key == Key::Go && LIFTS[i].to != NOWHERE { self.asked = None; return self.go(LIFTS[i].to, p, now); }
                        if let (Key::Also, Some((_, to))) = (key, LIFTS[i].also) { self.asked = None; return self.go(to, p, now); }
                        if self.asked.is_none() { return (Show::Lift(i), Act::Nothing); }
                    }
                }
                let offer = if me.walking && !me.hall && self.quiet.is_none() { door(p) } else { None };
                if let (Some(i), Key::Go) = (offer, key) { self.asked = None; return self.go(DOORS[i].to, p, now); }
                if self.asked.is_some() { return (Show::AskJump, Act::Nothing); }
                (offer.map_or(Show::Nothing, Show::Offer), Act::Nothing)
            }
            Phase::Out(to, far, t) => {
                let k = since(now, t);
                if k < OUT_MS { return (Show::Dark((k * 255 / OUT_MS) as u8), Act::Nothing); }
                if to >= 3 && me.cabin { self.phase = Phase::Cabin(to, now, false); return (Show::Dark(255), Act::Cabin(to)); }
                self.phase = if to >= 3 { Phase::Ride(to, now) } else { Phase::Hold(far, now) };
                (Show::Dark(255), Act::Move(to))
            }
            Phase::Hold(far, t) => {
                let k = since(now, t);
                if (k >= if far { LONG_MS } else { SHORT_MS } && me.loaded) || k >= LIMIT_MS { self.phase = Phase::In(far, now); return (if far { Show::Welcome(1000, 255) } else { Show::Dark(255) }, Act::Free); }
                (if far { Show::Welcome((k * 1000 / LONG_MS).min(1000) as u16, 255) } else { Show::Dark(255) }, Act::Nothing)
            }
            Phase::Ride(to, t) => {
                let k = since(now, t);
                if (k >= RIDE_MS && me.loaded) || k >= LIMIT_MS { self.phase = Phase::In(false, now); return (Show::Dark(255), Act::Free); }
                let way = ride(to); let n = (k as usize * way.len() / RIDE_MS as usize).min(way.len() - 1); (Show::Ride(way[n]), Act::Nothing)
            }
            Phase::Step(i, t) => {
                let k = since(now, t); if k < OUT_MS { return (Show::Dark((k * 255 / OUT_MS) as u8), Act::Nothing); }
                self.phase = Phase::Choose(i, now); (Show::Dark(255), Act::Enter(STOP[i]))
            }
            Phase::Choose(i, t) => {
                let k = since(now, t); if k >= WAIT_MS { self.phase = Phase::Hold(false, now); return (Show::Dark(255), Act::Move(BACK_AT[i])); }
                if k > 520 { if let Some(n) = match key { Key::Go => Some(0), Key::Third => Some(1), Key::Also => Some(2), Key::Fourth => Some(3), _ => None } { let b = others(i)[n]; self.phase = Phase::Cabin(ARRIVE[b], now, true); return (Show::Nothing, Act::Floor(STOP[i], b)); } return (Show::Choose(i), Act::Nothing); }
                let a = if k < 160 { 255 } else { 255 - (k.min(480) - 160) * 255 / 320 }; (if a > 0 { Show::Dark(a as u8) } else { Show::Nothing }, Act::Nothing)
            }
            Phase::Cabin(to, t, within) => {
                let k = since(now, t);
                if k >= CABIN_MS { self.phase = Phase::Hold(false, now); return (Show::Dark(255), Act::Move(to)); }
                let a = if within && k < 480 { 0 } else if k < 160 { 255 } else if k < 480 { 255 - (k - 160) * 255 / 320 } else if k > CABIN_MS - OUT_MS { (k + OUT_MS - CABIN_MS) * 255 / OUT_MS } else { 0 };
                (if a > 0 { Show::Dark(a as u8) } else { Show::Nothing }, Act::Nothing)
            }
            Phase::In(far, t) => {
                let k = since(now, t);
                if k >= IN_MS { self.phase = Phase::Rest; self.quiet = Some(now); return (Show::Nothing, Act::Nothing); }
                let a = 255 - (k * 255 / IN_MS) as u8; (if far { Show::Welcome(1000, a) } else { Show::Dark(a) }, Act::Nothing)
            }
        }
    }
    fn go(&mut self, to: usize, from: Spot, now: u32) -> (Show, Act) {
        self.phase = Phase::Out(to, ENDS[to].spot.d2(from) > FAR * FAR, now);
        (Show::Dark(0), Act::Nothing)
    }
}
/// A key going down (not held, not with Alt): F7 asks for the lobby. Everything else is a line in the corner, which hears the controller and the keyboard itself.
pub fn key(code: u32, alt: i32, held: i32, up: i32) -> Key {
    if alt != 0 || held != 0 || up != 0 { return Key::None; }
    if code == 0x76 { Key::Jump } else { Key::None }
}

#[cfg(not(test))] #[path = "../common/ask.rs"] mod ask;
#[cfg(not(test))]
mod game {
    use crate::ask::{hudNotice, hudPrompt, hudPromptFor, hudPromptPressed, hudPromptDelete};
    use super::*;
    use core::ffi::{c_char, c_void};
    use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::*};
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point { x: f32, y: f32, z: f32, w: f32 }
    #[link(name = "ViceHook", kind = "raw-dylib")]
    extern "C" {
        fn scriptRegister(module: *mut c_void, entry: extern "C" fn());
        fn scriptUnregister(module: *mut c_void);
        fn scriptWait(ms: u32);
        fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
        fn keyboardHandlerRegister(handler: extern "C" fn(u32, u16, u8, i32, i32, i32, i32));
        fn keyboardHandlerUnregister(handler: extern "C" fn(u32, u16, u8, i32, i32, i32, i32));
        fn getGameVersion() -> u32;
        fn getHookVersion() -> u32;
        fn logLine(line: *const c_char);
 
 
        fn eventSubscribe(module: *mut c_void, name: *const c_char, hear: extern "C" fn(*const c_char, *const c_char, *mut c_void), with: *mut c_void) -> i32;
        fn eventUnsubscribe(id: i32) -> i32;
        fn eventEmit(name: *const c_char, json: *const c_char) -> i32;
        fn audioPlay(path: *const u16, volume: f32, again: i32) -> i32;
        fn drawRect(x: f32, y: f32, w: f32, h: f32, rgba: u32);
        fn drawText(text: *const c_char, x: f32, y: f32, size: f32, rgba: u32, align: i32);
        fn nativeExists(id: u64) -> i32;
        fn nativeInit(id: u64);
        fn nativePush64(value: u64);
        fn nativeCall() -> *const u64;
    }
    #[link(name = "kernel32")]
    extern "system" { fn GetModuleFileNameW(module: *mut c_void, out: *mut u16, cap: u32) -> u32; fn GetEnvironmentVariableA(name: *const c_char, out: *mut u8, cap: u32) -> u32; fn SetEnvironmentVariableA(name: *const c_char, value: *const c_char) -> i32; }
    /// Tells the others where the ride ends, so that the rooms and their people are ready when the doors open; None when he is there.
    fn bound(to: Option<usize>) { unsafe { match to { Some(i) => { let n = note(ENDS[i].spot); SetEnvironmentVariableA(c"LEGENDARY_BOUND".as_ptr(), n.as_ptr().cast()); } None => { SetEnvironmentVariableA(c"LEGENDARY_BOUND".as_ptr(), core::ptr::null()); } } } }
    /// Does the cabin's plugin say that the inside of the lift is there?
    fn cabin() -> bool { let mut b = [0u8; 8]; unsafe { GetEnvironmentVariableA(c"LEGENDARY_CABIN".as_ptr(), b.as_mut_ptr(), 8) == 1 && b[0] == b'1' } }
    /// One of the lift's sounds, from beside the program; without the file it stays quiet.
    fn sound(name: &str, volume: f32) {
        let mut p = [0u16; 1024];
        let n = unsafe { GetModuleFileNameW(core::ptr::null_mut(), p.as_mut_ptr(), 1024) } as usize; if n == 0 || n >= 1024 { return; }
        let Some(cut) = p[..n].iter().rposition(|&c| c == 92 || c == 47) else { return };
        let mut at = cut + 1;
        for part in ["mods\\Standing41D\\sounds\\home\\", name, ".wav"] { for b in part.bytes() { if at >= 1023 { return; } p[at] = b as u16; at += 1; } }
        p[at] = 0; unsafe { audioPlay(p.as_ptr(), volume, 0); }
    }
    // Ids from ViceHook's sdk/inc/natives.h.
    const PLAYER_PED_ID: u64 = 0x6471F11FF69D8A77;
    const GET_ENTITY_COORDS: u64 = 0x6C660BB25792A0F9;
    const GET_GAME_TIMER: u64 = 0x582C0998B0981713;
    const IS_PED_IN_ANY_VEHICLE: u64 = 0xE2DA35F466854298;
    const IS_ENTITY_DEAD: u64 = 0x18AFB44582A4E077;
    const HAS_COLLISION: u64 = 0xAD4630A3414E9FF6;
    const REQUEST_COLLISION: u64 = 0x9D5FCC36F5C8DF0E;
    const SET_ENTITY_COORDS: u64 = 0xF9F5FD94F97BC258;
    const SET_ENTITY_HEADING: u64 = 0xBA3B9AE430D463F9;
    const VIEW_BEHIND: u64 = 0x95941094E5DD8264;     // the player's camera back behind him, level
    const FREEZE_ENTITY_POSITION: u64 = 0x294E68AB82610485;
    const LOADING_SCREEN: u64 = 0x6F9A64F38E2B40A7;     // GET_IS_LOADING_SCREEN_ACTIVE
    const FADED_OUT: u64 = 0x20D007B80AB8D37F;          // IS_SCREEN_FADED_OUT
    const NATIVES: [u64; 11] = [IS_MODEL_VALID, PLAYER_PED_ID, GET_ENTITY_COORDS, GET_GAME_TIMER, IS_PED_IN_ANY_VEHICLE, IS_ENTITY_DEAD, HAS_COLLISION, REQUEST_COLLISION, SET_ENTITY_COORDS, SET_ENTITY_HEADING, FREEZE_ENTITY_POSITION];
    const GAME_BUILD: u32 = 1794606036; // Xbox Series 1.0.2.1
    const HOOK_MIN: u32 = 0x001000; // ViceHook 0.16.0

    static mut MODULE: *mut c_void = core::ptr::null_mut();
    static STOP: AtomicBool = AtomicBool::new(false);
    static PRESSED: AtomicU32 = AtomicU32::new(0);
    static OWNED: AtomicBool = AtomicBool::new(false);
    /// This journey ends at the lift's doors: they are heard opening.
    static ENDS_LIFT: AtomicBool = AtomicBool::new(false);
    /// He was in the cabin on the way: its own plugin made the noises.
    static SEEN: AtomicBool = AtomicBool::new(false);
    static HEARS: AtomicU32 = AtomicU32::new(0);
    /// `{"owner":1}` from the casino plugin.
    extern "C" fn home(_: *const c_char, json: *const c_char, _: *mut c_void) {
        if json.is_null() { return; }
        let s = unsafe { CStr::from_ptr(json) }.to_bytes(); if let Some(i) = s.windows(8).position(|w| w == b"\"owner\":") { OWNED.store(s.get(i + 8) == Some(&b'1'), Release); }
    }
    /// The grand entrance hall is part of this copy (its model is known): people walk in, no door has to move them.
    static HALL_IN: AtomicBool = AtomicBool::new(false);
    const HALL: u64 = 0x814560D46C5AE58C; // legendary_grand_hall_01
    const IS_MODEL_VALID: u64 = 0xF848F103C6D37271;
    fn log(s: &CStr) { unsafe { logLine(s.as_ptr()) } }
    fn cells<const K: usize>(id: u64, args: &[u64]) -> Option<[u64; K]> {
        unsafe { nativeInit(id); for &a in args { nativePush64(a); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; K]>().read_unaligned()) } }
    }
    const fn joaat(s: &[u8]) -> u32 { let mut h = 0u32; let mut i = 0; while i < s.len() { h = h.wrapping_add(s[i] as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; i += 1; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) }
    const ON_Y: u32 = joaat(b"input_context_y"); const ON_X: u32 = joaat(b"input_context_x"); const ON_B: u32 = joaat(b"input_context_b");
    /// To the cabin (LegendaryLift114): 3 to 12 the old rides, 20 to 44 from stop to stop, 50 to 54 come in and wait.
    fn tell(n: usize) { let mut j = *b"{\"to\":00}\0"; j[6] = b'0' + (n / 10) as u8; j[7] = b'0' + (n % 10) as u8; unsafe { eventEmit(c"legendary.lift".as_ptr(), j.as_ptr().cast()); } }
    /// The small lines in the corner: what they are about, their handles and the key each of them stands for.
    struct Corner { what: (u8, usize, usize), on: [(i32, Key); 4] }
    impl Corner {
        const fn new() -> Self { Corner { what: (0, 0, 0), on: [(0, Key::None); 4] } }
        fn drop_all(&mut self) { for q in &mut self.on { if q.0 > 0 { unsafe { hudPromptDelete(q.0); } } q.0 = 0; } self.what = (0, 0, 0); }
        fn pressed(&self) -> Option<Key> { self.on.iter().find(|q| q.0 > 0 && unsafe { hudPromptPressed(q.0) } != 0).map(|q| q.1) }
        fn want(&mut self, w: (u8, usize, usize)) {
            if w == self.what { return } self.drop_all(); let (i, o) = (w.1, w.2);
            match w.0 {
                0 => return,
                1 => { self.on[0] = (unsafe { hudPrompt(LIFTS[i].words[o].as_ptr()) }, Key::Go); if let Some(a) = LIFTS[i].also { self.on[1] = (unsafe { hudPromptFor(a.0[o].as_ptr(), ON_Y) }, Key::Also); } }
                2 => self.on[0] = (unsafe { hudPrompt(c"Step into the elevator".as_ptr()) }, Key::Go),
                4 => self.on[0] = (unsafe { hudPrompt(DOORS[i].line.as_ptr()) }, Key::Go),
                5 => self.on[0] = (unsafe { hudNotice(0, c"F7 once more takes you straight to the lobby".as_ptr(), ASK_MS as f32 / 1000.0) }, Key::None),
                _ => for (n, b) in others(i).into_iter().enumerate() { let t = STOPS[b][o].as_ptr(); self.on[n] = (unsafe { if n == 0 { hudPrompt(t) } else { hudPromptFor(t, [0, ON_X, ON_Y, ON_B][n]) } }, [Key::Go, Key::Third, Key::Also, Key::Fourth][n]); }
            }
            if self.on.iter().any(|q| q.0 > 0) { self.what = w; }
        }
    }
    fn yes(id: u64, args: &[u64]) -> bool { cells::<1>(id, args).map_or(false, |[r]| r & 0xFF != 0) }
    fn pair(s: Spot) -> [u64; 2] { unsafe { core::mem::transmute(Point { x: s.x, y: s.y, z: s.z, w: 0.0 }) } }
    fn me(waiting: bool) -> ([u64; 2], Me) {
        let e = cells::<2>(PLAYER_PED_ID, &[]).unwrap_or([0, 0]);
        if e == [0, 0] { return (e, Me { spot: None, walking: false, loaded: false, hall: false, cabin: false }); }
        let spot = cells::<2>(GET_ENTITY_COORDS, &[e[0], e[1], 0]).map(|v| { let p: Point = unsafe { core::mem::transmute(v) }; Spot { x: p.x, y: p.y, z: p.z } }).filter(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
        let near = spot.map_or(false, |p| door(p).is_some() || lift(p).is_some());
        let walking = near && !yes(IS_PED_IN_ANY_VEHICLE, &[e[0], e[1], 0, 0, 0]) && !yes(IS_ENTITY_DEAD, &[e[0], e[1]]);
        (e, Me { spot, walking, loaded: waiting && yes(HAS_COLLISION, &[e[0], e[1]]), hall: HALL_IN.load(Relaxed), cabin: cabin() })
    }
    fn go(e: [u64; 2], to: usize) {
        let v = pair(ENDS[to].spot);
        cells::<1>(FREEZE_ENTITY_POSITION, &[e[0], e[1], 1]);
        cells::<1>(REQUEST_COLLISION, &[v[0], v[1]]);
        // the game wants the ground under him here and adds his height itself: with the height of his middle he fell a metre at every arrival (seen on film, 29 December 2026)
        let v = pair(Spot { z: ENDS[to].spot.z - MIDDLE, ..ENDS[to].spot });
        cells::<1>(SET_ENTITY_COORDS, &[e[0], e[1], v[0], v[1], 0, 0, 0, 0, (-1.0f32).to_bits() as u64]);
        cells::<1>(SET_ENTITY_HEADING, &[e[0], e[1], ENDS[to].heading.to_bits() as u64]);
    }
    extern "C" fn pressed(code: u32, _: u16, _: u8, _: i32, alt: i32, held: i32, up: i32) {
        if key(code, alt, held, up) == Key::Jump { PRESSED.store(1, Release); }
    }
    /// {"key":1} from another plugin counts as his A at a lift, 2 as X, 3 as Y, 4 as B (tests ride that way; it only works where the line in the corner stands).
    static RIDES: AtomicU32 = AtomicU32::new(0); static TOLD: AtomicU32 = AtomicU32::new(0);
    extern "C" fn told(_: *const c_char, json: *const c_char, _: *mut c_void) {
        if json.is_null() { return; }
        let s = unsafe { CStr::from_ptr(json) }.to_bytes(); if let Some(i) = s.windows(6).position(|w| w == b"\"key\":") { if let Some(&c) = s.get(i + 6) { if (b'1'..=b'4').contains(&c) { TOLD.store((c - b'0') as u32, Release); } } }
    }
    extern "C" fn unload() { STOP.store(true, Release); for id in [HEARS.swap(0, AcqRel), RIDES.swap(0, AcqRel)] { if id != 0 { unsafe { eventUnsubscribe(id as i32); } } } }
    extern "C" fn entry() {
        unsafe { unloadHandlerRegister(MODULE, unload); }
        unsafe {
            if getGameVersion() != GAME_BUILD || getHookVersion() < HOOK_MIN || NATIVES.iter().any(|&n| nativeExists(n) == 0) { log(c"LegendaryDoors41 inactive: needs game build 1.0.2.1 and ViceHook 0.16.0 or later"); return; }
        }
        log(c"LegendaryDoors41 ready: street door, the lifts to the penthouse, the suites, the Sky Bar and the helipad, F7 twice for the lobby");
        let id = unsafe { eventSubscribe(MODULE, c"legendary.home".as_ptr(), home, core::ptr::null_mut()) }; if id > 0 { HEARS.store(id as u32, Release); }
        let id = unsafe { eventSubscribe(MODULE, c"legendary.ride".as_ptr(), told, core::ptr::null_mut()) }; if id > 0 { RIDES.store(id as u32, Release); }
        let mut prompt = Corner::new();
        let mut plan = Plan::new();
        let mut held: Option<[u64; 2]> = None;
        let mut looked = 0u32;
        let mut bell: Option<u32> = None;      // the lift rides: when the bell rings
        let mut ahead: Option<usize> = None;   // the end of the ride he is on
        let mut behind = 0u8; let turns = unsafe { nativeExists(VIEW_BEHIND) != 0 };   // after an arrival the view goes behind him, into the room; before, he often looked at himself and the lift
        bound(None);
        // the first moment of the evening: on the property the house's name covers the picture until the rooms are in
        let mut woke = unsafe { nativeExists(LOADING_SCREEN) == 0 || nativeExists(FADED_OUT) == 0 };
        loop {
            let (e, now_me) = me(held.is_some());
            if !woke && e != [0, 0] && yes(HAS_COLLISION, &[e[0], e[1]]) && !yes(LOADING_SCREEN, &[]) && !yes(FADED_OUT, &[]) {
                if let Some(p) = now_me.spot { woke = true; if on_site(p) {
                    cells::<1>(FREEZE_ENTITY_POSITION, &[e[0], e[1], 1]); held = Some(e); plan.wake(cells::<1>(GET_GAME_TIMER, &[]).map_or(0, |[t]| t as u32));
                    log(c"LegendaryDoors41 the save begins on the property: dark until the rooms are in");
                } else { log(c"LegendaryDoors41 the save begins somewhere else"); } }
            }
            unsafe { scriptWait(if plan.busy() || Plan::close(&now_me) { 0 } else { 100 }); }
            if STOP.load(Acquire) { bound(None); prompt.drop_all(); if let Some(h) = held { cells::<1>(FREEZE_ENTITY_POSITION, &[h[0], h[1], 0]); } return; }
            let mut key = if PRESSED.swap(0, AcqRel) != 0 { Key::Jump } else { Key::None };
            if let Some(k) = prompt.pressed() { key = k; }
            let t = TOLD.swap(0, AcqRel); if t != 0 && prompt.what.0 != 0 { key = [Key::None, Key::Go, Key::Third, Key::Also, Key::Fourth][t as usize]; }
            let now = cells::<1>(GET_GAME_TIMER, &[]).map_or(0, |[t]| t as u32);
            if now.wrapping_sub(looked) > 2000 { looked = now; let h = yes(IS_MODEL_VALID, &[HALL]); if h != HALL_IN.swap(h, Relaxed) && h { log(c"LegendaryDoors41 the entrance hall is in: walk in, no lift needed"); } }
            let (show, act) = plan.step(now_me, key, now);
            match act {
                Act::Move(to) => { go(e, to); bound(None); ahead = None; behind = 255; held = Some(e); if to >= 3 && !SEEN.swap(false, AcqRel) { ENDS_LIFT.store(true, Release); sound("lift_doors_close", 0.55); sound("lift_ride", 0.60); bell = Some(now); } log(match to { 1 => c"LegendaryDoors41 to the street", 3 => c"LegendaryDoors41 up to the penthouse", 5 => c"LegendaryDoors41 up to the suites", 7 | 12 => c"LegendaryDoors41 up to the Sky Bar", 9 => c"LegendaryDoors41 up to the helipad", 11 => c"LegendaryDoors41 down to the penthouse", _ => c"LegendaryDoors41 to the lobby" }); }
                Act::Cabin(to) => { bound(Some(to)); ahead = Some(to); tell(to); SEEN.store(true, Release); held = Some(e); log(c"LegendaryDoors41 a ride in the cabin"); }
                Act::Enter(a) => { tell(50 + a); SEEN.store(true, Release); held = Some(e); log(c"LegendaryDoors41 into the cabin: which floor?"); }
                Act::Floor(a, b) => { bound(Some(ARRIVE[b])); ahead = Some(ARRIVE[b]); tell(20 + a * 5 + b); SEEN.store(true, Release); held = Some(e); log(c"LegendaryDoors41 he has chosen a floor"); }
                Act::Free => if let Some(h) = held.take() { behind = behind.min(3); if bell.take().is_some() { sound("lift_chime", 0.50); } if ENDS_LIFT.swap(false, AcqRel) { sound("lift_doors_open", 0.55); } cells::<1>(FREEZE_ENTITY_POSITION, &[h[0], h[1], 0]); },
                Act::Nothing => {}
            }
            if behind > 0 { if turns { cells::<1>(VIEW_BEHIND, &[]); } if behind < 255 { behind -= 1; } }
            // the ground where he is going, all through the ride
            if let Some(i) = ahead { let v = pair(ENDS[i].spot); cells::<1>(REQUEST_COLLISION, &[v[0], v[1]]); }
            if bell.map_or(false, |t| since(now, t) >= CHIME_MS) { bell = None; sound("lift_chime", 0.50); }
            // the small prompt in the corner, one at a time
            let own = OWNED.load(Acquire) as usize; prompt.want(match show { Show::Lift(i) => (1, i, own), Show::Call(i) => (2, i, own), Show::Choose(i) => (3, i, own), Show::Offer(i) => (4, i, own), Show::AskJump => (5, 0, 0), _ => (0, 0, 0) });
            match show {
                Show::Lift(_) | Show::Call(_) | Show::Choose(_) | Show::Offer(_) | Show::AskJump => {}
                Show::Ride(n) => unsafe {
                    drawRect(0.0, 0.0, 1.0, 1.0, 0x0000_00FF);
                    drawRect(0.46, 0.418, 0.08, 0.0015, 0xCEA768FF); drawRect(0.46, 0.560, 0.08, 0.0015, 0xCEA768FF);
                    drawText(FLOORS[n].as_ptr(), 0.5, 0.445, 0.062, 0xF4CE89FF, 1);
                    drawText(c"LEGENDARY RESORT & CASINO".as_ptr(), 0.5, 0.580, 0.014, 0xA88A5AFF, 1);
                },
                Show::Welcome(p, a) => unsafe {
                    // the letters come up in the first half second
                    let a = a.max(1) as u32; let gold = |c: u32| c & !255 | a * (p as u32 * 3 / 2).min(255) / 255; let (l, w) = (0.375, 0.25);
                    drawRect(0.0, 0.0, 1.0, 1.0, a);
                    drawRect(l, 0.405, w, 0.0015, gold(0xCEA768FF)); drawRect(l, 0.545, w, 0.0015, gold(0xCEA768FF));
                    drawText(c"L E G E N D A R Y".as_ptr(), 0.5, 0.430, 0.056, gold(0xF4CE89FF), 1);
                    drawText(c"R E S O R T   &   C A S I N O".as_ptr(), 0.5, 0.505, 0.015, gold(0xCDB07AFF), 1);
                    drawRect(0.44, 0.606, 0.12, 0.0020, gold(0x33291AFF)); drawRect(0.44, 0.606, 0.12 * p as f32 / 1000.0, 0.0020, gold(0xF4CE89FF));
                },
                Show::Dark(a) => unsafe { drawRect(0.0, 0.0, 1.0, 1.0, 0x0000_0000 | a.max(1) as u32) },
                Show::Nothing => {}
            }
        }
    }
    #[no_mangle]
    pub extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
        unsafe { match reason { 1 => { MODULE = module; scriptRegister(module, entry); keyboardHandlerRegister(pressed) } 0 => { keyboardHandlerUnregister(pressed); scriptUnregister(module) } _ => {} } }
        1
    }
    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! { loop { unsafe { scriptWait(60_000); } } }
    #[no_mangle]
    pub static _fltused: i32 = 0;
}

#[cfg(test)] #[path = "../common/bound.rs"] mod bound;
#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::*;
    #[test] fn the_end_of_a_ride_reads_back() {
        for e in &ENDS { let n = note(e.spot); let k = n.iter().position(|&c| c == 0).unwrap(); let q = super::bound::read(&n[..k]).unwrap(); assert!((q[0] - e.spot.x).abs() < 0.02 && (q[1] - e.spot.y).abs() < 0.02 && (q[2] - e.spot.z).abs() < 0.02, "{q:?}"); }
        for bad in ["", "1 2", "1 2 3 4", "a 2 3", "1 - 3", "123456789 1 1"] { assert!(super::bound::read(bad.as_bytes()).is_none(), "{bad}"); }
    }
    fn who(s: Spot) -> Me { Me { spot: Some(s), walking: true, loaded: true, hall: false, cabin: false } }
    const HOME: Spot = Spot { x: -2352.7, y: -5522.4, z: 7.0 };
    /// Runs until the plan rests again; the player goes where the plan puts him. Returns moves, frees and the longest dark time.
    fn ride_(p: &mut Plan, mut m: Me, first: Key, mut now: u32, load_after: u32) -> (Vec<usize>, u32, u32, Me, u32) {
        let (mut moves, mut frees, mut dark, mut k, mut moved) = (Vec::new(), 0, 0, first, None::<u32>);
        for _ in 0..4000 {
            m.loaded = moved.map_or(true, |t| since(now, t) >= load_after);
            let (s, a) = p.step(m, k, now); k = Key::None;
            if let Act::Move(i) = a { moves.push(i); m.spot = Some(ENDS[i].spot); moved = Some(now); }
            if a == Act::Free { frees += 1; }
            if matches!(s, Show::Dark(_) | Show::Ride(_) | Show::Welcome(..)) { dark += 16; }
            now = now.wrapping_add(16);
            if !p.busy() && !moves.is_empty() { break; }
        }
        (moves, frees, dark, m, now)
    }
    #[test] fn nothing_far_away_and_nothing_without_a_key() {
        let mut p = Plan::new(); for t in 0..500 { assert_eq!(p.step(who(HOME), if t % 7 == 0 { Key::Go } else { Key::None }, t * 16), (Show::Nothing, Act::Nothing)); }
        for t in 0..500 { assert_eq!(p.step(who(DOORS[0].here), Key::None, 9000 + t * 16), (Show::Offer(0), Act::Nothing)); }
    }
    #[test] fn street_to_lobby_and_back() {
        let mut p = Plan::new(); let (v, f, dark, m, now) = ride_(&mut p, who(DOORS[0].here), Key::Go, 1000, 0); assert_eq!((v, f), (vec![0], 1)); assert!(dark < 2000, "{}", dark);
        assert!(m.spot.unwrap().z > 8.0);
        for i in [1, 2] { let mut q = Plan::new(); let (v, f, _, m, _) = ride_(&mut q, who(DOORS[i].here), Key::Go, now, 0); assert_eq!((v, f), (vec![1], 1)); assert!(m.spot.unwrap().z < 4.0); }
    }
    #[test] fn a_held_key_does_not_send_him_straight_back() {
        let mut p = Plan::new(); let (_, _, _, m, now) = ride_(&mut p, who(DOORS[0].here), Key::Go, 1000, 0);
        assert_eq!(p.step(m, Key::Go, now), (Show::Nothing, Act::Nothing)); assert_eq!(key(0x20, 0, 1, 0), Key::None);
    }
    #[test] fn f9_needs_two_presses_and_waits_for_the_area() {
        let mut p = Plan::new(); assert_eq!(p.step(who(HOME), Key::Jump, 100), (Show::AskJump, Act::Nothing)); assert_eq!(p.step(who(HOME), Key::None, 100 + ASK_MS), (Show::AskJump, Act::Nothing));
        assert_eq!(p.step(who(HOME), Key::None, 101 + ASK_MS), (Show::Nothing, Act::Nothing));
        p.step(who(HOME), Key::Jump, 20000); let (v, f, dark, ..) = ride_(&mut p, who(HOME), Key::Jump, 20500, 0); assert_eq!((v, f), (vec![LOBBY], 1)); assert!(dark >= LONG_MS && dark < LONG_MS + 1500, "{}", dark);
        p.step(who(HOME), Key::Jump, 90000); let (_, f, dark, ..) = ride_(&mut p, who(HOME), Key::Jump, 90500, 8000); assert_eq!(f, 1); assert!(dark > 8000 && dark < 9500, "{}", dark);
        p.step(who(HOME), Key::Jump, 200000); let (_, f, dark, ..) = ride_(&mut p, who(HOME), Key::Jump, 200500, 99999); assert_eq!(f, 1); assert!(dark < LIMIT_MS + 1500, "{}", dark);
    }
    #[test] fn the_name_shows_only_after_a_long_jump() {
        let mut p = Plan::new(); p.step(who(HOME), Key::Jump, 100); let (mut m, mut k, mut seen, mut last) = (who(HOME), Key::Jump, 0, 0);
        for t in 0..600u32 { let (s, a) = p.step(m, k, 200 + t * 16); k = Key::None; if let Act::Move(e) = a { m.spot = Some(ENDS[e].spot); } if let Show::Welcome(q, a) = s { assert!(q >= last && q <= 1000 && (a == 255 || q == 1000)); last = q; seen += 1; } }
        assert!(last == 1000 && seen > 300 && !p.busy(), "{} {}", last, seen);
        let mut p = Plan::new(); let mut m = who(DOORS[0].here); let mut k = Key::Go; for t in 0..300u32 { let (s, a) = p.step(m, k, 1000 + t * 16); k = Key::None; if let Act::Move(e) = a { m.spot = Some(ENDS[e].spot); } assert!(!matches!(s, Show::Welcome(..))); }
    }
    #[test] fn from_a_car_no_offer_but_f9_works() {
        let car = Me { walking: false, ..who(DOORS[0].here) }; let mut p = Plan::new(); assert_eq!(p.step(car, Key::Go, 10), (Show::Nothing, Act::Nothing));
        p.step(car, Key::Jump, 20); let (v, ..) = ride_(&mut p, car, Key::Jump, 40, 0); assert_eq!(v, vec![LOBBY]);
    }
    #[test] fn a_save_made_here_begins_in_the_dark_and_he_is_let_go_once() {
        for e in &ENDS { assert!(on_site(e.spot), "{:?}", (e.spot.x, e.spot.y)); }
        for d in &DOORS { assert!(on_site(d.here)); }
        assert!(!on_site(HOME)); assert!(!on_site(Spot { x: 0.0, y: 0.0, z: 0.0 })); assert!(!on_site(Spot { x: -1443.0, y: 292.0, z: 10.0 }));
        for load in [0u32, 3000, 8000, 99999] {
            let mut p = Plan::new(); p.wake(500); let mut m = who(ENDS[LOBBY].spot); let (mut free, mut dark, mut last) = (0, 0u32, 0);
            for t in 0..2000u32 { let now = 500 + t * 16; m.loaded = t * 16 >= load; let (s, a) = p.step(m, Key::None, now); assert!(!matches!(a, Act::Move(_) | Act::Cabin(_)));
                if a == Act::Free { free += 1; } if matches!(s, Show::Welcome(..)) { dark += 16; last = now; } }
            assert_eq!(free, 1); assert!(!p.busy()); assert!(dark >= LONG_MS && dark < LIMIT_MS + 1500, "{} {}", dark, last);
        }
        let mut p = Plan::new(); p.step(who(HOME), Key::Jump, 100); p.step(who(HOME), Key::Jump, 200); let before = p.phase; p.wake(300); assert_eq!(p.phase, before, "a jump under way goes on");
    }
    #[test] fn no_player_no_crash_and_the_dark_still_ends() {
        let mut p = Plan::new(); let none = Me { spot: None, walking: false, loaded: false, hall: false, cabin: false }; assert_eq!(p.step(none, Key::Jump, 5), (Show::Nothing, Act::Nothing));
        p.step(who(DOORS[0].here), Key::Go, 10); let mut free = 0; for t in 0..2000u32 { let (_, a) = p.step(none, Key::None, 10 + t * 16); if a == Act::Free { free += 1; } } assert_eq!(free, 1); assert!(!p.busy());
    }
    #[test] fn with_the_hall_only_f7_moves_him() {
        for d in &DOORS { let mut p = Plan::new(); let m = Me { hall: true, ..who(d.here) }; for t in 0..200 { assert_eq!(p.step(m, if t % 9 == 0 { Key::Go } else { Key::None }, 9000 + t * 16), (Show::Nothing, Act::Nothing)); }
            assert_eq!(p.step(m, Key::Jump, 20000).0, Show::AskJump); assert_ne!(p.step(m, Key::Jump, 20100).0, Show::AskJump); }
    }
    #[test] fn up_to_the_penthouse_and_down_again() {
        for hall in [true, false] { let mut p = Plan::new(); let me = Me { hall, ..who(LIFTS[0].here) };
            assert_eq!(p.step(me, Key::None, 900).0, Show::Lift(0));
            let (v, f, dark, m, now) = ride_(&mut p, me, Key::Go, 1000, 0); assert_eq!((v, f), (vec![3], 1)); assert!(dark > RIDE_MS && dark < RIDE_MS + 1200, "{}", dark); assert!((m.spot.unwrap().z - 27.86).abs() < 0.01);
            assert_eq!(p.step(m, Key::None, now + 2000).0, Show::Nothing, "no prompt where he steps out");
            let mut q = Plan::new(); let (v, f, _, m, _) = ride_(&mut q, Me { hall, ..who(LIFTS[1].here) }, Key::Go, now + 5000, 0); assert_eq!((v, f), (vec![4], 1)); assert!((m.spot.unwrap().z - 8.10).abs() < 0.01); assert_eq!(lift(m.spot.unwrap()), None);
        }
        // the floors count up on the way up and down on the way down
        for (i, first) in [(0usize, 0usize), (1, 6)] { let mut p = Plan::new(); let mut m = who(LIFTS[i].here); let mut seen = Vec::new(); let mut k = Key::Go; for t in 0..400u32 { let (s, a) = p.step(m, k, t * 16); k = Key::None; if let Act::Move(e) = a { m.spot = Some(ENDS[e].spot); } if let Show::Ride(n) = s { if seen.last() != Some(&n) { seen.push(n); } } } assert_eq!(seen.len(), 7); assert_eq!(seen[0], first); }
        // the second lift: up to the suites and down again, on its own side of the lobby
{ let mut p = Plan::new(); let (v, f, dark, m, now) = ride_(&mut p, who(LIFTS[2].here), Key::Go, 1000, 0); assert_eq!((v, f), (vec![5], 1)); assert!(dark > RIDE_MS && (m.spot.unwrap().z - 24.68).abs() < 0.01 && lift(m.spot.unwrap()).is_none());
          let mut q = Plan::new(); let (v, f, _, m, _) = ride_(&mut q, who(LIFTS[3].here), Key::Go, now + 5000, 0); assert_eq!((v, f), (vec![6], 1)); assert!((m.spot.unwrap().z - 8.10).abs() < 0.01 && lift(m.spot.unwrap()).is_none()); }
        for (i, first, last) in [(2usize, 0usize, 5usize), (3, 5, 0)] { let mut p = Plan::new(); let mut m = who(LIFTS[i].here); let mut seen = Vec::new(); let mut k = Key::Go; for t in 0..400u32 { let (s, a) = p.step(m, k, t * 16); k = Key::None; if let Act::Move(e) = a { m.spot = Some(ENDS[e].spot); } if let Show::Ride(n) = s { if seen.last() != Some(&n) { seen.push(n); } } } assert_eq!((seen[0], *seen.last().unwrap(), seen.len()), (first, last, 6), "{seen:?}"); }
        assert_eq!(lift(at(-65.95, 95.20, 27.82)), Some(1)); assert_eq!(lift(at(-65.95, 95.20, 24.63)), Some(3));        // one above the other: each asks only on its own floor
        assert!(LIFTS[0].here.d2(LIFTS[2].here).sqrt() > LIFTS[0].near + LIFTS[2].near);
    }
    #[test] fn up_to_the_roofs_and_down_again() {
        for (i, k, to, z, back, down) in [(0usize, Key::Also, 7usize, 32.33f32, 4usize, 8usize), (2, Key::Also, 9, 21.50, 5, 10), (1, Key::Also, 12, 32.33, 4, 8)] {
            let mut p = Plan::new(); assert_eq!(p.step(who(LIFTS[i].here), Key::None, 900).0, Show::Lift(i)); let (v, f, dark, m, now) = ride_(&mut p, who(LIFTS[i].here), k, 1000, 0); assert_eq!((v, f), (vec![to], 1)); assert!(dark > RIDE_MS && dark < RIDE_MS + 1200); let s = m.spot.unwrap(); assert!((s.z - z).abs() < 0.01 && lift(s).is_none(), "{i}");
            let l = LIFTS[back].here; assert!(l.d2(s).sqrt() > LIFTS[back].near && l.d2(s).sqrt() < 2.0 && lift(l) == Some(back)); let mut q = Plan::new(); let (v, f, _, m, _) = ride_(&mut q, who(l), Key::Go, now + 5000, 0); assert_eq!((v, f), (vec![down], 1)); assert!((m.spot.unwrap().z - 8.10).abs() < 0.01);
        }
        let mut p = Plan::new(); let (v, ..) = ride_(&mut p, who(LIFTS[4].here), Key::Also, 1000, 0); assert_eq!(v, vec![11]); let mut p = Plan::new(); assert_eq!(p.step(who(LIFTS[3].here), Key::Also, 50).0, Show::Lift(3), "the suites' lift has no second line");
        for to in 3..ENDS.len() { let w = ride(to); assert!(w.len() > 1 && w.iter().all(|&n| n < FLOORS.len()) && w.windows(2).all(|q| q[0] != q[1])); }
    }
    #[test] fn the_clock_may_wrap() { let mut p = Plan::new(); let (v, f, ..) = ride_(&mut p, who(DOORS[1].here), Key::Go, u32::MAX - 300, 0); assert_eq!((v, f), (vec![1], 1)); }
    #[test] fn places_are_sane() {
        for d in &DOORS { assert!(d.to < ENDS.len()); assert!((d.here.z - 3.36).abs() < 0.01 || (d.here.z - 8.06).abs() < 0.01); for e in &ENDS { if (e.spot.z - d.here.z).abs() < HEIGHT { let q = e.spot.d2(d.here); assert!(q < 400.0 && q > d.near * d.near, "{}", q); } } }
        assert_eq!(door(DOORS[1].here), Some(1)); assert_eq!(door(Spot { z: 8.06, ..DOORS[0].here }), None);                          // on the canopy roof: no offer
        assert_eq!(door(ENDS[LOBBY].spot), None);
        let w = at(7.4, 10.6, 8.06); assert!((w.x + 112.68).abs() < 0.1 && (w.y - 3106.75).abs() < 0.2, "{:?}", w);                     // measured in the game
    }
    #[test] fn keys() { for other in [0x20, 0x0D, 0x45, 0xC3] { assert_eq!(key(other, 0, 0, 0), Key::None); } assert_eq!(key(0x76, 0, 0, 0), Key::Jump); assert_eq!(key(0x76, 1, 0, 0), Key::None); assert_eq!(key(0x76, 0, 0, 1), Key::None); assert_eq!(key(0x78, 0, 0, 0), Key::None); assert_eq!(key(0x41, 0, 0, 0), Key::None); }
    /// With the cabin ready he goes dark, stands in the cabin with its doors open, chooses one of the four other floors, rides there and comes out.
    #[test] fn a_ride_in_the_cabin() {
        for (n, l) in LIFTS.iter().enumerate() { for (c, k) in [Key::Go, Key::Third, Key::Also, Key::Fourth].into_iter().enumerate() {
            let mut p = Plan::new(); let m = Me { cabin: true, ..who(l.here) }; let mut acts = std::vec::Vec::new(); let (mut clear, mut asked, mut dark_again) = (0, 0, 0); let mut t = 5000; assert_eq!(p.step(m, Key::None, t).0, Show::Call(n)); let mut key = Key::Go;
            for _ in 0..1200 { t += 16; let (s, a) = p.step(m, key, t); key = Key::None; if a != Act::Nothing { acts.push(a); } if s == Show::Choose(n) { asked += 1; if asked == 100 { key = k; } }
                if acts.len() == 2 { if s == Show::Nothing { clear += 16; } if matches!(s, Show::Dark(_)) && clear < 3000 { dark_again += 1; } } if acts.len() == 4 && s == Show::Nothing { break; } }
            let b = others(n)[c]; assert!(b != STOP[n]); assert_eq!(acts, [Act::Enter(STOP[n]), Act::Floor(STOP[n], b), Act::Move(ARRIVE[b]), Act::Free]); assert!((4900..5400).contains(&clear), "{clear}"); assert_eq!(dark_again, 0);
        } }
    }
    #[test] fn who_chooses_nothing_comes_out_where_he_went_in() {
        for (n, l) in LIFTS.iter().enumerate() { let mut p = Plan::new(); let m = Me { cabin: true, ..who(l.here) }; let mut t = 5000; let mut acts = std::vec::Vec::new(); p.step(m, Key::Go, t); for _ in 0..4000 { t += 16; let (_, a) = p.step(m, Key::None, t); if a != Act::Nothing { acts.push(a); } } assert_eq!(acts, [Act::Enter(STOP[n]), Act::Move(BACK_AT[n]), Act::Free]); assert!(ENDS[BACK_AT[n]].spot.d2(l.here) < 9.0 && (ENDS[BACK_AT[n]].spot.z - l.here.z).abs() < 1.0); }
        for i in 0..6 { let o = others(i); assert!(o.windows(2).all(|w| w[0] < w[1]) && !o.contains(&STOP[i])); }
    }
}

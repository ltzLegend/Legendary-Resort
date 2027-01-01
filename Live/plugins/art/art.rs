//! LegendaryArt41: makes the game load the resort's own pictures.
//!
//! The resort's one-off pieces are map placements whose models come from loose files. For those the game never asks for
//! their textures (seen in test runs on 21 Dec 2026), so they draw grey. The same model as a script object asks for all
//! of them, and textures are shared: while such an object is in view, every placement that uses the same sheet shows it
//! too. So this plugin puts one still, untouchable copy of each piece exactly over its map placement while the player is
//! near, and takes them away again when the player leaves. While a copy stands, the map's own piece under it is hidden, or
//! the game would draw everything twice (57 instead of 47 frames a second in the casino). It changes no file: without the
//! plugin the resort is as the map has it.
//!
//! It also keeps the parasol's model in memory from the start. The game leaves out the resort's 48 parasols when the map
//! section comes in before that model is there, which was the case on every first visit (seen on 21 Dec 2026).
#![no_std]
#![allow(non_snake_case)]
#[cfg(test)]
extern crate std;
#[cfg(not(test))] #[path = "../common/bound.rs"] mod bound;

/// `come` and `go`: how near (metres on the map, to SITE) the player has to be for the copy, and how far for it to go.
pub struct Item { pub name: &'static [u8], pub key: u64, pub x: f32, pub y: f32, pub z: f32, pub heading: f32, pub lod: u32, pub come: f32, pub go: f32, /** the map has this piece too, under the copy */ pub map: bool }
include!("items.rs");
pub const N: usize = ITEMS.len();

/// The middle of the resort. Beyond AWAY everything goes at once.
pub const SITE: (f32, f32) = (-105.0, 3080.0);
pub const AWAY: f32 = 1560.0;
/// The player has to have been near this long before the first copy: the game is busy reading the area in.
pub const SETTLE_MS: u32 = 4000;
/// A piece the game refuses is tried again after this long, then twice as long, up to six times.
pub const RETRY_MS: u32 = 5000;
/// A piece the game doesn't know yet (its map section isn't in) is looked for again after this long.
pub const LOOK_MS: u32 = 1500;
/// The map's piece is hidden this long after its copy came: the copy is on screen by then.
pub const HIDE_MS: u32 = 1500;
/// How near (metres) to a piece's place the map's own piece has to stand to be hidden. Two equal tables stand 5 m apart.
pub const HIDE_RADIUS: f32 = 3.0;
include!("held.rs");
/// Models of the game's own that have to be in memory before the resort's map section comes in: the parasols, the loungers, the machines of the gym. The game asks for the model
/// of a thing of its map once, when he comes near; while a whole resort comes up some of these asks are lost, and the thing stays away until he has been far off.
pub const KEEP: [u64; HELD.len()] = HELD;
/// The plain camp beds of the pool deck (prop_am_lounger_01a): the resort's own loungers stand in their places.
pub const CAMP_BED: u64 = 0xC2BE06C6D584A9DA;
/// The map's piece that lies under this one.
/// Things of the game come in several colours: "138r_012#6" is to have its sixth.
pub fn colour(name: &[u8]) -> Option<u32> { let at = name.iter().position(|&b| b == b'#')?; let d = &name[at + 1..]; if d.is_empty() || d.len() > 3 || !d.iter().all(u8::is_ascii_digit) { return None } Some(d.iter().fold(0, |n, &b| n * 10 + (b - b'0') as u32)) }
pub fn under(t: &Item) -> u64 { if t.name.starts_with(b"58_lounger") { CAMP_BED } else { t.key } }
/// The bits of KEEP that still have to be asked for.
pub const fn all_kept() -> u64 { (1 << KEEP.len()) - 1 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do { Nothing, Place(usize), Remove(usize), ClearAll, Hide(usize), Show(usize) }

/// A piece that comes this near or nearer is measured from its own place; the others from the site's middle.
pub const OWN: f32 = 150.0;
/// Who owns the penthouse, as the casino plugin says (`legendary.home`). One of the two easels stands, never both.
pub static OWNED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub fn stands(name: &[u8], owned: bool) -> bool { if name.ends_with(b"easel_sale") { !owned } else if name.ends_with(b"easel_owner") { owned } else { true } }
/// How high he stands (no number: not known). A small thing on another floor is not for him: from the penthouse nobody sees the bottles of the club.
pub static HIGH: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0x7FC0_0000);
fn storey(z: f32) -> f32 { let h = f32::from_bits(HIGH.load(core::sync::atomic::Ordering::Relaxed)); if h.is_nan() { return 0.0; } let d = if h > z { h - z } else { z - h }; if d > 5.0 { d } else { 0.0 } }
include!("../common/shut.rs");
include!("veil.rs");
include!("reach.rs");
/// The closed places this point lies in, one bit each.
pub fn rooms_at(p: [f32; 3]) -> u32 { let mut v = 0; for (i, b) in ROOMS.iter().enumerate() { if (0..3).all(|k| p[k] >= b[2 * k] && p[k] <= b[2 * k + 1]) { v |= 1 << i; } } v }
/// Six numbers with commas between them.
pub fn numbers(s: &[u8]) -> Option<[f32; 6]> {
    let mut o = [0.0f32; 6]; let mut it = s.split(|&c| c == b',' || c == b']');
    for v in o.iter_mut() { let w = it.next()?; let (neg, w) = if w.first() == Some(&b'-') { (true, &w[1..]) } else { (false, w) }; if w.is_empty() { return None; } let (mut x, mut unit) = (0.0f32, 0.0f32); for &c in w { match c { b'0'..=b'9' => { let q = (c - b'0') as f32; if unit > 0.0 { x += q * unit; unit *= 0.1; } else { x = x * 10.0 + q; } } b'.' => unit = 0.1, _ => return None } } *v = if neg { -x } else { x }; }
    Some(o)
}
/// Nobody can see thing `i` from any place in these rooms.
pub fn unseen(i: usize, rooms: u32) -> bool { UNSEEN[i] & rooms != 0 }
/// A real lamp (lamps138.py): it throws shadows, and that costs the card time behind a closed wall as well.
fn lamp(t: &Item) -> bool { t.name.starts_with(b"138l_") }
/// A plain twin that stands for a fine piece from some way off (far103, arrive131, far138.py).
fn afar(t: &Item) -> bool { t.name.starts_with(b"103_") || t.name.starts_with(b"131f_") || t.name.starts_with(b"138f_") }
pub fn away2(i: usize, x: f32, y: f32) -> f32 {
    let t = &ITEMS[i]; if !stands(t.name, OWNED.load(core::sync::atomic::Ordering::Relaxed)) { return f32::MAX; }
    let far = afar(t);
    if lamp(t) || !far && !t.map && t.come < 500.0 { let z = f32::from_bits(HIGH.load(core::sync::atomic::Ordering::Relaxed)); let (him, p) = (ground(x, y, z), ground(t.x, t.y, t.z)); if lamp(t) && apart(him, p) || behind(him, p) { return f32::MAX; } } let (a, b) = if t.come < OWN || far { (t.x, t.y) } else { (SITE.0, SITE.1) }; let mut d = (x - a) * (x - a) + (y - b) * (y - b); if t.come <= 60.0 && !far && !(lamp(t) && t.come > 35.0) { let u = 2.5 * storey(t.z); d += u * u; }
    // a plain piece for the view from afar stands only where the fine one is no longer drawn
    if far { let h = f32::from_bits(HIGH.load(core::sync::atomic::Ordering::Relaxed)); let up = if h.is_nan() { 0.0 } else { h - t.z }; if FAR_FROM.iter().any(|q| q.0 == t.key && d + up * up < q.1 * q.1) { return f32::MAX; } } d
}


// These are replacement hotel facades. No underlying map pieces to hide.
// Only prefer them close to the property. Never extend their eligibility.
#[inline]
fn front(t: &Item) -> bool {
    matches!(t.key, 0xA6163D1702BE09E4 | 0xADF936E648F3C05A | 0x00C79BECBF9144F3
                   | 0xC559BEBFD9FD84DA | 0x2FB91F2F24223CCD)
}
// The finished apartments and the terrace were cut out of the original
// facade. They have independent placement IDs even at the same coordinates.
#[inline]
fn shell(t: &Item) -> Option<u8> {
    match t.key {
        0x29AE157E0EEF89B1 => Some(0),  // 85_room_1
        0xC324CF134D828A8E => Some(1),  // 85_room_2
        0xB89B06D70FF0A92B => Some(2),  // 85_room_3
        0x0C1CF4A776BF9F57 => Some(3),  // 85_wall_1
        0xD09F7D5244C2B80E => Some(4),  // 85_wall_2
        0x17A88BF1578FA4B2 => Some(5),  // 85_wall_3
        0x838A0751FD64521F => Some(6),  // 85_balcony
        0x4A5BD5D9E3499EC4 => Some(7),  // 55e_court_01
        0x2C35F4E9157B935E => Some(8),  // 55e_gallery_01
        0xB4A1A5B4D8AD531E => Some(9),  // 56_loggia
        0x6A8225F924528DAF => Some(10),  // 62_floors
        0x2616246B6EEB132A => Some(11),  // 107_deck
        0x8822D5FF41BF5F19 => Some(12),  // 107_glass
        0x06BDD177794043C3 => Some(13),  // 107_ribbon
        _ => None,
    }
}
#[inline]
fn priority(i: usize, x: f32, y:f32) -> f32 {
    let t=&ITEMS[i];
    if t.map && t.come>300.0 { return -1.0e9 + i as f32 * 1.0e3; }
    let from=(x-SITE.0)*(x-SITE.0)+(y-SITE.1)*(y-SITE.1);
    if t.come==1300.0 && front(t) && from<180.0*180.0 {
        return -1.0e5 + i as f32;
    }
    if from<180.0*180.0 {
        if let Some(order)=shell(t){return -50000.0+order as f32;}
    }
    // Out on the road the order stays as it was: by the zero points.
    if from>=GROUNDS*GROUNDS { let u=1.5*storey(t.z); return (t.x-x)*(t.x-x)+(t.y-y)*(t.y-y)+u*u; }
    // On the grounds: the way to the nearest part of the thing (reach138.py), not to its zero point. The bathroom whose model has its zero point at
    // the corner of the wing stood behind four hundred napkins and bottles and came ten seconds after him (29 Dec 2026). What he stands in comes
    // first, large before small.
    let q=&REACH[i];
    let d=root((q[0]-x)*(q[0]-x)+(q[1]-y)*(q[1]-y))-q[2]; let d=if d>0.0 {d} else {0.0};
    let h=f32::from_bits(HIGH.load(core::sync::atomic::Ordering::Relaxed));
    let dz=if h.is_nan() {0.0} else if h<q[3] {q[3]-h} else if h>q[4] {h-q[4]} else {0.0};
    let u=1.5*if dz>5.0 {dz} else {0.0};
    d*d+u*u
}
/// A square root without the standard library (the plugin is built without it): a first guess from the bits, three steps of Newton.
fn root(v: f32) -> f32 { if !(v > 0.0) { return 0.0; } let mut x = f32::from_bits((v.to_bits() >> 1) + 0x1FBD_1DF5); x = 0.5 * (x + v / x); x = 0.5 * (x + v / x); 0.5 * (x + v / x) }
/// As far as the grounds reach from SITE (the lanes and the arcade lie 195 m out): within it things come by their real size and place.
pub const GROUNDS: f32 = 262.0;

/// So many models are fetched side by side after a jump, when several scripts place what is ready.
pub const AHEAD: usize = 24;

/// What to do next. All decisions are here, so they can be tested without the game.
pub struct Plan { near_since: Option<u32>, pub up: [bool; N], /** another script is just making it */ pub hand: [bool; N], pub hidden: [bool; N], since: [u32; N], tries: [u8; N], next_try: [u32; N] }
impl Plan {
    pub const fn new() -> Self { Plan { near_since: None, up: [false; N], hand: [false; N], hidden: [false; N], since: [0; N], tries: [0; N], next_try: [0; N] } }
    pub fn count(&self) -> usize { self.up.iter().filter(|&&u| u).count() }
    /// `pos`: where the player is, None when the game gives none (loading, dead).
    pub fn step(&mut self, pos: Option<(f32, f32)>, now: u32) -> Do {
        // the map's piece never stays hidden without its copy
        for i in 0..N { if self.hidden[i] && !self.up[i] { return Do::Show(i); } }
        let Some((x, y)) = pos else { return Do::Nothing };
        let (dx, dy) = (x - SITE.0, y - SITE.1);
        let d2 = dx * dx + dy * dy;
        if d2 > AWAY * AWAY {
            self.near_since = None;
            self.tries = [0; N];
            return if self.count() > 0 { Do::ClearAll } else { Do::Nothing };
        }
        for i in 0..N { if self.up[i] && away2(i, x, y) > ITEMS[i].go * ITEMS[i].go { return Do::Remove(i); } }
        for i in 0..N { if self.up[i] && ITEMS[i].map && !self.hidden[i] && now.wrapping_sub(self.since[i]) >= HIDE_MS { return Do::Hide(i); } }
        if self.near_since.is_none() && !(0..N).any(|i| away2(i, x, y) < ITEMS[i].come * ITEMS[i].come) { return Do::Nothing; }
        let since = *self.near_since.get_or_insert(now);
        if now.wrapping_sub(since) < SETTLE_MS { return Do::Nothing; }
        // the map's own pieces first, in the order of the list; then the five hotel facades locally, then nearby furnishings
        let mut best = (f32::MAX, None);
        for i in 0..N {
            let due = self.tries[i] == 0 || now.wrapping_sub(self.next_try[i]) < 0x8000_0000;
            if self.up[i] || self.hand[i] || !due || away2(i, x, y) >= ITEMS[i].come * ITEMS[i].come { continue; }
            let t = &ITEMS[i]; let far = priority(i,x,y);
            if far < best.0 { best = (far, Some(i)); }
        }
        best.1.map_or(Do::Nothing, Do::Place)
    }
    /// The pieces that stand beyond their `go` from here, as many as `out` holds. After a jump (a lift, the start in the lobby) there are a thousand
    /// and more; one at a time, two a picture, the place he came to waited ten seconds for them before its first piece went up (29 Dec 2026).
    pub fn gone(&self, pos: Option<(f32, f32)>, out: &mut [usize]) -> usize {
        let Some((x, y)) = pos else { return 0 }; let mut n = 0;
        for i in 0..N { if n == out.len() { break; } if self.up[i] && away2(i, x, y) > ITEMS[i].go * ITEMS[i].go { out[n] = i; n += 1; } }
        n
    }
    /// The piece of this model that would come next from here, if one is due.
    pub fn due_of(&self, pos: Option<(f32, f32)>, now: u32, key: u64) -> Option<usize> {
        let (x, y) = pos?; let mut best = (f32::MAX, None);
        for (i, t) in ITEMS.iter().enumerate() {
            if t.key != key || self.up[i] || self.hand[i] || (self.tries[i] != 0 && now.wrapping_sub(self.next_try[i]) >= 0x8000_0000) || away2(i, x, y) >= t.come * t.come { continue; }
            let rank = priority(i, x, y); if rank < best.0 { best = (rank, Some(i)); }
        }
        best.1
    }
    /// The next few that will be asked for from here: their models are fetched side by side.
    pub fn soon(&self, pos: Option<(f32, f32)>, now: u32, out: &mut [u64]) -> usize {
        let Some((x,y))=pos else { return 0 };
        // Production requests ten distinct assets, AHEAD of them after a jump. Keep a sorted short list on
        // the stack and visit the placement array once. Keys identify assets,
        // whereas priority alone cannot distinguish parts of the same fixture.
        if out.is_empty() { return 0; }
        let mut scores=[f32::MAX;AHEAD];
        let mut n=0;
        let limit=out.len().min(scores.len());
        for (i,t) in ITEMS.iter().enumerate() {
            if self.up[i] || self.hand[i] || (self.tries[i]!=0 && now.wrapping_sub(self.next_try[i])>=0x8000_0000) {continue;}
            if away2(i,x,y)>=t.come*t.come {continue;}
            let rank=priority(i,x,y);
            if rank>=scores[limit-1] {continue;}
            if let Some(old)=out[..n].iter().position(|&k| k==t.key) {
                if rank>=scores[old] {continue;}
                scores.copy_within(old+1..n,old);
                out.copy_within(old+1..n,old);
                n-=1;
            }
            // Insert after ties so prefetch agrees with step's file order.
            let mut slot=n.min(limit-1);
            while slot>0 && scores[slot-1]>rank {
                scores[slot]=scores[slot-1]; out[slot]=out[slot-1]; slot-=1;
            }
            scores[slot]=rank;out[slot]=t.key;
            n=(n+1).min(limit);
        }
        // The interface also accepts larger inspection buffers.
        while n<out.len() {
            let mut best=(f32::MAX,0u64);
            for (i,t) in ITEMS.iter().enumerate() {
                if self.up[i] || self.hand[i] || (self.tries[i]!=0 && now.wrapping_sub(self.next_try[i])>=0x8000_0000) {continue;}
                if away2(i,x,y)>=t.come*t.come {continue;}
                let rank=priority(i,x,y);
                if rank<best.0 && !out[..n].contains(&t.key) {best=(rank,t.key);}
            }
            if best.0==f32::MAX {break;}
            out[n]=best.1;n+=1;
        }
        n
    }
    pub fn placed(&mut self, i: usize, ok: bool, now: u32) {
        self.up[i] = ok;
        self.since[i] = now;
        self.tries[i] = if ok { 0 } else { (self.tries[i] + 1).min(6) };
        self.next_try[i] = now.wrapping_add(RETRY_MS * self.tries[i] as u32);
    }
    pub fn unknown(&mut self, i: usize, now: u32) { if self.tries[i] == 0 { self.tries[i] = 1; } self.next_try[i] = now.wrapping_add(LOOK_MS); }
    /// The game took a copy away by itself.
    pub fn lost(&mut self, i: usize, now: u32) { self.placed(i, false, now); }
    pub fn removed(&mut self, i: usize) { self.up[i] = false; self.tries[i] = 0; }
    pub fn cleared(&mut self) { self.up = [false; N]; }
}

/// One line for ViceHook.log.
pub struct Line { b: [u8; 200], n: usize }
impl Line {
    pub const fn new() -> Self { Line { b: [0; 200], n: 0 } }
    pub fn text(mut self, s: &[u8]) -> Self { for &c in s { if self.n < 199 { self.b[self.n] = c; self.n += 1; } } self }
    pub fn num(self, mut v: u32) -> Self {
        let mut d = [0u8; 10]; let mut k = 10;
        loop { k -= 1; d[k] = b'0' + (v % 10) as u8; v /= 10; if v == 0 { break; } }
        self.text(&d[k..])
    }
    pub fn ptr(&self) -> *const core::ffi::c_char { self.b.as_ptr().cast() }
    pub fn bytes(&self) -> &[u8] { &self.b[..self.n] }
}

#[cfg(not(test))]
mod game {
    use super::*;
    use core::ffi::{c_char, c_void};
    use core::sync::atomic::{AtomicBool, Ordering};

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Point { x: f32, y: f32, z: f32, w: f32 }
    type Entity = [u64; 2];
    const NONE: Entity = [0, 0];

    #[link(name = "ViceHook", kind = "raw-dylib")]
    extern "C" {
        fn scriptRegister(module: *mut c_void, entry: extern "C" fn());
        fn eventSubscribe(module: *mut c_void, name: *const c_char, hear: extern "C" fn(*const c_char, *const c_char, *mut c_void), with: *mut c_void) -> i32;
        fn eventUnsubscribe(id: i32) -> i32;
        fn scriptUnregister(module: *mut c_void);
        fn scriptWait(ms: u32);
        fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
        fn getGameVersion() -> u32;
        fn getHookVersion() -> u32;
        fn getHookFeature(name: *const c_char) -> i32;
        fn logLine(line: *const c_char);
        fn nativeExists(id: u64) -> i32;
        fn nativeInit(id: u64);
        fn nativePush64(value: u64);
        fn nativeCall() -> *const u64;
        fn spawnObject(model: u64, pos: Point, out: *mut Entity) -> i32;
        fn worldGetAll(kind: i32, out: *mut Entity, cap: i32) -> i32;
    }

    // Ids from ViceHook's sdk/inc/natives.h.
    const PLAYER_PED_ID: u64 = 0x6471F11FF69D8A77;
    const GET_ENTITY_COORDS: u64 = 0x6C660BB25792A0F9;
    const GET_GAME_TIMER: u64 = 0x582C0998B0981713;
    const DOES_ENTITY_EXIST: u64 = 0xD1F0E9882BD42914;
    const DELETE_ENTITY: u64 = 0x42E65B68B32C7387;
    const SET_ENTITY_COORDS_NO_OFFSET: u64 = 0x53E25C7ADC65CCAE;
    const SET_ENTITY_HEADING: u64 = 0xBA3B9AE430D463F9;
    const FREEZE_ENTITY_POSITION: u64 = 0x294E68AB82610485;
    const SET_ENTITY_COLLISION: u64 = 0xF6BAC47309907DF6;
    const SET_ENTITY_LOD_DIST: u64 = 0x58378840A04BF80F;
    const SET_ENTITY_AS_MISSION_ENTITY: u64 = 0xF7D1A79123E63D77;
    const SET_OBJECT_TINT_INDEX: u64 = 0xACDB2FCC68E25FFA;
    const IS_MODEL_IN_CDIMAGE: u64 = 0x8E930071290C4928;
    const IS_MODEL_VALID: u64 = 0xF848F103C6D37271;
    const REQUEST_MODEL: u64 = 0x9DB903CF05D701C5;
    const HAS_MODEL_LOADED: u64 = 0x622A2E49ED7C4747;
    const SET_ENTITY_VISIBLE: u64 = 0x37B27ED0E86B4B03;
    const EYE: u64 = 0x13D4BE90ACAD1FDA; // GET_FINAL_RENDERED_CAM_COORD
    const MODEL_HIDE: u64 = 0x65554E822EC9F6F5; // CREATE_MODEL_HIDE_EXCLUDING_SCRIPT_OBJECTS
    const MODEL_SHOW: u64 = 0x8909DEC5C0C7567A; // REMOVE_MODEL_HIDE
    /// SET_MODEL_AS_NO_LONGER_NEEDED. A model that was asked for stays in memory, and in the game's list of what scripts hold, until the script
    /// gives it back. Nobody did: after a walk through the whole resort the list (2478 places) was full, nothing new was loaded and rooms stayed
    /// empty (29 Dec 2026). The first cure that night: a model is held for as long as one of its copies stands, and given back when the last one is taken down.
    /// (Giving it back as soon as the copy was up was tried the same night: the game then loads the model only when the camera is near, like
    /// its own map, and after a jump the steakhouse stood for seconds without booths and tables.)
    const LET_GO: u64 = 0xD742B065B5269106;
    /// Off since the morning of 29 Dec 2026. With it on, the tables looked dull on every later visit of the casino: the chips in the racks
    /// grey, the cards grey, the baccarat felt dark (t962, t982, t1004, film p67; bright before in t885, t934, t668 and after in t1013 to
    /// t1020). Which part it was is not proven. Most likely the lamps over the tables: this plugin takes them down at 40 m and hangs them
    /// again at 38, so their models went back on every walk. Holding every model for good is what the house did for weeks, and the list
    /// has room for it now: 6000 places, a whole walk fills about 2800, and a model counts once however often it is asked for (four visits
    /// of the casino in one run added nothing). To try giving back again: the lamps' models in KEEP first, a table before and after a walk.
    const GIVE_BACK: bool = false;
    /// Does another copy of this model stand?
    fn stands_still(plan: &Plan, key: u64, but: usize) -> bool { (0..N).any(|j| j != but && plan.up[j] && ITEMS[j].key == key) }
    const NATIVES: [u64; 21] = [LET_GO, SET_ENTITY_VISIBLE, EYE, MODEL_HIDE, MODEL_SHOW, REQUEST_MODEL, HAS_MODEL_LOADED, IS_MODEL_IN_CDIMAGE, IS_MODEL_VALID, PLAYER_PED_ID, GET_ENTITY_COORDS, GET_GAME_TIMER, DOES_ENTITY_EXIST, DELETE_ENTITY, SET_ENTITY_COORDS_NO_OFFSET,
        SET_ENTITY_HEADING, FREEZE_ENTITY_POSITION, SET_ENTITY_COLLISION, SET_ENTITY_LOD_DIST, SET_ENTITY_AS_MISSION_ENTITY, SET_OBJECT_TINT_INDEX];
    const GAME_BUILD: u32 = 1794606036; // Xbox Series 1.0.2.1
    const HOOK_MIN: u32 = 0x001000; // ViceHook 0.16.0
    const WORLD_OBJECTS: i32 = 2;

    static mut MODULE: *mut c_void = core::ptr::null_mut();
    static STOP: AtomicBool = AtomicBool::new(false);
    static mut SWEEP: [Entity; 8192] = [NONE; 8192];

    fn log(l: Line) { unsafe { logLine(l.ptr()) } }
    unsafe fn send(id: u64, args: &[u64]) -> *const u64 { nativeInit(id); for &a in args { nativePush64(a); } nativeCall() }
    fn cells<const K: usize>(id: u64, args: &[u64]) -> Option<[u64; K]> {
        unsafe { let p = send(id, args); if p.is_null() { None } else { Some(p.cast::<[u64; K]>().read_unaligned()) } }
    }
    fn timer() -> u32 { cells::<1>(GET_GAME_TIMER, &[]).map_or(0, |[t]| t as u32) }
    fn coords(e: Entity) -> Option<Point> {
        if e == NONE { return None; }
        let v = cells::<2>(GET_ENTITY_COORDS, &[e[0], e[1], 0])?;
        let p: Point = unsafe { core::mem::transmute(v) };
        if p.x.is_finite() && p.y.is_finite() && p.z.is_finite() { Some(p) } else { None }
    }
    /// Where he is, or, while he rides in the lift, where he will be: the rooms up there are ready when the doors open.
    fn player() -> Option<(f32, f32)> { coords(cells::<2>(PLAYER_PED_ID, &[])?).map(|p| { let [x, y, z] = crate::bound::bound().unwrap_or([p.x, p.y, p.z]); HIGH.store(z.to_bits(), Ordering::Relaxed); (x, y) }) }
    fn exists(e: Entity) -> bool { cells::<1>(DOES_ENTITY_EXIST, &[e[0], e[1]]).map_or(false, |[r]| r & 0xFF != 0) }
    /// The game has this model's definition now. Asking for an object before that would hold the script up for seconds.
    fn known(key: u64) -> bool { [IS_MODEL_IN_CDIMAGE, IS_MODEL_VALID].iter().all(|&n| cells::<1>(n, &[key]).map_or(false, |[r]| r & 0xFF != 0)) }
    /// Asks for the models of KEEP until all are in memory. They are never let go. Returns the bits that are in.
    fn keep(have: u64) -> u64 {
        let mut have = have;
        for (i, &key) in KEEP.iter().enumerate() {
            if have & (1 << i) != 0 || !known(key) { continue; }
            if cells::<1>(HAS_MODEL_LOADED, &[key]).map_or(false, |[r]| r & 0xFF != 0) { have |= 1 << i; } else { unsafe { send(REQUEST_MODEL, &[key, 0]); } }
        }
        have
    }
    fn delete(e: Entity) { let mut e = e; unsafe { send(DELETE_ENTITY, &[core::ptr::addr_of_mut!(e) as u64]); } }

    /// A copy of piece `i`, exactly where the map has it: no collision, frozen, seen from as far as the map piece.
    fn place(i: usize) -> Entity {
        let t = &ITEMS[i];
        let at = Point { x: t.x, y: t.y, z: t.z, w: 0.0 };
        let mut e = NONE;
        unsafe {
            if spawnObject(t.key, at, &mut e) == 0 || e == NONE { return NONE; }
            let v: [u64; 2] = core::mem::transmute(at);
            send(SET_ENTITY_COLLISION, &[e[0], e[1], 0, 0, 0]);
            send(FREEZE_ENTITY_POSITION, &[e[0], e[1], 1]);
            send(SET_ENTITY_COORDS_NO_OFFSET, &[e[0], e[1], v[0], v[1], 0, 0, 0, (-1.0f32).to_bits() as u64]);
            send(SET_ENTITY_HEADING, &[e[0], e[1], t.heading.to_bits() as u64]);
            if let Some(c) = colour(t.name) { send(SET_OBJECT_TINT_INDEX, &[e[0], e[1], c as u64]); }
            send(SET_ENTITY_LOD_DIST, &[e[0], e[1], t.lod as u64]);
            send(SET_ENTITY_AS_MISSION_ENTITY, &[e[0], e[1], 1, 1]);
        }
        e
    }
    // ---- more hands after a jump (29 December 2026). The game makes an object in its own time: whoever asks for one stands still for two pictures. With one script the lobby's five
    // hundred pieces took more than ten seconds, and the curtains of the penthouse came four seconds after him. After a jump (a lift, F7, the start of the game) other scripts take
    // pieces off the first one's hands; while he walks about, the one is enough and the pictures stay even.
    const HANDS: usize = 7; const MADE: u32 = 1 << 31;
    static JOB: [core::sync::atomic::AtomicU32; HANDS] = [const { core::sync::atomic::AtomicU32::new(0) }; HANDS];      // 0: free; piece + 1: to be made; with MADE: it stands, or could not be made
    static GOT: [[core::sync::atomic::AtomicU64; 2]; HANDS] = [const { [const { core::sync::atomic::AtomicU64::new(0) }; 2] }; HANDS];
    static HURRY: AtomicBool = AtomicBool::new(false);
    extern "C" fn hand<const K: usize>() {
        loop {
            if STOP.load(Ordering::Relaxed) { return; }
            let j = JOB[K].load(Ordering::Acquire); let mine = j != 0 && j & MADE == 0;
            if mine { let e = place(j as usize - 1); GOT[K][0].store(e[0], Ordering::Relaxed); GOT[K][1].store(e[1], Ordering::Relaxed); JOB[K].store(j | MADE, Ordering::Release); }
            unsafe { scriptWait(if mine || HURRY.load(Ordering::Relaxed) { 0 } else { 110 }); }
        }
    }
    const HAND: [extern "C" fn(); HANDS] = [hand::<0>, hand::<1>, hand::<2>, hand::<3>, hand::<4>, hand::<5>, hand::<6>];
    /// Hides the map's own piece `i`, or shows it again. Script objects are never touched.
    fn hide(i: usize, on: bool) {
        let t = &ITEMS[i];
        unsafe {
            let v: [u64; 2] = core::mem::transmute(Point { x: t.x, y: t.y, z: t.z, w: 0.0 });
            // the last value: hide = also after the map comes in again; show = 0, at once (1 would wait until the piece is loaded anew)
            send(if on { MODEL_HIDE } else { MODEL_SHOW }, &[v[0], v[1], HIDE_RADIUS.to_bits() as u64, under(t), on as u64]);
        }
    }
    include!("away.rs");
    /// The neighbour building's roof things inside the hotel wing: out of sight, or back again.
    fn away(on: bool) { for &(key, x, y, z) in &AWAY { unsafe { let v: [u64; 2] = core::mem::transmute(Point { x, y, z, w: 0.0 }); send(if on { MODEL_HIDE } else { MODEL_SHOW }, &[v[0], v[1], 0.7f32.to_bits() as u64, key, on as u64]); } } for &(key, x, y, z, r) in &YARD { unsafe { let v: [u64; 2] = core::mem::transmute(Point { x, y, z, w: 0.0 }); send(if on { MODEL_HIDE } else { MODEL_SHOW }, &[v[0], v[1], r.to_bits() as u64, key, on as u64]); } } for &key in &FENCE { unsafe { let v: [u64; 2] = core::mem::transmute(Point { x: FENCE_AT.0, y: FENCE_AT.1, z: FENCE_AT.2, w: 0.0 }); send(if on { MODEL_HIDE } else { MODEL_SHOW }, &[v[0], v[1], FENCE_AT.3.to_bits() as u64, key, on as u64]); } } }
    /// Copies an earlier load of this plugin left behind: objects that stand exactly on one of the places.
    fn sweep() -> u32 {
        let all = unsafe { &mut *core::ptr::addr_of_mut!(SWEEP) };
        let n = unsafe { worldGetAll(WORLD_OBJECTS, all.as_mut_ptr(), all.len() as i32) };
        let mut gone = 0;
        for &e in all.iter().take(n.max(0) as usize) {
            let Some(p) = coords(e) else { continue };
            if ITEMS.iter().any(|t| (t.x - p.x) * (t.x - p.x) + (t.y - p.y) * (t.y - p.y) + (t.z - p.z) * (t.z - p.z) < 0.03 * 0.03) { delete(e); gone += 1; }
        }
        gone
    }
    fn ready() -> bool {
        unsafe {
            if getGameVersion() != GAME_BUILD || getHookVersion() < HOOK_MIN { log(Line::new().text(b"LegendaryArt41 inactive: needs game build 1.0.2.1 and ViceHook 0.16.0 or later")); return false; }
            if NATIVES.iter().any(|&n| nativeExists(n) == 0) { log(Line::new().text(b"LegendaryArt41 inactive: a game function it needs is missing")); return false; }
            for _ in 0..60 {
                if getHookFeature(b"spawnObject\0".as_ptr().cast()) == 1 && getHookFeature(b"worldGetAll\0".as_ptr().cast()) == 1 { return true; }
                scriptWait(1000);
            }
        }
        log(Line::new().text(b"LegendaryArt41 inactive: objects can't be made in this game"));
        false
    }

    // ---- the round signs over the slot pods turn, all the same way, once in sixteen seconds; a script of their own does it with every picture
    const TURNERS: usize = 32; const ROUND_MS: u32 = 16_000;
    static WHO_A: [core::sync::atomic::AtomicU64; TURNERS] = [const { core::sync::atomic::AtomicU64::new(0) }; TURNERS];
    static WHO_B: [core::sync::atomic::AtomicU64; TURNERS] = [const { core::sync::atomic::AtomicU64::new(0) }; TURNERS];
    static WHICH: [core::sync::atomic::AtomicU32; TURNERS] = [const { core::sync::atomic::AtomicU32::new(0) }; TURNERS];
    static WHO: [[core::sync::atomic::AtomicU64; 2]; N] = [const { [const { core::sync::atomic::AtomicU64::new(0) }; 2] }; N];
    static VEILED: AtomicBool = AtomicBool::new(true);
    static mut DIM: [u64; N] = [0; N];
    static LISTENS: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
    static mut TEST_BOX: Option<[f32; 6]> = None; static mut TEST_NAMES: ([u8; 512], usize) = ([0; 512], 0);
    /// For tests: {"on":0} shows everything; {"on":1,"box":[x0,x1,d0,d1,z0,z1]} hides what lies in there as well, {"on":1,"name":"138l_|57_bar"} what is called so: that is how one finds what costs the card its time.
    extern "C" fn told_veil(_: *const c_char, json: *const c_char, _: *mut c_void) {
        if json.is_null() { return; } let s = unsafe { core::ffi::CStr::from_ptr(json) }.to_bytes(); let after = |k: &[u8]| s.windows(k.len()).position(|w| w == k).map(|i| &s[i + k.len()..]);
        if let Some(r) = after(b"\"on\":") { VEILED.store(r.first() != Some(&b'0'), Ordering::Relaxed); }
        let (b, n) = unsafe { (&mut *core::ptr::addr_of_mut!(TEST_BOX), &mut *core::ptr::addr_of_mut!(TEST_NAMES)) }; *b = after(b"\"box\":[").and_then(numbers); n.1 = 0;
        if let Some(r) = after(b"\"name\":\"") { let l = r.iter().position(|&c| c == b'"').unwrap_or(0).min(512); n.0[..l].copy_from_slice(&r[..l]); n.1 = l; }
        if let Some(r) = after(b"\"anew\":\"") { let q = unsafe { &mut *core::ptr::addr_of_mut!(ANEW_NAMES) }; let l = r.iter().position(|&c| c == b'"').unwrap_or(0).min(512); q.0[..l].copy_from_slice(&r[..l]); q.1 = l; ANEW.store(l > 0, Ordering::Release); }
    }
    /// For tests, {"anew":"casino_06|74_sign"}: the copies that are called so are made a second time, each new one before the old one goes. It tells whether a piece looks wrong because of the moment it was made in.
    static ANEW: AtomicBool = AtomicBool::new(false); static mut ANEW_NAMES: ([u8; 512], usize) = ([0; 512], 0);
    fn to_make_anew(i: usize) -> bool { let q = unsafe { &*core::ptr::addr_of!(ANEW_NAMES) }; q.0[..q.1].split(|&c| c == b'|').any(|k| !k.is_empty() && ITEMS[i].name.starts_with(k)) }
    fn in_test(i: usize) -> bool {
        let (b, n) = unsafe { (&*core::ptr::addr_of!(TEST_BOX), &*core::ptr::addr_of!(TEST_NAMES)) }; let t = &ITEMS[i];
        if let Some(b) = b { let p = ground(t.x, t.y, t.z); if (0..3).all(|k| p[k] >= b[2 * k] && p[k] <= b[2 * k + 1]) { return true; } }
        n.1 > 0 && n.0[..n.1].split(|&c| c == b'|').any(|q| !q.is_empty() && t.name.starts_with(q))
    }
    /// What cannot be seen from the room his camera is in (veil138.py) is not drawn; the card draws it otherwise, walls or no walls. All of it is back in the instant the camera leaves the room.
    extern "C" fn veil() {
        let dim = unsafe { &mut *core::ptr::addr_of_mut!(DIM) }; let (mut room, mut since, mut told) = (0u32, 0u32, u32::MAX);
        loop {
            let stop = STOP.load(Ordering::Relaxed); let now = timer();
            let here = if stop || !VEILED.load(Ordering::Relaxed) { 0 } else { cells::<2>(EYE, &[]).map_or(0, |v| { let p: Point = unsafe { core::mem::transmute(v) }; if p.x.is_finite() && p.y.is_finite() && p.z.is_finite() { rooms_at(ground(p.x, p.y, p.z)) } else { 0 } }) };
            if here != room { room = here; since = now; }
            let at = if now.wrapping_sub(since) < 250 { 0 } else { room }; let (mut n, mut moved) = (0u32, false);
            for i in 0..N {
                let a = WHO[i][0].load(Ordering::Acquire); if dim[i] != 0 && dim[i] != a { dim[i] = 0; } if a == 0 { continue; }
                let want = unseen(i, at) || in_test(i); if want { n += 1; }
                if want != (dim[i] != 0) { unsafe { send(SET_ENTITY_VISIBLE, &[a, WHO[i][1].load(Ordering::Acquire), !want as u64]); } dim[i] = if want { a } else { 0 }; moved = true; }
            }
            if at != told && !moved { told = at; log(Line::new().text(b"LegendaryArt41 rooms ").num(at).text(b": things out of sight ").num(n)); }
            if stop { return; }
            unsafe { scriptWait(if moved { 0 } else { 30 }); }
        }
    }
    fn turns(i: usize, e: Entity) {
        WHO[i][0].store(0, Ordering::Release); WHO[i][1].store(e[1], Ordering::Release); WHO[i][0].store(if e == NONE { 0 } else { e[0] }, Ordering::Release);
        if !ITEMS[i].name.starts_with(b"135r_") { return; }
        let mine = (0..TURNERS).find(|&k| WHICH[k].load(Ordering::Acquire) == i as u32 + 1).or_else(|| (0..TURNERS).find(|&k| WHICH[k].load(Ordering::Acquire) == 0));
        let Some(k) = mine else { return };
        WHO_A[k].store(0, Ordering::Release); WHO_B[k].store(e[1], Ordering::Release); WHICH[k].store(if e == NONE { 0 } else { i as u32 + 1 }, Ordering::Release); WHO_A[k].store(if e == NONE { 0 } else { e[0] }, Ordering::Release);
    }
    extern "C" fn spin() {
        loop {
            if STOP.load(Ordering::Relaxed) { return; }
            let (mut any, at, k) = (false, player(), (timer() % ROUND_MS) as f32 / ROUND_MS as f32 * core::f32::consts::TAU);
            if let Some((x, y)) = at { for n in 0..TURNERS {
                let (a, w) = (WHO_A[n].load(Ordering::Acquire), WHICH[n].load(Ordering::Acquire) as usize); if a == 0 || w == 0 { continue; }
                let t = &ITEMS[w - 1]; if (x - t.x) * (x - t.x) + (y - t.y) * (y - t.y) > 55.0 * 55.0 { continue; }
                any = true; let mut h = t.heading + k; if h >= core::f32::consts::TAU { h -= core::f32::consts::TAU; }
                unsafe { send(SET_ENTITY_HEADING, &[a, WHO_B[n].load(Ordering::Acquire), h.to_bits() as u64]); }
            } }
            unsafe { scriptWait(if any { 0 } else { 300 }); }
        }
    }
    static HEARS: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
    extern "C" fn home(_: *const c_char, json: *const c_char, _: *mut c_void) {
        if json.is_null() { return; }
        let s = unsafe { core::ffi::CStr::from_ptr(json) }.to_bytes(); if let Some(i) = s.windows(8).position(|w| w == b"\"owner\":") { OWNED.store(s.get(i + 8) == Some(&b'1'), Ordering::Relaxed); }
    }
    extern "C" fn unload() { STOP.store(true, Ordering::Relaxed); for l in [&HEARS, &LISTENS] { let id = l.swap(0, Ordering::AcqRel); if id > 0 { unsafe { eventUnsubscribe(id); } } } }
    extern "C" fn entry() {
        unsafe { unloadHandlerRegister(MODULE, unload); }
        if !ready() { return; }
        log(Line::new().text(b"LegendaryArt41 ready: ").num(N as u32).text(b" pieces"));
        let id = unsafe { eventSubscribe(MODULE, c"legendary.home".as_ptr(), home, core::ptr::null_mut()) }; if id > 0 { HEARS.store(id, Ordering::Release); }
        let id = unsafe { eventSubscribe(MODULE, c"legendary.veil".as_ptr(), told_veil, core::ptr::null_mut()) }; if id > 0 { LISTENS.store(id, Ordering::Release); }
        let mut plan = Plan::new();
        let mut e = [NONE; N];
        let mut swept = false;
        let mut told = 0usize;
        let mut turn = 0usize;
        let mut unknown = false;
        let mut kept = 0u64;
        let mut busy = false;
        let (mut waiting, mut held_up) = (false, None::<u32>);
        let mut ask = 0u32;
        let (mut asked, mut asked_n) = ([0u64; AHEAD], 0usize);
        // how long the things round him take after a jump (a lift, a start in the lobby): written down so the order and the pace can be judged from the log
        let (mut jumping, mut jump_at, mut jump_n, mut worst, mut stage, mut before) = (false, 0u32, 0u32, 0u32, 0u32, None::<(f32, f32)>);
        away(true); let mut same = 0u32;
        /// A piece stands, or it could not be made: from this script or from one of the others.
        macro_rules! stood { ($i:expr, $now:expr) => {{ let (i, now) = ($i, $now);
            if e[i] != NONE { turns(i, e[i]); } if jumping { jump_n += 1; }
            plan.placed(i, e[i] != NONE, now);
            if e[i] == NONE { log(Line::new().text(b"LegendaryArt41 not placed: ").text(ITEMS[i].name)); }
            if front(&ITEMS[i]) && e[i] != NONE { log(Line::new().text(b"LegendaryArt41 frontage ").text(ITEMS[i].name).text(b" age_ms ").num(now.wrapping_sub(plan.near_since.unwrap_or(now)))); }
            if shell(&ITEMS[i]).is_some() && e[i] != NONE { log(Line::new().text(b"LegendaryArt41 envelope ").text(ITEMS[i].name).text(b" age_ms ").num(now.wrapping_sub(plan.near_since.unwrap_or(now)))); }
            let up = plan.count();
            if up > told && (up == N || up == ITEMS.iter().filter(|t| t.come >= 1000.0).count()) { told = up; log(Line::new().text(b"LegendaryArt41 ").num(up as u32).text(b" of ").num(N as u32).text(b" pieces placed")); }
        }} }
        loop {
            // while there is something to put up it goes on with the next picture: two pieces a picture, after a jump as many as there are hands
            if busy && same < if jumping { HANDS as u32 + 1 } else { 1 } { same += 1; } else { same = 0; unsafe { scriptWait(if busy || waiting { 0 } else if plan.count() < N || plan.hidden != plan.up { 120 } else { 500 }); } }
            busy = false; waiting = false;
            if STOP.load(Ordering::Relaxed) {
                for i in 0..N { if plan.hidden[i] { hide(i, false); } if e[i] != NONE { delete(e[i]); } }
                away(false);
                return;
            }
            for k in 0..HANDS {
                let j = JOB[k].load(Ordering::Acquire); if j & MADE == 0 { continue; } let i = (j & !MADE) as usize - 1;
                let x = [GOT[k][0].load(Ordering::Relaxed), GOT[k][1].load(Ordering::Relaxed)]; JOB[k].store(0, Ordering::Release); plan.hand[i] = false;
                if plan.up[i] { if x != NONE { delete(x); } continue; }
                e[i] = x; stood!(i, timer());
            }
            if ANEW.swap(false, Ordering::AcqRel) {
                let mut n = 0u32;
                for i in 0..N { if plan.up[i] && e[i] != NONE && to_make_anew(i) { let x = place(i); if x != NONE { let old = e[i]; e[i] = x; turns(i, x); delete(old); n += 1; } } }
                log(Line::new().text(b"LegendaryArt41 made anew: ").num(n));
            }
            if kept != all_kept() && player().map_or(false, |a| (a.0 - SITE.0) * (a.0 - SITE.0) + (a.1 - SITE.1) * (a.1 - SITE.1) < crate::AWAY * crate::AWAY) { kept = keep(kept); if kept == all_kept() { log(Line::new().text(b"LegendaryArt41 the map's own things ready: ").num(KEEP.len() as u32)); } }
            let now = timer();
            // one piece a turn is checked, so nothing here costs a frame anything
            turn = (turn + 1) % N;
            if plan.up[turn] && !exists(e[turn]) { e[turn] = NONE; turns(turn, NONE); plan.lost(turn, now); log(Line::new().text(b"LegendaryArt41 the game removed ").text(ITEMS[turn].name)); }
            let at = player();
            if let Some(a) = at { if before.map_or(true, |b| (a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1) > 40.0 * 40.0) { jumping = true; jump_at = now; jump_n = 0; worst = 0; stage = 0; HURRY.store(true, Ordering::Relaxed); } }
            if at.is_some() { before = at; }
            let what = plan.step(at, now);
            if jumping {
                let ms = now.wrapping_sub(jump_at);
                let dry = !matches!(what, Do::Place(_)) && ms > SETTLE_MS + 700 && JOB.iter().all(|j| j.load(Ordering::Acquire) == 0);
                if dry || (stage < 3 && ms >= [2000, 5000, 10000][stage as usize]) {
                    log(Line::new().text(if dry { b"LegendaryArt41 after a jump all is up: " } else { b"LegendaryArt41 after a jump: " }).num(jump_n).text(b" pieces in ").num(ms).text(b" ms, longest wait for one ").num(worst).text(b" ms"));
                    stage += 1; if dry { jumping = false; HURRY.store(false, Ordering::Relaxed); }
                }
            }
            if matches!(what, Do::Place(_)) && now.wrapping_sub(ask) > 90 {
                ask = now; let mut next = [0u64; AHEAD]; let n = plan.soon(at, now, &mut next[..if jumping { AHEAD } else { 10 }]);
                // what was asked for ahead and is no longer among the next ones goes back (he walked on, or its copies are up)
                for &k in &asked[..asked_n] { if !next[..n].contains(&k) && !KEEP.contains(&k) && !stands_still(&plan, k, N) { if GIVE_BACK { unsafe { send(LET_GO, &[k]); } } } }
                for &k in &next[..n] { if known(k) { unsafe { send(REQUEST_MODEL, &[k, 0]); } } }
                asked = next; asked_n = n;
            }
            if asked_n > 0 && !matches!(what, Do::Place(_)) && now.wrapping_sub(ask) > 3000 {
                for &k in &asked[..asked_n] { if !KEEP.contains(&k) && !stands_still(&plan, k, N) { if GIVE_BACK { unsafe { send(LET_GO, &[k]); } } } }
                asked_n = 0;
            }
            busy = matches!(what, Do::Place(_) | Do::Hide(_) | Do::Remove(_));
            match what {
                Do::Nothing => {}
                Do::Hide(i) => { hide(i, true); plan.hidden[i] = true; if plan.hidden == [true; N] { log(Line::new().text(b"LegendaryArt41 map pieces under the copies hidden")); } }
                Do::Show(i) => { hide(i, false); plan.hidden[i] = false; }
                Do::Remove(i) => {
                    // this one and up to forty-seven more of those that stand far behind him: nobody sees them go, and the new place waits for them
                    same += 3;
                    let mut more = [0usize; 47]; let n = plan.gone(at, &mut more);
                    for &i in core::iter::once(&i).chain(more[..n].iter()) {
                        if !plan.up[i] { continue; }
                        turns(i, NONE); delete(e[i]); e[i] = NONE; plan.removed(i);
                        let k = ITEMS[i].key; if !KEEP.contains(&k) && !asked[..asked_n].contains(&k) && !stands_still(&plan, k, i) { if GIVE_BACK { unsafe { send(LET_GO, &[k]); } } }
                    }
                    told = 0;
                }
                Do::ClearAll => {
                    for (i, x) in e.iter_mut().enumerate() { if *x != NONE { turns(i, NONE); delete(*x); *x = NONE; if !KEEP.contains(&ITEMS[i].key) { if GIVE_BACK { unsafe { send(LET_GO, &[ITEMS[i].key]); } } } } }
                    for &k in &asked[..asked_n] { if !KEEP.contains(&k) { if GIVE_BACK { unsafe { send(LET_GO, &[k]); } } } }
                    asked_n = 0;
                    plan.cleared();
                    told = 0;
                    unknown = false;
                    log(Line::new().text(b"LegendaryArt41 player left: copies removed"));
                }
                Do::Place(i) => {
                    if !known(ITEMS[i].key) {
                        if !unknown { unknown = true; log(Line::new().text(b"LegendaryArt41 the game doesn't know this piece here yet: ").text(ITEMS[i].name)); }
                        plan.unknown(i, now); busy = false;
                        continue;
                    }
                    if !swept { swept = true; let n = sweep(); if n > 0 { log(Line::new().text(b"LegendaryArt41 removed ").num(n).text(b" copies of an earlier load")); } }
                    // Its model may still be on its way from the disk. Asking for the copy now would hold everything up until it is there (the
                    // large shells take longest, and they come first): another of the next ones whose model is in goes up meanwhile. After
                    // two and a half seconds of nothing it waits for the first one after all, as it always did.
                    let mut i = i;
                    if !cells::<1>(HAS_MODEL_LOADED, &[ITEMS[i].key]).map_or(false, |[r]| r & 0xFF != 0) {
                        let ready = asked[..asked_n].iter().copied().filter(|&k| k != ITEMS[i].key && cells::<1>(HAS_MODEL_LOADED, &[k]).map_or(false, |[r]| r & 0xFF != 0)).find_map(|k| plan.due_of(at, now, k));
                        match ready {
                            Some(j) => i = j,
                            None => { let since = *held_up.get_or_insert(now); if now.wrapping_sub(since) < 2500 { busy = false; waiting = true; continue; } }
                        }
                    }
                    held_up = None;
                    if jumping { if let Some(k) = (0..HANDS).find(|&k| JOB[k].load(Ordering::Acquire) == 0) { plan.hand[i] = true; JOB[k].store(i as u32 + 1, Ordering::Release); continue; } }
                    let began = timer();
                    e[i] = place(i);
                    if jumping { worst = worst.max(timer().wrapping_sub(began)); }
                    stood!(i, now);
                }
            }
        }
    }

    #[no_mangle]
    pub extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
        unsafe { match reason { 1 => { MODULE = module; scriptRegister(module, entry); scriptRegister(module, spin); scriptRegister(module, veil); for h in HAND { scriptRegister(module, h); } } 0 => scriptUnregister(module), _ => {} } }
        1
    }
    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! { loop { unsafe { scriptWait(60_000); } } }
    #[no_mangle]
    pub static _fltused: i32 = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::*;
    const HERE: Option<(f32, f32)> = Some((-131.1, 3077.8));
    const FARAWAY: Option<(f32, f32)> = Some((-2352.7, -5522.4));
    fn at(d: f32) -> Option<(f32, f32)> { Some((SITE.0 - d, SITE.1)) }
    /// A step with the hiding done on the way: what the other checks are about stays as it was.
    fn st(p: &mut Plan, pos: Option<(f32, f32)>, now: u32) -> Do { loop { match p.step(pos, now) { Do::Hide(i) => p.hidden[i] = true, Do::Show(i) => p.hidden[i] = false, d => return d } } }
    fn run(p: &mut Plan, pos: Option<(f32, f32)>, mut now: u32) -> (Vec<Do>, u32) {
        let mut v = Vec::new();
        for _ in 0..N + 300 {
            now = now.wrapping_add(120);
            let d = st(p, pos, now);
            match d { Do::Place(i) => p.placed(i, true, now), Do::Remove(i) => p.removed(i), Do::ClearAll => p.cleared(), _ => continue }
            v.push(d);
        }
        (v, now)
    }
    fn near(pos: Option<(f32, f32)>) -> Vec<usize> { let (x, y) = pos.unwrap(); (0..N).filter(|&i| away2(i, x, y) < ITEMS[i].come * ITEMS[i].come).collect() }
    fn keep(pos: Option<(f32, f32)>) -> Vec<usize> { let (x, y) = pos.unwrap(); (0..N).filter(|&i| away2(i, x, y) <= ITEMS[i].go * ITEMS[i].go).collect() }
    fn ups(p: &Plan) -> Vec<usize> { (0..N).filter(|&i| p.up[i]).collect() }

    #[test]
    fn colours_stand_behind_the_name() {
        assert_eq!((colour(b"138r_012#6"), colour(b"138r_001#12"), colour(b"138r_003#108"), colour(b"138r_002"), colour(b"138r_002#"), colour(b"x#1a")), (Some(6), Some(12), Some(108), None, None, None));
        let (mut real, mut dyed) = (0, 0); for t in ITEMS.iter().filter(|t| t.name.starts_with(b"138r_")) { real += 1; dyed += colour(t.name).is_some() as u32; if t.name.contains(&b'#') { assert!(colour(t.name).is_some()); } }
        assert!(real > 40 && dyed > 25); assert!(ITEMS.iter().filter(|t| !t.name.starts_with(b"138r_")).all(|t| colour(t.name).is_none()));
    }
    #[test] fn entire_wing_precedes_furnishings_and_streams_in_order() {
        let mut p=Plan::new();
        let deck=Some((-132.29,3080.34));
        let panel:Vec<_>=(0..N).filter(|&i| ITEMS[i].name.starts_with(b"81_pool_")).collect();
        assert_eq!(panel.len(),5);
        assert_eq!(panel,(0..N).filter(|&i|front(&ITEMS[i])).collect::<Vec<_>>());
        let mut now=u32::MAX-2500;
        assert_eq!(st(&mut p,deck,now),Do::Nothing);
        now=now.wrapping_add(SETTLE_MS);
        for i in 0..18 { assert_eq!(st(&mut p,deck,now),Do::Place(i));p.placed(i,true,now);now+=50; }
        let mut prefetch=[0;10];
        assert_eq!(p.soon(deck,now,&mut prefetch),10);
        for (j,&i) in panel.iter().enumerate() {
            assert!(!ITEMS[i].map);
            assert_eq!(prefetch[j],ITEMS[i].key);
            assert_eq!(st(&mut p,deck,now),Do::Place(i));p.placed(i,true,now);
            now+=50;
        }
        let (list,end)=run(&mut p,deck,now);
        assert!(!list.iter().any(|e|matches!(e,Do::Place(i) if front(&ITEMS[*i]))));
        assert_eq!(ups(&p),near(deck));
        assert_eq!(st(&mut p,FARAWAY,end),Do::ClearAll);
        p.cleared();
        assert_eq!(p.count(),0);
    }
    #[test] fn blocked_panel_yields_without_hiding_and_retries() {
        let mut p=Plan::new();
        p.near_since=Some(0);
        for i in 0..18 {p.placed(i,true,0);}
        let Do::Place(a)=st(&mut p,HERE,5000) else {panic!()};
        assert!(front(&ITEMS[a]));
        p.unknown(a,5000);
        let Do::Place(b)=st(&mut p,HERE,5001) else {panic!()};
        assert!(front(&ITEMS[b]) && b!=a);
        assert_eq!(st(&mut p,HERE,5000+LOOK_MS), Do::Place(a));
        assert!(!p.hidden[a]);
    }
    #[test] fn distant_order_matches_previous_everywhere_outside_resort() {
        for dist in [265.0,350.0,750.0,1299.5] {   // 185 m was the nearest until 29 Dec 2026; the grounds reach to 262 m now, and there the order is another on purpose
            let (x,y)=at(dist).unwrap();
            for (i,t) in ITEMS.iter().enumerate() {
                let rank=if t.map && t.come>300.0 { -1.0e9+i as f32*1.0e3 } else { (t.x-x)*(t.x-x)+(t.y-y)*(t.y-y) };
                assert_eq!(rank,priority(i,x,y));
            }
        }
    }
    #[test] fn parts_at_identical_positions_prefetch_together() {
        let mut p=Plan::new(); p.up=[true;N];
        let mut keys=Vec::new();
        for (i,t) in ITEMS.iter().enumerate(){
            if t.name==b"134_p_389" || t.name==b"134_ep_941" {
                keys.push(t.key); p.up[i]=false;
            }
        }
        let mut out=[0u64;10];
        assert_eq!(keys.len(),2);
        assert_eq!(p.soon(Some((-132.29,3080.34)),5000,&mut out),2);
        let mut got=out[..2].to_vec(); got.sort(); keys.sort(); assert_eq!(got,keys);   // both among the next ones; which comes first is a matter of their sizes since 29 Dec 2026
    }
    #[test] fn matches_exhaustive_distinct_key_sort_after_retries_and_arrivals() {
        for pos in [HERE,at(82.),at(580.),Some((-132.29,3080.34)),Some((-210.74,3045.49)),FARAWAY] {
            let mut p=Plan::new();
            let (x,y)=pos.unwrap();
            for offset in [0,18,300,780,1490,3800] {
                for i in 0..offset { p.up[i]=true; }
                for i in (offset..N).step_by(17) {p.unknown(i,2700);}
                let mut v=near(pos); v.retain(|&i| !p.up[i] && p.tries[i]==0);
                v.sort_by(|&i,&j|priority(i,x,y).total_cmp(&priority(j,x,y)));
                let mut keys=Vec::new();
                for i in v { if !keys.contains(&ITEMS[i].key) {keys.push(ITEMS[i].key);} if keys.len()==13 {break;} }
                for size in [0usize,1,3,6,10,13] {
                    let mut next=[0;13];let n=p.soon(pos,2800,&mut next[..size]);
                    assert_eq!(&next[..n],&keys[..size.min(keys.len())]);
                }
            }
        }
    }
    #[test] fn suite_floors_follow_exterior_before_small_decor() {
        let mut p=Plan::new();
        let pos=Some((-132.29,3080.34));
        let mut now=0;
        assert_eq!(st(&mut p,pos,now),Do::Nothing);
        now+=SETTLE_MS;
        for j in 0..(23+14) {
            let Do::Place(i)=st(&mut p,pos,now) else {panic!()};
            if j>=23 {
                let t=&ITEMS[i];assert!(!t.map);
                assert_eq!(shell(t).unwrap(),(j-23) as u8);
                let mut next=[0;10];
                assert!(p.soon(pos,now,&mut next)>0);
                assert_eq!(next[0],t.key);
            }
            p.placed(i,true,now);now+=60;
        }
        assert_eq!(ITEMS.iter().filter(|t|shell(t).is_some()).count(),14);
    }
    #[test] fn nothing_far_away() { let mut p = Plan::new(); assert!(run(&mut p, FARAWAY, 0).0.is_empty()); assert!(run(&mut p, at(1540.0), 0).0.is_empty()); }
    #[test] fn lamps_of_rooms_he_cannot_see_stay_away() {
        let l: Vec<(usize, [f32; 3])> = (0..N).filter(|&i| lamp(&ITEMS[i])).map(|i| (i, ground(ITEMS[i].x, ITEMS[i].y, ITEMS[i].z))).collect(); assert!(l.len() > 300);
        let n = |k: usize| l.iter().filter(|q| shut(q.1) == Some(k)).count(); for (k, least) in [(0, 6), (1, 10), (2, 5), (3, 14), (4, 5), (5, 6), (6, 8), (7, 5), (8, 8), (9, 8), (10, 25), (11, 20), (12, 8)] { assert!(n(k) >= least, "room {k}: {}", n(k)); }
        let left = |him: [f32; 3]| l.iter().filter(|q| !apart(him, q.1)).count();
        assert_eq!(left([-48.5, 100.0, 5.5]), l.len()); assert_eq!(left([0.0, -40.0, 3.0]), l.len()); assert_eq!(left([25.0, 14.0, 8.0]), l.len());      // the arcade, the drive, the gallery: every lamp
        assert_eq!(left([-61.0, 100.0, 5.5]), l.iter().filter(|q| matches!(shut(q.1), None | Some(2))).count());
        assert!(!apart([5.4, -16.6, 3.3], [1.9, 13.6, 10.1]) && !apart([0.0, 17.4, 8.0], [3.0, -12.8, 5.6])); assert!(apart([0.0, 17.4, 8.0], [22.0, 26.0, 10.1]) && apart([71.0, 10.0, 8.0], [22.0, 26.0, 10.1]) && !apart([71.0, 10.0, 8.0], [80.0, 3.0, 15.0]));
        assert!(!apart([f32::NAN; 3], [22.0, 26.0, 10.1]));
        assert!(apart([-64.1, 95.2, 27.8], [-63.2, 92.2, 35.2]) && apart([-64.8, 90.2, 32.3], [-61.8, 95.2, 28.4]) && !apart([-64.8, 90.2, 32.3], [-63.2, 92.2, 35.2]) && !apart([-49.0, 98.0, 27.8], [-61.8, 95.2, 28.4]));      // the penthouse and the bar over it
        let front = (0..N).filter(|&i| behind([-14.0, 61.0, 5.5], ground(ITEMS[i].x, ITEMS[i].y, ITEMS[i].z)) && !ITEMS[i].map && ITEMS[i].come < 500.0).count(); assert!(front > 250, "{front}");
        for him in [[0.0, -40.0, 3.0], [0.0, 20.0, 8.0], [-60.0, 100.0, 27.8], [-14.0, 61.0, 28.0], [120.0, 60.0, 5.5], [f32::NAN; 3]] { assert!(!behind(him, [0.0, -60.0, 2.0])); }
    }
    #[test] fn waits_then_places_each_once() {
        let mut p = Plan::new();
        assert_eq!(st(&mut p, HERE, 1000), Do::Nothing); assert_eq!(st(&mut p, HERE, 1000 + SETTLE_MS - 1), Do::Nothing);
        assert_eq!(st(&mut p, HERE, 1000 + SETTLE_MS), Do::Place(0));
        let mut q = Plan::new(); let (v, now) = run(&mut q, HERE, 0); { let mut w: Vec<usize> = v.iter().map(|d| if let Do::Place(i) = d { *i } else { panic!() }).collect(); let far = |i: usize| (ITEMS[i].x - HERE.unwrap().0).powi(2) + (ITEMS[i].y - HERE.unwrap().1).powi(2); let own = ITEMS.iter().filter(|t| t.map && t.come > 300.0).count(); assert!(w[..own].iter().copied().eq(0..own)); assert!(w[own..own+5].iter().all(|&i| front(&ITEMS[i]))); assert!(w[own+5..own+19].iter().all(|&i|shell(&ITEMS[i]).is_some())); assert!(w[own+19..].windows(2).all(|p| priority(p[0], HERE.unwrap().0, HERE.unwrap().1) <= priority(p[1], HERE.unwrap().0, HERE.unwrap().1))); let _ = far; w.sort(); assert_eq!(w, near(HERE)); } { let r = Plan::new(); let mut next = [0u64; 6]; assert_eq!(r.soon(HERE, 5, &mut next), 6); assert_eq!(next[0], ITEMS[0].key); let mut s = next.to_vec(); s.sort(); s.dedup(); assert_eq!(s.len(), 6); assert_eq!(q.soon(HERE, now + 5, &mut next), 0); } assert!(v.len() > 83); assert_eq!(st(&mut q, HERE, now + 1000), Do::Nothing);
    }
    #[test] fn comes_in_rings_and_goes_in_rings() {
        let mut p = Plan::new();
        let mut now = 0;
        for d in [900.0f32, 500.0, 300.0, 150.0] { now = run(&mut p, at(d), now).1; let (u, k) = (ups(&p), keep(at(d))); assert!(near(at(d)).iter().all(|i| u.contains(i)) && u.iter().all(|i| k.contains(i)), "{d}"); }
        let had = ups(&p); assert!(had.len() >= 83);
        now = run(&mut p, at(200.0), now).1; { let (u, k) = (ups(&p), keep(at(200.0))); assert!(had.iter().filter(|i| k.contains(i)).all(|i| u.contains(i))); }   // between come and go: all stay
        now = run(&mut p, at(600.0), now).1; assert!(ups(&p).iter().all(|i| keep(at(600.0)).contains(i))); assert!(p.count() < N && p.count() > 2);
        now = run(&mut p, at(1100.0), now).1; assert!(ups(&p).iter().all(|i| keep(at(1100.0)).contains(i)));
        assert_eq!(st(&mut p, at(AWAY + 1.0), now), Do::ClearAll);
    }
    #[test] fn clears_when_gone_and_comes_back() {
        let mut p = Plan::new(); let (_, now) = run(&mut p, HERE, 0); assert_eq!(ups(&p), near(HERE));
        assert_eq!(st(&mut p, FARAWAY, now), Do::ClearAll); p.cleared(); assert_eq!(st(&mut p, FARAWAY, now + 500), Do::Nothing);
        assert_eq!(st(&mut p, HERE, now + 1000), Do::Nothing); assert_eq!(st(&mut p, HERE, now + 1000 + SETTLE_MS), Do::Place(0));
    }
    #[test] fn after_a_jump_the_old_place_comes_down_in_handfuls() {
        let mut p = Plan::new(); let (_, now) = run(&mut p, HERE, 0); let up = ups(&p).len(); assert!(up > 83);
        // far out on the road everything with a short reach is beyond its `go`
        let there = at(900.0); let mut out = [0usize; 48]; let n = p.gone(there, &mut out); assert_eq!(n, 48);
        let Do::Remove(first) = st(&mut p, there, now + 10) else { panic!() }; assert_eq!(first, out[0]);
        for &i in &out[..n] { assert!(p.up[i]); let (x, y) = there.unwrap(); assert!(away2(i, x, y) > ITEMS[i].go * ITEMS[i].go); p.removed(i); }
        assert_eq!(ups(&p).len(), up - 48); assert!(p.gone(HERE, &mut out) == 0);
    }
    #[test] fn the_next_piece_of_one_model_is_the_nearest_that_is_due() {
        let p = Plan::new(); let key = ITEMS.iter().find(|t| t.name == b"91_duo_1").unwrap().key;
        let (x, y) = (-116.05 + 0.939_692_6 * -57.6 - 0.342_020_1 * 78.0, 3119.125 - 0.342_020_1 * -57.6 - 0.939_692_6 * 78.0);
        let i = p.due_of(Some((x, y)), 5000, key).unwrap(); assert_eq!(ITEMS[i].key, key);
        for (j, t) in ITEMS.iter().enumerate() { if t.key == key && away2(j, x, y) < t.come * t.come { assert!(priority(i, x, y) <= priority(j, x, y)); } }
        let mut q = Plan::new(); for (j, t) in ITEMS.iter().enumerate() { if t.key == key { q.up[j] = true; } } assert_eq!(q.due_of(Some((x, y)), 5000, key), None);
        assert_eq!(p.due_of(None, 5000, key), None); assert_eq!(p.due_of(FARAWAY, 5000, key), None);
    }
    #[test] fn the_root_is_right() { for v in [0.0f32, 1.0e-6, 0.25, 1.0, 2.0, 99.0, 1234.5, 68_000.0, 3.0e6] { let (a, b) = (root(v), v.sqrt()); assert!((a - b).abs() <= b * 1.0e-6, "{v} {a} {b}"); } assert_eq!(root(-1.0), 0.0); assert_eq!(root(f32::NAN), 0.0); }
    #[test] fn the_reach_belongs_to_these_things_and_brings_the_room_he_stands_in_first() {
        let mut h = 0xcbf29ce484222325u64;
        for t in ITEMS.iter() { for c in t.name.iter().copied().chain([0u8]).chain(t.x.to_le_bytes()).chain(t.y.to_le_bytes()).chain(t.z.to_le_bytes()) { h = (h ^ c as u64).wrapping_mul(0x100000001b3); } }
        assert!(h == REACH_OF && REACH.len() == N, "run reach138.py again: the things have changed");
        for (t, q) in ITEMS.iter().zip(REACH.iter()) { assert!(q[2] >= 0.0 && q[3] <= q[4] && (q[0] - t.x).abs() < 400.0 && (q[1] - t.y).abs() < 400.0, "{}", std::str::from_utf8(t.name).unwrap()); }
        // in the penthouse bathroom its own model comes before the small things of the rooms round it
        let bath = ITEMS.iter().position(|t| t.name == b"55e_baths_01").unwrap();
        HIGH.store(26.8f32.to_bits(), core::sync::atomic::Ordering::Relaxed);
        let (x, y) = (-116.05 + 0.939_692_6 * -64.8 - 0.342_020_1 * 101.8, 3119.125 - 0.342_020_1 * -64.8 - 0.939_692_6 * 101.8);
        let mine = priority(bath, x, y);
        let before = (0..N).filter(|&i| !ITEMS[i].map && shell(&ITEMS[i]).is_none() && ITEMS[i].come < 300.0 && away2(i, x, y) < ITEMS[i].come * ITEMS[i].come && priority(i, x, y) < mine).count();
        HIGH.store(0x7FC0_0000, core::sync::atomic::Ordering::Relaxed);
        assert!(mine == 0.0 && before == 0, "{mine} {before}");
    }
    #[test] fn the_veil_belongs_to_these_things_and_hides_only_what_is_elsewhere() {
        let mut h = 0xcbf29ce484222325u64; for t in ITEMS.iter() { for &c in t.name.iter().chain(b"\0") { h = (h ^ c as u64).wrapping_mul(0x100000001b3); } }
        assert!(h == VEIL_OF && UNSEEN.len() == N, "run veil138.py again: the things have changed");
        assert_eq!((rooms_at([80.0, 0.0, 9.0]), rooms_at([0.0, 30.0, 9.0]), rooms_at([f32::NAN; 3])), (1, 0, 0));
        for (r, b) in ROOMS.iter().enumerate() {
            let inside = |t: &Item| { let p = ground(t.x, t.y, t.z); p[0] > b[0] && p[0] < b[1] && p[1] > b[2] && p[1] < b[3] && p[2] > b[4] - 0.6 && p[2] < b[5] - 1.0 };
            let (mut own, mut lost) = (0, 0); for (i, t) in ITEMS.iter().enumerate() { if t.map { assert!(!unseen(i, 1 << r)); } if inside(t) { own += 1; lost += unseen(i, 1 << r) as u32; } }
            assert!(lost * 25 <= own, "{r}: {lost} of its own {own}"); assert!((0..N).filter(|&i| unseen(i, 1 << r)).count() > 200, "{r}");
        }
        assert!((0..N).all(|i| !unseen(i, 0)));
        let v = numbers(b"-40,-10,70.5,100,4,12]}").unwrap(); assert!((v[0] + 40.0).abs() < 1e-4 && (v[2] - 70.5).abs() < 1e-3 && v[5] == 12.0); assert!(numbers(b"1,2]").is_none() && numbers(b"1,2,x,4,5,6]").is_none());
    }
    #[test] fn the_map_piece_is_hidden_after_its_copy_and_never_without_it() {
        let mut p = Plan::new(); let mut now = 0u32; let (hides, shows) = (core::cell::Cell::new(0), core::cell::Cell::new(0)); let mut born = [0u32; N];
        let mut tick = |p: &mut Plan, pos, now: u32| { match p.step(pos, now) {
            Do::Place(i) => { p.placed(i, true, now); born[i] = now } Do::Remove(i) => p.removed(i), Do::ClearAll => p.cleared(),
            Do::Hide(i) => { assert!(p.up[i] && now - born[i] >= HIDE_MS); p.hidden[i] = true; hides.set(hides.get() + 1) } Do::Show(i) => { assert!(!p.up[i]); p.hidden[i] = false; shows.set(shows.get() + 1) } Do::Nothing => {} } };
        for _ in 0..2600 { now += 120; tick(&mut p, HERE, now); } assert_eq!(p.hidden, core::array::from_fn(|i| ITEMS[i].map));
        p.lost(4, now); for _ in 0..3 { now += 120; tick(&mut p, HERE, now); } assert!(!p.hidden[4] && !p.up[4]);                      // the game took the copy: the map's piece is back at once
        for _ in 0..2600 { now += 120; tick(&mut p, HERE, now); } assert_eq!(p.hidden, core::array::from_fn(|i| ITEMS[i].map));
        for _ in 0..2600 { now += 120; tick(&mut p, FARAWAY, now); } assert_eq!(p.hidden, [false; N]); assert_eq!(p.count(), 0);
        for _ in 0..2600 { now += 120; tick(&mut p, HERE, now); } assert_eq!(p.hidden, core::array::from_fn(|i| ITEMS[i].map));
        { let m = ITEMS.iter().filter(|t| t.map).count(); assert_eq!((hides.get(), shows.get()), (2 * m + 1, m + 1)); }
        for _ in 0..40 { now += 120; tick(&mut p, None, now); } assert_eq!(p.hidden, core::array::from_fn(|i| ITEMS[i].map));
    }
    #[test] fn a_refused_copy_hides_nothing() { let mut p = Plan::new(); let mut now = 10; for _ in 0..3000 { now += 120; match p.step(HERE, now) { Do::Place(i) => p.placed(i, false, now), Do::Hide(_) | Do::Show(_) => assert!(false), _ => {} } } }
    #[test] fn no_position_changes_nothing() { let mut p = Plan::new(); let (_, now) = run(&mut p, HERE, 0); assert_eq!(st(&mut p, None, now), Do::Nothing); assert_eq!(ups(&p), near(HERE)); }
    #[test] fn a_refused_piece_waits_longer_each_time() {
        let mut p = Plan::new(); let mut now = 10; st(&mut p, HERE, now); now += SETTLE_MS; let mut at = Vec::new();
        for _ in 0..2000 { now += 120; if let Do::Place(i) = st(&mut p, HERE, now) { if i == 0 { at.push(now); p.placed(0, false, now); } else { p.placed(i, true, now); } } }
        let gaps: Vec<u32> = at.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps[0] >= RETRY_MS && gaps[1] >= 2 * RETRY_MS && *gaps.last().unwrap() >= 6 * RETRY_MS && gaps.len() >= 8, "{:?}", gaps); assert_eq!(p.count(), near(HERE).len() - 1);
    }
    #[test] fn an_unknown_piece_is_looked_for_often() {
        let mut p = Plan::new(); let mut now = 10; st(&mut p, HERE, now); now += SETTLE_MS; let mut seen = 0;
        for _ in 0..2600 { now += 120; match st(&mut p, HERE, now) { Do::Place(0) => { seen += 1; p.unknown(0, now) } Do::Place(i) => p.placed(i, true, now), _ => {} } }
        assert!(seen >= 2600 * 120 / (LOOK_MS + 240) as usize, "{}", seen); assert_eq!(p.count(), near(HERE).len() - 1);
        now += LOOK_MS; assert_eq!(st(&mut p, HERE, now), Do::Place(0));
    }
    #[test] fn a_lost_piece_comes_back() {
        let mut p = Plan::new(); let (_, now) = run(&mut p, HERE, 0); p.lost(3, now); assert_eq!(st(&mut p, HERE, now + 100), Do::Nothing); assert_eq!(st(&mut p, HERE, now + RETRY_MS), Do::Place(3));
    }
    #[test] fn the_clock_may_wrap() { let mut p = Plan::new(); let (v, _) = run(&mut p, HERE, u32::MAX - 2000); assert_eq!(v.len(), near(HERE).len()); }
    #[test] fn the_table_is_sane() {
        for t in ITEMS.iter() {
            assert!(t.key != 0 && (t.x - SITE.0).abs() < 260.0 && (t.y - SITE.1).abs() < 260.0 && t.z >= 0.0 && t.z < 100.0 && t.heading >= 0.0 && t.heading < 6.2832 && t.lod >= 20, "{}", std::str::from_utf8(t.name).unwrap());
            assert!(t.come + 1.0 < t.go && t.go < AWAY && (!t.map || t.come >= OWN), "{}", std::str::from_utf8(t.name).unwrap());
        }
        assert!(ITEMS.iter().all(|t| t.name != b"casinoa"));
        for (i, a) in ITEMS.iter().enumerate() { for b in ITEMS[..i].iter().filter(|b| b.key == a.key && a.map) { let q = (a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y); let k = if a.name.starts_with(b"58_lounger") { 0.8 } else { 1.5 }; assert!(q > k * k * HIDE_RADIUS * HIDE_RADIUS, "{}", q); } }
    }
    #[test] fn lines() { assert_eq!(Line::new().text(b"a ").num(0).text(b" b ").num(4096).bytes(), b"a 0 b 4096"); assert_eq!(Line::new().text(&[b'x'; 500]).bytes().len(), 199); }
}

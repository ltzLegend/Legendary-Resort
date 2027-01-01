//! LegendaryCompany84: people who sit. At the round bar of the grand lobby, on the loveseat and at the supper tables, at the bar and on the
//! sofas of the lounge, in the club chairs before the big screens. A few in every room, others on every visit, and only while he is near.
#![allow(non_snake_case, static_mut_refs)]
#[path = "seats.rs"] mod seats;
#[cfg(not(test))] #[path = "../../common/room.rs"] mod room;
#[cfg(not(test))] #[path = "../../common/bound.rs"] mod bound;
#[cfg(not(test))]
mod game {
    use super::seats::*;
    use super::room;
    use std::{ffi::{c_char, c_void, CString}, path::PathBuf, sync::atomic::{AtomicBool, Ordering::*}, time::Instant};
    #[repr(C, align(16))] #[derive(Clone, Copy, Default, PartialEq, Debug)] struct Id(u64, u64);
    #[repr(C)] #[derive(Clone, Copy)] struct Xyz(f32, f32, f32, f32);
    #[link(name = "ViceHook", kind = "raw-dylib")] extern "C" {
        fn scriptRegister(m: *mut c_void, e: extern "C" fn()); fn scriptUnregister(m: *mut c_void); fn scriptWait(ms: u32); fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn()); fn getGameVersion() -> u32; fn logLine(s: *const c_char);
        fn nativeExists(id: u64) -> i32; fn nativeInit(id: u64); fn nativePush64(v: u64); fn nativeCall() -> *const u64; fn spawnPed(model: u64, at: Xyz, yaw: f32, out: *mut Id) -> i32;
    }
    const PLAYER: u64 = 0x6471F11FF69D8A77; const POSITION: u64 = 0x6C660BB25792A0F9; const HOUR: u64 = 0x3D4E6E6637D30DF7; const EXISTS: u64 = 0xD1F0E9882BD42914; const MODEL: u64 = 0x6DEF2C9A2589560C; const REQUEST: u64 = 0x9DB903CF05D701C5;
    const LOADED: u64 = 0x622A2E49ED7C4747; const RELEASE: u64 = 0xD742B065B5269106; const FREEZE: u64 = 0x294E68AB82610485; const DISPLAY: u64 = 0x37B27ED0E86B4B03; const ALPHA: u64 = 0xE2618458F20896D4; const DELETE_PED: u64 = 0x066C9A3A33F10EBF;
    const BLOCK: u64 = 0x9268240B607556B2; const USING: u64 = 0xA837DD93CB2953EE; const AT_SEAT: u64 = 0xCB50C32EB2E09E03; const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9; const CLOSEST: u64 = 0x58807E9B3CC54789;
    const NEEDED: [u64; 19] = [IN_PLACE, PLAYER, POSITION, HOUR, EXISTS, MODEL, REQUEST, LOADED, RELEASE, FREEZE, DISPLAY, ALPHA, DELETE_PED, BLOCK, USING, AT_SEAT, CLOSEST, PLAYER, HOUR];
    const BUILD: u32 = 1794606036; static mut MODULE: *mut c_void = std::ptr::null_mut(); static STOP: AtomicBool = AtomicBool::new(false);
    fn log(s: &str) { if let Ok(c) = CString::new(format!("LegendaryCompany84 {s}")) { unsafe { logLine(c.as_ptr()) } } }
    fn raw(id: u64, a: &[u64]) -> Option<[u64; 2]> { unsafe { nativeInit(id); for &v in a { nativePush64(v); } let p = nativeCall(); if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) } } }
    fn call(id: u64, a: &[u64]) { raw(id, a); }
    fn yes(id: u64, a: &[u64]) -> bool { raw(id, a).is_some_and(|r| r[0] & 0xFF != 0) }
    fn f(v: f32) -> u64 { v.to_bits() as u64 }
    fn xy(v: V) -> u64 { f(v[0]) | f(v[1]) << 32 }
    fn place(e: Id) -> Option<V> { let r = raw(POSITION, &[e.0, e.1, 0])?; let v = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]; v.iter().all(|x| x.is_finite()).then_some(v) }
    fn erase(e: &mut Id) { if *e != Id::default() { let mut c = *e; call(DELETE_PED, &[&mut c as *mut Id as u64]); } *e = Id::default(); }
    #[derive(Clone, Copy, PartialEq, Debug)] enum Life { Free, Loading, Sitting, Shown, Going }
    struct Guest { seat: usize, key: u64, id: Id, life: Life, since: Instant, act: u32, tries: u32, alpha: i32 }
    /// Live settings: how high above the cushion and how far forward the seated body goes, per kind of seat.
    #[derive(Clone, PartialEq)] struct Settings { on: bool, say: bool, up: [f32; KINDS], ahead: [f32; KINDS], more: f32 }
    impl Settings {
        fn read(t: &str) -> Settings {
            let mut s = Settings { on: true, say: false, up: [0.0; KINDS], ahead: [0.0; KINDS], more: 1.0 };
            for l in t.lines() { let w: Vec<&str> = l.split('#').next().unwrap_or("").split_whitespace().collect(); let n = |i: usize| w.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite());
                let kind = |s: &str| ["stool", "low", "club", "sofa", "table", "staff"].iter().position(|k| *k == s);
                match w.first().copied() { Some("on") => s.on = n(1).unwrap_or(1.0) != 0.0, Some("say") => s.say = n(1).unwrap_or(0.0) != 0.0, Some("people") => s.more = n(1).unwrap_or(1.0).clamp(0.0, 2.0), Some(k) => if let Some(i) = kind(k) { s.up[i] = n(1).unwrap_or(0.0).clamp(-0.6, 0.6); s.ahead[i] = n(2).unwrap_or(0.0).clamp(-0.6, 0.6); }, None => {} } }
            s
        }
    }
    impl Guest {
        fn go(&mut self, l: Life) { self.life = l; self.since = Instant::now(); }
        fn ms(&self) -> u128 { self.since.elapsed().as_millis() }
        /// One step; true when the game was asked to make somebody.
        fn keep(&mut self, all: &[Seat], wanted: bool, visit: u32, me: Id, set: &Settings, beside: &[u64]) -> bool {
            let s = all[self.seat]; let r = &ROOMS[s.room]; let k = s.kind as usize;
            if self.id != Id::default() && !(yes(EXISTS, &[self.id.0, self.id.1]) && raw(MODEL, &[self.id.0, self.id.1]).is_some_and(|m| m[0] == self.key)) { self.id = Id::default(); self.tries += 1; self.go(Life::Free); return false }
            let (sn, cs) = s.look.sin_cos(); let mut w = world(s.at); w[0] -= set.ahead[k] * sn; w[1] += set.ahead[k] * cs; w[2] += set.up[k];
            match self.life {
                Life::Free => { if !wanted || self.tries > 3 || self.ms() < 300 || !room::room(0) { return false }
                    // somebody is there already
                    let mut q = Id::default(); if yes(CLOSEST, &[xy(w), f(w[2] + 0.4), f(0.55), 1, 1, &mut q as *mut Id as u64, 0, 1, 0, 0]) && q != Id::default() && q != me { self.tries += 1; self.since = Instant::now() + std::time::Duration::from_secs(4); return false }
                    let who: &[u64] = if s.kind == Kind::Staff { &HOUSE } else { match r.dress { Dress::Evening => &SMART, Dress::Easy => &EASY, Dress::Beach => &BEACH } }; self.key = somebody(who, mix(visit, self.seat as u32) as usize + self.tries as usize, beside); call(REQUEST, &[self.key, 0]); self.go(Life::Loading); false }
                Life::Loading => { if !wanted { call(RELEASE, &[self.key]); self.go(Life::Free); return false }
                    if !yes(LOADED, &[self.key]) { if self.ms() > 9000 { self.tries += 1; self.go(Life::Free); } return false }
                    let mut e = Id::default(); let floor = r.floor; let ok = unsafe { spawnPed(self.key, Xyz(w[0], w[1], floor + 0.045, 0.0), s.look, &mut e) }; call(RELEASE, &[self.key]);
                    if ok == 0 || e == Id::default() { room::refused("LegendaryCompany84"); self.go(Life::Free); return true }
                    self.id = e; let a = acts(s.kind); self.act = joaat(a[(mix(visit + 7, self.seat as u32) as usize + self.tries as usize) % a.len()]); let Id(a, b) = e;
                    call(DISPLAY, &[a, b, 0]); call(ALPHA, &[a, b, 0, 0]); call(BLOCK, &[a, b, 1]); if s.kind == Kind::Staff { call(IN_PLACE, &[a, b, self.act as u64, u32::MAX as u64, 1, 0, f(-1.0), 0]); } else { call(AT_SEAT, &[a, b, self.act as u64, xy(w), f(w[2]), f(s.look), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); } self.alpha = 0; self.go(Life::Sitting); true }
                Life::Sitting => { let Id(a, b) = self.id; let up = yes(USING, &[a, b, self.act as u64]); let off = place(self.id).map_or(9.0, |p| (p[0] - w[0]).hypot(p[1] - w[1]));
                    if self.ms() > 1200 && up && off < 0.9 { if set.say { let p = place(self.id).unwrap_or_default(); log(&format!("seat {} {:?} {:08X}: body {:.2} m off, {:.2} above the cushion", self.seat, s.kind, self.act, off, p[2] - w[2])); } call(DISPLAY, &[a, b, 1]); self.go(Life::Shown); }
                    else if self.ms() > 6000 { log(&format!("seat {} {:?} activity {:08X}: not taken ({up}, {off:.2} m off)", self.seat, s.kind, self.act)); erase(&mut self.id); self.tries += 1; self.go(Life::Free); } false }
                Life::Shown => { let Id(a, b) = self.id; if self.alpha < 255 { self.alpha = (self.ms() as i32 * 255 / 800).clamp(1, 255); call(ALPHA, &[a, b, self.alpha as u64, 0]); return false } if !wanted { self.go(Life::Going); } false }
                Life::Going => { let Id(a, b) = self.id; let k = 255 - (self.ms() as i32 * 255 / 700).min(255); if k > 0 { call(ALPHA, &[a, b, k as u64, 0]); } else { erase(&mut self.id); self.go(Life::Free); } false }
            }
        }
    }
    fn mods() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|s| s.join("mods"))).unwrap_or_default() }
    static mut PEOPLE: Vec<Guest> = Vec::new();
    extern "C" fn unload() { STOP.store(true, Release); room::mine(room::COMPANY, 0); unsafe { for g in &mut PEOPLE { erase(&mut g.id); } PEOPLE.clear(); } }
    extern "C" fn entry() {
        unsafe { unloadHandlerRegister(MODULE, unload); } if unsafe { getGameVersion() } != BUILD || NEEDED.iter().any(|&n| unsafe { nativeExists(n) } == 0) { log("inactive: another game build, or calls are missing"); return }
        let all = seats(); let file = mods().join("LegendaryCompany84.txt"); let mut set = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); let mut looked = Instant::now(); let mut last = Instant::now();
        let mut near: Option<(usize, Instant)> = None; let mut room: Option<usize> = None; let mut away: Option<Instant> = None; let mut visit = 0u32; let mut turn = 0usize; log(&format!("ready: {} seats in {} rooms", all.len(), ROOMS.len()));
        loop {
            let q = unsafe { &mut PEOPLE }; unsafe { scriptWait(if q.is_empty() { 250 } else { 40 }); } if STOP.load(Acquire) { return }
            if looked.elapsed().as_millis() > 1500 { looked = Instant::now(); room::mine(room::COMPANY, q.iter().filter(|g| g.id != Id::default()).count()); let s = Settings::read(&std::fs::read_to_string(&file).unwrap_or_default()); if s != set { log("settings read"); if (s.up, s.ahead) != (set.up, set.ahead) { for g in q.iter_mut() { erase(&mut g.id); g.tries = 0; g.go(Life::Free); } } set = s; } }
            let Some(me) = raw(PLAYER, &[]).filter(|e| *e != [0, 0]).map(|e| Id(e[0], e[1])) else { continue }; let Some(at) = super::bound::bound().or_else(|| place(me)).map(local) else { continue };
            // the room he is in, or the one the lift takes him to: the nearest one on his floor
            let here = ROOMS.iter().enumerate().filter(|(_, r)| (at[2] - 1.0 - r.floor).abs() < 1.6).map(|(i, r)| (i, (at[0] - r.mid[0]).hypot(at[1] - r.mid[1]) / r.near)).filter(|e| e.1 < 1.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|e| e.0);
            if set.on && here.is_some() && here != room && here != room.and_then(mate) { let h = here.unwrap(); if near.map(|n| n.0) != Some(h) { near = Some((h, Instant::now())); } if near.is_some_and(|n| n.1.elapsed().as_millis() > 2500) && q.iter().all(|g| g.id == Id::default()) {
                near = None; room = here; visit += 1; q.clear(); let hour = raw(HOUR, &[]).map_or(12, |r| r[0] as u32 % 24); let r = &ROOMS[h]; let most = |r: &Room| ((if dark(hour) { r.night } else { r.day }) as f32 * set.more).round() as usize;
                for s in std::iter::once(h).chain(mate(h)).flat_map(|h| chosen(&all, h, visit + hour, most(&ROOMS[h]))).collect::<Vec<_>>() { q.push(Guest { seat: s, key: 0, id: Id::default(), life: Life::Free, since: Instant::now(), act: 0, tries: 0, alpha: 0 }); } log(&format!("{}: {} seats taken", r.name, q.len())); } } else { near = None; }
            // he has gone: a few seconds later they go too
            let stay = set.on && room.is_some_and(|i| std::iter::once(i).chain(mate(i)).any(|i| { let r = &ROOMS[i]; (at[2] - 1.0 - r.floor).abs() < 3.5 && (at[0] - r.mid[0]).hypot(at[1] - r.mid[1]) < r.near + 9.0 })) && (here.is_none() || here == room || here == room.and_then(mate));
            if stay { away = None; } else if room.is_some() && away.is_none() { away = Some(Instant::now()); }
            let wanted = room.is_some() && away.is_none_or(|t| t.elapsed().as_secs() < 3); if !wanted && room.is_some() && q.iter().all(|g| g.id == Id::default()) { room = None; away = None; q.clear(); continue }
            // one new guest at a time, never two in the same half second
            let n = q.len(); let may = last.elapsed().as_millis() > 450; turn = turn.wrapping_add(1);
            for k in 0..n { let i = (turn + k) % n; if q[i].life == Life::Loading && !may { continue } let beside: Vec<u64> = if q[i].life == Life::Free { let p = all[q[i].seat].at; q.iter().enumerate().filter(|(j, g)| *j != i && g.life != Life::Free && { let o = all[g.seat].at; (o[0] - p[0]).hypot(o[1] - p[1]) < 4.2 }).map(|(_, g)| g.key).collect() } else { vec![] };
                if q[i].keep(&all, wanted, visit, me, &set, &beside) { last = Instant::now(); break } }
        }
    }
    #[no_mangle] extern "system" fn DllMain(module: *mut c_void, why: u32, _: *mut c_void) -> i32 { unsafe { match why { 1 => { MODULE = module; scriptRegister(module, entry); } 0 => scriptUnregister(module), _ => {} } } 1 }
}
#[cfg(test)]
mod tests {
    use super::seats::*;
    #[test] fn every_seat_is_in_its_room_and_looks_the_right_way() {
        let v = seats(); assert_eq!(v.len() + HIS.len(), 14 + 16 + 2 + 12 + 10 + 6 + 2 + 1 + 48 + 50 + 16);
        for s in &v { let r = &ROOMS[s.room]; assert!((s.at[0] - r.mid[0]).hypot(s.at[1] - r.mid[1]) < r.near, "{s:?}"); let h = s.at[2] - r.floor; assert!(if s.kind == Kind::Staff { h == 0.0 } else { (0.45..0.85).contains(&h) }, "{s:?}"); let w = world(s.at); let b = local(w); assert!((b[0] - s.at[0]).abs() < 1e-3 && (b[1] - s.at[1]).abs() < 1e-3); }
        // toward the street is heading 340, toward the pool 160
        let a = |k: Kind, room: usize| v.iter().find(|s| s.kind == k && s.room == room).unwrap().look.to_degrees().rem_euclid(360.0); assert!((a(Kind::Club, 3) - 340.0).abs() < 0.1 && (a(Kind::Low, 2) - 160.0).abs() < 0.1 && (a(Kind::Table, 1) - 160.0).abs() < 0.1);
        // on the round sofas they look away from the wall, to the middle of the ring
        for s in v.iter().filter(|s| s.kind == Kind::Sofa && s.room == 0) { let (dx, dy) = (-s.look.sin(), s.look.cos()); let w = world(s.at); let a = local([w[0] + dx, w[1] + dy, 0.0]); assert!(a[0].abs() < s.at[0].abs() - 0.5, "{s:?} {a:?}"); assert!((11.0..14.7).contains(&s.at[0].abs())); }
        // the stools look at the middle of the bar
        for s in v.iter().filter(|s| s.kind == Kind::Stool && s.room != 9) { let m = ROOMS[s.room].mid; let (w, m) = (world(s.at), world([m[0], m[1], 0.0])); let (dx, dy) = (-s.look.sin(), s.look.cos()); let l = (m[0] - w[0]).hypot(m[1] - w[1]); assert!(((m[0] - w[0]) / l * dx + (m[1] - w[1]) / l * dy) > 0.999 && (3.2..4.0).contains(&l), "{l}"); }
    }
    #[test] fn nobody_beside_his_double() {
        for n in 0..40 { assert_ne!(somebody(&EASY, n, &[EASY[n % 8]]), EASY[n % 8]); assert_eq!(somebody(&EASY, n, &[]), EASY[n % 8]); } assert_eq!(somebody(&HOUSE, 0, &HOUSE), HOUSE[0]);      // nobody else left: then the same
    }
    #[test] fn a_few_in_every_room_and_others_every_time() {
        let v = seats(); for r in (0..ROOMS.len()).filter(|&r| ROOMS[r].night > 0) { let mut sets = Vec::new(); for visit in 0..60 { for most in [ROOMS[r].day, ROOMS[r].night] { let c = chosen(&v, r, visit, most); let staff = c.iter().filter(|&&i| v[i].kind == Kind::Staff).count(); assert_eq!((c.len() - staff, staff), (most, match r { 2 => 1, 9 => 2, _ => 0 })); assert!(c.iter().all(|&i| v[i].room == r)); let mut u = c.clone(); u.sort(); u.dedup(); assert_eq!(u.len(), c.len()); sets.push(u); } } sets.sort(); sets.dedup(); assert!(sets.len() > 6, "{r} {}", sets.len()); }
        for r in (0..ROOMS.len()).filter(|&r| ROOMS[r].dress != Dress::Beach && ROOMS[r].night > 0) { let pairs = (0..40).filter(|&t| { let c = chosen(&v, r, t, ROOMS[r].night); c.iter().any(|&i| c.iter().any(|&j| i != j && (v[i].at[0] - v[j].at[0]).hypot(v[i].at[1] - v[j].at[1]) < 1.95)) }).count(); assert!(pairs > 10, "{r} {pairs}"); }
    }
    #[test] fn the_activities_exist() { let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let l: Vec<&str> = t.lines().map(|x| x.trim()).collect(); for k in [Kind::Stool, Kind::Low, Kind::Club, Kind::Sofa, Kind::Table, Kind::Staff] { for a in acts(k) { assert!(l.contains(a), "{a}"); } } assert_eq!(joaat("sit_barstool"), 0x1A751DE6); }
}

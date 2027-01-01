//! LegendaryRoom49: more room for things that scripts own.
//!
//! The game keeps entries for every person and object a script (or plugin) has made, and for every model and set of moves a script has asked
//! for, in stores with a fixed number of places. When one is full the game stops on the spot, or (the store of loaded things) quietly loads
//! nothing more: rooms stay empty, and a few minutes later a second store behind it is full as well and the game stops (22, 27 and 29 Dec 2026).
//! The stores are made once, while the game starts, with sizes out of the game's settings. This plugin is there before that and gives some of
//! them another size. Build 1794606036 only: the bytes are checked first, no file is changed, and without the plugin everything is as it was.
//! It writes one line every half minute while the numbers move, and what the store of loaded things holds when it fills up.
#![no_std]
#![allow(non_snake_case)]
use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};

/// A store: what it is called here, `call "how large is this store"` in the function that makes it, the number of its name in the
/// game's settings (in the 19 bytes before the call), where its address is kept, and how many places it shall have (0: as it is).
struct Store { name: &'static [u8], ask: usize, id: u32, at: usize, want: u32, r9: u8 }
const STORES: [Store; 9] = [
    Store { name: b"entries", ask: 0x5B49F90, id: 0xEF7129CB, at: 0x7BC4FD8, want: 6000, r9: 1 }, // CScriptEntityExtension; 4000 until 31 Dec 2026: an evening at the tables came to 3,684, and the game stopped at 3,986
    Store { name: b"owned", ask: 0x5B49D37, id: 0x3EEA2DA9, at: 0x7445E88, want: 6000, r9: 1 },   // what each script owns
    // Every model, set of moves, hidden map piece and the like that a script has asked for and not given back (CGameScriptResource). 2478 places as the
    // game comes; a walk through the whole resort took all of them (29 Dec 2026, 02:37), and from then on nothing new was loaded: rooms stayed empty.
    Store { name: b"resources", ask: 0x5B49F37, id: 0x8CB13B20, at: 0x9E24D78, want: 6000, r9: 1 },
    Store { name: b"s1", ask: 0x5B49DB7, id: 0x5299C886, at: 0x7BC5D78, want: 0, r9: 1 },
    Store { name: b"tasks", ask: 0x5B49E37, id: 0x343A1731, at: 0x7612D88, want: 512, r9: 1 },   // what each person was told to do (its list takes the same length by itself)
    Store { name: b"s3", ask: 0x5B4A260, id: 0x245F2B41, at: 0x9EDDC80, want: 0, r9: 1 },
    // One number per thing a script has ever been handed (fwScriptGuid). When it is full the game stops: seen live on 22 Dec 2026
    // at 04:58, 22 minutes into a run with about 1,460 own pieces on the floor (int3 at 0xD3BBEF).
    Store { name: b"numbers", ask: 0x5C8FE67, id: 0x7311A8D7, at: 0x98F84A0, want: 16000, r9: 1 },
    // Everything that no longer stands where it was made has a place here (56 bytes each). Full = int3 at 0x5270799: seen live on 22 Dec 2026
    // at 18:33, after two plugin swaps in the running game had put the pieces up three times over.
    Store { name: b"moved", ask: 0x5ABB4C0, id: 0x89F23F04, at: 0x8FE1080, want: 12000, r9: 1 },
    // 400 places of 56 bytes, made right behind "tasks" (its name's number is 6DB663AB). Nothing takes a place in it while all is well: on a walk
    // through the whole resort with a baccarat round it stayed at 0 of 400. When "resources" was full it filled within four minutes and the game
    // stopped on the spot (int3 at 0xD3BA82, 29 Dec 2026; "400 of 400" on 22 and 27 Dec was the same). More room here is only a second belt.
    Store { name: b"spare", ask: 0x5B6FD87, id: 0x6DB663AB, at: 0x7BC4CE8, want: 1600, r9: 9 },
];
const OBJECTS: usize = 0xABBE2E8;

#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    fn scriptRegister(m: *mut c_void, e: extern "C" fn());
    fn scriptUnregister(m: *mut c_void);
    fn scriptWait(ms: u32);
    fn logLine(s: *const c_char);
    fn getGameVersion() -> u32;
    fn getGameImage(size: *mut u64) -> *const u8;
    fn unloadHandlerRegister(m: *mut c_void, h: extern "C" fn());
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn VirtualProtect(at: *mut c_void, n: usize, to: u32, was: *mut u32) -> i32;
    fn FlushInstructionCache(p: *mut c_void, at: *const c_void, n: usize) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn VirtualQuery(at: *const c_void, info: *mut [usize; 6], n: usize) -> usize;
}
/// Can these bytes be read? (committed, not guarded, not without access)
unsafe fn readable(at: usize, n: usize) -> bool { reach(at, n) == n }
/// How many of the `n` bytes from `at` on can be read. A long store lies across several stretches of memory, and the end of a large one is only
/// taken into use when the game gets there.
unsafe fn reach(at: usize, n: usize) -> usize {
    let (mut p, end) = (at, at.wrapping_add(n));
    if end < at { return 0; }
    loop {
        let mut i = [0usize; 6];
        if VirtualQuery(p as *const c_void, &mut i, 48) == 0 { break; }
        let (base, size, state, protect) = (i[0], i[3], i[4] as u32, (i[4] >> 32) as u32);
        if !(state == 0x1000 && protect & 0x101 == 0 && protect & 0xEE != 0) || size == 0 { break; }
        p = base + size;
        if p >= end { return n; }
    }
    p.saturating_sub(at)
}
unsafe fn rd32(at: usize) -> u32 { (at as *const u32).read_unaligned() }
/// What lies in a store: how many of each kind (a kind = where its list of functions stands in the game's code), and one of each of the commonest
/// as bytes. A place is free when the store's chain of free places reaches it (head at +0x20, each mark names the next, 0xFFFFFE ends it); the
/// top byte of a mark only counts how often the place has been given out.
static mut FREE: [u8; 25_000] = [0; 25_000];
unsafe fn kinds(base: usize, q: usize, name: &[u8]) {
    if q < 0x10000 || q & 7 != 0 || !readable(q, 0x30) { return; }
    let (s, each, all, used, f) = ((q as *const usize).read_volatile(), rd32(q + 8) as usize, rd32(q + 0xC) as usize, rd32(q + 0x10), ((q + 0x28) as *const usize).read_volatile());
    if each < 8 || all == 0 || all > 200_000 || s < 0x10000 || f < 0x10000 || !readable(f, all * 4) { return; }
    let free = &mut *core::ptr::addr_of_mut!(FREE);
    for b in free.iter_mut() { *b = 0; }
    let (mut i, mut chain) = ((rd32(q + 0x20) & 0xFF_FFFF) as usize, 0usize);
    while i < all && chain <= all { free[i >> 3] |= 1 << (i & 7); i = (rd32(f + 4 * i) & 0xFF_FFFF) as usize; chain += 1; }
    let seen = all.min(reach(s, each * all) / each);
    let (mut k, mut n, mut taken) = ([(0u32, 0u32, 0usize); 16], 0usize, 0u32);
    for i in 0..seen {
        if free[i >> 3] & (1 << (i & 7)) != 0 { continue; }
        taken += 1;
        let v = ((s + i * each) as *const usize).read_volatile();
        let rva = if v >= base && v - base < 0xB06D000 { (v - base) as u32 } else { 0xFFFF_FFFF };
        match k[..n].iter_mut().find(|e| e.0 == rva) { Some(e) => e.1 += 1, None => if n < 16 { k[n] = (rva, 1, s + i * each); n += 1; } }
    }
    Line::new().text(b"LegendaryRoom49 in ").text(name).text(b": ").num(used).text(b" of ").num(all as u32).text(b", ").num(each as u32).text(b" bytes each; free by its chain ").num(chain as u32).text(b", counted as taken ").num(taken).say();
    k[..n].sort_unstable_by(|a, b| b.1.cmp(&a.1));
    let mut l = Line::new().text(b"LegendaryRoom49 kinds in ").text(name).text(b":");
    for e in &k[..n] { l = l.text(b" ").hex(e.0).text(b"x").num(e.1); }
    l.say();
    for e in &k[..n.min(6)] {
        let mut l = Line::new().text(b"LegendaryRoom49 one ").hex(e.0).text(b" of ").text(name).text(b": ");
        for i in 0..each.min(96) { let v = ((e.2 + i) as *const u8).read_volatile(); let h = |x: u8| if x < 10 { b'0' + x } else { b'a' + x - 10 }; l = l.text(&[h(v >> 4), h(v & 15)]); }
        l.say();
    }
}
static BASE: AtomicUsize = AtomicUsize::new(0);
static STOP: AtomicBool = AtomicBool::new(false);
struct Line { b: [u8; 300], n: usize }
impl Line {
    const fn new() -> Self { Line { b: [0; 300], n: 0 } }
    fn text(mut self, s: &[u8]) -> Self { for &c in s { if self.n < 299 { self.b[self.n] = c; self.n += 1; } } self }
    fn num(self, mut v: u32) -> Self { let mut d = [0u8; 10]; let mut k = 10; loop { k -= 1; d[k] = b'0' + (v % 10) as u8; v /= 10; if v == 0 { break; } } self.text(&d[k..]) }
    fn hex(self, v: u32) -> Self { let mut d = [0u8; 8]; for k in 0..8 { let x = (v >> (28 - 4 * k)) & 15; d[k] = if x < 10 { b'0' + x as u8 } else { b'A' + x as u8 - 10 }; } self.text(&d) }
    fn say(&self) { unsafe { logLine(self.b.as_ptr().cast()) } }
}
unsafe fn is(at: usize, b: &[u8]) -> bool { b.iter().enumerate().all(|(i, &x)| ((at + i) as *const u8).read_volatile() == x) }
/// How many entries a store has and how many are taken.
unsafe fn fill(at: usize) -> Option<(u32, u32)> {
    let p = (at as *const usize).read_volatile();
    if p < 0x10000 || p & 7 != 0 { return None; }
    Some((((p + 0xC) as *const u32).read_volatile(), ((p + 0x10) as *const u32).read_volatile()))
}
/// Runs while the plugin is being loaded, long before the first script turn.
unsafe fn early() {
    let mut size = 0u64;
    let base = getGameImage(&mut size) as usize;
    if base == 0 || size < 0xABBE2F0 { return Line::new().text(b"LegendaryRoom49 no game image").say(); }
    BASE.store(base, Release);
    for t in STORES.iter().filter(|t| t.want > 0) {
        let l = Line::new().text(b"LegendaryRoom49 ").text(t.name);
        if let Some((all, used)) = fill(base + t.at) { l.text(b": there already, ").num(used).text(b" of ").num(all).say(); continue; }
        let at = base + t.ask;
        // mov r8d, id; mov r9d, 1; mov rcx, [rax+8]; mov edx, [rax+16]; call
        let n = t.id.to_le_bytes();
        let before = [0x41, 0xB8, n[0], n[1], n[2], n[3], 0x41, 0xB9, t.r9, 0, 0, 0, 0x48, 0x8B, 0x48, 0x08, 0x8B, 0x50, 0x10, 0xE8];
        if !is(at - 19, &before) { l.text(b": not the build it knows").say(); continue; }
        let mut was = 0u32;
        if VirtualProtect(at as *mut c_void, 5, 0x40, &mut was) == 0 { l.text(b": the code can't be changed").say(); continue; }
        let new = [0xB8u8, t.want as u8, (t.want >> 8) as u8, (t.want >> 16) as u8, (t.want >> 24) as u8]; // mov eax, want
        core::ptr::copy_nonoverlapping(new.as_ptr(), at as *mut u8, 5);
        let mut x = 0u32;
        VirtualProtect(at as *mut c_void, 5, was, &mut x);
        FlushInstructionCache(GetCurrentProcess(), at as *const c_void, 5);
        l.text(b": asked for ").num(t.want).text(b" places").say();
    }
}
static mut MODULE: *mut c_void = core::ptr::null_mut();
extern "C" fn unload() { STOP.store(true, Relaxed); }
extern "C" fn entry() {
    unsafe {
        unloadHandlerRegister(MODULE, unload);
        let base = BASE.load(Acquire);
        if base == 0 || getGameVersion() != 1794606036 { return; }
        let (mut most, mut wait) = ([0u32; 9], 0u32);
        let mut turns = 0u32;
        let (mut told_r, mut told_b) = (0u32, 0u32);
        loop {
            scriptWait(1000);
            if STOP.load(Relaxed) { return; }
            turns += 1;
            // What the scripts' store of loaded things holds, by kind: once a minute into the game, and again when it is 60 % and 85 % full, so that
            // whoever fills it can be found from a log. The spare store: the moment anything takes a place in it (it should never happen).
            if turns >= 60 {
                if let Some((all, used)) = fill(base + 0x9E24D78) {
                    let step = if used as u64 * 100 >= all as u64 * 85 { 3 } else if used as u64 * 100 >= all as u64 * 60 { 2 } else { 1 };
                    if step > told_r { told_r = step; kinds(base, ((base + 0x9E24D78) as *const usize).read_volatile(), b"resources"); }
                }
                if let Some((_, used)) = fill(base + 0x7BC4CE8) { if used > told_b { told_b = used + 40; kinds(base, ((base + 0x7BC4CE8) as *const usize).read_volatile(), b"spare"); } }
            }
            let mut full = false;
            for (t, m) in STORES.iter().zip(&mut most) { if let Some((all, used)) = fill(base + t.at) { *m = (*m).max(used); full |= used * 10 > all * 9 && used == *m && wait > 3; } }
            if wait == 0 || full {
                wait = 30;
                let mut l = Line::new().text(b"LegendaryRoom49");
                for (t, m) in STORES.iter().zip(&most) { if let Some((all, used)) = fill(base + t.at) { l = l.text(b" ").text(t.name).text(b" ").num(used).text(b"/").num(all).text(b" (").num(*m).text(b")"); } }
                if let Some((a, u)) = fill(base + OBJECTS) { l = l.text(b" objects ").num(u).text(b"/").num(a); }
                l.say();
            }
            wait -= 1;
        }
    }
}
#[no_mangle]
pub extern "system" fn DllMain(m: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
    unsafe { match reason { 1 => { MODULE = m; early(); scriptRegister(m, entry) } 0 => scriptUnregister(m), _ => {} } }
    1
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop { unsafe { scriptWait(60_000); } } }
#[no_mangle]
pub static _fltused: i32 = 0;

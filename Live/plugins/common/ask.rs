// The small lines at the lower right ("A  Sit down"), the same everywhere in the house: "I dont like that one cheap looking ui. The clean look like it's natural
// while playing the slots to be the same as playing tables, talking to guest and bartenders, in the gym" (the owner, 28 Dec 2026). Until then every "press A to ..."
// was a prompt of the game's own. The four calls below have the names and the meaning of the hook's; the lines go into a page of memory that all plugins of the house
// share, and one plugin (LegendaryAsk139) draws them, reads the pad and says which one was taken. So two plugins never write over each other.
#![allow(dead_code, non_snake_case)]
use core::{ffi::{c_char, c_void, CStr}, sync::atomic::{AtomicPtr, AtomicU32, AtomicU8, Ordering::*}};      // no library: some plugins are built without it
#[link(name = "kernel32")] extern "system" { fn CreateFileMappingA(h: isize, a: *const c_void, how: u32, hi: u32, lo: u32, name: *const c_char) -> isize; fn MapViewOfFile(h: isize, how: u32, hi: u32, lo: u32, n: usize) -> *mut c_void; fn GetTickCount() -> u32; fn GetCurrentProcessId() -> u32; }
pub const LINES: usize = 64; pub const LONG: usize = 96;
/// One line: 0 free, 1 being written, 2 there. `turn` tells one use of the place from the next, `alive` when its owner last asked for it, `hit` that it was taken, `spare[0]` how long a line without a button stands.
#[repr(C)] pub struct Line { pub state: AtomicU32, pub turn: AtomicU32, pub born: AtomicU32, pub alive: AtomicU32, pub key: AtomicU32, pub hit: AtomicU32, pub spare: [AtomicU32; 2], pub text: [AtomicU8; LONG] }
/// `tall`, `tall_at`: how high another list stands in the corner (a part of the screen's height, in millionths) and when it was drawn last: the lines stand above it.
#[repr(C)] pub struct Page { pub next: AtomicU32, pub tall: AtomicU32, pub tall_at: AtomicU32, pub spare: [AtomicU32; 13], pub lines: [Line; LINES] }
pub const A: u32 = 0; pub const X: u32 = 1; pub const Y: u32 = 2; pub const B: u32 = 3; /** no button: only said, for a while */ pub const SAY: u32 = 4;
pub fn ticks() -> u32 { unsafe { GetTickCount() } }
/// The page, the same one for every plugin of this game.
pub fn page() -> Option<&'static Page> {
    static AT: AtomicPtr<Page> = AtomicPtr::new(core::ptr::null_mut()); let mut p = AT.load(Acquire);
    if p.is_null() { let mut name = *b"Local\\LegendaryAsk139-0000000000\0"; let mut id = unsafe { GetCurrentProcessId() }; for i in (0..10).rev() { name[22 + i] = b'0' + (id % 10) as u8; id /= 10; } let n = core::mem::size_of::<Page>(); unsafe { let h = CreateFileMappingA(-1, core::ptr::null(), 4, 0, n as u32, name.as_ptr().cast()); if h == 0 { return None } p = MapViewOfFile(h, 0xF001F, 0, 0, n).cast(); } if p.is_null() { return None } AT.store(p, Release); }
    unsafe { p.as_ref() }
}
fn joaat(s: &str) -> u32 { let mut h = 0u32; for b in s.bytes() { h = h.wrapping_add(b.to_ascii_lowercase() as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; } h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15) }
fn key(control: u32) -> u32 { if control == joaat("INPUT_CONTEXT_X") { X } else if control == joaat("INPUT_CONTEXT_Y") { Y } else if control == joaat("INPUT_CONTEXT_B") { B } else { A } }
/// The line behind a number, if it is still the same one.
fn line(id: i32) -> Option<&'static Line> { if id <= 0 { return None } let (i, t) = ((id as usize - 1) % LINES, (id as u32 - 1) / LINES as u32); let l = &page()?.lines[i]; (l.state.load(Acquire) == 2 && l.turn.load(Acquire) & 0xFF_FFFF == t).then_some(l) }
fn put(text: *const c_char, button: u32, ms: u32) -> i32 { unsafe {
    if text.is_null() { return 0 } let Some(p) = page() else { return 0 }; let s = CStr::from_ptr(text).to_bytes(); if s.is_empty() { return 0 } let now = ticks();
    let free = p.lines.iter().position(|l| l.state.compare_exchange(0, 1, AcqRel, Acquire).is_ok()).or_else(|| p.lines.iter().position(|l| now.wrapping_sub(l.alive.load(Acquire)) > 120_000 && l.state.compare_exchange(2, 1, AcqRel, Acquire).is_ok())); let Some(i) = free else { return 0 }; let l = &p.lines[i];
    let turn = p.next.fetch_add(1, AcqRel).wrapping_add(1) & 0xFF_FFFF; l.turn.store(turn, Release); l.key.store(button, Release); l.spare[0].store(ms, Release); l.hit.store(0, Release); l.born.store(now, Release); l.alive.store(now, Release);
    let mut n = s.len().min(LONG - 1); while n > 0 && n < s.len() && s[n] & 0xC0 == 0x80 { n -= 1; } for (k, c) in l.text.iter().enumerate() { c.store(if k < n { s[k] } else { 0 }, Relaxed); } l.state.store(2, Release);
    (turn as i32) * LINES as i32 + i as i32 + 1
} }
/// A line on the button of `control`; its number, or 0.
pub unsafe fn hudPromptFor(text: *const c_char, control: u32) -> i32 { put(text, key(control), 0) }
/// Something that is only said ("This table is full"): it stands above the lines with buttons and goes by itself.
pub unsafe fn hudNotice(_kind: i32, text: *const c_char, seconds: f32) -> i32 { put(text, SAY, (seconds.clamp(0.5, 12.0) * 1000.0) as u32) }
pub unsafe fn hudPrompt(text: *const c_char) -> i32 { hudPromptFor(text, 0) }
/// Whether it was taken since the last time; asking also says that its owner still wants it.
pub unsafe fn hudPromptPressed(id: i32) -> i32 { line(id).map_or(0, |l| { l.alive.store(ticks(), Release); (l.hit.swap(0, AcqRel) != 0) as i32 }) }
pub unsafe fn hudPromptDelete(id: i32) { if let Some(l) = line(id) { l.state.store(0, Release); } }
/// Another list in the corner is this high now (a part of the screen's height, from its lower edge).
pub fn tall(h: f32) { if let Some(p) = page() { p.tall.store((h.clamp(0.0, 1.0) * 1e6) as u32, Release); p.tall_at.store(ticks(), Release); } }

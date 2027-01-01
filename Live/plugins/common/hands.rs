// Keyboard and mouse for the whole house. A tester without a controller (30 Dec 2026): "not really since there were like the controller buttons. Is it possible
// to create keybinds for pc?" Until then most places took some key or other, but the small lines in the corner named the controller's buttons only, and the lines
// one sits down with ("A  Sit down", the lifts too) heard the controller alone. Now there is ONE table of keys. LegendaryAsk139 keeps it in a page of memory that
// all plugins of the house share: which key is which button, what stands on the key, and whether he plays at the keyboard or with the controller at this moment.
// The table can be changed by the player: `LegendaryKeys.txt` beside the game (asks/src/file.rs writes and reads it).
#![allow(dead_code, non_snake_case)]
#[allow(unused_imports)] use core::{ffi::{c_char, c_void}, sync::atomic::{AtomicPtr, AtomicU32, AtomicU8, Ordering::*}};      // no library: some plugins are built without it
// ---- the buttons, as the controller's state has them; behind them the sticks and the triggers
pub const UP: u32 = 1; pub const DOWN: u32 = 2; pub const LEFT: u32 = 4; pub const RIGHT: u32 = 8; pub const VIEW: u32 = 0x20; pub const LOOK_BACK: u32 = 0x80;
pub const LB: u32 = 0x100; pub const RB: u32 = 0x200; pub const A: u32 = 0x1000; pub const B: u32 = 0x2000; pub const X: u32 = 0x4000; pub const Y: u32 = 0x8000;
pub const GO_LEFT: u32 = 0x1_0000; pub const GO_RIGHT: u32 = 0x2_0000; pub const GO_UP: u32 = 0x4_0000; pub const GO_DOWN: u32 = 0x8_0000;
pub const SEE_LEFT: u32 = 0x10_0000; pub const SEE_RIGHT: u32 = 0x20_0000; pub const SEE_UP: u32 = 0x40_0000; pub const SEE_DOWN: u32 = 0x80_0000;
pub const LT: u32 = 0x100_0000; pub const RT: u32 = 0x200_0000;
/// Only drawn: the mouse.
pub const MOUSE: u32 = 0x8000_0000;
pub const CROSS: u32 = UP | DOWN | LEFT | RIGHT; pub const WALK: u32 = GO_LEFT | GO_RIGHT | GO_UP | GO_DOWN;
/// One button: its name in the file, what it is, its keys (0: none) and what it does, for the file.
pub struct Button { pub name: &'static str, pub bit: u32, pub keys: [u8; 3], pub does: &'static str }
pub const N: usize = 22;
/// The table as it comes. E is what the game itself takes for "do that" at the keyboard, F gets into cars, WASD walks; so all of it lies under the left hand.
pub const TABLE: [Button; N] = [
    Button { name: "A", bit: A, keys: [0x45, 0x0D, 0], does: "sit down, play, place a chip, hit, spin, yes" },
    Button { name: "B", bit: B, keys: [0x08, 0, 0], does: "leave, back, no" },
    Button { name: "X", bit: X, keys: [0x58, 0, 0], does: "take a chip back, a second choice" },
    Button { name: "Y", bit: Y, keys: [0x46, 0x59, 0], does: "deal, spin the wheel, roll the dice, a third choice" },
    Button { name: "LB", bit: LB, keys: [0x51, 0x22, 0], does: "a smaller chip, less" },
    Button { name: "RB", bit: RB, keys: [0x52, 0x21, 0], does: "a bigger chip, more" },
    Button { name: "LT", bit: LT, keys: [0x5A, 0, 0], does: "hold to look closer at the cards, aim finely, brake" },
    Button { name: "RT", bit: RT, keys: [0x43, 0, 0], does: "gas" },
    Button { name: "Up", bit: UP, keys: [0x26, 0, 0], does: "choose" },
    Button { name: "Down", bit: DOWN, keys: [0x28, 0, 0], does: "choose" },
    Button { name: "Left", bit: LEFT, keys: [0x25, 0, 0], does: "choose" },
    Button { name: "Right", bit: RIGHT, keys: [0x27, 0, 0], does: "choose" },
    Button { name: "MoveUp", bit: GO_UP, keys: [0x57, 0, 0], does: "at a table: move your chip or your choice" },
    Button { name: "MoveDown", bit: GO_DOWN, keys: [0x53, 0, 0], does: "at a table: move your chip or your choice" },
    Button { name: "MoveLeft", bit: GO_LEFT, keys: [0x41, 0, 0], does: "at a table: move your chip or your choice" },
    Button { name: "MoveRight", bit: GO_RIGHT, keys: [0x44, 0, 0], does: "at a table: move your chip or your choice" },
    Button { name: "LookUp", bit: SEE_UP, keys: [0x49, 0, 0], does: "at a table: look round (the mouse does it too)" },
    Button { name: "LookDown", bit: SEE_DOWN, keys: [0x4B, 0, 0], does: "at a table: look round (the mouse does it too)" },
    Button { name: "LookLeft", bit: SEE_LEFT, keys: [0x4A, 0, 0], does: "at a table: look round (the mouse does it too)" },
    Button { name: "LookRight", bit: SEE_RIGHT, keys: [0x4C, 0, 0], does: "at a table: look round (the mouse does it too)" },
    Button { name: "LookBack", bit: LOOK_BACK, keys: [0x48, 0, 0], does: "at a table: look straight ahead again" },
    Button { name: "View", bit: VIEW, keys: [0x56, 0, 0], does: "leave an arcade machine" },
];
/// The space bar is an A as well for whoever sits or stands at a game; for whoever walks it stays what it is in the game (jumping).
pub const SPACE: u32 = 0x20;
/// The page. `alive`: when its owner was last here; `typed`: 1 while he plays at the keyboard; `keys`: the table as it is now, three keys a button.
#[repr(C)] pub struct Desk { pub alive: AtomicU32, pub typed: AtomicU32, pub turn: AtomicU32, pub spare: [AtomicU32; 13], pub keys: [[AtomicU8; 4]; N] }
#[cfg(not(test))] #[link(name = "kernel32")] extern "system" { fn CreateFileMappingA(h: isize, a: *const c_void, how: u32, hi: u32, lo: u32, name: *const c_char) -> isize; fn MapViewOfFile(h: isize, how: u32, hi: u32, lo: u32, n: usize) -> *mut c_void; fn GetCurrentProcessId() -> u32; }
/// The page, the same one for every plugin of this game.
#[cfg(not(test))]
pub fn desk() -> Option<&'static Desk> {
    static AT: AtomicPtr<Desk> = AtomicPtr::new(core::ptr::null_mut()); let mut p = AT.load(Acquire);
    if p.is_null() { let mut name = *b"Local\\LegendaryHands147-0000000000\0"; let mut id = unsafe { GetCurrentProcessId() }; for i in (0..10).rev() { name[24 + i] = b'0' + (id % 10) as u8; id /= 10; } let n = core::mem::size_of::<Desk>(); unsafe { let h = CreateFileMappingA(-1, core::ptr::null(), 4, 0, n as u32, name.as_ptr().cast()); if h == 0 { return None } p = MapViewOfFile(h, 0xF001F, 0, 0, n).cast(); } if p.is_null() { return None } AT.store(p, Release); }
    unsafe { p.as_ref() }
}
#[cfg(test)] pub fn desk() -> Option<&'static Desk> { None }
/// The keys of the button in this row: the player's, or the ones it comes with as long as nobody has laid the table.
pub fn keys(i: usize) -> [u8; 3] { match desk().filter(|d| d.turn.load(Acquire) != 0) { Some(d) => { let k = &d.keys[i]; [k[0].load(Relaxed), k[1].load(Relaxed), k[2].load(Relaxed)] } None => TABLE[i].keys } }
/// Which button a key is, for whoever walks about; 0: none.
pub fn button(code: u32) -> u32 { if code == 0 || code > 0xFE { return 0 } let mut b = 0; for i in 0..N { if keys(i).contains(&(code as u8)) { b |= TABLE[i].bit; } } b }
/// The same at a game, where the space bar is an A and the right mouse button looks closer, unless the player has given them another task.
pub fn at_game(code: u32) -> u32 { match button(code) { 0 if code == SPACE => A, 0 if code == 2 => LT, b => b } }
/// For a keyboard handler: keeps in `held` which buttons lie under the keys that are down.
pub fn press(held: &AtomicU32, code: u32, up: i32) { let b = at_game(code); if b == 0 { return } if up != 0 { held.fetch_and(!b, AcqRel); } else { held.fetch_or(b, AcqRel); } }
/// WASD chooses in a list the way the arrows do.
pub fn choosing(held: u32) -> u32 { held | if held & GO_UP != 0 { UP } else { 0 } | if held & GO_DOWN != 0 { DOWN } else { 0 } | if held & GO_LEFT != 0 { LEFT } else { 0 } | if held & GO_RIGHT != 0 { RIGHT } else { 0 } }
/// Does he play at the keyboard? What he touched last says it.
pub fn typing() -> bool { desk().is_some_and(|d| d.typed.load(Acquire) != 0) }
/// Is this a key somebody plays with? Not the buttons of a controller (they come as keys too), not the mouse's, not Alt, the Windows key, F1 to F24, the loudness.
pub fn is_play(code: u32) -> bool { matches!(code, 0x08 | 0x09 | 0x0D | 0x10 | 0x11 | 0x14 | 0x20..=0x28 | 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6F | 0xA0..=0xA3 | 0xBA..=0xC0 | 0xDB..=0xDE | 0xE2) }
/// Is the controller touched? Its buttons, a trigger, a stick well out of its middle.
pub fn is_pad(buttons: u16, left: u8, right: u8, sticks: [i16; 4]) -> bool { buttons != 0 || left > 40 || right > 40 || sticks.iter().any(|&v| v.unsigned_abs() > 11_500) }
// ---- what stands on a key
/// The keys with a word on them.
const WORDS: [(u8, &str); 45] = [(0x08, "Backspace"), (0x09, "Tab"), (0x0D, "Enter"), (0x10, "Shift"), (0x11, "Ctrl"), (0x12, "Alt"), (0x14, "Caps"), (0x20, "Space"), (0x21, "PageUp"), (0x22, "PageDown"), (0x23, "End"), (0x24, "Home"), (0x25, "Left"), (0x26, "Up"), (0x27, "Right"), (0x28, "Down"), (0x2D, "Insert"), (0x2E, "Delete"),
    (0x01, "Mouse1"), (0x02, "Mouse2"), (0x04, "Mouse3"), (0x05, "Mouse4"), (0x06, "Mouse5"), (0x6A, "Num*"), (0x6B, "Num+"), (0x6D, "Num-"), (0x6E, "Num."), (0x6F, "Num/"), (0xA0, "LShift"), (0xA1, "RShift"), (0xA2, "LCtrl"), (0xA3, "RCtrl"), (0xBA, ";"), (0xBB, "="), (0xBC, ","), (0xBD, "-"), (0xBE, "."), (0xBF, "/"), (0xC0, "`"), (0xDB, "["), (0xDC, "\\"), (0xDD, "]"), (0xDE, "'"), (0xE2, "<"), (0x13, "Pause")];
/// A word of at most 15 letters, with a zero behind it, as the drawing calls want it.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Word { pub s: [u8; 24], pub n: usize }
impl Word {
    pub const fn new() -> Word { Word { s: [0; 24], n: 0 } }
    pub fn add(&mut self, t: &[u8]) { for &c in t { if self.n < 23 { self.s[self.n] = c; self.n += 1; } } }
    pub fn as_str(&self) -> &str { core::str::from_utf8(&self.s[..self.n]).unwrap_or("") }
    pub fn as_ptr(&self) -> *const c_char { self.s.as_ptr().cast() }
}
/// What a key is called, in the file and on the key.
pub fn word(vk: u8) -> Word {
    let mut w = Word::new(); match vk { b'0'..=b'9' | b'A'..=b'Z' => w.add(&[vk]), 0x60..=0x69 => { w.add(b"Num"); w.add(&[vk - 0x60 + b'0']); } 0x70..=0x7B => { let n = vk - 0x6F; w.add(b"F"); if n > 9 { w.add(b"1"); } w.add(&[b'0' + n % 10]); } _ => for (k, t) in WORDS { if k == vk { w.add(t.as_bytes()); } } } w
}
/// The key with this name; 0: there is none.
pub fn named(s: &str) -> u8 { let s = s.trim(); if s.is_empty() { return 0 } for vk in 1..=0xFEu8 { let w = word(vk); if w.n > 0 && w.as_str().eq_ignore_ascii_case(s) { return vk } } match s { _ if s.eq_ignore_ascii_case("Return") => 0x0D, _ if s.eq_ignore_ascii_case("PgUp") => 0x21, _ if s.eq_ignore_ascii_case("PgDn") => 0x22, _ if s.eq_ignore_ascii_case("Spacebar") => 0x20, _ if s.eq_ignore_ascii_case("CapsLock") => 0x14, _ => 0 } }
/// The first key of a button (one bit).
pub fn first(bit: u32) -> u8 { (0..N).find(|&i| TABLE[i].bit == bit).map_or(0, |i| keys(i)[0]) }
/// The arms of a cross a mask has when its buttons still lie on the arrow keys: 1 up, 2 down, 4 left, 8 right; 0 when they do not.
pub fn arrows(mask: u32) -> u32 { if mask & !CROSS != 0 || mask == 0 { return 0 } for (b, k) in [(UP, 0x26u8), (DOWN, 0x28), (LEFT, 0x25), (RIGHT, 0x27)] { if mask & b != 0 && first(b) != k { return 0 } } mask }
/// What stands on the key of a button, or on one key for several of them ("WASD").
pub fn on_key(mask: u32) -> Word {
    let mut w = Word::new(); if mask & MOUSE != 0 { w.add(b"Mouse"); return w }
    for b in [GO_UP, GO_LEFT, GO_DOWN, GO_RIGHT, UP, LEFT, DOWN, RIGHT, SEE_UP, SEE_LEFT, SEE_DOWN, SEE_RIGHT, LB, RB, LT, RT, A, B, X, Y, VIEW, LOOK_BACK] { if mask & b != 0 { let t = word(first(b)); if w.n > 0 && t.n > 1 { w.add(b" "); } w.add(&t.s[..t.n]); } } w
}
/// What the keyboard holds, laid over the controller's state: the buttons, the triggers and both sticks. `held`: the buttons whose keys are down.
pub fn over(held: u32, buttons: &mut u16, left: &mut u8, right: &mut u8, sticks: &mut [i16; 4]) {
    *buttons |= (held & 0xF3FF) as u16; if held & LT != 0 { *left = 255; } if held & RT != 0 { *right = 255; }
    let mut push = |i: usize, less: u32, more: u32| { let v = (held & more != 0) as i32 - (held & less != 0) as i32; if v != 0 { sticks[i] = (v * 32767) as i16; } };
    push(0, GO_LEFT, GO_RIGHT); push(1, GO_DOWN, GO_UP); push(2, SEE_LEFT, SEE_RIGHT); push(3, SEE_DOWN, SEE_UP);
}

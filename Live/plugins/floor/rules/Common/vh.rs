//! The ViceHook 0.16 binding every gameplay plugin shares (built only for the DLL): the
//! imports, native calls, the wallet as a Bank, a TableHost for the casino tables,
//! menu input from the keyboard and the pad, the overlay panel and the DLL entry points.
//!
//! A plugin includes it as `#[cfg(not(test))] #[path = "../Common/vh.rs"] mod vh;`
//! and ends with `vicehook_plugin!(entry, unload);`.
#![allow(dead_code, non_snake_case)]

use crate::core_lib::*;
use crate::table::*;
use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};

#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    pub fn scriptRegister(module: *mut c_void, entry: extern "C" fn());
    pub fn scriptUnregister(module: *mut c_void);
    pub fn scriptWait(ms: u32);
    pub fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
    pub fn keyboardHandlerRegister(handler: KeyboardHandler);
    pub fn keyboardHandlerUnregister(handler: KeyboardHandler);
    pub fn blockGameInput(what: u32);
    pub fn getGameVersion() -> u32;
    pub fn getHookVersion() -> u32;
    pub fn getHookFeature(name: *const c_char) -> i32;
    pub fn logLine(line: *const c_char);
    pub fn nativeExists(id: u64) -> i32;
    pub fn nativeInit(id: u64);
    pub fn nativePush64(value: u64);
    pub fn nativeCall() -> *const u64;
    pub fn hudPrompt(text: *const c_char) -> i32;
    pub fn hudPromptPressed(handle: i32) -> i32;
    pub fn hudPromptDelete(handle: i32);
    pub fn hudNotice(kind: i32, text: *const c_char, seconds: f32) -> i32;
    pub fn drawRect(x: f32, y: f32, w: f32, h: f32, rgba: u32);
    pub fn drawText(text: *const c_char, x: f32, y: f32, size: f32, rgba: u32, align: i32);
    pub fn moneyGet(which: i32) -> i64;
    pub fn moneyAdd(which: i32, amount: i64) -> i32;
    pub fn holdGameSaves(ms: u32) -> u32;
    // Stand-in props (Common/props.rs). Checked with getHookFeature before use.
    pub fn spawnObject(model: u64, pos: Point, out: *mut [u64; 2]) -> i32;
    pub fn worldGetAll(kind: i32, out: *mut [u64; 2], cap: i32) -> i32;
}

// The marks file beside the plugin.
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, size: u32) -> u32;
    fn CreateFileW(name: *const u16, access: u32, share: u32, security: *mut c_void, disposition: u32, flags: u32,
                   template: *mut c_void) -> *mut c_void;
    fn ReadFile(file: *mut c_void, buf: *mut u8, n: u32, read: *mut u32, overlapped: *mut c_void) -> i32;
    fn CloseHandle(handle: *mut c_void) -> i32;
}

pub type KeyboardHandler = extern "C" fn(key: u32, repeats: u16, scan: u8, extended: i32, alt: i32, was_down: i32, is_up: i32);

pub const GAME_BUILD: u32 = 1794606036; // Xbox Series 1.0.2.1
pub const HOOK_MIN: u32 = 0x001000; // ViceHook 0.16.0
pub const VH_MONEY_WALLET: i32 = 0;
pub const VH_NOTICE_TOAST: i32 = 11;
pub const VH_BLOCK_KEYBOARD: u32 = 1;
pub const VH_BLOCK_PAD_NAV: u32 = 2;
/// The features every gameplay plugin needs, for getHookFeature.
pub const FEATURES: [&[u8]; 5] = [b"moneyGet\0", b"moneyAdd\0", b"holdGameSaves\0", b"hudPrompt\0", b"hudNotice\0"];

// NativeDB labels and ids from ViceHook's sdk/inc/natives.h (attribution in ../README.md).
// Only "verified" ones: IS_PED_DEAD_OR_DYING and IS_PED_IN_ANY_VEHICLE are only
// "corroborated", so a dead player or one in a car counts as having left the table.
pub const PLAYER_PED_ID: u64 = 0x6471F11FF69D8A77; // verified-medium
pub const GET_ENTITY_COORDS: u64 = 0x6C660BB25792A0F9; // verified-medium, as in Rotor20
pub const GET_GAME_TIMER: u64 = 0x582C0998B0981713; // verified-high
pub const NATIVES: [u64; 3] = [PLAYER_PED_ID, GET_ENTITY_COORDS, GET_GAME_TIMER];
pub const INVALID: Point = point(f32::NAN, f32::NAN, f32::NAN);

pub static mut MODULE: *mut c_void = core::ptr::null_mut();

// ---- Natives ---------------------------------------------------------------------

/// Only from the script fiber. Read the result before the next native.
pub unsafe fn send(id: u64, args: &[u64]) -> *const u64 {
    nativeInit(id);
    for &a in args { nativePush64(a); }
    nativeCall()
}
pub fn cells<const N: usize>(id: u64, args: &[u64]) -> Option<[u64; N]> {
    unsafe {
        let p = send(id, args);
        if p.is_null() { None } else { Some(p.cast::<[u64; N]>().read_unaligned()) }
    }
}
pub fn log(text: &[u8]) { let l = LogLine::from(text); unsafe { logLine(l.as_ptr().cast()); } }
pub fn wait(ms: u32) { unsafe { scriptWait(ms); } }
pub fn game_timer() -> u32 { cells::<1>(GET_GAME_TIMER, &[]).map_or(0, |[t]| t as u32) }
/// A seed that differs every session.
pub fn seed() -> u64 { (unsafe { core::arch::x86_64::_rdtsc() }) ^ game_timer() as u64 }

/// The player's position, or INVALID when the game gives none.
pub fn player_position() -> Point {
    let Some([a, b]) = cells::<2>(PLAYER_PED_ID, &[]) else { return INVALID };
    if a == 0 && b == 0 { return INVALID; }
    match cells::<2>(GET_ENTITY_COORDS, &[a, b, 0]) {
        Some(v) => { let p = unsafe { core::mem::transmute::<[u64; 2], Point>(v) }; if p.finite() { p } else { INVALID } }
        None => INVALID,
    }
}

/// Reads the file `name` from the plugin's own folder into `buf`: its length, or None
/// when there is no such file. A length of buf.len() means the file didn't fit.
pub fn read_beside(name: &[u8], buf: &mut [u8]) -> Option<usize> {
    const MAX_PATH: usize = 520;
    let mut path = [0u16; MAX_PATH + 64];
    unsafe {
        let n = GetModuleFileNameW(MODULE, path.as_mut_ptr(), MAX_PATH as u32) as usize;
        if n == 0 || n >= MAX_PATH { return None; }
        let dir = path[..n].iter().rposition(|&c| c == b'\\' as u16 || c == b'/' as u16)? + 1;
        if dir + name.len() + 1 > path.len() { return None; }
        for (i, &c) in name.iter().enumerate() { path[dir + i] = c as u16; }
        path[dir + name.len()] = 0;
        // GENERIC_READ, shared for reading and writing (an exporter may be replacing it), OPEN_EXISTING.
        let h = CreateFileW(path.as_ptr(), 0x8000_0000, 0x1 | 0x2, core::ptr::null_mut(), 3, 0x80, core::ptr::null_mut());
        if h as isize == -1 { return None; }
        let mut total = 0;
        while total < buf.len() {
            let mut got = 0u32;
            let want = (buf.len() - total).min(1 << 20) as u32;
            if ReadFile(h, buf.as_mut_ptr().add(total), want, &mut got, core::ptr::null_mut()) == 0 || got == 0 { break; }
            total += got as usize;
        }
        CloseHandle(h);
        Some(total)
    }
}

/// ViceHook offers this feature in this game (getHookFeature).
pub fn has_feature(name_nul: &[u8]) -> bool { unsafe { getHookFeature(name_nul.as_ptr().cast()) == 1 } }

// ---- Stand-in props ------------------------------------------------------------------

// From natives.h, all "corroborated" except GET_ENTITY_COORDS; ViceMenu spawns, freezes
// and deletes objects with them in game (its walk-on-water blocks).
pub const DOES_ENTITY_EXIST: u64 = 0xD1F0E9882BD42914;
pub const SET_ENTITY_HEADING: u64 = 0xBA3B9AE430D463F9;
pub const FREEZE_ENTITY_POSITION: u64 = 0x294E68AB82610485;
pub const PLACE_OBJECT_ON_GROUND_PROPERLY: u64 = 0x11DF055CA757AF15;
pub const DELETE_ENTITY: u64 = 0x42E65B68B32C7387;
pub const VH_WORLD_OBJECTS: i32 = 2;
/// Props need these; without them the games still run, with no stand-ins.
pub const PROP_FEATURES: [&[u8]; 2] = [b"spawnObject\0", b"worldGetAll\0"];
pub const PROP_NATIVES: [u64; 5] = [DOES_ENTITY_EXIST, SET_ENTITY_HEADING, FREEZE_ENTITY_POSITION, PLACE_OBJECT_ON_GROUND_PROPERLY, DELETE_ENTITY];

pub fn props_available() -> bool {
    PROP_FEATURES.iter().all(|f| has_feature(f)) && PROP_NATIVES.iter().all(|&n| unsafe { nativeExists(n) } != 0)
}

/// The game world for Common/props.rs. Only from the script fiber: a spawn waits a few frames.
pub struct ViceWorld;

const SWEEP_CAP: usize = 8192;
static mut SWEEP: [[u64; 2]; SWEEP_CAP] = [[0; 2]; SWEEP_CAP];

fn coords(e: [u64; 2]) -> Point {
    match cells::<2>(GET_ENTITY_COORDS, &[e[0], e[1], 0]) {
        Some(v) => unsafe { core::mem::transmute::<[u64; 2], Point>(v) },
        None => INVALID,
    }
}

impl crate::props::World for ViceWorld {
    fn spawn(&mut self, p: &crate::marks::Prop) -> Option<[u64; 2]> {
        let mut e = [0u64; 2];
        if unsafe { spawnObject(p.key, p.at, &mut e) } == 0 || e == [0, 0] { return None; }
        unsafe {
            // The game's headings are radians (ViceHook docs/PLUGINS.md, seen in game); the
            // marks file's are degrees, both counter-clockwise from north.
            send(SET_ENTITY_HEADING, &[e[0], e[1], crate::marks::heading_radians(p.heading).to_bits() as u64]);
            if p.ground { send(PLACE_OBJECT_ON_GROUND_PROPERLY, &[e[0], e[1], 0, 0]); }
            send(FREEZE_ENTITY_POSITION, &[e[0], e[1], 1]);
        }
        Some(e)
    }
    fn exists(&mut self, e: [u64; 2]) -> bool {
        cells::<1>(DOES_ENTITY_EXIST, &[e[0], e[1]]).map_or(false, |[r]| r & 0xFF != 0)
    }
    fn delete(&mut self, e: [u64; 2]) {
        // One cell: a pointer to the entity, as ViceMenu passes it.
        let mut e = e;
        unsafe { send(DELETE_ENTITY, &[core::ptr::addr_of_mut!(e) as u64]); }
    }
    fn sweep(&mut self, props: &[crate::marks::Prop]) -> usize {
        let all = unsafe { &mut *core::ptr::addr_of_mut!(SWEEP) };
        let n = unsafe { worldGetAll(VH_WORLD_OBJECTS, all.as_mut_ptr(), SWEEP_CAP as i32) };
        if n <= 0 { return 0; }
        let mut removed = 0;
        for &e in &all[..(n as usize).min(SWEEP_CAP)] {
            let q = coords(e);
            // Our props never move across the floor: the same spot to 3 cm is ours.
            if q.finite() && props.iter().any(|p| p.at.plan_d2(q) < 0.03 * 0.03 && (p.at.z - q.z).abs() < 3.) {
                self.delete(e);
                removed += 1;
            }
        }
        removed
    }
}

/// The game build, ViceHook version, natives and features this plugin needs. Logs why
/// not, as "<name> inactive: ...". Waits up to a minute for ViceHook to search the game.
pub fn ready(name: &[u8], features: &[&[u8]]) -> bool {
    unsafe {
        let mut l = LogLine::from(name);
        if getGameVersion() != GAME_BUILD || getHookVersion() < HOOK_MIN {
            l.text(b" inactive: needs game build 1.0.2.1 and ViceHook 0.16.0 or later");
            logLine(l.as_ptr().cast());
            return false;
        }
        if NATIVES.iter().any(|&n| nativeExists(n) == 0) {
            l.text(b" inactive: a required native is missing");
            logLine(l.as_ptr().cast());
            return false;
        }
        for _ in 0..60 {
            if features.iter().all(|f| getHookFeature(f.as_ptr().cast()) == 1) { return true; }
            scriptWait(1000);
        }
        l.text(b" inactive: not available in this game:");
        for f in features {
            if getHookFeature(f.as_ptr().cast()) != 1 { l.text(b" ").text(&f[..f.len() - 1]); }
        }
        logLine(l.as_ptr().cast());
        false
    }
}

// ---- The wallet ------------------------------------------------------------------

/// The character's cash, through moneyGet and moneyAdd. Script thread only.
pub struct Wallet;

impl Bank for Wallet {
    fn balance(&mut self) -> Option<i64> {
        let v = unsafe { moneyGet(VH_MONEY_WALLET) };
        if v < 0 { None } else { Some(v) }
    }
    fn take(&mut self, n: u32) -> bool { n == 0 || (n <= MOVE_MAX && unsafe { moneyAdd(VH_MONEY_WALLET, -(n as i64)) } != 0) }
    fn pay(&mut self, n: u32) -> bool { n == 0 || (n <= MOVE_MAX && unsafe { moneyAdd(VH_MONEY_WALLET, n as i64) } != 0) }
}

// ---- Menu input ------------------------------------------------------------------

// Keys and pad buttons arrive through the keyboard handler, on the script thread, and
// wait here for the next tick. A small ring: presses past 16 in one frame are dropped.
const QUEUE: usize = 16;
static NAV: [AtomicU8; QUEUE] = [const { AtomicU8::new(0) }; QUEUE];
static HEAD: AtomicU32 = AtomicU32::new(0);
static TAIL: AtomicU32 = AtomicU32::new(0);
/// The game menu key (Delete) went down since the last frame.
static MENU: AtomicBool = AtomicBool::new(false);
pub const VK_DELETE: u32 = 0x2E;

fn nav_code(n: Nav) -> u8 { n as u8 + 1 }
fn nav_from(c: u8) -> Option<Nav> {
    [Nav::Up, Nav::Down, Nav::Left, Nav::Right, Nav::Select, Nav::Back].get(c.wrapping_sub(1) as usize).copied()
}

/// The menu input for a key or pad button (virtual-key codes, VK_GAMEPAD_* for the pad).
pub fn nav_for_key(vk: u32) -> Option<Nav> {
    match vk {
        0x26 | 0x57 | 0xCB => Some(Nav::Up),      // Up, W, pad d-pad up
        0x28 | 0x53 | 0xCC => Some(Nav::Down),    // Down, S, d-pad down
        0x25 | 0x41 | 0xCD => Some(Nav::Left),    // Left, A, d-pad left
        0x27 | 0x44 | 0xCE => Some(Nav::Right),   // Right, D, d-pad right
        0x0D | 0x20 | 0x45 | 0xC3 => Some(Nav::Select), // Enter, Space, E, pad A
        0x08 | 0x1B | 0xC4 => Some(Nav::Back),    // Backspace, Esc, pad B
        _ => None,
    }
}

pub extern "C" fn on_key(vk: u32, _: u16, _: u8, _: i32, _: i32, was_down: i32, is_up: i32) {
    if is_up != 0 { return; }
    if vk == VK_DELETE {
        if was_down == 0 { MENU.store(true, Ordering::Release); }
        return;
    }
    let Some(n) = nav_for_key(vk) else { return };
    // Held arrows repeat; held Select and Back don't.
    if was_down != 0 && matches!(n, Nav::Select | Nav::Back) { return; }
    let t = TAIL.load(Ordering::Relaxed);
    if t.wrapping_sub(HEAD.load(Ordering::Acquire)) as usize >= QUEUE { return; }
    NAV[t as usize % QUEUE].store(nav_code(n), Ordering::Relaxed);
    TAIL.store(t.wrapping_add(1), Ordering::Release);
}

fn next_nav() -> Option<Nav> {
    let h = HEAD.load(Ordering::Relaxed);
    if h == TAIL.load(Ordering::Acquire) { return None; }
    let n = nav_from(NAV[h as usize % QUEUE].load(Ordering::Relaxed));
    HEAD.store(h.wrapping_add(1), Ordering::Release);
    n
}

// ---- The table host ----------------------------------------------------------------

/// After the seat prompt is pressed, Select is ignored this long: its own E or A press
/// may reach the keyboard handler a frame later.
const SEAT_QUIET_MS: u32 = 300;

pub struct ViceHost { pub wallet: Wallet, offer: i32, quiet_until: Option<u32>, now: u32 }

impl ViceHost {
    pub const fn new() -> Self { ViceHost { wallet: Wallet, offer: 0, quiet_until: None, now: 0 } }
    pub fn start_input(&mut self) { unsafe { keyboardHandlerRegister(on_key); } }
    pub fn stop(&mut self) {
        if self.offer != 0 { unsafe { hudPromptDelete(self.offer); } self.offer = 0; }
        unsafe { keyboardHandlerUnregister(on_key); }
    }
}

impl Bank for ViceHost {
    fn balance(&mut self) -> Option<i64> { self.wallet.balance() }
    fn take(&mut self, n: u32) -> bool { self.wallet.take(n) }
    fn pay(&mut self, n: u32) -> bool { self.wallet.pay(n) }
}

impl TableHost for ViceHost {
    fn now_ms(&mut self) -> u32 { self.now = game_timer(); self.now }
    fn log(&mut self, line: &LogLine) { unsafe { logLine(line.as_ptr().cast()); } }
    fn notice(&mut self, line: &LogLine) { unsafe { hudNotice(VH_NOTICE_TOAST, line.as_ptr().cast(), 4.0); } }
    fn offer(&mut self, label: Option<&LogLine>) {
        if self.offer != 0 { unsafe { hudPromptDelete(self.offer); } self.offer = 0; }
        if let Some(l) = label { self.offer = unsafe { hudPrompt(l.as_ptr().cast()) }; }
    }
    fn offer_taken(&mut self) -> bool {
        let hit = self.offer != 0 && unsafe { hudPromptPressed(self.offer) } != 0;
        if hit { self.quiet_until = Some(self.now.wrapping_add(SEAT_QUIET_MS)); }
        hit
    }
    fn nav(&mut self) -> Option<Nav> {
        loop {
            let n = next_nav()?;
            if let Some(q) = self.quiet_until {
                if (q.wrapping_sub(self.now) as i32) > 0 { if n == Nav::Select { continue; } } else { self.quiet_until = None; }
            }
            return Some(n);
        }
    }
    fn seat_lock(&mut self) { unsafe { blockGameInput(VH_BLOCK_KEYBOARD | VH_BLOCK_PAD_NAV); } }
    fn hold_saves(&mut self) { unsafe { holdGameSaves(500); } }
    fn draw(&mut self, p: &Panel) { draw_panel(p); }
    fn menu_pressed(&mut self) -> bool { MENU.swap(false, Ordering::AcqRel) }
}

// ---- The panel ---------------------------------------------------------------------

const IVORY: u32 = 0xF4EBD6FF;
const GOLD: u32 = 0xD9B45AFF;
const MUTED: u32 = 0xA9B4B4FF;
const ALERT: u32 = 0xFF8A7AFF;
const SHADE: u32 = 0x0B1418D2;
const HIGHLIGHT: u32 = 0xD9B45A40;
const HINT: &[u8] = b"Up/Down choose   Left/Right chips   A/Enter select   B/Back leave\0";

/// The menu, on the left of the screen: title, table, rows, message, cash and keys.
pub fn draw_panel(p: &Panel) {
    const LINE: f32 = 0.03;
    const GAP: f32 = 0.012;
    const SIZE: f32 = 0.024;
    const W: f32 = 0.36;
    const X: f32 = 0.025;
    const TOP: f32 = 0.2;
    let lines = p.lines.as_slice();
    let message = p.message.len() > 0;
    let n = 1 + lines.len() + p.n_rows + message as usize + 2;
    let h = 0.02 + LINE * n as f32 + 2. * GAP;
    let text = |s: *const u8, y: f32, size: f32, colour: u32| unsafe { drawText(s.cast(), X + 0.016, y, size, colour, 0) };
    unsafe {
        drawRect(X, TOP, W, h, SHADE);
        drawRect(X, TOP, 0.004, h, GOLD); // brushed-gold edge
    }
    let mut y = TOP + 0.01;
    text(p.title.as_ptr(), y, SIZE, GOLD);
    y += LINE;
    for l in lines { text(l.as_ptr(), y, SIZE, IVORY); y += LINE; }
    y += GAP;
    for i in 0..p.n_rows {
        let on = p.cursor == Some(i);
        if on { unsafe { drawRect(X + 0.008, y - 0.002, W - 0.016, LINE, HIGHLIGHT); } }
        let mark: &[u8] = if i == 0 && p.more_above { "\u{25B2}\0".as_bytes() }
            else if i + 1 == p.n_rows && p.more_below { "\u{25BC}\0".as_bytes() } else { b"\0" };
        unsafe { drawText(mark.as_ptr().cast(), X + W - 0.022, y, SIZE * 0.8, MUTED, 0); }
        text(p.rows[i].as_ptr(), y, SIZE, if on { GOLD } else { IVORY });
        y += LINE;
    }
    y += GAP;
    if message { text(p.message.as_ptr(), y, SIZE, ALERT); y += LINE; }
    text(p.footer.as_ptr(), y, SIZE, IVORY);
    y += LINE;
    text(HINT.as_ptr(), y, SIZE * 0.75, MUTED);
}

// ---- Entry points --------------------------------------------------------------------

/// DllMain, the panic handler and _fltused for a plugin with script `entry` and reload
/// handler `unload`.
#[macro_export]
macro_rules! vicehook_plugin {
    ($entry:path, $unload:path) => {
        extern "C" fn __vh_entry() {
            unsafe { $crate::vh::unloadHandlerRegister($crate::vh::MODULE, $unload); }
            $entry();
        }
        #[no_mangle]
        pub extern "system" fn DllMain(module: *mut core::ffi::c_void, reason: u32, _: *mut core::ffi::c_void) -> i32 {
            unsafe {
                match reason {
                    1 => { $crate::vh::MODULE = module; $crate::vh::scriptRegister(module, __vh_entry) }
                    0 => $crate::vh::scriptUnregister(module),
                    _ => {}
                }
            }
            1
        }
        #[panic_handler]
        fn panic(_: &core::panic::PanicInfo) -> ! { loop { $crate::vh::wait(60_000); } }
        #[no_mangle]
        pub static _fltused: i32 = 0;
    };
}

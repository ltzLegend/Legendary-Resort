//! Legendary Resort gameplay toolkit: the basics every table and controller shares.
//! Plain no_std code with no heap. A plugin includes it as
//! `#[path="../Common/core.rs"] mod core_lib;` (the other Common modules expect that name).
#![allow(dead_code)]

// ---- Random numbers --------------------------------------------------------

/// PCG32 (O'Neill, XSH-RR). Seeded and reproducible, so a test or a replay can
/// repeat a shoe exactly. Not for anything that needs to resist prediction.
#[derive(Clone, Debug, PartialEq)]
pub struct Rng { state: u64, inc: u64 }

impl Rng {
    pub const fn new(seed: u64, stream: u64) -> Self {
        let mut r = Rng { state: 0, inc: (stream << 1) | 1 };
        r.state = r.state.wrapping_mul(6364136223846793005).wrapping_add(r.inc);
        r.state = r.state.wrapping_add(seed);
        r.state = r.state.wrapping_mul(6364136223846793005).wrapping_add(r.inc);
        r
    }
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6364136223846793005).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        xorshifted.rotate_right((old >> 59) as u32)
    }
    /// A uniform value in 0..n. Rejection sampling removes the modulo bias.
    /// n must be at least 1.
    pub fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "below(0)");
        let threshold = n.wrapping_neg() % n;
        loop {
            let r = self.next_u32();
            if r >= threshold { return r % n; }
        }
    }
    /// Fisher-Yates, in place.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        let mut i = items.len();
        while i > 1 {
            let j = self.below(i as u32) as usize;
            i -= 1;
            items.swap(i, j);
        }
    }
}

// ---- Money -----------------------------------------------------------------

/// Where stakes come from and winnings go. In the game this is the character's
/// wallet through ViceHook's moneyGet and moneyAdd; offline it is a ChipBank.
/// A take or pay that returns false must have changed nothing.
pub trait Bank {
    /// The balance now, or None when it can't be read.
    fn balance(&mut self) -> Option<i64>;
    fn take(&mut self, amount: u32) -> bool;
    fn pay(&mut self, amount: u32) -> bool;
}

/// The most a single take or pay may move: ViceHook's moneyAdd accepts 1 to 999,999,999.
pub const MOVE_MAX: u32 = 999_999_999;

/// An in-memory bank for tests and offline play.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipBank { pub chips: i64 }

impl ChipBank {
    pub const fn new(chips: i64) -> Self { ChipBank { chips } }
}
impl Bank for ChipBank {
    fn balance(&mut self) -> Option<i64> { Some(self.chips) }
    fn take(&mut self, amount: u32) -> bool {
        if amount > MOVE_MAX || (amount as i64) > self.chips { return false; }
        self.chips -= amount as i64;
        true
    }
    fn pay(&mut self, amount: u32) -> bool {
        if amount > MOVE_MAX { return false; }
        match self.chips.checked_add(amount as i64) {
            Some(n) => { self.chips = n; true }
            None => false,
        }
    }
}

// ---- Time ------------------------------------------------------------------

/// Milliseconds since the first sample, from GET_GAME_TIMER readings. Survives the
/// 32-bit timer wrapping. A reading that jumps backwards (a reload or a rewound
/// timer) adds nothing. Same rule as Clock::sample in Rotor20/rotor.rs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GameClock { last: Option<u32>, total: u64 }

impl GameClock {
    pub fn sample(&mut self, now: u32) -> u64 {
        if let Some(last) = self.last {
            let elapsed = now.wrapping_sub(last);
            if elapsed <= i32::MAX as u32 { self.total += elapsed as u64; }
        }
        self.last = Some(now);
        self.total
    }
    pub fn total(&self) -> u64 { self.total }
}

// ---- Text ------------------------------------------------------------------

/// A fixed buffer for one line of UTF-8 text, always zero-terminated, for logLine,
/// drawText and the HUD calls. Text past 191 bytes is dropped.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LogLine { b: [u8; 192], n: usize }

impl core::fmt::Debug for LogLine {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match core::str::from_utf8(self.bytes()) { Ok(s) => write!(f, "{s:?}"), Err(_) => write!(f, "{:?}", self.bytes()) }
    }
}

impl LogLine {
    pub const CAP: usize = 191;
    pub const fn new() -> Self { LogLine { b: [0; 192], n: 0 } }
    pub fn from(s: &[u8]) -> Self { let mut l = Self::new(); l.text(s); l }
    pub fn clear(&mut self) { self.b = [0; 192]; self.n = 0; }
    pub fn text(&mut self, s: &[u8]) -> &mut Self {
        for &x in s {
            if x == 0 { continue; }
            if self.n >= Self::CAP { break; }
            self.b[self.n] = x;
            self.n += 1;
        }
        self
    }
    pub fn int(&mut self, v: i64) -> &mut Self {
        let mut digits = [0u8; 20];
        let mut n = 0;
        let mut u = v.unsigned_abs();
        loop {
            digits[n] = b'0' + (u % 10) as u8;
            n += 1;
            u /= 10;
            if u == 0 { break; }
        }
        if v < 0 { self.text(b"-"); }
        while n > 0 { n -= 1; self.text(&digits[n..n + 1]); }
        self
    }
    /// A value with two decimals, for positions in metres: -51.456 gives "-51.46".
    pub fn centi(&mut self, v: f32) -> &mut Self {
        if !v.is_finite() || v.abs() >= 1.0e9 { return self.text(b"invalid"); }
        let c = (v.abs() as f64 * 100.0 + 0.5) as i64;
        if v < 0. && c != 0 { self.text(b"-"); }
        self.int(c / 100).text(b".");
        let f = c % 100;
        self.text(&[b'0' + (f / 10) as u8, b'0' + (f % 10) as u8])
    }
    /// Whole dollars with thousands separators: 12500 gives "$12,500".
    pub fn dollars(&mut self, v: i64) -> &mut Self {
        if v < 0 { self.text(b"-"); }
        self.text(b"$");
        let u = v.unsigned_abs();
        let mut groups = [0u16; 7];
        let mut n = 0;
        let mut r = u;
        loop {
            groups[n] = (r % 1000) as u16;
            n += 1;
            r /= 1000;
            if r == 0 { break; }
        }
        n -= 1;
        self.int(groups[n] as i64);
        while n > 0 {
            n -= 1;
            let g = groups[n];
            self.text(&[b',', b'0' + (g / 100) as u8, b'0' + (g / 10 % 10) as u8, b'0' + (g % 10) as u8]);
        }
        self
    }
    pub fn bytes(&self) -> &[u8] { &self.b[..self.n] }
    pub fn len(&self) -> usize { self.n }
    /// Zero-terminated, for C APIs.
    pub fn as_ptr(&self) -> *const u8 { self.b.as_ptr() }
}

// ---- Hashes ----------------------------------------------------------------

/// The game's lowercase Jenkins one-at-a-time hash ("joaat"), as ViceHook computes
/// it (src/console.cpp): control actions, labels and model names.
pub const fn joaat(s: &[u8]) -> u32 {
    let mut h: u32 = 0;
    let mut i = 0;
    while i < s.len() {
        h = h.wrapping_add(s[i].to_ascii_lowercase() as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h = h.wrapping_add(h << 15);
    h
}

// ---- Coordinates -----------------------------------------------------------

/// A world position in metres, laid out as the game's Vector3 (16 bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

pub const fn point(x: f32, y: f32, z: f32) -> Point { Point { x, y, z, w: 0. } }

impl Point {
    pub fn finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
    pub fn d2(self, o: Point) -> f32 {
        let (x, y, z) = (self.x - o.x, self.y - o.y, self.z - o.z);
        x * x + y * y + z * z
    }
    pub fn plan_d2(self, o: Point) -> f32 {
        let (x, y) = (self.x - o.x, self.y - o.y);
        x * x + y * y
    }
}

/// Resort site coordinates to world coordinates. Site x runs east along the resort,
/// d toward the pool; z is height above site grade, which sits 2 m above world zero.
/// Same transform as at() in Lights20/lights.rs. For absolute elevations, such as the
/// casino floor at 7.03 m, pass z = elevation - 2.
pub const fn site_to_world(x: f32, d: f32, z: f32) -> Point {
    let (c, s) = (0.9396926, 0.34202015);
    point(-116.05 + c * x - s * d, 3119.125 - s * x - c * d, 2.0 + z)
}

#[cfg(test)]
#[path = "core_tests.rs"]
mod tests;

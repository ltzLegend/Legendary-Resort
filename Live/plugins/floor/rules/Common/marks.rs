//! The casino's markers, read at run time from LegendaryCasino.marks: where each table
//! and slot bank is, which game it runs, its offer area, and the stand-in props to put
//! in the world. The file is written by marks_export.py from a Blender scene; the rules
//! for placing markers are in source/Design/Casino-Floor-01/MARKERS.md.
//!
//! No heap: fixed arrays, filled in place. A line that can't be read is skipped and
//! counted, with the first one's number, so the plugin can say where to look. Mark
//! lines (the dealer, cards, seats) are counted only: nothing uses them yet.
use crate::core_lib::*;
use crate::sites::{Kind, GUEST_OFFSET_D, OFFER_RADIUS, SLOT_OFFER_RADIUS};

pub const MAX_SITES: usize = 48;
pub const MAX_MACHINES: usize = 8;
pub const MAX_PROPS: usize = 256;
pub const ID_LEN: usize = 24;

/// A game or model name from the file: lowercase letters, digits and _.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id { b: [u8; ID_LEN], n: u8 }

impl Id {
    pub const EMPTY: Id = Id { b: [0; ID_LEN], n: 0 };
    pub fn new(s: &[u8]) -> Option<Id> {
        if s.len() > ID_LEN || !s.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_') { return None; }
        let mut id = Id::EMPTY;
        id.b[..s.len()].copy_from_slice(s);
        id.n = s.len() as u8;
        Some(id)
    }
    pub fn bytes(&self) -> &[u8] { &self.b[..self.n as usize] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit { Main, High }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Machine { pub game: Id, pub limit: Limit, pub at: Point, pub heading: f32 }

/// One site: its kind and game, where it is (world), and where it offers a seat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub kind: Kind,
    pub game: Id,
    pub limit: Option<Limit>,
    pub at: Point,
    pub heading: f32,
    pub offer: Point,
    pub radius: f32,
    pub machines: [Machine; MAX_MACHINES],
    pub n_machines: usize,
    pub marks: u16,
}

/// A stand-in to spawn: one of the game's own models, by its 64-bit key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop { pub key: u64, pub at: Point, pub heading: f32, pub ground: bool }

const NO_MACHINE: Machine = Machine { game: Id::EMPTY, limit: Limit::Main, at: point(0., 0., 0.), heading: 0. };
const NO_SITE: Site = Site {
    kind: Kind::Blackjack, game: Id::EMPTY, limit: None, at: point(0., 0., 0.), heading: 0., offer: point(0., 0., 0.),
    radius: 0., machines: [NO_MACHINE; MAX_MACHINES], n_machines: 0, marks: 0,
};
const NO_PROP: Prop = Prop { key: 0, at: point(0., 0., 0.), heading: 0., ground: false };

pub struct Marks {
    pub sites: [Site; MAX_SITES],
    pub n: usize,
    pub props: [Prop; MAX_PROPS],
    pub np: usize,
    /// Lines that couldn't be read, and the first one's number.
    pub bad: u32,
    pub first_bad: u32,
    /// Sites, machines or props past the arrays' room.
    pub dropped: u32,
}

impl Marks {
    pub const EMPTY: Marks = Marks { sites: [NO_SITE; MAX_SITES], n: 0, props: [NO_PROP; MAX_PROPS], np: 0, bad: 0, first_bad: 0, dropped: 0 };

    pub fn sites(&self) -> &[Site] { &self.sites[..self.n] }
    pub fn props(&self) -> &[Prop] { &self.props[..self.np] }

    /// Reads a marks file into self, replacing what was there.
    pub fn parse(&mut self, text: &[u8]) {
        self.n = 0;
        self.np = 0;
        self.bad = 0;
        self.first_bad = 0;
        self.dropped = 0;
        // Offer, machine and mark lines belong to the last site. Under a site that was
        // skipped (unreadable, or no room) they are skipped too; before any site they're bad.
        let (mut in_site, mut skipping) = (false, false);
        let mut versioned = false;
        for (no, raw) in text.split(|&c| c == b'\n').enumerate() {
            let line = raw.split(|&c| c == b'#').next().unwrap_or(&[]);
            let mut t: [&[u8]; 12] = [&[]; 12];
            let mut k = 0;
            for word in line.split(|c| c.is_ascii_whitespace()).filter(|w| !w.is_empty()) {
                if k == t.len() { k += 1; break; }
                t[k] = word;
                k += 1;
            }
            if k == 0 { continue; }
            let ok = match t[0] {
                b"version" => { versioned = k == 2 && t[1] == b"1"; versioned }
                _ if !versioned => false,
                b"site" => {
                    let r = self.site(&t[..k]);
                    in_site = r == Some(true);
                    skipping = !in_site;
                    if r == Some(false) { self.dropped += 1; }
                    r.is_some()
                }
                b"offer" | b"machine" | b"mark" if !in_site => skipping,
                b"offer" if k == 5 => match floats::<4>(&t[1..5]) {
                    Some([x, y, z, r]) if r > 0. => {
                        let s = &mut self.sites[self.n - 1];
                        s.offer = point(x, y, z);
                        s.radius = r;
                        true
                    }
                    _ => false,
                },
                b"machine" if k == 7 => self.machine(&t[..k]),
                b"mark" if (k == 6 || k == 10) && floats::<4>(&t[2..6]).is_some() => {
                    let s = &mut self.sites[self.n - 1];
                    s.marks = s.marks.saturating_add(1);
                    true
                }
                b"prop" if k == 6 || (k == 7 && t[6] == b"ground") => self.prop(&t[..k]),
                _ => false,
            };
            if !ok {
                self.bad += 1;
                if self.first_bad == 0 { self.first_bad = no as u32 + 1; }
            }
        }
    }

    /// Some(true): added; Some(false): no room; None: not a site line.
    fn site(&mut self, t: &[&[u8]]) -> Option<bool> {
        if t.len() != 8 { return None; }
        let kind = kind_of(t[1])?;
        let game = if t[2] == b"-" { Id::EMPTY } else { Id::new(t[2])? };
        let limit = match t[3] { b"-" => None, b"main" => Some(Limit::Main), b"high" => Some(Limit::High), _ => return None };
        let [x, y, z, h] = floats::<4>(&t[4..8])?;
        if self.n == MAX_SITES { return Some(false); }
        let at = point(x, y, z);
        // The plugin's default offer (Common/sites.rs): a slot bank offers from its centre,
        // a table a metre toward its guests. An offer line replaces it.
        let (offer, radius) = if kind == Kind::Slots {
            (at, SLOT_OFFER_RADIUS)
        } else {
            let (s, c) = sin_cos_deg(h);
            (point(x - GUEST_OFFSET_D * s, y + GUEST_OFFSET_D * c, z), OFFER_RADIUS)
        };
        self.sites[self.n] = Site { kind, game, limit, at, heading: h, offer, radius, ..NO_SITE };
        self.n += 1;
        Some(true)
    }

    fn machine(&mut self, t: &[&[u8]]) -> bool {
        let s = &mut self.sites[self.n - 1];
        let (Some(game), Some([x, y, z, h])) = (Id::new(t[1]), floats::<4>(&t[3..7])) else { return false };
        let limit = match t[2] { b"main" => Limit::Main, b"high" => Limit::High, _ => return false };
        if s.kind != Kind::Slots { return false; }
        if s.n_machines == MAX_MACHINES { self.dropped += 1; return true; }
        s.machines[s.n_machines] = Machine { game, limit, at: point(x, y, z), heading: h };
        s.n_machines += 1;
        true
    }

    fn prop(&mut self, t: &[&[u8]]) -> bool {
        let Some(name) = Id::new(t[1]) else { return false };
        let Some([x, y, z, h]) = floats::<4>(&t[2..6]) else { return false };
        if self.np == MAX_PROPS { self.dropped += 1; return true; }
        self.props[self.np] = Prop { key: model_key(name.bytes()), at: point(x, y, z), heading: h, ground: t.len() == 7 };
        self.np += 1;
        true
    }

    /// The middle of the props, and how far the furthest is from it (plan distance).
    pub fn props_centre(&self) -> Option<(Point, f32)> {
        let p = self.props();
        if p.is_empty() { return None; }
        let n = p.len() as f32;
        let c = point(p.iter().map(|q| q.at.x).sum::<f32>() / n, p.iter().map(|q| q.at.y).sum::<f32>() / n,
                      p.iter().map(|q| q.at.z).sum::<f32>() / n);
        let r2 = p.iter().map(|q| q.at.plan_d2(c)).fold(0., f32::max);
        Some((c, sqrt(r2)))
    }
}

pub fn kind_of(s: &[u8]) -> Option<Kind> {
    Some(match s {
        b"blackjack" => Kind::Blackjack,
        b"baccarat" => Kind::Baccarat,
        b"roulette" => Kind::Roulette,
        b"craps" => Kind::Craps,
        b"uth" => Kind::Uth,
        b"holdem" => Kind::Holdem,
        b"slots" => Kind::Slots,
        _ => return None,
    })
}

fn floats<const N: usize>(t: &[&[u8]]) -> Option<[f32; N]> {
    let mut out = [0.; N];
    for i in 0..N { out[i] = number(t.get(i)?)?; }
    Some(out)
}

/// A decimal number as the exporter writes it: [-]digits[.digits].
pub fn number(s: &[u8]) -> Option<f32> {
    let (neg, s) = match s.first() { Some(b'-') => (true, &s[1..]), Some(b'+') => (false, &s[1..]), _ => (false, s) };
    let mut v = 0f64;
    let mut scale = 1f64;
    let (mut digits, mut dot) = (0, false);
    for &c in s {
        match c {
            b'0'..=b'9' => {
                if dot { scale /= 10.; v += (c - b'0') as f64 * scale; } else { v = v * 10. + (c - b'0') as f64; }
                digits += 1;
            }
            b'.' if !dot => dot = true,
            _ => return None,
        }
    }
    if digits == 0 || digits > 15 { return None; }
    Some(if neg { -v as f32 } else { v as f32 })
}

/// sin and cos of an angle in degrees (no_std has neither); within 2e-5.
/// A heading in degrees, as the marks file gives it, in the game's radians, within -pi..pi.
/// Both turn counter-clockwise from north (ViceHook docs/PLUGINS.md: the game's are radians).
pub fn heading_radians(deg: f32) -> f32 {
    let mut d = deg % 360.;
    if d > 180. { d -= 360.; } else if d < -180. { d += 360.; }
    d * (core::f32::consts::PI / 180.)
}

pub fn sin_cos_deg(d: f32) -> (f32, f32) {
    fn sin_q(x: f32) -> f32 {
        // x in [-pi/2, pi/2]
        let x2 = x * x;
        x * (1. - x2 / 6. * (1. - x2 / 20. * (1. - x2 / 42. * (1. - x2 / 72.))))
    }
    fn sin_deg(d: f32) -> f32 {
        let mut a = d % 360.;
        if a > 180. { a -= 360.; }
        if a < -180. { a += 360.; }
        // Fold into [-90, 90]: sin(180 - a) = sin(a).
        if a > 90. { a = 180. - a; }
        if a < -90. { a = -180. - a; }
        sin_q(a * (core::f32::consts::PI / 180.))
    }
    (sin_deg(d), sin_deg(d + 90.))
}

fn sqrt(x: f32) -> f32 {
    if x <= 0. { return 0.; }
    let mut r = if x > 1. { x } else { 1. };
    for _ in 0..30 { r = 0.5 * (r + x / r); }
    r
}

/// The game's 64-bit model key for a model name: the low 64 bits of MurmurHash3
/// x64_128 of the lowercase name (as ViceHook's spawn list says).
pub fn model_key(name: &[u8]) -> u64 {
    const C1: u64 = 0x87C3_7B91_1142_53D5;
    const C2: u64 = 0x4CF5_AD43_2745_937F;
    fn fmix(mut k: u64) -> u64 {
        k ^= k >> 33;
        k = k.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        k ^= k >> 33;
        k = k.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
        k ^ (k >> 33)
    }
    let word = |b: &[u8]| { let mut w = 0u64; for (i, &c) in b.iter().enumerate() { w |= (c.to_ascii_lowercase() as u64) << (8 * i); } w };
    let (mut h1, mut h2) = (0u64, 0u64);
    let blocks = name.len() / 16;
    for i in 0..blocks {
        let k1 = word(&name[16 * i..16 * i + 8]);
        let k2 = word(&name[16 * i + 8..16 * i + 16]);
        h1 ^= k1.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
        h1 = h1.rotate_left(27).wrapping_add(h2).wrapping_mul(5).wrapping_add(0x52DC_E729);
        h2 ^= k2.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
        h2 = h2.rotate_left(31).wrapping_add(h1).wrapping_mul(5).wrapping_add(0x3849_5AB5);
    }
    let tail = &name[16 * blocks..];
    if tail.len() > 8 { h2 ^= word(&tail[8..]).wrapping_mul(C2).rotate_left(33).wrapping_mul(C1); }
    if !tail.is_empty() { h1 ^= word(&tail[..tail.len().min(8)]).wrapping_mul(C1).rotate_left(31).wrapping_mul(C2); }
    h1 ^= name.len() as u64;
    h2 ^= name.len() as u64;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = fmix(h1);
    h2 = fmix(h2);
    h1.wrapping_add(h2)
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;

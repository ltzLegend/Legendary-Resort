//! Where the casino's tables are, and when the player is at one.
//!
//! SITES lists every table of the live Resort 34 floor, from
//! Design/Casino-Floor-01/floor.py schedule(). Casino/test_sites.py reads this file and
//! checks every line against that schedule, so keep the `site(Kind::..., x, d)` form.
//! Resort 34 tables sit square to the site axes with the guests on the +d side (the
//! Table 01 placement study: local +Y runs from the dealer toward the guests). Slot banks
//! are played from both sides, so they offer from their centre.
//! floor.py lists four "poker" tables: the first three are Kind::Holdem, the fourth
//! Kind::Uth (Ultimate Texas Hold'em).
#![allow(dead_code)]

use crate::core_lib::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Blackjack, Baccarat, Roulette, Craps, Holdem, Uth, Slots }

impl Kind {
    pub const ALL: [Kind; 7] = [Kind::Blackjack, Kind::Baccarat, Kind::Roulette, Kind::Craps, Kind::Holdem, Kind::Uth, Kind::Slots];
    pub fn name(self) -> &'static [u8] {
        match self {
            Kind::Blackjack => b"Blackjack",
            Kind::Baccarat => b"Baccarat",
            Kind::Roulette => b"Roulette",
            Kind::Craps => b"Craps",
            Kind::Holdem => b"Texas Hold'em",
            Kind::Uth => b"Ultimate Texas Hold'em",
            Kind::Slots => b"Slots",
        }
    }
    /// How far the offer point sits toward the guests (+d) from the site's centre.
    pub const fn guest_offset(self) -> f32 { match self { Kind::Slots => 0., _ => GUEST_OFFSET_D } }
    /// The offer area's radius across the floor.
    pub const fn radius(self) -> f32 { match self { Kind::Slots => SLOT_OFFER_RADIUS, _ => OFFER_RADIUS } }
}

/// The casino floor's height, world metres.
pub const FLOOR_Z: f32 = 7.03;
/// The offer point is the middle of the guests' side, this far from the table centre.
pub const GUEST_OFFSET_D: f32 = 1.0;
/// Within this plan distance of the offer point (and OFFER_HEIGHT up or down) the table
/// offers a seat. Wide enough for any chair at the table; tune in game.
pub const OFFER_RADIUS: f32 = 1.8;
/// Slot banks: from the bank's centre, wide enough for either side of a 2 m bank.
pub const SLOT_OFFER_RADIUS: f32 = 2.0;
pub const OFFER_HEIGHT: f32 = 1.6;
/// Past this distance from every table the plugin checks only twice a second.
pub const WAKE_RADIUS: f32 = 30.;

/// A table on the floor, in site coordinates (x east along the resort, d toward the pool).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site { pub kind: Kind, pub x: f32, pub d: f32 }

pub const fn site(kind: Kind, x: f32, d: f32) -> Site { Site { kind, x, d } }

/// The Resort 34 floor, in floor.py's order.
pub const SITES: [Site; 28] = [
    site(Kind::Slots, 49.5, -3.0),
    site(Kind::Slots, 56.0, -3.0),
    site(Kind::Slots, 62.5, -3.0),
    site(Kind::Slots, 49.5, 1.6),
    site(Kind::Slots, 56.0, 1.6),
    site(Kind::Slots, 62.5, 1.6),
    site(Kind::Slots, 49.5, 6.2),
    site(Kind::Slots, 56.0, 6.2),
    site(Kind::Slots, 62.5, 6.2),
    site(Kind::Slots, 64.0, 21.3),
    site(Kind::Slots, 69.5, 21.3),
    site(Kind::Slots, 75.0, 21.3),
    site(Kind::Baccarat, 71.5, -3.0),
    site(Kind::Baccarat, 76.5, -3.0),
    site(Kind::Baccarat, 81.5, -3.0),
    site(Kind::Craps, 86.5, -3.0),
    site(Kind::Blackjack, 71.5, 1.8),
    site(Kind::Blackjack, 76.5, 1.8),
    site(Kind::Roulette, 81.5, 1.8),
    site(Kind::Roulette, 86.5, 1.8),
    site(Kind::Blackjack, 71.5, 6.6),
    site(Kind::Blackjack, 76.5, 6.6),
    site(Kind::Blackjack, 81.5, 6.6),
    site(Kind::Blackjack, 86.5, 6.6),
    site(Kind::Holdem, 82.25, 21.35),
    site(Kind::Holdem, 86.75, 21.35),
    site(Kind::Holdem, 91.25, 21.35),
    site(Kind::Uth, 95.75, 21.35),
];

/// The first nine slot banks are the main floor's, the last three high-limit.
pub const MAIN_SLOT_BANKS: usize = 9;

impl Site {
    pub const fn anchor(&self) -> Anchor {
        Anchor { offer: site_to_world(self.x, self.d + self.kind.guest_offset(), FLOOR_Z - 2.), radius: self.kind.radius() }
    }
}

/// Where a table offers a seat, in world coordinates, and how near the player must be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor { pub offer: Point, pub radius: f32 }

impl Anchor {
    /// A table offering at `p`. None for a position the game didn't give.
    pub fn at(p: Point) -> Option<Anchor> { Self::at_kind(p, Kind::Blackjack) }
    pub fn at_kind(p: Point, kind: Kind) -> Option<Anchor> {
        if p.finite() { Some(Anchor { offer: p, radius: kind.radius() }) } else { None }
    }
    /// The player at `p` is close enough to be offered the table: within the radius
    /// across the floor and OFFER_HEIGHT up or down.
    pub fn near(&self, p: Point) -> bool {
        let o = self.offer;
        p.finite() && p.plan_d2(o) <= self.radius * self.radius && (p.z - o.z).abs() <= OFFER_HEIGHT
    }
    /// Close enough that the plugin should check every frame.
    pub fn awake(&self, p: Point) -> bool { p.finite() && p.plan_d2(self.offer) < WAKE_RADIUS * WAKE_RADIUS }
}

#[cfg(test)]
#[path = "sites_tests.rs"]
mod tests;

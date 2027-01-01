//! Stand-in props from the marks file (stools, tables, slot cabinets): spawned one a
//! frame when the player comes near, kept while they're around, put back if the game
//! removes one, and removed when the player goes far away, at a reload and at unload.
//! The game is behind `World`, so the tests count every spawn and every removal.
//!
//! A spawn waits a few frames inside the game, so nothing is spawned while the player
//! is at a game. An earlier run's props, left by a reload whose unload couldn't remove
//! them, are swept from their exact spots once, before the first spawn.
use crate::core_lib::*;
use crate::marks::{Prop, MAX_PROPS};

/// An entity: the game's two-cell script reference.
pub type Handle = [u64; 2];

pub trait World {
    /// One prop where the file says, turned and fixed in place; None when refused.
    fn spawn(&mut self, p: &Prop) -> Option<Handle>;
    fn exists(&mut self, h: Handle) -> bool;
    fn delete(&mut self, h: Handle);
    /// Deletes objects standing on these props' spots (left by an earlier run); how many.
    fn sweep(&mut self, props: &[Prop]) -> usize;
}

/// Props appear when the player is this far beyond the furthest prop, and go when twice
/// as far, so walking at the edge doesn't spawn and remove them over and over.
pub const NEAR: f32 = 100.;
pub const FAR: f32 = 200.;
/// How often spawned props are checked, and how long to wait after the game refuses one.
pub const CHECK_MS: u32 = 2000;
pub const RETRY_MS: u32 = 30_000;

pub struct Stage {
    handles: [Option<Handle>; MAX_PROPS],
    centre: Option<(Point, f32)>,
    swept: bool,
    shown: bool,
    check_at: Option<u32>,
    retry_at: Option<u32>,
    pub spawned: u32,
    pub refused: u32,
    pub removed: u32,
    pub swept_n: usize,
}

impl Stage {
    /// `centre`: the props' middle and radius (Marks::props_centre); None: no props.
    pub const fn new(centre: Option<(Point, f32)>) -> Stage {
        Stage { handles: [None; MAX_PROPS], centre, swept: false, shown: false, check_at: None, retry_at: None,
                spawned: 0, refused: 0, removed: 0, swept_n: 0 }
    }

    /// How many props are in the world now.
    pub fn live(&self) -> usize { self.handles.iter().filter(|h| h.is_some()).count() }

    /// One frame. `busy`: the player is at a game. True while props are still to be
    /// spawned, so the caller ticks again next frame rather than in half a second.
    pub fn tick(&mut self, w: &mut dyn World, props: &[Prop], pos: Point, now: u32, busy: bool) -> bool {
        let Some((c, r)) = self.centre else { return false };
        if !pos.finite() || props.is_empty() { return false; }
        let d2 = pos.plan_d2(c);
        if d2 > (r + FAR) * (r + FAR) {
            if self.shown { self.clear(w); }
            return false;
        }
        if d2 > (r + NEAR) * (r + NEAR) { return false; }
        let props = &props[..props.len().min(MAX_PROPS)];
        if !self.swept {
            self.swept_n = w.sweep(props);
            self.swept = true;
        }
        self.shown = true;
        if self.check_at.map_or(true, |t| due(now, t)) {
            for h in self.handles.iter_mut() {
                if let Some(e) = *h { if !w.exists(e) { *h = None; } }
            }
            self.check_at = Some(now.wrapping_add(CHECK_MS));
        }
        if busy || self.retry_at.map_or(false, |t| !due(now, t)) { return false; }
        let Some(i) = (0..props.len()).find(|&i| self.handles[i].is_none()) else { return false };
        match w.spawn(&props[i]) {
            Some(h) => { self.handles[i] = Some(h); self.spawned += 1; self.retry_at = None; true }
            None => { self.refused += 1; self.retry_at = Some(now.wrapping_add(RETRY_MS)); false }
        }
    }

    /// Removes every prop this stage spawned.
    pub fn clear(&mut self, w: &mut dyn World) {
        for h in self.handles.iter_mut() {
            if let Some(e) = h.take() {
                if w.exists(e) { w.delete(e); self.removed += 1; }
            }
        }
        self.shown = false;
    }
}

/// `now` has reached `at`, across the game timer's wraparound.
fn due(now: u32, at: u32) -> bool { now.wrapping_sub(at) as i32 >= 0 }

#[cfg(test)]
#[path = "props_tests.rs"]
mod tests;

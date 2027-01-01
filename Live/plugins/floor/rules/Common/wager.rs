//! Bets, payouts and money owed, shared by every casino game.
//!
//! A game lists its betting spots (Player, Banker, Red, 17 ...). The player builds a
//! BetSlip with chips. The session takes the whole slip from the wallet in one call, so a
//! round is either fully staked or not started. Payouts use exact integer odds, and a spot's
//! `unit` keeps every stake a multiple of the odds' denominator, so no fractions of a
//! dollar arise. A payout the wallet refuses goes into the Ledger and is retried.
#![allow(dead_code)]

use crate::core_lib::*;

/// Pays `num` for every `den` staked: 1:1 is (1, 1), 3:2 is (3, 2), 35:1 is (35, 1) and
/// a banker bet less 5% commission is (19, 20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Odds { pub num: u32, pub den: u32 }

impl Odds {
    pub const EVEN: Odds = Odds { num: 1, den: 1 };
    pub const fn to_one(n: u32) -> Odds { Odds { num: n, den: 1 } }
    /// Winnings on a winning stake, not counting the stake. Exact when the stake is a
    /// multiple of `den`; otherwise rounded down, in the house's favour.
    pub const fn winnings(self, stake: u32) -> u32 {
        ((stake as u64 * self.num as u64) / self.den as u64) as u32
    }
    /// "35:1", "19:20".
    pub fn write(self, out: &mut LogLine) { out.int(self.num as i64).text(b":").int(self.den as i64); }
}

/// What happened to one bet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Result3 { Win, Push, Lose }

/// The total handed back for a bet: stake and winnings, the stake alone, or nothing.
pub const fn returned(stake: u32, odds: Odds, r: Result3) -> u32 {
    match r {
        Result3::Win => stake + odds.winnings(stake),
        Result3::Push => stake,
        Result3::Lose => 0,
    }
}

/// A place to bet on a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    /// The spot's index in its game's spot list: 0 to MAX_SPOTS - 1.
    pub id: u8,
    pub label: &'static [u8],
    pub odds: Odds,
    /// Stakes on this spot are a multiple of this.
    pub unit: u32,
    pub min: u32,
    pub max: u32,
}

impl Spot {
    pub const fn new(id: u8, label: &'static [u8], odds: Odds, unit: u32, min: u32, max: u32) -> Spot {
        Spot { id, label, odds, unit, min, max }
    }
}

/// The least and most a whole round may stake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits { pub min: u32, pub max: u32 }

/// Roulette is the largest: 161 on the double-zero layout, inside bets included.
pub const MAX_SPOTS: usize = 176;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlipError {
    /// Not a multiple of the spot's unit.
    Unit,
    /// Over the spot's maximum.
    SpotMax,
    /// Over the table's maximum for a round.
    TableMax,
    /// A spot with a stake below its minimum, or a round below the table minimum.
    BelowMin,
    /// No bets.
    Empty,
    /// A spot id the game doesn't have.
    UnknownSpot,
}

impl SlipError {
    pub fn text(self) -> &'static [u8] {
        match self {
            SlipError::Unit => b"That chip doesn't fit this bet",
            SlipError::SpotMax => b"That's the most this bet takes",
            SlipError::TableMax => b"That's the table maximum",
            SlipError::BelowMin => b"A bet is below its minimum",
            SlipError::Empty => b"Place a bet first",
            SlipError::UnknownSpot => b"No such bet",
        }
    }
}

/// The stakes on each spot for one round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BetSlip { amounts: [u32; MAX_SPOTS] }

impl Default for BetSlip { fn default() -> Self { BetSlip { amounts: [0; MAX_SPOTS] } } }

impl BetSlip {
    pub fn amount(&self, id: u8) -> u32 { self.amounts.get(id as usize).copied().unwrap_or(0) }
    pub fn total(&self) -> u32 { self.amounts.iter().sum() }
    pub fn is_empty(&self) -> bool { self.total() == 0 }
    pub fn clear(&mut self) { self.amounts = [0; MAX_SPOTS]; }
    /// (spot id, stake) for each spot with a stake.
    pub fn iter(&self) -> impl Iterator<Item = (u8, u32)> + '_ {
        self.amounts.iter().enumerate().filter(|(_, &a)| a > 0).map(|(i, &a)| (i as u8, a))
    }
    /// Drop the stakes on spots `open` refuses, such as craps odds on a come number
    /// that has gone since the slip was made.
    pub fn keep_only(&mut self, open: impl Fn(u8) -> bool) {
        for (i, a) in self.amounts.iter_mut().enumerate() { if *a > 0 && !open(i as u8) { *a = 0; } }
    }

    /// Put `chip` more on a spot. A stake may sit below the spot's minimum while it is
    /// being built; `check` refuses the slip at the deal.
    pub fn add(&mut self, spot: &Spot, chip: u32, limits: Limits) -> Result<(), SlipError> {
        let i = spot.id as usize;
        if i >= MAX_SPOTS { return Err(SlipError::UnknownSpot); }
        let new = self.amounts[i].checked_add(chip).ok_or(SlipError::SpotMax)?;
        if spot.unit == 0 || new % spot.unit != 0 { return Err(SlipError::Unit); }
        if new > spot.max { return Err(SlipError::SpotMax); }
        if self.total().saturating_add(chip) > limits.max { return Err(SlipError::TableMax); }
        self.amounts[i] = new;
        Ok(())
    }

    /// Take up to `chip` off a spot. A stake left below the spot's minimum is removed.
    pub fn remove(&mut self, spot: &Spot, chip: u32) {
        let i = spot.id as usize;
        if i >= MAX_SPOTS { return; }
        let left = self.amounts[i].saturating_sub(chip);
        self.amounts[i] = if left < spot.min.max(1) { 0 } else { left - left % spot.unit.max(1) };
    }

    /// Ready to be staked: every stake fits its spot and the total fits the table.
    pub fn check(&self, spots: &[Spot], limits: Limits) -> Result<(), SlipError> {
        if self.is_empty() { return Err(SlipError::Empty); }
        for (id, a) in self.iter() {
            let s = spots.iter().find(|s| s.id == id).ok_or(SlipError::UnknownSpot)?;
            if s.unit == 0 || a % s.unit != 0 { return Err(SlipError::Unit); }
            if a < s.min { return Err(SlipError::BelowMin); }
            if a > s.max { return Err(SlipError::SpotMax); }
        }
        let t = self.total();
        if t < limits.min { return Err(SlipError::BelowMin); }
        if t > limits.max { return Err(SlipError::TableMax); }
        Ok(())
    }
}

/// What a Ledger call did, for the session to log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedgerEvent {
    /// Nothing was owed, or everything owed was paid without trouble.
    Settled,
    /// The wallet refused a payout for the first time; the amount still owed.
    Refused(u64),
    /// Still refusing; already reported.
    StillOwed,
    /// Paid in full after an earlier refusal.
    Recovered,
}

/// Money owed to the player. Paid in parts of at most MOVE_MAX, retried until the wallet
/// takes it. Never dropped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ledger { owed: u64, refused: bool }

impl Ledger {
    pub fn owed(&self) -> u64 { self.owed }
    pub fn owe(&mut self, amount: u32) { self.owed += amount as u64; }
    pub fn settle<B: Bank + ?Sized>(&mut self, bank: &mut B) -> LedgerEvent {
        while self.owed > 0 {
            let part = self.owed.min(MOVE_MAX as u64) as u32;
            if !bank.pay(part) {
                if self.refused { return LedgerEvent::StillOwed; }
                self.refused = true;
                return LedgerEvent::Refused(self.owed);
            }
            self.owed -= part as u64;
        }
        if self.refused { self.refused = false; LedgerEvent::Recovered } else { LedgerEvent::Settled }
    }
}

#[cfg(test)]
#[path = "wager_tests.rs"]
mod tests;

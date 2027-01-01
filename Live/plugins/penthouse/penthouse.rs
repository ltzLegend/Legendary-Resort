//! LegendaryPenthouse62: what lives in the penthouse. Three shower heads with running water and steam, the fire under the screen, the flames and
//! the spa on the terrace, and a pool table he can play on, alone or against the house pro.
#[cfg(not(test))] #[path = "../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../common/hands.rs"] mod hands;
#[cfg(not(test))] #[path = "../common/bound.rs"] mod bound;
mod pool; mod fixtures; mod bath; mod board; mod words;
#[cfg(not(test))] mod keys;
pub(crate) use pool::{balls, brain, place, rules};
#[cfg(not(test))] mod game;

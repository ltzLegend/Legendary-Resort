//! LegendaryMidnight93: New Year's Eve on the pool deck. The pieces are the other agent's NYE-93; this keeps them from the 24th of December to the 2nd of January: a casino chip that
//! falls down a mast in ten seconds, the board that counts, the year in lights, a tower of champagne, guests, and fireworks of our own over the lagoon with an old tune.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask;
mod plan;
#[cfg(not(test))] mod game;
#[cfg(not(test))] #[path = "../../common/room.rs"] mod room;

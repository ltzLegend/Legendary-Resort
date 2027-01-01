//! LegendaryOasis91: the pool deck by day and by night. The pieces are the other agent's Oasis-91, the emblem with the big L is our own. Marble paths, stone rims with a line of light
//! that changes its colour, eight islands with their fires, lanterns that ride on the water, guests on the islands and with their feet in the pool, and a drink at the fire for him.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
mod plan; mod dine;
#[cfg(not(test))] mod hud_rows;
#[cfg(not(test))] mod game;

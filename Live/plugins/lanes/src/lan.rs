//! LegendaryLanes96: Legendary Lanes, the bowling house north of the lagoon. The house is the other agent's LANES-96, its score animations LANES-97; this makes it live: real balls and pins,
//! guests who bowl, scores on the screens, and a game for him.
#![allow(static_mut_refs)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
mod pins; mod score; mod swing; mod plan;
#[cfg(not(test))] mod hud_rows;
#[cfg(not(test))] #[path = "../../common/room.rs"] mod room;
#[cfg(not(test))] mod game;

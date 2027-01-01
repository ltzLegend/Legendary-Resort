//! LegendaryArcade99: the arcade of Legendary Lanes. The machines are the other agent's ARCADE-99; this makes them work: pool, air hockey, basketball, the prize crane, three pinball tables,
//! three upright machines, a dance floor and two racers, for him and for guests.
#![allow(static_mut_refs)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
pub mod body; pub mod canvas; pub mod claw; pub mod dance; pub mod hockey; pub mod hoops; pub mod pinball; pub mod plan; pub mod race; pub mod retro; pub mod pool; pub mod board; pub mod words;
pub(crate) use pool::{balls, brain, place, rules};
#[cfg(not(test))] mod hud_rows;
#[cfg(not(test))] #[path = "../../common/room.rs"] mod room;
#[cfg(not(test))] mod game;

//! LegendaryHeadliner89: life in the steakhouse HEADLINER. The room and its things are the other agent's Headliner-89; this makes it live: the marquee's bad tube, fire on the grills,
//! candles and lamps, chefs, a barman, a pianist, a hostess, waiters who walk their rounds, guests; and he can sit down, order, be served, eat and drink.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
mod plan; mod dine; mod piano;
#[cfg(not(test))] mod hud_rows;
#[cfg(not(test))] mod game;

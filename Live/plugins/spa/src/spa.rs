//! LegendarySpa94: Marée, the spa across from the gym. The rooms are the other agent's SPA-94; this makes them live: warm water, steam, three showers that begin to rain when he steps in,
//! a cold plunge, a sauna with stones to pour water on, warm beds, a massage, a juice, and guests who have nothing to do but rest.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask;
mod plan;
#[cfg(not(test))] mod game;
#[cfg(not(test))] #[path = "../../common/room.rs"] mod room;

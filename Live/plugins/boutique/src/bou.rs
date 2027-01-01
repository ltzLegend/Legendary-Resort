//! LegendaryBoutique95: the resort's shop on the ground floor of the hotel wing. The room is the other agent's BOUTIQUE-95; this makes it a shop: he looks at the things, tries them on in
//! a private room behind a curtain, pays at the desk with the money of the house, and walks out in them. What he owns is his: it stays in the closet, a list beside the wallet.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
mod plan; mod closet_plan;
#[path = "../../steakhouse/src/hud_rows.rs"] mod hud_rows;
#[cfg(not(test))] mod game;
#[cfg(not(test))] #[path = "../../common/room.rs"] mod room;

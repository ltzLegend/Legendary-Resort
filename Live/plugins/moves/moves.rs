//! LegendaryMoves78: what he can do with the things in the house. A small prompt where something can be used (the suite's bar, the machines, the weights
//! and the mats of the gym); then he does it, with the game's own recorded movements, a bar, dumbbells or a glass in his hands, until he stops.
//! Nothing is saved and nothing of the game is changed.
#[cfg(not(test))] #[path = "../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../common/hands.rs"] mod hands;
mod act; mod places; mod keys;
#[cfg(not(test))] mod game;

//! LegendaryFinal87: the stage of The Final Table. The rooms and models are the other agent's Final-Table-87; the tournament is played in LegendaryFloor41, which tells what lies on the
//! felt. This makes the stage live: the big screen follows every card and every chip, the rings of light breathe and turn red when everything is in the middle, the hall is full of people,
//! and the champion gets his bracelet.
#![allow(non_snake_case, static_mut_refs, dead_code)]
mod plan;
#[cfg(not(test))] mod game;

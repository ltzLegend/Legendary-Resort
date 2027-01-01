//! LegendaryLoad139: writes down every model of ours as the game loads it and lets it go, with its size and the frame rate at that moment, and at the end a table of the frame rates by place (`mods\LegendaryLoading.log`).
//! Asked for by a tester ("some sort of log benchmarks that will write out information about every loaded asset", 28 Dec 2026).
#![allow(static_mut_refs, dead_code)]
mod book;
#[cfg(not(test))] mod game;

#![cfg_attr(not(test),no_std)]
#![allow(non_snake_case,dead_code)]
include!("config.rs");
include!("layout.rs");
include!("memory.rs");
include!("logic.rs");
#[cfg(not(test))] mod reload;
#[cfg(not(test))] mod sdk;
#[cfg(test)] mod tests;


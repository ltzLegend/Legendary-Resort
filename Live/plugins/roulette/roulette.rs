#![cfg_attr(not(any(test,sign_preview)),no_std)]
#![allow(non_snake_case)]
type V=[f32;3];
const RPM:f32=16.;
mod motion;
mod sign;
include!("config.rs");
include!("events.rs");
include!("director.rs");
include!("keys.rs");
#[cfg(not(any(test,sign_preview)))]
include!("memory.rs");
#[cfg(not(any(test,sign_preview)))]
mod sdk;
#[cfg(not(any(test,sign_preview)))]
mod reload;
#[cfg(test)]
mod tests;
#[cfg(sign_preview)]
include!("preview.rs");

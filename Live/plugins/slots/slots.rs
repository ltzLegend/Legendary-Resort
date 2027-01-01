#![cfg_attr(not(test),no_std)]
#![allow(non_snake_case)]
// Geometry metadata is compiled in. Monetary, input, lighting and character APIs are absent.
type V=[f32;3];
struct Title{slug:&'static [u8],symbols:&'static [&'static [u8]],radius:f32}
struct Station{
    id:&'static [u8],title:usize,center:V,yaw:f32,pitch:f32,cols:usize,
    across:V,back:V,up:V,
}
include!(concat!(env!("SLOTS45_GENERATED"),"/tables.rs"));
const CONFIG_BYTES:&[u8]=include_bytes!(concat!(env!("SLOTS45_GENERATED"),"/LegendarySlots45.txt"));
const NONE:usize=usize::MAX;
/// Reels stand in every machine the guest can see well, not only in the nearest dozen: 56 machines, 300 reels at most.
const MAX:usize=300;
const CABINETS:usize=56;
/// So many of the nearest ones turn by themselves; in the others the reels rest and only show other symbols now and then.
const MOVING:usize=26;
/// How near (metres, squared) a machine has to be for its reels to come, and how far for them to go.
const COME:f32=1024.;
const STAY:f32=1444.;
/// The game is asked once in so many turns whether a reel that rests is still there.
const LOOK:usize=48;
/// New reels a picture: more would cost it too much.
const PACE:u32=1;
const WORKERS:usize=4;
include!("memory.rs");
include!("config.rs");
include!("events.rs");
include!("motion.rs");
include!("director.rs");
#[cfg(not(test))] mod reload;
#[cfg(not(test))] mod sdk;
#[cfg(test)] mod tests;


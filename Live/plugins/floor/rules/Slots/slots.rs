//! Slot machines: classic three-reel games and five-reel video games, each on the main
//! floor at 95% and in the high-limit room at 97% (proven exactly in tests.rs).

#[path = "classic.rs"]
pub mod classic;
#[path = "video.rs"]
pub mod video;
#[path = "themes.rs"]
pub mod themes;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

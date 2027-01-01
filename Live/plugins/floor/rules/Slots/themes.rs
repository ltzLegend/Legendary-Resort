//! The slot games and machines on the floor: reel counts and pays.
//!
//! Each game comes in two machines: the main floor's ($1 to $5 a line), tuned to 95%,
//! and the high-limit room's ($5 to $25 a line), tuned to 97%. The reel counts were
//! fitted to those returns; the tests in tests.rs prove each one exactly. Reel counts
//! list stops per symbol in symbol order (classic.rs and video.rs name them).
#![allow(dead_code)]

use super::classic::{self, Classic, ClassicMachine, Rule};
use super::video::{self, VideoMachine, VideoTheme};

use classic::{BAR, BAR2, BAR3, BARS, BELL, SEVEN, WILD};

// ---- Classic three-reel games --------------------------------------------------------
//                      blank cherry bar 2bar 3bar  7  wild bell

pub static LUCKY_SEVENS: Classic = Classic {
    name: b"Lucky Sevens", wild: b"WILD", mult: 1,
    rules: &[Rule::Three(SEVEN, 200), Rule::Three(BAR3, 60), Rule::Three(BAR2, 30), Rule::Three(BAR, 15), Rule::Any(BARS, 5),
             Rule::Cherries(3, 20), Rule::Cherries(2, 5)],
};
pub static DIAMOND_WILD: Classic = Classic {
    name: b"Diamond Wild", wild: b"DIAMOND", mult: 2,
    rules: &[Rule::Three(WILD, 1000), Rule::Three(SEVEN, 100), Rule::Three(BAR3, 40), Rule::Three(BAR2, 25), Rule::Three(BAR, 10),
             Rule::Any(BARS, 5), Rule::Cherries(3, 10), Rule::Cherries(2, 5), Rule::Cherries(1, 2)],
};
pub static CHERRY_STRIKE: Classic = Classic {
    name: b"Cherry Strike", wild: b"WILD", mult: 1,
    rules: &[Rule::Three(SEVEN, 150), Rule::Three(BELL, 40), Rule::Three(BAR, 20), Rule::Cherries(3, 30), Rule::Cherries(2, 6), Rule::Cherries(1, 2)],
};
pub static GOLD_MULTIPLIER: Classic = Classic {
    name: b"Gold Multiplier", wild: b"GOLD", mult: 5,
    rules: &[Rule::Three(WILD, 2500), Rule::Three(SEVEN, 80), Rule::Three(BAR3, 40), Rule::Three(BAR2, 20), Rule::Three(BAR, 10), Rule::Any(BARS, 4)],
};

pub static LUCKY_SEVENS_MAIN: ClassicMachine = classic::classic(b"Lucky Sevens", &LUCKY_SEVENS,
    [[28, 6, 5, 11, 13, 1, 0, 0], [31, 3, 6, 9, 14, 1, 0, 0], [27, 8, 10, 9, 8, 2, 0, 0]], 1);
pub static LUCKY_SEVENS_HIGH: ClassicMachine = classic::classic(b"Lucky Sevens High Limit", &LUCKY_SEVENS,
    [[28, 13, 8, 6, 7, 2, 0, 0], [28, 12, 10, 4, 9, 1, 0, 0], [30, 14, 5, 6, 8, 1, 0, 0]], 5);
pub static DIAMOND_WILD_MAIN: ClassicMachine = classic::classic(b"Diamond Wild", &DIAMOND_WILD,
    [[39, 4, 6, 5, 5, 3, 2, 0], [37, 6, 6, 5, 5, 3, 2, 0], [38, 6, 6, 5, 3, 4, 2, 0]], 1);
pub static DIAMOND_WILD_HIGH: ClassicMachine = classic::classic(b"Diamond Wild High Limit", &DIAMOND_WILD,
    [[38, 5, 7, 4, 5, 3, 2, 0], [37, 6, 3, 7, 3, 6, 2, 0], [38, 5, 7, 6, 3, 3, 2, 0]], 5);
pub static CHERRY_STRIKE_MAIN: ClassicMachine = classic::classic(b"Cherry Strike", &CHERRY_STRIKE,
    [[36, 8, 11, 0, 0, 5, 0, 4], [38, 7, 7, 0, 0, 4, 0, 8], [36, 8, 11, 0, 0, 1, 0, 8]], 1);
pub static CHERRY_STRIKE_HIGH: ClassicMachine = classic::classic(b"Cherry Strike High Limit", &CHERRY_STRIKE,
    [[38, 9, 6, 0, 0, 7, 0, 4], [38, 8, 10, 0, 0, 2, 0, 6], [37, 7, 10, 0, 0, 2, 0, 8]], 5);
pub static GOLD_MULTIPLIER_MAIN: ClassicMachine = classic::classic(b"Gold Multiplier", &GOLD_MULTIPLIER,
    [[45, 0, 5, 9, 2, 1, 2, 0], [43, 0, 9, 5, 3, 2, 2, 0], [43, 0, 9, 8, 1, 1, 2, 0]], 1);
pub static GOLD_MULTIPLIER_HIGH: ClassicMachine = classic::classic(b"Gold Multiplier High Limit", &GOLD_MULTIPLIER,
    [[43, 0, 9, 6, 3, 1, 2, 0], [43, 0, 8, 5, 4, 2, 2, 0], [45, 0, 8, 5, 1, 3, 2, 0]], 5);

pub static CLASSIC_MAIN: [&ClassicMachine; 4] = [&LUCKY_SEVENS_MAIN, &DIAMOND_WILD_MAIN, &CHERRY_STRIKE_MAIN, &GOLD_MULTIPLIER_MAIN];
pub static CLASSIC_HIGH: [&ClassicMachine; 4] = [&LUCKY_SEVENS_HIGH, &DIAMOND_WILD_HIGH, &CHERRY_STRIKE_HIGH, &GOLD_MULTIPLIER_HIGH];

// ---- Five-reel video games -----------------------------------------------------------
//          wild scatter pic1 pic2 pic3 pic4  A  K  Q  J  10

const LOW: [[u32; 3]; 5] = [[10, 30, 100], [10, 25, 100], [5, 20, 75], [5, 15, 60], [5, 10, 50]];
const fn pays(pictures: [[u32; 3]; 4], low: [[u32; 3]; 5]) -> [[u32; 3]; video::SYMBOLS] {
    [[0; 3], [0; 3], pictures[0], pictures[1], pictures[2], pictures[3], low[0], low[1], low[2], low[3], low[4]]
}

pub static PALM_ROYALE: VideoTheme = VideoTheme {
    name: b"Palm Royale",
    symbols: [b"ROYAL", b"SUN", b"PALM", b"YACHT", b"COCKTAIL", b"SHADES", b"A", b"K", b"Q", b"J", b"10"],
    pays: pays([[50, 200, 750], [30, 100, 400], [25, 75, 250], [20, 50, 150]], LOW),
    scatter: [2, 10, 50],
};
pub static NEON_TIDES: VideoTheme = VideoTheme {
    name: b"Neon Tides",
    symbols: [b"NEON", b"PEARL", b"WAVE", b"DOLPHIN", b"SURFBOARD", b"SHELL", b"A", b"K", b"Q", b"J", b"10"],
    pays: pays([[100, 400, 2000], [40, 150, 500], [25, 80, 250], [15, 50, 150]],
               [[10, 25, 100], [8, 20, 80], [5, 15, 60], [5, 10, 50], [4, 10, 40]]),
    scatter: [3, 15, 100],
};
pub static SAPPHIRE_NIGHTS: VideoTheme = VideoTheme {
    name: b"Sapphire Nights",
    symbols: [b"SAPPHIRE", b"MOON", b"OWL", b"LANTERN", b"CROWN", b"STAR", b"A", b"K", b"Q", b"J", b"10"],
    pays: pays([[40, 150, 500], [25, 80, 300], [20, 60, 200], [15, 40, 120]],
               [[10, 25, 80], [8, 20, 70], [6, 15, 60], [5, 12, 50], [5, 10, 40]]),
    scatter: [2, 10, 50],
};
pub static LUCKY_LAGOON: VideoTheme = VideoTheme {
    name: b"Lucky Lagoon",
    symbols: [b"LAGOON", b"LOTUS", b"FROG", b"KOI", b"TURTLE", b"LILY", b"A", b"K", b"Q", b"J", b"10"],
    pays: pays([[60, 250, 1000], [30, 120, 400], [20, 80, 250], [15, 50, 150]],
               [[10, 30, 100], [10, 25, 90], [5, 20, 75], [5, 15, 60], [5, 10, 50]]),
    scatter: [2, 10, 50],
};

pub static PALM_ROYALE_MAIN: VideoMachine = video::video(b"Palm Royale", &PALM_ROYALE, [
    [0, 2, 2, 2, 5, 4, 6, 6, 8, 6, 9], [5, 2, 1, 3, 5, 3, 7, 5, 8, 6, 5], [5, 2, 1, 3, 4, 4, 6, 7, 7, 8, 3],
    [6, 2, 1, 3, 5, 3, 5, 6, 7, 7, 5], [0, 2, 2, 3, 3, 4, 6, 6, 7, 8, 9]], 1);
pub static PALM_ROYALE_HIGH: VideoMachine = video::video(b"Palm Royale High Limit", &PALM_ROYALE, [
    [0, 2, 3, 5, 5, 3, 6, 4, 7, 6, 9], [4, 2, 3, 4, 4, 2, 7, 8, 6, 6, 4], [6, 2, 1, 2, 5, 4, 6, 6, 7, 7, 4],
    [5, 2, 3, 2, 4, 3, 6, 6, 7, 7, 5], [0, 2, 1, 3, 5, 1, 6, 8, 8, 8, 8]], 5);
pub static NEON_TIDES_MAIN: VideoMachine = video::video(b"Neon Tides", &NEON_TIDES, [
    [0, 2, 2, 3, 4, 4, 6, 6, 7, 7, 9], [5, 2, 2, 3, 4, 3, 6, 6, 7, 7, 5], [5, 2, 2, 3, 4, 4, 7, 6, 7, 7, 3],
    [4, 2, 3, 3, 4, 3, 8, 6, 7, 9, 1], [0, 2, 2, 3, 4, 2, 7, 7, 7, 7, 9]], 1);
pub static NEON_TIDES_HIGH: VideoMachine = video::video(b"Neon Tides High Limit", &NEON_TIDES, [
    [0, 2, 2, 5, 4, 5, 7, 5, 6, 5, 9], [4, 2, 4, 4, 4, 3, 6, 5, 7, 6, 5], [5, 2, 3, 3, 3, 4, 6, 6, 7, 7, 4],
    [4, 2, 2, 4, 4, 4, 6, 6, 7, 6, 5], [0, 2, 3, 3, 3, 3, 6, 7, 7, 7, 9]], 5);
pub static SAPPHIRE_NIGHTS_MAIN: VideoMachine = video::video(b"Sapphire Nights", &SAPPHIRE_NIGHTS, [
    [0, 2, 3, 4, 5, 5, 9, 7, 6, 3, 6], [6, 2, 3, 2, 8, 2, 9, 7, 3, 7, 1], [4, 2, 1, 5, 4, 4, 6, 6, 6, 7, 5],
    [6, 2, 3, 1, 5, 2, 6, 9, 7, 7, 2], [0, 2, 1, 2, 7, 3, 8, 6, 7, 7, 7]], 1);
pub static SAPPHIRE_NIGHTS_HIGH: VideoMachine = video::video(b"Sapphire Nights High Limit", &SAPPHIRE_NIGHTS, [
    [0, 2, 5, 3, 5, 4, 8, 5, 6, 6, 6], [5, 2, 4, 3, 5, 3, 6, 5, 5, 7, 5], [6, 2, 3, 3, 2, 4, 6, 7, 8, 7, 2],
    [4, 2, 2, 3, 5, 2, 7, 7, 9, 7, 2], [0, 2, 3, 2, 4, 3, 6, 8, 7, 6, 9]], 5);
pub static LUCKY_LAGOON_MAIN: VideoMachine = video::video(b"Lucky Lagoon", &LUCKY_LAGOON, [
    [0, 2, 2, 3, 5, 3, 6, 6, 12, 5, 6], [4, 2, 3, 5, 5, 3, 7, 5, 7, 6, 3], [6, 2, 2, 3, 4, 3, 6, 6, 6, 7, 5],
    [4, 2, 1, 3, 5, 3, 7, 5, 10, 7, 3], [0, 2, 2, 4, 4, 2, 5, 6, 7, 8, 10]], 1);
pub static LUCKY_LAGOON_HIGH: VideoMachine = video::video(b"Lucky Lagoon High Limit", &LUCKY_LAGOON, [
    [0, 2, 4, 3, 6, 2, 5, 7, 7, 7, 7], [4, 2, 4, 3, 3, 4, 6, 6, 7, 6, 5], [4, 2, 3, 5, 8, 2, 7, 6, 4, 7, 2],
    [7, 2, 1, 3, 4, 4, 5, 7, 7, 6, 4], [0, 2, 2, 2, 6, 4, 6, 6, 4, 9, 9]], 5);

pub static VIDEO_MAIN: [&VideoMachine; 4] = [&PALM_ROYALE_MAIN, &NEON_TIDES_MAIN, &SAPPHIRE_NIGHTS_MAIN, &LUCKY_LAGOON_MAIN];
pub static VIDEO_HIGH: [&VideoMachine; 4] = [&PALM_ROYALE_HIGH, &NEON_TIDES_HIGH, &SAPPHIRE_NIGHTS_HIGH, &LUCKY_LAGOON_HIGH];

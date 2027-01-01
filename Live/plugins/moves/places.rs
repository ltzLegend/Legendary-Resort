//! What he can use in the house, and where: site metres (x, d, height above sea). `at` is where his root is while he is at it (the game's own clips are
//! made round that point: at a machine, under a bench, on a stool), found with the test bench on 22 Dec 2026. The clips are the game's own recordings.
//! Every number of a place can be tried from LegendaryMoves78.txt without a new build.
pub type V = [f32; 3];
pub type Clip = (&'static str, &'static str);
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Hold { /** across both hands */ Bar, Right, Left }
/// A thing in his hands: the model, how he holds it, where it sits in the hand's own axes and how it is turned (degrees).
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Thing { pub model: &'static str, pub hold: Hold, pub off: V, pub turn: V }
/// One way of being busy. `main`: the loop, or the paces of a machine, slow to fast, beginning with number `first`. `between`: what he does now and
/// then, once, before he goes on with the loop, every so many seconds.
pub struct Set { pub main: &'static [Clip], pub first: usize, /** where he stands, as he stands: no dark moment, he is not moved; X and Y go through the clips round and round */ pub soft: bool, pub between: &'static [Clip], pub every: (f32, f32), pub things: &'static [Thing],
    /** the word on X where X goes round the clips (another dance, the next exercise); empty: X and Y are faster and slower */ pub word: &'static str,
    /** up and down: which clip, how long he stays in it and how long he takes to get into it, over and over */ pub beats: &'static [(usize, f32, f32)] }
pub struct Place { pub id: &'static str, /** where he stands to be asked and where he gets off, and how far off that he may be */ pub near: V, pub reach: f32, pub at: V, /** the way he looks: 0 = -d, half a turn = +d, against the clock seen from above */ pub look: f32, pub ask: &'static str, pub off: &'static str, pub set: &'static Set }
/// The heading of the world for a way to look in the site: the house stands 20 degrees off north.
pub fn heading(look: f32) -> f32 { let h = -0.349_065_85 + look; let two = std::f32::consts::TAU; (h + std::f32::consts::PI).rem_euclid(two) - std::f32::consts::PI }
const HALL: f32 = 7.03; const SUITE: f32 = 26.787; const BACK: f32 = std::f32::consts::PI; const QUARTER: f32 = std::f32::consts::FRAC_PI_2;
const NONE: V = [0.0; 3];
#[cfg(test)] const T: &str = "gameplay@sports@gym@treadmill@base";
/// Only the tests use it now.
#[cfg(test)] pub static RUN: Set = Set { main: &[(T, "walk_ped"), (T, "fast_walk_ped"), (T, "slow_ped"), (T, "medium_ped"), (T, "fast_ped")], first: 2, soft: false, between: &[], every: (0.0, 0.0), things: &[], word: "", beats: &[] };
const BK: &str = "ambient@scenarios@prop@exercisebike@male_a@average@idles@idle_lo"; const BM: &str = "ambient@scenarios@prop@exercisebike@male_a@average@idles@idle_med";
#[allow(dead_code)] pub static RIDE: Set = Set { main: &[("ambient@scenarios@prop@exercisebike@male_a@average@base", "base")], first: 0, soft: false, between: &[(BK, "idle_a"), (BM, "idle_d"), (BK, "idle_b"), (BM, "idle_e"), (BK, "idle_c")], every: (9.0, 16.0), things: &[], word: "", beats: &[] };
/// Only the tests use it now.
#[cfg(test)] pub static PULL: Set = Set { main: &[("ambient@scenarios@stand@barbell@deadlift@lift@male_a@average@base", "base"), ("ambient@scenarios@stand@barbell@deadlift@grab@male_a@average@base", "base")], first: 1, soft: false, between: &[], every: (0.0, 0.0), things: &[Thing { model: "prop_am_barbell_deadlift_urethane_01a", hold: Hold::Bar, off: NONE, turn: NONE }], word: "", beats: &[(0, 1.35, 1.15), (1, 1.0, 1.25)] };
const CL: &str = "ambient@scenarios@stand@curls@botharmsalternating@male_a@average@idles@idle_lo";
#[allow(dead_code)] pub static CURL: Set = Set { main: &[("ambient@scenarios@stand@curls@botharmsalternating@male_a@average@base", "base")], first: 0, soft: false, between: &[(CL, "idle_a"), (CL, "idle_b"), (CL, "idle_c")], every: (10.0, 18.0), things: &[Thing { model: "prop_am_dumbbell_01c", hold: Hold::Right, off: NONE, turn: NONE }, Thing { model: "prop_am_dumbbell_01c", hold: Hold::Left, off: NONE, turn: NONE }], word: "", beats: &[] };
/// On a mat: push-ups, sit-ups, yoga; X for the next one.
pub static MAT: Set = Set { main: &[("ambient@scenarios@kneel@pushups@ground@male_a@average@base", "base"), ("ambient@scenarios@lying@ground@situps@male_a@average@base", "base"), ("ambient@scenarios@sit@ground@yoga@male_a@average@base", "base")], first: 0, soft: false, between: &[], every: (0.0, 0.0), things: &[], word: "Next exercise", beats: &[] };
const DP: &str = "ambient@scenarios@sit@barstool@atbar@drink@male_a@average@idles@idle_prop"; const DL: &str = "ambient@scenarios@sit@barstool@atbar@drink@male_a@average@idles@idle_lo";
pub static DRINK: Set = Set { main: &[("ambient@scenarios@sit@barstool@atbar@drink@male_a@average@base", "base")], first: 0, soft: false, between: &[(DP, "idle_g"), (DL, "idle_a"), (DP, "idle_h"), (DP, "idle_i"), (DL, "idle_b"), (DP, "idle_j")], every: (5.0, 10.0), things: &[Thing { model: "prop_am_glass_brandy_01a", hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
pub static DRINK_SUN: Set = Set { main: &[("ambient@scenarios@sit@barstool@atbar@drink@male_a@average@base", "base")], first: 0, soft: false, between: &[(DP, "idle_g"), (DL, "idle_a"), (DP, "idle_h"), (DP, "idle_i"), (DL, "idle_b"), (DP, "idle_j")], every: (5.0, 10.0), things: &[Thing { model: "prop_am_drink_cocktail_03a", hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
// The suites on the 6th floor: the sofa with the screen or with a glass, the bed, the small bar, the balcony's rail (23 Dec 2026).
const SV: &str = "ambient@scenarios@sit@sofa@middle@watchtv@male_a@average@idles@idle_lo"; const SW: &str = "ambient@scenarios@sit@sofa@middle@watchtv@male_a@average@idles@idle_med";
pub static SCREEN: Set = Set { main: &[("ambient@scenarios@sit@sofa@middle@watchtv@male_a@average@base", "base")], first: 0, soft: false, between: &[(SV, "idle_a"), (SW, "idle_d"), (SV, "idle_b"), (SW, "idle_e"), (SV, "idle_c")], every: (8.0, 15.0), things: &[], word: "", beats: &[] };
const SP: &str = "ambient@scenarios@sit@sofa@middle@drink@male_a@average@idles@idle_prop"; const SL: &str = "ambient@scenarios@sit@sofa@middle@drink@male_a@average@idles@idle_lo";
pub static SOFA: Set = Set { main: &[("ambient@scenarios@sit@sofa@middle@drink@male_a@average@base", "base")], first: 0, soft: false, between: &[(SP, "idle_g"), (SL, "idle_a"), (SP, "idle_h"), (SP, "idle_i"), (SL, "idle_b"), (SP, "idle_j")], every: (5.0, 11.0), things: &[Thing { model: "prop_am_glass_brandy_01a", hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
const HP: &str = "ambient@scenarios@prop@hottub@sitin@drink@male_a@average@idles@idle_prop"; const HL: &str = "ambient@scenarios@prop@hottub@sitin@drink@male_a@average@idles@idle_lo";
/// The bath by the window of Golden Hour, with a glass.
pub static BATH: Set = Set { main: &[("ambient@scenarios@prop@hottub@sitin@drink@male_a@average@base", "base")], first: 0, soft: false, between: &[(HP, "idle_g"), (HL, "idle_a"), (HP, "idle_h"), (HP, "idle_i"), (HL, "idle_b"), (HP, "idle_j")], every: (5.0, 11.0), things: &[Thing { model: "prop_am_drink_champagne_01a", hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
/// In the yacht's shallow tub everybody sits on a block, the water at the knees: the way of the sofas, with champagne.
pub static SPA: Set = Set { main: &[("ambient@scenarios@sit@sofa@middle@drink@male_a@average@base", "base")], first: 0, soft: false, between: &[(SP, "idle_g"), (SL, "idle_a"), (SP, "idle_h"), (SP, "idle_i"), (SL, "idle_b"), (SP, "idle_j")], every: (5.0, 11.0), things: &[Thing { model: "prop_am_drink_champagne_01a", hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
/// Where he goes into the water: his clothes come off there.
pub fn wet(s: &Set) -> bool { std::ptr::eq::<Set>(s, &BATH) || std::ptr::eq::<Set>(s, &SPA) }
const PB: &str = "ambient@scenarios@lying@ground@sleep@pillow@male_a@average@idles@idle_lo";
pub static PILLOW: Set = Set { main: &[("ambient@scenarios@lying@ground@sleep@pillow@male_a@average@base", "base")], first: 0, soft: false, between: &[(PB, "idle_a"), (PB, "idle_b"), (PB, "idle_c")], every: (14.0, 26.0), things: &[], word: "Sleep until morning", beats: &[] };
/// Where a night can go by (31 December 2026, "I also cant ... go to sleep in the bed").
pub fn sleeps(s: &Set) -> bool { std::ptr::eq::<Set>(s, &PILLOW) }
const RP: &str = "ambient@scenarios@lean@railing@front@drink@male_a@average@idles@idle_prop"; const RL: &str = "ambient@scenarios@lean@railing@front@drink@male_a@average@idles@idle_lo";
pub static RAIL: Set = Set { main: &[("ambient@scenarios@lean@railing@front@drink@male_a@average@base", "base")], first: 0, soft: false, between: &[(RP, "idle_i"), (RL, "idle_a"), (RP, "idle_j"), (RP, "idle_k"), (RL, "idle_b"), (RP, "idle_l")], every: (6.0, 12.0), things: &[Thing { model: "prop_am_drink_cocktail_03a", hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
const GP: &str = "ambient@scenarios@stand@drink@male_a@average@idles@idle_prop"; const GL: &str = "ambient@scenarios@stand@drink@male_a@average@idles@idle_lo";
pub static GLASS: Set = Set { main: &[("ambient@scenarios@stand@drink@male_a@average@base", "base")], first: 0, soft: false, between: &[(GP, "idle_i"), (GL, "idle_a"), (GP, "idle_j"), (GP, "idle_k"), (GL, "idle_b"), (GP, "idle_l")], every: (4.0, 9.0), things: &[Thing { model: "prop_am_glass_brandy_01a", hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
const SIX: f32 = 23.60; const fn sx(u: f32) -> f32 { -64.80 + u } const fn sd(k: usize, v: f32) -> f32 { [89.10, 96.10, 103.10][k] + v }
const fn sofa(id: &'static str, k: usize) -> Place { Place { id, near: [sx(6.05), sd(k, 5.38), SIX], reach: 0.62, at: [sx(6.05), sd(k, 6.10), SIX + 0.11], look: 0.0, ask: if k == 1 { "Sit down with a drink" } else { "Sit down and watch" }, off: "Get up", set: if k == 1 { &SOFA } else { &SCREEN } } }
const fn bed(id: &'static str, k: usize) -> Place { Place { id, near: [sx(4.35), sd(k, 3.18), SIX], reach: 0.60, at: [sx(4.35), sd(k, 4.10), SIX + 1.67], look: -QUARTER, ask: "Lie down", off: "Get up", set: &PILLOW } }
const fn bar(id: &'static str, k: usize) -> Place { Place { id, near: [sx(1.95), sd(k, 0.88), SIX], reach: 0.62, at: [sx(1.95), sd(k, 0.86), SIX + 1.03], look: 0.0, ask: "Pour a drink", off: "Put the glass down", set: &GLASS } }
const fn rail(id: &'static str, k: usize) -> Place { Place { id, near: [sx(10.70), sd(k, 2.35), SIX], reach: 0.70, at: [sx(10.86), sd(k, 2.35), SIX + 1.03], look: -QUARTER, ask: "Enjoy the view", off: "Step back", set: &RAIL } }
const D1: &str = "ambient@scenarios@stand@dance@techno@med@male_a@average@base"; const D2: &str = "ambient@scenarios@stand@dance@hiphop@med@male_a@average@base"; const D3: &str = "ambient@scenarios@stand@dance@techno@handsinair@high@male_a@average@base"; const D4: &str = "ambient@scenarios@stand@dance@latin@med@male_a@average@base";
const D5: &str = "ambient@scenarios@stand@dance@rock@high@male_a@average@base"; const D6: &str = "ambient@scenarios@stand@dance@hiphop@high@male_a@average@base"; const D7: &str = "ambient@scenarios@stand@dance@techno@max@male_a@average@base"; const D8: &str = "ambient@scenarios@stand@dance@techno@cringe@high@male_a@average@base";
pub static DANCE: Set = Set { main: &[(D1, "base"), (D2, "base"), (D3, "base"), (D4, "base"), (D5, "base"), (D6, "base"), (D7, "base"), (D8, "base")], first: 0, soft: true, between: &[], every: (0.0, 0.0), things: &[], word: "Another dance", beats: &[] };
/// BACKSTAGE, the club at the pool deck: he takes over the turntables; X goes round the three ways the game's DJs have. The DJ of LegendaryClub86 steps aside.
const TL: &str = "ambient@scenarios@prop@djbooth@techno@male_a@average@idles@idle_lo"; const TM: &str = "ambient@scenarios@prop@djbooth@techno@male_a@average@idles@idle_med";
pub static DECKS: Set = Set { main: &[("ambient@scenarios@prop@djbooth@techno@male_a@average@base", "base"), ("ambient@scenarios@prop@djbooth@hiphop@male_a@average@base", "base"), ("ambient@scenarios@prop@djbooth@latin@male_a@average@base", "base")], first: 0, soft: false, between: &[(TM, "idle_d"), (TL, "idle_a"), (TM, "idle_e"), (TL, "idle_b"), (TM, "idle_f"), (TL, "idle_c")], every: (6.0, 11.0), things: &[], word: "Another groove", beats: &[] };
// The yacht and the chapel (LegendaryVenues114, 24 Dec 2026): in the sun with a glass, in the tub, a chair at the wedding.
const UP: &str = "ambient@scenarios@lying@beachchair@noarmrest@drink@male_a@average@idles@idle_prop"; const UL: &str = "ambient@scenarios@lying@beachchair@noarmrest@drink@male_a@average@idles@idle_lo";
pub static SUN: Set = Set { main: &[("ambient@scenarios@lying@beachchair@noarmrest@drink@male_a@average@base", "base")], first: 0, soft: false, between: &[(UP, "idle_g"), (UL, "idle_a"), (UP, "idle_h"), (UP, "idle_i"), (UL, "idle_b"), (UP, "idle_j")], every: (5.0, 11.0), things: &[Thing { model: "prop_am_drink_cocktail_03a", hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
const CP: &str = "ambient@scenarios@sit@chair@male_a@average@idles@idle_lo"; const CM: &str = "ambient@scenarios@sit@chair@male_a@average@idles@idle_med";
pub static CHAIR: Set = Set { main: &[("ambient@scenarios@sit@chair@male_a@average@base", "base")], first: 0, soft: false, between: &[(CP, "idle_a"), (CM, "idle_d"), (CP, "idle_b"), (CM, "idle_e"), (CP, "idle_c")], every: (9.0, 17.0), things: &[], word: "", beats: &[] };
/// The club's floor.
pub const CLUB: f32 = 4.47;
const fn decks(id: &'static str, x: f32) -> Place { Place { id, near: [x, 108.62, CLUB + 0.60], reach: 0.75, at: [-61.75, 108.38, CLUB + 0.60 + 1.03], look: 0.0, ask: "Take over the turntables", off: "Hand back to the DJ", set: &DECKS } }
const fn clubstool(id: &'static str, d: f32) -> Place { Place { id, near: [-63.50, d, CLUB], reach: 0.55, at: [-64.16, d, CLUB + 0.45], look: QUARTER, ask: "Have a drink at the bar", off: "Get up", set: &DRINK } }
/// On his back in a cabana; X turns him over (30 Dec 2026).
pub static SUNBATHE: Set = Set { main: &[("ambient@scenarios@lying@beachchair@flat@sunbathe@faceup@male_a@average@base", "base"), ("ambient@scenarios@lying@beachchair@flat@sunbathe@facedown@male_a@average@base", "base")], first: 0, soft: false, between: &[], every: (0.0, 0.0), things: &[], word: "Turn over", beats: &[] };
const fn cabana(id: &'static str, near: V, at: V, look: f32) -> Place { Place { id, near, reach: 0.95, at, look, ask: "Lie down", off: "Get up", set: &SUNBATHE } }
/// A lounger on a shelf in a pool, with a cocktail; the other pair on each shelf is the guests' (30 Dec 2026).
const fn ledge(id: &'static str, near: V, at: V, look: f32) -> Place { Place { id, near, reach: 0.80, at, look, ask: "Lie down in the sun", off: "Get up", set: &SUN } }
const fn floor(id: &'static str, x: f32, d: f32, z: f32, reach: f32, look: f32) -> Place { Place { id, near: [x, d, z], reach, at: [x, d, z + 1.03], look, ask: "Dance", off: "Stop dancing", set: &DANCE } }
/// The Sky Bar on the roof of the west wing (24 Dec 2026): the DJ's desk, two stools, a seat at the fire, the glass over the lagoon, the jewelled floor. The people of LegendarySky107 leave these places free.
pub const SKY: f32 = 31.26; /// The yacht's main deck.
pub const LEGEND: f32 = 4.85;
const fn skydecks(id: &'static str, x: f32) -> Place { Place { id, near: [x, 90.72, SKY], reach: 0.72, at: [-60.89, 91.00, SKY + 1.03], look: BACK, ask: "Take over the turntables", off: "Hand back to the DJ", set: &DECKS } }
const fn skystool(id: &'static str, d: f32) -> Place { Place { id, near: [-62.72, d, SKY], reach: 0.48, at: [-63.42, d, SKY + 0.44], look: QUARTER, ask: "Have a drink at the bar", off: "Get up", set: &DRINK } }
/// A shake at the bar of the gym, drunk where he stands: the way the game's own people drink theirs, with its own bottle.
const HS: &str = "ambient@scenarios@stand@proteinshake@male_a@average@idles@idle_prop"; const HI: &str = "ambient@scenarios@stand@proteinshake@male_a@average@idles@idle_lo";
pub static SHAKE: Set = Set { main: &[("ambient@scenarios@stand@proteinshake@male_a@average@base", "base")], first: 0, soft: true, between: &[(HS, "idle_g"), (HS, "idle_h"), (HI, "idle_a"), (HS, "idle_i"), (HI, "idle_b"), (HS, "idle_j")], every: (2.2, 4.5), things: &[Thing { model: SHAKERS[0], hold: Hold::Right, off: NONE, turn: NONE }], word: "", beats: &[] };
/// What he gets at the bar in the gym: the house's own shakers, as large as the game's bottle that these movements were made for and standing on the same spot (that one
/// cannot be loaded). Midnight chocolate, wild berry, sunrise citrus: a different one every time.
pub const SHAKERS: [&str; 3] = ["legendary_152_shaker_ink", "legendary_152_shaker_coral", "legendary_152_shaker_aqua"];
pub fn shake(s: &Set) -> bool { std::ptr::eq::<Set>(s, &SHAKE) }
/// The furniture of his own suite: the seat of a sofa (he is 0.33 lower than the cushion: seen live), a sunbed on the terrace.
const fn home(id: &'static str, near: V, at: V, look: f32, ask: &'static str, set: &'static Set) -> Place { Place { id, near, reach: 0.66, at, look, ask, off: "Get up", set } }
/// A stool of the suite's bar: its foot, the cushion 0.796 m up (his root is 0.34 lower than the cushion: seen live).
const fn stool(id: &'static str, x: f32) -> Place { Place { id, near: [x, 95.55, SUITE], reach: 0.70, at: [x, 96.12, SUITE + 0.456], look: BACK, ask: "Have a drink at the bar", off: "Get up", set: &DRINK } }
#[allow(dead_code)] const fn ride(id: &'static str, x: f32, side: f32) -> Place { Place { id, near: [x + side, 29.72, HALL], reach: 0.80, at: [x, 30.00, HALL + 1.08], look: BACK, ask: "Ride the bike", off: "Get off", set: &RIDE } }
const fn mat(id: &'static str, x: f32, d: f32) -> Place { Place { id, near: [x, d - 0.2, HALL], reach: 0.75, at: [x, d, HALL + 1.04], look: BACK, ask: "Work out on the mat", off: "Get up", set: &MAT } }
pub static PLACES: [Place; 116] = [
    floor("dance1", -4.66, 51.49, 4.495, 2.2, 118.0), floor("dance2", 103.6, 23.3, 12.03, 2.6, 0.0),
    stool("bar1", -65.35), stool("bar2", -64.62), stool("bar3", -63.89),
    // The treadmills, the bikes, the bench, the rack, the cables, the pulldown, the leg press, the kettlebells, the curls and the lift from the floor are the game's own since 29 December 2026: they stand in its
    // map now (models/gym142), and its own workouts run there, with the weight to choose, both triggers to lift and what they do for his strength and stamina.
    mat("mat1", 28.95, 28.0), mat("mat2", 27.05, 28.0), mat("mat3", 28.95, 25.9), mat("mat4", 27.05, 25.9),
    sofa("su1sofa", 0), sofa("su2sofa", 1), sofa("su3sofa", 2), bed("su1bed", 0), bed("su2bed", 1), bed("su3bed", 2), bar("su1bar", 0), bar("su2bar", 1), bar("su3bar", 2), rail("su1rail", 0), rail("su2rail", 1), rail("su3rail", 2),
    floor("dance3", -57.83, 99.55, 23.60, 1.0, 0.0),
    clubstool("club1", 97.36), clubstool("club2", 99.24), floor("dance4", -62.04, 102.75, CLUB, 0.90, 0.0), decks("decks1", -60.50), decks("decks2", -63.00),
    // THE BOARD, the sportsbook: the recliner in the middle of the front row, a stool at its bar
    Place { id: "board1", near: [-57.10, 59.99, CLUB + 0.15], reach: 0.66, at: [-56.21, 60.41, CLUB + 0.30], look: 1.129, ask: "Lie back and watch the game", off: "Get up", set: &SCREEN },
    Place { id: "board2", near: [-51.17, 64.26, CLUB], reach: 0.55, at: [-51.45, 64.85, CLUB + 0.45], look: 2.700, ask: "Have a drink at the bar", off: "Get up", set: &DRINK },
    Place { id: "vip", near: [-58.92, 94.68, CLUB + 0.30], reach: 0.62, at: [-57.46, 94.37, CLUB + 0.435], look: 1.918, ask: "Sit down with a drink", off: "Get up", set: &SOFA },
    Place { id: "su3bath", near: [sx(6.80), sd(2, 1.50), SIX + 0.14], reach: 0.72, at: [sx(7.62), 104.93, SIX + 0.89], look: BACK, ask: "Take a bath", off: "Get out", set: &BATH },
    skydecks("skydecks1", -59.50), skydecks("skydecks2", -62.28), skystool("sky1", 96.68), skystool("sky2", 97.67), floor("skydance", -60.62, 96.33, 31.312, 0.95, 0.0),
    Place { id: "skyfire", near: [-63.70, 111.85, SKY], reach: 0.60, at: [-63.909, 112.636, SKY + 0.152], look: -0.237, ask: "Sit down at the fire", off: "Get up", set: &SOFA },
    Place { id: "skyrail", near: [-58.20, 113.30, SKY], reach: 0.60, at: [-58.20, 113.58, SKY + 1.03], look: BACK, ask: "Enjoy the view", off: "Step back", set: &RAIL },
    // "The Legend" at Pier 08: a stool at the bar, the sofa in the saloon, a sunbed on the upper deck, a seat in the tub, the rail at the stern, the deck before the DJ; "The Little Legend": a chair in the second row
    Place { id: "lgstool", near: [86.80, 109.50, LEGEND], reach: 0.50, at: [86.02, 109.50, LEGEND + 0.434], look: QUARTER, ask: "Have a drink at the bar", off: "Get up", set: &DRINK },
    Place { id: "lgsofa", near: [86.78, 102.02, 5.75], reach: 0.42, at: [85.98, 102.02, 5.891], look: -QUARTER, ask: "Sit down with a drink", off: "Get up", set: &SOFA },
    Place { id: "lgsun", near: [85.97, 99.70, 8.60], reach: 0.55, at: [85.97, 100.80, 8.72], look: 0.0, ask: "Lie down in the sun", off: "Get up", set: &SUN },
    // his own tub on the penthouse terrace (25 Dec 2026), looking out over the pools; ring to sit on 0.33 above the terrace, water 0.64
    // (28 Dec 2026, "players arm going through hottub": rim 0.77 to 0.88 m from the middle, 0.753 high; so far in that his right elbow lies on it, between two of the cushions)
    Place { id: "phtub", near: [-55.90, 91.90, SUITE], reach: 0.75, at: [-55.0154, 90.975, SUITE + 0.858], look: -1.3963, ask: "Get in the hot tub", off: "Get out", set: &BATH },
    // everything in his own suite one can sit or lie on (31 December 2026, "I also cant sit on any furniture or go to sleep in the bed"); every number looked at live
    Place { id: "phbed", near: [-60.66, 107.72, SUITE], reach: 0.72, at: [-59.60, 108.13, SUITE + 1.67], look: 0.0, ask: "Lie down", off: "Get up", set: &PILLOW },
    home("phsofa", [-59.98, 101.22, SUITE], [-59.25, 100.52, SUITE + 0.14], BACK, "Sit down with a drink", &SOFA), home("phmedia", [-59.80, 91.86, SUITE], [-59.75, 92.95, SUITE + 0.10], 0.0, "Sit down and watch", &SCREEN),
    home("phfire1", [-55.74, 98.02, SUITE], [-54.90, 97.68, SUITE + 0.14], BACK, "Sit down at the fire", &SOFA), home("phfire2", [-55.74, 99.38, SUITE], [-54.90, 99.74, SUITE + 0.14], 0.0, "Sit down at the fire", &SOFA),
    home("phsun1", [-55.80, 103.12, SUITE], [-54.70, 103.12, SUITE + 0.05], -QUARTER, "Lie down with a drink", &SUN), home("phsun2", [-55.80, 104.88, SUITE], [-54.70, 104.88, SUITE + 0.05], -QUARTER, "Lie down with a drink", &SUN),
    // the shake bar of the gym; whoever stands behind it is one of LegendaryFloor41's people
    Place { id: "shake", near: [28.40, 23.62, HALL], reach: 1.15, at: [28.40, 23.62, HALL + 1.03], look: 0.0, ask: "Buy a protein shake   $8", off: "Finish", set: &SHAKE },
    Place { id: "lgtub", near: [91.60, 110.40, LEGEND], reach: 0.60, at: [90.48, 110.40, LEGEND + 0.256], look: QUARTER, ask: "Get in", off: "Get out", set: &SPA },
    Place { id: "lgrail", near: [88.60, 112.30, LEGEND], reach: 0.60, at: [88.60, 112.46, LEGEND + 1.03], look: BACK, ask: "Enjoy the view", off: "Step back", set: &RAIL },
    floor("lgdance", 88.75, 107.95, LEGEND, 0.55, 0.0),
    Place { id: "pew", near: [-62.84, 162.35, 4.60], reach: 0.55, at: [-63.57, 161.55, 4.76], look: QUARTER, ask: "Sit down", off: "Get up", set: &CHAIR },
    // --- a seat for him at every bar (barseats136.py)
    Place { id: "hall1", near: [0.871, -16.966, 2.30], reach: 0.50, at: [0.740, -16.360, 2.7600], look: 2.9279, ask: "Have a drink at the bar", off: "Get up", set: &DRINK },
    Place { id: "hall2", near: [-4.227, -13.336, 2.30], reach: 0.50, at: [-3.610, -13.280, 2.7600], look: -1.6620, ask: "Have a drink at the bar", off: "Get up", set: &DRINK },
    Place { id: "deck1a", near: [-40.988, 108.951, 4.45], reach: 0.52, at: [-41.600, 109.050, 4.9100], look: 1.7312, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck1b", near: [-46.853, 105.988, 4.45], reach: 0.52, at: [-46.570, 106.540, 4.9100], look: -2.6675, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck2a", near: [-15.428, 121.751, 4.45], reach: 0.52, at: [-16.040, 121.850, 4.9100], look: 1.7312, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck2b", near: [-21.293, 118.788, 4.45], reach: 0.52, at: [-21.010, 119.340, 4.9100], look: -2.6675, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck3a", near: [22.152, 106.451, 4.45], reach: 0.52, at: [21.540, 106.550, 4.9100], look: 1.7312, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck3b", near: [16.287, 103.488, 4.45], reach: 0.52, at: [16.570, 104.040, 4.9100], look: -2.6675, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck4a", near: [40.302, 73.561, 4.45], reach: 0.52, at: [39.690, 73.660, 4.9100], look: 1.7312, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck4b", near: [34.437, 70.598, 4.45], reach: 0.52, at: [34.720, 71.150, 4.9100], look: -2.6675, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck5a", near: [80.472, 100.331, 4.45], reach: 0.52, at: [79.860, 100.430, 4.9100], look: 1.7312, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "deck5b", near: [74.607, 97.368, 4.45], reach: 0.52, at: [74.890, 97.920, 4.9100], look: -2.6675, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "beach1", near: [-31.555, 79.150, 4.55], reach: 0.46, at: [-31.555, 79.770, 5.0045], look: -3.1416, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "beach2", near: [-28.825, 79.150, 4.55], reach: 0.46, at: [-28.825, 79.770, 5.0045], look: -3.1416, ask: "Have a drink at the bar", off: "Get up", set: &DRINK_SUN },
    Place { id: "beach3", near: [-32.814, 73.913, 4.55], reach: 0.50, at: [-32.814, 73.293, 4.7060], look: -3.1416, ask: "Sit down with a drink", off: "Get up", set: &SOFA },
    Place { id: "hl1", near: [92.890, 22.440, 12.03], reach: 0.50, at: [92.890, 23.100, 12.2900], look: -3.1416, ask: "Have a drink at the bar", off: "Get up", set: &SOFA },
    Place { id: "hl2", near: [94.100, 22.440, 12.03], reach: 0.50, at: [94.100, 23.100, 12.2900], look: -3.1416, ask: "Have a drink at the bar", off: "Get up", set: &SOFA },
    // --- end of the bars
    // --- the cabanas (cabins144.py)
    cabana("cab01", [-4.365, 100.939, 4.610], [-3.546, 99.844, 4.7900], 2.3972),
    cabana("cab02", [-0.769, 106.459, 4.610], [0.121, 105.421, 4.7900], 2.3301),
    cabana("cab03", [3.885, 114.410, 4.610], [4.801, 113.394, 4.7900], 2.3050),
    cabana("cab04", [7.586, 120.659, 4.610], [8.416, 119.573, 4.7900], 2.3867),
    cabana("cab05", [13.247, 126.417, 4.610], [13.632, 125.105, 4.7900], 2.7529),
    cabana("cab06", [20.058, 128.404, 4.610], [20.295, 127.057, 4.7900], 2.8654),
    cabana("cab07", [26.276, 132.157, 4.610], [26.367, 130.793, 4.7900], 2.9724),
    cabana("cab08", [32.980, 133.450, 4.610], [32.892, 132.086, 4.7900], 3.1031),
    cabana("cab09", [40.048, 133.048, 4.610], [39.651, 131.740, 4.7900], -2.9500),
    cabana("cab10", [46.425, 130.932, 4.610], [45.854, 129.690, 4.7900], -2.8134),
    cabana("cab11", [53.101, 127.459, 4.610], [52.387, 126.293, 4.7900], -2.6947),
    cabana("cab12", [59.136, 123.237, 4.610], [58.288, 122.164, 4.7900], -2.5751),
    cabana("cab13", [64.322, 118.206, 4.610], [63.271, 117.331, 4.7900], -2.3674),
    cabana("cab14", [68.815, 111.899, 4.610], [67.651, 111.181, 4.7900], -2.2267),
    cabana("cab15", [78.819, 90.489, 4.610], [77.459, 90.349, 4.7900], -1.7760),
    cabana("cab16", [80.159, 81.298, 4.610], [78.793, 81.354, 4.7900], -1.6326),
    cabana("cab17", [80.969, 74.430, 4.610], [79.602, 74.424, 4.7900], -1.6778),
    cabana("cab18", [92.218, 139.389, 4.610], [93.333, 140.181, 4.7900], 0.8510),
    cabana("cab19", [96.172, 131.905, 4.610], [97.350, 132.600, 4.7900], 0.9352),
    cabana("cab20", [99.472, 124.487, 4.610], [100.694, 125.101, 4.7900], 1.0027),
    cabana("cab21", [102.675, 118.222, 4.610], [103.928, 118.768, 4.7900], 1.0580),
    cabana("cab22", [104.954, 108.819, 4.610], [106.252, 109.250, 4.7900], 1.1473),
    cabana("cab23", [106.677, 101.218, 4.610], [108.025, 101.446, 4.7900], 1.3007),
    cabana("cab24", [107.436, 93.969, 4.610], [108.802, 94.000, 4.7900], 1.4453),
    cabana("cab25", [107.617, 84.188, 4.610], [108.983, 84.132, 4.7900], 1.5090),
    cabana("cab26", [107.480, 76.533, 4.610], [108.846, 76.598, 4.7900], 1.4207),
    cabana("cab27", [45.980, 60.530, 4.610], [45.840, 59.170, 4.7900], 3.1416),
    cabana("cab28", [52.784, 57.470, 4.610], [52.644, 56.110, 4.7900], 3.1416),
    cabana("cab29", [59.588, 56.705, 4.610], [59.448, 55.345, 4.7900], 3.1416),
    cabana("cab30", [66.392, 57.470, 4.610], [66.252, 56.110, 4.7900], 3.1416),
    cabana("cab31", [73.196, 60.530, 4.610], [73.056, 59.170, 4.7900], 3.1416),
    cabana("pier1", [79.578, 133.422, 4.400], [79.504, 134.719, 4.7300], -0.0569),
    cabana("pier2", [73.085, 142.132, 4.400], [72.807, 143.402, 4.7300], -0.2152),
    cabana("pier3", [65.629, 149.091, 4.400], [65.162, 150.305, 4.7300], -0.3670),
    cabana("pier4", [-20.618, 132.353, 4.400], [-21.814, 131.842, 4.7300], -1.9750),
    cabana("pier5", [-10.572, 145.219, 4.400], [-11.807, 144.815, 4.7300], -1.8874),
    // --- end of the cabanas
    // --- the loungers in the pools (pool146.py)
    ledge("pool1", [56.721, 82.229, 4.100], [56.004, 82.581, 3.8600], -0.1415),
    ledge("pool2", [53.652, 81.792, 4.100], [54.242, 82.330, 3.8600], -0.1415),
    ledge("pool3", [-7.776, 63.262, 4.100], [-8.162, 63.962, 3.8600], 0.4693),
    ledge("pool4", [-10.541, 64.664, 4.100], [-9.749, 64.767, 3.8600], 0.4693),
    ledge("pool5", [19.468, 64.554, 4.100], [20.256, 64.425, 3.8600], 2.7051),
    ledge("pool6", [22.277, 65.864, 4.100], [21.869, 65.177, 3.8600], 2.7051),
    ledge("pool7", [-22.079, 144.542, 4.100], [-22.020, 145.339, 3.8600], -0.8990),
    ledge("pool8", [-20.149, 146.969, 4.100], [-20.912, 146.732, 3.8600], -0.8990),
    ledge("pool9", [91.964, 63.527, 4.100], [91.166, 63.524, 3.8600], -2.5471),
    // --- end of the loungers
];
/// The place he is asked about here: the nearest within reach, on the same floor.
pub fn asked(p: V) -> Option<usize> { PLACES.iter().enumerate().filter(|(_, u)| (p[2] - u.near[2]).abs() < 1.0).map(|(i, u)| (i, (p[0] - u.near[0]).hypot(p[1] - u.near[1]) - u.reach)).filter(|a| a.1 < 0.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn every_place_asks_for_itself_and_stands_by_its_machine() {
        for (i, u) in PLACES.iter().enumerate() { assert_eq!(asked(u.near), Some(i), "{}", u.id); let g = (u.at[0] - u.near[0]).hypot(u.at[1] - u.near[1]); assert!(g < if u.id.contains("decks") || u.id == "vip" { 1.55 } else if u.id.contains("tub") { 1.35 } else if u.id.starts_with("cab") || u.id.starts_with("pier") { 1.45 } else { 1.2 }, "{} {g}", u.id); assert!(u.set.first < u.set.main.len() && (u.set.between.is_empty() || u.set.every.0 > 2.0)); }
        assert!(asked([0.0, 0.0, 7.03]).is_none());
    }
    #[test] fn the_ways_to_look_are_the_games_own_headings() {
        // measured at the game's own machines: riders 160 degrees, before the racks 70
        for (n, want) in [("bar1", 160.0f32)] { let u = PLACES.iter().find(|u| u.id == n).unwrap(); let h = heading(u.look).to_degrees().rem_euclid(360.0); assert!((h - want).abs() < 0.1, "{n} {h}"); }
    }
    #[test] fn everything_he_can_hold_has_its_number() {
        // a name without a number made the whole script wait 300 pictures, twice, and his hand stayed empty (the shakers, 31 December 2026)
        for u in &PLACES { for t in u.set.things { assert!(crate::keys::key(t.model) != 0, "{} {}", u.id, t.model); } }
        for s in SHAKERS { assert!(crate::keys::key(s) != 0, "{s}"); }
    }
    #[test] fn the_clips_are_the_games() {
        // the list of the game's clips, when it is at hand (ViceHook's menu/cliplist.h)
        let Ok(l) = std::fs::read_to_string("cliplist.h") else { return };
        for u in &PLACES { for (d, c) in u.set.main.iter().chain(u.set.between) { let row = l.lines().find(|r| r.contains(&format!("{{\"{d}\","))).unwrap_or_else(|| panic!("no folder {d}")); assert!(row.split('"').nth(3).unwrap().split('|').any(|n| n == *c), "{d} {c}"); } }
    }
}

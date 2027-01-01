//! He takes a shower: the order of things, without the game. The game has its own way of washing (people rinse the sand off under the showers
//! on the beach); here he is put under the rain panel in a short dark moment, the water comes, he washes until he has had enough, gets wet
//! from head to foot, and steps out again before the water stops.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Step { Out, Closing, Washing, Leaving }
/// What the game has to be told now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Do { Nothing, Enter, Again, Leave, Done }
pub struct Bath { pub step: Step, t: f32, idle: f32, tries: u8, pub wet: f32 }
impl Default for Bath { fn default() -> Self { Bath { step: Step::Out, t: 0.0, idle: 0.0, tries: 0, wet: 0.0 } } }
const DARK: f32 = 0.24;
impl Bath {
    pub fn on(&self) -> bool { self.step != Step::Out }
    pub fn begin(&mut self) -> bool { if self.on() { return false } *self = Bath { step: Step::Closing, ..Bath::default() }; true }
    /// One picture later. `washes`: the game says that he is at it. `enough`: he wants out.
    pub fn tick(&mut self, dt: f32, washes: bool, enough: bool) -> Do {
        self.t += dt;
        match self.step {
            Step::Out => Do::Nothing,
            Step::Closing => if self.t >= DARK + 0.04 { self.step = Step::Washing; self.t = 0.0; Do::Enter } else { Do::Nothing },
            Step::Washing => {
                self.wet = (self.wet + dt / 5.0).min(1.0); if washes { self.idle = 0.0; } else { self.idle += dt; }
                if enough && self.t > 0.5 { self.step = Step::Leaving; self.t = 0.0; self.idle = 0.0; return Do::Leave }
                // the game did not begin: asked once more, then he simply stands under the water
                if self.idle > 2.5 && self.tries < 2 { self.tries += 1; self.idle = 0.0; return Do::Again }
                Do::Nothing
            }
            Step::Leaving => if self.t > 4.0 || self.t > 0.9 && !washes { *self = Bath::default(); Do::Done } else { Do::Nothing },
        }
    }
    /// He is held in his place: not while he only stands there because the game would not begin.
    pub fn holds(&self) -> bool { matches!(self.step, Step::Closing | Step::Leaving) || self.step == Step::Washing && self.tries < 2 }
    /// How dark the picture is, 0 to 1.
    pub fn dark(&self) -> f32 { match self.step { Step::Closing => (self.t / DARK).clamp(0.004, 1.0), Step::Washing => (1.0 - (self.t - 0.75) / 0.45).clamp(0.0, 1.0), _ => 0.0 } }
}
/// What he washes, as in the game's own bathrooms ("Its not the full actual game code thats arleady in the game", 31 Dec 2026): he stands under the water, washes his hair, one arm, the
/// other, his chest, and there is a way from each to each other. It all goes round by itself until he takes it into his own hands: then he stays at what he has chosen.
/// Everything by the numbers the game knows its recordings by; a man's and a woman's.
pub const FOLDER: [u64; 2] = [0x7921176B, 0x53A7ECB9]; pub const WORDS: [&str; 5] = ["Rinse off", "Wash your hair", "Wash your left arm", "Wash your right arm", "Wash your chest"];
const AT: [[[u64; 4]; 5]; 2] = [
    [[0xC2C20D27, 0xAE44BF3E, 0x2FCB2E6A, 0x4DF22623], [0x52F75F98, 0x99CA01B6, 0x52F75F98, 0x99CA01B6], [0x938353FE, 0x3017D554, 0x938353FE, 0x3017D554], [0x55A2ED82, 0x89B4251F, 0x55A2ED82, 0x89B4251F], [0x8BCD1467, 0xA033505A, 0x8BCD1467, 0xA033505A]],
    [[0xA7FF8EE5, 0xCCFE37B0, 0xB2659E85, 0x73A5287A], [0x1DA99D8C, 0xC4652DCE, 0x1DA99D8C, 0xC4652DCE], [0xA665FA48, 0x9176565D, 0xA665FA48, 0x9176565D], [0x54C5011C, 0x60C698F8, 0x54C5011C, 0x60C698F8], [0xCAAADD9A, 0x9CBDD579, 0xCAAADD9A, 0x9CBDD579]]];
/// From one (the line) to another (the column); 0: the hands find it by themselves.
const WAY: [[[u64; 5]; 5]; 2] = [
    [[0, 0x8BCADD48, 0, 0, 0x39B46530], [0x68126486, 0, 0x1A13BE37, 0x5B317E1D, 0x746B92A4], [0x410FC6EE, 0x059202EB, 0, 0xDD6DCA60, 0x9A843C64], [0x1D52BC42, 0x56CF5BAF, 0x6A8E700F, 0, 0xF9AEA84D], [0xBC12595F, 0xB9C133E5, 0xC48FAD3E, 0x367EF7C7, 0]],
    [[0, 0x3A0C502F, 0, 0, 0x45EE9926], [0xAE5DFF9B, 0, 0xDC63617B, 0xF6DF0439, 0xDF6B9284], [0xA628F9E4, 0xE8DD25D0, 0, 0x7363071D, 0x38C464C8], [0x757FA1C1, 0xF20A80C1, 0x3364069B, 0, 0x1030E222], [0x8736CCA9, 0xE2B12125, 0x1260DE02, 0xF2A49EBA, 0]]];
/// He first only stands under the water, and the recording of that is eighteen seconds long: after this many he begins to wash.
const STANDS: f32 = 2.2;
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct Wash { whose: usize, part: usize, from: usize, n: usize, going: bool, first: bool, his: bool }
impl Wash {
    pub fn new(whose: usize) -> Wash { Wash { whose: whose.min(1), part: 0, from: 0, n: 0, going: false, first: true, his: false } }
    pub fn clip(&self) -> u64 { if self.going { WAY[self.whose][self.from][self.part] } else { AT[self.whose][self.part][self.n % 4] } }
    /// How long he may be at this one at most.
    pub fn most(&self) -> f32 { if self.first && !self.going { STANDS } else { 30.0 } }
    fn to(&mut self, part: usize) { self.from = self.part; self.part = part; self.n = if part == 0 { 1 } else { 0 }; self.going = WAY[self.whose][self.from][part] != 0; self.first = false; }
    /// The one he is at has come to its end.
    pub fn over(&mut self) {
        if self.going { self.going = false; return }
        if self.his { self.n = if self.part == 0 { [1, 2, 3, 0][self.n % 4] } else { self.n + 1 }; return }
        let times = [2, 2, 1, 1, 1][self.part]; if !self.first && self.n + 1 < times + (self.part == 0) as usize { self.n += 1; return } self.to((self.part + 1) % 5);
    }
    /// He chooses for himself: the next thing.
    pub fn choose(&mut self) { self.his = true; self.to((self.part + 1) % 5); }
    pub fn next(&self) -> &'static str { WORDS[(self.part + 1) % 5] }
}
#[cfg(test)]
mod tests {
    use super::*; const F: f32 = 1.0 / 60.0;
    #[test] fn he_goes_in_washes_gets_wet_and_comes_out_again() {
        let mut b = Bath::default(); assert_eq!(b.tick(F, false, false), Do::Nothing); assert!(b.begin() && !b.begin()); let mut said = vec![]; let mut t = 0.0; let mut darkest = 0f32;
        while t < 30.0 { let washes = t > 1.2 && t < 21.5; let d = b.tick(F, washes, t > 20.0 && t < 20.1); if d != Do::Nothing { said.push((d, t)); } darkest = darkest.max(b.dark()); if t > 1.5 && t < 20.0 { assert_eq!(b.dark(), 0.0); assert!(b.holds()); } if t > 7.0 && t < 20.0 { assert_eq!(b.wet, 1.0); } t += F; }
        assert_eq!(said.iter().map(|s| s.0).collect::<Vec<_>>(), [Do::Enter, Do::Leave, Do::Done]); assert_eq!(darkest, 1.0); assert!((0.2..0.4).contains(&said[0].1) && (21.0..22.0).contains(&said[2].1)); assert!(!b.on());
    }
    #[test] fn he_washes_all_over_and_what_he_wants() {
        for whose in 0..2 {
            let mut w = Wash::new(whose); let mut said = vec![w.clip()]; assert!(w.most() < 3.0); for _ in 0..40 { w.over(); assert_ne!(w.clip(), 0); said.push(w.clip()); assert!(w.most() > 20.0); }
            assert!(said.windows(2).all(|p| p[0] != p[1]), "{said:X?}"); for part in 0..5 { assert!(said.iter().any(|c| AT[whose][part].contains(c)), "{part}"); } assert_eq!(said[1], WAY[whose][0][1]);
            // his own choice: every way there is, and then he stays at it
            let mut w = Wash::new(whose); w.over(); for k in 0..15 { let from = w.part; assert_eq!(w.next(), WORDS[(from + 1) % 5]); w.choose(); assert_eq!(w.part, (from + 1) % 5); assert_ne!(w.clip(), 0); if k % 3 == 0 { for _ in 0..9 { let was = w.clip(); w.over(); assert_eq!(w.part, (from + 1) % 5); assert_ne!(w.clip(), was); } } }
        }
        let mut all: Vec<u64> = WAY.iter().flatten().flatten().copied().filter(|&c| c != 0).collect(); let n = all.len(); all.sort(); all.dedup(); assert_eq!((n, all.len()), (36, 36));
    }
    #[test] fn a_game_that_will_not_begin_is_asked_twice_and_lets_him_go() {
        let mut b = Bath::default(); b.begin(); let mut said = vec![]; for _ in 0..1200 { let d = b.tick(F, false, false); if d != Do::Nothing { said.push(d); } } assert_eq!(said, [Do::Enter, Do::Again, Do::Again]); assert!(b.on() && !b.holds());
        assert_eq!(b.tick(F, false, true), Do::Leave); let mut n = 0; while b.on() { b.tick(F, false, false); n += 1; assert!(n < 400); }
    }
}

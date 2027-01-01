//! The Final Table: a tournament at one table. Six players, one entry each, no way back in; the blinds go up every three hands,
//! and whoever has everything at the end wears the bracelet. The champion of the house plays along. If one of the others takes his
//! last chips he sits down again with new ones: only the player himself can send him home.
//!
//! The chips of the rules are small numbers, as at the money tables. On the big screen and in every text one of them counts UNIT.
use super::*;

pub const UNIT: u32 = 500;
/// The entry in dollars, and what the first three take home of the six entries.
pub const ENTRY: u32 = 5_000;
pub const PRIZES: [u32; 3] = [20_000, 7_000, 3_000];
/// The champion's seat, and what he comes back with.
pub const CHAMP: usize = 3;
const AGAIN: u32 = 3_000;
/// Small and big blind, three hands each.
pub const LEVELS: [(u32, u32); 14] = [(50, 100), (75, 150), (100, 200), (150, 300), (200, 400), (300, 600), (400, 800), (500, 1000), (750, 1500), (1000, 2000), (1500, 3000), (2000, 4000), (3000, 6000), (4000, 8000)];
pub const LONG: u32 = 3;
/// Who sits there, by the seats of the game (1 is the player's left neighbour), how he plays and what he brings.
pub const CAST: [(&[u8], Style, u32); SEATS] = [(b"You", Style::Tight, 4_000), (b"Lola", Style::Maniac, 3_500), (b"Walt", Style::Rock, 3_000), (b"The Champ", Style::Champ, 6_000), (b"Mia", Style::Tight, 4_000), (b"Dex", Style::Loose, 3_500)];

pub static FINAL: Stakes = Stakes { name: b"The Final Table", small: LEVELS[0].0, big: LEVELS[0].1, min_buy: ENTRY, max_buy: ENTRY, spots: [Spot::new(0, b"Take your seat", Odds::EVEN, 1, ENTRY, ENTRY)], chips: [ENTRY; 3] };

/// What the champion has seen of the player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Read { pub acts: u32, pub raises: u32, pub faced: u32, pub folds: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tour {
    /// Hands dealt so far.
    pub hand: u32,
    /// The place everybody finished in, 0 as long as he plays.
    pub place: [u8; SEATS],
    /// How often the champion sat down again.
    pub back: u8,
    /// The house invites the player: the next entry costs nothing.
    pub ticket: bool,
    pub begun: bool,
    pub over: bool,
    /// What the player takes home, in dollars.
    pub prize: u32,
    /// What everybody had when the hand began.
    pub had: [u32; SEATS],
    /// Who lost his last chips in the hand that has just ended, one bit a seat (the champion too, when he comes back).
    pub fell: u8,
    pub read: Read,
}

impl Tour {
    pub fn new(ticket: bool, read: Read) -> Tour { Tour { hand: 0, place: [0; SEATS], back: 0, ticket, begun: false, over: false, prize: 0, had: [0; SEATS], fell: 0, read } }
    /// The level of the hand that is played, or of the next one between hands.
    pub fn level(&self) -> usize { ((self.hand.max(1) - 1) / LONG) as usize }
    pub fn blinds(&self) -> (u32, u32) { LEVELS[self.level().min(LEVELS.len() - 1)] }
    pub fn left(&self) -> usize { self.place.iter().filter(|p| **p == 0).count() }
    pub fn winner(&self) -> Option<usize> { if self.over { self.place.iter().position(|&p| p == 1) } else { None } }
}

/// The place as it is said: 1st to 6th.
pub fn ordinal(p: u8) -> &'static [u8] { match p { 1 => b"1st", 2 => b"2nd", 3 => b"3rd", 4 => b"4th", 5 => b"5th", _ => b"6th" } }

impl Holdem {
    pub fn tournament(seed: u64, ticket: bool, read: Read) -> Self {
        let mut h = Holdem::new(&FINAL, seed);
        h.tour = Some(Tour::new(ticket, read)); h.line_up(); h
    }
    /// Everybody in his chair with his chips; the player's come with his entry.
    fn line_up(&mut self) {
        for (i, &(name, style, stack)) in CAST.iter().enumerate() { self.seats[i] = Seat { name, style: if i == PLAYER { None } else { Some(style) }, stack: if i == PLAYER { 0 } else { stack }, ..Seat::EMPTY }; }
        self.phase = Phase::Idle; self.shown = 0; self.outcome.clear(); self.said = [LogLine::new(); 2]; self.bots_in = 0; self.bots_out = 0;
        self.button = self.rng.below(SEATS as u32) as usize;
    }
    /// A new tournament begins: the player's entry is paid.
    pub(super) fn sit_down(&mut self) {
        self.line_up();
        let read = self.tour.as_ref().map_or(Read::default(), |t| t.read);
        self.tour = Some(Tour { begun: true, ..Tour::new(false, read) });
        self.seats[PLAYER].stack = CAST[PLAYER].2;
    }
    /// Somebody still plays (or it is no tournament).
    pub(super) fn plays(&self, i: usize) -> bool { self.tour.as_ref().map_or(true, |t| t.place[i] == 0) }
    /// An amount as this table says it: dollars, or the big numbers of the tournament.
    pub fn money(&self, l: &mut LogLine, v: u32) {
        if self.tour.is_none() { l.dollars(v as i64); return; }
        let mut d = LogLine::new(); d.dollars(v as i64 * UNIT as i64); l.text(&d.bytes()[1..]);
    }
    /// The hand is over: who has nothing left is out, in the order of what he had before it.
    pub(super) fn count_out(&mut self) {
        let won = self.seats.map(|s| s.won); let stacks = self.seats.map(|s| s.stack);
        let Some(t) = self.tour.as_mut() else { return };
        let mut gone: [usize; SEATS] = [0; SEATS]; let mut n = 0;
        for i in 0..SEATS { if t.place[i] == 0 && stacks[i] == 0 { gone[n] = i; n += 1; } }
        t.fell = gone[..n].iter().fold(0, |a, &i| a | 1 << i);
        // the champion comes back unless the player was among those who took his chips, or the player goes home himself
        let returns = stacks[CHAMP] == 0 && t.place[CHAMP] == 0 && won[PLAYER] == 0 && stacks[PLAYER] > 0;
        if returns { let k = gone[..n].iter().position(|&i| i == CHAMP).unwrap(); gone.copy_within(k + 1..n, k); n -= 1; t.back = t.back.saturating_add(1); }
        // the shortest stack takes the lowest place
        gone[..n].sort_unstable_by_key(|&i| (t.had[i], i));
        for &i in &gone[..n] { t.place[i] = t.left() as u8; }
        if t.left() == 1 { let w = t.place.iter().position(|&p| p == 0).unwrap(); t.place[w] = 1; }
        t.over = t.place[PLAYER] != 0;
        t.prize = if t.over { PRIZES.get(t.place[PLAYER] as usize - 1).copied().unwrap_or(0) } else { 0 };
        if returns { self.seats[CHAMP].stack = AGAIN; }
    }
    /// Between two hands, for a file: everything that is needed to go on with it another day.
    pub fn note(&self) -> Option<[u32; 32]> {
        let t = self.tour.as_ref()?; if self.phase == Phase::Hand { return None; }
        let mut n = [0; 32];
        n[..8].copy_from_slice(&[t.hand, t.back as u32, t.ticket as u32, (t.begun && !t.over) as u32, self.button as u32, 0, 0, 0]);
        for i in 0..SEATS { n[8 + i] = self.seats[i].stack; n[14 + i] = t.place[i] as u32; }
        n[20..24].copy_from_slice(&[t.read.acts, t.read.raises, t.read.faced, t.read.folds]);
        Some(n)
    }
    /// The tournament of such a note. Anything that cannot be is a new one.
    pub fn resumed(seed: u64, n: &[u32; 32]) -> Self {
        let read = Read { acts: n[20], raises: n[21], faced: n[22], folds: n[23] };
        let read = if read.raises <= read.acts && read.folds <= read.faced && read.acts < 1_000_000 && read.faced < 1_000_000 { read } else { Read::default() };
        let mut h = Holdem::tournament(seed, n[2] == 1, read);
        let sum: u64 = n[8..14].iter().map(|&s| s as u64).sum();
        let sane = n[3] == 1 && n[0] > 0 && n[4] < SEATS as u32 && n[8] > 0 && n[14] == 0 && sum >= 24_000 && sum <= 24_000 + AGAIN as u64 * n[1].min(200) as u64
            && (0..SEATS).all(|i| (n[8 + i] == 0) == (n[14 + i] != 0) && n[14 + i] <= SEATS as u32) && (0..SEATS).filter(|&i| n[8 + i] > 0).count() > 1;
        if !sane { return h; }
        h.button = n[4] as usize;
        for i in 0..SEATS { h.seats[i].stack = n[8 + i]; }
        h.tour = Some(Tour { hand: n[0], place: core::array::from_fn(|i| n[14 + i] as u8), back: n[1].min(200) as u8, ticket: n[2] == 1, begun: true, over: false, prize: 0, had: [0; SEATS], fell: 0, read });
        h.phase = Phase::Done;
        h
    }
}

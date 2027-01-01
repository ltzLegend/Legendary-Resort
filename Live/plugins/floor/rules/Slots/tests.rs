use super::classic::{self, ClassicMachine, ClassicSlot};
use super::themes::*;
use super::video::{self, VideoMachine, VideoSlot};
use crate::core_lib::*;
use crate::reels::*;
use crate::table::*;
use crate::testkit::*;
use crate::wager::*;

const MAIN: (f64, f64) = (0.945, 0.955);
const HIGH: (f64, f64) = (0.965, 0.975);

// ---- Classic --------------------------------------------------------------------------

/// One line's total pay over every way the reels can stop (in line bets), and how many
/// ways there are: the line's exact return is their ratio. Every line has the same.
fn classic_exact(m: &ClassicMachine) -> (u64, u64) {
    let c = &m.counts;
    let ways: u64 = c.iter().map(|r| r.iter().map(|&n| n as u64).sum::<u64>()).product();
    let mut pay = 0;
    for a in 0..classic::SYMBOLS { for b in 0..classic::SYMBOLS { for d in 0..classic::SYMBOLS {
        let w = c[0][a] as u64 * c[1][b] as u64 * c[2][d] as u64;
        if w > 0 { pay += w * m.game.line_pay([a as u8, b as u8, d as u8]).0 as u64; }
    } } }
    (pay, ways)
}

#[test]
fn classic_machines_return_what_they_should() {
    for (machines, band) in [(&CLASSIC_MAIN, MAIN), (&CLASSIC_HIGH, HIGH)] {
        for m in machines.iter() {
            let (pay, ways) = classic_exact(m);
            let rtp = pay as f64 / ways as f64;
            // Every stop of the real strips, all five lines: the same total, exactly.
            let mut g = ClassicSlot::new(m, 1);
            g.line_bet = 1;
            let lens = g.strips().map(|s| s.len());
            let (mut total, mut hits) = (0u64, 0u64);
            for a in 0..lens[0] { for b in 0..lens[1] { for d in 0..lens[2] {
                let won = g.stop_at([a, b, d]) as u64;
                total += won;
                hits += (won > 0) as u64;
            } } }
            assert_eq!(total, classic::LINES as u64 * pay, "{}", text_of(m.name));
            println!("{:<26} return {:.4}%  hit rate 1 in {:.2}", text_of(m.name), rtp * 100., ways as f64 / hits as f64);
            assert!(rtp > band.0 && rtp < band.1, "{}: {rtp}", text_of(m.name));
        }
    }
}

fn text_of(b: &[u8]) -> String { String::from_utf8_lossy(b).into() }

#[test]
fn classic_lines_pay_their_best_rule() {
    use classic::*;
    let d = &DIAMOND_WILD;
    assert_eq!(d.line_pay([SEVEN, WILD, SEVEN]), (200, Some(Rule::Three(SEVEN, 100))));
    assert_eq!(d.line_pay([WILD, WILD, BAR]), (40, Some(Rule::Three(BAR, 10))));
    assert_eq!(d.line_pay([WILD, BAR2, BAR]), (10, Some(Rule::Any(BARS, 5))));
    assert_eq!(d.line_pay([WILD, WILD, WILD]), (1000, Some(Rule::Three(WILD, 1000))));
    assert_eq!(d.line_pay([CHERRY, WILD, BLANK]), (2, Some(Rule::Cherries(1, 2))));
    assert_eq!(d.line_pay([CHERRY, CHERRY, WILD]), (5, Some(Rule::Cherries(2, 5))));
    assert_eq!(d.line_pay([BLANK, WILD, SEVEN]).0, 0);
    assert_eq!(GOLD_MULTIPLIER.line_pay([SEVEN, WILD, WILD]).0, 80 * 25);
    assert_eq!(LUCKY_SEVENS.line_pay([BAR, BAR3, BAR2]), (5, Some(Rule::Any(BARS, 5))));
    assert_eq!(LUCKY_SEVENS.line_pay([CHERRY, BAR3, BLANK]).0, 0);
    assert_eq!(CHERRY_STRIKE.line_pay([CHERRY, CHERRY, CHERRY]).0, 30);
}

#[test]
fn a_classic_spin_reads_out() {
    let mut g = ClassicSlot::new(&DIAMOND_WILD_MAIN, 3);
    let mut s = BetSlip::default();
    s.add(&DIAMOND_WILD_MAIN.spots[0], 10, g.limits()).unwrap();
    let Step::Settled(won) = g.start(&s) else { panic!() };
    assert_eq!(won, g.wins.iter().sum::<u32>());
    assert_eq!(g.reveal_ms(), 1800);
    // While revealing, the reels stop one by one.
    g.animate(1000);
    let read = |g: &ClassicSlot, hidden| { let mut l = Lines::default(); g.describe(hidden, &mut l); l.as_slice().iter().map(text).collect::<Vec<_>>() };
    let spinning = read(&g, true);
    assert_eq!(spinning[0], "$1 to $5 a line, 5 lines; each DIAMOND x2");
    assert_eq!(spinning[1], "[ ~ ] [ ~ ] [ ~ ]");
    g.animate(1000 + 700);
    assert!(read(&g, true)[1].ends_with("[ ~ ] [ ~ ]") && !read(&g, true)[1].starts_with("[ ~ ]"));
    let shown = read(&g, false);
    assert!(!shown[1].contains('~'));
    assert!(shown.iter().any(|l| l == "No win" || l.starts_with("Won $")), "{shown:?}");
    assert_eq!(shown[shown.len() - 2], "3 DIAMOND 1000  3 7 100  3 3BAR 40  3 2BAR 25  3 BAR 10");
    assert_eq!(shown[shown.len() - 1], "Any bars 5  3 CHERRY 10  2 CHERRY 5  1 CHERRY 2");
}

// ---- Video ----------------------------------------------------------------------------

struct VideoExact { line: u128, scatter: u128, trigger: u128, ways: u128 }

impl VideoExact {
    fn spin(&self) -> f64 { (self.line + self.scatter) as f64 / self.ways as f64 }
    fn rtp(&self) -> f64 {
        self.spin() * (1. + (video::FREE_SPINS * video::FREE_MULT) as f64 * self.trigger as f64 / self.ways as f64)
    }
}

/// Exactly, over every way the five reels can stop: one line's pay (in line bets), the
/// scatter pay (in total bets), and the stops that start free spins.
fn video_exact(m: &'static VideoMachine) -> VideoExact {
    let c = m.counts.map(|r| r.map(|n| n as u128));
    let len: [u128; 5] = c.map(|r| r.iter().sum());
    let ways: u128 = len.iter().product();
    let mut line = 0;
    for s in 2..video::SYMBOLS {
        let matches: [u128; 5] = core::array::from_fn(|j| c[j][s] + c[j][video::WILD as usize]);
        for k in 3..=5 {
            // Reel 1 shows s, reels 2..k match, reel k+1 doesn't, the rest anything.
            let mut w = c[0][s];
            for j in 1..k { w *= matches[j]; }
            if k < 5 { w *= len[k] - matches[k]; }
            for j in k + 1..5 { w *= len[j]; }
            line += w * m.theme.pays[s][k - 3] as u128;
        }
    }
    // Stops of each reel whose window shows a scatter, from the real strips.
    let g = VideoSlot::new(m, 1);
    let shows: [u128; 5] = core::array::from_fn(|j| {
        let s = &g.strips()[j];
        (0..s.len()).filter(|&stop| (0..ROWS).any(|row| s.row(stop, row) == video::SCATTER)).count() as u128
    });
    let mut dist = vec![1u128];
    for j in 0..5 {
        let mut next = vec![0u128; dist.len() + 1];
        for (n, &w) in dist.iter().enumerate() { next[n] += w * (len[j] - shows[j]); next[n + 1] += w * shows[j]; }
        dist = next;
    }
    let scatter = dist.iter().enumerate().map(|(n, &w)| w * m.theme.scatter_pay(n) as u128).sum();
    let trigger = dist[3..].iter().sum();
    VideoExact { line, scatter, trigger, ways }
}

#[test]
fn video_machines_return_what_they_should() {
    for (machines, band) in [(&VIDEO_MAIN, MAIN), (&VIDEO_HIGH, HIGH)] {
        for m in machines.iter() {
            let e = video_exact(m);
            let rtp = e.rtp();
            println!("{:<26} return {:.4}%  lines {:.4}  scatters {:.4}  free spins 1 in {:.1}", text_of(m.name), rtp * 100.,
                     e.line as f64 / e.ways as f64, e.scatter as f64 / e.ways as f64, e.ways as f64 / e.trigger as f64);
            assert!(rtp > band.0 && rtp < band.1, "{}: {rtp}", text_of(m.name));
        }
    }
}

#[test]
fn the_video_line_count_agrees_with_the_game() {
    // Every tuple of symbols, weighted by the reels' counts, through the game's own
    // line evaluation: the same total as the closed form above.
    for m in VIDEO_MAIN.iter().chain(VIDEO_HIGH.iter()) {
        let c = &m.counts;
        let mut total = 0u128;
        let n = video::SYMBOLS;
        for a in 0..n { if c[0][a] == 0 { continue; }
        for b in 0..n { if c[1][b] == 0 { continue; }
        for d in 0..n { if c[2][d] == 0 { continue; }
        for e in 0..n { if c[3][e] == 0 { continue; }
        for f in 0..n { if c[4][f] == 0 { continue; }
            let w = c[0][a] as u128 * c[1][b] as u128 * c[2][d] as u128 * c[3][e] as u128 * c[4][f] as u128;
            total += w * m.theme.line_pay([a as u8, b as u8, d as u8, e as u8, f as u8]).0 as u128;
        } } } } }
        assert_eq!(total, video_exact(m).line, "{}", text_of(m.name));
    }
}

#[test]
fn reels_hold_their_counts_and_never_show_two_scatters() {
    for m in VIDEO_MAIN.iter().chain(VIDEO_HIGH.iter()) {
        let g = VideoSlot::new(m, 1);
        for (j, s) in g.strips().iter().enumerate() {
            for sym in 0..video::SYMBOLS { assert_eq!(s.count(sym as u8), m.counts[j][sym] as usize); }
            for stop in 0..s.len() {
                assert!((0..ROWS).filter(|&r| s.row(stop, r) == video::SCATTER).count() <= 1, "{} reel {j}", text_of(m.name));
            }
        }
        assert_eq!(m.counts[0][video::WILD as usize] + m.counts[4][video::WILD as usize], 0, "wilds only on reels 2-4");
    }
}

#[test]
fn video_lines_pay_from_the_left() {
    let t = &PALM_ROYALE;
    assert_eq!(t.line_pay([2, 0, 2, 2, 6]), (200, 2, 4));
    assert_eq!(t.line_pay([6, 0, 0, 0, 7]), (30, 6, 4));
    assert_eq!(t.line_pay([6, 0, 0, 0, 6]), (100, 6, 5));
    assert_eq!(t.line_pay([7, 8, 7, 7, 7]).0, 0);
    assert_eq!(t.line_pay([1, 1, 1, 1, 1]).0, 0);
    assert_eq!(t.scatter_pay(2), 0);
    assert_eq!(t.scatter_pay(4), 10);
}

/// A spin at the smallest bet.
fn spin(g: &mut VideoSlot) -> (Step, u32) {
    let bet = g.m.spots[0].min;
    let mut s = BetSlip::default();
    s.add(&g.m.spots[0], bet, g.limits()).unwrap();
    (g.start(&s), bet)
}

#[test]
fn free_spins_play_out_on_their_own() {
    let mut g = VideoSlot::new(&NEON_TIDES_MAIN, 11);
    let mut bank = ChipBank { chips: 0 };
    let mut spins = 0;
    while spin(&mut g).0 != Step::Continue { spins += 1; assert!(spins < 10_000); }
    let base = g.returned();
    assert!(g.in_feature && g.free_left == 10);
    let mut now = 5_000;
    let mut step = None;
    let mut seen = vec![];
    while step.is_none() {
        step = g.advance(&mut bank, now);
        seen.push(g.free_left);
        now += 250;
        assert!(now < 100_000);
    }
    assert_eq!(step, Some(Step::Settled(g.returned())));
    assert!(g.returned() >= base && !g.in_feature && g.free_left == 0);
    assert!(seen.windows(2).all(|w| w[0] >= w[1] && w[0] - w[1] <= 1));
    let mut r = LogLine::new();
    g.result(&mut r);
    assert!(text(&r).starts_with("Won $") || g.returned() == 0);
    // Walking away mid-feature plays the rest at once.
    while spin(&mut g).0 != Step::Continue {}
    g.advance(&mut bank, 0);
    g.advance(&mut bank, video::FREE_SPIN_MS);
    assert_eq!(g.free_left, 9);
    assert_eq!(g.finish_now(), Some(g.returned()));
    assert_eq!((g.free_left, g.in_feature, g.finish_now()), (0, false, None));
}

#[test]
fn spins_come_out_near_the_exact_return() {
    // The whole game, free spins included, against the exact figure: within five
    // standard errors.
    for m in [&PALM_ROYALE_MAIN, &LUCKY_LAGOON_HIGH] {
        let mut g = VideoSlot::new(m, 5);
        let n = 30_000;
        let (mut sum, mut sq) = (0f64, 0f64);
        for _ in 0..n {
            let (step, bet) = spin(&mut g);
            let won = match step { Step::Settled(w) => w, Step::Continue => g.finish_now().unwrap() };
            let x = won as f64 / bet as f64;
            sum += x;
            sq += x * x;
        }
        let mean = sum / n as f64;
        let se = ((sq / n as f64 - mean * mean) / n as f64).sqrt();
        let exact = video_exact(m).rtp();
        assert!((mean - exact).abs() < 5. * se, "{}: {mean} vs {exact} (se {se})", text_of(m.name));
    }
}

#[test]
fn every_dollar_is_accounted_for() {
    conserve(&mut ClassicSlot::new(&GOLD_MULTIPLIER_MAIN, 2), 20_000, 3);
    let r = conserve(&mut VideoSlot::new(&SAPPHIRE_NIGHTS_HIGH, 2), 10_000, 4);
    assert!(r.rtp() > 0.5 && r.rtp() < 1.5, "{}", r.rtp());
}

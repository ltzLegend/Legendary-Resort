//! Test helpers every game shares (built only for tests): a simulated game world for
//! sessions, and a money-conservation check that plays any TableGame thousands of times.
#![allow(dead_code)]

use crate::core_lib::*;
use crate::table::*;
use crate::wager::*;
use std::collections::VecDeque;

pub fn text(l: &LogLine) -> String { String::from_utf8(l.bytes().to_vec()).unwrap() }

/// A simulated game world: a wallet, a timer, prompts, input and a screen.
#[derive(Default)]
pub struct SimHost {
    pub chips: i64,
    pub refuse_take: bool,
    pub refuse_pay: u32,
    pub now: u32,
    pub offer: Option<String>,
    pub offer_calls: u32,
    pub press_offer: bool,
    pub press_menu: bool,
    pub navs: VecDeque<Nav>,
    pub panel: Option<Panel>,
    pub draws: u32,
    pub notices: Vec<String>,
    pub logs: Vec<String>,
    pub locks: u32,
    pub holds: u32,
}

impl SimHost {
    pub fn new(chips: i64) -> Self { SimHost { chips, now: 1000, ..Default::default() } }
    /// The panel's menu rows as text, the highlighted one marked with '>'.
    pub fn rows(&self) -> Vec<String> {
        let Some(p) = &self.panel else { return vec![] };
        (0..p.n_rows).map(|i| format!("{}{}", if p.cursor == Some(i) { ">" } else { " " }, text(&p.rows[i]))).collect()
    }
    pub fn lines(&self) -> Vec<String> {
        self.panel.as_ref().map_or(vec![], |p| p.lines.as_slice().iter().map(text).collect())
    }
    pub fn message(&self) -> String { self.panel.as_ref().map_or(String::new(), |p| text(&p.message)) }
    pub fn footer(&self) -> String { self.panel.as_ref().map_or(String::new(), |p| text(&p.footer)) }
}

impl Bank for SimHost {
    fn balance(&mut self) -> Option<i64> { Some(self.chips) }
    fn take(&mut self, n: u32) -> bool {
        if self.refuse_take || n as i64 > self.chips { return false; }
        self.chips -= n as i64;
        true
    }
    fn pay(&mut self, n: u32) -> bool {
        if self.refuse_pay > 0 { self.refuse_pay -= 1; return false; }
        self.chips += n as i64;
        true
    }
}

impl TableHost for SimHost {
    fn now_ms(&mut self) -> u32 { self.now }
    fn log(&mut self, l: &LogLine) { self.logs.push(text(l)); }
    fn notice(&mut self, l: &LogLine) { self.notices.push(text(l)); }
    fn offer(&mut self, label: Option<&LogLine>) { self.offer = label.map(text); self.offer_calls += 1; }
    fn offer_taken(&mut self) -> bool { std::mem::take(&mut self.press_offer) }
    fn nav(&mut self) -> Option<Nav> { self.navs.pop_front() }
    fn seat_lock(&mut self) { self.locks += 1; }
    fn hold_saves(&mut self) { self.holds += 1; }
    fn draw(&mut self, p: &Panel) { self.draws += 1; self.panel = Some(*p); }
    fn menu_pressed(&mut self) -> bool { std::mem::take(&mut self.press_menu) }
}

/// One 16 ms frame with the given inputs.
pub fn frame<G: TableGame>(s: &mut Session<G>, h: &mut SimHost, here: bool, navs: &[Nav]) -> bool {
    h.now = h.now.wrapping_add(16);
    h.navs.extend(navs.iter().copied());
    s.tick(h, here)
}

/// Walk up and take the seat.
pub fn sit<G: TableGame>(s: &mut Session<G>, h: &mut SimHost) {
    frame(s, h, true, &[]);
    assert_eq!(s.state, State::Offered);
    h.press_offer = true;
    frame(s, h, true, &[Nav::Select]); // the same press must not place a chip
    assert_eq!(s.state, State::Betting);
    assert!(s.slip.is_empty());
}

/// Play `rounds` rounds of a game with random bets and random choices, straight
/// against its rules, and check that every dollar is accounted for: the wallet moves by
/// exactly what each round took and handed back, the total handed back is what the game
/// reports, finishing early (a player walking away) settles the round, and money the
/// game holds between rounds (riding bets, a poker stack) comes back in full when the
/// player takes it down or cashes out.
pub fn conserve<G: TableGame>(game: &mut G, rounds: u32, seed: u64) -> ConserveReport {
    let mut r = Rng::new(seed, 99);
    let mut bank = ChipBank::new(1_000_000_000);
    let mut report = ConserveReport::default();
    let spots = game.spots();
    let limits = game.limits();
    let chips = game.chips();
    let mut now = 0u64;
    let mut played = 0;
    while played < rounds {
        // Between rounds: sometimes take bets down, sometimes cash out and leave.
        let mut a = Actions::default();
        game.table_actions(&mut a);
        if !a.is_empty() && r.below(8) == 0 {
            let held = game.held();
            let back = game.table_act(a.id(r.below(a.len() as u32) as usize).unwrap());
            assert_eq!(game.held() + back, held, "a take-down hands back what it takes off the table");
            assert!(bank.pay(back));
            report.returned += back as u64;
        }
        if game.held() > 0 && r.below(30) == 0 { cash_out(game, &mut bank, &mut report); }

        // A random slip: a few chips on random open spots, within the game's limits now.
        let mut slip = BetSlip::default();
        let riding = game.held() > 0 && game.can_start_empty() && r.below(3) == 0;
        if !riding {
            for _ in 0..1 + r.below(6) {
                let mut s = spots[r.below(spots.len() as u32) as usize];
                if !game.spot_open(s.id) { continue; }
                s.max = game.spot_max(&s).min(s.max);
                let c = chips[r.below(chips.len() as u32) as usize];
                for _ in 0..1 + r.below(3) { let _ = slip.add(&s, c, limits); }
            }
            if slip.check(spots, limits).is_err() || game.check(&slip).is_err() { report.rejected_slips += 1; continue; }
        }
        played += 1;
        let before = bank.chips;
        assert!(bank.take(game.stake(&slip)));
        let mut step = game.start(&slip);
        let mut guard = 0;
        let mut early = false;
        while step == Step::Continue {
            guard += 1;
            assert!(guard < 10_000, "a round that never ends");
            if r.below(40) == 0 {
                early = true;
                step = Step::Settled(game.finish_now().expect("finish_now during a round"));
                break;
            }
            let mut a = Actions::default();
            game.actions(&mut bank, &mut a);
            if a.is_empty() {
                // Nothing for the player to do: the game runs on its own (bots, free spins).
                now += 250;
                if let Some(s) = game.advance(&mut bank, now) { step = s; }
                continue;
            }
            let id = a.id(r.below(a.len() as u32) as usize).unwrap();
            report.actions[id as usize % 8] += 1;
            step = match game.act(&mut bank, id) {
                Ok(s) => s,
                Err(Refusal::Funds) => Step::Continue,
                Err(e) => panic!("an offered action was refused: {e:?}"),
            };
        }
        let Step::Settled(total) = step else { unreachable!() };
        assert!(game.finish_now().is_none(), "finish_now between rounds");
        assert_eq!(total, game.returned(), "the settled total is what the game reports");
        assert!(game.staked() >= game.stake(&slip));
        assert!(bank.pay(total));
        assert_eq!(bank.chips - before, game.returned() as i64 - game.staked() as i64, "the wallet moves by what the round took and gave");
        report.staked += game.staked() as u64;
        report.returned += game.returned() as u64;
        if early { report.early += 1; }
        report.rounds += 1;
    }
    cash_out(game, &mut bank, &mut report);
    report
}

fn cash_out<G: TableGame>(game: &mut G, bank: &mut ChipBank, report: &mut ConserveReport) {
    let back = game.cash_out();
    assert_eq!(game.held(), 0, "nothing is held after cashing out");
    assert!(bank.pay(back));
    report.returned += back as u64;
    report.cash_outs += 1;
}

#[derive(Debug, Default)]
pub struct ConserveReport {
    pub rounds: u32,
    pub early: u32,
    pub rejected_slips: u32,
    pub cash_outs: u32,
    pub staked: u64,
    pub returned: u64,
    /// How often each action id (mod 8) was chosen.
    pub actions: [u32; 8],
}

impl ConserveReport {
    /// Returned per dollar staked, money cashed out included.
    pub fn rtp(&self) -> f64 { self.returned as f64 / self.staked as f64 }
}

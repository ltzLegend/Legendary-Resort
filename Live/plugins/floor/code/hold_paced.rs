use resort_games::holdem::*;
use resort_games::cards::*;
use resort_games::core_lib::*;
use resort_games::table::*;
use resort_games::wager::*;

/// The printed seat (1-6, clockwise from the dealer's left, MARKERS.md) of each game seat. The player is game
/// seat 0 and sits at printed seat 3, nearest the walk-up prompt; the game passes the action to seat i + 1,
/// which is the next printed seat clockwise, as at a real table.
pub const PRINTED: [u8; SEATS] = [3, 4, 5, 6, 1, 2];
pub fn printed(i: usize) -> u8 { PRINTED[i % SEATS] }

/// The dealer's work between the game's events (presentation only).
pub const DEAL_MS: u64 = 3400;     // twelve hole cards pitched round the table from the small blind, two passes
pub const FLOP_MS: u64 = 3000;     // the last call's chips out, the bets gathered into the pot, one card burned, the flop pitched and turned
pub const STREET_MS: u64 = 2100;   // the bets gathered, one card burned, the turn or the river pitched and turned

/// Anything the scene can read Hold'em from.
pub trait AsHoldem {
    fn hd(&self) -> &Holdem;
    /// Hands dealt so far at this session.
    fn hands(&self) -> u32;
    /// The table talk still shows the last hand's last line (nobody has spoken since the deal).
    fn stale_talk(&self) -> bool { false }
}

/// The unchanged game with the dealer's pacing. `on` false forwards everything with no hold.
#[derive(Clone)]
pub struct Paced { pub inner: Holdem, pub on: bool, now: u64, hold_until: u64, seen: usize, duration:u64, hands: u32, talk_before: LogLine }

impl Paced {
    pub fn new(inner: Holdem, on: bool) -> Self { Paced { inner, on, now: 0, hold_until: 0, seen: 0, duration:0, hands: 0, talk_before: LogLine::new() } }
    /// The window for what changed since the last look: a new hand, or new board cards.
    fn note(&mut self, now: u64, new_hand: bool) {
        let g = &self.inner;
        if new_hand {
            self.hands += 1;
            self.duration = DEAL_MS;self.hold_until = now + self.duration;
        } else if g.phase == Phase::Hand && g.shown > self.seen {
            let wait = if self.seen == 0 { FLOP_MS } else { STREET_MS };
            // more than one street at once (everyone else all in) is dealt out street by street
            let streets = if self.seen == 0 { 1 + (g.shown - 3) } else { g.shown - self.seen };
            self.duration = wait + STREET_MS * (streets as u64 - 1);self.hold_until = now + self.duration;
        }
        self.seen = g.shown;
    }
    pub fn holding(&self, now: u64) -> bool { self.on && now < self.hold_until && self.inner.phase == Phase::Hand }
}

impl AsHoldem for Paced {
    fn hd(&self) -> &Holdem { &self.inner }
    fn hands(&self) -> u32 { self.hands }
    fn stale_talk(&self) -> bool { self.inner.said[0] == self.talk_before }
}

impl TableGame for Paced {
    fn name(&self) -> &'static [u8] { self.inner.name() }
    fn start_label(&self) -> &'static [u8] { self.inner.start_label() }
    fn spots(&self) -> &'static [Spot] { self.inner.spots() }
    fn limits(&self) -> Limits { self.inner.limits() }
    fn chips(&self) -> &'static [u32] { self.inner.chips() }
    fn start(&mut self, slip: &BetSlip) -> Step {
        self.talk_before = self.inner.said[0];
        let s = self.inner.start(slip);
        self.seen = 0;
        let now = self.now;
        self.note(now, true);
        s
    }
    fn actions(&self, bank: &mut dyn Bank, out: &mut Actions) { self.inner.actions(bank, out) }
    fn act(&mut self, bank: &mut dyn Bank, id: u8) -> Result<Step, Refusal> {
        let r = self.inner.act(bank, id);
        let now = self.now;
        self.note(now, false);
        r
    }
    fn finish_now(&mut self) -> Option<u32> { self.inner.finish_now() }
    fn reveal_ms(&self) -> u64 { self.inner.reveal_ms() }
    fn describe(&self, hidden: bool, out: &mut Lines) { self.inner.describe(hidden, out) }
    fn result(&self, out: &mut LogLine) { self.inner.result(out) }
    fn staked(&self) -> u32 { self.inner.staked() }
    fn returned(&self) -> u32 { self.inner.returned() }
    fn net(&self) -> i64 { self.inner.net() }
    fn held(&self) -> u32 { self.inner.held() }
    fn cash_out(&mut self) -> u32 { self.inner.cash_out() }
    fn can_start_empty(&self) -> bool { self.inner.can_start_empty() }
    fn riding(&self, id: u8) -> u32 { self.inner.riding(id) }
    fn spot_open(&self, id: u8) -> bool { self.inner.spot_open(id) }
    fn spot_max(&self, spot: &Spot) -> u32 { self.inner.spot_max(spot) }
    fn stake(&self, slip: &BetSlip) -> u32 { self.inner.stake(slip) }
    fn pays(&self, spot: &Spot) -> Option<Odds> { self.inner.pays(spot) }
    fn check(&self, slip: &BetSlip) -> Result<(), SlipError> { self.inner.check(slip) }
    fn table_actions(&self, out: &mut Actions) { self.inner.table_actions(out) }
    fn table_act(&mut self, id: u8) -> u32 { self.inner.table_act(id) }
    fn advance(&mut self, bank: &mut dyn Bank, now_ms: u64) -> Option<Step> {
        self.now = now_ms;
        if self.holding(now_ms) { return None; }
        let r = self.inner.advance(bank, now_ms);
        self.note(now_ms, false);
        r
    }
    fn animate(&mut self, now_ms: u64) { self.now = now_ms; self.inner.animate(now_ms) }
}
impl std::ops::Deref for Paced{
    type Target=Holdem;
    fn deref(&self)->&Self::Target {&self.inner}
}
impl Paced {
    pub fn sync_press(&mut self,elapsed:u64){
        self.now=elapsed;
        self.hold_until=elapsed.saturating_add(self.duration);
    }
    pub fn window(&self,now:u64)->(u32,u32){
        if !self.holding(now){return (0,0)}
        (self.duration as u32,self.duration.saturating_sub(self.hold_until-now) as u32)
    }
}

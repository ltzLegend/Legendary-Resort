//! The table session every casino game shares: walk up, sit, bet, play, see the result,
//! leave. A game supplies only its rules, through the TableGame trait. The game, the
//! ViceHook layer and the tests each provide a TableHost.
//!
//! While seated, the player drives a menu panel with the d-pad or the arrow keys, Select
//! (A, Enter, E or Space) and Back (B, Backspace or Esc). The game's own button prompt
//! offers the seat when the player walks up. Stakes for a round are taken from the wallet
//! in one call when the round starts. Game saves are held while money is out.
#![allow(dead_code)]

use crate::core_lib::*;
use crate::sites::Anchor;
use crate::wager::*;

// ---- What a game provides ----------------------------------------------------------

/// Menu input while seated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Up, Down, Left, Right, Select, Back,
    /// Take a chip back from the spot under the cursor.
    Take,
    /// Start the round; with an empty layout, put the last bets out again.
    Go,
    /// The next larger or smaller chip.
    More, Less,
}

/// How a step of play ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The round goes on: the player has choices to make.
    Continue,
    /// The round is over. The total to hand back (stakes and winnings).
    Settled(u32),
}

/// Why a game refused an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { Unavailable, Funds }

pub const MAX_ACTIONS: usize = 6;

/// The player's choices during a round, in menu order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Actions { ids: [u8; MAX_ACTIONS], labels: [LogLine; MAX_ACTIONS], n: usize }

impl Default for Actions {
    fn default() -> Self { Actions { ids: [0; MAX_ACTIONS], labels: [LogLine::new(); MAX_ACTIONS], n: 0 } }
}

impl Actions {
    /// Add a choice and return its label to fill in.
    pub fn push(&mut self, id: u8) -> &mut LogLine {
        let i = self.n.min(MAX_ACTIONS - 1);
        if self.n < MAX_ACTIONS { self.n += 1; }
        self.ids[i] = id;
        self.labels[i].clear();
        &mut self.labels[i]
    }
    pub fn len(&self) -> usize { self.n }
    pub fn is_empty(&self) -> bool { self.n == 0 }
    pub fn id(&self, i: usize) -> Option<u8> { if i < self.n { Some(self.ids[i]) } else { None } }
    pub fn label(&self, i: usize) -> &LogLine { &self.labels[i.min(MAX_ACTIONS - 1)] }
    pub fn has(&self, id: u8) -> bool { self.ids[..self.n].contains(&id) }
}

pub const MAX_LINES: usize = 10;

/// Lines describing the table, for the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lines { lines: [LogLine; MAX_LINES], n: usize }

impl Default for Lines { fn default() -> Self { Lines { lines: [LogLine::new(); MAX_LINES], n: 0 } } }

impl Lines {
    /// A new line to write. Past MAX_LINES the last line is reused.
    pub fn next(&mut self) -> &mut LogLine {
        let i = self.n.min(MAX_LINES - 1);
        if self.n < MAX_LINES { self.n += 1; }
        self.lines[i].clear();
        &mut self.lines[i]
    }
    pub fn as_slice(&self) -> &[LogLine] { &self.lines[..self.n] }
}

/// A casino game's rules. Everything else (seats, menus, money, saves) is the Session's.
pub trait TableGame {
    fn name(&self) -> &'static [u8];
    /// The word on the start row: Deal, Spin, Roll.
    fn start_label(&self) -> &'static [u8];
    /// The betting spots, in menu order. Each spot's id is its index in this list.
    fn spots(&self) -> &'static [Spot];
    fn limits(&self) -> Limits;
    /// Chip values the player can bet with, smallest first.
    fn chips(&self) -> &'static [u32];
    /// Start a round. The slip has passed BetSlip::check and its total is already out of
    /// the wallet.
    fn start(&mut self, slip: &BetSlip) -> Step;
    /// The choices now, during a round.
    fn actions(&self, bank: &mut dyn Bank, out: &mut Actions);
    /// Play a choice. Extra stakes (a double, a split) come from `bank`.
    fn act(&mut self, bank: &mut dyn Bank, id: u8) -> Result<Step, Refusal>;
    /// End the round now, as the house would for a player who walked away. The total to
    /// hand back, or None between rounds.
    fn finish_now(&mut self) -> Option<u32>;
    /// How long the result stays hidden after a round settles: a spin, a slow reveal.
    fn reveal_ms(&self) -> u64 { 0 }
    /// How long the settled round stays on the table before the next bet: the dealer pays, takes and picks up the cards in it.
    fn result_ms(&self) -> u64 { RESULT_MS }
    /// The table for the panel. `hidden` while the result is still being revealed.
    fn describe(&self, hidden: bool, out: &mut Lines);
    /// One short line for the result toast.
    fn result(&self, out: &mut LogLine);
    /// This round's total stakes, extra ones included, and total handed back.
    fn staked(&self) -> u32;
    fn returned(&self) -> u32;
    /// The round's result for the toast. Games with bets that ride (craps) count only
    /// what was decided.
    fn net(&self) -> i64 { self.returned() as i64 - self.staked() as i64 }

    // ---- Optional: games whose money stays on the table between rounds ----

    /// Money the game holds for the player between rounds: bets riding on the layout,
    /// a poker stack. Game saves are held while it is above 0.
    fn held(&self) -> u32 { 0 }
    /// The player is leaving between rounds (after finish_now if a round was in play):
    /// settle and hand back everything held. held() is 0 afterwards.
    fn cash_out(&mut self) -> u32 { 0 }
    /// A round may start with no new bets, on bets already riding.
    fn can_start_empty(&self) -> bool { false }
    /// What is already riding on a spot, shown beside it.
    fn riding(&self, _id: u8) -> u32 { 0 }

    // ---- Optional: betting that depends on the game's state ----

    /// The spot takes bets now (craps: Pass only on the come-out roll).
    fn spot_open(&self, _id: u8) -> bool { true }
    /// The most the slip may put on this spot now (craps odds: 3-4-5x the line bet).
    fn spot_max(&self, spot: &Spot) -> u32 { spot.max }
    /// What starting with this slip takes from the wallet: more than the slip when a
    /// bet must be matched, as the Ultimate Texas Hold'em blind matches the ante.
    fn stake(&self, slip: &BetSlip) -> u32 { slip.total() }
    /// What a spot pays now, for the menu (craps odds: the true odds of the point).
    /// None for a spot whose pay depends on the hand, shown without one.
    fn pays(&self, spot: &Spot) -> Option<Odds> { Some(spot.odds) }
    /// The game's own rules for a slip, after BetSlip::check.
    fn check(&self, _slip: &BetSlip) -> Result<(), SlipError> { Ok(()) }
    /// Choices between rounds, listed after the start row (craps: take down bets).
    fn table_actions(&self, _out: &mut Actions) {}
    /// Play a between-rounds choice. The money it hands back.
    fn table_act(&mut self, _id: u8) -> u32 { 0 }

    // ---- Optional: rounds that run on their own ----

    /// Each frame during a round: bots acting, free spins. Some(step) when the round
    /// ends or needs the player again.
    fn advance(&mut self, _bank: &mut dyn Bank, _now_ms: u64) -> Option<Step> { None }
    /// Each frame while seated, for animation (reels stopping one by one).
    fn animate(&mut self, _now_ms: u64) {}
}

// ---- What the game world provides ------------------------------------------------------

pub const VISIBLE_ROWS: usize = 9;

/// The overlay panel for one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Panel {
    pub title: LogLine,
    pub lines: Lines,
    pub rows: [LogLine; VISIBLE_ROWS],
    pub n_rows: usize,
    /// The highlighted row, within `rows`.
    pub cursor: Option<usize>,
    pub more_above: bool,
    pub more_below: bool,
    /// A message for the player (an error, a hint), or empty.
    pub message: LogLine,
    pub footer: LogLine,
}

impl Default for Panel {
    fn default() -> Self {
        Panel { title: LogLine::new(), lines: Lines::default(), rows: [LogLine::new(); VISIBLE_ROWS], n_rows: 0,
                cursor: None, more_above: false, more_below: false, message: LogLine::new(), footer: LogLine::new() }
    }
}

/// What the game world provides to a table. It is also the wallet stakes come from.
pub trait TableHost: Bank {
    /// GET_GAME_TIMER, in milliseconds. It may wrap.
    fn now_ms(&mut self) -> u32;
    fn log(&mut self, line: &LogLine);
    /// A short HUD message.
    fn notice(&mut self, line: &LogLine);
    /// Show the game's button prompt offering a seat, or take it down (None).
    fn offer(&mut self, label: Option<&LogLine>);
    /// The offer prompt was pressed since the last frame.
    fn offer_taken(&mut self) -> bool;
    /// The next menu input, if any.
    fn nav(&mut self) -> Option<Nav>;
    /// The player is seated: keep movement and menu keys from the game this frame.
    fn seat_lock(&mut self);
    /// Money is out: keep the game from saving this frame.
    fn hold_saves(&mut self);
    fn draw(&mut self, panel: &Panel);
    /// The game menu key (Delete) was pressed since the last frame. Hosts without a game
    /// menu keep the default.
    fn menu_pressed(&mut self) -> bool { false }
}

// ---- The session ------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The player isn't at this table.
    Idle,
    /// At the table, not seated: the seat is offered.
    Offered,
    Betting,
    Playing,
    /// The round is settled but its result is still hidden (a spin, a reveal).
    Revealing { until: u64 },
    Result { until: u64 },
}

/// How long a result stays up before the next bet.
pub const RESULT_MS: u64 = 3000;
const MESSAGE_MS: u64 = 3000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row { Spot(usize), Chip, Start, TableAction(usize), Repeat, Clear, Leave, Action(usize) }

const MAX_ROWS: usize = MAX_SPOTS + 6 + MAX_ACTIONS;

struct Rows { rows: [Row; MAX_ROWS], n: usize }

impl Rows {
    fn push(&mut self, r: Row) { if self.n < MAX_ROWS { self.rows[self.n] = r; self.n += 1; } }
}

pub struct Session<G: TableGame> {
    pub game: G,
    pub state: State,
    pub slip: BetSlip,
    last_slip: BetSlip,
    chip: usize,
    cursor: usize,
    ledger: Ledger,
    /// A settled round's payout, held until the reveal ends.
    pending: u32,
    clock: GameClock,
    offer_shown: bool,
    /// Seated from the game menu rather than at a table: leaving goes straight to Idle.
    direct: bool,
    /// Where one press bets and deals: what lies on the side bets (the second and the third spot) goes along with every hand until he takes it off.
    extra: [u32; 2],
    message: LogLine,
    message_until: u64,
}

impl<G: TableGame> Session<G> {
    pub fn new(game: G) -> Self {
        Session { game, state: State::Idle, slip: BetSlip::default(), last_slip: BetSlip::default(), chip: 0, cursor: 0,
                  ledger: Ledger::default(), pending: 0, clock: GameClock::default(), offer_shown: false,
                  direct: false, extra: [0; 2], message: LogLine::new(), message_until: 0 }
    }

    pub fn owed(&self) -> u64 { self.ledger.owed() + self.pending as u64 }
    pub fn chip(&self) -> u32 { let c = self.game.chips(); c[self.chip.min(c.len() - 1)] }
    pub fn seated(&self) -> bool { !matches!(self.state, State::Idle | State::Offered) }
    /// Money is on the table: a round in play or being revealed.
    pub fn in_round(&self) -> bool { matches!(self.state, State::Playing | State::Revealing { .. }) }

    /// Seat the player at once, without the table's prompt (the game menu). Ticked with
    /// `here` true from then on, wherever the player is.
    pub fn sit(&mut self, host: &mut dyn TableHost) {
        if self.seated() { return; }
        self.state = State::Betting;
        self.cursor = 0;
        self.direct = true;
        self.sync_offer(host);
        while host.nav().is_some() {} // the press that chose the game is not a bet
    }

    /// Get up between rounds. False during a round.
    pub fn stand(&mut self, host: &mut dyn TableHost) -> bool {
        if !self.seated() || self.in_round() { return false; }
        self.leave(host);
        self.sync_offer(host);
        true
    }

    /// Get up between rounds: cash out what the game holds, then back to the table's
    /// offer, or to Idle when seated from the game menu.
    fn leave(&mut self, host: &mut dyn TableHost) {
        let back = self.game.cash_out();
        if back > 0 { self.ledger.owe(back); self.pay_owed(host); }
        self.state = if self.direct { State::Idle } else { State::Offered };
        self.direct = false;
    }

    /// One frame. `here`: the player is at this table, alive and on foot. Returns true
    /// while the session needs ticking every frame.
    pub fn tick(&mut self, host: &mut dyn TableHost, here: bool) -> bool {
        let now = self.clock.sample(host.now_ms());
        self.pay_owed(host);

        if !here { self.walk_away(host); }
        else if self.state == State::Idle { self.state = State::Offered; }

        if let State::Revealing { until } = self.state { if now >= until { self.reveal(host, now); } }
        if let State::Result { until } = self.state { if now >= until { self.state = State::Betting; } }

        if self.state == State::Playing {
            if let Some(step) = self.game.advance(host, now) { self.after(host, step, now); }
        }
        if self.seated() { self.game.animate(now); }

        if self.in_round() || self.owed() > 0 || self.game.held() > 0 { host.hold_saves(); }
        if self.seated() { host.seat_lock(); }

        // The seat offer: the game's own prompt.
        self.sync_offer(host);
        if self.offer_shown && host.offer_taken() {
            self.state = State::Betting;
            self.cursor = 0;
            self.sync_offer(host);
            while host.nav().is_some() {} // the press that took the seat is not a bet
            host.seat_lock();
        }

        // Menu input. Drained every frame so nothing queued while away is acted on later.
        while let Some(n) = host.nav() {
            if self.seated() { self.input(host, n, now); }
        }

        self.sync_offer(host);
        if self.seated() {
            let p = self.panel(host, now);
            host.draw(&p);
        }
        self.state != State::Idle || self.owed() > 0
    }

    /// Show the seat prompt while the seat is offered, and only then.
    fn sync_offer(&mut self, host: &mut dyn TableHost) {
        let want = self.state == State::Offered;
        if want == self.offer_shown { return; }
        if want {
            let mut l = LogLine::from(b"Play ");
            l.text(self.game.name());
            host.offer(Some(&l));
        } else {
            host.offer(None);
        }
        self.offer_shown = want;
    }

    /// The player left: settle a round in play at once and pay what is held.
    fn walk_away(&mut self, host: &mut dyn TableHost) {
        if self.state == State::Idle { return; }
        let mut total = None;
        match self.state {
            State::Playing => total = self.game.finish_now(),
            State::Revealing { .. } => { total = Some(self.pending); self.pending = 0; }
            _ => {}
        }
        self.direct = false;
        if let Some(t) = total {
            let mut l = LogLine::from(b"Legendary");
            l.text(self.game.name()).text(b" player left during a round; settled ");
            l.dollars(self.game.net());
            host.log(&l);
            self.ledger.owe(t);
        }
        let back = self.game.cash_out();
        if back > 0 {
            let mut l = LogLine::from(b"Legendary");
            l.text(self.game.name()).text(b" player left; cashed out ").dollars(back as i64);
            host.log(&l);
            self.ledger.owe(back);
        }
        if total.is_some() || back > 0 { self.pay_owed(host); }
        self.state = State::Idle;
    }

    fn pay_owed(&mut self, host: &mut dyn TableHost) {
        let mut l = LogLine::from(b"Legendary");
        l.text(self.game.name());
        match self.ledger.settle(host) {
            LedgerEvent::Refused(n) => { l.text(b" payout refused, retrying: ").dollars(n as i64); host.log(&l); }
            LedgerEvent::Recovered => { l.text(b" payout completed"); host.log(&l); }
            LedgerEvent::Settled | LedgerEvent::StillOwed => {}
        }
    }

    fn say(&mut self, text: &[u8], now: u64) {
        self.message = LogLine::from(text);
        self.message_until = now + MESSAGE_MS;
    }

    /// The last slip without the spots that are closed now. Repeat restores this, so a
    /// player back at craps is not handed odds on a come number that has gone.
    fn repeat_slip(&self) -> BetSlip {
        let mut s = self.last_slip;
        s.keep_only(|id| self.game.spot_open(id));
        s
    }
    fn rows(&self, host: &mut dyn TableHost) -> (Rows, Actions) {
        let mut r = Rows { rows: [Row::Leave; MAX_ROWS], n: 0 };
        let mut a = Actions::default();
        match self.state {
            State::Betting => {
                let spots = self.game.spots();
                for i in 0..spots.len().min(MAX_SPOTS) {
                    if self.game.spot_open(spots[i].id) { r.push(Row::Spot(i)); }
                }
                r.push(Row::Chip);
                r.push(Row::Start);
                self.game.table_actions(&mut a);
                for i in 0..a.len() { r.push(Row::TableAction(i)); }
                if self.slip.is_empty() && !self.repeat_slip().is_empty() { r.push(Row::Repeat); }
                if !self.slip.is_empty() { r.push(Row::Clear); }
                r.push(Row::Leave);
            }
            State::Playing => {
                self.game.actions(host, &mut a);
                for i in 0..a.len() { r.push(Row::Action(i)); }
            }
            _ => {}
        }
        (r, a)
    }

    fn input(&mut self, host: &mut dyn TableHost, n: Nav, now: u64) {
        if let State::Result { .. } = self.state {
            match n {
                Nav::Select => self.state = State::Betting,
                Nav::Back => self.leave(host),
                _ => {}
            }
            return;
        }
        let (rows, actions) = self.rows(host);
        if rows.n == 0 { return; }
        self.cursor = self.cursor.min(rows.n - 1);
        let row = rows.rows[self.cursor];
        match n {
            Nav::Up => self.cursor = if self.cursor == 0 { rows.n - 1 } else { self.cursor - 1 },
            Nav::Down => self.cursor = (self.cursor + 1) % rows.n,
            Nav::Back => if self.state == State::Betting { self.leave(host) },
            Nav::Take | Nav::Go | Nav::More | Nav::Less => {}
            Nav::Left | Nav::Right => {
                let right = n == Nav::Right;
                match row {
                    Row::Spot(i) => {
                        let spot = self.game.spots()[i];
                        if right { self.add_chip(&spot, now); } else { self.slip.remove(&spot, chip_step(self.chip(), &spot)); }
                    }
                    Row::Chip => self.step_chip(right),
                    _ => {}
                }
            }
            Nav::Select => match row {
                Row::Spot(i) => { let spot = self.game.spots()[i]; self.add_chip(&spot, now); }
                Row::Chip => self.step_chip(true),
                Row::Start => self.begin(host, now),
                Row::Repeat => { self.slip = self.repeat_slip(); self.cursor = 0; }
                Row::Clear => self.slip.clear(),
                Row::Leave => self.leave(host),
                Row::TableAction(i) => if let Some(id) = actions.id(i) {
                    let back = self.game.table_act(id);
                    if back > 0 { self.ledger.owe(back); self.pay_owed(host); }
                    self.cursor = 0;
                },
                Row::Action(i) => if let Some(id) = actions.id(i) {
                    match self.game.act(host, id) {
                        Ok(step) => self.after(host, step, now),
                        Err(Refusal::Funds) => self.say(b"Not enough cash for that", now),
                        Err(Refusal::Unavailable) => {}
                    }
                },
            },
        }
    }

    fn step_chip(&mut self, up: bool) {
        let n = self.game.chips().len();
        self.chip = if up { (self.chip + 1) % n } else { (self.chip + n - 1) % n };
    }

    fn add_chip(&mut self, spot: &Spot, now: u64) {
        let mut s = *spot;
        s.max = self.game.spot_max(spot).min(spot.max);
        if s.max == 0 { return self.say(b"That bet is closed now", now); }
        if let Err(e) = self.slip.add(&s, chip_step(self.chip(), spot), self.game.limits()) { self.say(e.text(), now); }
    }

    /// Check the slip, take its stake and start the round.
    pub fn begin(&mut self, host: &mut dyn TableHost, now: u64) {
        let riding_only = self.slip.is_empty() && self.game.can_start_empty();
        if !riding_only {
            if let Err(e) = self.slip.check(self.game.spots(), self.game.limits()) { return self.say(e.text(), now); }
        }
        if let Err(e) = self.game.check(&self.slip) { return self.say(e.text(), now); }
        let total = self.game.stake(&self.slip);
        if host.balance().map_or(true, |b| b < total as i64) || !host.take(total) {
            return self.say(b"Not enough cash for that bet", now);
        }
        if !riding_only { self.last_slip = self.slip; }
        let step = self.game.start(&self.slip);
        self.slip.clear();
        self.cursor = 0;
        self.after(host, step, now);
    }

    fn after(&mut self, host: &mut dyn TableHost, step: Step, now: u64) {
        match step {
            Step::Continue => { self.state = State::Playing; }
            Step::Settled(total) => {
                let wait = self.game.reveal_ms();
                if wait > 0 {
                    self.pending = total;
                    self.state = State::Revealing { until: now + wait };
                } else {
                    self.ledger.owe(total);
                    self.reveal(host, now);
                }
            }
        }
        self.cursor = 0;
    }

    /// The result is out: pay, announce and show it.
    fn reveal(&mut self, host: &mut dyn TableHost, now: u64) {
        self.ledger.owe(self.pending);
        self.pending = 0;
        self.pay_owed(host);
        let mut l = LogLine::new();
        self.game.result(&mut l);
        let net = self.game.net();
        if net > 0 { l.text(b"  +").dollars(net); } else if net < 0 { l.text(b"  ").dollars(net); }
        host.notice(&l);
        self.state = State::Result { until: now + self.game.result_ms() };
    }

    /// The panel for this frame.
    pub fn panel(&self, host: &mut dyn TableHost, now: u64) -> Panel {
        let mut p = Panel::default();
        let lim = self.game.limits();
        p.title.text(self.game.name()).text(b"   ").dollars(lim.min as i64).text(b"-").dollars(lim.max as i64);
        let hidden = matches!(self.state, State::Revealing { .. }) || self.state == State::Playing;
        self.game.describe(hidden, &mut p.lines);
        match self.state {
            State::Revealing { .. } => { p.message.text(b"No more bets"); }
            State::Result { .. } => { p.message.text(b"Select: bet again   Back: leave"); }
            _ => {}
        }
        if now < self.message_until { p.message = self.message; }

        let (rows, actions) = self.rows(host);
        if rows.n > 0 {
            let cursor = self.cursor.min(rows.n - 1);
            let first = cursor.saturating_sub(VISIBLE_ROWS / 2).min(rows.n.saturating_sub(VISIBLE_ROWS));
            let last = (first + VISIBLE_ROWS).min(rows.n);
            for (k, i) in (first..last).enumerate() {
                self.row_label(rows.rows[i], &actions, &mut p.rows[k]);
            }
            p.n_rows = last - first;
            p.cursor = Some(cursor - first);
            p.more_above = first > 0;
            p.more_below = last < rows.n;
        }
        p.footer.text(b"Cash ");
        match host.balance() { Some(b) => { p.footer.dollars(b); } None => { p.footer.text(b"?"); } }
        if self.state == State::Betting { p.footer.text(b"   Bet ").dollars(self.slip.total() as i64); }
        p
    }

    fn row_label(&self, row: Row, actions: &Actions, out: &mut LogLine) {
        match row {
            Row::Spot(i) => {
                let s = &self.game.spots()[i];
                out.text(s.label);
                if s.min > self.game.limits().min { out.text(b"  min ").dollars(s.min as i64); }
                if let Some(o) = self.game.pays(s).filter(|_| self.game.spots().len() > 1) { out.text(b"  (pays "); o.write(out); out.text(b")"); }
                let on = self.game.riding(s.id);
                if on > 0 { out.text(b"   on ").dollars(on as i64); }
                let a = self.slip.amount(s.id);
                if a > 0 { out.text(if on > 0 { b" +" as &[u8] } else { b"   " }).dollars(a as i64); }
            }
            Row::Chip => { out.text(b"Chip  < ").dollars(self.chip() as i64).text(b" >"); }
            Row::Start => { out.text(self.game.start_label()); if !self.slip.is_empty() { out.text(b" ").dollars(self.slip.total() as i64); } }
            Row::Repeat => { out.text(b"Repeat last bet ").dollars(self.repeat_slip().total() as i64); }
            Row::Clear => { out.text(b"Clear bets"); }
            Row::Leave => { out.text(b"Leave table"); }
            Row::Action(i) | Row::TableAction(i) => { *out = *actions.label(i); }
        }
    }

    /// The plugin is stopping (a reload): settle and pay what can be paid.
    pub fn shutdown(&mut self, host: &mut dyn TableHost) {
        self.walk_away(host);
        if self.offer_shown { host.offer(None); self.offer_shown = false; }
    }
}

/// What one chip puts on a spot: the chip, made up to a whole number of the spot's
/// units, as a dealer makes a $5 chip into a $6 bet on the six.
pub fn chip_step(chip: u32, spot: &Spot) -> u32 {
    let unit = spot.unit.max(1);
    chip.div_ceil(unit).saturating_mul(unit)
}

// ---- Many tables, one player -------------------------------------------------------

/// A session of any game, as the floor sees it.
pub trait Seat {
    fn tick(&mut self, host: &mut dyn TableHost, here: bool) -> bool;
    /// Not idle, or money still owed.
    fn busy(&self) -> bool;
    fn seated(&self) -> bool;
    fn in_round(&self) -> bool;
    fn name(&self) -> &'static [u8];
    /// Seat the player at once (the game menu).
    fn sit(&mut self, host: &mut dyn TableHost);
    /// Get up between rounds. False during a round.
    fn stand(&mut self, host: &mut dyn TableHost) -> bool;
    fn shutdown(&mut self, host: &mut dyn TableHost);
    /// Payouts the wallet refused, still to be made.
    fn owed(&self) -> u64;
    /// The result is called, or the next bets are open, this many milliseconds from now.
    fn due(&mut self, ms: u64);
    fn state(&self) -> State;
}

impl<G: TableGame> Seat for Session<G> {
    fn tick(&mut self, host: &mut dyn TableHost, here: bool) -> bool { Session::tick(self, host, here) }
    fn busy(&self) -> bool { self.state != State::Idle || self.owed() > 0 }
    fn seated(&self) -> bool { Session::seated(self) }
    fn in_round(&self) -> bool { Session::in_round(self) }
    fn name(&self) -> &'static [u8] { self.game.name() }
    fn sit(&mut self, host: &mut dyn TableHost) { Session::sit(self, host) }
    fn stand(&mut self, host: &mut dyn TableHost) -> bool { Session::stand(self, host) }
    fn shutdown(&mut self, host: &mut dyn TableHost) { Session::shutdown(self, host) }
    fn owed(&self) -> u64 { Session::owed(self) }
    fn due(&mut self, ms: u64) {
        let at = self.clock.total() + ms;
        if let State::Revealing { until } | State::Result { until } = &mut self.state { *until = at; }
    }
    fn state(&self) -> State { self.state }
}

/// A picker of games: the Delete menu (every game, anywhere) or a site's own list (the
/// machines of a slot bank, while the player stands at it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Menu {
    #[default]
    Closed,
    /// The list is open; `cursor` is the highlighted row. `at`: the site whose list it
    /// is, or None for the Delete menu.
    Open { cursor: usize, at: Option<usize> },
    /// Playing the game in this seat, chosen from the list of `at`.
    Playing { seat: usize, at: Option<usize> },
}

/// Routes the player to one table at a time. Each table names the seats (one session per
/// game) it offers; tables of the same game share that session. A table with one seat
/// offers it directly; one with several (a slot bank) offers a list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Floor { active: Option<usize>, menu: Menu, offer_shown: bool }

/// A table on the floor: where it is and the seats it offers (none: no game yet).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Table { pub anchor: Anchor, pub seats: SeatList }

/// The most seats one table offers: a slot bank's machines.
pub const MAX_TABLE_SEATS: usize = 8;

/// A table's seats, held in the table, so a floor read at run time (markers) needs no
/// storage of its own. Reads as a slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeatList { ids: [usize; MAX_TABLE_SEATS], n: usize }

impl SeatList {
    pub const NONE: SeatList = SeatList { ids: [0; MAX_TABLE_SEATS], n: 0 };
    /// The first MAX_TABLE_SEATS of `seats`.
    pub const fn of(seats: &[usize]) -> SeatList {
        let mut s = SeatList::NONE;
        while s.n < seats.len() && s.n < MAX_TABLE_SEATS {
            s.ids[s.n] = seats[s.n];
            s.n += 1;
        }
        s
    }
    /// Adds a seat; false when full.
    pub fn push(&mut self, seat: usize) -> bool {
        if self.n == MAX_TABLE_SEATS { return false; }
        self.ids[self.n] = seat;
        self.n += 1;
        true
    }
}

impl core::ops::Deref for SeatList {
    type Target = [usize];
    fn deref(&self) -> &[usize] { &self.ids[..self.n] }
}

impl Floor {
    pub fn active(&self) -> Option<usize> { self.active }
    pub fn menu(&self) -> Menu { self.menu }

    /// One frame. `able`: the player is alive and on foot (a position alone may not
    /// tell). Returns true while any seat needs ticking every frame.
    pub fn tick(&mut self, host: &mut dyn TableHost, tables: &[Table], seats: &mut [&mut dyn Seat], pos: Point, able: bool) -> bool {
        self.tick_with_menu(host, tables, seats, pos, able, &[])
    }

    /// As tick, with a Delete menu listing the seats in `games` (empty: no menu).
    pub fn tick_with_menu(&mut self, host: &mut dyn TableHost, tables: &[Table], seats: &mut [&mut dyn Seat],
                          pos: Point, able: bool, games: &[usize]) -> bool {
        let n = seats.len();
        let games = &games[..games.iter().take_while(|&&s| s < n).count()];
        let near = |i: usize| able && tables.get(i).map_or(false, |t| t.anchor.near(pos));
        let list = |at: Option<usize>| -> &[usize] {
            match at { Some(i) => tables.get(i).map_or(&[][..], |t| &t.seats[..]), None => games }
        };
        let single = |f: &Floor| f.active.and_then(|i| tables.get(i)).and_then(|t| if t.seats.len() == 1 { Some(t.seats[0]) } else { None });

        if host.menu_pressed() && !games.is_empty() {
            match self.menu {
                Menu::Closed => {
                    // Not while seated at a table on the floor.
                    let seated_here = single(self).map_or(false, |s| s < n && seats[s].seated());
                    if able && !seated_here { self.active = None; self.menu = Menu::Open { cursor: 0, at: None }; }
                }
                Menu::Open { .. } => self.menu = Menu::Closed,
                Menu::Playing { seat, .. } => if seats[seat].stand(host) { self.menu = Menu::Closed },
            }
        }
        // A list closes when the player is lost, or walks away from its site.
        if let Menu::Open { at, .. } = self.menu {
            if !able || at.map_or(false, |i| !near(i)) { self.menu = Menu::Closed; }
        }

        let mut busy = false;
        let mut playing = None;
        let mut want_offer = false;
        match self.menu {
            Menu::Open { cursor, at } => {
                busy = true;
                self.pick(host, seats, list(at), cursor, at);
                // A game chosen this frame is the player's from now: not a seat away.
                if let Menu::Playing { seat, .. } = self.menu { playing = Some(seat); }
            }
            Menu::Playing { seat, at } => {
                let here = able && at.map_or(true, |i| near(i));
                busy |= seats[seat].tick(host, here);
                if seats[seat].seated() {
                    busy = true;
                    playing = Some(seat);
                } else {
                    // Left the game: back to its list, unless the player can't play now.
                    let cursor = list(at).iter().position(|&s| s == seat).unwrap_or(0);
                    self.menu = if here { Menu::Open { cursor, at } } else { Menu::Closed };
                    if self.menu == Menu::Closed { self.active = None; }
                }
            }
            Menu::Closed => {
                if self.active.is_none() {
                    // The nearest table with a game, within its offer area.
                    let mut best: Option<(usize, f32)> = None;
                    for (i, t) in tables.iter().enumerate() {
                        if !t.seats.is_empty() && t.seats.iter().all(|&s| s < n) && near(i) {
                            let d = t.anchor.offer.plan_d2(pos);
                            if best.map_or(true, |(_, b)| d < b) { best = Some((i, d)); }
                        }
                    }
                    self.active = best.map(|(i, _)| i);
                }
                if let Some(i) = self.active {
                    let here = near(i);
                    if let Some(s) = single(self) {
                        let still = seats[s].tick(host, here);
                        if !still && !here { self.active = None; }
                        busy |= still;
                        playing = Some(s);
                    } else if !here {
                        self.active = None;
                    } else {
                        // A site with several games: its own prompt opens its list.
                        busy = true;
                        want_offer = true;
                        self.sync_offer(host, true);
                        if host.offer_taken() {
                            want_offer = false;
                            self.menu = Menu::Open { cursor: 0, at: Some(i) };
                            while host.nav().is_some() {} // the press that opened it is not a choice
                        }
                    }
                }
            }
        }
        self.sync_offer(host, want_offer);
        // Seats away from the player still pay what they owe.
        for (s, seat) in seats.iter_mut().enumerate() {
            if Some(s) != playing && seat.busy() { busy |= seat.tick(host, false); }
        }
        busy
    }

    fn sync_offer(&mut self, host: &mut dyn TableHost, want: bool) {
        if want == self.offer_shown { return; }
        if want { host.offer(Some(&LogLine::from(b"Choose a machine"))); } else { host.offer(None); }
        self.offer_shown = want;
    }

    /// A list of games: one frame of input and drawing.
    fn pick(&mut self, host: &mut dyn TableHost, seats: &mut [&mut dyn Seat], games: &[usize], mut cursor: usize, at: Option<usize>) {
        let rows = games.len() + 1; // the games, then Close
        cursor = cursor.min(rows - 1);
        host.seat_lock();
        while let Some(n) = host.nav() {
            match n {
                Nav::Up => cursor = if cursor == 0 { rows - 1 } else { cursor - 1 },
                Nav::Down => cursor = (cursor + 1) % rows,
                Nav::Back => { self.menu = Menu::Closed; return; }
                Nav::Select if cursor < games.len() => {
                    let s = games[cursor];
                    seats[s].sit(host);
                    self.menu = Menu::Playing { seat: s, at };
                    return;
                }
                Nav::Select => { self.menu = Menu::Closed; return; }
                _ => {}
            }
        }
        self.menu = Menu::Open { cursor, at };
        let mut p = Panel::default();
        if at.is_some() {
            p.title.text(b"Choose a machine");
            p.lines.next().text(b"Pick one to play");
            p.message.text(b"Back closes this list");
        } else {
            p.title.text(b"Casino games");
            p.lines.next().text(b"Choose a game to play here");
            p.message.text(b"Delete closes this menu");
        }
        let first = cursor.saturating_sub(VISIBLE_ROWS / 2).min(rows.saturating_sub(VISIBLE_ROWS));
        let last = (first + VISIBLE_ROWS).min(rows);
        for (k, i) in (first..last).enumerate() {
            if i < games.len() { p.rows[k].text(seats[games[i]].name()); } else { p.rows[k].text(b"Close"); }
        }
        p.n_rows = last - first;
        p.cursor = Some(cursor - first);
        p.more_above = first > 0;
        p.more_below = last < rows;
        p.footer.text(b"Cash ");
        match host.balance() { Some(b) => { p.footer.dollars(b); } None => { p.footer.text(b"?"); } }
        host.draw(&p);
    }

    pub fn shutdown(&mut self, host: &mut dyn TableHost, seats: &mut [&mut dyn Seat]) {
        for seat in seats.iter_mut() { seat.shutdown(host); }
        self.sync_offer(host, false);
        self.active = None;
        self.menu = Menu::Closed;
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;

// Compiled next to the pinned Session rules. Only cabinet sessions call this.
impl<G:TableGame> Session<G> {
    pub fn elapsed(&self)->u64{ self.clock.total() }
    pub fn picked(&self)->usize{self.cursor}
    pub fn cabinet(&mut self, h:&mut dyn TableHost, unit:&mut u32,n:Nav){
        if self.owed()!=0 || self.game.spots().len()!=1 {return}
        let now=self.clock.sample(h.now_ms());
        match self.state {
            State::Result{..}|State::Betting=>{
                if n==Nav::Back {self.stand(h);return}
                let s=self.game.spots()[0];
                let count=(s.max-s.min)/s.unit.max(1)+1;
                match n{
                    Nav::Right|Nav::Up|Nav::More=>{*unit=(*unit+1)%count;self.state=State::Betting},
                    Nav::Left|Nav::Down|Nav::Less=>{*unit=(*unit+count-1)%count;self.state=State::Betting},
                    Nav::Select|Nav::Go=>{
                        self.state=State::Betting;
                        self.slip.clear();
                        let amount=s.min+(*unit%count)*s.unit;
                        if self.slip.add(&s,amount,self.game.limits()).is_ok(){
                            self.message_until=0;
                            self.begin(h,now)
                        }
                        self.slip.clear()
                    },
                    Nav::Back|Nav::Take=>{}
                }
            },
            State::Playing=>{
                let pos=self.cursor;
                self.input(h,match n{Nav::Left=>Nav::Up,Nav::Right=>Nav::Down,k=>k},now);
                // Video poker: the cursor follows the same card after Hold or Release.
                if n==Nav::Select && self.state==State::Playing{self.cursor=pos}
            }
            _=>{}
        }
    }
}

// Position once, then use that geometry both for hit testing and chip placement.
// The last two cells below the betting layout are the chip selector and Spin.
pub fn layout(i:usize,n:usize)->(i32,i32,i32,i32){
 let base=n-36;
 if i>=base&&i<n{return (1+((i-base)/3)as i32,2-((i-base)%3)as i32,1,1)}
 match i {
    0..=5=>(1+2*[2,3,4,1,0,5][i],4,2,1),
    6..=8=>(1+(i as i32-6)*4,3,4,1),
    9..=11=>(13,11-i as i32,1,1),
    12=>if n==49{(0,0,1,3)}else{(0,1,1,2)},
    13=>(0,0,1,1),14=>(0,3,1,2),
    _ if i==n=>(1,5,5,1),
    _=>(7,5,6,1)
 }
}
/// Centre and half size of a spot on the roulette layout, in quarter cells (a number is 4 by 4), for `n` spots.
/// Splits, corners, streets and lines are points and edges between the cells, where a dealer looks for the chip.
pub fn place(i:usize,n:usize)->(i32,i32,i32,i32){
 let core=if n==crate::single::SPOT_COUNT{crate::single::SPOT_CORE}else{crate::roulette::SPOT_CORE};
 if i>=core&&i<n{return if core==49{crate::inside::SINGLE[i-core].grid}else{crate::inside::DOUBLE[i-core].grid}}
 if core==51{match i{12=>return (2,9,2,3),13=>return (2,3,2,3),14=>return (4,12,0,0),_=>{}}}
 let (x,y,w,h)=layout(if i>=n{core+i-n}else{i},core);
 (4*x+2*w,4*y+2*h,2*w,2*h)
}
pub fn neighbor(i:usize,n:usize,nav:Nav)->usize{
 let horiz=matches!(nav,Nav::Left|Nav::Right);
 let sign=if matches!(nav,Nav::Left|Nav::Up){-1}else{1};
 let xy=|a|{let (x,y,w,h)=place(a,n);if horiz{(x,y,w,h)}else{(y,x,h,w)}};
 let (x,y,w,h)=xy(i);
 let mut best=(i32::MAX,i);
 for j in 0..n+2{
    if j==i{continue}
    let (u,v,r,t)=xy(j);let toward=(u-x)*sign;
    if toward<=0||toward<w+r{continue}
    let drift=(v-y).abs();
    // The nearest thing straight ahead: the edge before the next number, the number before the next edge.
    let cost=(toward-w-r)*16+toward+drift+if drift>0&&drift>=t+h{500}else{0};
    if cost<best.0{best=(cost,j)}
 }
 best.1
}
impl<G:TableGame> Session<G>{
 /// One press goes on: the entry is paid and the first hand dealt, or the next hand (a tournament has nothing else to choose).
 pub fn straight_on(&mut self,h:&mut dyn TableHost){
    if self.owed()!=0||!matches!(self.state,State::Result{..}|State::Betting){return}
    let now=self.clock.sample(h.now_ms());self.state=State::Betting;self.slip.clear();
    if !self.game.can_start_empty(){let s=self.game.spots()[0];if self.slip.add(&s,s.min,self.game.limits()).is_err(){return}}
    self.message_until=0;self.begin(h,now);self.slip.clear()
 }
 pub fn rail(&mut self,h:&mut dyn TableHost,n:Nav,single:bool,wheel:bool,last:&mut u32){
    self.rail_with_buyin(h,n,single,wheel,last,0)
 }
 // The game copies its slip at commit, then clears the editable slip.
 // Keep the committed chips on the felt until the dealer sweeps the table.
 pub fn go(&self)->u8{ // what the start button would do: 2 start the round, 1 put the last bets out again
    if self.state!=State::Betting{0}else if !self.slip.is_empty()||self.game.can_start_empty(){2}
    else if !self.repeat_slip().is_empty(){1}else{0}
 }
 /// The side bets that go along with the next hand.
 pub fn extra(&self)->[u32;2]{self.extra}
 /// One press on a side bet: on, more, and off again. It goes up the way a player puts chips: five, ten, twenty-five.
 fn aside(&mut self,k:usize){
    let Some(s)=self.game.spots().get(k+1) else{return};let had=self.extra[k];
    self.extra[k]=[5,10,25].into_iter().filter(|&a|a>=s.min&&a<=s.max).find(|&a|a>had).unwrap_or(0);self.message_until=0
 }
 pub fn placed(&self,id:u8)->u32{
    if self.in_round() || matches!(self.state,State::Result{..}){ self.last_slip.amount(id) }
    else{ self.slip.amount(id) }
 }
 pub fn rail_with_buyin(&mut self,h:&mut dyn TableHost,n:Nav,single:bool,wheel:bool,last:&mut u32,first:u32){
    if self.owed()!=0{return}
    let now=self.clock.sample(h.now_ms());
    if self.state==State::Playing{
        self.input(h,match n{Nav::Left=>Nav::Up,Nav::Right=>Nav::Down,k=>k},now);
        return
    }
    if matches!(self.state,State::Result{..}){
        if n==Nav::Back{self.stand(h);return}
        self.state=State::Betting;
        if !single && n==Nav::Select{
            // A funded poker stack can deal the next hand without asking for
            // another buy-in. Keep a separate explicit press to commit it.
            if self.game.can_start_empty()&&self.game.spots().len()==1{
                let (rows,_)=self.rows(h);
                if let Some(j)=rows.rows[..rows.n].iter().position(|r|matches!(r,Row::Start)){self.cursor=j}
            }
            return
        }
    }
    if self.state!=State::Betting{return}
    // where there are side bets they lie left and right of the ring, and so do their buttons; X takes both off or puts both on
    if single&&self.game.spots().len()>2{match n{
        Nav::Right=>return self.aside(0),Nav::Left=>return self.aside(1),
        Nav::Take=>{if self.extra==[0;2]{self.aside(0);self.aside(1)}else{self.extra=[0;2];self.message_until=0}return}
        _=>{}
    }}
    // Shoulder buttons, X and Y: the same at every table. At blackjack they are the bet and the deal.
    let n=match n{
        Nav::More if single=>Nav::Right,Nav::Less if single=>Nav::Left,Nav::Go if single=>Nav::Select,
        Nav::More|Nav::Less=>{
            let up=n==Nav::More;
            if up&&self.chip+1<self.game.chips().len() || !up&&self.chip>0{self.step_chip(up)}
            self.message_until=0;return
        }
        Nav::Go=>{
            if self.slip.is_empty()&&!self.game.can_start_empty(){
                let again=self.repeat_slip();
                if again.is_empty(){self.say(b"Place a bet first",now)}else{self.slip=again;self.message_until=0}
            }else{self.message_until=0;self.begin(h,now)}
            return
        }
        Nav::Take=>{
            let (rows,_)=self.rows(h);
            let here=match rows.rows[self.cursor.min(rows.n.saturating_sub(1))]{Row::Spot(i) if self.cursor<rows.n=>Some(i),_=>None};
            let spots=self.game.spots();
            let pick=here.filter(|&i|self.slip.amount(spots[i].id)>0)
                .or_else(||Some(*last as usize).filter(|&i|wheel&&i<spots.len()&&self.slip.amount(spots[i].id)>0));
            if let Some(i)=pick{let s=spots[i];self.slip.remove(&s,chip_step(self.chip(),&s))}
            self.message_until=0;return
        }
        k=>k
    };
    if n==Nav::Back{
        if self.slip.is_empty(){self.stand(h);}else{
            self.slip.clear();self.cursor=if wheel{*last as usize}else{0};
            self.message_until=0;
        }
        return
    }
    let spots=self.game.spots();
    if single{
        match n{
            Nav::Right|Nav::Up|Nav::Left|Nav::Down=>{
                let up=matches!(n,Nav::Right|Nav::Up);
                if up&&self.chip+1<self.game.chips().len() || !up&&self.chip>0{self.step_chip(up)}
                self.message_until=0
            },
            Nav::Select=>{
                self.slip.clear();
                let s=spots[0];
                let amount=chip_step(self.chip(),&s).max(s.min);
                if self.slip.add(&s,amount,self.game.limits()).is_ok(){
                    // without the money for all of it, it is the hand alone
                    let more:u32=self.extra.iter().sum();
                    if more>0&&h.balance().is_none_or(|b|b>=(amount+more) as i64){for (k,&a) in self.extra.iter().enumerate(){if a>0{if let Some(e)=spots.get(k+1){let _=self.slip.add(e,a,self.game.limits());}}}}
                    self.message_until=0;self.begin(h,now)}
                self.slip.clear()
            },_=>{}
        }
        return
    }
    let (rows,_)=self.rows(h);
    if rows.n==0{return}
    if wheel{
        let len=spots.len();
        self.cursor=self.cursor.min(len+1);
        if n!=Nav::Select{
            if self.cursor==len+1&&!self.slip.is_empty(){
                // An arrow returns to the last wager before another token is placed.
                // Allow Left on Spin to reach the chip selector directly.
                self.cursor=if n==Nav::Left{len}else{(*last as usize).min(len-1)};
            }else{ self.cursor=neighbor(self.cursor,len,n) }
            self.message_until=0;return
        }
        if self.cursor==len{self.step_chip(true);return}
        if self.cursor==len+1{
            if !self.slip.is_empty(){self.message_until=0;self.begin(h,now)}
            else{self.say(b"Choose a bet on the felt",now)}
            return
        }
    }
    self.cursor=self.cursor.min(rows.n-1);
    if n==Nav::Select{
        if let Row::Spot(i)=rows.rows[self.cursor]{
            let mut s=spots[i];
            s.max=s.max.min(self.game.spot_max(&s));
            let step=chip_step(self.chip(),&s);
            let amount=step.max(s.min.max(first).saturating_sub(self.slip.amount(s.id)));
            if let Err(e)=self.slip.add(&s,amount,self.game.limits()){self.say(e.text(),now);return}
            *last=self.cursor as u32;self.message_until=0;
            if wheel{return} // stay on the felt: the next chip goes down beside this one, Y spins
            if let Some(j)=rows.rows[..rows.n].iter().position(|r|matches!(r,Row::Start)){self.cursor=j}
            return
        }
    }
    // For multi-bet games move along the active choices, with one primary action.
    // Down/Up also move so the keyboard and the stick are interchangeable.
    self.input(h,match n{Nav::Left=>Nav::Up,Nav::Right=>Nav::Down,k=>k},now);
 }
}

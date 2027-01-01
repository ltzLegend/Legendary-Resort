//! The floor and the seat. `Floor` owns everything shared (the ticket book, the jackpot link, the mixer, the
//! pictures) and knows where every machine stands. `Session` is the one machine the player is seated at.
//!
//! Money first, pictures second: a spin's bet and its whole win are written to the book and saved BEFORE a
//! single reel moves. Everything the player then watches is a replay of what is already theirs, so a crash, a
//! reload or walking away mid-spin can never lose or duplicate a cent. The same goes for a bill, a ticket in and
//! a ticket out: the book changes first, the animation follows.

use std::sync::Arc;
use crate::engine::{Game, Grid, Hit, Link, Rng, Spin, Win, MAX_REELS};
use crate::host::{Host, Key, Station, View};
use crate::ledger::{dollars, Book, Op, BILLS_CENTS};
use crate::pack::{Canvas, Pack};
use crate::screen::{self, Overlay, ReelView, Scene};
use crate::sound::{pri, Bus, Mixer};

pub const SCREEN_W: i32 = 720;
pub const SCREEN_H: i32 = 1280;
/// The prompt shows within this of the seat, on the plan.
pub const OFFER_M: f32 = 1.35;
/// A seated player further than this from the seat has left: carried off, teleported, respawned.
pub const LOST_M: f32 = 3.0;
const TAG_REELS: u32 = 1;
const TAG_COUNT: u32 = 2;
const TAG_MUSIC: u32 = 3;
const TAG_SHOW: u32 = 4;
const SIT_MS: u64 = 600;
const LEAVE_MS: u64 = 400;
const CASH_IN_MS: u64 = 1500;
const PRINT_MS: u64 = 2100;
const ATTRACT_AFTER_MS: u64 = 7000;
const LAND_MS: u64 = 300;
const RUN_SPEED: f32 = 26.0; // symbols a second at full speed
const LAND_SYMBOLS: f32 = 3.0;

#[derive(Clone, Debug)]
pub enum StepKind {
    Wheel{from:f32,travel:f32,wedge:usize},
    Hold{coins:Vec<(usize,usize,u64)>,left:u32},
    Reels { grid: Grid, stops: [u16; MAX_REELS], from: [u16; MAX_REELS], stop_ms: [u64; MAX_REELS], suspense_from: usize, free: Option<(u32, u32)> },
    /// A win counting up on the win meter from `from` to `to` cents. tier 0 small .. 4 legendary.
    Win { wins: Vec<Win>, scatter: bool, grid: Grid, from: i64, to: i64, tier: u8 },
    Banner { art: &'static str, line: String },
    More { added: u32 },
    /// The feature's own total on the banner; `meter` is what the win meter reads then (the trigger's pay included).
    Total { cents: i64, spins: u32, meter: i64 },
    Jackpot { tier: usize, name: String, cents: i64 },
}

#[derive(Clone, Debug)]
pub struct Step { pub at: u64, pub dur: u64, pub kind: StepKind, pub free_scene: bool, pub pays: i64 }

#[derive(Clone, Debug)]
enum Ev { Play { cue: &'static str, priority: u8, tag: u32, volume: f32 }, Stop { tag: u32 } }

/// The replay of one committed spin: what the screen and the speakers do, and when.
pub struct Show {
    pub t0: u64,
    /// Time the player skipped, added to the clock. (Never subtract from t0: the game's clock may be small.)
    pub lead: u64,
    pub steps: Vec<Step>,
    sounds: Vec<(u64, Ev)>,
    fired: usize,
    pub dur: u64,
    /// Credit just after the bet left, before any of the win is shown.
    pub credit_start: i64,
    pub meters_before: [f64; 4],
    pub jackpot_end: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Sitting { t0: u64 },
    Ready,
    BillMenu { sel: usize },
    TicketMenu { sel: usize },
    CashIn { t0: u64, cents: i64, from: i64, ticket: bool },
    Playing,
    Printing { t0: u64 },
    TicketOut,
    Info { page: usize },
    Leaving { t0: u64 },
}

pub struct Session {
    pub st: usize,
    pub phase: Phase,
    pub view: View,
    pub level_ix: usize,
    pub show: Option<Show>,
    msg: Option<(String, u64)>,
    idle_since: u64,
    pub grid: Grid,
    pub stops: [u16; MAX_REELS],
    last_win: i64,
    dirty: bool,
    last_draw: u64,
    /// What the screen last showed: credit and win, in cents.
    pub shown: (i64, i64),
}

pub struct Floor {
    pub library:Option<crate::catalog::Library>,
    pub denom_ix:usize,
    pub block_offer:bool,
    pub stations: Vec<Station>,
    pub occupied: Vec<bool>,
    next_attract: Vec<u64>,
    pub game: Arc<Game>,
    pub link: Link,
    pub book: Book,
    pub mixer: Mixer,
    pub pack: Arc<Pack>,
    /// The seat has music of its own on (the free spins, a jackpot): said once to the room when it starts and once
    /// when it ends (`legendary.slots.music`), so the room's music can step back.
    pub loud: bool,
    pub canvas: Canvas,
    rng: Rng,
    pub session: Option<Session>,
    offered: Option<usize>,
    offer_label: String,
    /// A bill refund the game refused: dollars still owed to the wallet, retried every frame.
    pub owed_dollars: i64,
    last_floor_tick: u64,
    pub log_lines: u32,
    /// What the drums behind the glass were last told: the station, the spin, and whether its stop was called.
    drums:(Option<usize>,u64,bool),
    /// How far the player had skipped then: when he stops the reels by hand, they are told again.
    drums_lead:u64,
}

fn plan_d2(a: [f32; 3], b: [f32; 3]) -> f32 { (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) }
fn ease(u: f32) -> f32 { let u = u.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) }
fn frac(t: u64, t0: u64, dur: u64) -> f32 { if dur == 0 { 1.0 } else { ((t.saturating_sub(t0)) as f32 / dur as f32).clamp(0.0, 1.0) } }

impl Floor {
    /// `book_text` is the saved book, if there is one. A book that cannot be read is never replaced silently:
    /// the floor starts closed (Err) and says why.
    pub fn new(h: &mut dyn Host, game: Game, link: Link, pack: Pack, cue_sheet: &str, stations: Vec<Station>) -> Result<Floor, String> {
        let seeds = [link.tiers[0].seed, link.tiers.get(1).map_or(1.0, |t| t.seed), link.tiers.get(2).map_or(1.0, |t| t.seed), link.tiers.get(3).map_or(1.0, |t| t.seed)];
        let mut book = match h.load_book() {
            Some(text) => Book::from_text(&text).map_err(|e| format!("the ticket book could not be read ({}); the machines stay closed so nothing is overwritten", e))?,
            None => Book::new(seeds),
        };
        let mut link = link;
        for i in 0..link.meters.len().min(4) { link.meters[i] = book.meters[i]; }
        if book.pending_bill != 0 {
            let wallet = h.wallet();
            h.log(&format!("LegendarySlots: an unfinished bill of {} was found (the game stopped between the wallet and the book). It is NOT credited. Wallet now: {:?}. Recorded for the cashier.", dollars(book.pending_bill), wallet));
            h.notice("A bill was interrupted last time. See the cashier.");
            book.pending_bill = 0; book.rev += 1;
            h.save_book(&book.to_text());
        }
        let n = stations.len();
        let seed = h.entropy();
        let now = h.now_ms();
        let mut f = Floor { drums:(None,0,true),drums_lead:0,library:None,denom_ix:0,block_offer:false,loud: false, occupied: vec![false; n], next_attract: vec![0; n], stations, game: Arc::new(game), link, book, mixer: Mixer::new(cue_sheet), pack: Arc::new(pack), canvas: Canvas::new(SCREEN_W, SCREEN_H), rng: Rng::new(seed), session: None, offered: None, offer_label: String::new(), owed_dollars: 0, last_floor_tick: 0, log_lines: 0 };
        for i in 0..n { f.next_attract[i] = now + 4000 + f.station_hash(i, 0) % 30_000; }
        h.log(&format!("LegendarySlots: {} machine(s), book rev {}, credit {}, {} ticket(s) unused", n, f.book.rev, dollars(f.book.credit), f.book.unused().len()));
        Ok(f)
    }
    fn station_hash(&self, i: usize, salt: u64) -> u64 { let mut x = 0xcbf2_9ce4_8422_2325u64 ^ salt; for b in self.stations[i].id.bytes() { x ^= b as u64; x = x.wrapping_mul(0x100_0000_01b3); } x ^ (x >> 29) }
    pub fn unit_cents(&self) -> i64 { self.game.denom_cents[self.denom_ix] as i64 }
    pub fn bet_cents(&self, level_ix: usize) -> i64 { self.game.cost as i64 * self.game.levels[level_ix] as i64 * self.unit_cents() }
    fn title_cue(&self, ev: &str) -> String { crate::catalog::cue(&self.game.id,ev) }
    fn say(&mut self, now: u64, text: &str) { if let Some(s) = self.session.as_mut() { s.msg = Some((text.to_string(), now + 2600)); s.dirty = true; } }
    fn ui(&mut self, h: &mut dyn Host, now: u64, cue: &str) { self.mixer.play(h, now, cue, Bus::Seat, pri::UI, None, 1.0, 0.9, 0); }
    fn save(&mut self, h: &mut dyn Host, next: Book) -> bool {
        if h.save_book(&next.to_text()) { self.book = next; true } else { h.log("LegendarySlots: the ticket book could not be saved; nothing was changed"); false }
    }

    /// Another plugin says a guest has taken or left a machine.
    pub fn set_occupied(&mut self, station: &str, taken: bool) { if let Some(i) = self.stations.iter().position(|s| s.id == station) { self.occupied[i] = taken; } }

    // ------------------------------------------------------------------ every frame

    pub fn tick(&mut self, h: &mut dyn Host) {
        let now = h.now_ms();
        self.mixer.tick(h, now);
        if self.owed_dollars > 0 && h.wallet_pay(self.owed_dollars) { h.log(&format!("LegendarySlots: refund of ${} paid", self.owed_dollars)); self.owed_dollars = 0; }
        let player = h.player();
        if self.session.is_some() {
            let st = self.session.as_ref().unwrap().st;
            let lost = match player { None => true, Some(p) => plan_d2(p, self.stations[st].seat) > LOST_M * LOST_M && !matches!(self.session.as_ref().unwrap().phase, Phase::Sitting { .. }) };
            if lost { self.interrupted(h, now, "the player left the seat"); } else { self.run_session(h, now); }
        } else {
            self.offer(h, now, player);
        }
        self.drums(h,now);
        self.ambience(h, now, player);
    }
    /// The drums behind the glass do what the screen does: the plugin that turns them (LegendarySlots45) is told of every spin,
    /// a brake's length before the first reel stands what it stops on, and when the seat is free again.
    fn drums(&mut self,h:&mut dyn Host,now:u64){
        let at=self.session.as_ref().map(|s|s.st);
        if self.drums.0!=at{
            if let Some(i)=self.drums.0{h.emit("legendary.slots",&format!("{{\"id\":\"{}\",\"e\":\"leave\"}}",self.stations[i].id))}
            if let Some(i)=at{h.emit("legendary.slots",&format!("{{\"id\":\"{}\",\"e\":\"sit\"}}",self.stations[i].id))}
            self.drums=(at,0,true);
        }
        let Some(s)=self.session.as_ref() else{return};let id=&self.stations[s.st].id;
        let Some(show)=s.show.as_ref().filter(|_|s.phase==Phase::Playing) else{return};
        let t=now.saturating_sub(show.t0)+show.lead;
        let Some((k,step))=show.steps.iter().enumerate().filter(|(_,x)|t>=x.at&&matches!(x.kind,StepKind::Reels{..}|StepKind::Hold{..})).last() else{return};
        let turn=show.t0<<8|(k as u64+1);let (cols,rows)=(self.game.reels,self.game.rows.min(4));
        let list=|name:&dyn Fn(usize,usize)->String|(0..rows).map(|r|format!("[{}]",(0..cols).map(|c|format!("\"{}\"",name(c,r))).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",");
        let symbol=|n:u8|self.game.symbols.get(n as usize).cloned().unwrap_or_default();
        match &step.kind{
            StepKind::Reels{grid,stop_ms,..}=>{
                if self.drums.1!=turn{self.drums.1=turn;self.drums.2=false;self.drums_lead=show.lead;h.emit("legendary.slots",&format!("{{\"id\":\"{id}\",\"e\":\"spin\"}}"))}
                // Every reel is told when it has to rest, so that it lands with its own sound and with the player's stop.
                let by_hand=self.drums.2&&show.lead!=self.drums_lead;
                if by_hand||!self.drums.2&&t>=step.at+stop_ms[0].saturating_sub(700).max(300){
                    self.drums.2=true;self.drums_lead=show.lead;
                    let rest:Vec<String>=(0..cols).map(|c|(step.at+stop_ms[c]).saturating_sub(t).min(20_000).to_string()).collect();
                    let win:i64=show.steps.iter().map(|x|x.pays).sum();
                    h.emit("legendary.slots",&format!("{{\"id\":\"{id}\",\"e\":\"stop\",\"cells\":[{}],\"at\":[{}],\"win\":{win}}}",list(&|c,r|symbol(grid[c][r])),rest.join(",")));
                }
            }
            StepKind::Hold{coins,..} if self.drums.1!=turn=>{
                self.drums.1=turn;self.drums.2=true;
                // The first picture of the feature is the spin that brought it. After that the held cells stay, the others turn.
                let Some(StepKind::Hold{coins:before,..})=k.checked_sub(1).and_then(|n|show.steps.get(n)).map(|x|&x.kind) else{return};
                let base=show.steps[..k].iter().rev().find_map(|x|if let StepKind::Reels{grid,..}=&x.kind{Some(*grid)}else{None}).unwrap_or(s.grid);
                let plain:Vec<u8>=(0..self.game.symbols.len() as u8).filter(|&n|!matches!(self.game.symbols[n as usize].as_str(),"STONE"|"BLACK"|"WILD"|"SCATTER"|"--")).collect();
                let held=|list:&[(usize,usize,u64)],c:usize,r:usize|list.iter().find(|q|q.0==c&&q.1==r).map(|q|q.2);
                let face=|c:usize,r:usize|match held(coins,c,r){
                    Some(u64::MAX)=>"BLACK".to_string(),Some(_)=>"STONE".to_string(),
                    None if plain.is_empty()=>symbol(base[c][r]),None=>symbol(plain[(c*7+r*5+k*3+base[c][r] as usize)%plain.len()])};
                let stay:String=(0..rows.min(3)).flat_map(|r|(0..cols).map(move |c|(c,r))).map(|(c,r)|if held(before,c,r).is_some(){'1'}else{'0'}).collect();
                h.emit("legendary.slots",&format!("{{\"id\":\"{id}\",\"e\":\"again\",\"cells\":[{}],\"held\":\"{stay}\",\"ms\":{}}}",list(&face),(step.dur*3/4).clamp(300,700)));
            }
            _=>{}
        }
    }

    fn offer(&mut self, h: &mut dyn Host, now: u64, player: Option<[f32; 3]>) {
        let near = player.filter(|_| !self.block_offer).and_then(|p| {
            self.stations.iter().enumerate().map(|(i, s)| (i, plan_d2(p, s.seat), (p[2] - s.seat[2]).abs())).filter(|&(_, d, dz)| d < OFFER_M * OFFER_M && dz < 2.0).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).map(|x| x.0)
        });
        let label = near.map(|i| {
            let s = &self.stations[i];
            if self.book.printer.as_ref().map_or(false, |p| p.from == s.id) { format!("Take your ticket \u{b7} {}", dollars(self.book.printer.as_ref().unwrap().amount)) }
            else if self.book.at.as_deref() == Some(s.id.as_str()) { format!("Resume {} \u{b7} {}", self.title_for(i), dollars(self.book.credit)) }
            else if self.occupied[i] { String::new() }
            else { format!("Play {}", self.title_for(i)) }
        });
        match (near, label) {
            (Some(i), Some(l)) if !l.is_empty() => {
                if self.offered != Some(i) || self.offer_label != l { h.offer(Some(&l)); self.offered = Some(i); self.offer_label = l; }
                if h.offer_taken() { self.take_seat(h, now, i); }
            }
            _ => if self.offered.is_some() { h.offer(None); self.offered = None; self.offer_label.clear(); },
        }
    }

    fn take_seat(&mut self, h: &mut dyn Host, now: u64, i: usize) {
        let id = self.stations[i].id.clone();
        if let Some(other) = self.book.at.clone().filter(|a| *a != id) {
            h.notice(&format!("You have {} at machine {}. Cash out there first.", dollars(self.book.credit + self.book.printer.as_ref().map_or(0, |p| p.amount)), other));
            self.mixer.play(h, now, "shared/refuse", Bus::Seat, pri::UI, None, 1.0, 0.9, 0);
            return;
        }
        if self.occupied[i] { h.notice("This machine is in use."); return; }
        h.offer(None); self.offered = None; self.offer_label.clear();
        if let Err(e)=self.activate_title(i){
            h.log(&format!("Cabinet {id} closed: {e}"));h.notice("Artwork unavailable. No funds taken.");return
        }
        let view = h.sit(&self.stations[i]);
        self.mixer.set_seated(h, now, true);
        self.mixer.play(h, now, "shared/seat", Bus::Seat, pri::UI, None, 1.0, 0.8, 0);
        h.emit("legendary.slots.seat", &format!("{{\"station\":\"{}\",\"state\":\"taken\",\"by\":\"player\"}}", id));
        let (grid, stops) = self.resting_grid(&id);
        let phase = if self.book.printer.is_some() { Phase::TicketOut } else { Phase::Sitting { t0: now } };
        self.session = Some(Session { st: i, phase, view, level_ix: 0, show: None, msg: None, idle_since: now, grid, stops, last_win: 0, dirty: true, last_draw: 0, shown: (0, 0) });
        h.log(&format!("LegendarySlots: seated at {} ({:?}), credit {}", id, view, dollars(self.book.credit)));
    }

    /// What the reels show when the player sits down: the last spin made at this machine, or a fixed starting face.
    fn resting_grid(&self,id:&str) -> (Grid, [u16; MAX_REELS]) {
        let mut stops = [0u16; MAX_REELS];
        match &self.book.last { Some(l) if l.at==id && l.stops.len() == self.game.reels => for i in 0..self.game.reels { stops[i] = l.stops[i] % self.game.strips[i].len() as u16; }, _ => for i in 0..self.game.reels { stops[i] = ((i * 7 + 3) % self.game.strips[i].len()) as u16; } }
        let g = self.game.display_grid(&stops);
        (g, stops)
    }

    /// The seat is given up without the player choosing to: nothing is owed, because nothing was pending.
    fn interrupted(&mut self, h: &mut dyn Host, now: u64, why: &str) {
        let Some(s) = self.session.take() else { return };
        self.mixer.stop_bus(h, Bus::Seat);
        self.mixer.set_seated(h, now, false);
        h.stand(&self.stations[s.st]);
        h.emit("legendary.slots.seat", &format!("{{\"station\":\"{}\",\"state\":\"free\"}}", self.stations[s.st].id));
        if self.loud { self.loud = false; h.emit("legendary.slots.music", &format!("{{\"station\":\"{}\",\"state\":\"off\"}}", self.stations[s.st].id)); }
        h.log(&format!("LegendarySlots: session at {} ended ({}); credit {} stays on the machine, printer {}", self.stations[s.st].id, why, dollars(self.book.credit), self.book.printer.as_ref().map_or("empty".to_string(), |p| dollars(p.amount))));
    }

    /// The plugin is being unloaded or reloaded. The book is already on disk.
    pub fn shutdown(&mut self, h: &mut dyn Host) {
        let now = h.now_ms();
        if self.session.is_some() { self.interrupted(h, now, "the plugin is unloading"); }
        if self.offered.is_some() { h.offer(None); self.offered = None; }
        self.mixer.stop_all(h);
    }

    // ------------------------------------------------------------------ the seat

    fn run_session(&mut self, h: &mut dyn Host, now: u64) {
        h.lock_input();
        let mut keys = Vec::new();
        h.keys(&mut keys);
        for k in keys { self.key(h, now, k); if self.session.is_none() { return; } }
        self.advance(h, now);
        if self.session.is_none() { return; }
        self.draw(h, now);
    }

    fn key(&mut self, h: &mut dyn Host, now: u64, k: Key) {
        let Some(s) = self.session.as_mut() else { return };
        s.idle_since = now; s.dirty = true;
        let st_id = self.stations[s.st].id.clone();
        match (s.phase.clone(), k) {
            (Phase::Ready, Key::A) if self.library.is_some() && self.book.credit<self.game.cost as i64*self.game.levels[s.level_ix] as i64*self.game.denom_cents.get(self.denom_ix).copied().unwrap_or(1) as i64 => {
                // a ticket in his pocket goes in first (the owner, 24 Dec 2026: "If I have a ticket it should be the automatic first option to play with")
                if let Some(id)=self.book.unused().first().map(|t|t.id){self.ticket_in(h,now,id)}else{s.phase=Phase::BillMenu{sel:0};self.ui(h,now,"shared/button_press");}
            }
            (Phase::Ready, Key::A) => self.spin(h, now),
            (Phase::Ready, Key::Up|Key::Down)=>{
                let mut offers:Vec<(u64,usize,usize)>=self.game.denom_cents.iter().enumerate()
                    .flat_map(|(di,coin)|self.game.levels.iter().enumerate().map(move |(li,level)|(coin*(*level as u64),di,li))).collect();
                offers.sort_unstable();
                if let Some(pos)=offers.iter().position(|q|q.1==self.denom_ix&&q.2==s.level_ix){
                    let next=if k==Key::Up{(pos+1).min(offers.len()-1)}else{pos.saturating_sub(1)};
                    self.denom_ix=offers[next].1;s.level_ix=offers[next].2;
                }
                self.ui(h,now,"shared/bet_change");
            }
            // On a pad everything is on the d-pad, A and B: those are the buttons the game lets a plugin keep to itself.
            (Phase::Ready, Key::X) | (Phase::Ready, Key::Left) => { s.phase = Phase::BillMenu { sel: 0 }; self.ui(h, now, "shared/button_press"); }
            (Phase::Ready, Key::Y) => { if self.book.unused().is_empty() { self.say(now, "You have no tickets"); self.ui(h, now, "shared/refuse"); } else { s.phase = Phase::TicketMenu { sel: 0 }; self.ui(h, now, "shared/button_press"); } }
            (Phase::Ready, Key::Info) | (Phase::Ready, Key::Right) => { s.phase = Phase::Info { page: 0 }; self.ui(h, now, "shared/button_press"); }
            (Phase::Sitting { .. }, Key::B) if self.book.credit == 0 => {s.phase=Phase::Leaving{t0:now};}
            (Phase::Ready, Key::B) => { if self.book.credit > 0 { self.cash_out(h, now); } else { s.phase = Phase::Leaving { t0: now }; } }
            (Phase::BillMenu { sel }, Key::Left) | (Phase::BillMenu { sel }, Key::Up) => { s.phase = Phase::BillMenu { sel: sel.saturating_sub(1) }; self.ui(h, now, "shared/bet_change"); }
            (Phase::BillMenu { sel }, Key::Right) | (Phase::BillMenu { sel }, Key::Down) => { let last = self.book.unused().len() + BILLS_CENTS.len() - 1; s.phase = Phase::BillMenu { sel: (sel + 1).min(last) }; self.ui(h, now, "shared/bet_change"); }
            // his tickets come first, the newest before the others, then the bills
            (Phase::BillMenu { sel }, Key::A) => { let mine: Vec<u32> = self.book.unused().iter().map(|t| t.id).collect(); if let Some(&id) = mine.get(sel) { self.ticket_in(h, now, id); } else { self.bill(h, now, BILLS_CENTS[(sel - mine.len()).min(BILLS_CENTS.len() - 1)]); } }
            (Phase::BillMenu { .. }, Key::Y) => { if !self.book.unused().is_empty() { s.phase = Phase::TicketMenu { sel: 0 }; self.ui(h, now, "shared/button_press"); } }
            (Phase::BillMenu { .. }, Key::B) | (Phase::TicketMenu { .. }, Key::B) | (Phase::Info { .. }, Key::B) | (Phase::Info { .. }, Key::Info) | (Phase::Info { .. }, Key::A) => { s.phase = Phase::Ready; self.ui(h, now, "shared/button_release"); }
            (Phase::TicketMenu { sel }, Key::Up) | (Phase::TicketMenu { sel }, Key::Left) => { s.phase = Phase::TicketMenu { sel: sel.saturating_sub(1) }; self.ui(h, now, "shared/bet_change"); }
            (Phase::TicketMenu { sel }, Key::Down) | (Phase::TicketMenu { sel }, Key::Right) => { let n = self.book.unused().len(); s.phase = Phase::TicketMenu { sel: (sel + 1).min(n.saturating_sub(1)) }; self.ui(h, now, "shared/bet_change"); }
            (Phase::TicketMenu { sel }, Key::A) => { let id = self.book.unused().get(sel).map(|t| t.id); if let Some(id) = id { self.ticket_in(h, now, id); } }
            (Phase::Info { page }, Key::Left) | (Phase::Info { page }, Key::Up) => { s.phase = Phase::Info { page: page.saturating_sub(1) }; self.ui(h, now, "shared/bet_change"); }
            (Phase::Info { page }, Key::Right) | (Phase::Info { page }, Key::Down) => { s.phase = Phase::Info { page: (page + 1).min(1) }; self.ui(h, now, "shared/bet_change"); }
            (Phase::Playing, Key::A) => self.skip(h, now),
            (Phase::TicketOut, Key::A) | (Phase::TicketOut, Key::B) | (Phase::TicketOut, Key::Y) => {
                match self.book.apply(&st_id, &Op::Take) {
                    Ok(b) => { let amount = b.tickets.last().map_or(0, |t| t.amount); let id = b.tickets.len(); if self.save(h, b) { self.ui(h, now, "shared/ticket_take"); self.session.as_mut().unwrap().phase = Phase::Ready; self.say(now, &format!("Ticket {} \u{b7} {} is yours", id, dollars(amount))); } }
                    Err(e) => self.say(now, &e),
                }
            }
            _ => {}
        }
    }

    fn bill(&mut self, h: &mut dyn Host, now: u64, cents: i64) {
        let st_id = self.stations[self.session.as_ref().unwrap().st].id.clone();
        let dollars_ = cents / 100;
        if h.wallet().map_or(true, |w| w < dollars_) { self.say(now, "Not enough cash"); self.ui(h, now, "shared/refuse"); return; }
        if let Err(e) = self.book.apply(&st_id, &Op::Bill { amount: cents }) { self.say(now, &e); self.ui(h, now, "shared/refuse"); return; }
        // 1. write down that a bill is on its way, 2. take it from the wallet, 3. write the credit.
        let mut intent = self.book.clone(); intent.pending_bill = cents; intent.rev += 1;
        if !self.save(h, intent) { self.say(now, "Machine unavailable"); return; }
        if !h.wallet_take(dollars_) {
            let mut back = self.book.clone(); back.pending_bill = 0; back.rev += 1; self.save(h, back);
            self.say(now, "Not enough cash"); self.ui(h, now, "shared/refuse"); return;
        }
        let from = self.book.credit;
        let mut done = self.book.apply(&st_id, &Op::Bill { amount: cents }).expect("checked above"); done.pending_bill = 0;
        if !self.save(h, done) {
            if !h.wallet_pay(dollars_) { self.owed_dollars += dollars_; h.log(&format!("LegendarySlots: refund of ${} refused; it will be retried", dollars_)); }
            self.say(now, "Machine unavailable"); return;
        }
        self.ui(h, now, "shared/bill_in");
        self.session.as_mut().unwrap().phase = Phase::CashIn { t0: now, cents, from, ticket: false };
        h.log(&format!("LegendarySlots: {} bill in at {}, credit {}", dollars(cents), st_id, dollars(self.book.credit)));
    }

    fn ticket_in(&mut self, h: &mut dyn Host, now: u64, id: u32) {
        let st_id = self.stations[self.session.as_ref().unwrap().st].id.clone();
        let from = self.book.credit;
        match self.book.apply(&st_id, &Op::Insert { id }) {
            Ok(b) => { let cents = b.credit - from; if self.save(h, b) { self.ui(h, now, "shared/ticket_in"); self.session.as_mut().unwrap().phase = Phase::CashIn { t0: now, cents, from, ticket: true }; h.log(&format!("LegendarySlots: ticket {} ({}) in at {}", id, dollars(cents), st_id)); } else { self.say(now, "Machine unavailable"); } }
            Err(e) => { self.say(now, &e); self.ui(h, now, "shared/refuse"); }
        }
    }

    fn cash_out(&mut self, h: &mut dyn Host, now: u64) {
        let st_id = self.stations[self.session.as_ref().unwrap().st].id.clone();
        match self.book.apply(&st_id, &Op::Print) {
            Ok(b) => { let amount = b.printer.as_ref().map_or(0, |p| p.amount); if self.save(h, b) { self.ui(h, now, "shared/ticket_print"); self.session.as_mut().unwrap().phase = Phase::Printing { t0: now }; h.log(&format!("LegendarySlots: ticket for {} printed at {}", dollars(amount), st_id)); } else { self.say(now, "Machine unavailable"); } }
            Err(e) => self.say(now, &e),
        }
    }

    fn spin(&mut self, h: &mut dyn Host, now: u64) {
        let s = self.session.as_ref().unwrap();
        let (st_id, level, bet) = (self.stations[s.st].id.clone(), self.game.levels[s.level_ix], self.bet_cents(s.level_ix));
        if self.book.credit < bet { self.say(now, "Insert cash or a ticket to play"); self.ui(h, now, "shared/refuse"); return; }
        let (link_before, rng_before) = (self.link.clone(), self.rng.clone());
        let spin = self.game.spin(level, &mut self.rng, true);
        if spin.bet.checked_mul(self.unit_cents() as u64)!=Some(bet as u64){
            self.rng=rng_before;self.say(now,"Bet unavailable");return
        }
        let hit = self.link.on_spin(bet as f64 / 100.0, &mut self.rng);
        let win = spin.win as i64 * self.unit_cents() + hit.as_ref().map_or(0, |x| x.cents as i64);
        let mut meters = [1.0f64; 4];
        for i in 0..self.link.meters.len().min(4) { meters[i] = self.link.meters[i]; }
        let stops: Vec<u16> = spin.stops[..self.game.reels].to_vec();
        let next = match self.book.apply(&st_id, &Op::Spin { bet, win, stops, meters }) { Ok(b) => b, Err(e) => { self.link = link_before; self.rng = rng_before; self.say(now, &e); return; } };
        let credit_start = self.book.credit - bet;
        if !self.save(h, next) { self.link = link_before; self.rng = rng_before; self.say(now, "Machine unavailable"); return; }
        // From here on the result is the player's. The rest is only how it is shown.
        let mut mb = [1.0f64; 4];
        for i in 0..link_before.meters.len().min(4) { mb[i] = link_before.meters[i]; }
        let from = self.session.as_ref().unwrap().stops;
        let show = self.build_show(now, &spin, hit.as_ref(), bet, credit_start, from, mb);
        let s = self.session.as_mut().unwrap();
        s.show = Some(show); s.phase = Phase::Playing; s.last_win = 0; s.grid = spin.grid; s.stops = spin.stops;
        if win > 0 { h.emit("legendary.slots.win", &format!("{{\"station\":\"{}\",\"cents\":{},\"bet\":{}}}", st_id, win, bet)); }
    }

    fn reel_step(&self, at: u64, grid: Grid, stops: [u16; MAX_REELS], from: [u16; MAX_REELS], quick: bool, free: Option<(u32, u32)>, free_scene: bool, sounds: &mut Vec<(u64, Ev)>) -> Step {
        let n = self.game.reels;
        let (first, gap) = if quick { (520u64, 190u64) } else { (760, 270) };
        // Two scatters already in view make every later reel worth waiting for.
        let (mut seen, mut suspense_from) = (0, n);
        for i in 0..n { if seen >= 2 && suspense_from == n { suspense_from = i; } for r in 0..self.game.rows { if Some(grid[i][r]) == self.game.scatter { seen += 1; } } }
        let mut stop_ms = [0u64; MAX_REELS];
        let mut t = first;
        for i in 0..n { if i > 0 { t += gap; } if i >= suspense_from && i > 0 { t += 950; } stop_ms[i] = t; }
        if !quick { sounds.push((at, Ev::Play { cue: "spin_start", priority: pri::REEL, tag: TAG_SHOW, volume: 0.9 })); }
        sounds.push((at + 60, Ev::Play { cue: "reel_spin", priority: pri::REEL, tag: TAG_REELS, volume: if quick { 0.6 } else { 0.85 } }));
        const STOPS: [&str; 5] = ["reel_stop_1", "reel_stop_2", "reel_stop_3", "reel_stop_4", "reel_stop_5"];
        for i in 0..n { sounds.push((at + stop_ms[i] - 40, Ev::Play { cue: STOPS[i.min(4)], priority: pri::REEL + 1, tag: TAG_SHOW, volume: 0.9 })); }
        if suspense_from < n && suspense_from > 0 { sounds.push((at + stop_ms[suspense_from - 1] + 60, Ev::Play { cue: "anticipation", priority: pri::WIN, tag: TAG_SHOW, volume: 0.9 })); }
        sounds.push((at + stop_ms[n - 1], Ev::Stop { tag: TAG_REELS }));
        Step { at, dur: stop_ms[n - 1] + 280, kind: StepKind::Reels { grid, stops, from, stop_ms, suspense_from, free }, free_scene, pays: 0 }
    }

    fn win_step(&self, at: u64, wins: &[Win], scatter: bool, grid: Grid, from: i64, to: i64, bet: i64, quick: bool, free_scene: bool, sounds: &mut Vec<(u64, Ev)>) -> Step {
        let ratio = (to - from) as f64 / bet as f64;
        let tier: u8 = if ratio >= 100.0 { 4 } else if ratio >= 50.0 { 3 } else if ratio >= 20.0 { 2 } else if ratio >= 5.0 { 1 } else { 0 };
        let (cue, dur): (&'static str, u64) = match (tier, quick) { (0, false) => ("win_small", 1000), (0, true) => ("win_small", 700), (1, false) => ("win_medium", 2600), (1, true) => ("win_medium", 1700), (_, false) => ("win_large", 5800), (_, true) => ("win_large", 3600) };
        sounds.push((at, Ev::Play { cue, priority: pri::WIN, tag: TAG_SHOW, volume: 1.0 }));
        if tier >= 1 {
            sounds.push((at + 150, Ev::Play { cue: "count_loop", priority: pri::UI, tag: TAG_COUNT, volume: 0.7 }));
            sounds.push((at + dur - 420, Ev::Stop { tag: TAG_COUNT }));
            if !quick { sounds.push((at + dur - 420, Ev::Play { cue: "count_end", priority: pri::WIN, tag: TAG_SHOW, volume: 0.8 })); }
        }
        Step { at, dur, kind: StepKind::Win { wins: wins.to_vec(), scatter, grid, from, to, tier }, free_scene, pays: to - from }
    }

    /// Lay the whole replay out on a time line: reels, wins, the feature spin by spin, the jackpot.
// Playback of the committed result only. No new draws and no wallet access.
fn bonus_timeline(&self, spin:&Spin, at:u64, sounds:&mut Vec<(u64,Ev)>, steps:&mut Vec<Step>)->u64 {
    use std::f32::consts::TAU;
    let mut t=at;
    if let Some(w)=&spin.wheel{
        let count=self.game.wedges.len();
        let mut from=0.;
        for (index,&k) in w.path.iter().enumerate(){
            let dur=if index==0{2650}else{2010};
            let travel=TAU*2.0+(-TAU*k as f32/count as f32-from).rem_euclid(TAU);
            let mut prev=0;
            for n in 1..=(travel/TAU*count as f32).floor() as u64{
                let u=1.-(1.-(n as f32*TAU/count as f32/travel).min(1.)).cbrt();
                let when=(u*(dur-520) as f32) as u64;
                if when>=prev+75&&when<dur-640 {
                    sounds.push((t+when,Ev::Play{cue:"wheel_tick",priority:pri::REEL,tag:TAG_SHOW,volume:0.48}));
                    prev=when;
                }
            }
            sounds.push((t+dur-520,Ev::Play{cue:"wheel_stop",priority:pri::FEATURE,tag:TAG_SHOW,volume:0.95}));
            steps.push(Step{at:t,dur,kind:StepKind::Wheel{from,travel,wedge:k},free_scene:false,pays:0});
            from=-TAU*k as f32/count as f32;
            t+=dur;
        }
    }
    if let Some(hold)=&spin.hold{
        let mut grid=hold.start;
        let mut left=3u32;
        sounds.push((t,Ev::Play{cue:"feature_trigger",priority:pri::FEATURE,tag:TAG_SHOW,volume:0.78}));
        for frame in 0..=hold.steps.len(){
            if frame!=0{
                let landed=&hold.steps[frame-1];
                left=if landed.is_empty(){left.saturating_sub(1)}else{3};
                for &(col,row,value) in landed {grid[col][row]=value}
                let cue=if landed.iter().any(|v|v.2<0){"pearl_black"}else if !landed.is_empty(){"pearl_land"}else{"respin"};
                sounds.push((t,Ev::Play{cue,priority:pri::REEL,tag:TAG_SHOW,volume:0.78}));
            }
            let mut coins=Vec::new();
            for (x,column) in grid.iter().enumerate(){for (y,&v) in column.iter().enumerate(){
                if v!=0{coins.push((x,y,if v<0{u64::MAX}else{v as u64*spin.bet}))}
            }}
            let dur=if frame==hold.steps.len(){1350}else if frame==0{1100}else{620};
            if coins.len()==self.game.reels*self.game.rows {left=0}
            steps.push(Step{at:t,dur,kind:StepKind::Hold{coins,left},free_scene:false,pays:0});
            t+=dur;
        }
        debug_assert_eq!(grid,hold.cells);
    }
    // Top Billing already has its entire award in the following free spins.
    if spin.feature.is_none() && spin.bonus_win()!=0 {
        let from=spin.base_win() as i64*self.unit_cents();
        let to=spin.win as i64*self.unit_cents();
        let st=self.win_step(t,&[],false,spin.grid,from,to,spin.bet as i64*self.unit_cents(),false,false,sounds);
        t+=st.dur;steps.push(st);
    }
    t
}

    fn build_show(&self, now: u64, spin: &Spin, hit: Option<&Hit>, bet: i64, credit_start: i64, from: [u16; MAX_REELS], meters_before: [f64; 4]) -> Show {
        let unit = self.unit_cents();
        let (mut steps, mut sounds, mut t) = (Vec::new(), Vec::new(), 0u64);
        if self.game.id=="triple-legend"{
            sounds.push((t,Ev::Play{cue:"handle_pull",priority:pri::REEL,tag:TAG_SHOW,volume:0.6}));
        }
        let st = self.reel_step(t, spin.grid, spin.stops, from, false, None, false, &mut sounds); t += st.dur; steps.push(st);
        let base = spin.base_win() as i64 * unit;
        if base > 0 { let st = self.win_step(t, &spin.wins, spin.scatter_win > 0, spin.grid, 0, base, bet, false, false, &mut sounds); t += st.dur; steps.push(st); }
        t=self.bonus_timeline(spin,t,&mut sounds,&mut steps);
        if let Some(f) = &spin.feature {
            let intro = self.mixer.length_ms(&self.title_cue("feature_trigger")).max(3000) as u64;
            sounds.push((t, Ev::Play { cue: "feature_trigger", priority: pri::FEATURE, tag: TAG_SHOW, volume: 1.0 }));
            steps.push(Step { at: t, dur: intro, kind: StepKind::Banner { art: "b_encore", line: format!("{} FREE SPINS", f.awarded) }, free_scene: false, pays: 0 });
            t += intro;
            sounds.push((t, Ev::Play { cue: "bonus_music", priority: pri::MUSIC, tag: TAG_MUSIC, volume: 0.8 }));
            let (mut total, mut left, mut prev) = (0i64, f.awarded, spin.stops);
            for (k, fs) in f.spins.iter().enumerate() {
                left = left - 1 + fs.added;
                let mut face=fs.grid;
                if self.game.id=="lagoon-lights"{
                    if let Some(icon)=self.game.symbol("LANTERN"){
                        for x in 0..self.game.reels{for y in 0..self.game.rows{if fs.sticky[x][y]{face[x][y]=icon}}}
                    }
                }
                let st = self.reel_step(t, face, fs.stops, prev, true, Some((k as u32 + 1, left)), true, &mut sounds); t += st.dur; steps.push(st);
                prev = fs.stops;
                let w = fs.win as i64 * unit;
                if w > 0 { let st = self.win_step(t, &fs.wins, fs.scatters >= 3, face, base + total, base + total + w, bet, true, true, &mut sounds); t += st.dur; steps.push(st); total += w; }
                if fs.added > 0 { sounds.push((t, Ev::Play { cue: "win_small", priority: pri::WIN, tag: TAG_SHOW, volume: 0.9 })); steps.push(Step { at: t, dur: 1200, kind: StepKind::More { added: fs.added }, free_scene: true, pays: 0 }); t += 1200; }
            }
            sounds.push((t, Ev::Stop { tag: TAG_MUSIC }));
            let outro = self.mixer.length_ms(&self.title_cue("bonus_end")).max(3000) as u64;
            sounds.push((t, Ev::Play { cue: "bonus_end", priority: pri::FEATURE, tag: TAG_SHOW, volume: 1.0 }));
            steps.push(Step { at: t, dur: outro, kind: StepKind::Total { cents: total, spins: f.played, meter: base + total }, free_scene: true, pays: 0 });
            t += outro;
            debug_assert_eq!(total, f.win as i64 * unit);
        }
        let mut jackpot_end = 0;
        if let Some(hh) = hit {
            let d = self.mixer.length_ms(&self.title_cue("jackpot")).max(6000) as u64;
            sounds.push((t, Ev::Play { cue: "jackpot", priority: pri::JACKPOT, tag: TAG_SHOW, volume: 1.0 }));
            steps.push(Step { at: t, dur: d, kind: StepKind::Jackpot { tier: hh.tier, name: self.link.tiers[hh.tier].name.to_uppercase(), cents: hh.cents as i64 }, free_scene: false, pays: hh.cents as i64 });
            t += d; jackpot_end = t;
        }
        sounds.sort_by_key(|e| e.0);
        Show { t0: now, lead: 0, steps, sounds, fired: 0, dur: t, credit_start, meters_before, jackpot_end }
    }

    /// The player pressed the button during the replay: finish the part being shown.
    fn skip(&mut self, h: &mut dyn Host, now: u64) {
        let Some(show) = self.session.as_mut().and_then(|s| s.show.as_mut()) else { return };
        let t = now.saturating_sub(show.t0) + show.lead;
        let Some(step) = show.steps.iter().find(|s| t >= s.at && t < s.at + s.dur) else { return };
        // Banners, totals and jackpots play out; reels stop early and wins finish counting.
        let target = match &step.kind { StepKind::Reels { .. } | StepKind::Win { .. } | StepKind::More { .. } => step.at + step.dur - 1, _ => return };
        if target <= t + 120 { return; }
        // Sounds that would have started in the part skipped are dropped; their stops still happen.
        let mut stops = Vec::new();
        while show.fired < show.sounds.len() && show.sounds[show.fired].0 <= target { if let Ev::Stop { tag } = show.sounds[show.fired].1 { stops.push(tag); } show.fired += 1; }
        show.lead += target - t;
        self.mixer.stop_tag(h, TAG_SHOW);
        for tag in stops { self.mixer.stop_tag(h, tag); }
        self.mixer.stop_tag(h, TAG_REELS); self.mixer.stop_tag(h, TAG_COUNT);
        let _ = h;
    }

    fn advance(&mut self, h: &mut dyn Host, now: u64) {
        let title = self.game.id.clone();
        let bets: Vec<i64> = (0..self.game.levels.len()).map(|i| self.bet_cents(i)).collect();
        let Some(s) = self.session.as_mut() else { return };
        match s.phase.clone() {
            Phase::Sitting { t0 } => { s.dirty = true; if now >= t0 + SIT_MS { s.phase = Phase::Ready; s.idle_since = now; } }
            Phase::CashIn { t0, .. } => { s.dirty = true; if now >= t0 + CASH_IN_MS { s.phase = Phase::Ready; s.idle_since = now; } }
            Phase::Printing { t0 } => { s.dirty = true; if now >= t0 + PRINT_MS { s.phase = Phase::TicketOut; } }
            Phase::Leaving { t0 } => {
                s.dirty = true;
                if now >= t0 + LEAVE_MS {
                    let st = s.st;
                    self.session = None;
                    self.mixer.stop_bus(h, Bus::Seat);
                    self.mixer.set_seated(h, now, false);
                    h.stand(&self.stations[st]);
                    h.emit("legendary.slots.seat", &format!("{{\"station\":\"{}\",\"state\":\"free\"}}", self.stations[st].id));
                    if self.loud { self.loud = false; h.emit("legendary.slots.music", &format!("{{\"station\":\"{}\",\"state\":\"off\"}}", self.stations[st].id)); }
                    h.log(&format!("LegendarySlots: left {}", self.stations[st].id));
                }
            }
            Phase::Playing => {
                s.dirty = true;
                let st_ix = s.st;
                let show = s.show.as_mut().unwrap();
                let t = now.saturating_sub(show.t0) + show.lead;
                let mut due = Vec::new();
                while show.fired < show.sounds.len() && show.sounds[show.fired].0 <= t { due.push(show.sounds[show.fired].1.clone()); show.fired += 1; }
                let done = t >= show.dur;
                if done { s.last_win = show.steps.iter().map(|x| x.pays).sum(); s.show = None; s.phase = Phase::Ready; s.idle_since = now; }
                for ev in due {
                    match ev {
                        Ev::Play { cue, priority, tag, volume } => {
                            self.mixer.play(h, now, &crate::catalog::cue(&title,cue), Bus::Seat, priority, None, 1.0, volume, tag);
                            if (cue == "bonus_music" || cue == "jackpot") && !self.loud { self.loud = true; h.emit("legendary.slots.music", &format!("{{\"station\":\"{}\",\"state\":\"on\",\"why\":\"{}\"}}", self.stations[st_ix].id, if cue == "jackpot" { "jackpot" } else { "feature" })); }
                        }
                        Ev::Stop { tag } => self.mixer.stop_tag(h, tag),
                    }
                }
                if done { self.mixer.stop_tag(h, TAG_REELS); self.mixer.stop_tag(h, TAG_COUNT); self.mixer.stop_tag(h, TAG_MUSIC); if self.loud { self.loud = false; h.emit("legendary.slots.music", &format!("{{\"station\":\"{}\",\"state\":\"off\"}}", self.stations[st_ix].id)); } }
            }
            Phase::Ready => { if let Some((_, until)) = &s.msg { if now >= *until { s.msg = None; s.dirty = true; } } if self.book.credit < bets[s.level_ix] && now >= s.idle_since + ATTRACT_AFTER_MS { s.dirty = true; } }
            _ => { if let Some((_, until)) = &s.msg { if now >= *until { s.msg = None; s.dirty = true; } } }
        }
    }

    // ------------------------------------------------------------------ what the screen shows now

    /// Where a reel is at `t` ms into its step: its strip position (row 0), and whether it is a blur.
    fn reel_view(&self, t: u64, i: usize, stop: u16, from: u16, stop_ms: u64) -> ReelView {
        let start = 70 * i as u64;
        let (stop_f, land0) = (stop as f32, stop_ms.saturating_sub(LAND_MS));
        if t >= stop_ms { return ReelView { pos: stop_f, blur: false }; }
        if t < start { return ReelView { pos: from as f32, blur: false }; }
        if t < start + 110 { let u = (t - start) as f32 / 110.0; return ReelView { pos: from as f32 + 0.22 * (u * std::f32::consts::PI).sin(), blur: false }; } // the wind-up: a small lift before the drop
        if t < land0 { return ReelView { pos: stop_f + LAND_SYMBOLS + RUN_SPEED * (land0 - t) as f32 / 1000.0, blur: true }; }
        let u = (t - land0) as f32 / LAND_MS as f32;
        let c1 = 1.15f32;
        let e = 1.0 + (c1 + 1.0) * (u - 1.0).powi(3) + c1 * (u - 1.0).powi(2); // runs past the stop a little, then settles back
        ReelView { pos: stop_f + LAND_SYMBOLS * (1.0 - e), blur: false }
    }

    fn draw(&mut self, h: &mut dyn Host, now: u64) {
        let s = self.session.as_ref().unwrap();
        let (bet, level) = (self.bet_cents(s.level_ix), self.game.levels[s.level_ix]);
        let mut sc = Scene::new(self.game.clone());
        sc.bet = bet; sc.level = level; sc.credit = self.book.credit; sc.win = s.last_win; sc.time = now as f32 / 1000.0;
        for i in 0..4 { sc.meters[i] = if i < self.link.meters.len() { self.link.meters[i] } else { 0.0 }; }
        for i in 0..self.game.reels { sc.reels[i] = ReelView { pos: s.stops[i] as f32, blur: false }; }
        let custom=self.game.id!="standing-ovation";
        if custom {sc.settled=Some(s.grid)}
        let mut opacity = 1.0;
        let wallet = h.wallet();
        match &s.phase {
            Phase::Sitting { t0 } => opacity = ease(frac(now, *t0, SIT_MS)),
            Phase::Leaving { t0 } => opacity = 1.0 - ease(frac(now, *t0, LEAVE_MS)),
            Phase::BillMenu { sel } => sc.overlay = Overlay::Bills { sel: *sel, wallet: wallet.unwrap_or(0), tickets: self.book.unused().iter().map(|t| t.amount).collect() },
            Phase::TicketMenu { sel } => sc.overlay = Overlay::Tickets { list: self.book.unused().iter().map(|t| (t.id, t.amount, t.from.clone())).collect(), sel: *sel },
            Phase::CashIn { t0, cents, from, ticket } => { let u = frac(now, *t0, CASH_IN_MS); sc.credit = *from + ((*cents as f64) * ease(((u - 0.45) / 0.5).clamp(0.0, 1.0)) as f64).round() as i64; sc.overlay = Overlay::CashIn { cents: *cents, ticket: *ticket, u }; }
            Phase::Printing { t0 } => { let p = self.book.printer.as_ref(); sc.overlay = Overlay::Printing { cents: p.map_or(0, |p| p.amount), id: p.map_or(0, |p| p.id), u: frac(now, *t0, PRINT_MS) }; }
            Phase::TicketOut => { let p = self.book.printer.as_ref(); sc.overlay = Overlay::TicketOut { cents: p.map_or(0, |p| p.amount), id: p.map_or(0, |p| p.id) }; }
            Phase::Info { page } => sc.overlay = Overlay::Info { page: *page },
            Phase::Ready => { if self.book.credit < bet && now >= s.idle_since + ATTRACT_AFTER_MS { sc.attract = Some((now - s.idle_since - ATTRACT_AFTER_MS) as f32 / 1000.0); } }
            Phase::Playing => {
                let show = s.show.as_ref().unwrap();
                let t = now.saturating_sub(show.t0) + show.lead;
                // money: the credit starts at what was left after the bet and grows as each win is counted
                let (mut credit, mut win_meter) = (show.credit_start, 0i64);
                let base_shown: i64 = show.steps.iter().take_while(|x| !x.free_scene).map(|x| x.pays).sum();
                for i in 0..4 { if t < show.jackpot_end { sc.meters[i] = show.meters_before[i]; } }
                for st in &show.steps {
                    if t < st.at { break; }
                    let u = frac(t, st.at, st.dur);
                    let active = t < st.at + st.dur;
                    sc.free = st.free_scene;
                    match &st.kind {
                        StepKind::Wheel{from,travel,wedge}=>{
                            if active{
                                let v=((t-st.at) as f32/(st.dur-520) as f32).min(1.);
                                let angle=*from+*travel*(1.-(1.-v).powi(3));
                                let label=if v<1.{"SPINNING".to_owned()}else{self.game.wedges[*wedge].clone()};
                                sc.wheel=Some((angle,self.game.wedges.len(),label));
                            }
                        }
                        StepKind::Hold{coins,left}=>{
                            if active{sc.held.clone_from(coins);sc.respins=Some(*left);}
                        }
                        StepKind::Reels { grid, stops, from, stop_ms, suspense_from, free } => {
                            if custom {
                                let mut face=*grid;
                                if active&&t-st.at<350{
                                    let start=self.game.display_grid(from);
                                    for k in 0..self.game.reels {if t-st.at<=70*k as u64{face[k]=start[k]}}
                                }
                                sc.settled=Some(face)
                            }
                            for i in 0..self.game.reels { sc.reels[i] = self.reel_view(t - st.at, i, stops[i], from[i], stop_ms[i]); }
                            if active && *suspense_from < self.game.reels { let lt = t - st.at; if lt > stop_ms[suspense_from.saturating_sub(1)] && lt < stop_ms[self.game.reels - 1] { sc.suspense = Some(*suspense_from); } }
                            if let Some((n, left)) = free { sc.free_count = Some((*n, *left)); }
                            if !st.free_scene { win_meter = 0; } else if win_meter == 0 { win_meter = base_shown; }
                        }
                        StepKind::Win { wins, scatter, grid, from, to, tier } => {
                            let count_u = ease(((t - st.at) as f32 / (st.dur.saturating_sub(420)).max(1) as f32).clamp(0.0, 1.0));
                            let shown = *from + (((*to - *from) as f64) * count_u as f64).round() as i64;
                            credit += shown - *from; win_meter = shown;
                            if active {
                                sc.highlight = screen::winning_cells(&self.game, grid, wins, *scatter, (t - st.at) as f32 / 1000.0);
                                sc.win_tier = *tier;
                                if *tier >= 2 { sc.banner = Some(((["b_bigwin", "b_megawin", "b_legendary"][(*tier as usize - 2).min(2)]), (u * 6.0).min(1.0), ((1.0 - u) * 8.0).min(1.0))); sc.big_amount = Some(shown - *from); }
                            }
                        }
                        StepKind::Banner { art, line } => { if active { sc.banner = Some((art, (u * 5.0).min(1.0), ((1.0 - u) * 6.0).min(1.0))); sc.banner_line = Some(line.clone()); if u > 0.5 { sc.free = true; } } else { sc.free = true; } }
                        StepKind::More { added } => { if active { sc.message = Some(format!("+{} FREE SPINS", added)); } }
                        StepKind::Total { cents, meter, .. } => { if active { sc.banner = Some(("b_total", (u * 5.0).min(1.0), ((1.0 - u) * 6.0).min(1.0))); sc.big_amount = Some(((*cents as f64) * ease((u / 0.6).min(1.0)) as f64).round() as i64); } win_meter = *meter; if !active { sc.free = false; } }
                        StepKind::Jackpot { name, cents, .. } => {
                            let cu = ease((u / 0.7).min(1.0));
                            let shown = ((*cents as f64) * cu as f64).round() as i64;
                            credit += shown; win_meter += shown;
                            if active { sc.banner = Some(("b_jackpot", (u * 5.0).min(1.0), ((1.0 - u) * 6.0).min(1.0))); sc.banner_line = Some(name.clone()); sc.big_amount = Some(shown); sc.win_tier = 4; }
                        }
                    }
                }
                sc.credit = credit; sc.win = win_meter;
            }
        }
        if let Some((m, _)) = &s.msg { sc.message = Some(m.clone()); }
        sc.ticket = self.book.unused().first().map(|t| t.amount);
        sc.act = match &s.phase { Phase::Ready if self.book.credit<bet => screen::Act::Cash, Phase::Ready => screen::Act::Spin, Phase::Playing => screen::Act::Skip, _ => screen::Act::Nothing };
        sc.legend = match &s.phase {
            Phase::Ready if self.book.credit==0 => "A Cash or ticket    B Leave",
            Phase::Ready if self.book.credit<bet => "Left Add funds    B Cash out",
            Phase::Ready => "A Spin   Left Fund   B Cash out",
            Phase::Playing => "A Skip",
            Phase::BillMenu { .. } | Phase::TicketMenu { .. } => "A Insert   \u{b7}   B Back",
            Phase::TicketOut => "A Take your ticket",
            Phase::Info { .. } => "Left/Right Page    B Back",
            _ => "",
        };
        let (view, changed) = (s.view, s.dirty || s.last_draw == 0);
        let shown = (sc.credit, sc.win);
        let attracting = sc.attract.is_some();
        // A host with a painter of its own (the game: painting there would cost the game's frame) is handed the scene.
        if changed { if h.paints() { h.paint(sc); } else { screen::draw(&mut self.canvas, &self.pack, &sc); } }
        h.show(&self.canvas, view, opacity);
        let s = self.session.as_mut().unwrap();
        s.dirty = false; s.last_draw = now; s.shown = shown;
        // an idle screen still moves a little: the meters and the invitation
        if matches!(s.phase, Phase::Ready) && attracting { s.dirty = true; }
    }

    // ------------------------------------------------------------------ the rest of the floor

    /// Other machines near the player call out now and then; never many at once (see the mixer).  Until 31 December 2026 one long loop of chimes lay under the whole floor (shared/floor_bed); it reached
    /// the lobby and the front lot and was heard as what it was, a loop.  What sounds now comes out of a machine and ends within its row.
    fn ambience(&mut self, h: &mut dyn Host, now: u64, player: Option<[f32; 3]>) {
        if now < self.last_floor_tick + 250 { return; }
        self.last_floor_tick = now;
        let Some(p) = player else { return };
        let seated = self.session.as_ref().map(|s| s.st);
        for i in 0..self.stations.len() {
            let d2 = plan_d2(p, self.stations[i].origin);
            if Some(i) == seated || now < self.next_attract[i] { continue; }
            // due: whether or not it is heard, its next call is set, so machines far away do not all fire on approach
            self.next_attract[i] = now + 22_000 + self.station_hash(i, now / 1000) % 38_000;
            if d2 > 14.0 * 14.0 || (p[2]-self.stations[i].origin[2]).abs()>2.75 { continue; }
            let cue = if self.occupied[i] { ["win_small", "reel_stop_3", "win_medium"][(self.station_hash(i, now) % 3) as usize] } else { "attract" };
            let pr = if self.occupied[i] { pri::NEAR_PLAY } else { pri::ATTRACT };
            let at = self.stations[i].screen;
            self.mixer.play(h, now, &crate::catalog::cue(&self.stations[i].game,cue), Bus::Near, pr, Some(at), 11.0, if self.occupied[i] { 0.45 } else { 0.30 }, 100 + i as u32);
        }
    }
}

#[cfg(test)]impl Floor{pub(crate) fn seed_replay(&mut self,k:u32){self.rng=Rng::new(k)}}

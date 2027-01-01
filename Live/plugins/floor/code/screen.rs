//! Standing Ovation's screen, drawn by the plugin itself. `Scene` says what is true this instant; `draw` paints it.
//! The painter never decides anything: it cannot change a result, a balance or a timer.
//!
//! The layout follows the approved screen art (900 x 1600) at 0.8: 720 x 1280.

use crate::engine::{Game, Grid, Win, MAX_REELS};
use crate::ledger::dollars;
use crate::pack::{Align, Canvas, Pack, Rect};

const K: f32 = 0.8;
const GRID_X: f32 = 50.0 * K;
const GRID_Y: f32 = 1016.0 * K;
const CELL_W: f32 = 160.0 * K;
const CELL_H: f32 = 146.0 * K;
const GOLD: u32 = 0xFFD56A;
const CREAM: u32 = 0xF7E3B0;
const WHITE: u32 = 0xFFFFFF;

#[derive(Clone, Copy, Debug, Default)]
pub struct ReelView { pub pos: f32, pub blur: bool }

pub enum Overlay {
    None,
    Bills { sel: usize, wallet: i64, /** what his tickets are worth, the newest first */ tickets: Vec<i64> },
    Tickets { list: Vec<(u32, i64, String)>, sel: usize },
    CashIn { cents: i64, ticket: bool, u: f32 },
    Printing { cents: i64, id: u32, u: f32 },
    TicketOut { cents: i64, id: u32 },
    Info { page: usize },
}

pub struct Scene {
    pub settled:Option<Grid>,
    pub held:Vec<(usize,usize,u64)>,
    pub wheel:Option<(f32,usize,String)>,
    pub respins:Option<u32>,
    pub game: std::sync::Arc<Game>,
    pub free: bool,
    pub reels: [ReelView; MAX_REELS],
    /// Cells lit as winners now: (reel, row).
    pub highlight: Vec<(usize, usize)>,
    pub win_tier: u8,
    pub suspense: Option<usize>,
    pub credit: i64,
    pub bet: i64,
    pub win: i64,
    pub level: u32,
    pub meters: [f64; 4],
    /// (picture, how far in 0..1, how far from out 0..1)
    pub banner: Option<(&'static str, f32, f32)>,
    pub banner_line: Option<String>,
    pub big_amount: Option<i64>,
    pub message: Option<String>,
    pub free_count: Option<(u32, u32)>,
    pub overlay: Overlay,
    pub attract: Option<f32>,
    pub legend: &'static str,
    pub time: f32,
    /// What the first button does now, for the lines in the corner (slot_corner.rs).
    pub act: Act,
    /// What the ticket in his pocket is worth that goes in first.
    pub ticket: Option<i64>,
}
include!("slot_corner.rs");
include!("till_corner.rs");

impl Scene {
    pub fn new(game: std::sync::Arc<Game>) -> Scene {
        Scene { game, ticket:None, settled:None, held:Vec::new(), wheel:None, respins:None, free: false, reels: [ReelView::default(); MAX_REELS], highlight: Vec::new(), win_tier: 0, suspense: None, credit: 0, bet: 0, win: 0, level: 1, meters: [0.0; 4], banner: None, banner_line: None, big_amount: None, message: None, free_count: None, overlay: Overlay::None, attract: None, legend: "", time: 0.0, act: Act::Nothing }
    }
}

/// The cells to light for a set of wins at time t (seconds into the win): all of them first, then each win in turn.
pub fn winning_cells(game: &Game, grid: &Grid, wins: &[Win], scatter: bool, t: f32) -> Vec<(usize, usize)> {
    let mut groups: Vec<Vec<(usize, usize)>> = Vec::new();
    for w in wins {
        let mut g = Vec::new();
        if let Some(payline)=w.line.and_then(|index|game.lines.get(index)){
            for (reel,&row) in payline.iter().take(w.count as usize).enumerate(){
                if row<game.rows {g.push((reel,row))}
            }
            if !g.is_empty(){groups.push(g)}
            continue
        }
        for i in 0..(w.count as usize).min(game.reels) { for r in 0..game.rows { if grid[i][r] == w.symbol || Some(grid[i][r]) == game.wild { g.push((i, r)); } } }
        groups.push(g);
    }
    if scatter { let mut g = Vec::new(); for i in 0..game.reels { for r in 0..game.rows { if Some(grid[i][r]) == game.scatter { g.push((i, r)); } } } groups.push(g); }
    if groups.is_empty() { return Vec::new(); }
    if t < 1.0 || groups.len() == 1 { let mut all: Vec<(usize, usize)> = groups.concat(); all.sort(); all.dedup(); return all; }
    groups[(((t - 1.0) / 0.9) as usize) % groups.len()].clone()
}

fn hash(n: u32) -> f32 { let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B; x ^= x >> 15; x = x.wrapping_mul(0x2C1B_3C6D); x ^= x >> 12; (x & 0xFFFF) as f32 / 65535.0 }
fn pop(u: f32) -> f32 { let u = u.clamp(0.0, 1.0); let c = 1.9f32; 1.0 + (c + 1.0) * (u - 1.0).powi(3) + c * (u - 1.0).powi(2) }

fn meters(c: &mut Canvas, p: &Pack, s: &Scene) {
    let money = |v: f64| dollars((v * 100.0).round() as i64);
    let pulse = if s.win_tier >= 4 { 0.75 + 0.25 * (s.time * 9.0).sin() } else { 1.0 };
    c.text(p.font("num_l"), &money(s.meters[3]), 360, 122, GOLD, (255.0 * pulse) as u32, Align::Centre);
    for (i, (x, col)) in [(148, 0xFF5A4Au32), (360, 0x55E38A), (572, 0x5AB6FF)].iter().enumerate() { c.text(p.font("num_m"), &money(s.meters[2 - i]), *x, 216, *col, 255, Align::Centre); }
}

fn hud(c: &mut Canvas, p: &Pack, s: &Scene) {
    let f = p.font("num_s");
    c.text(f, &dollars(s.credit), 245, 1237, WHITE, 255, Align::Right);
    c.text(f, &dollars(s.bet), 413, 1237, WHITE, 255, Align::Right);
    c.text(f, &dollars(s.win), 581, 1237, if s.win > 0 { GOLD } else { WHITE }, 255, Align::Right);
    if !s.legend.is_empty() { legend(c, p, s.legend, 1273); }
}

fn reels(c: &mut Canvas, p: &Pack, s: &Scene) {
    let g: &Game = &s.game;
    let window = Rect { x0: GRID_X as i32, y0: GRID_Y as i32, x1: (GRID_X + CELL_W * g.reels as f32) as i32, y1: (GRID_Y + CELL_H * g.rows as f32) as i32 };
    let lit = !s.highlight.is_empty();
    for i in 0..g.reels {
        let rv = s.reels[i];
        let strip = &g.strips[i];
        let n = strip.len() as i32;
        let x = (GRID_X + CELL_W * i as f32) as i32;
        c.set_clip(Some(Rect { x0: x, y0: window.y0, x1: x + CELL_W as i32, y1: window.y1 }));
        let base = rv.pos.floor() as i32;
        for j in (base - 1)..=(base + g.rows as i32 + 1) {
            let y = GRID_Y + (j as f32 - rv.pos) * CELL_H;
            if y <= GRID_Y - CELL_H || y >= window.y1 as f32 { continue; }
            let sym = strip[j.rem_euclid(n) as usize] as usize;
            let name = &g.symbols[sym];
            let row = j - base;
            let is_lit = lit && !rv.blur && (rv.pos - rv.pos.round()).abs() < 0.001 && s.highlight.contains(&(i, (j - rv.pos.round() as i32) as usize));
            let _ = row;
            let img = p.img(&format!("{}{}", if rv.blur { "blur_" } else { "sym_" }, name));
            let (cx, cy) = (x as f32 + CELL_W / 2.0, y + CELL_H / 2.0);
            if is_lit {
                let ph = (s.time * 6.5 + i as f32 * 0.7).sin();
                c.blit_scaled(p.img("glow"), cx, cy, 0.62 + 0.06 * ph, 170, true);
                c.blit_scaled(img, cx, cy, 1.06 + 0.05 * ph, 255, false);
                c.blit(p.img("frame"), x, y.round() as i32, 235);
            } else {
                c.blit(img, x, (cy - img.h as f32 / 2.0).round() as i32, if lit && !rv.blur { 105 } else { 255 });
            }
        }
        if s.suspense.map_or(false, |k| i >= k) && rv.blur {
            let a = (110.0 + 90.0 * (s.time * 10.0).sin()) as u32;
            c.frame(x + 2, window.y0 + 2, CELL_W as i32 - 4, window.y1 - window.y0 - 4, 5, (a << 24) | GOLD);
            c.blit_scaled(p.img("glow"), x as f32 + CELL_W / 2.0, (window.y0 + window.y1) as f32 / 2.0, 1.5, a / 2, true);
        }
    }
    c.set_clip(None);
}

fn celebration(c: &mut Canvas, p: &Pack, s: &Scene) {
    if s.highlight.is_empty() && s.banner.is_none() { return; }
    // sparks over the reels for any win worth counting; gold records thrown up for the big ones
    let n = match s.win_tier { 0 => 0, 1 => 10, 2 => 18, 3 => 26, _ => 36 };
    for k in 0..n {
        let (hx, hy, hp) = (hash(k * 3 + 1), hash(k * 3 + 2), hash(k * 3 + 3));
        let tw = ((s.time * (2.0 + hp * 3.0) + hp * 6.28).sin() * 0.5 + 0.5).powi(3);
        if tw < 0.05 { continue; }
        c.blit_scaled(p.img("spark"), 30.0 + hx * 660.0, 300.0 + hy * 860.0, 0.35 + 0.9 * tw, (255.0 * tw) as u32, true);
    }
    if s.win_tier >= 2 {
        let rec = p.img("sym_REC");
        let count = if s.win_tier >= 4 { 30 } else { 18 };
        for k in 0..count {
            let period = 1.6 + hash(k + 500) * 0.9;
            let t = (s.time + hash(k + 900) * period) % period;
            let (vx, vy) = ((hash(k + 100) - 0.5) * 520.0, -(820.0 + hash(k + 200) * 520.0));
            let (x, y) = (360.0 + vx * t, 1250.0 + vy * t + 620.0 * t * t * 1.9);
            if y > 1290.0 { continue; }
            c.blit_scaled(rec, x, y, 0.42 + hash(k + 300) * 0.3, 235, false);
        }
    }
}

fn banner(c: &mut Canvas, p: &Pack, s: &Scene) {
    let Some((art, uin, uout)) = s.banner else { return };
    let alpha = (255.0 * uin.min(uout).clamp(0.0, 1.0)) as u32;
    c.fill(0, 236, 720, 572, (((alpha * 226) / 255) << 24) | 0x05_0103);     // the stage goes dark behind a banner, so its words stand alone
    c.blit_scaled(p.img("glow"), 360.0, 470.0, 3.4, alpha / 2, true);
    c.blit_scaled(p.img(art), 360.0, 470.0, 0.55 + 0.45 * pop(uin), alpha, false);
    if let Some(line) = &s.banner_line { c.text_edged(p.font("adv_l"), line, 360, 640, GOLD, alpha, Align::Centre); }
    if let Some(a) = s.big_amount { let y = if s.banner_line.is_some() { 770 } else { 720 }; c.text_edged(p.font("num_xl"), &dollars(a), 360, y, WHITE, alpha, Align::Centre); }
}

fn strip_message(c: &mut Canvas, p: &Pack, text: &str, y: i32, alpha: u32) {
    let f = p.font("ui_l");
    let w = f.width(text) + 70;
    c.fill(360 - w / 2, y - 46, w, 66, ((alpha * 215 / 255) << 24) | 0x0A0205);
    c.frame(360 - w / 2, y - 46, w, 66, 3, (alpha << 24) | GOLD);
    c.text(f, text, 360, y, GOLD, alpha, Align::Centre);
}

fn panel(c: &mut Canvas, p: &Pack, title: &str, y: i32, h: i32) {
    c.fill(0, 0, 720, 1280, 0x9A00_0000);
    c.fill(60, y, 600, h, 0xF21A_060A);
    c.frame(60, y, 600, h, 4, 0xFF00_0000 | GOLD);
    c.frame(70, y + 10, 580, h - 20, 1, 0x80F0_D592);
    c.text(p.font("adv_l"), title, 360, y + 78, GOLD, 255, Align::Centre);
}

fn overlay(c: &mut Canvas, p: &Pack, s: &Scene) {
    match &s.overlay {
        Overlay::None => {}
        Overlay::Info { page } => c.paste(p.img(if *page == 0 { "info_1" } else { "info_2" })),
        Overlay::Bills { sel, wallet, tickets } => {
            let mine = tickets.len(); let tickets = &mine; let sel = &(if *sel < mine { crate::ledger::BILLS_CENTS.len() } else { *sel - mine });
            panel(c, p, if *tickets > 0 { "CASH OR TICKET" } else { "INSERT CASH" }, 420, 380);
            let n = crate::ledger::BILLS_CENTS.len() + (*tickets > 0) as usize;
            let (tw, gap) = if n == 4 { (126, 10) } else { (168, 12) };
            let x0 = 360 - (n as i32 * tw + (n as i32 - 1) * gap) / 2;
            for k in 0..n {
                let x = x0 + k as i32 * (tw + gap);
                let on = k == *sel;
                c.fill(x, 540, tw, 120, if on { 0xFF3E_0B16 } else { 0xFF12_0408 });
                c.frame(x, 540, tw, 120, if on { 5 } else { 2 }, if on { 0xFF00_0000 | GOLD } else { 0x90F0_D592 });
                if on { c.blit_scaled(p.img("glow"), x as f32 + tw as f32 / 2.0, 600.0, 0.9, 90, true); }
                if k < crate::ledger::BILLS_CENTS.len() {
                    c.text(p.font("num_m"), &format!("${}", dollars(crate::ledger::BILLS_CENTS[k]).trim_start_matches('$').trim_end_matches(".00")), x + tw / 2, 616, if on { WHITE } else { CREAM }, 255, Align::Centre);
                } else {
                    c.text(p.font("ui_m"), "TICKET", x + tw / 2, 598, if on { WHITE } else { CREAM }, 255, Align::Centre);
                    c.text(p.font("ui_s"), &format!("{} held", tickets), x + tw / 2, 630, CREAM, 220, Align::Centre);
                }
            }
            c.text(p.font("ui_m"), &format!("Your cash  ${}", dollars(wallet * 100).trim_start_matches('$').trim_end_matches(".00")), 360, 730, CREAM, 255, Align::Centre);
            c.text(p.font("ui_s"), "Slots take cash and slot tickets. Table chips are not accepted.", 360, 770, CREAM, 190, Align::Centre);
        }
        Overlay::Tickets { list, sel } => {
            let rows = list.len().min(6);
            panel(c, p, "INSERT A TICKET", 380, 170 + rows as i32 * 64);
            let first = sel.saturating_sub(5).min(list.len().saturating_sub(6));
            for (k, (id, cents, from)) in list.iter().enumerate().skip(first).take(6) {
                let y = 500 + (k - first) as i32 * 64;
                let on = k == *sel;
                c.fill(96, y, 528, 54, if on { 0xFF3E_0B16 } else { 0xFF12_0408 });
                c.frame(96, y, 528, 54, if on { 4 } else { 1 }, if on { 0xFF00_0000 | GOLD } else { 0x70F0_D592 });
                c.text(p.font("ui_m"), &format!("Ticket {}", id), 116, y + 36, if on { WHITE } else { CREAM }, 255, Align::Left);
                c.text(p.font("ui_s"), &format!("from {}", from), 300, y + 34, CREAM, 200, Align::Left);
                c.text(p.font("num_s"), &dollars(*cents), 606, y + 40, if on { GOLD } else { CREAM }, 255, Align::Right);
            }
        }
        Overlay::CashIn { cents, ticket, u } => {
            let a = ((u * 8.0).min((1.0 - u) * 5.0).clamp(0.0, 1.0) * 255.0) as u32;
            let glow = 0.6 + 0.4 * (u * 40.0).sin();
            c.blit_scaled(p.img("glow"), 360.0, 990.0, 2.6, (a as f32 * 0.5 * glow) as u32, true);
            strip_message(c, p, &format!("{} {}", if *ticket { "TICKET" } else { "CASH" }, dollars(*cents)), 1010, a);
        }
        Overlay::Printing { cents, id, u } => ticket(c, p, *cents, *id, *u),
        Overlay::TicketOut { cents, id } => ticket(c, p, *cents, *id, 1.0),
    }
}

/// The ticket coming out of its slot: `u` 0..1 through the print, 1 when it is waiting to be taken.
fn ticket(c: &mut Canvas, p: &Pack, cents: i64, id: u32, u: f32) {
    panel(c, p, if u < 1.0 { "PRINTING" } else { "TAKE YOUR TICKET" }, 420, 400);
    let t = p.img("ticket");
    let (x, y_lip) = (360 - t.w / 2, 540);
    c.fill(x - 14, y_lip - 12, t.w + 28, 12, 0xFF05_0102);
    c.frame(x - 14, y_lip - 12, t.w + 28, 12, 2, 0xFF00_0000 | GOLD);
    let out = (t.h as f32 * (u / 0.72).min(1.0)) as i32;
    c.set_clip(Some(Rect { x0: 0, y0: y_lip, x1: 720, y1: y_lip + out }));
    let ty = y_lip + out - t.h;
    c.blit(t, x, ty, 255);
    c.text(p.font("num_m"), &dollars(cents), 360, ty + t.h / 2 + 22, 0x1A1208, 255, Align::Centre);
    c.set_clip(None);
    c.text(p.font("ui_m"), &format!("Ticket {}   \u{b7}   {}", id, dollars(cents)), 360, 790, CREAM, 255, Align::Centre);
    if u < 1.0 { let a = (140.0 + 100.0 * (u * 50.0).sin()) as u32; c.frame(x - 20, y_lip - 18, t.w + 40, 24, 3, (a << 24) | 0xFF9A1A); }
}

fn attract(c: &mut Canvas, p: &Pack, s: &Scene, t: f32) {
    let phase = t % 12.0;
    // a follow spot crossing the stage, and stars answering it
    let sx = 360.0 + 300.0 * (t * 0.7).sin();
    c.blit_scaled(p.img("glow"), sx, 430.0 + 40.0 * (t * 1.3).cos(), 2.2, 70, true);
    for k in 0..12u32 { let tw = ((t * (1.5 + hash(k) * 2.5) + hash(k + 40) * 6.28).sin() * 0.5 + 0.5).powi(4); if tw > 0.05 { c.blit_scaled(p.img("spark"), 60.0 + hash(k + 80) * 600.0, 280.0 + hash(k + 120) * 480.0, 0.3 + 0.8 * tw, (230.0 * tw) as u32, true); } }
    if phase < 4.0 {
        let a = (175.0 + 80.0 * (t * 4.0).sin()) as u32;
        strip_message(c, p, "INSERT CASH OR A TICKET", 1010, a);
    } else if phase < 8.0 {
        // the three best symbols and what five of them pay
        let u = phase - 4.0;
        c.fill(GRID_X as i32, GRID_Y as i32, (CELL_W * 5.0) as i32, (CELL_H * 3.0) as i32, 0xF60A_0205);
        for (k, name) in ["MIC", "REC", "PICK"].iter().enumerate() {
            let (cx, a) = (160.0 + k as f32 * 200.0, ((u - k as f32 * 0.35) * 3.0).clamp(0.0, 1.0));
            if a <= 0.0 { continue; }
            let sym = s.game.symbol(name).unwrap() as usize;
            c.blit_scaled(p.img("glow"), cx, 940.0, 0.9, (120.0 * a) as u32, true);
            c.blit_scaled(p.img(&format!("sym_{}", name)), cx, 940.0, 0.9 + 0.5 * pop(a), (255.0 * a) as u32, false);
            c.text(p.font("num_m"), &format!("{}", s.game.pays[sym][2]), cx as i32, 1090, GOLD, (255.0 * a) as u32, Align::Centre);
            c.text(p.font("ui_s"), "FIVE PAY", cx as i32, 1046, CREAM, (255.0 * a) as u32, Align::Centre);
        }
        c.text(p.font("ui_m"), "243 WAYS TO WIN  \u{b7}  WINS DOUBLE IN THE ENCORE", 360, 1150, CREAM, 230, Align::Centre);
    } else {
        let a = (150.0 + 100.0 * (t * 5.0).sin()) as u32;
        c.blit_scaled(p.img("glow"), 360.0, 100.0, 3.0, a / 2, true);
        strip_message(c, p, "FOUR JACKPOTS  \u{b7}  ANY SPIN", 1010, 235);
    }
}

/// The line that says what each button does, in the largest face that fits the screen's width: it is the one thing
/// a new player has to be able to read from the sofa.
fn legend(c: &mut Canvas, p: &Pack, text: &str, y: i32) {
    // ui_h came with a later art pack; an older pack still plays, with the smaller face
    let f = ["ui_m", "ui_h", "ui_s"].iter().filter_map(|n| p.fonts.get(*n)).find(|f| f.width(text) <= 690).unwrap_or_else(|| p.font("ui_s"));
    c.text_edged(f, text, 360, y, CREAM, 235, Align::Centre);
}

pub fn draw(c: &mut Canvas, p: &Pack, s: &Scene) {
    c.serial += 1;
    if s.game.id!="standing-ovation" { cabinet(c,p,s);return }
    if let Overlay::Info { .. } = s.overlay { overlay(c, p, s); if !s.legend.is_empty() { legend(c, p, s.legend, 1262); } return; }
    c.paste(p.img(if s.free { "bg_free" } else { "bg" }));
    meters(c, p, s);
    reels(c, p, s);
    if let Some((n, left)) = s.free_count {
        c.fill(150, 778, 420, 32, 0xF007_020F);
        c.text(p.font("ui_m"), &format!("FREE SPIN {}   \u{b7}   {} LEFT", n, left), 360, 802, GOLD, 255, Align::Centre);
    }
    celebration(c, p, s);
    if let Some(t) = s.attract { attract(c, p, s, t); }
    banner(c, p, s);
    c.fill(0,1177,720,103,0xff0c0309);
    cabinet_hud(c,p,s,0x6c1736,true);
    if ready_hints(s){
        pays_hint(c,p,799);
    }
    if let Some(m) = &s.message { strip_message(c, p, m, 1010, 245); }
    overlay(c, p, s);
    cabinet_legend(c,p,s.legend);
}


// Independent title skins, using the machine's authoritative result at rest.
struct Edition {
    color:u32,
    per_line:bool,
    mode:&'static str,
    tips:[&'static str;4],
    columns:&'static str,
    pays:&'static [(&'static str,&'static str)],
}
fn edition(id:&str)->Option<Edition>{
    Some(match id {
          "amethyst-crown"=>Edition{color:0x623596,per_line:false,mode:"25 LINES",tips:["6 STONES WIN RESPINS", "Stones hold while the open spots respin.", "A new stone restores all three respins.", "Fill 15 spots for an extra 500x bet."],columns:"3   /   4   /   5 MATCHES",pays:&[("CROWN","770   /   3100   /   11550"), ("AMETHYST","390   /   1150   /   3850"), ("SAPPHIRE","310   /   770   /   2300"), ("EMERALD","230   /   620   /   1950"), ("ACE","75   /   310   /   920"), ("KING","75   /   310   /   920"), ("QUEEN","60   /   190   /   770"), ("JACK","60   /   190   /   770"), ("TEN","40   /   150   /   620")]},
  "black-pearl"=>Edition{color:0x174566,per_line:false,mode:"25 LINES",tips:["6 PEARLS WIN RESPINS", "One black pearl doubles all white pearls.", "Two black pearls triple them.", "A full grid adds 500x your bet."],columns:"3   /   4   /   5 MATCHES",pays:&[("PEARL NECKLACE","750   /   3000   /   11250"), ("COMPASS","380   /   1150   /   3750"), ("ANCHOR","300   /   750   /   2250"), ("SHELL","230   /   600   /   1900"), ("ACE","75   /   300   /   900"), ("KING","75   /   300   /   900"), ("QUEEN","60   /   190   /   750"), ("JACK","60   /   190   /   750"), ("TEN","40   /   150   /   600")]},
  "champagne-tower"=>Edition{color:0x985119,per_line:false,mode:"243 WAYS",tips:["7 COUPES WIN RESPINS", "Fill rows for 25x, 10x or 5x.", "The top row pays the most.", "Fill the tower for an extra 1,000x bet."],columns:"3   /   4   /   5 MATCHES",pays:&[("CHAMPAGNE","45   /   115   /   344"), ("COUPE","32   /   89   /   280"), ("GRAPES","25   /   70   /   229"), ("ICE BUCKET","23   /   57   /   178"), ("ACE","12   /   32   /   115"), ("KING","12   /   32   /   115"), ("QUEEN","9   /   26   /   89"), ("JACK","9   /   26   /   89"), ("TEN","7   /   22   /   70")]},
  "cherry-strike"=>Edition{color:0x992448,per_line:true,mode:"5 LINES",tips:["ONE CHERRY PAYS", "The wild symbol substitutes.", "Check all five paylines.", "Wins are shown per credit on a line."],columns:"CREDITS",pays:&[("3 x 7","150"), ("3 x BELL","40"), ("3 x BAR","20"), ("3 CHERRIES","30"), ("2 CHERRIES","6"), ("1 CHERRY","2")]},
  "dealers-choice"=>Edition{color:0x11694d,per_line:false,mode:"20 LINES",tips:["WHEELS ON REELS 1, 3 AND 5", "Land a wheel on reels 1, 3 and 5.", "Chain wheel multipliers before a win.", "Jackpots are drawn separately."],columns:"3   /   4   /   5 MATCHES",pays:&[("DOLLY","550   /   1650   /   5500"), ("DICE","330   /   1100   /   3300"), ("GREEN 100 CHIP","220   /   660   /   2200"), ("BLUE 50 CHIP","170   /   500   /   1650"), ("RED 25 CHIP","140   /   390   /   1100"), ("ACE OF SPADES","65   /   220   /   660"), ("KING OF HEARTS","65   /   220   /   660"), ("QUEEN OF DIAMONDS","45   /   140   /   550"), ("JACK OF CLUBS","45   /   140   /   550"), ("TEN OF HEARTS","30   /   110   /   440")]},
  "diamond-district"=>Edition{color:0x325b9b,per_line:false,mode:"243 WAYS",tips:["3 LOUPES SPIN THE WHEEL", "Keep each diamond wedge and spin again.", "Numbers pay credits per bet level.", "Three diamonds pay 500x your bet."],columns:"3   /   4   /   5 MATCHES",pays:&[("DIAMOND","110   /   340   /   1100"), ("RUBY","85   /   250   /   840"), ("SAPPHIRE","70   /   200   /   560"), ("EMERALD","55   /   170   /   450"), ("AMETHYST","40   /   140   /   390"), ("ACE","35   /   110   /   340"), ("KING","35   /   110   /   340"), ("QUEEN","20   /   70   /   280"), ("JACK","20   /   70   /   280"), ("TEN","14   /   55   /   220")]},
  "diamond-wild"=>Edition{color:0x154da9,per_line:true,mode:"5 LINES",tips:["DIAMOND WILD", "The diamond symbol substitutes.", "Each wild multiplies a match by 2.", "Wins are shown per credit on a line."],columns:"CREDITS",pays:&[("3 x DIAMOND","1000"), ("3 x 7","100"), ("3 x 3BAR","40"), ("3 x 2BAR","25"), ("3 x BAR","10"), ("ANY THREE BARS","5"), ("3 CHERRIES","10"), ("2 CHERRIES","5"), ("1 CHERRY","2")]},
  "gold-multiplier"=>Edition{color:0x966221,per_line:true,mode:"5 LINES",tips:["GOLD WILD", "The gold symbol substitutes.", "Each wild multiplies a match by 5.", "Wins are shown per credit on a line."],columns:"CREDITS",pays:&[("3 x GOLD","2500"), ("3 x 7","80"), ("3 x 3BAR","40"), ("3 x 2BAR","20"), ("3 x BAR","10"), ("ANY THREE BARS","4")]},
  "house-money"=>Edition{color:0x125945,per_line:false,mode:"25 LINES",tips:["THREE PRIZE SPINS", "Land a wheel on reels 1, 3 and 5.", "The feature pays all three spins.", "Prizes are in credits per bet level."],columns:"3   /   4   /   5 MATCHES",pays:&[("CASH","950   /   2850   /   9500"), ("DICE","570   /   1900   /   5700"), ("GREEN 100 CHIP","380   /   1150   /   3800"), ("BLUE 50 CHIP","290   /   860   /   2850"), ("RED 25 CHIP","240   /   670   /   1900"), ("ACE OF SPADES","95   /   380   /   1150"), ("KING OF HEARTS","95   /   380   /   1150"), ("QUEEN OF DIAMONDS","75   /   240   /   950"), ("JACK OF CLUBS","75   /   240   /   950"), ("TEN OF HEARTS","50   /   190   /   760")]},
  "lagoon-lights"=>Edition{color:0x12648c,per_line:false,mode:"243 WAYS",tips:["MOONS LIGHT THE LAGOON", "3, 4 or 5 moons award 8, 10 or 15 spins.", "Lanterns stay wild throughout free spins.", "Retriggers add 3, 5 or 8 spins."],columns:"3   /   4   /   5 MATCHES",pays:&[("HIBISCUS","34   /   89   /   274"), ("SHELL","27   /   75   /   219"), ("PALM","22   /   55   /   178"), ("LANTERN","18   /   48   /   151"), ("ACE","10   /   27   /   89"), ("KING","10   /   27   /   89"), ("QUEEN","7   /   22   /   75"), ("JACK","7   /   22   /   75"), ("TEN","5   /   18   /   55"), ("MOON (BET)","2x   /   10x   /   50x")]},
  "legend-reserve"=>Edition{color:0x81522a,per_line:false,mode:"3 LINES",tips:["LEGEND CREST DOUBLES", "The crest substitutes and doubles wins.", "Each coin activates another payline.", "The centre line plays first."],columns:"3 OF A KIND",pays:&[("BLACK SEVEN","100"), ("LEGEND CREST","2000"), ("DIAMOND","40"), ("RUBY","12"), ("EMERALD","6"), ("GOLD BAR","2")]},
  "lucky-lagoon"=>Edition{color:0x087574,per_line:true,mode:"20 LINES",tips:["FREE SPINS PAY DOUBLE", "Three or more scatters trigger 10 spins.", "Every free spin win pays double.", "Look for the lotus scatter."],columns:"3   /   4   /   5 MATCHES",pays:&[("FROG","60   /   250   /   1000"), ("KOI","30   /   120   /   400"), ("TURTLE","20   /   80   /   250"), ("LILY","15   /   50   /   150"), ("A","10   /   30   /   100"), ("K","10   /   25   /   90"), ("Q","5   /   20   /   75"), ("J","5   /   15   /   60"), ("T","5   /   10   /   50"), ("LOTUS (BET)","2x   /   10x   /   50x")]},
  "lucky-sevens"=>Edition{color:0xa32232,per_line:true,mode:"5 LINES",tips:["TWO OR THREE CHERRIES PAY", "The wild symbol substitutes.", "Check all five paylines.", "Wins are shown per credit on a line."],columns:"CREDITS",pays:&[("3 x 7","200"), ("3 x 3BAR","60"), ("3 x 2BAR","30"), ("3 x BAR","15"), ("ANY THREE BARS","5"), ("3 CHERRIES","20"), ("2 CHERRIES","5")]},
  "neon-tides"=>Edition{color:0x861d88,per_line:true,mode:"20 LINES",tips:["FREE SPINS PAY DOUBLE", "Three or more scatters trigger 10 spins.", "Every free spin win pays double.", "Look for the pearl scatter."],columns:"3   /   4   /   5 MATCHES",pays:&[("WAVE","100   /   400   /   2000"), ("DOLPHIN","40   /   150   /   500"), ("SURFBOARD","25   /   80   /   250"), ("SHELL","15   /   50   /   150"), ("A","10   /   25   /   100"), ("K","8   /   20   /   80"), ("Q","5   /   15   /   60"), ("J","5   /   10   /   50"), ("T","4   /   10   /   40"), ("PEARL (BET)","3x   /   15x   /   100x")]},
  "palm-royale"=>Edition{color:0x12613d,per_line:true,mode:"20 LINES",tips:["FREE SPINS PAY DOUBLE", "Three or more scatters trigger 10 spins.", "Every free spin win pays double.", "Look for the sun scatter."],columns:"3   /   4   /   5 MATCHES",pays:&[("PALM","50   /   200   /   750"), ("YACHT","30   /   100   /   400"), ("COCKTAIL","25   /   75   /   250"), ("SHADES","20   /   50   /   150"), ("A","10   /   30   /   100"), ("K","10   /   25   /   100"), ("Q","5   /   20   /   75"), ("J","5   /   15   /   60"), ("T","5   /   10   /   50"), ("SUN (BET)","2x   /   10x   /   50x")]},
  "penthouse-key"=>Edition{color:0x865027,per_line:false,mode:"5 LINES",tips:["THREE KEYS UNLOCK THE WHEEL", "A key on each reel starts the wheel.", "One spin awards 40 to 1,000 credits", "per bet level."],columns:"3 OF A KIND",pays:&[("BLACK SEVEN","100"), ("SKYLINE","40"), ("CHAMPAGNE","20"), ("MARTINI","10"), ("GOLD BAR","5")]},
  "sapphire-nights"=>Edition{color:0x352689,per_line:true,mode:"20 LINES",tips:["FREE SPINS PAY DOUBLE", "Three or more scatters trigger 10 spins.", "Every free spin win pays double.", "Look for the moon scatter."],columns:"3   /   4   /   5 MATCHES",pays:&[("OWL","40   /   150   /   500"), ("LANTERN","25   /   80   /   300"), ("CROWN","20   /   60   /   200"), ("STAR","15   /   40   /   120"), ("A","10   /   25   /   80"), ("K","8   /   20   /   70"), ("Q","6   /   15   /   60"), ("J","5   /   12   /   50"), ("T","5   /   10   /   40"), ("MOON (BET)","2x   /   10x   /   50x")]},
  "the-vault"=>Edition{color:0x07455b,per_line:false,mode:"5 LINES",tips:["5 COINS OPEN THE VAULT", "A new coin restores all three respins.", "Each coin pays 1 to 50 times your bet.", "Fill all nine for an extra 250x bet."],columns:"3 OF A KIND",pays:&[("BLACK SEVEN","150"), ("DIAMOND","80"), ("GOLD BAR","40"), ("KEY","25"), ("SAFE DIAL","16"), ("CASH","9")]},
  "top-billing"=>Edition{color:0x8c152d,per_line:false,mode:"20 LINES",tips:["WIN A FREE SPIN MULTIPLIER", "Land a wheel on reels 1, 3 and 5.", "The wheel sets the free spin count", "and the multiplier for all free wins."],columns:"3   /   4   /   5 MATCHES",pays:&[("GUITAR","1100   /   3250   /   10900"), ("MICROPHONE","650   /   2200   /   6550"), ("TICKET","440   /   1300   /   4350"), ("SPOTLIGHT","330   /   980   /   3250"), ("GOLD RECORD","270   /   760   /   2200"), ("ACE","110   /   440   /   1300"), ("KING","110   /   440   /   1300"), ("QUEEN","85   /   270   /   1100"), ("JACK","85   /   270   /   1100"), ("TEN","55   /   220   /   870")]},
  "triple-legend"=>Edition{color:0x8c1731,per_line:false,mode:"1 LINE",tips:["PLAY THE CENTRE LINE", "Each wild crest triples a substitution win.", "Coin count sets the prize.", "Three crests pay 5,000 at three coins."],columns:"1   /   2   /   3 COINS",pays:&[("LEGEND CREST","1000   /   2000   /   5000"), ("RED SEVEN","150   /   300   /   450"), ("BLUE SEVEN","100   /   200   /   300"), ("ANY THREE SEVENS","60   /   120   /   180"), ("TRIPLE BAR","40   /   80   /   120"), ("DOUBLE BAR","20   /   40   /   60"), ("SINGLE BAR","10   /   20   /   30"), ("ANY THREE BARS","5   /   10   /   15"), ("ANY TWO LEGENDS","10   /   20   /   30"), ("ANY ONE LEGEND","2   /   4   /   6")]},
  "velvet-rope"=>Edition{color:0x8e2249,per_line:false,mode:"25 LINES",tips:["3 PASSES OPEN THE VIP ROOM", "3, 4 or 5 passes award 8, 12 or 20 spins.", "Free spin wilds fill an entire reel.", "Retriggers add 5, 8 or 12 spins."],columns:"3   /   4   /   5 MATCHES",pays:&[("VELVET ROPE","640   /   2550   /   9600"), ("CHAMPAGNE","320   /   960   /   3200"), ("MASK","260   /   640   /   1900"), ("MIRROR BALL","190   /   510   /   1600"), ("MARTINI","160   /   450   /   1300"), ("ACE","65   /   260   /   770"), ("KING","65   /   260   /   770"), ("QUEEN","50   /   160   /   640"), ("JACK","50   /   160   /   640"), ("TEN","30   /   130   /   510"), ("VIP PASS (BET)","2x   /   10x   /   50x")]},
        _ => return None
    })
}

fn face<'a>(p:&'a Pack, text:&str, max:i32, choices:&[&str])->&'a crate::pack::Font {
    choices.iter().filter_map(|k|p.fonts.get(*k))
        .find(|f|f.width(text)<=max && text.chars().all(|c|f.glyphs.contains_key(&(c as u32))))
        .unwrap_or_else(||p.font("ui_s"))
}

fn cabinet_meters(c:&mut Canvas,p:&Pack,s:&Scene) {
    for (i,x,color) in [(3,360,GOLD),(2,127,0xff9485),(1,360,0x73f0b4),(0,593,0x87d6ff)] {
        let amount=dollars((s.meters[i]*100.).round() as i64);
        let f=if i==3 {face(p,&amount,462,&["num_l","num_m","num_s","ui_m"])}
              else {face(p,&amount,190,&["num_m","num_s","ui_m","ui_h"])};
        c.text(f,&amount,x,if i==3 {94} else {183},color,255,Align::Centre);
    }
}

// The top stops of spinning reels move continuously. Snap only stopped columns to
// the result so sticky lanterns and expanded wilds respect the result grid.
fn cabinet_reels(c:&mut Canvas,p:&Pack,s:&Scene,top:i32,cell:&crate::pack::Image) {
    let g=&s.game;
    let w=cell.w;
    let h=cell.h;
    let height=g.rows as i32*h;
    let lit=!s.highlight.is_empty();
    let shift=if g.id=="triple-legend" {1} else {0};
    c.fill(23,top-6,674,height+12,0xff352213);
    c.frame(23,top-6,674,height+12,3,if s.free {0xff84faff} else {0xffeec781});
    for i in 0..g.reels {
        let x=30+i as i32*w;
        let rv=s.reels[i];
        let moving=rv.blur || (rv.pos-rv.pos.round()).abs()>=0.001;
        let strip=if s.free {g.free.as_ref().and_then(|f|f.strips.as_ref()).and_then(|a|a.get(i)).unwrap_or(&g.strips[i])} else {&g.strips[i]};
        let base=rv.pos.floor() as i32;
        c.set_clip(Some(Rect{x0:x,y0:top,x1:x+w,y1:top+height}));
        for r in 0..g.rows as i32 {c.blit(cell,x,top+r*h,255);}
        for j in base..=base+g.rows as i32 {
            let y=top+((j as f32-rv.pos)*h as f32).round() as i32;
            if y+h<=top || y>=top+height {continue}
            let row=(j-rv.pos.round() as i32) as usize;
            let sym=if let Some(grid)=s.settled.as_ref().filter(|_|!moving && row<g.rows){
                grid[i][row]
            }else{strip[(j-shift).rem_euclid(strip.len() as i32) as usize]};
            let Some(name)=g.symbols.get(sym as usize) else {continue};
            let prefix=if rv.blur {"blur_"} else {"sym_"};
            let Some(img)=p.images.get(&format!("{prefix}{name}")) else {continue};
            if !moving && lit && s.highlight.contains(&(i,row)) {
                let ph=(s.time*6.5+i as f32*0.7).sin();
                let (cx,cy)=((x+w/2) as f32,(y+h/2) as f32);
                c.blit_scaled(p.img("glow"),cx,cy,0.62+0.06*ph,170,true);
                c.blit_scaled(img,cx,cy,1.02+0.035*ph,255,false);
                c.frame(x+2,y+2,w-4,h-4,4,0xffffdc7b);
            }else{
                c.blit(img,x,y,if s.respins.is_some(){30}else if lit && !moving {132}else{255});
            }
        }
        if s.suspense.is_some_and(|k|i>=k) && moving {
            let a=(135.+83.*(s.time*9.).sin()) as u32;
            c.frame(x+2,top+2,w-4,height-4,5,(a<<24)|GOLD);
        }
        c.set_clip(None);
    }
    if shift==1 {
        for y in [top,top+2*h] {c.fill(30,y,660,h,0x46090315)}
        c.frame(28,top+h,664,h,4,0xffca2436);
    }
    for &(i,row,v) in &s.held {
        if i>=g.reels || row>=g.rows {continue}
        let x=30+i as i32*w;
        let y=top+row as i32*h;
        let name=if v==u64::MAX {"sym_BLACK"} else {"sym_STONE"};
        c.blit(cell,x,y,255);
        if let Some(img)=p.images.get(name){c.blit(img,x,y,255)}
        c.frame(x+1,y+1,w-2,h-2,3,0xffedc26b);
        if v!=u64::MAX {
            let txt=v.to_string();
            let f=face(p,&txt,w-10,&["num_s","ui_m","ui_h"]);
            c.fill(x+3,y+h-35,w-6,32,0xe5100616);
            c.text(f,&txt,x+w/2,y+h-9,WHITE,255,Align::Centre);
        }
    }
}

// Disk pixels come from the same illustrated wheel faces as the physical cabinets.
// Rotation is visual only. State and awarded label are supplied by the replay.
fn cabinet_wheel(c:&mut Canvas,p:&Pack,s:&Scene,angle:f32,count:usize,label:&str){
    let Some(disk)=p.images.get("wheel") else{return};
    if count==0 || !angle.is_finite(){return}
    let (sn,cs)=angle.sin_cos();
    let (x,y)=(360,409);
    let (rx,ry)=(disk.w/2,disk.h/2);
    if x<rx || y<ry || x+rx>c.w || y+ry>c.h {return}
    c.fill(14,207,692,405,0xff090611);
    c.blit_scaled(p.img("glow"),x as f32,y as f32,2.3,105,true);
    for dy in -ry..ry {
        let left=((y+dy)*c.w+x-rx) as usize;
        let mut sx=rx as f32+(-rx as f32+0.5)*cs+(dy as f32+0.5)*sn;
        let mut sy=ry as f32+(dy as f32+0.5)*cs-(-rx as f32+0.5)*sn;
        for dx in 0..disk.w {
            if sx>=0. && sx<disk.w as f32 && sy>=0. && sy<disk.h as f32 {
                let src=disk.px[sy as usize*disk.w as usize+sx as usize];
                if src>>24>=192 {c.px[left+dx as usize]=src|0xff000000}
            }
            sx+=cs;sy-=sn;
        }
    }
    for k in 0..27 {
        let w=18-k*2/3;
        c.fill(x-w,197+k,2*w,1,0xffc02224);
        c.fill(x-w,197+k,2,1,0xffffda91);
        c.fill(x+w-2,197+k,2,1,0xffffda91);
    }
    for side in [-1,1] {
        for k in 0..6 {
            let phase=(s.time*4.+k as f32).cos();
            c.blit_scaled(p.img("spark"),(x+side*257) as f32,(265+k*57) as f32,0.46+0.15*phase,(170.+75.*phase) as u32,true);
        }
    }
    if !label.is_empty(){
        let f=face(p,label,646,&["adv_l","ui_l","ui_m"]);
        c.fill(14,612,692,69,0xff090611);
        c.text_edged(f,label,360,663,GOLD,255,Align::Centre);
    }
}

fn cabinet_hud(c:&mut Canvas,p:&Pack,s:&Scene,color:u32,compact:bool){
    let (y,h,heading,base)=if compact {(1179,60,1201,1232)} else {(1131,96,1163,1209)};
    c.fill(22,y,676,h,0xff000000|color);
    c.fill(23,y+1,674,h-2,0xd1060310);
    c.frame(22,y,676,h,2,0xcdf4ce88);
    for x in [247,472] {c.fill(x,y+10,1,h-20,0x907c6c58)}
    let units=(s.game.cost*s.level as u64).max(1) as i64;
    let denom=s.bet/units;
    let credit=if denom<=0 || s.bet%units!=0 {"CREDIT".to_owned()}
               else if denom<100 {format!("CREDIT   {denom}c")}
               else if denom%100==0 {format!("CREDIT   ${}",denom/100)}
               else {format!("CREDIT   {}",dollars(denom))};
    for (x,k,m) in [(135,credit.as_str(),s.credit),(360,"BET",s.bet),(585,"WIN",s.win)] {
        c.text(p.font(if compact{"ui_s"}else{"ui_h"}),k,x,heading,CREAM,246,Align::Centre);
        let amount=dollars(m);
        let fonts:&[&str]=if compact {&["num_s","ui_m","ui_h"]} else {&["num_m","num_s","ui_m","ui_h"]};
        let f=face(p,&amount,212,fonts);
        c.text(f,&amount,x,base,if k=="WIN" && m>0 {GOLD} else {WHITE},255,Align::Centre);
    }
    if ready_hints(s){
        for k in 0..8 {
            c.fill(317-k,heading-12+k,1+2*k,1,0xffe2be7e);
            c.fill(403-k,heading-3-k,1+2*k,1,0xffe2be7e);
        }
    }
}

fn ready_hints(s:&Scene)->bool{
    matches!(s.overlay,Overlay::None) && !s.legend.is_empty() && !s.legend.contains("Skip")
        && s.banner.is_none() && s.wheel.is_none() && s.respins.is_none() && s.free_count.is_none()
}

fn pays_hint(c:&mut Canvas,p:&Pack,y:i32) {
    c.text(p.font("ui_h"),"PAYS",650,y,CREAM,255,Align::Right);
    for k in 0..8 {c.fill(659+k,y-14+k,1,15-2*k,0xffedcb8a)}
}

fn cabinet_legend(c:&mut Canvas,p:&Pack,text:&str) {
    if text.is_empty(){return}
    let f=face(p,text,690,&["ui_l","ui_m","ui_h"]);
    c.text_edged(f,text,360,1268,CREAM,255,Align::Centre);
}

fn cabinet_info(c:&mut Canvas,p:&Pack,s:&Scene,t:&Edition,page:usize) {
    c.fill(25,204,670,900,0xff000000|t.color);
    c.fill(28,207,664,894,0xf1080510);
    c.frame(26,205,668,898,3,0xfff3be75);
    let name=s.game.title.to_uppercase();
    let f=face(p,&name,610,&["adv_l","ui_l","ui_m"]);
    c.text_edged(f,&name,360,282,GOLD,255,Align::Centre);
    let tab=if page==0 {"PAY TABLE     1 / 2"} else {"HOW TO PLAY     2 / 2"};
    c.text(p.font("ui_m"),tab,360,325,WHITE,255,Align::Centre);
    if page==0 {
        c.text(p.font("ui_h"),"SYMBOL",57,383,CREAM,255,Align::Left);
        c.text(p.font("ui_h"),t.columns,663,383,CREAM,255,Align::Right);
        let step=(607/t.pays.len().max(1) as i32).min(84);
        for (i,(k,v)) in t.pays.iter().enumerate(){
            let y=402+i as i32*step;
            if i%2==0 {c.fill(45,y,630,step,0x39ffffff)}
            let f=face(p,k,282,&["ui_m","ui_h"]);
            c.text(f,k,57,y+step/2+8,WHITE,255,Align::Left);
            let f=face(p,v,318,&["ui_m","ui_h"]);
            c.text(f,v,663,y+step/2+8,GOLD,255,Align::Right);
        }
        let note=if t.per_line{
            let n=s.game.cost*s.level as u64/s.game.lines.len().max(1) as u64;
            format!("Per credit on a line    /    {n} {} per line",if n==1{"credit"}else{"credits"})
        }else if matches!(s.game.id.as_str(),"triple-legend"|"legend-reserve"){
            format!("Awards in credits    /    {} {} played",s.level,if s.level==1{"coin"}else{"coins"})
        }else{
            format!("Base credits    /    Bet level {}",s.level)
        };
        c.text(face(p,&note,623,&["ui_m","ui_h"]),&note,360,1060,CREAM,255,Align::Centre);
    } else {
        c.text(p.font("ui_l"),t.mode,360,414,WHITE,255,Align::Centre);
        c.fill(80,446,560,1,0xffbd9255);
        for (i,tip) in t.tips.iter().enumerate(){
            let fonts:&[&str]=if i==0 {&["adv_m","ui_m","ui_h"]} else {&["ui_m","ui_h"]};
            let f=face(p,tip,616,fonts);
            c.text(f,tip,360,528+i as i32*67,if i==0 {GOLD} else {WHITE},255,Align::Centre);
        }
        c.fill(80,788,560,1,0xffbd9255);
        let coins=(s.game.cost*s.level as u64).max(1);
        let bet=format!("{} {}   /   {} per spin",coins,if coins==1 {"credit"} else {"credits"},dollars(s.bet));
        let f=face(p,&bet,612,&["ui_l","ui_m"]);
        c.text(f,&bet,360,862,GOLD,255,Align::Centre);
        c.text(p.font("ui_m"),"Use cash or insert a slot ticket.",360,944,WHITE,255,Align::Centre);
        c.text(p.font("ui_m"),"Cash out to collect your remaining credit.",360,991,WHITE,255,Align::Centre);
    }
}

fn cabinet_feature(c:&mut Canvas,p:&Pack,s:&Scene,t:&Edition,top:i32){
    let cue=if let Some(left)=s.respins {
        format!("{} RESPINS LEFT    /    {} HELD",left,s.held.len())
    } else if let Some((n,left))=s.free_count {
        format!("FREE SPIN {n}    /    {left} LEFT")
    } else if s.attract.is_some_and(|a|a.rem_euclid(8.)<3.5){
        "INSERT CASH OR A TICKET".into()
    } else {t.tips[0].into()};
    let mode=if s.game.id=="legend-reserve" {match s.level{1=>"1 LINE",2=>"2 LINES",_=>t.mode}}else{t.mode};
    c.text(p.font("ui_s"),mode,44,top-22,CREAM,255,Align::Left);
    let f=face(p,&cue,414,&["ui_m","ui_h"]);
    c.text_edged(f,&cue,360,top-21,GOLD,255,Align::Centre);
    if ready_hints(s) {
        pays_hint(c,p,top-22);
    }
    if let Some((art,start,end))=s.banner {
        let title=match art{
            "b_encore"=>"BONUS", "b_total"=>"TOTAL WIN", "b_jackpot"=>"JACKPOT",
            "b_bigwin"=>"BIG WIN", "b_megawin"=>"MEGA WIN", "b_legendary"=>"LEGENDARY",
            _=>"FEATURE",
        };
        let a=(255.*start.min(end).clamp(0.,1.)) as u32;
        c.fill(16,215,688,top-276,((a*233/255)<<24)|0x09030e);
        c.frame(16,215,688,top-276,3,(a<<24)|GOLD);
        c.blit_scaled(p.img("glow"),360.,415.,2.6,a/2,true);
        c.text_edged(p.font("adv_l"),title,360,321+(23.*(1.-pop(start))) as i32,GOLD,a,Align::Centre);
        if let Some(line)=&s.banner_line{
            let f=face(p,line,640,&["adv_l","ui_l","ui_m","ui_h"]);
            c.text_edged(f,line,360,if s.big_amount.is_some(){405}else{475},CREAM,a,Align::Centre);
        }
        if let Some(n)=s.big_amount{
            let amount=dollars(n);
            let f=face(p,&amount,639,&["num_xl","num_l","num_m","num_s"]);
            c.text_edged(f,&amount,360,528,WHITE,a,Align::Centre);
        }
    }
    if let Some((angle,count,label))=&s.wheel{
        cabinet_wheel(c,p,s,*angle,*count,label);
    } else if s.attract.is_some() || !s.highlight.is_empty() || s.banner.is_some() || s.free {
        let t=s.time;
        let count=if s.banner.is_some(){30}else{10};
        for k in 0..count {
            let z=(0.5+0.5*(t*(1.8+hash(k)*2.)+hash(k+60)*6.28).sin()).powi(4);
            if z<0.04 {continue}
            let y=227.+hash(k+100)*(top as f32-323.);
            c.blit_scaled(p.img("spark"),43.+hash(k+30)*634.,y,0.27+0.83*z,(213.*z) as u32,true);
        }
    }
    if let Some(m)=&s.message {
        let f=face(p,m,620,&["ui_l","ui_m","ui_h"]);
        let w=f.width(m).min(642)+44;
        c.fill(360-w/2,922,w,70,0xf708030f);
        c.frame(360-w/2,922,w,70,2,0xffe3c680);
        c.text(f,m,360,969,GOLD,255,Align::Centre);
    }
}

fn cabinet(c:&mut Canvas,p:&Pack,s:&Scene){
    c.set_clip(None);
    c.px.fill(0xff07040d);
    let (Some(t),Some(back),Some(cell))=(edition(&s.game.id),p.images.get("panel"),p.images.get("felt")) else{return};
    c.blit(back,0,0,255);
    let top=1118-cell.h*s.game.rows as i32;
    cabinet_meters(c,p,s);
    cabinet_hud(c,p,s,t.color,false);
    if let Overlay::Info{page}=s.overlay {
        cabinet_info(c,p,s,&t,page);
    }else{
        cabinet_reels(c,p,s,top,cell);
        cabinet_feature(c,p,s,&t,top);
        overlay(c,p,s);
    }
    cabinet_legend(c,p,s.legend);
}

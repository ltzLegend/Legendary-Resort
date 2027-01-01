//! What stands small in the lower right corner while he plays: keys, whose turn it is, what is left. Nothing here knows the game.
use crate::pool::{rules::*, session::*};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark { Key(Button), Text(u32), Gap(f32) }
#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub size: f32, pub bits: Vec<(Mark, String)> }
pub const PALE: u32 = 0xF7F3E8FF; pub const QUIET: u32 = 0xC3BDAFFF; pub const BRIGHT: u32 = 0xF3CC74FF;
impl Row {
    fn new(size: f32) -> Row { Row { size, bits: vec![] } }
    fn text(mut self, s: &str, c: u32) -> Row { if !s.is_empty() { self.bits.push((Mark::Text(c), s.into())); } self }
    fn key(mut self, b: Button, s: &str) -> Row { if !self.bits.is_empty() { self.bits.push((Mark::Gap(1.1), String::new())); } self.bits.push((Mark::Key(b), String::new())); self.bits.push((Mark::Gap(0.35), String::new())); self.text(s, PALE) }
    pub fn plain(&self) -> String { self.bits.iter().map(|(m, s)| match m { Mark::Text(_) => s.clone(), Mark::Gap(_) => " ".into(), Mark::Key(b) => format!("[{b:?}]") }).collect() }
}
fn kind(k: Option<Kind>) -> &'static str { match k { Some(Kind::Solids) => "solids", Some(Kind::Stripes) => "stripes", None => "open table" } }
/// The rows, the lowest first.
pub fn rows(o: &Show) -> Vec<Row> {
    let mut out = vec![];
    for two in o.keys.chunks(2).rev() { let mut r = Row::new(0.0195); for (b, s) in two { r = r.key(*b, s); } out.push(r); }
    if let Some(s) = &o.score {
        let line = |who: Side| { let n = &s.left[who.i()]; let name = if who == Side::Me { "You" } else { "House pro" }; let on = s.turn == who; let left = if s.open { String::new() } else if n == &[8] { "  only the eight".into() } else { format!("  {} left", n.len()) };
            Row::new(0.0205).text(&format!("{name}   "), if on { BRIGHT } else { QUIET }).text(&format!("{}{left}", kind(s.kind[who.i()])), if on { PALE } else { QUIET }) };
        out.push(line(Side::Him)); out.push(line(Side::Me));
    }
    if let Some(s) = &o.sub { out.push(Row::new(0.0225).text(s, PALE)); }
    if let Some(s) = &o.head { out.push(Row::new(0.0340).text(s, BRIGHT)); }
    out
}
/// Which file a noise is, its loudness 0..1 and how far it carries.
pub fn sound(n: Noise, pick: u64) -> Option<(String, f32, f32)> {
    let of = |s: &str, k: u64| format!("pool/{s}_{}", pick % k + 1); let hard = |p: f32| if p < 0.30 { "soft" } else if p < 0.66 { "mid" } else { "hard" };
    Some(match n {
        Noise::Cue(p) => (of(&format!("cue_{}", hard(p)), 3), 0.35 + 0.55 * p, 9.0), Noise::Click(p) => (of(&format!("click_{}", hard(p)), 4), (0.10 + 0.90 * p.sqrt()).min(1.0), 9.0),
        Noise::Break => (of("break", 3), 1.0, 12.0), Noise::Band(p) => (of("cushion", 4), 0.12 + 0.60 * p, 8.0), Noise::Pocket => (of("pocket", 4), 0.85, 9.0), Noise::Place => (of("place", 2), 0.5, 7.0),
        Noise::Win | Noise::Lose | Noise::Foul => return None })
}
#[cfg(test)]
mod tests {
    use super::*; use crate::pool::brain::FRIEND;
    #[test] fn what_the_corner_says() {
        let mut e = Evening::new(Mode::Versus, 4, FRIEND); let o = e.step(&Pad::default(), 0.016); let r = rows(&o); let t: Vec<String> = r.iter().map(|r| r.plain()).collect(); println!("{t:#?}");
        assert_eq!(t[0], "[A] Put it here [B] Leave the table"); assert!(t.iter().any(|s| s == "You   open table") && t.iter().any(|s| s == "House pro   open table") && t.last().unwrap() == "EIGHT-BALL"); assert!(r.iter().map(|r| r.size * 1.42).sum::<f32>() < 0.30);
    }
    #[test] fn every_noise_has_a_file_of_the_list() {
        let have = |s: &str| { let (a, n) = s.rsplit_once('_').unwrap(); let n: u32 = n.parse().unwrap(); n >= 1 && n <= match a { "pool/cue_soft" | "pool/cue_mid" | "pool/cue_hard" | "pool/break" => 3, "pool/click_soft" | "pool/click_mid" | "pool/click_hard" | "pool/cushion" | "pool/pocket" => 4, "pool/place" => 2, _ => 0 } };
        for p in 0..50u64 { for k in 0..=10 { let q = k as f32 / 10.0; for n in [Noise::Cue(q), Noise::Click(q), Noise::Break, Noise::Band(q), Noise::Pocket, Noise::Place] { let (f, v, r) = sound(n, p).unwrap(); assert!(have(&f), "{f}"); assert!((0.0..=1.0).contains(&v) && r > 5.0); } } } assert!(sound(Noise::Win, 0).is_none());
    }
}

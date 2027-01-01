//! What a row at the lower right is made of. No game in here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Button { A, B, X, Cross, Shoulders, Up, Down, /** the left stick, sideways only */ Side, /** the left stick, to and fro */ Ahead, /** the small button that changes the view */ View }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Mark { Key(Button), Text(u32), Gap(f32) }
#[derive(Clone, Debug, PartialEq)] pub struct Row { pub size: f32, pub bits: Vec<(Mark, String)> }
pub const PALE: u32 = 0xF7F3E8FF; pub const QUIET: u32 = 0xC3BDAFFF; pub const BRIGHT: u32 = 0xF3CC74FF; pub const GREEN: u32 = 0x7FE8A4FF; pub const RED: u32 = 0xFF6A55FF;
impl Row {
    pub fn new(size: f32) -> Row { Row { size, bits: vec![] } }
    pub fn text(mut self, s: &str, c: u32) -> Row { if !s.is_empty() { self.bits.push((Mark::Text(c), s.into())); } self }
    pub fn key(mut self, b: Button, s: &str) -> Row { if !self.bits.is_empty() { self.bits.push((Mark::Gap(1.1), String::new())); } self.bits.push((Mark::Key(b), String::new())); self.bits.push((Mark::Gap(0.35), String::new())); self.text(s, PALE) }
}

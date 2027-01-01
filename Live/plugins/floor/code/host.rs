//! What the machine needs from the world around it. The plugin gives it the game through ViceHook (vice.rs);
//! the tests and the offline renderer give it a stand-in (sim.rs). Nothing else in the crate touches the game.

use crate::pack::Canvas;

/// A button the player pressed, whichever device it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { A, B, X, Y, Up, Down, Left, Right, Info, L, R }

/// One machine on the floor, in world coordinates (metres; yaw in radians, counter-clockwise from north).
#[derive(Clone, Debug)]
pub struct Station {
    pub id: String,
    pub game: String,
    pub origin: [f32; 3],
    pub yaw: f32,
    pub seat: [f32; 3],
    pub prompt: [f32; 3],
    pub camera: [f32; 3],
    pub stand: [f32; 3],
    /// Centre of the screen glass.
    pub screen: [f32; 3],
}

/// How the seated player sees the screen: through a camera set in front of the cabinet, or, where the game will
/// not give one, as a panel over the ordinary view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View { Camera, Panel }

pub trait Host {
    /// Milliseconds on a clock that only goes forward.
    fn now_ms(&mut self) -> u64;
    fn log(&mut self, line: &str);
    /// A short message in the game's own style.
    fn notice(&mut self, text: &str);
    /// Where the player stands, or None when the game gives no position (dead, in a cutscene, loading).
    fn player(&mut self) -> Option<[f32; 3]>;
    /// Show the game's button prompt with this label, or take it down.
    fn offer(&mut self, label: Option<&str>);
    fn offer_taken(&mut self) -> bool;
    /// Presses since the last frame, oldest first.
    fn keys(&mut self, out: &mut Vec<Key>);
    /// Keep this frame's pad and keyboard from the game.
    fn lock_input(&mut self);
    /// The character's cash in whole dollars.
    fn wallet(&mut self) -> Option<i64>;
    fn wallet_take(&mut self, dollars: i64) -> bool;
    fn wallet_pay(&mut self, dollars: i64) -> bool;
    /// The ticket book's file.
    fn load_book(&mut self) -> Option<String>;
    fn save_book(&mut self, text: &str) -> bool;
    /// Put the player at the machine. Returns how the screen will be seen.
    fn sit(&mut self, st: &Station) -> View;
    fn stand(&mut self, st: &Station);
    /// Show the machine's screen this frame. opacity 0..1 for the way in and out.
    fn show(&mut self, canvas: &Canvas, view: View, opacity: f32);
    /// A host that paints the screen itself, away from the game's thread, answers true and is handed each scene
    /// through `paint` instead of the machine painting `canvas`. `show` is still called every frame.
    fn paints(&mut self) -> bool { false }
    fn paint(&mut self, _scene: crate::screen::Scene) {}
    /// Start a sound: "title/event". `at` None plays it in the player's ears. Returns 0 if it could not start.
    fn sound(&mut self, cue: &str, at: Option<[f32; 3]>, range: f32, volume: f32, looped: bool) -> u32;
    fn sound_stop(&mut self, id: u32);
    fn sound_volume(&mut self, id: u32, volume: f32);
    /// Tell other plugins something: a name and a small JSON text.
    fn emit(&mut self, name: &str, json: &str);
    /// A number that differs every session, to seed the reels.
    fn entropy(&mut self) -> u32;
}

impl Station {
    /// One station per line: id game origin(3) yaw seat(3) prompt(3) camera(3) stand(3). Lines starting with # are notes.
    /// The screen centre is taken 1.54 m above the cabinet's origin, as on the Marquee cabinet.
    pub fn parse_list(text: &str) -> Result<Vec<Station>, String> {
        let mut out = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.len() != 18 { return Err(format!("stations line {}: 18 fields expected, {} found", n + 1, w.len())); }
            let f = |i: usize| w[i].parse::<f32>().map_err(|_| format!("stations line {}: field {} is not a number", n + 1, i + 1));
            let v = |i: usize| -> Result<[f32; 3], String> { Ok([f(i)?, f(i + 1)?, f(i + 2)?]) };
            let origin = v(2)?;
            if out.iter().any(|s: &Station| s.id == w[0]) { return Err(format!("stations line {}: station {} is listed twice", n + 1, w[0])); }
            out.push(Station { id: w[0].to_string(), game: w[1].to_string(), origin, yaw: f(5)?, seat: v(6)?, prompt: v(9)?, camera: v(12)?, stand: v(15)?, screen: [origin[0], origin[1], origin[2] + 1.54] });
        }
        Ok(out)
    }
}

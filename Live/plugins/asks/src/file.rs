//! LegendaryKeys.txt: the keys of the house as the player wants them. It is written with the keys as they come when it is not there, and is read again whenever it
//! changes. Nothing of the game in here.
use crate::hands::{self, N, TABLE}; use std::path::{Path, PathBuf};
/// Where it lies: beside the folder of the game when that folder is ours (`Play`, where the tickets of the arcade are kept as well). On Linux the game's folder is the
/// player's own, and what lies around it is not our business: there it lies in the `mods` folder, with the rest of the resort.
pub fn place(exe: &Path) -> Option<PathBuf> { let d = exe.parent()?; Some(if d.file_name().is_some_and(|n| n.eq_ignore_ascii_case("play")) { d.parent()?.join("LegendaryKeys.txt") } else { d.join("mods").join("LegendaryKeys.txt") }) }
/// What a key is called in the file: as on the key, but the comma has a word, because commas stand between the keys.
fn called(vk: u8) -> String { if vk == 0xBC { "Comma".into() } else { hands::word(vk).as_str().to_string() } }
fn named(s: &str) -> u8 { if s.trim().eq_ignore_ascii_case("comma") { 0xBC } else { hands::named(s) } }
/// The file as it comes.
pub fn written() -> String {
    let mut t = String::from("# LEGENDARY RESORT - keys for playing with keyboard and mouse\r\n#\r\n# Left: the button of a controller. Right: the keys that do the same, up to three, with commas between them.\r\n# The first one is the key the small lines in the corner show. \"none\" takes a button's keys away.\r\n# Save this file while you play and the new keys work at once. Delete it to get these ones back.\r\n#\r\n# Names of keys: letters, 0 to 9, F1 to F12, Enter, Space, Backspace, Tab, Shift, Ctrl, Caps, Insert, Delete, Home, End,\r\n# PageUp, PageDown, Up, Down, Left, Right, Num0 to Num9, Mouse3, Mouse4, Mouse5, Comma and the signs ; = - . / [ ] \\ '\r\n# Walking, driving and the phone belong to the game: change those with F10, \"Key bindings\".\r\n\r\n");
    for b in &TABLE { let k: Vec<String> = b.keys.iter().filter(|&&k| k != 0).map(|&k| called(k)).collect(); t += &format!("{:<10}= {:<16}# {}\r\n", b.name, k.join(", "), b.does); }
    t += "\r\n# At a table the space bar is an A as well and the right mouse button looks closer, unless you give them (Space, Mouse2) another button here.\r\n"; t
}
/// The table a file asks for, and what in it could not be understood. A button the file does not name, or names no known key for, keeps its own.
pub fn read(s: &str) -> ([[u8; 3]; N], Vec<String>) {
    let mut t: [[u8; 3]; N] = std::array::from_fn(|i| TABLE[i].keys); let mut odd = vec![];
    for l in s.trim_start_matches('\u{feff}').lines() {
        let l = l.split('#').next().unwrap_or("").trim(); if l.is_empty() { continue }
        let Some((name, keys)) = l.split_once('=') else { odd.push(format!("no '=' in \"{l}\"")); continue }; let name = name.trim();
        let Some(i) = TABLE.iter().position(|b| b.name.eq_ignore_ascii_case(name)) else { odd.push(format!("no button is called \"{name}\"")); continue };
        // "LB = =" is the key with the sign =
        let keys = keys.trim(); if keys.eq_ignore_ascii_case("none") { t[i] = [0; 3]; continue }
        let mut row = [0u8; 3]; let mut n = 0; for k in keys.split(',').map(str::trim).filter(|k| !k.is_empty()) { match named(k) { 0 => odd.push(format!("no key is called \"{k}\" ({name})")), v if n < 3 && !row.contains(&v) => { row[n] = v; n += 1; } _ => {} } } if n > 0 { t[i] = row; }
    }
    (t, odd)
}
#[cfg(test)]
mod tests {
    use super::*; use crate::hands::*; use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    #[test] fn where_it_lies() { let at = |s: &str| place(Path::new(s)).unwrap(); assert_eq!(at("/a/resort/Local/Play/game.exe"), Path::new("/a/resort/Local/LegendaryKeys.txt")); assert_eq!(at("/home/x/Vodka Continued/game.exe"), Path::new("/home/x/Vodka Continued/mods/LegendaryKeys.txt")); }
    #[test] fn the_file_as_it_comes_gives_the_table_as_it_comes() { let (t, odd) = read(&written()); assert!(odd.is_empty(), "{odd:?}"); for i in 0..N { assert_eq!(t[i], TABLE[i].keys, "{}", TABLE[i].name); } }
    #[test] fn what_he_changes_is_taken_and_the_rest_stays() {
        let (t, odd) = read("\u{feff}a = Space , e\r\nY=t # deal\nlb = -\nRB = =\nView = none\nX = Comma, F3, Mouse4, Num7\nHorn = N\nB = Bckspace\nnonsense\n"); let at = |n: &str| t[TABLE.iter().position(|b| b.name == n).unwrap()];
        assert_eq!((at("A"), at("Y"), at("LB"), at("RB"), at("View"), at("X")), ([0x20, 0x45, 0], [0x54, 0, 0], [0xBD, 0, 0], [0xBB, 0, 0], [0; 3], [0xBC, 0x72, 0x05])); assert_eq!(at("B"), [0x08, 0, 0]); assert_eq!(at("MoveUp"), [0x57, 0, 0]); assert_eq!(odd.len(), 3, "{odd:?}");
    }
    #[test] fn every_key_has_a_name_and_every_name_its_key() { let mut n = 0; for vk in 1..=0xFEu8 { let w = word(vk); if w.n > 0 { n += 1; assert_eq!(super::named(&super::called(vk)), vk, "{}", w.as_str()); assert!(w.n < 12); } } assert!(n > 85, "{n}"); for vk in 0xC3..=0xDAu8 { assert_eq!(word(vk).n, 0, "a button of the controller is no key"); } }
    #[test] fn no_key_does_two_things() { let mut seen = std::collections::HashMap::new(); for b in &TABLE { for k in b.keys.iter().filter(|k| **k != 0) { assert!(seen.insert(*k, b.name).is_none(), "{} and {} on {}", b.name, seen[k], called(*k)); } } for b in TABLE.iter() { assert!(b.bit.is_power_of_two()); } }
    #[test] fn what_a_key_does() {
        assert_eq!((button(0x45), button(0x0D), button(0x46), button(0x08), button(0x58), button(0x20), button(0x55), button(0)), (A, A, Y, B, X, 0, 0, 0)); assert_eq!((at_game(0x20), at_game(0x45), at_game(0x57), at_game(0xC3), at_game(2), at_game(1), button(2)), (A, A, GO_UP, 0, LT, 0, 0));
        let held = AtomicU32::new(0); press(&held, 0x44, 0); press(&held, 0x45, 0); assert_eq!(held.load(Relaxed), GO_RIGHT | A); press(&held, 0x44, 1); assert_eq!(held.load(Relaxed), A); assert_eq!(choosing(GO_UP | GO_LEFT | A), GO_UP | GO_LEFT | A | UP | LEFT);
        let (mut b, mut l, mut r, mut s) = (0u16, 0u8, 0u8, [0i16; 4]); over(GO_LEFT | SEE_UP | LT | X | RIGHT, &mut b, &mut l, &mut r, &mut s); assert_eq!((b, l, r, s), (0x4008, 255, 0, [-32767, 0, 0, 32767]));
        let (mut b, mut s) = (0x1000u16, [500i16, 0, 0, 0]); over(0, &mut b, &mut l, &mut r, &mut s); assert_eq!((b, s), (0x1000, [500, 0, 0, 0]));
    }
    #[test] fn what_stands_on_the_keys() {
        assert_eq!((on_key(A).as_str().to_string(), on_key(B).as_str().to_string(), on_key(WALK).as_str().to_string(), on_key(GO_LEFT).as_str().to_string(), on_key(MOUSE).as_str().to_string()), ("E".into(), "Backspace".into(), "WASD".into(), "A".into(), "Mouse".into()));
        assert_eq!((arrows(CROSS), arrows(LEFT | RIGHT), arrows(UP), arrows(A), arrows(WALK), arrows(0)), (15, 12, 1, 0, 0, 0)); assert_eq!(on_key(LT).as_str(), "Z");
    }
    #[test] fn who_plays_with_what() { for k in [0x45, 0x57, 0x26, 0x0D, 0x20, 0x08, 0x31, 0x09] { assert!(is_play(k)); } for k in [0xC3, 0xD0, 0xDA, 1, 2, 0x12, 0x5B, 0x70, 0x78, 0xAD, 0x2C, 0x1B] { assert!(!is_play(k), "{k:x}"); }
        assert!(!is_pad(0, 20, 0, [3000, -8000, 0, 0])); assert!(is_pad(0x1000, 0, 0, [0; 4]) && is_pad(0, 0, 90, [0; 4]) && is_pad(0, 0, 0, [0, -20000, 0, 0])); }
}

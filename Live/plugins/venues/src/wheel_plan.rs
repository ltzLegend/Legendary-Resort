// What lies on the number boards of the roulette tables; the game's side of it is wheel.rs.
include!("wheel.in");
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Fell { pub n: [u8; 20], pub len: u8, pub open: bool }
/// {"t":0,"open":1,"n":[7,31,36]}: the newest first.
pub fn fell(j: &str) -> Option<(usize, Fell)> {
    let num = |k: &str| -> Option<u32> { let i = j.find(&format!("\"{k}\":"))? + k.len() + 3; j[i..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok() };
    let t = num("t")? as usize; if t > 2 { return None } let open = num("open")? == 1; let i = j.find("\"n\":[")? + 5; let e = i + j[i..].find(']')?; let mut f = Fell { n: [0; 20], len: 0, open };
    for w in j[i..e].split(',').filter(|w| !w.trim().is_empty()) { let n: u8 = w.trim().parse().ok()?; if n > 37 { return None } if f.len < 20 { f.n[f.len as usize] = n; f.len += 1; } } Some((t, f))
}
/// Red 0, green 1, black 2.
pub fn lane(n: u8) -> usize { if n == 0 || n == 37 { 1 } else if matches!(n, 1 | 3 | 5 | 7 | 9 | 12 | 14 | 16 | 18 | 19 | 21 | 23 | 25 | 27 | 30 | 32 | 34 | 36) { 0 } else { 2 } }
/// What has to lie on a board: kind (0 the hit, 1 a number of the list, 2 the call), which, and where on it.
pub fn plates(f: &Fell) -> Vec<(u8, u8, [f32; 2])> {
    let mut v = Vec::with_capacity(22); if f.len > 0 { v.push((0, f.n[0], HIT)); } for i in 0..f.len as usize { v.push((1, f.n[i], ROWS[i][lane(f.n[i])])); } v.push((2, !f.open as u8, CALL)); v
}
/// Which of the plates that are there takes which place: one that lies there already, then any of the same kind and number; nothing: a new one is needed.
pub fn deal(have: &[(u8, u8, Option<[f32; 2]>)], want: &[(u8, u8, [f32; 2])]) -> Vec<Option<usize>> {
    let mut used = vec![false; have.len()]; let mut o = vec![None; want.len()];
    for pass in 0..2 { for (i, w) in want.iter().enumerate() { if o[i].is_some() { continue } if let Some(k) = (0..have.len()).find(|&k| !used[k] && have[k].0 == w.0 && have[k].1 == w.1 && (pass == 1 || have[k].2 == Some(w.2))) { used[k] = true; o[i] = Some(k); } } } o
}

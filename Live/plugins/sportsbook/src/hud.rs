//! The small rows at the lower right, drawn like those at the pool table of the penthouse. The text itself is made in desk.rs; here it is only put on the screen.
use super::*;
use crate::hud_rows::*;
use crate::hands;
include!("../../common/caps.rs");
/// The keys that stand for a button while he plays at the keyboard.
fn caps(b: Button) -> &'static [u32] { match b { Button::A => &[hands::A], Button::B => &[hands::B], Button::X => &[hands::X], Button::Cross => &[hands::CROSS], Button::Shoulders => &[hands::LB, hands::RB] } }
fn disc(x: f32, y: f32, r: f32, a: f32, c: u32) { let mut p = [0f32; 44]; for i in 0..22 { let (s, q) = (i as f32 * std::f32::consts::TAU / 22.0).sin_cos(); p[2 * i] = x + r * q / a; p[2 * i + 1] = y + r * s; } unsafe { drawPoly(p.as_ptr(), 22, c) } }
/// The room a button takes, as a part of the screen's width.
fn wide(b: Button, size: f32, a: f32) -> f32 { if hands::typing() { return keys_wide(caps(b), size, a) } size / a * (if b == Button::Shoulders { 2.55 } else { 1.16 }) }
fn button(b: Button, x: f32, y: f32, size: f32, a: f32) {
    if hands::typing() { return keys_draw(caps(b), x, y, size, a, 1.0) }
    if b == Button::Shoulders { for (k, t) in [c"LB", c"RB"].into_iter().enumerate() { let u = x + k as f32 * size * 1.27 / a; unsafe { drawRect(u, y + size * 0.16, size * 1.14 / a, size * 0.90, 0x0A0D10C8); drawRect(u + size * 0.05 / a, y + size * 0.21, size * 1.04 / a, size * 0.80, 0x6E6B66E6); drawTextFont(t.as_ptr(), u + size * 0.57 / a, y + size * 0.20, size * 0.68, 0xFFFFFFFF, 1, 0); } } return }
    let (cx, cy) = (x + size * 0.58 / a, y + size * 0.62); disc(cx, cy, size * 0.60, a, 0x0A0D10B0);
    let (c, t) = match b { Button::A => (0x3FA95BE6u32, c"A"), Button::B => (0xC9473EE6, c"B"), Button::X => (0x3E78C9E6, c"X"), _ => (0, c"") };
    if b != Button::Cross { disc(cx, cy, size * 0.53, a, c); unsafe { drawTextFont(t.as_ptr(), cx, cy - size * 0.47, size * 0.80, 0xFFFFFFFF, 1, 0) } return }
    let (w, l) = (size * 0.15, size * 0.46);
    for (dx, dy) in [(0.0f32, -1.0f32), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] { let q = [(dx * w - dy * w, dy * w + dx * w), (dx * l - dy * w, dy * l + dx * w), (dx * l + dy * w, dy * l - dx * w), (dx * w + dy * w, dy * w - dx * w)]; let mut p = [0f32; 8]; for (i, (u, v)) in q.into_iter().enumerate() { p[2 * i] = cx + u / a; p[2 * i + 1] = cy + v; } unsafe { drawPoly(p.as_ptr(), 4, 0xF3CC74FF) } }
}
fn shade() -> i32 {
    static T: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1); let old = T.load(SeqCst); if old != -1 { return old } const W: usize = 96; const H: usize = 48; let soft = |t: f32| { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let mut px = vec![0u32; W * H]; for y in 0..H { for x in 0..W { let a = soft((x as f32 + 0.5) / W as f32 / 0.42) * soft((y as f32 + 0.5) / H as f32 / 0.55); let k = |c: f32| (c * a + 0.5) as u32; px[y * W + x] = k(255.0) << 24 | k(5.0) << 16 | k(6.0) << 8 | k(9.0); } }
    let made = unsafe { createTextureFromPixels(px.as_ptr(), W as i32, H as i32) }; T.store(if made >= 0 { made } else { -2 }, SeqCst); made
}
pub fn aspect() -> f32 { raw(ASPECT, &[0]).map(|r| f32::from_bits(r[0] as u32)).filter(|a| (1.0..4.0).contains(a)).unwrap_or(16.0 / 9.0) }
/// The rows in the corner, the lowest first; `o`: how clearly, 0 to 1.
pub fn corner(rows: &[Row], o: f32) {
    if rows.is_empty() || o <= 0.01 { return } let a = aspect(); let see = |c: u32| c & !255 | ((c & 255) as f32 * o.min(1.0)) as u32; const EDGE: f32 = 0.976; let (mut y, mut left) = (0.952f32, EDGE);
    let laid: Vec<_> = rows.iter().map(|r| { y -= r.size * 1.42; let made: Vec<(f32, Option<CString>)> = r.bits.iter().map(|(m, s)| match m { Mark::Text(_) => { let c = CString::new(s.as_str()).unwrap_or_default(); (unsafe { getTextWidthFont(c.as_ptr(), r.size, 0) }, Some(c)) } Mark::Key(b) => (wide(*b, r.size, a), None), Mark::Gap(k) => (k * r.size / a, None) }).collect(); let x = EDGE - made.iter().map(|m| m.0).sum::<f32>(); left = left.min(x); (r, made, x, y) }).collect();
    crate::ask::tall(0.952 - y);
    if left < EDGE { let t = shade(); if t >= 0 { let (u, v) = ((left - 0.085).max(0.0), (y - 0.100).max(0.0)); unsafe { drawImage(t, u, v, 1.0 - u, 1.0 - v, 0.66 * o.min(1.0)) } } }
    for (r, made, mut x, y) in laid { for ((m, _), (w, c)) in r.bits.iter().zip(&made) { match (m, c) {
        (Mark::Text(col), Some(c)) => unsafe { let d = (r.size * 0.055).max(0.0010); for (dx, dy) in [(d, d), (-d * 0.6, d * 0.8), (d * 0.8, -d * 0.5)] { drawTextFont(c.as_ptr(), x + dx / a, y + dy, r.size, see(0x05070A9E), 0, 0) } drawTextFont(c.as_ptr(), x, y, r.size, see(*col), 0, 0) },
        (Mark::Key(b), _) => button(*b, x, y, r.size, a), _ => {} } x += w; } }
}
/// Where a place of the world is on the screen; None behind him or outside.
fn on_screen(p: V) -> Option<[f32; 2]> { #[repr(C, align(16))] struct Out([f32; 4]); let w = world(p); let (mut x, mut y) = (Out([f32::NAN; 4]), Out([f32::NAN; 4])); let r = raw(ON_SCREEN, &[xy(w), f(w[2]), &mut x as *mut Out as u64, &mut y as *mut Out as u64])?; let q = [x.0[0], y.0[0]]; (r[0] as u32 != 0 && q.iter().all(|v| (0.0..=1.0).contains(v))).then_some(q) }
/// The row of his game a little brighter, and a golden frame round the price he is choosing, on the board of odds itself.
pub fn mark(game: usize, pick: usize, t: f32) {
    let (c, r) = cell(game, pick); let corners = |q: [f32; 4]| -> Option<[[f32; 2]; 4]> { Some([on_screen(on_odds(q[0], q[2]))?, on_screen(on_odds(q[1], q[2]))?, on_screen(on_odds(q[1], q[3]))?, on_screen(on_odds(q[0], q[3]))?]) };
    let fill = |q: &[[f32; 2]; 4], c: u32| { let mut p = [0f32; 8]; for (i, v) in q.iter().enumerate() { p[2 * i] = v[0]; p[2 * i + 1] = v[1]; } unsafe { drawPoly(p.as_ptr(), 4, c) } };
    if let Some(q) = corners(r) { fill(&q, 0x7FE8A416); } let beat = 0.5 + 0.5 * (t * 4.0).sin(); let Some(q) = corners(c) else { return }; fill(&q, 0xF3CC7400 | (34.0 + 26.0 * beat) as u32);
    let Some(o) = corners([c[0] - 2.2, c[1] + 2.2, c[2] - 2.2, c[3] + 2.2]) else { return }; for i in 0..4 { let j = (i + 1) % 4; fill(&[o[i], o[j], q[j], q[i]], 0xF3CC7400 | (170.0 + 80.0 * beat) as u32); }
}

// The keys of the keyboard in the small lines of the corner, for whoever plays without a controller (common/hands.rs). Included by each place that draws such lines: it
// uses that place's own drawPoly, drawTextFont and getTextWidthFont, and `hands` must be in reach. Heights are parts of the screen's height, `x` and widths parts of its width.
/// How wide one key is. `mask`: a button, several of them on one key (the arrows, WASD), or the mouse.
fn key_wide(mask: u32, size: f32, a: f32) -> f32 { let one = size * 1.16; (if hands::arrows(mask) != 0 { one } else { let w = hands::on_key(mask); if w.n <= 1 { one } else { (unsafe { getTextWidthFont(w.as_ptr(), size * 0.70, 0) } * a + size * 0.66).max(one) } }) / a }
/// One key after the other.
fn keys_wide(l: &[u32], size: f32, a: f32) -> f32 { l.iter().map(|&m| key_wide(m, size, a)).sum::<f32>() + size * 0.14 / a * l.len().saturating_sub(1) as f32 }
fn keys_draw(l: &[u32], mut x: f32, y: f32, size: f32, a: f32, o: f32) { for &m in l { key_draw(m, x, y, size, a, o); x += key_wide(m, size, a) + size * 0.14 / a; } }
/// A pale key with a darker foot, its corners cut a little, and on it a word, a letter or arrows. `o`: how clearly it stands, 0 to 1.
fn key_draw(mask: u32, x: f32, y: f32, size: f32, a: f32, o: f32) {
    let w = key_wide(mask, size, a); let (cx, cy) = (x + w * 0.5, y + size * 0.62); let seen = |c: u32| c & !255 | ((c & 255) as f32 * o.clamp(0.0, 1.0)) as u32;
    let plate = |grow: f32, down: f32, c: u32| { let (u, v) = (w * 0.5 * a - size * 0.07 + grow, size * 0.47 + grow); let q = size * 0.15; let p = [(-u + q, -v), (u - q, -v), (u, -v + q), (u, v - q), (u - q, v), (-u + q, v), (-u, v - q), (-u, -v + q)]; let mut l = [0f32; 16]; for (i, (dx, dy)) in p.into_iter().enumerate() { l[2 * i] = cx + dx / a; l[2 * i + 1] = cy + down + dy; } unsafe { drawPoly(l.as_ptr(), 8, seen(c)) } };
    plate(size * 0.05, size * 0.04, 0x0A0D10C8); plate(0.0, size * 0.07, 0x8A8579F2); plate(0.0, -size * 0.02, 0xE6E2D6F6);
    const INK: u32 = 0x14161CFF; let arms = hands::arrows(mask); let cy = cy - size * 0.02;
    if arms == 0 { let t = hands::on_key(mask); let (k, up) = if t.n <= 1 { (0.80, 0.47) } else { (0.70, 0.42) }; unsafe { drawTextFont(t.as_ptr(), cx, cy - size * up, size * k, seen(INK), 1, 0) } return }
    let n = arms.count_ones(); let (r, far) = match n { 1 => (size * 0.29, 0.0), 2 => (size * 0.19, size * 0.25), _ => (size * 0.145, size * 0.285) };
    for (b, dx, dy) in [(hands::UP, 0.0f32, -1.0f32), (hands::DOWN, 0.0, 1.0), (hands::LEFT, -1.0, 0.0), (hands::RIGHT, 1.0, 0.0)] { if arms & b != 0 {
        let (mx, my) = (dx * far, dy * far); let q = [(mx + dx * r, my + dy * r), (mx - dx * r * 0.62 - dy * r * 0.95, my - dy * r * 0.62 + dx * r * 0.95), (mx - dx * r * 0.62 + dy * r * 0.95, my - dy * r * 0.62 - dx * r * 0.95)];
        let mut p = [0f32; 6]; for (i, (u, v)) in q.into_iter().enumerate() { p[2 * i] = cx + u / a; p[2 * i + 1] = cy + v; } unsafe { drawPoly(p.as_ptr(), 3, seen(INK)) } } }
}

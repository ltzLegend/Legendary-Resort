//! What is drawn on a machine's own screen: filled shapes and words in the picture's measure, x 0 to `wide`, y 0 (top) to 1. The host lays them over the screen of the cabinet. No game in here.
#[derive(Clone, PartialEq, Debug)] pub enum Shape { Rect([f32; 4], u32), Poly(Vec<[f32; 2]>, u32), Line([f32; 4], f32, u32), Text(String, f32, f32, f32, i32, u32) }
#[derive(Clone, Default, Debug)] pub struct Canvas { pub wide: f32, pub list: Vec<Shape> }
impl Canvas {
    pub fn new(wide: f32) -> Canvas { Canvas { wide, list: Vec::with_capacity(400) } }
    /// x, y, width, height; what hangs over the edge is cut off
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32) { let (a, b) = (x.max(0.0), y.max(0.0)); let (e, f) = ((x + w).min(self.wide), (y + h).min(1.0)); if e > a && f > b && c & 255 != 0 { self.list.push(Shape::Rect([a, b, e - a, f - b], c)); } }
    pub fn all(&mut self, c: u32) { let w = self.wide; self.rect(0.0, 0.0, w, 1.0, c); }
    /// A filled shape with corners outward; cut off at the edges of the picture.
    pub fn poly(&mut self, p: &[[f32; 2]], c: u32) { let w = self.wide; let mut q = p.to_vec(); for (axis, edge, keep_less) in [(0usize, 0.0f32, false), (0, w, true), (1, 0.0, false), (1, 1.0, true)] { let mut o: Vec<[f32; 2]> = Vec::with_capacity(q.len() + 2); for i in 0..q.len() { let (a, b) = (q[i], q[(i + 1) % q.len()]); let ok = |v: [f32; 2]| if keep_less { v[axis] <= edge } else { v[axis] >= edge }; if ok(a) { o.push(a); } if ok(a) != ok(b) { let k = (edge - a[axis]) / (b[axis] - a[axis]); let mut m = [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]; m[axis] = edge; o.push(m); } } q = o; if q.len() < 3 { return } } if c & 255 != 0 { self.list.push(Shape::Poly(q, c)); } }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, n: usize, c: u32) { let p: Vec<[f32; 2]> = (0..n).map(|i| { let (s, k) = ((i as f32 + 0.5) * std::f32::consts::TAU / n as f32).sin_cos(); [x + r * k, y + r * s] }).collect(); self.poly(&p, c); }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], thick: f32, c: u32) { let w = self.wide; let ok = |v: [f32; 2]| v[0] >= 0.0 && v[0] <= w && v[1] >= 0.0 && v[1] <= 1.0; if ok(a) && ok(b) { self.list.push(Shape::Line([a[0], a[1], b[0], b[1]], thick, c)); } else { let d = [b[0] - a[0], b[1] - a[1]]; let l = d[0].hypot(d[1]).max(1e-5); let n = [-d[1] / l * thick * 0.5, d[0] / l * thick * 0.5]; self.poly(&[[a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]], [b[0] - n[0], b[1] - n[1]], [a[0] - n[0], a[1] - n[1]]], c); } }
    /// size: the height of the letters' line; side: 0 begins there, 1 middle, 2 ends there; y is the upper edge
    pub fn text(&mut self, s: &str, x: f32, y: f32, size: f32, side: i32, c: u32) { if !s.is_empty() { self.list.push(Shape::Text(s.into(), x, y, size, side, c)); } }
}
/// A colour between two, the first at 0.
pub fn mix(a: u32, b: u32, k: f32) -> u32 { let k = k.clamp(0.0, 1.0); (0..4).fold(0, |o, i| { let s = 24 - 8 * i; let (p, q) = ((a >> s & 255) as f32, (b >> s & 255) as f32); o | ((p + (q - p) * k) as u32) << s }) }
pub fn thousands(n: u32) -> String { let s = n.to_string(); let mut o = String::new(); for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push(','); } o.push(c); } o }
/// What a test writes down so that the picture can be looked at.
#[cfg(test)] pub fn dump(c: &Canvas, path: &str) { let mut o = format!("{{\"wide\":{},\"list\":[", c.wide); for (i, s) in c.list.iter().enumerate() { if i > 0 { o.push(','); } o += &match s { Shape::Rect(r, c) => format!("[\"r\",{:?},{}]", r, c), Shape::Poly(p, c) => format!("[\"p\",{:?},{}]", p, c), Shape::Line(l, w, c) => format!("[\"l\",{:?},{},{}]", l, w, c), Shape::Text(t, x, y, z, a, c) => format!("[\"t\",{:?},{},{},{},{},{}]", t, x, y, z, a, c) }; } o += "]}"; let _ = std::fs::write(path, o); }

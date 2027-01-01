//! A ball, a lane, ten pins: weight, spin, oil, wood on wood. Worked out in one go when the ball leaves the hand, then only shown. No game in here.
//! A lane's own metres: u to the bowler's left of its middle, y from the foul line toward the pins, z above the wood.
pub type P = [f32; 3];
pub type Q = [f32; 4]; // x, y, z, w
/// Where a thing is (a pin: the middle of its foot, the ball: its centre) and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Place { pub at: P, pub turn: Q }
pub const BALL: f32 = 0.1085; pub const TALL: f32 = 0.381; pub const HEAD_PIN: f32 = 18.29;
/// Where the pins stand, seen from the head pin: 1 in front, 7 at the back on the bowler's left, 10 on his right.
pub const SPOTS: [[f32; 2]; 10] = [[0.0, 0.0], [0.1524, 0.264], [-0.1524, 0.264], [0.3048, 0.528], [0.0, 0.528], [-0.3048, 0.528], [0.4572, 0.792], [0.1524, 0.792], [-0.1524, 0.792], [-0.4572, 0.792]];
const WOOD: f32 = 0.525; const GUTTER: f32 = 0.6425; const DEEP: f32 = 0.102; const SIDE: f32 = 0.735; const LIP: f32 = 0.76; const BAY: f32 = 18.02; const EDGE: f32 = 19.425; const PIT: f32 = 0.125; const REAR: f32 = 19.86;
const BALL_KG: f32 = 6.8; const PIN_KG: f32 = 1.53; const MID: f32 = 0.147; const I_ACROSS: f32 = 0.0142; const I_ALONG: f32 = 0.0017; const G: f32 = 9.81;
/// The pin as balls on a stick: height of each above the foot, its radius.
const BEADS: [(f32, f32); 9] = [(0.034, 0.0400), (0.070, 0.0535), (0.114, 0.0605), (0.150, 0.0572), (0.186, 0.0465), (0.221, 0.0345), (0.256, 0.0232), (0.302, 0.0283), (0.3465, 0.0323)];
/// What touches the floor when it tips or lies: rings round its axis.
const RINGS: [(f32, f32); 5] = [(0.0, 0.0262), (0.019, 0.0358), (0.114, 0.0605), (0.3465, 0.0323), (0.372, 0.0190)];
#[inline] pub fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline] pub fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
#[inline] pub fn mul(a: P, k: f32) -> P { [a[0] * k, a[1] * k, a[2] * k] }
#[inline] pub fn dot(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline] pub fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
#[inline] pub fn len(a: P) -> f32 { dot(a, a).sqrt() }
#[inline] pub fn then(a: Q, b: Q) -> Q { [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]] }
#[inline] pub fn carry(q: Q, v: P) -> P { let u = [q[0], q[1], q[2]]; let t = mul(cross(u, v), 2.0); add(add(v, mul(t, q[3])), cross(u, t)) }
fn unit(q: Q) -> Q { let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt().max(1e-9); q.map(|x| x / n) }
fn spun(q: Q, w: P, dt: f32) -> Q { let h = dt * 0.5; unit({ let d = then([w[0] * h, w[1] * h, w[2] * h, 0.0], q); [q[0] + d[0], q[1] + d[1], q[2] + d[2], q[3] + d[3]] }) }
/// How a ball is thrown: where it leaves the hand (u), its speed (m/s), the angle (degrees, + to the bowler's left), the spin (-1 to 1, + bends to his left).
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Throw { pub from: f32, pub speed: f32, pub angle: f32, pub spin: f32 }
/// Something that is heard: when (seconds after the hand), how hard (0 to 1), what.
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Heard { Down, Gutter, Wood, Rear }
#[derive(Clone, Debug)] pub struct Shot { /** pictures of the ball, `RATE` a second, from the hand until it is gone */ pub ball: Vec<Place>, /** every pin that moved */ pub pins: [Vec<Place>; 10], /** pictures before the first one of the pins */ pub begins: usize, pub stood: [bool; 10], pub gutter: bool, pub heard: Vec<(f32, f32, Heard)>, /** when it reached the pins, when all is quiet */ pub at: f32, pub over: f32 }
pub const RATE: f32 = 90.0;
#[derive(Clone, Copy)] struct Body { c: P, q: Q, v: P, w: P, m: f32, i: [f32; 2], a: P, still: bool, out: bool }
impl Body {
    fn pin(foot: P) -> Body { Body { c: [foot[0], foot[1], foot[2] + MID], q: [0.0, 0.0, 0.0, 1.0], v: [0.0; 3], w: [0.0; 3], m: 1.0 / PIN_KG, i: [1.0 / I_ACROSS, 1.0 / I_ALONG], a: [0.0, 0.0, 1.0], still: true, out: false } }
    /// What a push of `j` does to its spin.
    #[inline] fn turned(&self, t: P) -> P { let k = dot(t, self.a); add(mul(t, self.i[0]), mul(self.a, k * (self.i[1] - self.i[0]))) }
    #[inline] fn at(&self, r: P) -> P { add(self.v, cross(self.w, r)) }
    #[inline] fn push(&mut self, j: P, r: P) { self.v = add(self.v, mul(j, self.m)); self.w = add(self.w, self.turned(cross(r, j))); }
    fn foot(&self) -> Place { Place { at: sub(self.c, mul(self.a, MID)), turn: self.q } }
    fn tilt(&self) -> f32 { self.a[2].clamp(-1.0, 1.0).acos() }
}
#[derive(Clone, Copy)] struct Touch { a: usize, b: usize, ra: P, rb: P, n: P, t: [P; 2], kn: f32, kt: [f32; 2], want: f32, mu: f32, jn: f32, jt: [f32; 2] }
const NONE: usize = 99;
fn sides(n: P) -> [P; 2] { let e = if n[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }; let a = cross(n, e); let a = mul(a, 1.0 / len(a).max(1e-9)); [a, cross(n, a)] }
struct Rack { b: [Body; 11], t: Vec<Touch>, hit: Vec<(f32, Heard)> }
impl Rack {
    fn touch(&mut self, a: usize, b: usize, p: P, n: P, deep: f32, e: f32, mu: f32, dt: f32, kind: Heard) {
        let ra = sub(p, self.b[a].c); let rb = if b == NONE { [0.0; 3] } else { sub(p, self.b[b].c) };
        let va = self.b[a].at(ra); let vb = if b == NONE { [0.0; 3] } else { self.b[b].at(rb) }; let vn = dot(sub(va, vb), n);
        let soft = |r: P, q: &Body, d: P| q.m + dot(cross(q.turned(cross(r, d)), r), d); let k = |d: P| { let mut s = soft(ra, &self.b[a], d); if b != NONE { s += soft(rb, &self.b[b], d); } 1.0 / s.max(1e-6) };
        let t = sides(n); let want = (if vn < -0.25 { -e * vn } else { 0.0 }).max(((deep - 0.0006) * 0.18 / dt).clamp(0.0, 0.9)) + if deep < 0.0 { deep / dt } else { 0.0 };
        if vn < -0.35 { self.hit.push((-vn, kind)); }
        self.t.push(Touch { a, b, ra, rb, n, t, kn: k(n), kt: [k(t[0]), k(t[1])], want, mu, jn: 0.0, jt: [0.0; 2] });
    }
    /// The floor under a point: lane, gutter, pit.
    fn floor(u: f32, y: f32) -> f32 { if y > EDGE { -PIT } else if u.abs() > WOOD { -DEEP } else { 0.0 } }
    fn step(&mut self, dt: f32) {
        self.t.clear();
        for i in 0..11 { if self.b[i].still || self.b[i].out { continue } self.b[i].v[2] -= G * dt; }
        // ball or pin against pin: the deepest beads, two of them when they lie along each other
        for j in 1..11 { if self.b[j].out { continue }
            for i in 0..j { if self.b[i].out || (self.b[i].still && self.b[j].still) { continue }
                let d = sub(self.b[j].c, self.b[i].c); let far = if i == 0 { BALL + 0.26 } else { 0.50 }; if dot(d, d) > far * far { continue }
                let mut best: [(f32, P, P); 2] = [(0.0015, [0.0; 3], [0.0; 3]); 2]; let bj = self.b[j]; let bi = self.b[i];
                for &(hj, rj) in &BEADS { let pj = add(bj.c, mul(bj.a, hj - MID)); let mut one = |pi: P, ri: f32| { let e = sub(pj, pi); let l = len(e).max(1e-6); let gap = l - ri - rj; if gap < best[0].0 || gap < best[1].0 { let n = mul(e, 1.0 / l); let x = (gap, n, add(pi, mul(n, ri + gap * 0.5))); if gap < best[0].0 { best[1] = best[0]; best[0] = x; } else { best[1] = x; } } };
                    if i == 0 { one(bi.c, BALL); } else { for &(hi, ri) in &BEADS { one(add(bi.c, mul(bi.a, hi - MID)), ri); } } }
                for (k, &(gap, n, p)) in best.iter().enumerate() { if gap >= 0.0015 || (i == 0 && k == 1) { continue }
                    let rel = dot(sub(self.b[j].at(sub(p, bj.c)), self.b[i].at(sub(p, bi.c))), n);
                    if (self.b[i].still || self.b[j].still) && rel > -0.03 { continue }
                    self.b[i].still = false; self.b[j].still = false; self.touch(j, i, p, n, -gap, if i == 0 { 0.62 } else { 0.56 }, if i == 0 { 0.12 } else { 0.18 }, dt, Heard::Wood); } } }
        // pins on the floor, in the gutters, at the walls
        for i in 1..11 { let b = self.b[i]; if b.still || b.out { continue }
            let foot = sub(b.c, mul(b.a, MID)); let flat = [-b.a[0] * b.a[2], -b.a[1] * b.a[2], 1.0 - b.a[2] * b.a[2]]; let l = len(flat); let dir = if l > 0.02 { mul(flat, -1.0 / l) } else { [0.0; 3] };
            let mut on = |p: P, s: &mut Self| { let f = Self::floor(p[0], p[1]); let deep = f - p[2]; if deep < -0.0015 { return } if deep > 0.035 && f == 0.0 && p[0].abs() > WOOD - 0.09 { let n = [p[0].signum(), 0.0, 0.0]; s.touch(i, NONE, p, n, 0.004, 0.2, 0.2, dt, Heard::Down); return } if deep > 0.035 && f == 0.0 && p[1] > EDGE - 0.12 { s.touch(i, NONE, p, [0.0, 1.0, 0.0], 0.004, 0.2, 0.2, dt, Heard::Down); return } s.touch(i, NONE, p, [0.0, 0.0, 1.0], deep, 0.38, 0.27, dt, Heard::Down); };
            if b.a[2] > 0.93 { let t = sides(b.a); for k in 0..8 { let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos(); on(add(foot, add(mul(t[0], c * RINGS[0].1), mul(t[1], s * RINGS[0].1))), self); } if l > 0.02 { for &(h, r) in &RINGS[1..2] { on(add(foot, add(mul(b.a, h), mul(dir, r))), self); } } }
            else { for &(h, r) in &RINGS { on(add(foot, add(mul(b.a, h), mul(dir, r))), self); } }
            for &(h, r) in &[BEADS[0], BEADS[2], BEADS[8]] { let p = add(b.c, mul(b.a, h - MID)); let wall = if p[1] > BAY { SIDE } else { LIP }; if p[0].abs() + r > wall - 0.0015 { let s = p[0].signum(); self.touch(i, NONE, [p[0] + s * r, p[1], p[2]], [-s, 0.0, 0.0], p[0].abs() + r - wall, 0.5, 0.2, dt, Heard::Down); } if p[1] + r > REAR - 0.0015 { self.touch(i, NONE, [p[0], p[1] + r, p[2]], [0.0, -1.0, 0.0], p[1] + r - REAR, 0.16, 0.35, dt, Heard::Rear); } }
        }
        // the ball
        let b = self.b[0]; if !b.out { let f = Self::floor(b.c[0], b.c[1]); let p = [b.c[0], b.c[1], b.c[2] - BALL]; if f - p[2] > -0.0015 { self.touch(0, NONE, p, [0.0, 0.0, 1.0], f - p[2], 0.12, 0.16, dt, Heard::Down); }
            let wall = if b.c[1] > BAY { SIDE } else { LIP }; if b.c[0].abs() + BALL > wall { let s = b.c[0].signum(); self.touch(0, NONE, [b.c[0] + s * BALL, b.c[1], b.c[2]], [-s, 0.0, 0.0], b.c[0].abs() + BALL - wall, 0.25, 0.1, dt, Heard::Down); }
            if b.c[1] + BALL > REAR { self.touch(0, NONE, [b.c[0], b.c[1] + BALL, b.c[2]], [0.0, -1.0, 0.0], b.c[1] + BALL - REAR, 0.10, 0.3, dt, Heard::Rear); } }
        let mut t = std::mem::take(&mut self.t);
        for _ in 0..12 { for k in t.iter_mut() {
            let rel = |s: &Self, k: &Touch| { let v = s.b[k.a].at(k.ra); if k.b == NONE { v } else { sub(v, s.b[k.b].at(k.rb)) } };
            let mut both = |s: &mut Self, j: P| { s.b[k.a].push(j, k.ra); if k.b != NONE { s.b[k.b].push(mul(j, -1.0), k.rb); } };
            let v = rel(self, k); let was = k.jn; k.jn = (was + (k.want - dot(v, k.n)) * k.kn).max(0.0); let dj = k.jn - was; if dj != 0.0 { both(self, mul(k.n, dj)); }
            let most = k.mu * k.jn; for e in 0..2 { let v = rel(self, k); let was = k.jt[e]; k.jt[e] = (was - dot(v, k.t[e]) * k.kt[e]).clamp(-most, most); let dj = k.jt[e] - was; if dj != 0.0 { let j = mul(k.t[e], dj); s_push(self, k, j); } }
        } }
        self.t = t;
        for b in self.b.iter_mut() { if b.still || b.out { continue }
            let w = len(b.w); if w > 90.0 { b.w = mul(b.w, 90.0 / w); } b.w = mul(b.w, 1.0 - 0.25 * dt);
            b.c = add(b.c, mul(b.v, dt)); b.q = spun(b.q, b.w, dt); b.a = carry(b.q, [0.0, 0.0, 1.0]); }
    }
}
fn s_push(s: &mut Rack, k: &Touch, j: P) { s.b[k.a].push(j, k.ra); if k.b != NONE { s.b[k.b].push(mul(j, -1.0), k.rb); } }
/// Oil on the first two thirds, dry wood before the pins.
fn grip(y: f32) -> f32 { 0.045 + 0.175 * ((y - 11.5) / 3.0).clamp(0.0, 1.0) }
/// The whole shot at the pins that still stand.
pub fn roll(t: Throw, standing: [bool; 10]) -> Shot {
    let a = t.angle.to_radians(); let dt = 1.0 / 960.0; let mut b = Body { c: [t.from, 0.06, BALL + 0.14], q: [0.0, 0.0, 0.0, 1.0], v: [t.speed * a.sin(), t.speed * a.cos(), -0.9], w: [0.0; 3], m: 1.0 / BALL_KG, i: [2.5 / (BALL_KG * BALL * BALL); 2], a: [0.0, 0.0, 1.0], still: false, out: false };
    // it leaves the hand half rolling, and turning sideways as he wanted
    b.w = [-0.45 * t.speed / BALL, t.spin * 24.0, t.spin * 6.0];
    let mut out = Shot { ball: vec![], pins: Default::default(), begins: 0, stood: standing, gutter: false, heard: vec![], at: 0.0, over: 0.0 }; let (mut now, mut next) = (0.0f32, 0.0f32); let mut landed = false;
    let mut shown = |now: f32, b: &Body, out: &mut Shot| while next <= now { out.ball.push(Place { at: b.c, turn: b.q }); next += 1.0 / RATE; };
    // down the lane
    let far = HEAD_PIN - BALL - 0.12;
    while b.c[1] < far && now < 14.0 {
        shown(now, &b, &mut out); let deep = if out.gutter { -DEEP } else { 0.0 };
        if b.c[2] > deep + BALL + 1e-4 { b.v[2] -= G * dt; } if b.c[2] + b.v[2] * dt < deep + BALL { if b.v[2] < -0.2 { if !landed { out.heard.push((now, (-b.v[2] / 2.0).min(1.0), Heard::Down)); landed = true; } b.v[2] *= -0.15; } else { b.v[2] = 0.0; } b.c[2] = deep + BALL; }
        if b.c[2] < deep + BALL + 2e-3 { let r = [0.0, 0.0, -BALL]; let s = b.at(r); let s = [s[0], s[1], 0.0]; let l = len(s); let mu = if out.gutter { 0.12 } else { grip(b.c[1]) }; if l > 1e-3 { let most = l / (3.5 * b.m); let j = (mu * G * dt / b.m).min(most); b.push(mul(s, -j / l), r); } b.v[0] *= 1.0 - 0.012 * dt; b.v[1] *= 1.0 - 0.012 * dt; }
        b.c = add(b.c, mul(b.v, dt)); b.q = spun(b.q, b.w, dt);
        if !out.gutter && b.c[0].abs() > WOOD { out.gutter = true; out.heard.push((now, 0.8, Heard::Gutter)); b.v[2] = b.v[2].min(-0.3); }
        if out.gutter { let s = b.c[0].signum(); let to = GUTTER * s; let off = b.c[0] - to; if off * s > 0.009 { b.c[0] = to + 0.009 * s; b.v[0] *= -0.2; b.w[1] *= 0.5; } else if off * s < -0.009 && b.c[2] < BALL - 0.05 { b.c[0] = to - 0.009 * s; b.v[0] *= -0.2; } else { b.v[0] += (-off * 60.0 - b.v[0] * 4.0) * dt; } b.w[2] *= 1.0 - dt; }
        now += dt;
    }
    out.at = now; let mut r = Rack { b: [b; 11], t: Vec::with_capacity(160), hit: vec![] };
    for i in 0..10 { r.b[i + 1] = Body::pin([SPOTS[i][0], HEAD_PIN + SPOTS[i][1], 0.0]); r.b[i + 1].out = !standing[i]; }
    out.begins = out.ball.len(); let mut quiet = 0.0; let mut last = [-1.0f32; 4]; let mut pins: [Vec<Place>; 10] = Default::default(); let mut gone = false;
    while now - out.at < 7.5 {
        while next <= now { if !gone { out.ball.push(Place { at: r.b[0].c, turn: r.b[0].q }); } for i in 0..10 { if !r.b[i + 1].out { pins[i].push(r.b[i + 1].foot()); } } next += 1.0 / RATE; }
        if out.gutter && r.b[0].c[1] < EDGE { let s = r.b[0].c[0].signum(); r.b[0].c[0] = GUTTER * s; r.b[0].v[0] = 0.0; r.b[0].c[2] = BALL - DEEP; r.b[0].v[2] = 0.0; }
        r.hit.clear(); r.step(dt); now += dt;
        for &(v, k) in &r.hit { let i = k as usize; let hold = [0.09, 0.09, 0.035, 0.12][i]; if now - last[i] > hold { last[i] = now; out.heard.push((now, (v / if k == Heard::Wood { 6.0 } else { 5.0 }).min(1.0), k)); } }
        // the ball rolls through under the curtain and is gone; so do pins that lie at the very back
        if !gone && r.b[0].c[1] > REAR - 0.19 && now - out.at > 0.25 { let lost = r.b[0].v[1] < 1.2 || now - out.at > 1.2; if lost { gone = true; r.b[0].out = true; } }
        let mut most: f32 = 0.0; for i in 1..11 { let b = &r.b[i]; if !b.still && !b.out { most = most.max(len(b.v)).max(len(b.w) * 0.10); } }
        for i in 1..11 { let b = &mut r.b[i]; if !b.still && !b.out && b.a[2] > 0.9995 && len(b.v) < 0.012 && len(b.w) < 0.12 && b.c[2] - MID < 0.004 { b.v = [0.0; 3]; b.w = [0.0; 3]; b.still = true; } }
        if most < 0.05 && gone { quiet += dt; if quiet > 0.35 { break } } else { quiet = 0.0; }
    }
    for i in 0..10 { if !standing[i] { continue } let b = &r.b[i + 1]; let f = b.foot(); out.stood[i] = b.tilt() < 0.12 && f.at[2].abs() < 0.02 && f.at[0].abs() < WOOD && f.at[1] < EDGE; if pins[i].iter().any(|p| len(sub(p.at, pins[i][0].at)) > 5e-4 || (p.turn[3].abs() < 0.99999)) { out.pins[i] = std::mem::take(&mut pins[i]); } }
    out.over = now; out
}
/// Where a ball would go, a point every 0.45 m: for the dots on the wood.
pub fn path(t: Throw) -> Vec<[f32; 2]> { let s = roll(t, [false; 10]); let mut v = vec![]; let mut next = 0.45; for p in &s.ball { if p.at[1] >= next { v.push([p.at[0], p.at[1]]); next += 0.45; } } v }
/// Where it is `t` seconds after the hand; None: gone, or not begun.
pub fn when(l: &[Place], t: f32) -> Option<Place> { if t < 0.0 || l.is_empty() { return None } let x = t * RATE; let i = x as usize; if i + 1 >= l.len() { return if x < l.len() as f32 + 0.5 { l.last().copied() } else { None } } let k = x - i as f32; let (a, b) = (l[i], l[i + 1]); let d = a.turn.iter().zip(&b.turn).map(|(x, y)| x * y).sum::<f32>(); let s = if d < 0.0 { -k } else { k }; Some(Place { at: add(a.at, mul(sub(b.at, a.at), k)), turn: unit(std::array::from_fn(|c| a.turn[c] * (1.0 - k) + b.turn[c] * s)) }) }
#[cfg(test)] mod tests { use super::*;
    fn down(s: &Shot, was: [bool; 10]) -> usize { (0..10).filter(|&i| was[i] && !s.stood[i]).count() }
    #[test] fn nothing_flies_apart() { for k in 0..60 { let s = roll(Throw { from: -0.2 + 0.0067 * k as f32, speed: 6.5 + (k % 5) as f32 * 0.6, angle: ((k * 7) % 11) as f32 * 0.12 - 0.6, spin: ((k * 5) % 9) as f32 / 4.0 - 1.0 }, [true; 10]);
        for l in &s.pins { for w in l.windows(2) { let v = len(sub(w[1].at, w[0].at)) * RATE; assert!(v < 22.0, "{k}: {v}"); } for p in l { assert!(p.at.iter().all(|x| x.is_finite()) && p.at[0].abs() < 0.9 && p.at[1] > 15.0 && p.at[1] < 20.1 && p.at[2] > -0.35 && p.at[2] < 2.2, "{k}: {p:?}"); } } assert!(s.over < 12.0); } }
    #[test] fn the_gutter() { let s = roll(Throw { from: 0.3, speed: 6.0, angle: 3.0, spin: 0.0 }, [true; 10]); assert!(s.gutter); assert_eq!(down(&s, [true; 10]), 0); assert!(s.heard.iter().any(|h| h.2 == Heard::Gutter)); assert!(s.pins.iter().all(|l| l.is_empty())); }
    #[test] fn pins_that_are_not_there() { let mut up = [false; 10]; up[9] = true; let s = roll(Throw { from: 0.0, speed: 7.5, angle: 0.0, spin: 0.0 }, up); assert_eq!(s.stood, up); }
    #[test] fn the_pocket_strikes_more_than_the_middle() { let n = 24; let share = |from: f32, angle: f32, spin: f32| (0..n).filter(|&k| { let j = (k as f32 / n as f32 - 0.5) * 0.05; let s = roll(Throw { from: from + j, speed: 7.6 + (k % 7) as f32 * 0.09, angle, spin }, [true; 10]); down(&s, [true; 10]) == 10 }).count() as f32 / n as f32;
        // a right-hander's hook: out to the right, back into the 1-3 pocket
        let mut best = (0.0, 0.0, 0.0); for a in 0..5 { for f in 0..3 { let (from, angle) = (-0.05 - 0.10 * f as f32, -1.28 + 0.36 * a as f32); let s = share(from, angle, 0.75); if s > best.0 { best = (s, from, angle); } } } let middle = share(0.0, 0.0, 0.0); eprintln!("hook {best:?} middle {middle}"); assert!(best.0 > 0.35 && best.0 > middle); }
    #[test] fn quick() { let t = std::time::Instant::now(); for k in 0..20 { roll(Throw { from: k as f32 * 0.01, speed: 7.5, angle: 0.0, spin: 0.3 }, [true; 10]); } eprintln!("{:.1} ms a shot", t.elapsed().as_secs_f32() * 50.0); }
}

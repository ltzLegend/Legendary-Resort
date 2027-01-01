//! Hands on the controls: a figure in a still pose, bent joint by joint so that its hands, feet and eyes go where a game wants them. Worked out from one reading of the skeleton, so that
//! nothing has to be read back while it moves. Metres and degrees; the figure's own frame: x to its right, y ahead, z up from the floor, 0 where it stands. No game in here.
pub type P = [f32; 3];
/// The three axes of a joint, as columns.
pub type M = [P; 3];
pub const ONE: M = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub fn dot(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: P, k: f32) -> P { [a[0] * k, a[1] * k, a[2] * k] }
pub fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn len(a: P) -> f32 { dot(a, a).sqrt() }
pub fn norm(a: P) -> P { mul(a, 1.0 / len(a).max(1e-6)) }
pub fn mixp(a: P, b: P, k: f32) -> P { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
pub fn by(m: &M, v: P) -> P { std::array::from_fn(|i| m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2]) }
pub fn seen(m: &M, v: P) -> P { [dot(m[0], v), dot(m[1], v), dot(m[2], v)] }
pub fn both(a: &M, b: &M) -> M { [by(a, b[0]), by(a, b[1]), by(a, b[2])] }
pub fn within(a: &M, b: &M) -> M { [seen(a, b[0]), seen(a, b[1]), seen(a, b[2])] }
pub fn about(axis: usize, deg: f32) -> M { let (s, c) = deg.to_radians().sin_cos(); match axis { 0 => [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]], 1 => [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]], _ => [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]] } }
/// The game's three angles for a turn on top of an animation: about X, then the turned Y, then the turned Z.
pub fn angles(m: &M) -> P { let y = m[2][0].clamp(-1.0, 1.0).asin(); [(-m[2][1]).atan2(m[2][2]).to_degrees(), y.to_degrees(), (-m[1][0]).atan2(m[0][0]).to_degrees()] }
/// The shortest turn that brings direction `a` onto `b`.
pub fn onto(a: P, b: P) -> M {
    let (a, b) = (norm(a), norm(b)); let v = cross(a, b); let c = dot(a, b);
    if c < -0.9999 { let e = if a[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }; let k = norm(cross(a, e)); return std::array::from_fn(|i| { let q = ONE[i]; sub(mul(k, 2.0 * dot(k, q)), q) }) }
    let k = 1.0 / (1.0 + c); std::array::from_fn(|i| { let q = ONE[i]; add(add(mul(q, c), cross(v, q)), mul(v, k * dot(v, q))) })
}
/// How far a turn turns, and the same turn by a part of it.
pub fn size(m: &M) -> f32 { ((m[0][0] + m[1][1] + m[2][2] - 1.0) * 0.5).clamp(-1.0, 1.0).acos().to_degrees() }
pub fn part(m: &M, k: f32) -> M { let a = size(m); if a < 0.05 { return *m } let ax = [m[1][2] - m[2][1], m[2][0] - m[0][2], m[0][1] - m[1][0]]; if len(ax) < 1e-4 { return *m } let u = norm(ax); let (s, c) = (a * k).to_radians().sin_cos(); std::array::from_fn(|i| { let q = ONE[i]; add(add(mul(q, c), mul(cross(u, q), s)), mul(u, dot(u, q) * (1.0 - c))) }) }
/// The joints that are turned. A limb's children follow it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum J { Hips, S0, S1, S2, S3, Neck, Head, RCol, RArm, RFore, RHand, LCol, LArm, LFore, LHand, RThigh, RCalf, RFoot, LThigh, LCalf, LFoot }
use J::*;
pub const CALLED: [&str; 21] = ["SKEL_Pelvis", "SKEL_Spine0", "SKEL_Spine1", "SKEL_Spine2", "SKEL_Spine3", "SKEL_Neck1", "SKEL_Head", "SKEL_R_Clavicle", "SKEL_R_UpperArm", "SKEL_R_Forearm", "SKEL_R_Hand", "SKEL_L_Clavicle", "SKEL_L_UpperArm", "SKEL_L_Forearm", "SKEL_L_Hand", "SKEL_R_Thigh", "SKEL_R_Calf", "SKEL_R_Foot", "SKEL_L_Thigh", "SKEL_L_Calf", "SKEL_L_Foot"];
/// Whose child each one is here (the pelvis carries the legs, the spine hangs beside it on the root).
const OF: [usize; 21] = [99, 99, 1, 2, 3, 4, 5, 4, 7, 8, 9, 4, 11, 12, 13, 0, 15, 16, 0, 18, 19];
/// The still pose: every joint's place and axes in the figure's own frame.
#[derive(Clone, Debug, PartialEq)] pub struct Rest { pub at: [P; 21], pub ax: [M; 21] }
/// Where a hand goes: the middle of its palm, the way the palm looks, the way the fingers point.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Hand { pub at: P, pub palm: P, pub fingers: P }
/// What a figure does at one moment. What is not named stays as the still pose has it.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Act { /** the whole figure is moved by so much */ pub hips: P, /** the back: forward, to its right, turned to its left */ pub lean: f32, pub side: f32, pub twist: f32, /** the eyes: to its left, down; None: with the back */ pub eyes: Option<[f32; 2]>, pub right: Option<Hand>, pub left: Option<Hand>, /** ankles and how far the toes are down; None: they hang as they did */ pub feet: Option<[(P, f32); 2]> }
pub const STILL: Act = Act { hips: [0.0; 3], lean: 0.0, side: 0.0, twist: 0.0, eyes: None, right: None, left: None, feet: None };
/// Two bones to a place: the turned directions of the upper and the lower one, bent toward `pole`.
fn two(root: P, a: f32, b: f32, to: P, pole: P) -> (P, P) { let d = sub(to, root); let l = len(d).clamp((a - b).abs() + 0.02, (a + b) * 0.997); let e = norm(d); let q = norm(sub(pole, mul(e, dot(pole, e)))); let c = ((a * a + l * l - b * b) / (2.0 * a * l)).clamp(-1.0, 1.0); let s = (1.0 - c * c).sqrt(); let knee = add(mul(e, c * a), mul(q, s * a)); (norm(knee), norm(sub(mul(e, l), knee))) }
/// From the wrist to the middle of the palm along the fingers, and from the bones to the skin.
pub const PALM: f32 = 0.088; pub const SKIN: f32 = 0.022;
/// The turns on top of the still pose, one for every joint; None: leave it alone.
pub fn turns(r: &Rest, p: &Act) -> [Option<P>; 21] {
    let mut ax = r.ax; let mut at = r.at; let mut own: [Option<M>; 21] = [None; 21]; let ix = |j: J| j as usize;
    let free = |i: usize, ax: &[M; 21], at: &[P; 21]| { let o = OF[i]; if o == 99 { (r.ax[i], add(r.at[i], p.hips)) } else { (both(&ax[o], &within(&r.ax[o], &r.ax[i])), add(at[o], by(&ax[o], seen(&r.ax[o], sub(r.at[i], r.at[o]))))) } };
    let set = |i: usize, want: Option<M>, ax: &mut [M; 21], at: &mut [P; 21], own: &mut [Option<M>; 21]| { let (fr, pl) = free(i, ax, at); at[i] = pl; match want { Some(w) => { own[i] = Some(within(&fr, &w)); ax[i] = w; } None => ax[i] = fr } };
    let bent = p.lean != 0.0 || p.side != 0.0 || p.twist != 0.0; let turn = |share: f32| both(&both(&about(2, p.twist * share), &about(0, -p.lean * share)), &about(1, p.side * share));
    set(0, None, &mut ax, &mut at, &mut own); for (n, k) in [(1, 0.22), (2, 0.48), (3, 0.76), (4, 1.0)] { set(n, bent.then(|| both(&turn(k), &r.ax[n])), &mut ax, &mut at, &mut own); }
    match p.eyes { Some([l, d]) => { let half = both(&about(2, (p.twist + l) * 0.5), &about(0, -(p.lean + d) * 0.5)); set(5, Some(both(&half, &r.ax[5])), &mut ax, &mut at, &mut own); set(6, Some(both(&both(&about(2, l), &about(0, -d)), &r.ax[6])), &mut ax, &mut at, &mut own); } None => { set(5, None, &mut ax, &mut at, &mut own); set(6, None, &mut ax, &mut at, &mut own); } }
    for (col, arm, fore, hand, s, want) in [(RCol, RArm, RFore, RHand, 1.0f32, p.right), (LCol, LArm, LFore, LHand, -1.0, p.left)] {
        let (c, a, f, h) = (ix(col), ix(arm), ix(fore), ix(hand)); let Some(w) = want else { for i in [c, a, f, h] { set(i, None, &mut ax, &mut at, &mut own); } continue };
        let fingers = norm(w.fingers); let palm = norm(sub(w.palm, mul(fingers, dot(w.palm, fingers)))); let wrist = sub(sub(w.at, mul(fingers, PALM)), mul(palm, SKIN));
        // the shoulder goes a little with the hand
        let (fr, pl) = free(c, &ax, &at); let root0 = add(pl, by(&fr, seen(&r.ax[c], sub(r.at[a], r.at[c])))); let d = sub(wrist, root0); let l = len(d); let d = norm(d); let far = ((l - 0.40) / 0.16).clamp(0.0, 1.0);
        set(c, Some(both(&both(&about(2, s * (3.0 + 11.0 * far) * d[1]), &about(1, -s * (3.0 + 9.0 * far) * d[2].max(0.0))), &fr)), &mut ax, &mut at, &mut own);
        let root = free(a, &ax, &at).1; let (la, lf) = (len(sub(r.at[f], r.at[a])), len(sub(r.at[h], r.at[f])));
        let (u, v) = two(root, la, lf, wrist, [s * 0.55, -0.45, -0.75]); let was = |i: usize, j: usize, ax: &[M; 21], at: &[P; 21]| { let fr = free(i, ax, at).0; (fr, by(&fr, seen(&r.ax[i], sub(r.at[j], r.at[i])))) };
        let (fr, al) = was(a, f, &ax, &at); set(a, Some(both(&onto(al, u), &fr)), &mut ax, &mut at, &mut own);
        // half of the hand's turn about its own length is done by the forearm
        let (fr, al) = was(f, h, &ax, &at); let straight = both(&onto(al, v), &fr); let along = norm(sub(r.at[h], r.at[f])); let inward = norm(sub([-s, 0.0, 0.0], mul(along, -s * along[0])));
        let frame = |x: P, y: P| -> M { [x, y, cross(x, y)] }; let mine = frame(along, inward); let want_h = both(&frame(fingers, palm), &[[mine[0][0], mine[1][0], mine[2][0]], [mine[0][1], mine[1][1], mine[2][1]], [mine[0][2], mine[1][2], mine[2][2]]]); let want_h = both(&want_h, &r.ax[h]);
        let hand0 = both(&straight, &within(&r.ax[f], &r.ax[h])); let there = by(&both(&want_h, &[[hand0[0][0], hand0[1][0], hand0[2][0]], [hand0[0][1], hand0[1][1], hand0[2][1]], [hand0[0][2], hand0[1][2], hand0[2][2]]]), by(&both(&straight, &[[r.ax[f][0][0], r.ax[f][1][0], r.ax[f][2][0]], [r.ax[f][0][1], r.ax[f][1][1], r.ax[f][2][1]], [r.ax[f][0][2], r.ax[f][1][2], r.ax[f][2][2]]]), inward));
        let now = by(&both(&straight, &[[r.ax[f][0][0], r.ax[f][1][0], r.ax[f][2][0]], [r.ax[f][0][1], r.ax[f][1][1], r.ax[f][2][1]], [r.ax[f][0][2], r.ax[f][1][2], r.ax[f][2][2]]]), inward); let flat = |x: P| norm(sub(x, mul(v, dot(x, v)))); let (n0, n1) = (flat(now), flat(there)); let roll = dot(cross(n0, n1), v).atan2(dot(n0, n1)).to_degrees().clamp(-120.0, 120.0) * 0.55;
        let spin: M = { let (sn, cs) = roll.to_radians().sin_cos(); std::array::from_fn(|i| { let q = ONE[i]; add(add(mul(q, cs), mul(cross(v, q), sn)), mul(v, dot(v, q) * (1.0 - cs))) }) }; set(f, Some(both(&spin, &straight)), &mut ax, &mut at, &mut own);
        // no wrist bends further than this
        let fr = free(h, &ax, &at).0; let turn = within(&fr, &want_h); let q = size(&turn); let turn = if q > 74.0 { part(&turn, 74.0 / q) } else { turn }; set(h, Some(both(&fr, &turn)), &mut ax, &mut at, &mut own);
    }
    for (th, ca, fo, n) in [(RThigh, RCalf, RFoot, 0usize), (LThigh, LCalf, LFoot, 1)] {
        let (t, c, f) = (ix(th), ix(ca), ix(fo)); let Some(q) = p.feet else { for i in [t, c, f] { set(i, None, &mut ax, &mut at, &mut own); } continue }; let (ankle, toe) = q[n]; let root = free(t, &ax, &at).1; let (la, lc) = (len(sub(r.at[c], r.at[t])), len(sub(r.at[f], r.at[c]))); let (u, v) = two(root, la, lc, ankle, [if n == 0 { 0.10 } else { -0.10 }, 1.0, 0.35]);
        let was = |i: usize, j: usize, ax: &[M; 21], at: &[P; 21]| { let fr = free(i, ax, at).0; (fr, by(&fr, seen(&r.ax[i], sub(r.at[j], r.at[i])))) }; let (fr, al) = was(t, c, &ax, &at); set(t, Some(both(&onto(al, u), &fr)), &mut ax, &mut at, &mut own); let (fr, al) = was(c, f, &ax, &at); set(c, Some(both(&onto(al, v), &fr)), &mut ax, &mut at, &mut own); set(f, Some(both(&about(0, -toe), &r.ax[f])), &mut ax, &mut at, &mut own);
    }
    std::array::from_fn(|i| own[i].map(|m| angles(&m)))
}
/// Every joint's place for a set of turns, the way the game puts them on: for the tests.
pub fn built(r: &Rest, t: &[Option<P>; 21], moved: P) -> ([P; 21], [M; 21]) { let mut ax = r.ax; let mut at = r.at; for i in 0..21 { let a = t[i].unwrap_or([0.0; 3]); let o = OF[i]; let turn = both(&both(&about(0, a[0]), &about(1, a[1])), &about(2, a[2])); let (free, place) = if o == 99 { (r.ax[i], add(r.at[i], moved)) } else { (both(&ax[o], &within(&r.ax[o], &r.ax[i])), add(at[o], by(&ax[o], seen(&r.ax[o], sub(r.at[i], r.at[o]))))) }; at[i] = place; ax[i] = both(&free, &turn); } (at, ax) }
#[cfg(test)] pub mod tests { use super::*;
    /// A man of 1.80 m with his arms down, every joint along its bone.
    pub fn man() -> Rest { let at: [P; 21] = [[0.0, 0.0, 0.96], [0.0, 0.0, 1.00], [0.0, -0.01, 1.09], [0.0, -0.015, 1.19], [0.0, -0.01, 1.31], [0.0, -0.01, 1.51], [0.0, 0.01, 1.60], [0.03, 0.0, 1.46], [0.185, -0.02, 1.445], [0.215, -0.03, 1.17], [0.225, 0.02, 0.92], [-0.03, 0.0, 1.46], [-0.185, -0.02, 1.445], [-0.215, -0.03, 1.17], [-0.225, 0.02, 0.92], [0.095, 0.0, 0.93], [0.10, 0.01, 0.50], [0.105, 0.0, 0.085], [-0.095, 0.0, 0.93], [-0.10, 0.01, 0.50], [-0.105, 0.0, 0.085]]; let next = [1usize, 2, 3, 4, 5, 6, 6, 8, 9, 10, 10, 12, 13, 14, 14, 16, 17, 17, 19, 20, 20];
        let ax = std::array::from_fn(|i| { let d = if next[i] == i { [0.0, 0.0, if i == 6 { 1.0 } else { -1.0 }] } else { norm(sub(at[next[i]], at[i])) }; let y = norm(cross([1.0, 0.1, 0.0], d)); [d, y, cross(d, y)] }); Rest { at, ax } }
    #[test] fn the_hands_are_where_they_should_be() { let r = man(); for (at, palm, fingers) in [([0.30, 0.42, 1.00], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]), ([0.38, 0.35, 0.95], [-1.0, 0.0, 0.0], [0.0, 1.0, -0.2]), ([0.10, 0.48, 1.10], [0.0, 0.3, -1.0], [0.0, 1.0, 0.2]), ([0.2, 0.40, 1.25], [0.0, 1.0, 0.0], [0.0, 0.2, 1.0])] {
        let m = |p: P| [-p[0], p[1], p[2]]; let a = Act { lean: 14.0, eyes: Some([0.0, 25.0]), right: Some(Hand { at, palm, fingers }), left: Some(Hand { at: m(at), palm: m(palm), fingers: m(fingers) }), ..STILL }; let t = turns(&r, &a); let (p, ax) = built(&r, &t, [0.0; 3]);
        for (h, f, s, q) in [(RHand as usize, RFore as usize, 1.0f32, a.right.unwrap()), (LHand as usize, LFore as usize, -1.0, a.left.unwrap())] { let along = norm(sub(r.at[h], r.at[f])); let inward = norm(sub([-s, 0.0, 0.0], mul(along, -s * along[0]))); let go = |v: P| by(&ax[h], seen(&r.ax[h], v)); let (fi, pa) = (go(along), go(inward)); let mid = add(add(p[h], mul(fi, PALM)), mul(pa, SKIN)); let off = len(sub(mid, q.at)); assert!(off < 0.075, "{at:?}: {off} m beside, {mid:?}"); assert!(dot(fi, norm(q.fingers)) > 0.62 && dot(pa, norm(q.palm)) > 0.55, "{at:?}: fingers {fi:?} palm {pa:?}"); }
        // both sides alike
        for (a, b) in [(8usize, 12usize), (9, 13), (10, 14)] { assert!(len(sub(p[a], m(p[b]))) < 2e-3, "{:?} {:?}", p[a], p[b]); } } }
    #[test] fn eyes_and_feet() { let r = man(); let a = Act { hips: [0.0, 0.05, -0.12], lean: 20.0, eyes: Some([15.0, 30.0]), feet: Some([([0.12, 0.10, 0.09], 0.0), ([-0.12, -0.05, 0.09], 10.0)]), ..STILL }; let t = turns(&r, &a); let (p, ax) = built(&r, &t, a.hips); assert!(len(sub(p[17], [0.12, 0.10, 0.09])) < 0.02 && len(sub(p[20], [-0.12, -0.05, 0.09])) < 0.02, "{:?} {:?}", p[17], p[20]); let ahead = by(&ax[6], seen(&r.ax[6], [0.0, 1.0, 0.0])); assert!((ahead[2].asin().to_degrees() + 30.0).abs() < 1.0 && ahead[0] < -0.1, "{ahead:?}"); }
    #[test] fn a_still_figure_is_left_alone() { let r = man(); assert!(turns(&r, &STILL).iter().all(|t| t.is_none())); }
    #[test] fn half_a_turn() { let m = both(&about(2, 40.0), &about(0, 25.0)); let h = part(&m, 0.5); let q = both(&h, &h); for i in 0..3 { assert!(len(sub(q[i], m[i])) < 1e-3); } }
}

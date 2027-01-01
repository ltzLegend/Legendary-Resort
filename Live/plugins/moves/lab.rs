// The bench for clips: LegendaryLab78.txt in the mods folder, read when it changes and only in a watched test. One command a line:
// put X D Z LOOK · clip FOLDER NAME FLAGS IN OUT [FROM] [PACE] · freeze 0|1 · solid 0|1 · wait MS · clear · bones · say TEXT
use super::*;
const SCRIPT: u64 = 0xA30F4C78C1697E9D; const RANK: u64 = 0xD6FBF21F5B371DC1; const RANK_SET: u64 = 0xA2B82B1AA25ED1FD;
#[derive(Default)] pub struct Lab { was: String, /** a thing tied to his hand for a trial */ tied: Vec<Id>, at: Option<Instant>, /** a place to use, by its name */ pub start: Option<String>, pub stop: bool, pub faster: i32, /** L held for a trial, until then */ pub grip: Option<Instant> }
/// A folder or a clip by its name, or by its number: #7921176B.
fn named(s: &str) -> u64 { s.strip_prefix('#').and_then(|h| u64::from_str_radix(h, 16).ok()).unwrap_or_else(|| joaat(s)) }
fn nap(ms: u32) { let t = Instant::now(); while t.elapsed().as_millis() < ms as u128 && !STOP.load(Acquire) { unsafe { scriptWait(0) } } }
/// How far feet, a hand and the hips travel in that time, along x, d and up.
fn reach(e: Id, ms: u32) -> [V; 4] {
    let mut lo = [[f32::MAX; 3]; 4]; let mut hi = [[f32::MIN; 3]; 4]; let t = Instant::now();
    while t.elapsed().as_millis() < ms as u128 && !STOP.load(Acquire) { unsafe { scriptWait(0) } for (i, b) in ["SKEL_L_Foot", "SKEL_R_Foot", "SKEL_L_Hand", "SKEL_Pelvis"].iter().enumerate() { if let Some(p) = bone(e, b) { for k in 0..3 { lo[i][k] = lo[i][k].min(p[k]); hi[i][k] = hi[i][k].max(p[k]); } } } }
    let mut o = [[0.0; 3]; 4]; for i in 0..4 { for k in 0..3 { o[i][k] = hi[i][k] - lo[i][k]; } } o
}
/// The joints whose whole position is read at every moment of a swing, and those whose place alone is.
const FRAMES: [&str; 8] = ["SKEL_L_Hand", "SKEL_R_Hand", "PH_L_Hand", "PH_R_Hand", "IK_L_Hand", "IK_R_Hand", "SKEL_L_Forearm", "SKEL_R_Forearm"];
const POINTS: [&str; 40] = ["SKEL_L_Finger00", "SKEL_L_Finger01", "SKEL_L_Finger02", "SKEL_L_Finger10", "SKEL_L_Finger11", "SKEL_L_Finger12", "SKEL_L_Finger20", "SKEL_L_Finger21", "SKEL_L_Finger22", "SKEL_L_Finger30", "SKEL_L_Finger31", "SKEL_L_Finger32", "SKEL_L_Finger40", "SKEL_L_Finger41", "SKEL_L_Finger42",
    "SKEL_R_Finger00", "SKEL_R_Finger01", "SKEL_R_Finger02", "SKEL_R_Finger10", "SKEL_R_Finger11", "SKEL_R_Finger12", "SKEL_R_Finger20", "SKEL_R_Finger21", "SKEL_R_Finger22", "SKEL_R_Finger30", "SKEL_R_Finger31", "SKEL_R_Finger32", "SKEL_R_Finger40", "SKEL_R_Finger41", "SKEL_R_Finger42",
    "SKEL_L_Foot", "SKEL_R_Foot", "SKEL_L_Toe0", "SKEL_R_Toe0", "SKEL_Head", "SKEL_Spine3", "SKEL_L_UpperArm", "SKEL_R_UpperArm", "SKEL_L_Clavicle", "SKEL_R_Clavicle"];
/// A joint's number as the game counts it by name.
fn tag(n: &str) -> i32 { let mut h = 0u32; for b in n.bytes() { h = (h << 4).wrapping_add(b.to_ascii_uppercase() as u32); let g = h & 0xF000_0000; if g != 0 { h ^= g >> 24; } h &= !g; } (h % 0xFE8F + 0x170) as i32 }
/// Where he stands in the world, and the ways to his right and ahead of him.
fn stands(e: Id) -> (V, V, V) { let p = |r: [u64; 2]| { let q: Point = unsafe { std::mem::transmute(r) }; [q.x, q.y, q.z] }; let at = raw(COORDS, &[e.0, e.1, 0]).map(p).unwrap_or_default(); let nose = raw(0x4F1ED7B7E7660CD7, &[e.0, e.1, xy([0.0, 1.0, 0.0]), f(0.0)]).map(p).unwrap_or_default(); let a = [nose[0] - at[0], nose[1] - at[1], 0.0]; let l = a[0].hypot(a[1]).max(1e-6); let a = [a[0] / l, a[1] / l, 0.0]; (at, [a[1], -a[0], 0.0], a) }
/// A point of the world as he has it: to his right, ahead of him, above his middle.
fn own(p: V, at: V, right: V, ahead: V) -> V { let d = [p[0] - at[0], p[1] - at[1], p[2] - at[2]]; [d[0] * right[0] + d[1] * right[1], d[0] * ahead[0] + d[1] * ahead[1], d[2]] }
/// A joint: its place, and the points a metre along its own x and y.
fn joint(e: Id, tag: i32, at: V, right: V, ahead: V) -> [V; 3] { [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].map(|o| raw(0xBF1794B1E83F8039, &[e.0, e.1, tag as u32 as u64, xy(o), f(o[2])]).map(|r| { let q: Point = unsafe { std::mem::transmute(r) }; own([q.x, q.y, q.z], at, right, ahead) }).unwrap_or_default()) }
/// A tied thing likewise.
fn thing(o: Id, at: V, right: V, ahead: V) -> [V; 3] { [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].map(|v| raw(0x4F1ED7B7E7660CD7, &[o.0, o.1, xy(v), f(v[2])]).map(|r| { let q: Point = unsafe { std::mem::transmute(r) }; own([q.x, q.y, q.z], at, right, ahead) }).unwrap_or_default()) }
/// A clip held still at one moment of it. The same clip asked for again while it runs is dropped by the game (seen 29 Dec 2026), so it is ended first.
fn held(e: Id, d: u64, c: u64, moment: f32, pictures: u32) -> bool {
    let t = Instant::now(); while !clip::ready(d) && t.elapsed().as_millis() < 3000 && !STOP.load(Acquire) { unsafe { scriptWait(0) } }
    if clip::playing(e, d, c) { clip::end(e, d, c, 0.0); let t = Instant::now(); while clip::playing(e, d, c) && t.elapsed().as_millis() < 500 && !STOP.load(Acquire) { unsafe { scriptWait(0) } } }
    clip::play(e, d, c, clip::How { flags: clip::HOLD, upper: false, into: 0.0, out: 0.0, from: moment, pace: 0.0, ms: -1 });
    let t = Instant::now(); while !clip::playing(e, d, c) && t.elapsed().as_millis() < 700 && !STOP.load(Acquire) { unsafe { scriptWait(0) } }
    for _ in 0..pictures { unsafe { scriptWait(0) } } clip::playing(e, d, c)
}
impl Lab {
    pub fn step(&mut self, e: Id) {
        if self.at.is_some_and(|a| a.elapsed().as_millis() < 300) { return } self.at = Some(Instant::now());
        let Some(s) = std::env::current_exe().ok().and_then(|p| std::fs::read_to_string(p.parent()?.join("mods").join("LegendaryLab78.txt")).ok()) else { return };
        if s == self.was { return } self.was = s.clone(); log("Lab78 begins");
        for l in s.lines() {
            let w: Vec<&str> = l.split_whitespace().collect(); let n = |i: usize| w.get(i).and_then(|v| v.parse::<f32>().ok()); if STOP.load(Acquire) { return }
            match w.first().copied() {
                Some("put") => if let (Some(x), Some(d), Some(z), Some(l)) = (n(1), n(2), n(3), n(4)) { let q = world([x, d, z + 1.03]); call(CLEAR, &[e.0, e.1, 1, 0]); call(EXACT, &[e.0, e.1, xy(q), f(q[2]), 0, 0, 0, f(-1.0)]); call(FACE, &[e.0, e.1, f(heading(l.to_radians()))]); },
                Some("clip") if w.len() > 2 => {
                    let (d, c) = (named(w[1]), named(w[2])); let t = Instant::now(); while !clip::ready(d) && t.elapsed().as_millis() < 3000 && !STOP.load(Acquire) { unsafe { scriptWait(0) } }
                    let h = clip::How { flags: n(3).unwrap_or(1.0) as u32, upper: false, into: n(4).unwrap_or(0.25), out: n(5).unwrap_or(0.25), from: n(6).unwrap_or(0.0), pace: n(7).unwrap_or(1.0), ms: -1 };
                    log(&format!("Lab78 {} {}: known {} loaded {} after {} ms", w[1], w[2], clip::known(d), clip::ready(d), t.elapsed().as_millis())); clip::play(e, d, c, h); nap(250);
                    log(&format!("Lab78 playing {} at {:.3}", clip::playing(e, d, c), clip::at(e, d, c)));
                }
                // raw FOLDER NAME a10 a14 a18 a1C a20 a24 MS F0 F1 F2 LAST: every field by itself, then how far the feet and hands go in a second
                Some("raw") if w.len() > 13 => {
                    let (d, c) = (named(w[1]), named(w[2])); let t = Instant::now(); while !clip::ready(d) && t.elapsed().as_millis() < 3000 && !STOP.load(Acquire) { unsafe { scriptWait(0) } }
                    let g = |i: usize| w[i].parse::<u64>().unwrap_or_else(|_| u64::from_str_radix(w[i].trim_start_matches("0x"), 16).unwrap_or(0));
                    clip::play_raw(e, d, c, [n(3).unwrap_or(0.0), n(4).unwrap_or(0.0), n(5).unwrap_or(0.0), n(6).unwrap_or(0.0), n(7).unwrap_or(0.0), n(8).unwrap_or(0.0)], n(9).unwrap_or(-1.0) as i32, [g(10), g(11), g(12)], n(13).unwrap_or(0.0)); nap(500);
                    let r = reach(e, 1000); log(&format!("Lab78 raw {}: playing {} at {:.3}, left foot {:.2} {:.2} {:.2}, right foot {:.2} {:.2} {:.2}, left hand {:.2} {:.2} {:.2}, hip {:.2} {:.2} {:.2}", w[3..].join(" "), clip::playing(e, d, c), clip::at(e, d, c), r[0][0], r[0][1], r[0][2], r[1][0], r[1][1], r[1][2], r[2][0], r[2][1], r[2][2], r[3][0], r[3][1], r[3][2]));
                }
                Some("use") if w.len() > 1 => { self.start = Some(w[1].into()); }
                Some("grip") => self.grip = Some(Instant::now() + std::time::Duration::from_secs_f32(n(1).unwrap_or(5.0))),
                Some("stop") => self.stop = true,
                Some("faster") => self.faster = n(1).unwrap_or(1.0) as i32,
                Some("now") => call(0x834CDF67555CB075, &[e.0, e.1, 1, 1]),
                Some("drop") => for _ in 0..4 { let Some(c) = raw(0xB0D3D66927F932D5, &[e.0, e.1]).filter(|c| c[0] | c[1] != 0) else { break }; call(0x7E308D8712FF28D0, &[c[0], c[1], 1, 1]); nap(60); },
                Some("freeze") => call(FREEZE, &[e.0, e.1, (n(1) == Some(1.0)) as u64]),
                Some("solid") => call(SOLID, &[e.0, e.1, (n(1) == Some(1.0)) as u64, 1, 0]),
                Some("wait") => nap(n(1).unwrap_or(500.0) as u32),
                Some("clear") => call(CLEAR, &[e.0, e.1, 1, 0]),
                Some("act") if w.len() > 5 => { let p = [n(2).unwrap_or(0.0), n(3).unwrap_or(0.0), n(4).unwrap_or(0.0)]; let (w0, h) = (world(p), heading(n(5).unwrap_or(0.0).to_radians())); call(AT, &[e.0, e.1, joaat(w[1]), xy(w0), f(w0[2]), f(h), u32::MAX as u64, 0, 1, 0, f(-1.0), 0]); nap(1200); log(&format!("Lab78 act {}: {}", w[1], yes(ACTING, &[e.0, e.1, joaat(w[1])]))); }
                Some("bones") => { let me = raw(COORDS, &[e.0, e.1, 0]).map(|r| { let p: Point = unsafe { std::mem::transmute(r) }; site([p.x, p.y, p.z]) }).unwrap_or_default(); let mut o = format!("Lab78 root {:.3} {:.3} {:.3}", me[0], me[1], me[2]);
                    for b in ["SKEL_Pelvis", "SKEL_Head", "SKEL_L_Foot", "SKEL_R_Foot", "SKEL_L_Hand", "SKEL_R_Hand", "SKEL_L_Forearm", "SKEL_R_Forearm", "SKEL_L_UpperArm", "SKEL_R_UpperArm", "SKEL_L_Finger11", "SKEL_R_Finger11", "SKEL_Spine3"] { if let Some(p) = bone(e, b) { o += &format!(" | {} {:+.3} {:+.3} {:.3}", &b[5..], p[0] - me[0], p[1] - me[1], p[2]); } } log(&o); }
                // turn SKEL_R_Forearm X Y Z: a joint turned about its own axes, over whatever clip is on; turn 0: all as the clip has them
                Some("turn") => { let tag = |n: &str| { let mut h = 0u32; for b in n.bytes() { h = (h << 4).wrapping_add(b.to_ascii_uppercase() as u32); let g = h & 0xF000_0000; if g != 0 { h ^= g >> 24; } h &= !g; } (h % 0xFE8F + 0x170) as i32 }; if w.len() > 4 { let k = unsafe { pedBoneRotationSet(e, tag(w[1]), n(2).unwrap_or(0.0), n(3).unwrap_or(0.0), n(4).unwrap_or(0.0)) }; log(&format!("Lab78 turned {} {}", w[1..].join(" "), k)); } else { unsafe { pedBoneRotationClear(e, 0) } } }
                // trace FOLDER NAME MS: right hand, left hand and head every tenth of a second, from the root: right, ahead, up (looking 0)
                Some("trace") if w.len() > 3 => {
                    let (d, c) = (named(w[1]), named(w[2])); let t = Instant::now(); while !clip::ready(d) && t.elapsed().as_millis() < 3000 && !STOP.load(Acquire) { unsafe { scriptWait(0) } }
                    clip::play(e, d, c, clip::How { flags: 0, upper: false, into: 0.15, out: 0.25, from: 0.0, pace: 1.0, ms: -1 }); let t = Instant::now(); let most = n(3).unwrap_or(4000.0) as u128; let mut o = String::new(); let mut k = 0; nap(60);
                    while t.elapsed().as_millis() < most && !STOP.load(Acquire) { let me = raw(COORDS, &[e.0, e.1, 0]).map(|r| { let p: Point = unsafe { std::mem::transmute(r) }; site([p.x, p.y, p.z]) }).unwrap_or_default(); if !clip::playing(e, d, c) { break }
                        o += &format!(" {:.2}:", clip::at(e, d, c)); for b in ["PH_R_Hand", "PH_L_Hand", "SKEL_Head"] { if let Some(p) = bone(e, b) { o += &format!("{:.2},{:.2},{:.2}/", p[0] - me[0], me[1] - p[1], p[2] - me[2]); } } k += 1; if k % 5 == 0 { log(&format!("Lab78 T{o}")); o.clear(); } nap(100); }
                    log(&format!("Lab78 T{o} end after {} ms", t.elapsed().as_millis()));
                }
                // tie KEY R|L X Y Z RX RY RZ: a model in his hand; untie: away with it
                Some("tie") if w.len() > 8 => { let k = u64::from_str_radix(w[1].trim_start_matches("0x"), 16).unwrap_or(0); call(0x9DB903CF05D701C5, &[k, 0]); let t = Instant::now(); while !yes(0x622A2E49ED7C4747, &[k]) && t.elapsed().as_millis() < 3000 && !STOP.load(Acquire) { unsafe { scriptWait(0) } }
                    let at = bone(e, "SKEL_R_Hand").unwrap_or_default(); let q = world(at); let mut o = Id::default(); let ok = unsafe { spawnObject(k, Point { x: q[0], y: q[1], z: q[2] - 0.4, w: 0.0 }, &mut o) }; let g = |i: usize| n(i).unwrap_or(0.0);
                    let b = raw(NUMBER, &[e.0, e.1, joaat(if w[2] == "R" { "PH_R_Hand" } else { "PH_L_Hand" })]).map_or(-1, |r| r[0] as i32); if ok != 0 { call(SOLID, &[o.0, o.1, 0, 0, 0]); let (p, r) = ([g(3), g(4), g(5)], [g(6), g(7), g(8)].map(f32::to_radians)); call(0x54F86920946442C7, &[o.0, o.1, e.0, e.1, b as u32 as u64, xy(p), f(p[2]), xy(r), f(r[2]), 0, 0, 0, 0, 2]); self.tied.push(o); } log(&format!("Lab78 tied {} to {b}: {ok}", w[1])); }
                // club X Y Z MS: where that point of the thing in his hand goes, in the plan and from his feet, thirty times a second; first the thing's box and how he stands
                Some("club") => if let Some(&o) = self.tied.last() {
                    let mut p = [n(1).unwrap_or(0.0), n(2).unwrap_or(0.0), n(3).unwrap_or(0.0)]; let most = n(4).unwrap_or(1000.0) as u128; let key = raw(0x6DEF2C9A2589560C, &[o.0, o.1]).map_or(0, |r| r[0]);
                    let (mut lo, mut hi) = (Point { x: 0.0, y: 0.0, z: 0.0, w: 0.0 }, Point { x: 0.0, y: 0.0, z: 0.0, w: 0.0 }); call(0x2FAB58182347222A, &[key, &mut lo as *mut Point as u64, &mut hi as *mut Point as u64]);
                    // "club end 0 0 MS": the far end of its longest side
                    if w[1] == "end" { let b = [(lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z)]; let k = (0..3).max_by(|a, c| (b[*a].1 - b[*a].0).total_cmp(&(b[*c].1 - b[*c].0))).unwrap_or(2); p = [0.0; 3]; p[k] = if b[k].1.abs() > b[k].0.abs() { b[k].1 } else { b[k].0 }; }
                    let root = |e: Id| raw(COORDS, &[e.0, e.1, 0]).map(|r| { let q: Point = unsafe { std::mem::transmute(r) }; site([q.x, q.y, q.z]) }).unwrap_or_default();
                    let there = |v: V| raw(0x4F1ED7B7E7660CD7, &[o.0, o.1, xy(v), f(v[2])]).map(|r| { let q: Point = unsafe { std::mem::transmute(r) }; site([q.x, q.y, q.z]) }).unwrap_or_default();
                    let a = root(e); let nose = raw(0x4F1ED7B7E7660CD7, &[e.0, e.1, xy([0.0, 1.0, 0.0]), f(0.0)]).map(|r| { let q: Point = unsafe { std::mem::transmute(r) }; site([q.x, q.y, q.z]) }).unwrap_or_default();
                    log(&format!("Lab78 club {key:016X} box {:.3} {:.3} {:.3} to {:.3} {:.3} {:.3}; he {:.3} {:.3} {:.3}, looks {:.3} {:.3}; its middle {:.3?}, x {:.3?}, y {:.3?}, z {:.3?}", lo.x, lo.y, lo.z, hi.x, hi.y, hi.z, a[0], a[1], a[2], nose[0] - a[0], nose[1] - a[1], there([0.0; 3]), there([1.0, 0.0, 0.0]), there([0.0, 1.0, 0.0]), there([0.0, 0.0, 1.0])));
                    let t = Instant::now(); let mut next = 0u128; let mut o_ = String::new(); while t.elapsed().as_millis() < most && !STOP.load(Acquire) { unsafe { scriptWait(0) } if t.elapsed().as_millis() < next { continue } next += 33; let (a, q) = (root(e), there(p)); o_ += &format!(" {:.2}:{:.3},{:.3},{:.3}", t.elapsed().as_secs_f32(), q[0] - a[0], q[1] - a[1], q[2] - a[2]); if o_.len() > 900 { log(&format!("Lab78 K{o_}")); o_.clear(); } } if !o_.is_empty() { log(&format!("Lab78 K{o_}")); }
                },
                Some("untie") => for mut o in self.tied.drain(..) { call(0x42E65B68B32C7387, &[&mut o as *mut Id as u64]); },
                // scripts FILE: which of the names in mods\FILE are scripts of the game; rank [NUMBER VALUE]: his strength and stamina as the game counts them, and one set
                Some("scripts") if w.len() > 1 => { let all = std::env::current_exe().ok().and_then(|p| std::fs::read_to_string(p.parent()?.join("mods").join(w[1])).ok()).unwrap_or_default(); let mut n = 0; let mut hits = vec![]; for q in all.lines() { let q = q.trim(); if q.is_empty() { continue } if yes(SCRIPT, &[joaat(q)]) { hits.push(q.to_string()); } n += 1; if n % 4000 == 0 { unsafe { scriptWait(0) } if STOP.load(Acquire) { return } } }
                    log(&format!("Lab78 scripts: {} of {n}", hits.len())); for c in hits.chunks(8) { log(&format!("Lab78 S {}", c.join(" | "))); } }
                // prompts: the game's own prompts that stand now, with their options and the control that takes each
                Some("prompts") => { let r = |n: u64, a: &[u64]| raw(n, a).map_or(0, |r| r[0]); let mut found = 0;
                    for id in 0..n(1).unwrap_or(4096.0) as u64 { if r(0x930F936E10AE013E, &[id]) & 0xFF == 0 { continue } found += 1; let k = (r(0x446DD3A2601305CF, &[id]) as u32).min(12); let sc = r(0xCF9B81F4F8A39054, &[id]) as i32; let mut t = String::new();
                        for i in 0..k as u64 { let o = r(0xCA41C9B9C49CCCF3, &[id, i]) as u32 as u64; let b = |q: u64| r(q, &[o]) & 0xFF; let av = r(0x127634E91716C1A1, &[o, 0]) & 0xFF; let up = r(0x127634E91716C1A1, &[o, 1]) & 0xFF; let c = r(0x53D9A003883D029E, &[o]); t += &format!(" | {o:X}: control {c:X} active {} available {av}{up} off {} hidden {}", b(0xBBCAC00C33D6CC3C), b(0x8BA5CC8DCA89ED52), b(0x3960C73EA0A64600)); }
                        log(&format!("Lab78 prompt {id} script {sc}, {k} options{t}")); if found % 40 == 0 { unsafe { scriptWait(0) } } }
                    log(&format!("Lab78 prompts: {found}")); }
                // take HASH MS [GROUP]: one control of the game held down for a while
                Some("take") if w.len() > 1 => { let h = u64::from_str_radix(w[1].trim_start_matches("0x"), 16).unwrap_or(0); let ms = n(2).unwrap_or(400.0) as u128; let g = n(3).unwrap_or(0.0) as u64; let t = Instant::now(); let mut a = 9; while t.elapsed().as_millis() < ms && !STOP.load(Acquire) { a = raw(0x045C4FA1175DA798, &[g, h, 1.0f32.to_bits() as u64]).map_or(9, |r| r[0] & 0xFF); unsafe { scriptWait(0) } } log(&format!("Lab78 took {h:X} {ms} ms: {a}")); }
                Some("rank") => { let r = |a: u64| raw(RANK, &[e.0, e.1, a]).map_or(-1, |r| r[0] as i32); if let (Some(a), Some(v)) = (n(1), n(2)) { call(RANK_SET, &[e.0, e.1, a as u64, v as i32 as u32 as u64]); nap(200); } log(&format!("Lab78 ranks: health {} stamina {} weight {} muscle {} most health {} most stamina {}", r(0), r(1), r(14), r(29), r(30), r(31))); }
                // ---- measuring a swing (29 Dec 2026). pose FOLDER CLIP MOMENT [PICTURES]: that clip held still at a moment of it (0 to 1)
                Some("pose") if w.len() > 3 => { let (d, c) = (named(w[1]), named(w[2])); let ok = held(e, d, c, n(3).unwrap_or(0.0), n(4).unwrap_or(4.0) as u32); log(&format!("Lab78 pose {} {} {:.4}: {} at {:.4}", w[1], w[2], n(3).unwrap_or(0.0), ok, clip::at(e, d, c))); }
                // joints NAME…: each joint's place, and where a metre along its own x and y lies; from his feet: to his right, ahead, up
                Some("joints") => { let (at, right, ahead) = stands(e); let mut o = format!("Lab78 J root {:.4} {:.4} {:.4} ahead {:.4} {:.4}", at[0], at[1], at[2], ahead[0], ahead[1]); for b in &w[1..] { let i = raw(0x41A551CEC0BD72F7, &[e.0, e.1, tag(b) as u32 as u64]).map_or(-9, |r| r[0] as i32); o += &format!(" | {b} {i}"); for q in joint(e, tag(b), at, right, ahead) { o += &format!(" {:.4} {:.4} {:.4}", q[0], q[1], q[2]); } } log(&o); }
                // dummy KEY NAME…: a small thing tied to each of these joints with nothing set, to see how the game carries it
                Some("dummy") if w.len() > 2 => { let k = u64::from_str_radix(w[1].trim_start_matches("0x"), 16).unwrap_or(0); call(0x9DB903CF05D701C5, &[k, 0]); let t = Instant::now(); while !yes(0x622A2E49ED7C4747, &[k]) && t.elapsed().as_millis() < 3000 && !STOP.load(Acquire) { unsafe { scriptWait(0) } }
                    for b in &w[2..] { let at = bone(e, "SKEL_R_Hand").unwrap_or_default(); let q = world(at); let mut o = Id::default(); let ok = unsafe { spawnObject(k, Point { x: q[0], y: q[1], z: q[2] - 0.4, w: 0.0 }, &mut o) }; let i = raw(NUMBER, &[e.0, e.1, joaat(b)]).map_or(-1, |r| r[0] as i32);
                        if ok != 0 && i >= 0 { call(SOLID, &[o.0, o.1, 0, 0, 0]); call(0x54F86920946442C7, &[o.0, o.1, e.0, e.1, i as u32 as u64, 0, 0, 0, 0, 0, 0, 0, 0, 2]); self.tied.push(o); } log(&format!("Lab78 dummy {b} joint {i}: {ok}")); } }
                // tie2 NAME KEY X Y Z RX RY RZ ORDER: a model tied to any joint; the three turns go to the game as they are written
                Some("tie2") if w.len() > 9 => { let k = u64::from_str_radix(w[2].trim_start_matches("0x"), 16).unwrap_or(0); call(0x9DB903CF05D701C5, &[k, 0]); let t = Instant::now(); while !yes(0x622A2E49ED7C4747, &[k]) && t.elapsed().as_millis() < 3000 && !STOP.load(Acquire) { unsafe { scriptWait(0) } }
                    let at = bone(e, "SKEL_R_Hand").unwrap_or_default(); let q = world(at); let mut o = Id::default(); let ok = unsafe { spawnObject(k, Point { x: q[0], y: q[1], z: q[2] - 0.4, w: 0.0 }, &mut o) }; let g = |i: usize| n(i).unwrap_or(0.0); let i = raw(NUMBER, &[e.0, e.1, joaat(w[1])]).map_or(-1, |r| r[0] as i32);
                    if ok != 0 && i >= 0 { call(SOLID, &[o.0, o.1, 0, 0, 0]); call(0x54F86920946442C7, &[o.0, o.1, e.0, e.1, i as u32 as u64, xy([g(3), g(4), g(5)]), f(g(5)), xy([g(6), g(7), g(8)]), f(g(8)), 0, 0, 0, 0, g(9) as u64]); self.tied.push(o); } log(&format!("Lab78 tie2 {} to {} ({i}): {ok}", w[2], w[1])); }
                // things: where each tied thing is now, and a metre along its x and y
                Some("things") => { let (at, right, ahead) = stands(e); nap(60); let mut o = String::from("Lab78 O"); for t in &self.tied { for q in thing(*t, at, right, ahead) { o += &format!(" {:.4} {:.4} {:.4}", q[0], q[1], q[2]); } o += " |"; } log(&o); }
                // sweep FOLDER CLIP COUNT FROM TO [PICTURES]: the clip held at so many moments, one after the other; at each the joints of his hands, the tied things and his fingers
                Some("sweep") if w.len() > 5 => {
                    let (d, c) = (named(w[1]), named(w[2])); let count = n(3).unwrap_or(2.0).max(1.0) as u32; let (a, b) = (n(4).unwrap_or(0.0), n(5).unwrap_or(1.0)); let wait = n(6).unwrap_or(4.0) as u32; let (at, right, ahead) = stands(e);
                    let points: Vec<i32> = POINTS.iter().map(|b| raw(NUMBER, &[e.0, e.1, joaat(b)]).map_or(-1, |r| r[0] as i32)).collect();
                    log(&format!("Lab78 WH {} {} {count} {a} {b} root {:.4} {:.4} {:.4} ahead {:.4} {:.4} joints {} points {:?}", w[1], w[2], at[0], at[1], at[2], ahead[0], ahead[1], FRAMES.join(","), points));
                    for i in 0..count { if STOP.load(Acquire) { break } let k = if count > 1 { a + (b - a) * i as f32 / (count - 1) as f32 } else { a }; let ok = held(e, d, c, k, wait);
                        for pass in 0..if i == 0 { 2 } else { 1 } { if pass == 1 { for _ in 0..12 { unsafe { scriptWait(0) } } }
                            let mut o = format!("Lab78 W{} {k:.4} {} {:.4} B", pass + 1, ok as u8, clip::at(e, d, c)); for b in FRAMES { for q in joint(e, tag(b), at, right, ahead) { o += &format!(" {:.4} {:.4} {:.4}", q[0], q[1], q[2]); } } log(&o);
                            let mut o = format!("Lab78 X{} {k:.4} T", pass + 1); for t in &self.tied { for q in thing(*t, at, right, ahead) { o += &format!(" {:.4} {:.4} {:.4}", q[0], q[1], q[2]); } } log(&o);
                            let mut o = format!("Lab78 Y{} {k:.4} P", pass + 1); for &i in &points { let p = if i >= 0 { raw(PLACE, &[e.0, e.1, i as u32 as u64]).map(|r| { let p: Point = unsafe { std::mem::transmute(r) }; own([p.x, p.y, p.z], at, right, ahead) }).unwrap_or_default() } else { [0.0; 3] }; o += &format!(" {:.4} {:.4} {:.4}", p[0], p[1], p[2]); } log(&o); } }
                    log(&format!("Lab78 WE {} {}", w[1], w[2])); }
                Some("say") => log(&format!("Lab78 {}", w[1..].join(" "))),
                _ => {}
            }
        }
        log("Lab78 done");
    }
}

//! The stage of The Final Table without the game: what it is told, what its big screen shows, where the rings hang, who is there and
//! what they do, how the lamps burn. Everything here can be tested offline.
pub type V = [f32; 3];
include!("keys.in"); include!("people.in"); include!("lamps.in");
const C: f32 = 0.9396926; const S: f32 = 0.3420201;
pub fn world(p: V) -> V { [-116.05 + C * p[0] - S * p[1], 3119.125 - S * p[0] - C * p[1], p[2]] }
pub fn local(w: V) -> V { let (x, y) = (w[0] + 116.05, w[1] - 3119.125); [C * x - S * y, -S * x - C * y, w[2]] }
/// The heading of somebody who looks along `l` (x, d).
pub fn heading(l: [f32; 2]) -> f32 { let (x, y) = (C * l[0] - S * l[1], -S * l[0] - C * l[1]); (-x).atan2(y) }
/// The middle of the stage, and how far he is from it on this floor (999: on another one).
pub const STAGE: V = [100.40, -1.90, 7.33];
pub fn off(p: V) -> f32 { if (6.2..=9.6).contains(&p[2]) { (p[0] - STAGE[0]).hypot(p[1] - STAGE[1]) } else { 999.0 } }

/// What the casino floor tells (final41.rs of LegendaryFloor41).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Table { pub phase: u8, pub hand: u32, pub left: u32, pub pot: u64, pub allin: bool, pub turn: u32, pub won: u32, pub fell: u32, pub back: u32, pub place: u32, pub prize: u32, pub small: u64, pub big: u64, pub stack: [u64; 6], pub out: [u8; 6], pub you: [u8; 2], pub champ: [u8; 2], pub board: [u8; 5] }
pub fn number(s: &str, k: &str) -> Option<u64> { let i = s.find(&format!("\"{k}\":"))? + k.len() + 3; let t: String = s[i..].chars().skip_while(|c| *c == ' ').take_while(|c| c.is_ascii_digit()).collect(); t.parse().ok() }
/// None: he got up.
pub fn hear(s: &str) -> Option<Table> {
    if !s.contains("\"table\"") { return None } let n = |k: &str| number(s, k).unwrap_or(0); let i = |k: char, i: usize| n(&format!("{k}{i}"));
    Some(Table { phase: n("phase") as u8, hand: n("hand") as u32, left: n("left") as u32, pot: n("pot"), allin: n("allin") == 1, turn: n("turn") as u32, won: n("won") as u32, fell: n("fell") as u32, back: n("back") as u32, place: n("place") as u32, prize: n("prize") as u32, small: n("small"), big: n("big"),
        stack: std::array::from_fn(|k| i('s', k)), out: std::array::from_fn(|k| i('p', k) as u8), you: std::array::from_fn(|k| i('y', k) as u8), champ: std::array::from_fn(|k| i('c', k) as u8), board: std::array::from_fn(|k| i('b', k) as u8) })
}
pub const CHAMP: usize = 3;
/// The picture on the big screen: 0 the calm one, 1 a hand is played, 2 he and the champion with everything in the middle (its words
/// are for these two only), 3 the new champion.
pub fn picture(t: Option<&Table>) -> usize { match t { None => 0, Some(t) if t.phase == 4 && t.place == 1 => 3, Some(t) if t.phase == 4 => 0, Some(t) if t.allin && t.champ != [255, 255] && t.out[CHAMP] == 0 => 2, Some(t) if t.phase == 0 && (t.hand == 0 || t.place != 0) => 0, _ => 1 } }
/// The model of a card as the floor counts them (suit << 4 | rank: spades, hearts, diamonds, clubs; the ace is 1), its back for 0, none for 255.
pub fn card(c: u8) -> Option<u64> { if c == 255 { return None } let (s, r) = ((c >> 4) as usize, (c & 15) as usize); if c == 0 || s > 3 || !(1..=13).contains(&r) { return if c == 0 { Some(BACK[0]) } else { None } } Some(CARDS[[3, 0, 2, 1][s] * 13 + r - 1]) }
/// The nine figures of an amount, the unused ones on the left empty, and which of the two commas stand.
pub fn figures(n: u64) -> ([Option<usize>; 9], [bool; 2]) { let n = n.min(999_999_999); let mut o = [None; 9]; let mut r = n; for i in (0..9).rev() { if r > 0 || i == 8 { o[i] = Some((r % 10) as usize); } r /= 10; } (o, [n >= 1_000_000, n >= 1_000]) }
/// The cards on the screen: his two, the champion's two, the board. Nothing is shown before it lies on the felt.
pub fn cards(t: &Table) -> [Option<u64>; 9] {
    let mut o = [None; 9]; if t.phase == 0 || t.phase == 4 { return o }
    for i in 0..2 { if t.you[i] != 0 { o[i] = card(t.you[i]); } if t.phase >= 2 && t.out[CHAMP] == 0 { o[2 + i] = card(t.champ[i]); } }
    for i in 0..5 { if t.board[i] != 0 { o[4 + i] = card(t.board[i]); } } o
}
/// How high the two rings hang above or below their place: they breathe, slowly and against each other; when everything is in the middle they
/// come down over the table and tremble. `k`: 0 calm, 1 all in.
pub fn rings(t: f32, k: f32) -> [f32; 2] {
    let calm = [0.16 * (t * 0.42).sin(), 0.16 * (t * 0.42 + 2.4).sin()]; let low = [-0.33 + 0.02 * (t * 5.2).sin(), -0.30 + 0.05 * (t * 2.6 + 1.0).sin()];
    std::array::from_fn(|i| (calm[i] + (low[i] - calm[i]) * k).clamp(-0.35, 0.35))
}

// ---- the people ------------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Does { Watch, Stand, Talk, Film, Host, Runner }
pub const PEOPLE: usize = 16 + 12 + 2 + 2 + 1 + 1;
pub fn who(i: usize) -> (V, [f32; 2], Does) { let g = |a: &(V, [f32; 2]), d| (a.0, a.1, d); match i { 0..=15 => g(&SPECTATORS[i], Does::Watch), 16..=27 => g(&STANDING[i - 16], Does::Stand), 28 | 29 => g(&COMMENTATORS[i - 28], Does::Talk), 30 | 31 => g(&OPERATORS[i - 30], Does::Film), 32 => g(&HOST[0], Does::Host), _ => g(&RUNNER[0], Does::Runner) } }
pub fn sits(d: Does) -> bool { matches!(d, Does::Watch | Does::Talk) }
pub fn mix(a: u32, b: u32) -> u32 { let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13); h ^= h >> 15; h = h.wrapping_mul(0xC2B2_AE3D); h ^ h >> 14 }
/// Who comes: the crew always, of the audience as many as the evening wants, spread over the rows, others at every visit.
pub fn list(visit: u32, seated: usize, standing: usize) -> Vec<usize> {
    let mut v = vec![28, 29, 32, 30, 31, 33]; let mut pick = |from: usize, n: usize, want: usize, salt: u32| { let mut o: Vec<usize> = (0..n).collect(); o.sort_by_key(|&k| mix(k as u32 + salt, visit)); v.extend(o.into_iter().take(want.min(n)).map(|k| from + k)); };
    pick(0, 16, seated, 1); pick(16, 12, standing, 70); v
}
pub fn act(i: usize, turn: u32, tense: bool) -> &'static str { let k = i * 7 + turn as usize * 5; match who(i).2 {
    Does::Watch => if tense { ["sit_chair", "sit_chair_stressed", "sit_chair", "sit_chair_cellphone"][k % 4] } else { ["sit_chair", "sit_chair_drink", "sit_chair_cellphone", "sit_chair", "sit_chair_drink_cocktailglass_posh", "sit_chair"][k % 6] },
    Does::Stand => if tense { ["stand_armscrossed", "stand_cellphone_camera", "stand_drink", "stand_wait"][k % 4] } else { ["stand_drink", "stand_armscrossed", "stand_cellphone", "stand_drink", "stand_cellphone_camera", "stand_wait"][k % 6] },
    Does::Talk => "sit_chair_attable", Does::Film => "stand_generic", Does::Host => ["stand_generic", "stand_wait"][turn as usize % 2], Does::Runner => "stand_table_baggingpills" } }
pub fn stay(i: usize, turn: u32) -> f32 { let r = (mix(i as u32, turn) % 31) as f32; match who(i).2 { Does::Watch => 60.0 + 2.0 * r, Does::Stand => 34.0 + r, Does::Talk => 100000.0, _ => 90.0 + r } }

// ---- the lamps -------------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)] pub struct Light { pub at: V, pub rgb: [f32; 3], pub reach: f32, pub power: f32 }
/// `red`: how much is all in, `gold`: how much a new champion is celebrated, `on`: how much a hand is on (the house goes darker, the felt brighter), `glow`: a pot has just been won.
#[derive(Clone, Copy, Debug, Default)] pub struct Mood { pub on: f32, pub red: f32, pub gold: f32, pub glow: f32 }
fn blend(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
pub fn light(i: usize, t: f32, m: Mood) -> Light {
    let (name, at, rgb, reach, power) = LAMPS[i]; let beat = 0.5 + 0.5 * (t * 6.6).sin(); let wave = 0.5 + 0.5 * (t * 2.1 + i as f32 * 1.7).sin(); let (mut c, mut p) = (rgb, power);
    match name {
        "Felt key" => { p *= 1.0 + 0.10 * m.on + 0.20 * m.red; } "Player rim" | "Throne edge" => { p *= 1.0 + 0.25 * m.on; }
        "Screen wash" => { c = blend(c, [255.0, 36.0, 44.0], m.red); c = blend(c, [255.0, 190.0, 70.0], m.gold); p *= 1.0 + m.red * (0.35 + 0.9 * beat) + m.gold * (0.6 + wave); }
        "Footlight" | "Marquee" => { c = blend(c, [255.0, 40.0, 50.0], m.red); c = blend(c, [255.0, 190.0, 70.0], m.gold); p *= 1.0 + m.red * 0.8 * beat + m.gold * (0.8 + 1.4 * wave); }
        "Gallery" => { p *= 1.0 - 0.45 * m.on.max(m.red) + 0.75 * m.glow + 1.1 * m.gold * wave; c = blend(c, [255.0, 196.0, 96.0], (m.gold * 0.8).max(m.glow * 0.4)); }
        "Entry" => { p *= 1.0 - 0.35 * m.on.max(m.red) + 0.5 * m.gold; } _ => {}
    }
    Light { at, rgb: c, reach, power: p }
}

/// The bracelet on its way to the new champion: out of the case, in an arc to the light over the table, where it turns until the end.
pub fn bracelet(t: f32) -> (V, f32, bool) {
    let top: V = [100.40, -1.55, 9.28]; let k = ((t - 1.2) / 3.4).clamp(0.0, 1.0); let e = k * k * (3.0 - 2.0 * k);
    let mut p: V = std::array::from_fn(|i| PRIZE[i] + (top[i] - PRIZE[i]) * e); p[2] += 0.9 * (std::f32::consts::PI * e).sin() + if k >= 1.0 { 0.04 * (t * 1.3).sin() } else { 0.0 };
    (p, TURN + t.max(0.0) * 0.9 * (t / 4.0).min(1.0), t < 26.0)
}

#[derive(Clone, PartialEq, Debug)] pub struct Settings { pub on: bool, pub sound: f32, pub lamps: f32, pub power: f32, pub seated: usize, pub standing: usize, pub idle_seated: usize, pub idle_standing: usize, pub cushion: f32, pub back: f32, pub desk: f32, pub say: bool, pub show: String }
impl Default for Settings { fn default() -> Self { Settings { on: true, sound: 1.0, lamps: 1.0, power: 60.0, seated: 14, standing: 8, idle_seated: 4, idle_standing: 3, cushion: 0.0, back: 0.0, desk: 0.0, say: false, show: String::new() } } }
impl Settings { pub fn read(t: &str) -> Settings {
    let mut s = Settings::default(); for l in t.lines() { let l = l.split('#').next().unwrap_or("").trim(); let Some((k, v)) = l.split_once(' ') else { continue }; let v = v.trim(); let n = v.split_whitespace().next().and_then(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite());
        match (k, n) { ("on", _) => s.on = !matches!(v, "0" | "no" | "off"), ("say", _) => s.say = matches!(v, "1" | "yes" | "on"), ("show", _) => s.show = v.to_string(), ("sound", Some(n)) => s.sound = n.clamp(0.0, 2.0), ("lamps", Some(n)) => s.lamps = n.clamp(0.0, 4.0), ("power", Some(n)) => s.power = n.clamp(0.0, 4000.0),
            ("seated", Some(n)) => s.seated = n.clamp(0.0, 16.0) as usize, ("standing", Some(n)) => s.standing = n.clamp(0.0, 12.0) as usize, ("idle-seated", Some(n)) => s.idle_seated = n.clamp(0.0, 16.0) as usize, ("idle-standing", Some(n)) => s.idle_standing = n.clamp(0.0, 12.0) as usize,
            ("cushion", Some(n)) => s.cushion = n.clamp(-0.6, 0.6), ("back", Some(n)) => s.back = n.clamp(-0.6, 0.6), ("desk", Some(n)) => s.desk = n.clamp(-0.6, 0.6), _ => {} } } s } }

#[cfg(test)]
mod tests {
    use super::*;
    const L: &str = r#"{"e":"table","phase":2,"busy":0,"hand":7,"small":50000,"big":100000,"left":5,"pot":1250000,"allin":0,"turn":3,"won":0,"fell":0,"back":1,"place":0,"prize":0,"s0":2000000,"p0":0,"s1":0,"p1":6,"s2":1500000,"p2":0,"s3":3000000,"p3":0,"s4":1,"p4":0,"s5":2,"p5":0,"y0":17,"c0":0,"y1":29,"c1":0,"b0":38,"b1":52,"b2":1,"b3":0,"b4":0}"#;
    #[test] fn it_hears_the_floor() {
        let t = hear(L).unwrap(); assert_eq!((t.phase, t.hand, t.left, t.pot, t.turn, t.back), (2, 7, 5, 1_250_000, 3, 1)); assert_eq!((t.stack[3], t.out[1], t.you, t.champ, t.board), (3_000_000, 6, [17, 29], [0, 0], [38, 52, 1, 0, 0])); assert!(hear("{\"e\":\"leave\"}").is_none());
        let c = cards(&t); assert_eq!(c[0], Some(CARDS[0]), "the ace of hearts"); assert_eq!(c[1], Some(CARDS[12]), "the king of hearts"); assert_eq!((c[2], c[3]), (Some(BACK[0]), Some(BACK[0]))); assert_eq!(c[4], Some(CARDS[2 * 13 + 5]), "the six of diamonds"); assert_eq!(c[5], Some(CARDS[13 + 3]), "the four of clubs"); assert_eq!(c[6], Some(CARDS[3 * 13]), "the ace of spades"); assert_eq!((c[7], c[8]), (None, None));
        assert_eq!(cards(&Table { champ: [255, 255], ..t })[2..4], [None, None]); assert_eq!(cards(&Table { phase: 1, you: [0, 0], ..t })[..4], [None; 4]);
        assert_eq!([picture(None), picture(Some(&t)), picture(Some(&Table { allin: true, ..t })), picture(Some(&Table { allin: true, champ: [255, 255], ..t })), picture(Some(&Table { phase: 4, place: 1, ..t })), picture(Some(&Table { phase: 4, place: 3, ..t })), picture(Some(&Table { phase: 0, hand: 0, ..t }))], [0, 1, 2, 1, 3, 0, 0]);
    }
    #[test] fn every_card_is_another_model() { let mut k: Vec<u64> = (0..4u8).flat_map(|s| (1..=13u8).map(move |r| card(s << 4 | r).unwrap())).collect(); k.sort(); k.dedup(); assert_eq!(k.len(), 52); assert_eq!(card(0), Some(BACK[0])); assert_eq!((card(255), card(14), card(0x51)), (None, None, None)); }
    #[test] fn amounts() { assert_eq!(figures(0), ([None, None, None, None, None, None, None, None, Some(0)], [false, false])); assert_eq!(figures(2_000_000), ([None, None, Some(2), Some(0), Some(0), Some(0), Some(0), Some(0), Some(0)], [true, true])); assert_eq!(figures(25_000).1, [false, true]); assert_eq!(figures(5_000_000_000).0, [Some(9); 9]); }
    #[test] fn the_rings_stay_where_they_may_hang() { for k in [0.0, 0.3, 1.0] { let mut last = rings(0.0, k); for i in 1..20000 { let r = rings(i as f32 / 60.0, k); for q in 0..2 { assert!(r[q].abs() <= 0.35 && (r[q] - last[q]).abs() < 0.01); } last = r; } } }
    #[test] fn the_house_is_full_and_changes() {
        for v in 0..40 { let l = list(v, 14, 8); let mut u = l.clone(); u.sort(); u.dedup(); assert_eq!((l.len(), u.len()), (28, 28)); assert!(l.iter().all(|&i| i < PEOPLE)); } assert_ne!(list(1, 6, 4), list(2, 6, 4));
        for i in 0..PEOPLE { let (p, l, _) = who(i); assert!(off(p) < 10.5); let n = l[0].hypot(l[1]); assert!((n - 1.0).abs() < 0.01); for t in 0..9 { assert!(stay(i, t) > 15.0); } }
        let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let known: Vec<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..PEOPLE { for t in 0..12 { for q in [true, false] { assert!(known.contains(&act(i, t, q)), "{}", act(i, t, q)); } } }
    }
    #[test] fn lamps_burn_and_the_felt_stays_bright() { for i in 0..LAMPS.len() { for k in 0..600 { let m = |on, red, gold, glow| Mood { on, red, gold, glow }; for q in [m(0., 0., 0., 0.), m(1., 0., 0., 0.), m(1., 1., 0., 0.), m(0., 0., 1., 0.), m(1., 0., 0., 1.)] { let l = light(i, k as f32 * 0.1, q); assert!(l.power >= 0.0 && l.power < 6.0 && l.rgb.iter().all(|c| (0.0..=255.0).contains(c))); if i == 0 { assert!(l.power >= LAMPS[0].4); } } } } }
    #[test] fn the_bracelet_goes_to_the_table() { let (a, ..) = bracelet(0.0); assert_eq!(a, PRIZE); let mut last = a; for i in 0..1560 { let (p, _, on) = bracelet(i as f32 / 60.0); assert!(on && (0..3).map(|q| (p[q] - last[q]).powi(2)).sum::<f32>().sqrt() < 0.12 && p[2] < 10.4); last = p; } assert!((last[0] - 100.4).abs() < 0.01); assert!(!bracelet(26.1).2); }
    #[test] fn settings() { let s = Settings::read("on yes\nsound 0.5 # half\nseated 99\nshow champion\nnonsense\n"); assert!(s.on && s.sound == 0.5 && s.seated == 16 && s.show == "champion"); assert!(!Settings::read("on no").on); assert_eq!(Settings::read(""), Settings::default()); }
    #[test] fn there_and_back() { let p = [100.4, -1.9, 7.33]; let q = local(world(p)); assert!((0..3).all(|i| (p[i] - q[i]).abs() < 0.001)); let h = heading([0.0, -1.0]); assert!((h - (-20f32).to_radians()).abs() < 0.001, "{h}"); }
}

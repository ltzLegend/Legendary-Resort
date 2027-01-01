//! LegendaryBoard88: THE BOARD, the sportsbook at the pool deck. The room is the other agent's Sportsbook-86; this makes it live: games on the big screen with their scores, the
//! odds and the ticker, guests in the recliners and at the bar, clerks, and real bets with the casino's money.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
mod plan; mod sport; mod hud_rows; mod desk;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*; use std::collections::HashSet;
    #[test] fn everybody_has_a_place_of_his_own() { for v in 0..60 { for c in [Settings::default().day, Settings::default().night, Crowd { recliner: 11, stool: 5, guest: 10, other: 3 }] { let l = list(v, c); assert_eq!(l.len(), 6 + c.recliner + c.stool + c.guest + c.other); assert_eq!(l.iter().collect::<HashSet<_>>().len(), l.len()); assert!(HIS.iter().all(|i| !l.contains(i))); assert!(l.iter().all(|&i| i < PEOPLE)); } } }
    #[test] fn the_activities_exist() { let Ok(t) = std::fs::read_to_string("/tmp/acts.txt") else { return }; let l: HashSet<&str> = t.lines().map(|x| x.trim()).collect(); for i in 0..PEOPLE { for turn in 0..12 { assert!(l.contains(act(i, turn)), "{}", act(i, turn)); } } }
    #[test] fn he_is_inside_only_inside() { let p = at(7.0, 5.0, 4.47); assert!(inside(p)); assert!(inside(at(1.5, 4.0, 4.47)) && !inside(at(1.5, 9.0, 4.47)) && !inside(at(5.4, -1.0, 4.45))); assert!(off(at(5.37, -8.0, 4.45)) > 7.9 && off(at(5.37, -8.0, 4.45)) < 8.1); assert!(!inside([-61.7, 100.0, 4.47])); let q = st(p); assert!((q[0] - 7.0).abs() < 0.01 && (q[1] - 5.0).abs() < 0.01); }
    #[test] fn nobody_stands_where_he_bets() { let l = list(3, Crowd { recliner: 11, stool: 5, guest: 10, other: 3 }); for k in 0..DESKS { let q = desk(k).0; assert_eq!(near_desk(q), Some(k)); for &i in &l { let p = who(i).0; assert!((p[0] - q[0]).hypot(p[1] - q[1]) > 0.6, "{k} {i}"); } let (e, a, f) = view(k); assert!((e[0] - a[0]).hypot(e[1] - a[1]) > 0.8 && f > 30.0); } }
    #[test] fn the_lamps_are_told_apart() { for i in 0..LAMPS.len() { for p in 0..6 { let l = light(i, p, 1.7, 1.0); assert!(l.power > 0.3 && l.power < 3.0 && l.at[2] > 6.0 && l.at[2] < 9.3); } } assert!(LAMPS.iter().any(|l| l.0 == "Screen bounce")); }
    #[test] fn the_settings_are_read() { let s = Settings::read("sound 0.5\nguests_night 11 5 10 3\nrecliner 0.05 -0.1\ndo bet 3 1 2\n"); assert_eq!((s.sound, s.night, s.recliner, s.todo.as_str()), (0.5, Crowd { recliner: 11, stool: 5, guest: 10, other: 3 }, [0.05, -0.1], "bet 3 1 2")); }
    #[test] fn the_golden_frame_stays_on_the_board() { for g in 0..24 { for p in 0..6 { let (c, r) = cell(g, p); assert!(c[0] > r[0] && c[1] < r[1] && c[2] >= r[2] && c[3] <= r[3] + 0.6, "{g} {p}"); for (x, y) in [(c[0], c[2]), (c[1], c[3]), (r[0], r[2]), (r[1], r[3])] { let q = on_odds(x, y); let o = ODDS.1; assert!((q[2] - o[2]).abs() <= 0.92 && ((q[0] - o[0]).hypot(q[1] - o[1])) < 1.9 && inside([q[0], q[1], 6.0])); } } } }
    #[test] fn no_lamp_hangs_before_a_wall_like_a_dot() { for (n, p, r) in LAMPS.iter().map(|l| (l.0, l.1, l.3)) { let (q, k) = hang(n, p, r); let [s, t] = st(q); assert!(k >= 2.4 && k < 5.5 && (4.4..9.6).contains(&q[2]), "{n}"); if n == "Screen bounce" { assert!(t > 12.56); } if n == "Side trim" { assert!(q[2] > 9.0 && s > 4.4 && s < 12.1); } } }
}

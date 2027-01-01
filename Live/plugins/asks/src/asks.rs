//! LegendaryAsk139: draws the small lines at the lower right for all plugins of the house, in the look of the slot machines' corner, and says which one was taken (`common/ask.rs`).
#![allow(static_mut_refs, dead_code)]
mod plan; mod file; #[path = "../../common/hands.rs"] mod hands;
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask;
#[cfg(not(test))] mod game;
#[cfg(test)]
mod tests {
    use super::plan::*;
    fn a(slot: usize, turn: u32, key: u32, t: &str) -> Ask { Ask { slot, turn, key, text: t.into(), born: 0 } }
    #[test] fn one_line_for_a_button_the_last_that_came() {
        let l = [a(0, 3, 0, "Sit down"), a(1, 9, 1, "Buy a drink"), a(2, 7, 0, "Say hello"), a(3, 4, 3, "Leave")]; let s = shown(&l); assert_eq!(s.iter().map(|q| q.text.as_str()).collect::<Vec<_>>(), ["Say hello", "Buy a drink", "Leave"]); assert!(shown(&[]).is_empty());
    }
    #[test] fn what_is_only_said_stands_above_the_buttons() { let s = shown(&[a(0, 3, 0, "Sit down"), a(1, 4, 4, "This table is full"), a(2, 2, 4, "Older")]); assert_eq!(s.iter().map(|q| q.text.as_str()).collect::<Vec<_>>(), ["This table is full", "Sit down"]); }
    #[test] fn short_lines_share_a_row_long_ones_do_not() { assert_eq!(rows(&[0.08, 0.10], 0.02, 0.42), [vec![0, 1]]); assert_eq!(rows(&[0.30, 0.20, 0.10], 0.02, 0.42), [vec![0], vec![1, 2]]); assert_eq!(rows(&[0.9], 0.02, 0.42), [vec![0]]); assert!(rows(&[], 0.02, 0.42).is_empty()); }
    #[test] fn nothing_is_taken_while_he_runs() { assert!(!running(false, 1.9)); assert!(!running(false, 4.0)); assert!(running(false, 5.0)); assert!(running(true, 3.6)); assert!(!running(true, 3.0)); }
    #[test] fn a_line_comes_softly() { assert_eq!(clear(0), 0.0); assert_eq!(clear(400), 1.0); assert!(clear(70) > 0.4 && clear(70) < 0.6); }
}

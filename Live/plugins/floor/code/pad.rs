//! Guests37 controller input. Only sample the pad on the game script fibre.
//! The callback handles keyboard events only. All pad state lives here.
use super::{button, Cmd};

/// A button of the house's table of keys (common/hands.rs) as the key the tables and machines know for it (focus.rs reads them).
pub(crate) fn table_key(b:u32)->u32{
    const GO:[u32;4]=[0x4_0000,0x8_0000,0x1_0000,0x2_0000];
    match b{0x1000=>0x0D,0x2000=>0x08,0x4000=>0x58,0x8000=>0x59,0x100=>0x22,0x200=>0x21,
        v if v&(1|GO[0])!=0=>0x26,v if v&(2|GO[1])!=0=>0x28,v if v&(4|GO[2])!=0=>0x25,v if v&(8|GO[3])!=0=>0x27,_=>0}
}
/// The same for a talk: yes and the arrow to the right ask, the arrow to the left goes to the next question.
pub(crate) fn word_key(b:u32)->Cmd{match b{0x1000|8=>Cmd::Talk,4=>Cmd::Next,_=>Cmd::None}}

#[derive(Default)]
pub(crate) struct Edges {
    armed: bool,
}
const _: () = assert!(core::mem::size_of::<Edges>() == 1);

impl Edges {
    /// Use on any early return from the game loop, even a paused timer.
    #[inline]
    pub(crate) fn reset(&mut self) {
        self.armed = false;
    }

    /// Read once before Room::frame. State is (buttons, left trigger, right
    /// trigger) or None on a failed/disconnected poll. Require a new neutral
    /// sample after every rejection, focus change, keyboard or pad command.
    #[inline]
    pub(crate) fn sample(
        &mut self,
        allowed: bool,
        state: Option<(u16, u8, u8)>,
        key: Cmd,
    ) -> Cmd {
        let armed = self.armed;
        self.reset();
        if !allowed {
            return Cmd::None;
        }
        if key != Cmd::None {
            return key;
        }
        let Some((bits, left, right)) = state else {
            return Cmd::None;
        };
        if bits == 0 {
            self.armed = left <= 30 && right <= 30;
            return Cmd::None;
        }
        if !armed {
            return Cmd::None;
        }
        // Reuse the controller's exact-button and trigger checks. Combinations
        // and opposing directions never turn into commands on partial release.
        button(if bits == 8 { 0xCE } else { 0xCD }, bits, left, right)
    }
}

/// A direction held down repeats, for the roulette layout only: 157 places are a long way in single steps.
#[derive(Default)]
pub(crate) struct Glide{way:u8,since:u32,last:u32}
impl Glide{
    pub(crate) fn tick(&mut self,on:bool,pad:Option<(u16,u8,u8)>,axes:[i16;2],t:u32)->Option<resort_games::table::Nav>{
        use resort_games::table::Nav;
        let [x,y]=axes.map(|a|a as i32);
        let stick=if x.abs().max(y.abs())<22500||x.abs().min(y.abs())>15000{0}else if x.abs()>y.abs(){if x<0{4}else{8}}else if y>0{1}else{2};
        let way=match pad{Some((b @ (1|2|4|8),0..=30,0..=30))=>b as u8,Some((0,0..=30,0..=30))=>stick,_=>0};
        if !on||way==0||way!=self.way{*self=Self{way:if on{way}else{0},since:t,last:t};return None}
        if t.wrapping_sub(self.since)<330||t.wrapping_sub(self.last)<75{return None}
        self.last=t;
        Some(match way{1=>Nav::Up,2=>Nav::Down,4=>Nav::Left,_=>Nav::Right})
    }
}
#[cfg(test)]
#[test]
fn a_held_direction_repeats_only_on_the_felt(){
    use resort_games::table::Nav;
    let mut g=Glide::default();let mut n=0;
    for t in (0..1000).step_by(16){if let Some(k)=g.tick(true,Some((8,0,0)),[0,0],t){assert_eq!(k,Nav::Right);assert!(t>=330);n+=1}}
    assert!((8..=10).contains(&n),"{n}");
    for t in (1000..2000).step_by(16){assert_eq!(g.tick(false,Some((8,0,0)),[0,0],t),None)}
    for t in (2000..2320).step_by(16){assert_eq!(g.tick(true,Some((0,0,0)),[-30000,0],t),None)}
    assert_eq!(g.tick(true,Some((0,0,0)),[-30000,0],2400),Some(Nav::Left));
    assert_eq!(g.tick(true,Some((0,0,0)),[0,0],2500),None);
    for t in (3000..4000).step_by(16){assert_eq!(g.tick(true,Some((0x1000,0,0)),[0,0],t),None)}
}

#[cfg(test)]
mod tests {
    use super::*;
    fn poll(e: &mut Edges, bits: u16) -> Cmd {
        e.sample(true, Some((bits, 0, 0)), Cmd::None)
    }

    #[test]
    fn pad_one_press_one_command_in_either_direction() {
        let mut e = Edges::default();
        for (bit, expected) in [(8, Cmd::Talk), (4, Cmd::Next), (8, Cmd::Talk)] {
            assert_eq!(poll(&mut e, bit), Cmd::None); // cold start / no release
            assert_eq!(poll(&mut e, 0), Cmd::None);
            assert_eq!(poll(&mut e, bit), expected);
            for _ in 0..180 {
                assert_eq!(poll(&mut e, bit), Cmd::None);
            }
        }
    }

    #[test]
    fn pad_rejects_every_chord_and_partial_release() {
        let mut e = Edges::default();
        for bits in 1..=u16::MAX {
            if bits == 8 || bits == 4 { continue; }
            assert_eq!(poll(&mut e, 0), Cmd::None);
            assert_eq!(poll(&mut e, bits), Cmd::None);
            assert_eq!(poll(&mut e, 8), Cmd::None);
            assert_eq!(poll(&mut e, 4), Cmd::None);
        }
    }

    #[test]
    fn pad_trigger_release_does_not_convert_a_hold() {
        let mut e = Edges::default();
        for (l, r) in [(31, 0), (0, 31), (255, 255)] {
            for bits in [4, 8] {
                assert_eq!(poll(&mut e, 0), Cmd::None);
                assert_eq!(e.sample(true, Some((bits, l, r)), Cmd::None), Cmd::None);
                assert_eq!(poll(&mut e, bits), Cmd::None);
                assert_eq!(e.sample(true, Some((0, l, r)), Cmd::None), Cmd::None);
                assert_eq!(poll(&mut e, bits), Cmd::None);
            }
        }
        assert_eq!(e.sample(true, Some((0, 30, 30)), Cmd::None), Cmd::None);
        assert_eq!(e.sample(true, Some((4, 30, 30)), Cmd::None), Cmd::Next);
    }

    #[test]
    fn pad_rearm_after_disconnect_focus_unload_and_pause() {
        let mut e = Edges::default();
        for state in [None, Some((0, 0, 0)), Some((8, 0, 0))] {
            assert_eq!(poll(&mut e, 0), Cmd::None);
            assert_eq!(e.sample(false, state, Cmd::Talk), Cmd::None);
            assert_eq!(poll(&mut e, 8), Cmd::None);
            assert_eq!(poll(&mut e, 0), Cmd::None);
            assert_eq!(e.sample(true, None, Cmd::None), Cmd::None);
            assert_eq!(poll(&mut e, 4), Cmd::None);
            assert_eq!(poll(&mut e, 0), Cmd::None);
            e.reset();
            assert_eq!(poll(&mut e, 8), Cmd::None);
            assert_eq!(poll(&mut e, 0), Cmd::None);
            assert_eq!(poll(&mut e, 8), Cmd::Talk);
        }
    }

    #[test]
    fn every_button_of_the_table_of_keys_has_its_key_at_the_tables() {
        for (b, k) in [(0x1000u32, 0x0Du32), (0x2000, 0x08), (0x4000, 0x58), (0x8000, 0x59), (0x100, 0x22), (0x200, 0x21), (1, 0x26), (2, 0x28), (4, 0x25), (8, 0x27), (0x4_0000, 0x26), (0x8_0000, 0x28), (0x1_0000, 0x25), (0x2_0000, 0x27), (0x100_0000, 0), (0, 0)] { assert_eq!(table_key(b), k, "{b:x}"); }
        assert_eq!((word_key(0x1000), word_key(8), word_key(4), word_key(0x2_0000), word_key(0)), (Cmd::Talk, Cmd::Talk, Cmd::Next, Cmd::None, Cmd::None));
    }

    #[test]
    fn pad_virtual_messages_never_double_poll_edges() {
        for (code, bits, expected) in [(0xCE, 8, Cmd::Talk), (0xCD, 4, Cmd::Next)] {
            let mut e = Edges::default();
            for state in [0, bits, bits, 0, 0] {
                let callback = word_key(match code { 0x25 => 4, 0x27 => 8, 0x45 => 0x1000, _ => 0 });
                assert_eq!(callback, Cmd::None);
                let before = e.armed;
                let actual = e.sample(true, Some((state, 0, 0)), callback);
                assert_eq!(actual, if before && state == bits { expected } else { Cmd::None });
            }
        }
    }

    #[test]
    fn pad_preserves_keyboard_without_controller_and_arbitrates_ties() {
        let mut e = Edges::default();
        for (code, key) in [(0x45, Cmd::Talk), (0x27, Cmd::Talk), (0x25, Cmd::Next)] {
            assert_eq!(word_key(match code { 0x25 => 4, 0x27 => 8, _ => 0x1000 }), key);
            assert_eq!(e.sample(true, None, key), key);
            assert_eq!(poll(&mut e, 0), Cmd::None);
            assert_eq!(e.sample(true, Some((8, 0, 0)), key), key);
            assert_eq!(poll(&mut e, 8), Cmd::None);
            assert_eq!(poll(&mut e, 0), Cmd::None);
            assert_eq!(e.sample(true, Some((0, 0, 0)), key), key);
            assert_eq!(poll(&mut e, 4), Cmd::None);
        }
    }
}

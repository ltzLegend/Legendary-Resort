use super::*;
use crate::marks::model_key;

/// A game world that records every spawn and removal.
#[derive(Default)]
struct FakeWorld { live: Vec<Handle>, next: u64, refuse: bool, swept: usize, spawns: usize, left: Vec<Point> }

impl World for FakeWorld {
    fn spawn(&mut self, p: &Prop) -> Option<Handle> {
        if self.refuse { return None; }
        self.next += 1;
        self.spawns += 1;
        let h = [self.next, p.key];
        self.live.push(h);
        Some(h)
    }
    fn exists(&mut self, h: Handle) -> bool { self.live.contains(&h) }
    fn delete(&mut self, h: Handle) { self.live.retain(|&x| x != h); }
    fn sweep(&mut self, props: &[Prop]) -> usize {
        self.swept += 1;
        let before = self.left.len();
        self.left.retain(|l| !props.iter().any(|p| p.at.plan_d2(*l) < 0.03 * 0.03));
        before - self.left.len()
    }
}

fn props(n: usize) -> Vec<Prop> {
    (0..n).map(|i| Prop { key: model_key(b"prop_am_chair_stool_01a"), at: point(i as f32, 0., 3.), heading: 0., ground: true }).collect()
}

fn stage(p: &[Prop]) -> Stage {
    let mut m = crate::marks::Marks::EMPTY;
    m.props[..p.len()].copy_from_slice(p);
    m.np = p.len();
    Stage::new(m.props_centre())
}

const HERE: Point = point(2., 1., 4.);

#[test]
fn props_appear_one_a_frame_near_the_player_and_go_when_far() {
    let p = props(5);
    let mut s = stage(&p);
    let mut w = FakeWorld::default();
    let far = point(2. + 500., 1., 4.);
    assert!(!s.tick(&mut w, &p, far, 0, false));
    assert_eq!(w.spawns, 0, "nothing far away");
    let mut frames = 0;
    while s.tick(&mut w, &p, HERE, frames * 16, false) { frames += 1; }
    assert_eq!((frames, w.live.len(), s.live()), (5, 5, 5), "one a frame, then quiet");
    assert_eq!(w.swept, 1);
    // Between NEAR and FAR they stay; past FAR they go.
    let middle = point(2. + 150., 1., 4.);
    s.tick(&mut w, &p, middle, 100, false);
    assert_eq!(w.live.len(), 5);
    s.tick(&mut w, &p, far, 200, false);
    assert!(w.live.is_empty(), "every prop removed");
    assert_eq!(s.removed, 5);
    // Coming back brings them back, without another sweep.
    while s.tick(&mut w, &p, HERE, 300, false) {}
    assert_eq!((w.live.len(), w.swept), (5, 1));
}

#[test]
fn nothing_spawns_while_the_player_is_at_a_game() {
    let p = props(3);
    let mut s = stage(&p);
    let mut w = FakeWorld::default();
    for t in 0..10 { assert!(!s.tick(&mut w, &p, HERE, t * 16, true)); }
    assert_eq!(w.spawns, 0);
    while s.tick(&mut w, &p, HERE, 1000, false) {}
    assert_eq!(w.live.len(), 3);
}

#[test]
fn a_prop_the_game_removed_comes_back_at_the_next_check() {
    let p = props(3);
    let mut s = stage(&p);
    let mut w = FakeWorld::default();
    while s.tick(&mut w, &p, HERE, 0, false) {}
    let gone = w.live.remove(1);
    s.tick(&mut w, &p, HERE, CHECK_MS / 2, false);
    assert_eq!(w.live.len(), 2, "not checked yet");
    while s.tick(&mut w, &p, HERE, CHECK_MS + 10, false) {}
    assert_eq!(w.live.len(), 3);
    assert!(!w.live.contains(&gone));
}

#[test]
fn a_refused_spawn_waits_thirty_seconds() {
    let p = props(2);
    let mut s = stage(&p);
    let mut w = FakeWorld { refuse: true, ..Default::default() };
    assert!(!s.tick(&mut w, &p, HERE, 0, false));
    w.refuse = false;
    assert!(!s.tick(&mut w, &p, HERE, RETRY_MS - 1, false));
    assert_eq!(w.spawns, 0);
    while s.tick(&mut w, &p, HERE, RETRY_MS, false) {}
    assert_eq!((w.live.len(), s.refused), (2, 1));
}

#[test]
fn an_earlier_runs_props_are_swept_from_their_spots_first() {
    let p = props(3);
    let mut s = stage(&p);
    let mut w = FakeWorld { left: vec![p[0].at, p[2].at, point(50., 50., 3.)], ..Default::default() };
    while s.tick(&mut w, &p, HERE, 0, false) {}
    assert_eq!(s.swept_n, 2);
    assert_eq!(w.left, [point(50., 50., 3.)], "only objects on our spots");
}

#[test]
fn clearing_removes_everything_spawned_and_nothing_else() {
    let p = props(4);
    let mut s = stage(&p);
    let mut w = FakeWorld::default();
    w.live.push([999, 0]);
    while s.tick(&mut w, &p, HERE, 0, false) {}
    s.clear(&mut w);
    assert_eq!(w.live, [[999, 0]]);
    assert_eq!(s.live(), 0);
}

#[test]
fn the_timer_wrapping_around_does_not_stop_the_checks() {
    let p = props(1);
    let mut s = stage(&p);
    let mut w = FakeWorld::default();
    let start = u32::MAX - 500;
    while s.tick(&mut w, &p, HERE, start, false) {}
    w.live.clear();
    while s.tick(&mut w, &p, HERE, start.wrapping_add(CHECK_MS + 1), false) {}
    assert_eq!(w.live.len(), 1);
}

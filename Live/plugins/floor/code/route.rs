// Walking directions in site metres, z at the soles. No movement or game calls.
// Next/Waypoints.json, with consecutive straight stretches combined. The bars
// end at the walk-up positions in positions.py instead of the end of the aisle.
use core::ffi::CStr;
type Point = [f32; 3];
const LOWER: f32 = 7.03;
const UPPER: f32 = 12.03;
const SPA: &[Point] = &[
    [25.1875, 10.78, LOWER], [22.13, 10.78, LOWER], [20.33, 10.055, LOWER],
];
const PIT: &[Point] = &[[63., 2.75, LOWER], [69.02, 2.775, LOWER]];
const STAIRS: &[Point] = &[
    [63., 3.35, LOWER], [63.137, 0.2, LOWER],
    [63.137, -5.8, 9.53], [64.624, -5.8, 9.53],
    [64.624, 0.2, UPPER], [64.75, 0.2, UPPER], [66.25, 1., UPPER], [66.25, 2.35, UPPER],
];
const WHEEL: &[Point] = &[
    [71.047, 2.35, UPPER], [71.047, -0.96, UPPER],
    [71.84, -1.28, UPPER], [73.34, -1.28, UPPER],
    [73.81, -2.32, UPPER], [75.70, -2.32, UPPER],
];
const SLOTS: &[Point] = &[
    [61.31, 2.35, UPPER], [61.31, -2.9, UPPER],
    [53.25, -2.90, UPPER],
];
const TABLES: &[Point] = &[
    [71.047, 2.35, UPPER], [71.047, -2.76, UPPER],
    [80.25, -2.90, UPPER],
];
const CASHIER: &[Point] = &[[98.9,14.,LOWER]];
const DESTS: [&[Point]; 6] = [SPA, PIT, WHEEL, SLOTS, TABLES, CASHIER];

#[derive(Default)]
pub struct Route {
    // The first four points depend on the guest's approach. The remaining
    // points already have static storage. Do not duplicate them on the fibre.
    prefix: [Point; 4],
    count: usize,
    step: usize,
    dest: usize,
}

fn distance2(p: Point, q: Point) -> f32 {
    let (x, d) = (p[0]-q[0], p[1]-q[1]);
    x*x + d*d
}

impl Route {
    fn add(&mut self, points: &[Point]) {
        self.prefix[self.count..self.count+points.len()].copy_from_slice(points);
        self.count += points.len();
    }

    fn point(&self, i: usize) -> Point {
        let tail=DESTS[self.dest];
        let split=self.count-tail.len();
        if i>=split {tail[i-split]} else if i<4 {self.prefix[i]} else {STAIRS[i-4]}
    }

    pub fn begin(&mut self, dest: usize, pos: Point) -> bool {
        self.cancel();
        let [x,d,z] = pos;
        if dest >= DESTS.len() || !pos.iter().all(|v| v.is_finite()) {return false}
        self.dest = dest;
        self.add(&[pos]);
        let lobby = (-6.5..=9.7).contains(&x) && (10.0..=19.7).contains(&d);
        let floor = (44.0..=50.5).contains(&x) && (9.0..=16.0).contains(&d);
        let host = distance2(pos,[66.25,2.35,UPPER]) <= 3.5*3.5;
        if (z-LOWER).abs() < 0.65 && (lobby || floor) {
            // Rejoin the gallery along d=14. The floor host sends spa
            // guests west along the same route from the casino entrance.
            self.add(&[[x,14.,LOWER]]);
            if dest == 5 { /* straight along the avenue to the queue */ } else if dest == 0 {
                self.add(&[[25.1875,14.,LOWER]]);
            } else {
                self.add(&[[57.,14.,LOWER], [63.,11.75,LOWER]]);
                if dest >= 2 {self.count+=STAIRS.len()}
            }
        } else if (z-UPPER).abs() < 0.65 && host && (2..=4).contains(&dest) {
            self.add(&[[66.25,2.35,UPPER]]);
        } else {
            self.cancel();
            return false
        }
        self.count+=DESTS[dest].len();
        self.step = 1;
        true
    }

    pub fn active(&self) -> bool {self.step != 0 && self.step < self.count}
    pub fn cancel(&mut self) {self.count = 0; self.step = 0}

    pub fn guide(&mut self, pos: Point, facing: [f32;2]) -> Option<(&'static CStr,u32)> {
        if !self.active() {return None}
        if !pos.iter().chain(&facing).all(|v| v.is_finite()) {
            self.cancel();
            return None
        }
        while self.active() {
            let a = self.point(self.step-1);
            let b = self.point(self.step);
            let dist = distance2(pos,b);
            let rise = b[2]-a[2];
            let (dx,dd) = (b[0]-a[0],b[1]-a[1]);
            let t = (((pos[0]-a[0])*dx + (pos[1]-a[1])*dd) /
                distance2(a,b).max(0.001)).clamp(0.,1.);
            let near = [a[0]+t*dx, a[1]+t*dd, a[2]+t*rise];
            // Don't pick the spatially closest leg. The upper landing is
            // directly above the stair approach, with a return flight between.
            if distance2(near,pos) > 6.*6. || (near[2]-pos[2]).abs() > 1.35 {
                self.cancel();
                return None
            }
            let radius = if self.step+1 == self.count {0.8}
                else if b[2] == LOWER && self.step == 1 {0.7}
                else {0.52};
            // A guest can leave a desk diagonally and still reach the
            // gallery. Do not send them back along the same aisle.
            let rejoined = self.step == 1 && b[2] == LOWER &&
                (pos[1]-14.).abs() <= 0.5 &&
                (pos[0]-b[0])*(self.point(2)[0]-b[0]) > 0.;
            if (dist <= radius*radius || rejoined) && (pos[2]-b[2]).abs() <= 0.45 {
                self.step += 1;
                continue
            }
            let (x,d) = (b[0]-pos[0],b[1]-pos[1]);
            let forward = facing[0]*x + facing[1]*d;
            let right = facing[0]*d - facing[1]*x;
            let text: &CStr = if forward < -right.abs() {
                c"Turn around"
            } else if right > 0.75*forward {
                c"Turn right"
            } else if -right > 0.75*forward {
                c"Turn left"
            } else if right > 0.28*forward {
                c"Bear right"
            } else if -right > 0.28*forward {
                c"Bear left"
            } else if rise > 1. {
                if b[2]==UPPER {c"Climb the second flight"} else {c"Climb the first flight"}
            } else if b[2] == 9.53 {
                c"Cross the landing"
            } else if self.step+1 == self.count {
                match self.dest {
                    0 => c"Ahead to the spa desk",
                    1 => c"Ahead to the public pit",
                    2 => c"Ahead to private roulette",
                    3 => c"Ahead to the slots bar",
                    5 => c"Ahead to the cashier line",
                    _ => c"Ahead to the tables bar",
                }
            } else if b[2] == LOWER && b[1] == 14. && self.step > 1 {
                if self.dest == 0 {c"Follow the gallery to the spa"} else {c"Follow the casino aisle"}
            } else if b[2] == LOWER && self.dest >= 2 && b[1] < 4. {
                c"Ahead to the stairs"
            } else {
                c"Continue ahead"
            };
            // Round the horizontal range upwards, including the last metre.
            let mut metres = 1u32;
            while ((metres*metres) as f32) < dist {metres+=1}
            return Some((text,metres))
        }
        self.cancel();
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_route_preserves_every_leg() {
        let mut r=Route::default();
        for p in [[2.47,13.,LOWER],[47.19,13.55,LOWER],[66.25,2.79,UPPER]] {
            for d in 0..5{
                if p[2]==UPPER && d<2 {continue}
                let mut expected=vec![p];
                if p[2]==UPPER {expected.push([66.25,2.35,UPPER]);}
                else{
                    expected.push([p[0],14.,LOWER]);
                    if d==0{expected.push([25.1875,14.,LOWER]);}
                    else {
                        expected.extend([[57.,14.,LOWER],[63.,11.75,LOWER]]);
                        if d>=2{expected.extend_from_slice(STAIRS);}
                    }
                }
                expected.extend_from_slice(DESTS[d]);
                assert!(r.begin(d,p));
                assert_eq!(r.count,expected.len());
                for (i,v) in expected.iter().enumerate(){assert_eq!(r.point(i),*v)}
            }
        }
    }

    #[test]
    fn guides_all_starts_and_routes_without_skipping_landings() {
        let mut r=Route::default();
        for start in [[-2.807,12.78,LOWER], [1.407,12.78,LOWER],
                      [5.42,12.58,LOWER], [6.85,16.21,LOWER], [48.,14.,LOWER],
                      [66.25,2.79,UPPER]] {
            for dest in 0..5 {
                if start[2] == UPPER && dest<2 {continue}
                assert!(r.begin(dest,start));
                assert_eq!(r.point(r.count-1), *DESTS[dest].last().unwrap());
                let mut first=false;
                let mut second=false;
                let mut turns=0;
                while r.active() {
                    let a=r.point(r.step-1);
                    let b=r.point(r.step);
                    let facing=[b[0]-a[0],b[1]-a[1]];
                    let Some((s,m))=r.guide(a,facing) else {break};
                    assert!(s.to_bytes().is_ascii() && s.to_bytes().len() <= 35);
                    assert!((1..=65).contains(&m));
                    if s==c"Climb the first flight" {first=true}
                    if s==c"Climb the second flight" {assert!(first);second=true}
                    let next=r.point(r.step);
                    r.guide(next,facing);
                    turns+=1;
                    assert!(turns<20)
                }
                assert_eq!(first && second, dest>=2 && start[2]==LOWER);
                assert!(!r.active());
            }
        }
    }

    #[test]
    fn diagonal_from_concierge_keeps_going_towards_the_casino() {
        let mut r=Route::default();
        assert!(r.begin(1,[5.42,12.58,LOWER]));
        assert_eq!(r.guide([8.,14.,LOWER],[1.,0.]), Some((c"Follow the casino aisle",49)));
    }

    #[test]
    fn site_handedness_and_metres() {
        let mut r=Route::default();
        let p=[1.,14.,LOWER];
        assert!(r.begin(0,p));
        assert_eq!(r.guide(p,[0.,-1.]), Some((c"Turn right",25)));
        assert_eq!(r.guide(p,[0., 1.]), Some((c"Turn left",25)));
        assert_eq!(r.guide(p,[-1.,0.]), Some((c"Turn around",25)));
        assert_eq!(r.guide([25.1875,14.,LOWER],[1.,0.]),Some((c"Turn left",4)));
        assert_eq!(r.guide([25.1875,10.78,LOWER],[0.,-1.]),Some((c"Turn left",4)));
    }

    #[test]
    fn dismisses_bad_inputs_detours_and_vertical_shortcuts() {
        let mut r=Route::default();
        for p in [[f32::NAN,14.,LOWER],[9.,14.,UPPER],[77.,1.,LOWER]] {
            assert!(!r.begin(0,p));
        }
        assert!(!r.begin(6,[0.,14.,LOWER]));
        let start=[47.,14.,LOWER];
        for bad in [[0.,14.,LOWER],[47.,f32::INFINITY,LOWER],[64.75,0.2,UPPER]] {
            assert!(r.begin(2,start));
            assert!(r.guide(start,[1.,0.]).is_some());
            assert!(r.guide(bad,[1.,0.]).is_none());
            assert!(!r.active());
        }
        assert!(r.begin(4,start));
        r.cancel();
        assert!(r.guide(start,[1.,0.]).is_none());
    }
}

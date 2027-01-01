//! How he gets onto a machine's chair (and, since 31 December 2026, a card table's) and off it again (30 December 2026; the owner: "when sitting down at slots.. character goes through the chair").
//! The game puts a player onto a seat in one picture and never walked him there. So he goes there himself now: beside the chair, in from its open side, down onto it, with
//! the game's own movements for that, played by name. Those only move his limbs here; where he stands, how high and which way he is turned comes from the lines below. They
//! were laid out for our chair: 58 centimetres wide, its back comes round to the hips, the seat as high as a bar chair's. How high he is was worked out from every picture of
//! the movements: his hips come down as far as the seat and stay there, his feet stand on the floor or hang from there (the movements know a lower chair). For that the game's
//! own helper, which lifts a man whose feet are lower than the middle of him says, has to be off on the way. No calls into the game in this file.
use super::V;
use super::motions::{Kind,Mark};
/// One way. `path`: moment in the movement (seconds), to his right and ahead of the place he sits at (metres), turned to the left (degrees), how high the middle of him is over the floor (metres; he stands at TALL).
pub(crate) struct Way{pub folder:&'static [u8],pub clip:&'static [u8],/** the movement's whole length */pub long:f32,/** from here on it is played */pub from:f32,
 /** until then he may still be on his way from wherever he stood; getting up: from then on he is clear of the chair */pub free:f32,/** he sits, or stands behind the chair */pub till:f32,pub path:&'static [[f32;5]]}
const IN:&[u8]=b"ambient@scenarios@shared@sit@chair@attable@feettogether@handsontable@male_a@average@stand_enter";
const OUT:&[u8]=b"ambient@scenarios@shared@sit@chair@attable@feettogether@handsontable@male_a@average@stand_exit";
const UP:&[u8]=b"ambient@scenarios@shared@sit@barstool@withback@atbar@feettogether@handsontable@male_a@average@stand_enter";
const OFF:&[u8]=b"ambient@scenarios@shared@sit@barstool@withback@atbar@feettogether@handsontable@male_a@average@stand_exit";
/// Machines: in from his left, in from his right, out to the left, out to the right. Bar stools: up from his right, down to the left (their neighbours are 94 centimetres away: he goes through the middle).
pub(crate) static WAYS:[Way;6]=[
 Way{folder:IN,clip:b"enter_back_lside_lf",long:6.67,from:1.10,free:2.10,till:4.40,path:&[[1.10,-0.48,-0.78,0.,1.022],[1.20,-0.482,-0.775,0.,1.024],[1.43,-0.486,-0.676,0.,1.023],[1.73,-0.49,-0.43,0.,1.021],[1.94,-0.492,-0.238,0.,1.021],[2.10,-0.493,-0.111,0.,1.015],[2.25,-0.492,-0.017,0.,1.02],
   [2.40,-0.49,0.036,0.,1.02],[2.55,-0.485,0.042,0.,1.02],[2.73,-0.456,0.039,0.,1.021],[2.88,-0.413,0.036,0.,1.021],[3.03,-0.364,0.031,0.,1.021],[3.17,-0.314,0.027,0.,1.022],[3.33,-0.27,0.023,0.,1.021],
   [3.42,-0.242,0.02,0.,1.],[3.50,-0.215,0.018,0.,0.975],[3.65,-0.16,0.014,0.,0.96],[3.72,-0.133,0.012,0.,0.92],[3.80,-0.104,0.009,0.,0.863],[3.88,-0.077,0.007,0.,0.812],[3.97,-0.049,0.004,0.,0.751],
   [4.04,-0.032,0.002,0.,0.709],[4.12,-0.016,0.001,0.,0.671],[4.20,-0.005,0.,0.,0.645],[4.27,0.,0.,0.,0.633],[4.40,0.,0.,0.,0.633]]},
 Way{folder:IN,clip:b"enter_back_rside_rf",long:6.90,from:0.85,free:1.87,till:3.75,path:&[[0.85,0.537,-0.85,0.,1.022],[1.08,0.534,-0.767,0.,1.025],[1.23,0.53,-0.677,0.,1.022],[1.38,0.525,-0.569,0.,1.021],[1.54,0.515,-0.463,0.,1.021],[1.69,0.505,-0.37,0.,1.017],[1.87,0.495,-0.27,0.,1.021],
   [2.05,0.475,-0.165,0.,1.021],[2.20,0.445,-0.085,0.,1.021],[2.35,0.395,-0.025,0.,1.024],[2.51,0.315,0.012,0.,1.023],[2.69,0.205,0.025,0.,1.023],[2.85,0.11,0.02,0.,1.023],[2.92,0.074,0.015,0.,1.017],
   [3.00,0.04,0.008,0.,0.975],[3.08,0.02,0.003,0.,0.871],[3.17,0.006,0.,0.,0.718],[3.25,0.001,0.,0.,0.615],[3.33,0.,0.,0.,0.578],[3.42,0.,0.,0.,0.596],[3.51,0.,0.,0.,0.609],[3.75,0.,0.,0.,0.633]]},
 Way{folder:OUT,clip:b"exit_back_lside",long:6.43,from:0.80,free:2.95,till:3.95,path:&[[0.80,0.,0.,0.,0.633],[1.02,0.,0.,2.4,0.636],[1.20,0.,0.,16.5,0.647],[1.38,0.,0.,36.3,0.649],[1.55,0.,0.,50.4,0.647],[1.71,0.,0.,52.4,0.647],[1.88,-0.004,0.002,52.4,0.637],[1.95,-0.02,0.006,53.3,0.628],
   [2.03,-0.05,0.012,55.6,0.648],[2.12,-0.102,0.018,60.1,0.73],[2.20,-0.155,0.022,65.2,0.85],[2.28,-0.209,0.023,71.5,0.953],[2.35,-0.255,0.02,77.7,1.009],[2.42,-0.299,0.015,84.4,1.022],
   [2.50,-0.345,0.004,92.5,1.018],[2.65,-0.415,-0.036,108.2,1.021],[2.80,-0.462,-0.102,125.3,1.024],[2.97,-0.5,-0.197,143.7,1.023],[3.14,-0.524,-0.306,160.1,1.022],[3.29,-0.538,-0.405,171.1,1.019],
   [3.45,-0.546,-0.5,178.1,1.013],[3.65,-0.55,-0.605,180.,1.01],[3.83,-0.55,-0.64,180.,1.01],[3.95,-0.55,-0.645,180.,1.022]]},
 Way{folder:OUT,clip:b"exit_back_rside",long:7.20,from:0.80,free:3.00,till:4.75,path:&[[0.80,0.,0.,0.,0.652],[0.92,0.001,0.,0.,0.654],[1.09,0.009,0.002,-6.8,0.653],[1.26,0.027,0.005,-21.,0.65],[1.44,0.05,0.008,-38.1,0.637],[1.58,0.067,0.01,-50.9,0.625],[1.67,0.077,0.012,-58.3,0.618],
   [1.75,0.087,0.014,-64.8,0.637],[1.82,0.098,0.017,-71.,0.675],[1.90,0.115,0.02,-77.8,0.762],[1.97,0.135,0.022,-82.9,0.853],[2.05,0.165,0.024,-87.3,0.942],[2.12,0.2,0.023,-89.1,0.995],
   [2.20,0.245,0.02,-89.9,1.023],[2.38,0.345,0.004,-89.9,1.023],[2.53,0.425,-0.03,-89.9,1.024],[2.70,0.482,-0.08,-89.9,1.024],[2.85,0.508,-0.13,-89.9,1.024],[3.01,0.518,-0.19,-89.9,1.023],
   [3.16,0.523,-0.26,-89.9,1.023],[3.34,0.527,-0.344,-89.9,1.023],[3.49,0.53,-0.416,-89.9,1.021],[3.63,0.53,-0.484,-89.9,1.018],[3.79,0.53,-0.553,-89.9,1.018],[3.93,0.53,-0.611,-90.5,1.023],
   [4.06,0.526,-0.659,-99.5,1.024],[4.24,0.51,-0.721,-124.2,1.024],[4.39,0.492,-0.765,-149.2,1.023],[4.59,0.474,-0.803,-174.9,1.023],[4.75,0.47,-0.809,-180.,1.022]]},
 Way{folder:UP,clip:b"enter_back_rside_rf",long:6.73,from:0.90,free:1.62,till:3.60,path:&[[0.90,0.47,-0.398,-5.5,1.022],[1.15,0.47,-0.326,-9.2,1.022],[1.37,0.47,-0.17,-11.3,1.019],[1.59,0.468,-0.033,-11.2,1.022],[1.82,0.44,0.002,-9.,1.022],[2.04,0.372,0.002,-5.9,1.023],
   [2.26,0.285,0.001,-2.7,1.023],[2.49,0.195,0.,-0.5,1.02],[2.60,0.15,0.,-0.1,1.001],[2.71,0.108,0.,0.,0.971],[2.83,0.069,0.,0.,0.926],[2.96,0.034,0.,0.,0.87],[3.07,0.014,0.,0.,0.825],[3.18,0.003,0.,0.,0.788],
   [3.31,-0.001,0.,0.,0.761],[3.43,0.,0.,0.,0.738],[3.52,0.,0.,0.,0.719],[3.60,0.,0.,0.,0.707]]},
 Way{folder:OFF,clip:b"exit_back_lside",long:7.73,from:2.62,free:5.05,till:6.05,path:&[[2.62,0.,0.,0.,0.718],[2.93,0.,0.,0.,0.719],[3.06,-0.02,0.003,3.3,0.729],[3.18,-0.055,0.007,9.2,0.762],[3.29,-0.112,0.012,18.8,0.805],[3.40,-0.18,0.018,30.4,0.867],[3.50,-0.241,0.023,41.1,0.94],
   [3.61,-0.305,0.027,53.3,0.993],[3.71,-0.356,0.03,64.1,1.015],[3.82,-0.4,0.031,76.,1.022],[4.08,-0.452,0.024,103.8,1.022],[4.33,-0.468,0.008,134.3,1.022],[4.55,-0.47,-0.02,159.1,1.022],
   [4.76,-0.47,-0.062,175.6,1.022],[5.01,-0.47,-0.133,179.9,1.023],[5.22,-0.47,-0.237,180.,1.024],[5.42,-0.47,-0.358,180.,1.022],[5.63,-0.47,-0.485,180.,1.022],[5.85,-0.47,-0.594,180.,1.022],
   [6.05,-0.47,-0.618,180.,1.022]]},
];
/// Which of them a kind of chair has, in or out.
pub(crate) fn choice(k:Kind,out:bool)->&'static [usize]{match (k,out){(Kind::Cabinet,false)=>&[0,1],(Kind::Cabinet,true)=>&[2,3],(Kind::Stool,false)=>&[4],(Kind::Stool,true)=>&[5],(Kind::Table,false)=>&[0,1],(Kind::Table,true)=>&[]}}
/// How high the middle of him is over the floor while he stands.
pub(crate) const TALL:f32=1.022;
/// Where the game has him when he sits: how far ahead of the chair's mark, how high (measured live at 04N1, B02 and table 11).
pub(crate) fn rest(k:Kind)->Option<(f32,f32)>{match k{Kind::Cabinet=>Some((0.050,0.633)),Kind::Stool=>Some((-0.040,0.745)),Kind::Table=>Some((0.,0.685))}}
/// At a card table he can only go in where the next chair on that side stands far enough off: nowhere on the way may he come nearer than CLEAR to the middle of another chair (they are 58 centimetres wide).
/// At blackjack in the middle (96 centimetres between them) and at Hold'em there is room, and past the last chair of a row. Where they stand closer he would walk through his neighbour's chair (60 to 81
/// centimetres: ultimate, baccarat, roulette, some of those upstairs); there the game puts him down as before.
pub(crate) fn room(m:&Mark,way:usize)->bool{
 if m.kind!=Kind::Table{return true}let (r,f)=axes(m.yaw);let w=&WAYS[way];
 super::motions::chairs().filter(|q|q.id==m.id&&q.n!=m.n).all(|q|{let (x,y)=(q.foot[0]-m.foot[0],q.foot[1]-m.foot[1]);let d=[0.9396926*x-0.3420201*y,-0.3420201*x-0.9396926*y];
    let (u,v)=(d[0]*r[0]+d[1]*r[1],d[0]*f[0]+d[1]*f[1]);(0..=40).all(|k|{let p=w.along(w.from+(w.till-w.from)*k as f32/40.);(p[0]-u).hypot(p[1]-v)>CLEAR})})
}
const CLEAR:f32=0.42;
/// How high the way is here for this kind of chair: a table's seat is five centimetres higher than a machine's.
fn lifted(k:Kind,way:&Way,h:f32)->f32{let (Kind::Table,Some((_,sits)))=(k,rest(k)) else{return h};let low=way.path[way.path.len()-1][4];TALL-(TALL-h)*(TALL-sits)/(TALL-low)}
fn soft(x:f32)->f32{let x=x.clamp(0.,1.);x*x*(3.-2.*x)}
impl Way{
 /// The way at a moment of the movement: right, ahead, turned, height. A smooth line through the places.
 pub fn along(&self,s:f32)->[f32;4]{
    let p=self.path;let n=p.len();let s=s.clamp(p[0][0],p[n-1][0]);let k=p.windows(2).position(|w|s<=w[1][0]).unwrap_or(n-2);let (a,b)=(p[k],p[k+1]);let h=b[0]-a[0];let u=(s-a[0])/h;
    let lean=|i:usize,c:usize|if i==0||i+1==n{0.}else{(p[i+1][c]-p[i-1][c])/(p[i+1][0]-p[i-1][0])};
    let (uu,uuu)=(u*u,u*u*u);std::array::from_fn(|c|{let c=c+1;let v=(2.*uuu-3.*uu+1.)*a[c]+(uuu-2.*uu+u)*h*lean(k,c)+(3.*uu-2.*uuu)*b[c]+(uuu-uu)*h*lean(k+1,c);v})
 }
 pub fn arrives(&self)->bool{self.path[0][4]>0.9}
}
/// The chair's own directions in the world's plan: to the right of who sits there, and ahead of him.
fn axes(yaw:f32)->([f32;2],[f32;2]){let (s,c)=yaw.sin_cos();([c,s],[-s,c])}
/// One way being gone: whose chair, where he came from.
#[derive(Clone,Copy)]
pub(crate) struct Going{pub way:&'static Way,pub mark:&'static Mark,/** the moment he entered the way at */pub enter:f32,/** how much faster than life */pub pace:f32,/** his own place less the way's, his own turn less the chair's */pub off:[f32;2],pub turn:f32,/** how high he was, if not as he should be */pub high:f32}
/// Where he is to be: in the world, how high the middle of him is, which way he looks (radians, the game's own count).
#[derive(Clone,Copy,Debug,PartialEq)]
pub(crate) struct Stand{pub at:V,pub yaw:f32}
fn round(a:f32)->f32{let t=std::f32::consts::TAU;let a=a.rem_euclid(t);if a>t/2.{a-t}else{a}}
impl Going{
 /// `foot`: the chair's mark in the world. `at`, `yaw`: where he is now. None: he is too far from this way.
 pub fn start(way:&'static Way,mark:&'static Mark,foot:V,at:V,yaw:f32)->Option<Self>{
    let (ahead,_)=rest(mark.kind)?;let (r,f)=axes(mark.yaw);let d=[at[0]-foot[0],at[1]-foot[1]];let own=[d[0]*r[0]+d[1]*r[1],d[0]*f[0]+d[1]*f[1]-ahead];
    let (mut enter,mut best)=(way.from,f32::MAX);
    if way.arrives(){for k in 0..=20{let s=way.from+(way.free-way.from)*k as f32/20.;let p=way.along(s);let far=(own[0]-p[0]).hypot(own[1]-p[1])+0.22*(s-way.from);if far<best{best=far;enter=s}}}
    let p=way.along(enter);let off=[own[0]-p[0],own[1]-p[1]];let far=off[0].hypot(off[1]);if far>if way.arrives(){REACH}else{0.45}{return None}
    let pace=if !way.arrives(){1.20}else if far<0.25{1.30}else if far<0.50{1.18}else{1.05};
    Some(Going{way,mark,enter,pace,off,turn:round(yaw-mark.yaw),high:at[2]-foot[2]})
 }
 pub fn far(&self)->f32{self.off[0].hypot(self.off[1])}
 /// The place in the world where he enters the way: what he walks to when he stands farther than WALKS from it.
 pub fn goal(&self,foot:V)->V{let (ahead,_)=rest(self.mark.kind).unwrap_or((0.,TALL));let p=self.way.along(self.enter);let (r,f)=axes(self.mark.yaw);[foot[0]+r[0]*p[0]+f[0]*(p[1]+ahead),foot[1]+r[1]*p[0]+f[1]*(p[1]+ahead),foot[2]]}
 /// How much of where he came from still counts at this moment.
 fn left(&self,s:f32)->f32{let until=if self.way.arrives(){self.way.free.max(self.enter+0.45)}else{self.enter+0.5};1.-soft((s-self.enter)/(until-self.enter))}
 fn place(&self,s:f32)->[f32;2]{let p=self.way.along(s);let l=self.left(s);[p[0]+self.off[0]*l,p[1]+self.off[1]*l]}
 pub fn stand(&self,foot:V,s:f32)->Stand{
    let (ahead,_)=rest(self.mark.kind).unwrap_or((0.,TALL));let p=self.way.along(s);let q=self.place(s);let (r,f)=axes(self.mark.yaw);let (u,v)=(q[0],q[1]+ahead);
    // where he has farther to go than the movement does he turns the way he goes, or his feet would slide
    let h=0.05;let (a,b)=(self.way.along(s+h),self.place(s+h));let (v0,v1)=([a[0]-p[0],a[1]-p[1]],[b[0]-q[0],b[1]-q[1]]);let (n0,n1)=(v0[0].hypot(v0[1]),v1[0].hypot(v1[1]));
    let bend=if self.way.arrives()&&n0>0.004&&n1>0.004{((v0[0]*v1[1]-v0[1]*v1[0]).atan2(v0[0]*v1[0]+v0[1]*v1[1])).clamp(-1.0,1.0)*soft((n0-0.004)/0.012)*(1.-soft((s-self.way.free+0.25)/0.35))}else{0.};
    let mine=1.-soft((s-self.enter)/0.55);let ease=soft((s-self.enter)/0.40);let turn=p[2].to_radians()+bend*ease+round(self.turn-self.way.along(self.enter)[2].to_radians())*mine;
    let tall=lifted(self.mark.kind,self.way,p[3]);let high=tall+(self.high-lifted(self.mark.kind,self.way,self.way.along(self.enter)[3]))*(1.-soft((s-self.enter)/0.30));
    Stand{at:[foot[0]+r[0]*u+f[0]*v,foot[1]+r[1]*u+f[1]*v,foot[2]+high],yaw:round(self.mark.yaw+turn)}
 }
}
/// Farther than this from a way he does not take it (metres).
pub(crate) const REACH:f32=1.60;
/// From farther than this he walks up to it on his own feet first.
pub(crate) const WALKS:f32=0.42;
/// A place beside the chair where somebody else would be in his way: right and ahead of the mark.
pub(crate) fn beside(way:usize)->[f32;2]{if WAYS[way].path.iter().any(|p|p[1]< -0.3){[-0.50,-0.30]}else{[0.50,-0.30]}}
#[cfg(test)]mod sitdown_tests{
 use super::*;use super::super::motions::mark;
 fn chair()->&'static Mark{mark(b"04N1",0).unwrap()}
 const FOOT:V=[10.,20.,7.];
 fn from(right:f32,ahead:f32,turn:f32)->(V,f32){let m=chair();let (r,f)=axes(m.yaw);([FOOT[0]+r[0]*right+f[0]*ahead,FOOT[1]+r[1]*right+f[1]*ahead,FOOT[2]+TALL],m.yaw+turn)}
 fn own(p:V)->[f32;2]{let m=chair();let (r,f)=axes(m.yaw);let d=[p[0]-FOOT[0],p[1]-FOOT[1]];[d[0]*r[0]+d[1]*r[1],d[0]*f[0]+d[1]*f[1]]}
 #[test]fn every_way_begins_and_ends_where_it_should(){
    for (k,w) in WAYS.iter().enumerate(){
       assert!(w.from>=w.path[0][0]&&w.till<=w.path[w.path.len()-1][0]+1e-4&&w.till<w.long&&w.from<w.free&&w.free<w.till,"{k}");assert!(w.path.windows(2).all(|p|p[1][0]>p[0][0]));
       let (a,b)=(w.along(w.from),w.along(w.till));let sits=|p:[f32;4]|p[0].abs()<0.002&&p[1].abs()<0.002&&(0.60..0.73).contains(&p[3]);let stands=|p:[f32;4]|p[0].abs()>0.44&&(p[3]-TALL).abs()<0.003;assert!(w.path.iter().all(|p|(0.57..1.03).contains(&p[4])),"{k}");
       assert_eq!(w.arrives(),matches!(k,0|1|4));if w.arrives(){assert!(stands(a)&&sits(b),"{k}: {a:?} {b:?}")}else{assert!(sits(a)&&stands(b),"{k}: {a:?} {b:?}")}
    }
 }
 #[test]fn he_never_stands_in_the_chair(){
    // the chair's back and its wings: 29 cm to either side, from 42 cm behind the mark's middle to 10 cm behind it
    for (k,w) in WAYS.iter().enumerate(){let mut s=w.from;while s<w.till{let p=w.along(s);let y=p[1]+0.05;if p[3]>0.92&&(-0.42..-0.06).contains(&y){assert!(p[0].abs()>0.42,"{k} at {s}: {p:?}")}s+=0.02}}
 }
 #[test]fn he_moves_like_a_man(){
    for (right,ahead,turn) in [(0.,-1.0,0.),(-0.5,-0.8,0.3),(0.4,-1.1,-0.4),(-0.7,-0.1,0.9),(0.6,-0.3,-0.7),(0.1,-1.4,0.1)]{
       for w in [&WAYS[0],&WAYS[1],&WAYS[4]]{let (at,yaw)=from(right,ahead,turn);let Some(g)=Going::start(w,chair(),FOOT,at,yaw) else{panic!("{right} {ahead}")};
          // he walks to it from farther away, and stops within a hand's breadth or two of it
          let g=if g.far()>WALKS{let q=g.goal(FOOT);let near=[q[0]+(at[0]-q[0])*0.2/g.far(),q[1]+(at[1]-q[1])*0.2/g.far(),at[2]];Going::start(w,chair(),FOOT,near,yaw).unwrap()}else{g};let at=if g.far()>0.21{at}else{let s=g.stand(FOOT,g.enter);s.at};
          let first=g.stand(FOOT,g.enter);assert!((0..3).all(|i|(first.at[i]-at[i]).abs()<1e-3)&&round(first.yaw-yaw).abs()<1e-3,"{first:?} {at:?} {yaw}");
          let mut old=first;let mut s=g.enter;let dt=0.016;while s<w.till{s+=dt*g.pace;let q=g.stand(FOOT,s);let v=(q.at[0]-old.at[0]).hypot(q.at[1]-old.at[1])/dt;assert!(v<2.4,"{right} {ahead}: {v} m/s at {s}");
             assert!(round(q.yaw-old.yaw).abs()/dt<7.5,"{right} {ahead}: turns {} at {s}",round(q.yaw-old.yaw)/dt);assert!((q.at[2]-old.at[2]).abs()/dt<2.6);old=q}
          let end=own(old.at);assert!(end[0].abs()<0.003&&(end[1]-0.050).abs()<0.003&&(old.at[2]-FOOT[2]-w.path[w.path.len()-1][4]).abs()<0.004&&round(old.yaw-chair().yaw).abs()<0.01,"{end:?} {old:?}")}
    }
 }
 #[test]fn he_gets_up_from_where_he_sits(){
    for w in [&WAYS[2],&WAYS[3],&WAYS[5]]{let m=chair();let (r,f)=axes(m.yaw);let at=[FOOT[0]+f[0]*0.04+r[0]*0.,FOOT[1]+f[1]*0.04+r[1]*0.,FOOT[2]+0.610];let g=Going::start(w,m,FOOT,at,m.yaw).unwrap();
       let mut old=g.stand(FOOT,g.enter);assert!((0..3).all(|i|(old.at[i]-at[i]).abs()<1e-3));let mut s=g.enter;while s<w.till{s+=0.016*g.pace;let q=g.stand(FOOT,s);assert!((q.at[0]-old.at[0]).hypot(q.at[1]-old.at[1])/0.016<1.6&&(q.at[2]-old.at[2]).abs()/0.016<2.6);old=q}
       assert!((old.at[2]-FOOT[2]-TALL).abs()<0.002&&own(old.at)[0].abs()>0.44)}
 }
 #[test]fn from_the_other_end_of_the_room_there_is_no_way(){let (at,yaw)=from(0.,-2.4,0.);assert!(Going::start(&WAYS[0],chair(),FOOT,at,yaw).is_none());
    for k in [Kind::Cabinet,Kind::Stool,Kind::Table]{for out in [false,true]{for &w in choice(k,out){assert_eq!(WAYS[w].arrives(),!out);assert!(rest(k).is_some())}}assert_eq!(rest(k).is_none(),choice(k,false).is_empty())}}
 #[test]fn at_a_table_he_goes_in_where_there_is_room(){
    let open=|id:&[u8],n:u8|{let m=super::super::motions::mark(id,n).unwrap();[room(m,0),room(m,1)]};let mut ways=0;let mut all=0;
    for m in super::super::motions::chairs(){all+=1;if room(m,0)||room(m,1){ways+=1}
       // whoever goes in there comes nowhere near the next chair's column, and ends on his own seat
       for k in [0,1]{if !room(m,k){continue}let (r,f)=axes(m.yaw);let w=&WAYS[k];let at=|s:f32|{let p=w.along(s);[r[0]*p[0]+f[0]*p[1],r[1]*p[0]+f[1]*p[1]]};let mut s=w.from;while s<w.till{let q=at(s);
          for o in super::super::motions::chairs().filter(|o|o.id==m.id&&o.n!=m.n){let (x,y)=(o.foot[0]-m.foot[0],o.foot[1]-m.foot[1]);let d=[0.9396926*x-0.3420201*y,-0.3420201*x-0.9396926*y];
             assert!((q[0]-d[0]).hypot(q[1]-d[1])>CLEAR-0.01,"{} {} way {k} at {s}: {:.2} from chair {}",String::from_utf8_lossy(m.id),m.n,(q[0]-d[0]).hypot(q[1]-d[1]),o.n)}s+=0.05}
          let foot=[0.,0.,7.];let g=Going{way:w,mark:m,enter:w.from,pace:1.,off:[0.;2],turn:0.,high:TALL};let e=g.stand(foot,w.till);assert!((e.at[2]-7.685).abs()<0.003&&e.at[0].hypot(e.at[1])<0.004,"{e:?}");assert!((g.stand(foot,w.from).at[2]-7.-TALL).abs()<0.004)}
    }
    assert!(open(b"11",3).iter().any(|&b|b),"{:?}",open(b"11",3));assert!(ways*3>all*2,"{ways} of {all}");
 }
}

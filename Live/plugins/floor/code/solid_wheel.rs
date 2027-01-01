// The roulette table as it is played. The dealer takes the ball out of its pocket, holds it at the rim while bets go down, spins it
// with his fingers, waves the bets off, sets the marker on the number, sweeps what lost into the tray and pays what won. Every bet
// is real chips. The turning wheel, the running ball and the sign belong to the wheel plugin (LegendaryRoulette47 in my own
// build): it is told when the ball is in his hand and where on the rim his hand lets it go. What a spin lands on was settled
// before the ball runs, as it always was; nothing here has a say in it.
// Places are the cloth's metres (u to the dealer's left, v toward him, height over the cloth), times real milliseconds since the
// guest sat down.
/// Where the ball lies in its pocket and where it runs, from the wheel's middle; how high it runs.
const POCKET:f32=0.257;const RIM:f32=0.4105;const RIM_UP:f32=0.0465;
/// One turn of the wheel, counter-clockwise seen from above.
const TURN_MS:u32=3750;
/// The chip tray: its middle, and where swept chips go over its edge. Where the marker stands between two spins.
const TRAY_U:f32=-0.35;const TRAY_V:f32=0.505;const EDGE:(f32,f32)=(0.012,0.432);const MARKER:(f32,f32)=(0.30,0.470);
/// Where he stands when he spins the ball, and between two things.
const BY_WHEEL:(f32,f32)=(-0.46,0.900);const BETWEEN:(f32,f32)=(-0.24,0.950);
/// The rim as seen from the wheel's middle, in degrees from "to his left" counter-clockwise: he waits with the ball over the first,
/// draws back to the second, lets go at the third and follows it to the fourth.
const HELD:f32=72.;const BACK_TO:f32=92.;const LETS_GO:f32=60.;const FOLLOWS:f32=30.;
/// When the hand lets go after it began, how long the last second bets are called off before the ball rests.
const FLICK:f32=450.;const OFF:f32=4300.;
/// How far before him a hand gets on the felt (from the line he stands on, at the shoulder), and how far his back bends for it.
const REACH:f32=0.80;const DEEP:f32=46.;
/// So long a thing slides over the felt from his fingers to its place, or to them.
const SKIM:f32=190.;
/// The sound of a run, by its length in milliseconds (sounds/tables, made for these wheels).
const RUNS:[(u32,&str);17]=[(8500,"ball_run_8500_1"),(8500,"ball_run_8500_2"),(8500,"ball_run_8500_3"),(8500,"ball_run_8500_4"),(8250,"ball_run_8250_1"),(8000,"ball_run_8000_1"),(7750,"ball_run_7750_1"),(7500,"ball_run_7500_1"),(7250,"ball_run_7250_1"),(7000,"ball_run_7000_1"),(6750,"ball_run_6750_1"),(6500,"ball_run_6500_1"),(6250,"ball_run_6250_1"),(6000,"ball_run_6000_1"),(5750,"ball_run_5750_1"),(5500,"ball_run_5500_1"),(5250,"ball_run_5250_1")];
pub const BALL:u32=0x10;pub const DOLLY:u32=0x11;const BET:u32=0x20000;const PAID:u32=0x30000;
/// The wheel's rim, its bowl and turret, the tray and the colour chips beside the wheel: no hand goes into any of them.
pub fn stands_wheel(hub:f32,u:f32,v:f32)->f32{
 let edge=|out:f32|1.-swing((out/0.020).clamp(0.,1.));let out=|p:f32,half:f32|(p.abs()-half).max(0.);
 let (x,y)=(u-hub,v);let r=x.hypot(y);
 let bowl=if r<0.055{0.192}else if r<0.205{blend(0.192,0.016,swing((r-0.055)/0.150))}else if r<0.300{0.0}else if r<0.428{blend(0.004,0.037,(r-0.300)/0.128)}else if r<0.456{0.070}else{0.070*edge(r-0.456)};
 let tray=0.026*edge(out(u-TRAY_U,0.278).hypot(out(v-0.520,0.088)));
 let a=y.atan2(x).to_degrees();let side=0.068*edge((r-0.80).max(0.505-r).max(0.).hypot(r*(a-37.).max(-17.-a).max(0.).to_radians()));
 bowl.max(tray).max(side)
}
/// Where somebody stands, from mark to mark, slow at both ends.
#[derive(Clone,Debug,Default)]
struct Walk(Vec<(f32,(f32,f32))>);
impl Walk{
 fn to(&mut self,from:f32,t:f32,at:(f32,f32)){let is=self.at(from);while self.0.last().is_some_and(|m|m.0>=from-1.){self.0.pop();}self.0.push((from,is));self.0.push((t.max(from+1.),at))}
 fn at(&self,t:f32)->(f32,f32){
    let m=&self.0;let i=m.iter().position(|q|q.0>t);
    let i=match i{None=>return m.last().map_or(BETWEEN,|q|q.1),Some(0)=>return m[0].1,Some(i)=>i-1};
    let k=swing((t-m[i].0)/(m[i+1].0-m[i].0));(blend(m[i].1.0,m[i+1].1.0,k),blend(m[i].1.1,m[i+1].1.1,k))
 }
}
#[derive(Clone,Copy,Debug,PartialEq)]
enum Look{Wheel,Felt(f32,f32),Guest}
#[derive(Clone,Copy,Debug,PartialEq,Default)]
enum Orb{/** it lies in its pocket and turns with the wheel */#[default]Pocket,/** his hand takes it at this time */Taking(f32),/** he throws, and lets go at this time */Throw(f32),Running}
/// Where the marker is: at its place beside the tray, in his hand from one place to another between two times, on a number.
#[derive(Clone,Copy,Debug,PartialEq,Default)]
enum Mark47{#[default]Rest,Carried{from:(f32,f32),to:(f32,f32),up:f32,lift:f32,put:f32},On((f32,f32),f32)}
/// A bet of the round that is being settled.
#[derive(Clone,Copy,Debug)]
struct Wager{spot:usize,at:(f32,f32),sum:u32,/** what comes on top when it won, 0: lost */win:u32,/** the hand gets to it: sweeps it away, or takes its winnings from the tray */hand:f32,/** and is done */done:f32}
#[derive(Default)]
pub struct Croupier{
 table:&'static str,zero:f64,hub:f32,yaw:f32,l:Track,r:Track,walk:Walk,look:Vec<(f32,Look)>,orb:Orb,lies:(u8,f32),known:bool,mark:Mark47,
 round:bool,betting:bool,sat:bool,called:f32,due:f32,landed:Option<f32>,sweep:(f32,f32),old:Vec<Wager>,cleared:Option<f32>,fresh:Vec<(usize,u32,f32)>,told:Vec<String>,/** for his voice: 1 the bets are open, 2 closed, 3 the number */calls:Vec<(u8,u8)>,/** what is to be heard: when, which file, how loud */din:Vec<(f32,&'static str,f32)>,takes:usize,off:bool,/** when the ball comes into his hand, and whether the wheel knows */take:f32,taken:bool,/** where he really stands: he follows the plan like a man of weight */feet:[Soft;2],last:f32,
}
/// The way fingers point from an elbow beside a body that stands at `body`.
fn from_elbow(arm:usize,body:(f32,f32),at:P3)->f32{let e=(body.0+if arm==0{0.31}else{-0.31},body.1-0.02);(at[0]-e.0).atan2((e.1-at[1]).max(0.05)).to_degrees()*0.86}
fn hand_at(arm:usize,body:(f32,f32),at:P3,more:f32,pitch:f32,roll:f32,hold:Hold)->Hand{Hand{at,yaw:(from_elbow(arm,body,at)+more).clamp(-78.,78.),pitch,roll,hold:held_as(hold)}}
/// A flat hand over the felt, and one that lies on its edge and pushes.
const SPREAD:Hold=Hold{curl:[[6.,8.,4.],[7.,9.,4.],[9.,11.,5.],[12.,13.,6.]],thumb:[-6.,14.,10.,12.,8.],tip:[0.4,0.6,0.]};
impl Croupier{
 fn ms(&self,real:f64)->f32{(real-self.zero) as f32}
 /// A point over the wheel: degrees and metres from its middle.
 fn round_it(&self,deg:f32,r:f32,up:f32)->P3{let (s,c)=deg.to_radians().sin_cos();[self.hub+r*c,r*s,up]}
 /// Where the pocket of a number is at a moment of the game's clock, in degrees.
 fn pocket(&self,ring:&[u8],n:u8,clock:u32)->f32{
    let k=ring.iter().position(|&x|x==n).unwrap_or(0) as f32;
    (self.yaw+360.*((clock%TURN_MS) as f32/TURN_MS as f32-k/ring.len() as f32)).rem_euclid(360.)
 }
 fn rests(&self)->[Hand;2]{let b=BETWEEN;[hand_at(0,b,[0.115,0.470,0.012],-6.,-22.,-14.,REST),hand_at(1,b,[-0.690,0.560,0.012],4.,-22.,14.,REST)]}
 /// A hand at a moment. One that rests goes along with him.
 fn there(&self,q:&Track,t:f32)->Option<Hand>{self.with(q,t,self.walk.at(t))}
 fn with(&self,q:&Track,t:f32,b:(f32,f32))->Option<Hand>{let h=q.at(t)?;let k=q.idle(t);Some(h.moved([(b.0-BETWEEN.0)*k,(b.1-BETWEEN.1)*k*0.5,0.]))}
 fn l_at(&self,t:f32)->Option<Hand>{self.there(&self.l,t)}
 fn r_at(&self,t:f32)->Option<Hand>{self.there(&self.r,t)}
 /// A new way begins where the hand is: at rest it still goes along with him until it leaves.
 fn begin(&mut self,arm:usize,t:f32){
    let rest=self.rests()[arm];let (place,before)=if arm==0{(self.l_at(t),self.l_at(t-12.))}else{(self.r_at(t),self.r_at(t-12.))};
    // a hand on its way goes on from there without a stop
    let moves=place.zip(before).is_some_and(|(a,b)|len3(sub3(a.at,b.at))>0.0009);let q=if arm==0{&mut self.l}else{&mut self.r};
    if q.idle(t)>0.999{let h=q.at(t).unwrap_or(rest);q.home(t,h,0.)}else if moves{q.past(t,place.unwrap_or(rest))}else{q.stop(t,place.unwrap_or(rest),0.)}
 }
 /// One of a few takes of a sound, never the same twice in a row.
 fn hear_(&mut self,at:f32,of:&[&'static str],loud:f32){self.takes+=1;self.din.push((at,of[self.takes%of.len()],loud))}
 /// The ball runs for so long: the take that is just as long or a little shorter, so that it falls among the frets when the eye sees it.
 fn hear_run(&mut self,t:f32,left:f32){
    let long=RUNS.iter().map(|r|r.0 as f32).filter(|&l|l<=left+12.).fold(RUNS[RUNS.len()-1].0 as f32,f32::max);
    let of:Vec<&'static str>=RUNS.iter().filter(|r|r.0 as f32==long).map(|r|r.1).collect();self.din.retain(|q|!q.1.starts_with("ball_run"));self.hear_(t+(left-long).max(0.),&of,0.80);
 }
 fn gaze_at(&mut self,t:f32,l:Look){self.look.retain(|q|q.0<t);self.look.push((t,l))}
 /// Both hands rest and he stands between wheel and layout.
 fn sit(&mut self,id:&'static str,ring:&[u8],real:f64){
    let cloth=Cloth::of(id);
    *self=Self{table:id,zero:real,hub:hub(ring.len()),orb:Orb::Pocket,..Self::default()};
    // the wheel plugin's own zero (its heading in the world), seen from the cloth
    let own=if id=="T01"{-20.}else{160.};self.yaw=(own-cloth.map_or(0.,|c|c.heading(1.,0.).to_degrees())).rem_euclid(360.);
    let [l,r]=self.rests();self.l.home(0.,l,0.);self.r.home(0.,r,0.);self.walk.0.push((0.,BETWEEN));self.look.push((0.,Look::Guest));
 }
 /// The right hand gets the ball out of its pocket as it comes by, and holds it at the rim. `clock`: the game's clock at `now`.
 fn fetch(&mut self,ring:&[u8],now:f32,clock:u32){
    let from=now.max(self.lies.1+150.);let free=self.r.0.last().map_or(from,|m|m.t).min(from+1600.).max(from);let start=if self.r.0.last().is_some_and(|m|m.t>from){free}else{from};
    // the first moment after he can be there that the pocket passes in front of him
    let at=|t:f32|self.pocket(ring,self.lies.0,clock.wrapping_add((t-now).max(0.) as u32));
    let mut t=start+620.;for _ in 0..TURN_MS/10{let a=at(t);if (44.0..58.0).contains(&a){break}t+=10.}
    let b=BY_WHEEL;
    let lie=|t:f32,up:f32|{let a=at(t);self.round_it(a,POCKET,up)};
    let grip=|p:P3,h:Hold|hand_at(1,b,p,-4.,-50.,16.,h);
    let marks=[(t-300.,grip(add3(lie(t-60.,0.092),[0.012,0.020,0.]),OPEN)),(t-60.,grip(lie(t-60.,0.012),OPEN)),(t+70.,grip(lie(t+70.,0.003),PINCH)),(t+170.,grip(add3(lie(t+150.,0.030),[0.,0.006,0.]),PINCH)),
       (t+430.,hand_at(1,b,self.round_it(74.,0.345,0.118),-2.,-38.,18.,PINCH))];
    // he waits over the wheel until it comes
    let over=hand_at(1,b,self.round_it(62.,0.330,0.128),-4.,-44.,16.,OPEN);
    self.begin(1,start);if t-start>1250.{self.r.stop(start+640.,over,0.040);self.r.stop(t-420.,over,0.)}for (t,h) in marks{self.r.past(t,h)}self.r.stop(t+1050.,self.waits(),0.030);
    self.walk.to(start,(start+560.).min(t-80.),b);self.gaze_at(start,Look::Wheel);self.gaze_at(t+500.,Look::Guest);self.orb=Orb::Taking(t);self.take=t;self.taken=false;
 }
 /// The hand with the ball on the rim, its fingers along the way the ball will go.
 fn at_rim(&self,deg:f32,over:f32,hold:Hold)->Hand{let p=self.round_it(deg,RIM-0.004,RIM_UP+over);hand_at(1,BY_WHEEL,p,10.,-34.,24.,hold)}
 /// With the ball over the edge of the wheel, a moment before he spins it.
 fn over_rim(&self)->Hand{hand_at(1,BY_WHEEL,self.round_it(HELD,0.500,0.098),4.,-30.,22.,PINCH)}
 /// Waiting for the bets, the ball in his fingers: the hand lies where it always rests. Until 30 Dec 2026 he held it out over the wheel's
 /// edge for as long as bets went down, twenty seconds with a stretched arm (the owner: "Dealer in roulette still needs attention").
 fn waits(&self)->Hand{hand_at(1,BETWEEN,[-0.690,0.560,0.036],4.,-22.,14.,PINCH)}
 /// He spins it. Returns when it leaves his fingers.
 fn throw(&mut self,start:f32)->f32{
    let go=start+FLICK;
    self.begin(1,start);self.r.stop(start+260.,self.at_rim(BACK_TO,0.003,PINCH),0.);self.r.past(go,self.at_rim(LETS_GO,0.001,PINCH));
    self.r.past(go+105.,self.at_rim(FOLLOWS+10.,0.040,OPEN));self.r.stop(go+330.,self.at_rim(FOLLOWS+4.,0.110,OPEN),0.);
    let rest=self.rests()[1];self.r.home(go+1050.,rest,0.050);
    self.walk.to(start,start+90.,BY_WHEEL);self.walk.to(go+260.,go+1150.,BETWEEN);self.gaze_at(start-100.,Look::Wheel);self.gaze_at(go+2300.,Look::Felt(0.45,-0.15));self.gaze_at(go+3300.,Look::Wheel);
    self.orb=Orb::Throw(go);go
 }
 /// "No more bets": the left hand passes flat over the whole layout.
 fn wave(&mut self,t:f32){
    let b=(0.10,0.930);let over=|u:f32,v:f32,h:f32|hand_at(0,b,[u,v,h],-4.,-8.,-6.,SPREAD);
    // over the part of the layout that lies before him, his arm half bent: nobody dives across a table to say that (until 30 Dec 2026 the
    // hand began a metre to his left, and he hung over the table for it)
    self.walk.to(t,t+520.,b);
    self.begin(0,t);self.l.stop(t+600.,over(0.62,0.440,0.190),0.040);self.l.past(t+960.,over(0.46,0.380,0.170));self.l.past(t+1220.,over(0.28,0.390,0.170));self.l.stop(t+1500.,over(0.12,0.450,0.180),0.);
    self.l.home(t+2100.,self.rests()[0],0.020);self.walk.to(t+1650.,t+2350.,BETWEEN);
    self.walk.to(t,t+640.,b);self.walk.to(t+1300.,t+2250.,BETWEEN);self.gaze_at(t,Look::Felt(0.60,-0.12));self.gaze_at(t+1650.,Look::Wheel);
 }
 /// "Place your bets": the open left hand shows the layout.
 fn invite(&mut self,t:f32,b:(f32,f32)){
    let show=|u:f32,v:f32|hand_at(0,b,[b.0+u,b.1+v,0.135],8.,4.,-150.,SPREAD);
    self.begin(0,t);self.l.stop(t+460.,show(0.34,-0.520),0.030);self.l.stop(t+980.,show(0.60,-0.560),0.020);self.l.stop(t+1180.,show(0.61,-0.562),0.);self.l.home(t+1760.,self.rests()[0],0.030);
    self.gaze_at(t+100.,Look::Guest);
 }
 /// Where he stands so that this hand gets to a place without lying on the table.
 fn body_for(arm:usize,at:(f32,f32))->(f32,f32){((at.0+if arm==0{-0.17}else{0.17}).clamp(-0.46,0.98),(at.1+0.92).clamp(0.660,0.950))}
 /// The place nearest to `p` that this hand gets to from where he stands for it, with his back bent no further than a dealer's bends.
 /// Beyond it the hand stops, and what it holds or pushes slides the rest of the way over the felt. Until 30 Dec 2026 he bent 64
 /// degrees for the far side of the layout and lay on the table with both arms out, seconds at a time (the owner: "Dealer in roulette
 /// still needs attention").
 fn within(arm:usize,p:(f32,f32))->(f32,f32){
    let b=Self::body_for(arm,p);let s=(b.0+if arm==0{0.17}else{-0.17},b.1);let d=(p.0-s.0).hypot(p.1-s.1);
    if d<=REACH{p}else{(s.0+(p.0-s.0)*REACH/d,s.1+(p.1-s.1)*REACH/d)}
 }
 /// The left hand carries the marker from one place to another.
 fn carry_marker(&mut self,t:f32,from:(f32,f32),to:(f32,f32),up:f32)->f32{
    let far=|a:(f32,f32),b:(f32,f32)|(a.0-b.0).hypot(a.1-b.1);let here=self.l_at(t).unwrap_or(self.rests()[0]);
    let (b0,b1)=(Self::body_for(0,from),Self::body_for(0,to));let take=t+330.+330.*far((here.at[0],here.at[1]),from).min(1.2);let put=take+150.+470.+620.*far(from,to).min(1.2);
    let grip=|b:(f32,f32),p:(f32,f32),h:f32,hold:Hold|{let p=Self::within(0,p);hand_at(0,b,[p.0,p.1,h],-4.,-34.,-20.,hold)};
    let (z0,z1)=if matches!(self.mark,Mark47::On(..)){(up,0.)}else{(0.,up)};
    self.begin(0,t);self.l.stop(take,grip(b0,from,z0+0.046,OPEN),0.045);self.l.stop(take+130.,grip(b0,from,z0+0.040,PINCH),0.);
    self.l.stop(put,grip(b1,to,z1+0.041,PINCH),0.070);self.l.stop(put+110.,grip(b1,to,z1+0.050,OPEN),0.);
    self.walk.to(t,take-190.,b0);self.walk.to(take+20.,put-180.,b1);self.gaze_at(t,Look::Felt(from.0,from.1));self.gaze_at(take+90.,Look::Felt(to.0,to.1));
    self.mark=Mark47::Carried{from,to,up:if z1>0.||z0==0.{z1}else{0.},lift:take+130.,put};self.din.push((put-12.,"roulette_dolly",0.75));put+110.
 }
 /// The left hand gathers what lost and takes it over the tray's edge. Returns when it is gone.
 fn gather(&mut self,t:f32)->f32{
    let mut lost:Vec<usize>=(0..self.old.len()).filter(|&i|self.old[i].win==0).collect();if lost.is_empty(){self.sweep=(t,t);return t}
    let far=|a:(f32,f32),b:(f32,f32)|(a.0-b.0).hypot(a.1-b.1);lost.sort_by(|&a,&b|far(self.old[b].at,EDGE).total_cmp(&far(self.old[a].at,EDGE)));
    let way:f32=lost.windows(2).map(|w|far(self.old[w[0]].at,self.old[w[1]].at)).sum::<f32>()+far(self.old[*lost.last().unwrap()].at,EDGE);
    let first=self.old[lost[0]].at;let here=self.l_at(t).unwrap_or(self.rests()[0]);let start=t+380.+560.*far((here.at[0],here.at[1]),first).min(1.3);let long=(way/1.05*1000.).clamp(520.,2900.);
    let push=|p:(f32,f32),more:f32|{let b=Self::body_for(0,p);let p=Self::within(0,p);hand_at(0,b,[p.0+0.036,p.1-0.020,0.030],more,-10.,-72.,SPREAD)};
    self.begin(0,t);self.l.stop(start,push(first,-10.),0.060);self.walk.to(t,start-180.,Self::body_for(0,first));self.gaze_at(t,Look::Felt(first.0,first.1));
    let mut gone=0.;let mut last=first;let mut told=start;
    for &i in &lost{let p=self.old[i].at;gone+=far(last,p);last=p;let when=start+40.+(long-40.)*gone/way.max(0.05);self.old[i].hand=when;
       if when-told>170.{self.l.past(when,push(p,-10.));self.walk.0.push((when-140.,Self::body_for(0,p)));told=when}}
    let end=(start+long).max(told+190.);self.l.stop(end,push((EDGE.0-0.02,EDGE.1),-20.),0.);self.l.stop(end+90.,push((EDGE.0-0.05,EDGE.1+0.015),-24.),0.014);
    self.walk.0.push((end-60.,(-0.12,0.950)));self.l.home(end+520.,self.rests()[0],0.040);
    for &i in &lost{self.old[i].done=end}self.sweep=(start,end);self.din.push((start+30.,"chips_take",0.70));self.hear_(end-20.,&["chip_tray_1","chip_tray_2"],0.62);end+90.
 }
 /// The right hand takes the winnings out of the tray and sets them down beside the bet, one after another.
 fn pay(&mut self,mut t:f32)->f32{
    let won:Vec<usize>=(0..self.old.len()).filter(|&i|self.old[i].win>0).collect();
    for (n,&i) in won.iter().enumerate(){
       if n>=3{let (a,b)=(self.old[won[2]].hand,self.old[won[2]].done);self.old[i].hand=a;self.old[i].done=b;continue}
       let w=self.old[i];let slot=(TRAY_U+channel(w.win)*0.95,TRAY_V);let to=beside(w.at);let far=(slot.0-to.0).hypot(slot.1-to.1);let here=self.r_at(t).unwrap_or(self.rests()[1]);
       let b0=(slot.0.clamp(-0.40,-0.10)+0.10,0.940);let b1=Self::body_for(1,to);let chip=|b:(f32,f32),p:(f32,f32),h:f32,hold:Hold|hand_at(1,b,[p.0,p.1,h],0.,-30.,14.,hold);let set=Self::within(1,to);
       let take=t+300.+300.*((here.at[0]-slot.0).hypot(here.at[1]-slot.1)).min(1.2);let put=take+120.+370.+600.*far.min(1.4);
       self.begin(1,t);self.r.stop(take,chip(b0,slot,0.036,OPEN),0.030);self.r.stop(take+110.,chip(b0,slot,0.034,PINCH),0.);
       self.r.stop(put,chip(b1,set,0.020,PINCH),0.070);self.r.stop(put+110.,chip(b1,set,0.032,OPEN),0.);
       self.walk.to(t,take-180.,b0);self.walk.to(take+20.,put-190.,b1);self.gaze_at(t,Look::Felt(slot.0,slot.1));self.gaze_at(take+100.,Look::Felt(to.0,to.1));
       self.old[i].hand=take+110.;self.old[i].done=put+60.;self.hear_(take+20.,&["chip_tray_1","chip_tray_2"],0.45);self.hear_(put-20.,&["chips_stack_1","chips_stack_2","chips_cut_1"],0.75);t=put+130.;
    }
    if !won.is_empty(){self.r.home(t+560.,self.rests()[1],0.050);self.walk.to(t,t+620.,BETWEEN)}
    t
 }
 /// The next picture. `now`: the even clock, `clock`: the game's own, both in ms. `alive`: a dealer is there to do it.
 pub fn turn(&mut self,v:&Public,w:crate::news::Wheel,now:f64,clock:u32,chair:u8,alive:bool,out:&mut Vec<Prop>)->Option<Stance>{
    let Face::Wheel(ring,_)=&v.face else{return None};let cloth=Cloth::of(v.id)?;self.told.clear();
    if self.table!=v.id||now-self.zero>3_600_000.||now<self.zero{self.sit(v.id,ring,now);self.told.push(format!("{{\"id\":\"{}\",\"e\":\"open\"}}",v.id));self.betting=w.betting;return None}
    let t=self.ms(now);
    // where the ball is, as the wheel plugin says when somebody sits down
    if !self.known{if let Some((n,left))=heard(v.id){self.known=true;self.lies=(n,t+left as f32)}else if t>900.{self.known=true;self.lies=(ring[0],t)}}
    let spots=v.placed.len();let spot_of=|n:u8|{let core=if ring.len()==37{49}else{51};match n{0=>12,37=>13,m=>core-37+m as usize}};
    let mask=|k:usize|if ring.len()==37{resort_games::single::mask(k as u8)}else{resort_games::roulette::mask(k as u8)};
    // ---- what happened since the last picture
    if w.round&&!self.round{
       self.round=true;self.called=t;self.due=t+w.left as f32;self.landed=None;self.off=false;self.old.clear();self.cleared=None;self.fresh.clear();
       if alive{
          // with the marker still in his hand he puts it down first
          let back=if let Mark47::Carried{put,..}=self.mark{(put+110.-t).clamp(0.,2100.)}else{0.};
          let ready=match self.orb{Orb::Taking(at)=>at+800.,_=>t+30.}.max(t+back+if back>0.{420.}else{0.}).min(t+2600.);
          if !matches!(self.orb,Orb::Taking(_)){let s=t+back;self.take=s+200.;self.taken=false;let h=self.over_rim();self.begin(1,s);self.r.stop(s+420.,h,0.050);self.walk.to((s-160.).max(t),s+430.,BY_WHEEL);self.throw(s+440.);}
          else{let start=ready.max(t+30.);self.take=self.take.min(start);if back>0.{self.walk.to((t+back-160.).max(t),start,BY_WHEEL)}
             let h=self.over_rim();self.begin(1,start);self.r.stop(start+430.,h,0.040);self.throw(start+440.);}
       }else{self.orb=Orb::Running;self.hear_run(t,w.left as f32);self.told.push(format!("{{\"id\":\"{}\",\"e\":\"spin\",\"n\":{},\"ms\":{}}}",v.id,w.number,w.left.max(1)))}
    }
    if let (Orb::Throw(go),true)=(self.orb,self.round){if t>=go||!alive{
       let from=(cloth.heading(1.,0.)+LETS_GO.to_radians()).rem_euclid(std::f32::consts::TAU);
       self.hear_run(t,w.left as f32);
       self.told.push(format!("{{\"id\":\"{}\",\"e\":\"spin\",\"n\":{},\"ms\":{},\"from\":{}}}",v.id,w.number,w.left.max(1),((from*1000.) as u32).min(6283)));self.orb=Orb::Running;
    }}
    if self.round&&!self.off&&t>self.due-OFF{self.off=true;if alive{self.wave(t);self.calls.push((2,0))}}
    if !w.round&&self.round{
       self.round=false;self.landed=Some(t);self.lies=(w.number,t);self.orb=Orb::Pocket;self.calls.push((3,w.number));self.told.push(format!("{{\"id\":\"{}\",\"e\":\"result\",\"n\":{}}}",v.id,w.number));
       self.old=v.placed.iter().enumerate().filter(|q|*q.1>0).filter_map(|(k,&sum)|{let at=lies_at(k,spots)?;let m=mask(k);let hit=m&(1<<w.number)!=0;
          Some(Wager{spot:k,at,sum,win:if hit{sum*if m.count_ones()==5{6}else{36/m.count_ones().max(1)-1}}else{0},hand:f32::MAX,done:f32::MAX})}).collect();
       let k=spot_of(w.number);let on=lies_at(k,spots).unwrap_or((0.,0.));let up=self.old.iter().find(|q|q.spot==k).map_or(0.,|q|high(q.sum));
       self.gaze_at(t,Look::Wheel);
       if alive{
          let a=self.carry_marker(t+430.,MARKER,on,up);let b=self.gather(a+40.);let c=self.pay(b.max(a)+60.);
          // nothing to sweep: the hand that set the marker down goes home by itself
          if self.sweep.0>=self.sweep.1{self.l.home(a+640.,self.rests()[0],0.045)}
          // The marker stays on the number until the next bets, and he straightens up meanwhile. The ball he takes only when the
          // marker is back: with the ball at the wheel and the marker at 36 his arms were a table apart (seen 22 Dec 2026).
          self.walk.to(c+40.,c+780.,BETWEEN);self.gaze_at(c+300.,Look::Guest);
       }else{self.mark=Mark47::On(on,up);for q in &mut self.old{q.hand=t+700.;q.done=t+1200.}self.sweep=(t+700.,t+1200.)}
    }
    if w.betting&&!self.betting{
       self.told.push(format!("{{\"id\":\"{}\",\"e\":\"open\"}}",v.id));self.calls.push((1,0));self.cleared=Some(t);self.landed=None;
       if alive{
          let mut free=t;
          // caught while he still pays: the rest slides over to the guest, and that hand goes home first
          if self.orb==Orb::Pocket&&self.r.0.last().is_some_and(|m|m.t>t+60.){let h=self.rests()[1];self.begin(1,t);self.r.home(t+640.,h,0.050)}
          match self.mark{Mark47::On(at,up)=>{free=self.carry_marker(t,at,MARKER,up);}
             Mark47::Carried{to,up,put,..} if to!=MARKER=>{if t>put{self.mark=Mark47::On(to,up)}else{self.mark=Mark47::On(to,0.)}free=self.carry_marker(t,to,MARKER,if t>put{up}else{0.})}
             _=>{}}
          // back at the wheel he shows them the layout, and then the ball is next, if he does not have it yet
          self.walk.to((free-90.).max(t),free+720.,BY_WHEEL);self.invite(free+60.,BY_WHEEL);
          let busy=match self.orb{Orb::Taking(at)=>at>t+1500.,Orb::Pocket=>true,_=>false};
          if busy{let from=free+640.;self.fetch(ring,from,clock.wrapping_add((from-t) as u32))}
       }else{self.mark=Mark47::Rest}
    }
    self.betting=w.betting;
    // he sat down to a table with nothing going on: the ball first
    if alive&&w.betting&&self.known&&self.orb==Orb::Pocket&&self.landed.is_none(){self.fetch(ring,t+80.,clock.wrapping_add(80));if !self.sat{self.sat=true}}
    if matches!(self.orb,Orb::Taking(_)|Orb::Throw(_)){if t>=self.take&&!self.taken{self.taken=true;self.told.push(format!("{{\"id\":\"{}\",\"e\":\"take\"}}",v.id))}}
    if let Mark47::Carried{to,up,put,..}=self.mark{if t>=put+110.{self.mark=if to==MARKER{Mark47::Rest}else{Mark47::On(to,up)}}}
    // ---- hands, back and eyes
    let plan=self.walk.at(t);let dt=((t-self.last)/1000.).clamp(0.,0.1);self.last=t;
    if self.feet[0].x==0.&&self.feet[1].x==0.{self.feet=[Soft{x:plan.0,v:0.},Soft{x:plan.1,v:0.}]}
    let stand=(self.feet[0].to(plan.0,8.5,dt),self.feet[1].to(plan.1,8.5,dt));
    let hands=[self.with(&self.l,t,stand)?,self.with(&self.r,t,stand)?];let soon=[self.l_at(t+LEAD)?,self.r_at(t+LEAD)?];
    for q in [&mut self.l,&mut self.r]{while q.0.len()>3&&q.0[2].t<t{q.0.remove(0);}}while self.walk.0.len()>2&&self.walk.0[1].0<t{self.walk.0.remove(0);}while self.look.len()>1&&self.look[1].0<t{self.look.remove(0);}
    let guest=((chair.clamp(1,4) as f32-1.)*0.604-0.51,-0.95);
    let look=match self.look.first().map_or(Look::Guest,|l|l.1){Look::Wheel=>[self.hub+0.10,0.10,0.02],Look::Felt(u,v)=>[u,v,0.],
       // while bets go down his eyes are on the layout, and now and then on the guest
       Look::Guest=>if (t%6200.)<2300.{[guest.0,guest.1,0.42]}else{let k=(t%6200.-2300.)/3900.;[0.15+0.75*k,-0.16,0.]}};
    let mut held=[None;2];let mut follow=[None;24];let mut n=0;let mut add=|key:u32,arm:u8,firm:f32|if n<24{follow[n]=Some((key,arm,firm));n+=1};
    // ---- the ball in his fingers
    if matches!(self.orb,Orb::Taking(_)|Orb::Throw(_))&&t>=self.take{out.push(ball_at(cloth,hands[1].at));held[1]=Some(Held{key:BALL,arm:1,firm:swing((t-self.take)/120.)})}
    // ---- the marker
    let put_=|at:(f32,f32),h:f32|Prop{key:DOLLY,thing:Thing::Dolly,at:cloth.site(at.0,at.1,h),turn:[0.,0.,cloth.heading(0.,1.)]};
    match self.mark{Mark47::Rest=>out.push(put_(MARKER,0.)),Mark47::On(at,h)=>out.push(put_(at,h)),
       Mark47::Carried{from,to,up,lift,put}=>{let z0=if to==MARKER{self.l.at(lift).map_or(0.,|h|(h.at[2]-0.040).max(0.))}else{0.};
          let (near0,near1)=(Self::within(0,from),Self::within(0,to));let mix=|a:(f32,f32),b:(f32,f32),k:f32|(blend(a.0,b.0,k),blend(a.1,b.1,k));
          if t<lift{out.push(put_(mix(from,near0,swing((t-lift+SKIM)/SKIM)),z0))}else if t>=put{out.push(put_(mix(near1,to,swing((t-put)/SKIM)),up))}
          else{let h=hands[0].at;out.push(put_((h[0],h[1]),(h[2]-0.040).max(0.)));held[0]=Some(Held{key:DOLLY,arm:0,firm:swing((t-lift)/90.)*(1.-swing((t-put+80.)/80.))})}}}
    // ---- the money
    let line=(1.,0.);
    if w.betting||w.round{for (k,&sum) in v.placed.iter().enumerate(){if sum==0{continue}let Some(at)=lies_at(k,spots) else{continue};
       let i=self.fresh.iter().position(|q|q.0==k).unwrap_or_else(||{self.fresh.push((k,0,t));self.fresh.len()-1});if self.fresh[i].1!=sum{if self.fresh[i].1==0||sum<self.fresh[i].1{self.fresh[i].2=t}self.fresh[i].1=sum}
       let k_=((t-self.fresh[i].2)/150.).clamp(0.,1.);pile(out,cloth,BET+k as u32*16,(at.0,at.1,if w.betting{0.045*(1.-k_)*(1.-k_)}else{0.}),line,sum)}}
    self.fresh.retain(|q|v.placed.get(q.0).copied().unwrap_or(0)>0);
    let gone=self.cleared.map(|c|swing((t-c)/430.));if gone.is_some_and(|k|k>=1.){self.old.clear();self.cleared=None}
    if self.landed.is_some()||gone.is_some(){for (i,q) in self.old.iter().enumerate(){
       let key=if gone.is_some(){BET+0x8000}else{BET}+q.spot as u32*16;let away=gone.unwrap_or(0.);
       if q.win==0{
          if t>=q.done+70.{continue}
          let mut p=[q.at.0,q.at.1,0.];
          if t>=q.hand&&alive{
             // in front of his palm, closer and closer together, and over the edge
             let h=hands[0].at;let row=i as f32;let near=[h[0]-0.050-0.040*((i%3) as f32),h[1]-0.045+0.040*(((i/3)%4) as f32)+0.004*row.sin(),0.];
             let first=self.l.at(q.hand).map_or(h,|h|h.at);let own=[h[0]+q.at.0-first[0],h[1]+q.at.1-first[1],0.];let k=swing((t-q.hand)/300.);p=blend3(own,near,k);add(key,0,swing((t-q.hand)/260.));
             p[2]=-0.030*swing((t-q.done+40.)/110.);
          }
          let p=blend3(p,[EDGE.0,EDGE.1,-0.02],away);pile(out,cloth,key,(p[0],p[1],p[2]),line,q.sum)
       }else{
          let own=(guest.0,-0.600);let go=|a:(f32,f32)|(blend(a.0,own.0,away),blend(a.1,own.1,away));let a=go(q.at);if away<0.97{pile(out,cloth,key,(a.0,a.1,0.),line,q.sum)}
          if t>=q.hand-30.&&away<0.97{
             let to=beside(q.at);let key=key-BET+PAID;
             if t<q.done&&alive&&self.old.iter().filter(|o|o.win>0).take_while(|o|o.spot!=q.spot).count()<3{let h=hands[1].at;pile(out,cloth,key,(h[0],h[1],(h[2]-0.020).max(0.)),line,q.win);add(key,1,swing((t-q.hand)/80.)*(1.-swing((t-q.done+70.)/70.)))}
             else if t>=q.done{let set=Self::within(1,to);let k=swing((t-q.done)/SKIM);let b=go((blend(set.0,to.0,k),blend(set.1,to.1,k)));pile(out,cloth,key,(b.0,b.1,0.),line,q.win)}
          }
       }
    }}
    // also while nobody is there yet: it is this that calls him to work
    let busy=self.r.0.last().is_some_and(|m|m.t>t)||self.l.0.last().is_some_and(|m|m.t>t);
    Some(Stance{hands,soon,look,held:held[1],chips:None,stoop:if busy{9.}else{4.5},salon:false,also:held[0],follow,wheel:Some(self.hub),stand:Some(stand),deep:DEEP})
 }
 pub fn told(&mut self)->Vec<String>{std::mem::take(&mut self.told)}
 pub fn calls(&mut self)->Vec<(u8,u8)>{std::mem::take(&mut self.calls)}
 /// The sounds that are due by the last picture.
 pub fn heard(&mut self)->Vec<(&'static str,f32)>{let t=self.last;let mut out=Vec::new();self.din.retain(|q|{let due=q.0<=t;if due&&t-q.0<400.{out.push((q.1,q.2))}!due});out}
}
/// How the guest sees a wheel table: from over his own head, for he stands there (his hair is 0.87 m over the cloth, 0.90 m in front of its middle; from the
/// chair's height of before it covered the numbers 7 to 21 and the box he was betting on, seen live 30 Dec 2026). The whole layout, the wheel on his left, the
/// number board and the dealer are in the picture. Holding the left trigger he bends over to the wheel. Site metres, and the width of view.
pub fn wheel_view(id:&str,near:bool)->Option<([f32;3],[f32;3],f32)>{
 if !wheel(id){return None}let c=Cloth::of(id)?;
 Some(if near{(c.site(-0.80,-0.66,0.74),c.site(-0.93,0.05,0.0),47.)}else{(c.site(-0.04,-1.15,2.01),c.site(-0.04,0.13,0.0),56.)})
}
fn ball_at(cloth:Cloth,p:P3)->Prop{Prop{key:BALL,thing:Thing::Ball,at:cloth.site(p[0],p[1],p[2]),turn:[0.;3]}}
/// Where a bet's chips lie: on its spot, and for the outside bets at the side of the box that is nearer to him.
fn lies_at(k:usize,spots:usize)->Option<(f32,f32)>{cell(k,spots).map(|(u,v)|(u,if v< -0.28{v+0.038}else{v}))}
fn beside(at:(f32,f32))->(f32,f32){(at.0-0.044,at.1+0.004)}
/// How high a bet stands, up to its first column's full height.
fn high(sum:u32)->f32{let (mut left,mut n)=(sum,0);for &w in VALUES.iter(){n+=left/w;left%=w}n.min(20) as f32*CHIP_THICK}
/// What the wheel plugin said about the ball when the guest sat down: the number it lies on (or will) and in how many ms.
static HEARD:std::sync::Mutex<Option<(String,u8,u32)>>=std::sync::Mutex::new(None);
pub fn hear(json:&str){
 let word=|k:&str|json.split(&format!("\"{k}\":")).nth(1).map(|s|s.trim_start_matches('"').chars().take_while(|c|c.is_ascii_alphanumeric()).collect::<String>());
 if let (Some(id),Some(n),Some(ms))=(word("id"),word("n").and_then(|s|s.parse().ok()),word("ms").and_then(|s|s.parse().ok())){if let Ok(mut h)=HEARD.lock(){*h=Some((id,n,ms))}}
}
fn heard(id:&str)->Option<(u8,u32)>{let mut h=HEARD.lock().ok()?;if h.as_ref().is_some_and(|q|q.0==id){h.take().map(|q|(q.1,q.2))}else{None}}

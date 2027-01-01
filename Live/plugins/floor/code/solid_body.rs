// The whole dealer, not only his hands: how far he leans and turns, where he looks, how he holds his fingers. How he works
// comes from a dealer of ten years (22 Dec 2026): after a hand the left hand goes back to the shoe and covers the next card;
// while a player decides, the right hand points down at the hand whose turn it is.
// All angles are degrees, all places the cloth's metres (u to the guest's right, v toward the dealer, height over the cloth).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Grip{Rest,Flat,Pinch,Point}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Stance{pub tips:[Spot3;2],pub grips:[Grip;2],pub look:Spot3,pub sharp:[bool;2]}
/// On the next card at the shoe's mouth; beside the chip rack while bets go down.
const COVER:Spot3=(0.500,0.322,0.034);
const BY_RACK:Spot3=(-0.185,0.330,0.012);
impl Board{
 /// What the dealer of the player's table does at time `t` (the deal's own clock); `real` is the clock on the wall.
 pub fn stance(&self,v:&Public,t:u32,real:u32,chair:u8)->Option<Stance>{
    if !v.single{return None}
    let (hand,wager)=blackjack_anchors(v.id.starts_with('T'),chair);
    let up=unit((hand.0-wager.0,hand.1-wager.1));let right=(up.1,-up.0);
    let face=(wager.0-0.36*up.0,wager.1-0.36*up.1,0.44);
    let [l,mut r]=self.dealer_hands(v,t,chair);if r.is_none(){r=self.clearing(v,t)}
    let mut s=Stance{tips:[l.unwrap_or(COVER),r.unwrap_or(BY_RACK)],grips:[Grip::Flat,Grip::Rest],look:face,sharp:[l.is_some(),r.is_some()]};
    if let Some(p)=r{s.grips[1]=Grip::Pinch;s.look=(p.0,p.1,0.)}else if let Some(p)=l{s.look=(p.0,p.1,0.)}
    let settling=matches!(v.state,State::Result{..});
    if v.state==State::Playing&&r.is_none(){
       // Whose turn it is: his finger is over that hand until the guest has decided. A small tap now and then asks again.
       let rows=match &v.face{Face::Hands(rows)=>rows.as_slice(),_=>&[]};
       let j=rows.iter().position(|q|q.label=="Playing").unwrap_or(1);
       let lane=if rows.len()>2{if j==1{-0.062}else{0.062}}else{0.};
       let beat=(real%5200) as f32;let tap=|at:f32|{let k=(beat-at)/300.;if (0.0..1.0).contains(&k){(std::f32::consts::PI*k).sin()}else{0.}};
       let dip=0.018*(tap(3900.)+tap(4260.));
       s.tips[1]=(hand.0+right.0*lane+up.0*0.070,hand.1+right.1*lane+up.1*0.070,0.062-dip);
       s.grips[1]=Grip::Point;
       // he looks at the guest, and down at the cards in between
       if (real%5200)>3500{s.look=(hand.0,hand.1,0.)}
    }else if settling&&r.is_none()&&l.is_none(){
       s.look=if (real%4000)<2600{face}else{(hand.0,hand.1,0.)}
    }else if v.state==State::Betting{
       // bets are open: his eyes go along the seats and come back to this guest
       let k=(real%9000) as f32;let sweep=if k<5200.{None}else{Some(-0.7+1.4*((k-5200.)/3800.))};
       if let Some(u)=sweep{s.look=(u,-0.35+0.25*u*u,0.10)}
    }
    Some(s)
 }
}
/// The dealer's own measures (metres over the floor, forward is toward the guests), read from the figure in the game on
/// 21 Dec 2026: three joints of the back, the shoulders, the arm from shoulder to wrist.
const BACK:[(f32,f32);3]=[(0.008,1.121),(0.015,1.182),(0.027,1.249)];
const SHOULDERS:(f32,f32,f32)=(0.186,0.018,1.484);
pub const ARM:f32=0.548;
type P3=[f32;3];
/// Lean and turn of one joint of the back applied to a point: first about the upright axis (+ to his left, the shoe), then forward.
fn bend(p:P3,joint:P3,lean:f32,turn:f32,back:bool)->P3{
 let (sl,cl)=lean.to_radians().sin_cos();let (st,ct)=turn.to_radians().sin_cos();
 let q=[p[0]-joint[0],p[1]-joint[1],p[2]-joint[2]];
 let forward=|q:P3|[q[0],q[1]*cl-q[2]*sl,q[1]*sl+q[2]*cl];let forward_=|q:P3|[q[0],q[1]*cl+q[2]*sl,-q[1]*sl+q[2]*cl];
 let left=|q:P3|[q[0]*ct-q[1]*st,q[0]*st+q[1]*ct,q[2]];let left_=|q:P3|[q[0]*ct+q[1]*st,-q[0]*st+q[1]*ct,q[2]];
 let q=if back{forward_(left_(q))}else{left(forward(q))};
 [q[0]+joint[0],q[1]+joint[1],q[2]+joint[2]]
}
/// The dealer's back: where he stands (u,v) and how much each of the three joints leans and turns.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Back{pub at:(f32,f32),pub lean:f32,pub turn:f32}
impl Back{
 fn joint(&self,i:usize)->P3{[self.at.0,self.at.1+BACK[i].0,BACK[i].1]}
 /// Where a point of his upper body goes when he leans and turns (heights over the floor).
 pub fn carry(&self,mut p:P3)->P3{for i in (0..3).rev(){p=bend(p,self.joint(i),self.lean,self.turn,false)}p}
 /// Which point has to be reached for before the lean so that the hand ends at `p` after it.
 pub fn before(&self,mut p:P3)->P3{for i in 0..3{p=bend(p,self.joint(i),self.lean,self.turn,true)}p}
 /// Shoulder (0 his left, on the shoe's side) without lean and turn.
 pub fn shoulder(&self,arm:usize)->P3{[self.at.0+if arm==0{SHOULDERS.0}else{-SHOULDERS.0},self.at.1+SHOULDERS.1,SHOULDERS.2]}
 /// The wrist's target for the game's own arm solver: undone by the lean, and never further than the arm goes.
 pub fn wrist(&self,arm:usize,p:P3)->P3{
    let q=self.before(p);let s=self.shoulder(arm);let d=[q[0]-s[0],q[1]-s[1],q[2]-s[2]];
    let r=(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt();let k=(ARM/r.max(1e-3)).min(1.);
    [s[0]+d[0]*k,s[1]+d[1]*k,s[2]+d[2]*k]
 }
 /// The lean and turn (per joint) that bring both wrists into reach.
 pub fn wanted(at:(f32,f32),wrists:[P3;2])->(f32,f32){
    let b=Back{at,lean:0.,turn:0.};
    let short=|arm:usize|{let s=b.shoulder(arm);let w=wrists[arm];((w[0]-s[0]).powi(2)+(w[1]-s[1]).powi(2)+(w[2]-s[2]).powi(2)).sqrt()-0.49};
    let (l,r)=(short(0).max(0.),short(1).max(0.));
    let lean=(6.+l.max(r)*150.).min(31.);let turn=(2.+r*66.-l*52.).clamp(-14.,21.);
    (lean/3.,turn/3.)
 }
}
/// Turns of head and joints to look at `to` from where his head is, given what the back already does. (to his left, down)
pub fn gaze(back:&Back,to:P3)->(f32,f32){
 let head=back.carry([back.at.0,back.at.1-0.03,1.655]);
 let (du,ahead)=(to[0]-head[0],head[1]-to[1]);let far=du.hypot(ahead).max(0.05);
 let yaw=du.atan2(ahead).to_degrees();let down=(head[2]-to[2]).atan2(far).to_degrees();
 (((yaw-3.*back.turn)*0.72).clamp(-52.,52.),((down-3.*back.lean)*0.74).clamp(-14.,38.))
}
/// Flex of every finger joint: [index, middle, ring, little] x [knuckle, middle joint], then the thumb toward the palm.
pub fn fingers(g:Grip)->[f32;9]{match g{
 Grip::Rest=>[-12.,-16.,-15.,-18.,-18.,-20.,-20.,-20.,4.],
 Grip::Flat=>[-3.,-6.,-3.,-6.,-5.,-8.,-7.,-9.,6.],
 Grip::Pinch=>[-26.,-30.,-28.,-34.,-38.,-42.,-44.,-44.,20.],
 Grip::Point=>[8.,10.,-65.,-75.,-65.,-75.,-65.,-75.,25.],
}}
#[cfg(test)]
mod body_tests{
 use super::*;
 fn far(a:P3,b:P3)->f32{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()}
 #[test]fn what_the_lean_carries_away_is_brought_back(){
    for (lean,turn) in [(0.,0.),(5.,2.),(8.,-4.),(6.,5.6)]{
       let b=Back{at:(0.02,0.65),lean,turn};
       for p in [[-0.1,0.2,1.0],[0.45,0.4,1.05],[0.,0.6,1.5]]{assert!(far(b.before(b.carry(p)),p)<1e-5);assert!(far(b.carry(b.before(p)),p)<1e-5)}
    }
 }
 #[test]fn leaning_goes_to_the_guests_and_turning_to_the_shoe(){
    // measured in the game: 15 degrees on the middle joint took the right hand from (-0.279,0.500,1.116) to (-0.276,0.541,1.020)
    let q=bend([-0.279,0.500,1.116],[0.,0.846,1.181],15.,0.,false);assert!(far(q,[-0.276,0.541,1.020])<0.02,"{q:?}");
    let head=Back{at:(0.,0.65),lean:5.,turn:0.}.carry([0.,0.62,1.655]);assert!(head[1]<0.56);
    let left=Back{at:(0.,0.65),lean:0.,turn:5.}.carry([0.,0.4,1.4]);assert!(left[0]>0.04);
 }
 #[test]fn no_arm_is_longer_than_it_is(){
    let b=Back{at:(0.,0.65),lean:8.,turn:3.};
    for arm in 0..2{for p in [[0.,-0.4,0.95],[0.9,0.1,1.0],[-0.8,0.2,1.0]]{assert!(far(b.wrist(arm,p),b.shoulder(arm))<ARM+1e-4)}}
 }
 #[test]fn a_far_card_makes_him_lean_and_a_near_one_does_not(){
    let near=Back::wanted((0.,0.65),[[0.42,0.45,1.05],[-0.18,0.45,1.03]]);let far_=Back::wanted((0.,0.65),[[0.42,0.45,1.05],[0.,0.02,1.03]]);
    assert!(far_.0>near.0+2.&&far_.1>near.1,"{near:?} {far_:?}");assert!(3.*far_.0<=31.1);
 }
 #[test]fn he_looks_down_at_cards_and_level_at_a_guest(){
    let b=Back{at:(0.,0.65),lean:3.,turn:1.};let cards=gaze(&b,[0.,-0.22,0.9]);let guest=gaze(&b,[0.,-0.75,1.35]);
    assert!(cards.1>15.&&guest.1<12.,"{cards:?} {guest:?}");assert!(gaze(&b,[0.8,-0.2,1.0]).0>20.&&gaze(&b,[-0.8,-0.2,1.0]).0< -20.);
 }
 #[test]fn he_covers_the_shoe_and_points_at_the_hand_in_play(){
    let mut b=Board::new();b.station="12";
    let rows=vec![CardRow::new("Dealer",&[12,0]),CardRow::new("Your hand",&[8,7])];
    let mut v=Public{single:true,placed:vec![],face:Face::Hands(rows),title:"Blackjack",id:"12",state:State::Playing,age:0,limit:(10,500),bet:25,paid:0,stake:25,chip:25,
       result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]};
    let s=b.stance(&v,90_000,1000,3).unwrap();
    assert_eq!(s.tips[0],COVER);assert_eq!(s.grips,[Grip::Flat,Grip::Point]);
    let (hand,_)=blackjack_anchors(false,3);assert!((s.tips[1].0-hand.0).abs()<0.01&&(s.tips[1].1-hand.1-0.07).abs()<0.01&&s.tips[1].2>0.04);
    v.state=State::Betting;let s=b.stance(&v,90_000,1000,3).unwrap();assert_eq!(s.tips,[COVER,BY_RACK]);
 }
}

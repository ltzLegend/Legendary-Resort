//! Live-chair choreography. A logical session is never proof that the body moved.
//! This module has no wallet, camera or engine imports. Only a fresh physical A can
//! prime a tap. A lost target, Back, timeout or input owner change consumes it.
use super::{V,Id,square,gap};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Kind {Table,Cabinet,Stool}
#[derive(Clone,Copy,Debug)]
pub(crate) struct Mark{
 pub id:&'static [u8],pub n:u8,pub foot:V,pub yaw:f32,pub kind:Kind,pub cushion:f32,
}
include!("marks.rs");
pub(crate) fn mark(id:&[u8],n:u8)->Option<&'static Mark>{
 MARKS.iter().find(|m|m.id==id && m.n==n)
}
/// Every chair at a table.
pub(crate) fn chairs()->impl Iterator<Item=&'static Mark>{MARKS.iter().filter(|m|m.kind==Kind::Table)}
impl Mark{
 pub fn action(self)->u64{match self.kind{
  Kind::Table=>0x3E5C6B0D, // sit@chair@attable
  Kind::Cabinet=>0x1A751DE6, // sit@barstool, no drink or phone prop
  Kind::Stool=>0x1A751DE6, // the same at the slot bar: sit@barstool@atbar@waiting put his elbows on the machine's glass, chin on his fists (30 December 2026)
 }}
 /// From where he may be put onto this chair. A table is offered up to 1.08 m round its mark and hands out any free chair of its own, the farthest 4.3 m from
 /// there: until 30 December 2026 only 1.82 m counted, and whoever got a farther chair played on standing beside the table.
 pub fn can_enter(self,p:V)->bool{
  (p[2]-self.foot[2]).abs()<0.49&&gap(p,self.foot)<square(match self.kind{Kind::Table=>4.5,_=>1.82})
 }
 pub fn body_here(self,p:V)->bool{
  (p[2]-self.foot[2]).abs()<0.8 && gap(p,self.foot)<square(0.46)
 }
 pub fn pose(self,p:V,facing:[f32;2],head_z:Option<f32>)->bool{
  let a=self.yaw+20f32.to_radians();
  let front=-(a.sin()*facing[0]+a.cos()*facing[1]);
  // The head must actually descend into a seated range. Behind the chair and
  // standing upright must not be accepted as a sitting player.
  self.body_here(p)&&front>0.46&&head_z.is_some_and(|z|{
   let h=z-self.foot[2];
   (self.cushion+0.43..=(self.cushion+0.915).min(1.605)).contains(&h)
  })
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Phase{/** on his way to the chair (sitdown.rs) */Coming,Entering,Seated,WalkUp}
#[derive(Clone,Copy,Debug)]
pub(crate) struct Lease {
 pub mark:&'static Mark,pub actor:Id,pub phase:Phase,pub since:u32,
 stable:Option<u32>,lost:Option<u32>,pub tap:Option<u32>,pub owns:bool,pub mask:u8
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Transition {Hold,Confirmed,Declined,Lost}
impl Lease{
 pub fn start(mark:&'static Mark,actor:Id,now:u32,issued:bool)->Self{
  Self{mark,actor,phase:if issued{Phase::Entering}else{Phase::WalkUp},
    since:now,stable:None,lost:None,tap:None,owns:issued,mask:0}
 }
 pub fn observe(&mut self,t:u32,using:bool,active:bool,pose:bool)->Transition{
  if matches!(self.phase,Phase::WalkUp|Phase::Coming){return Transition::Hold}
  let age=t.wrapping_sub(self.since);
  if using&&active&&pose{
    self.lost=None;
    let held=t.wrapping_sub(*self.stable.get_or_insert(t));
    if self.phase==Phase::Entering && held>=110 && age>=355{
       self.phase=Phase::Seated;return Transition::Confirmed
    }
  }else{
    self.stable=None;
    if self.phase==Phase::Seated{
       self.tap=None;
       if t.wrapping_sub(*self.lost.get_or_insert(t))>=240 {
         self.phase=Phase::WalkUp;self.lost=None;self.stable=None;return Transition::Lost
       }
    }
  }
  if self.phase==Phase::Entering && age>=4100{
     self.phase=Phase::WalkUp;return Transition::Declined
  }
  Transition::Hold
 }
 pub fn accepting(&self)->bool{!matches!(self.phase,Phase::Entering|Phase::Coming)&&self.lost.is_none()}
 // Let a confirmed arm start toward the button before the actual round begins.
 // This delay is bounded, never queues across a pause and cannot repeat a bet.
 pub fn key(&mut self,t:u32,action:Option<crate::host::Key>,spin:bool,valid:bool)->Option<crate::host::Key>{
  use crate::host::Key;
  if !valid||!self.accepting()||action==Some(Key::B){
    self.tap=None;
    return if valid && action==Some(Key::B){action}else{None}
  }
  if let Some(start)=self.tap{
    let age=t.wrapping_sub(start);
    if !spin||age>255||self.phase!=Phase::Seated{self.tap=None;return None}
    if age>=145{self.tap=None;return Some(Key::A)}
    return None
  }
  if spin&&self.phase==Phase::Seated&&action==Some(Key::A)&&self.mark.kind==Kind::Cabinet{
    self.tap=Some(t);return None
  }
  action
 }
}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
pub(crate) struct Trace{
 pub state:u8, pub chips:u32, pub cards:usize,pub reels:bool,pub table:bool,
}
impl Trace{
 pub fn cue(self,after:Self,a:bool)->u8{
  if self.state==0||after.state==0{return 0}
  if self.reels{
    // Triggering the free-spin feature returns Playing, ordinary spins reveal.
    // Automatic free turns do not simulate additional button presses.
    return if a&&matches!(self.state,1|4)&&matches!(after.state,2|3) {1}else{0}
  }
  if matches!(self.state,1|4)&&matches!(after.state,2|3|4)&&after!=self&&a{return if self.table{3}else{1}}
  if self.state==1&&after.chips>self.chips{return 2}
  if self.state==2&&after.cards>self.cards&&a{return 4}
  if self.state==2&&after.state!=2&&a{return 6}
  if self.state==2&&a&&after.chips>self.chips{return 2}
  if self.state==3&&after.state==4{return 5}
  0
 }
}
pub(crate) const TAG_NAMES:[&[u8];5]=[b"SKEL_SPINE2",b"SKEL_R_UPPERARM",b"SKEL_R_FOREARM",b"SKEL_R_HAND",b"SKEL_HEAD"];
pub(crate) fn tag(name:&[u8])->i32{
 let mut h=0u32;
 for b in name{
   h=(h<<4).wrapping_add(*b as u32);
   let high=h&0xf0000000;h^=high>>24;h&=!high;
 }
 (h%0xfe8f+0x170) as i32
}
fn ease(x:f32)->f32{let u=x.clamp(0.,1.);u*u*(3.-2.*u)}
fn curve(ms:u32,a:u32,b:u32,c:u32,d:u32)->f32{
 let t=ms as f32;
 ease((t-a as f32)/(b-a)as f32)*(1.-ease((t-c as f32)/(d-c)as f32))
}
// Degrees relative to the current game pose, in local bone space. Empty
// frames restore only rotations this lease successfully set.
pub(crate) fn pose(cue:u8,ms:u32)->Option<[V;5]>{
 if cue>=11{return poker_pose(cue,ms)}
 if cue>=7{return table_motion(cue,ms)}
 let (lean,reach,dip,sweep,look)=match cue{
   1=>(curve(ms,0,130,181,402),curve(ms,0,117,205,370),curve(ms,84,145,176,250),0.,curve(ms,0,103,163,365)),
   2|3=>(curve(ms,0,152,247,530),curve(ms,24,203,272,515),curve(ms,136,240,268,396),0.21*curve(ms,88,247,303,490),curve(ms,6,162,340,577)),
   4=>(curve(ms,0,120,211,410),curve(ms,16,126,258,396),curve(ms,65,119,133,183)+curve(ms,185,232,249,328),0.,curve(ms,0,111,160,335)),
   5=>(curve(ms,0,192,230,519),0.63*curve(ms,22,194,271,535),0.35*curve(ms,100,201,261,412),-0.4*curve(ms,123,313,352,529),curve(ms,0,167,198,497)),
   6=>(0.25*curve(ms,0,122,266,420),curve(ms,0,123,291,455),0.,curve(ms,28,100,117,209)-curve(ms,160,270,292,415),0.3*curve(ms,0,176,225,473)),
   _=>return None
 };
 if lean+reach+dip+sweep.abs()+look<=0.001{return None}
 let stroke=if cue==1{1.}else{0.76};
 Some([[2.8*lean,0.,0.6*reach],[-6.8*reach,3.*sweep,11.4*reach*stroke],
       [1.8*dip,0.8*reach,-13.5*reach*stroke],[-9.2*dip,5.5*sweep,1.5*reach],
       [3.7*look,1.2*sweep,0.]])
}
#[cfg(test)]mod checks{use super::*;include!("motions_tests.rs");}

// Public information only. A command which did not change a hand must never
// play the gesture. The rules engine remains the only source of debits.
#[derive(Clone,Copy,Debug,Default)]
pub(crate) struct BlackjackAction {
 pub hands:usize,pub active:usize,pub returned:u32,/** he is asked about insurance */pub asked:bool,
}
pub(crate) fn player_motion(before:Trace,after:Trace,old:Option<BlackjackAction>,new:Option<BlackjackAction>,accept:bool)->u8{
 let base=before.cue(after,accept);
 let (Some(a),Some(b))=(old,new)else{return base};
 if before.state==3 && after.state==4 {
    // Only reach back for value if the dealer returns something.
    return if b.returned!=0{5}else{10}
 }
 if before.state==2 && accept{
    // insurance: he puts the chips down, or waves it off
    if a.asked && !b.asked{return if after.chips>before.chips{2}else{6}}
    if b.hands>a.hands && after.chips>before.chips{return 8}
    if after.chips>before.chips && after.cards>before.cards{return 7}
    // The engine deals a card to the second hand on advance.
    if after.state==2 && b.active!=a.active && after.cards<=before.cards.saturating_add(1){return 9}
 }
 base
}
// Additional restrained movements on the game's seated pose. A clip ends at
// identity and the lease then clears only the joints it actually acquired.
fn table_motion(code:u8,ms:u32)->Option<[V;5]>{
 let a=|w,x,y,z|curve(ms,w,x,y,z);
 let (lean,reach,turn,flex,look)=match code{
   // Push an additional chip beside the wager, then open the palm.
   7=>(a(0,165,260,524),a(18,162,255,501),0.42*a(52,158,198,347),
       a(35,161,218,371)-0.36*a(229,290,352,465),a(0,175,347,552)),
   // Fingers travel out from the common stack in two directions.
   8=>(a(0,136,359,613),a(18,147,361,573),a(47,131,176,257)-a(189,282,335,472),
       0.75*a(109,185,331,421),a(0,132,400,643)),
   // Switch attention to the remaining split hand.
   9=>(0.38*a(0,129,189,389),0.20*a(21,133,185,346),0.65*a(0,133,191,370),
       0.2*a(27,110,161,238),a(0,137,225,420)),
   // A quiet look down after a loss. No reach for non-existent chips.
   10=>(0.32*a(0,190,274,580),0.,0.,0.,a(0,201,298,620)),
   _=>return None,
 };
 if lean+reach+turn.abs()+flex.abs()+look<0.001{return None}
 Some([[3.3*lean,0.5*turn,0.8*reach],[-7.1*reach,4.4*turn,10.7*reach],
       [2.4*flex,1.0*reach,-12.2*reach],[-8.5*flex,6.7*turn,2.1*reach],
       [4.2*look,2.2*turn,0.]])
}
#[cfg(test)]
mod blackjack_motion_tests{
 use super::*;
 #[test]
 fn motion_tracks_accepted_rules_and_the_hand_without_leaking_outcome(){
    let p=Trace{state:2,cards:2,chips:20,table:true,reels:false};
    let a=Some(BlackjackAction{hands:1,..Default::default()});
    let pair=Some(BlackjackAction{hands:2,..Default::default()});
    let double=Trace{state:3,cards:3,chips:40,..p};
    assert_eq!(player_motion(p,p,a,a,true),0);
    assert_eq!(player_motion(p,double,a,a,false),0);
    assert_eq!(player_motion(p,double,a,a,true),7);
    assert_eq!(player_motion(p,Trace{cards:4,chips:40,..p},a,pair,true),8);
    assert_eq!(player_motion(p,p,pair,Some(BlackjackAction{active:1,hands:2,..Default::default()}),true),9);
    let finish=Trace{state:4,..double};
    assert_eq!(player_motion(double,finish,a,a,false),10);
    assert_eq!(player_motion(double,finish,a,Some(BlackjackAction{returned:80,..Default::default()}),false),5);
 }
 #[test]
 fn player_joints_ease_in_release_and_stay_within_motion_envelope(){
   for action in 1..=10{
     assert!(pose(action,0).is_none()&&pose(action,700).is_none());
     let mut count=0;let mut prev=[[0.0;3];5];
     for t in 0..=700{
        let p=pose(action,t);
        count+=p.is_some() as usize;
        let now=p.unwrap_or([[0.;3];5]);
        for (a,b) in now.iter().flatten().zip(prev.iter().flatten()){
         assert!(a.is_finite()&&a.abs()<=14.0&&(*a-*b).abs()<0.42,"cue {} at {} ms",action,t);
        }
        prev=now
     }
     assert!(count>230);
   }
 }
}



// Both games sit on already acquired table leases. No card values or private
// outcomes enter a pose. A blocked press, menu change or bot move cannot bet.
#[derive(Clone,Copy,Debug,Default)]
pub(crate) struct PokerAction{
 pub ultimate:bool,pub stage:u32,pub peek:bool,pub turn:bool,pub choice:Option<u8>,
 pub folded:bool,pub committed:u32,pub won:bool,pub collect:bool,
}
pub(crate) fn poker_motion(base:u8,before:Trace,after:Trace,old:Option<PokerAction>,new:Option<PokerAction>,accept:bool)->u8{
    let (Some(a),Some(b))=(old,new)else{return base};
    if a.ultimate!=b.ultimate{return 0}
    if before.state==1 || after.state==0{return base}
    if !a.peek&&b.peek{return 11}
    if b.ultimate&&after.state==4&&b.collect&&!a.collect{return 5}
    if before.state==2&&accept{
       if a.ultimate{
           if a.stage!=b.stage{
               return match b.stage{2|3=>12,4=>14,5|6=>13,7=>15,_=>0}
           }
       }else if a.turn&&(!b.turn||b.stage!=a.stage||a.committed!=b.committed||a.folded!=b.folded||after.state!=2){
           if let Some(code)=a.choice{return code}
       }
    }
    if matches!(before.state,2|3)&&after.state==4{
       if b.won{return if b.ultimate{0}else{5}}
       return if b.folded{0}else{10}
    }
    0
}

// Local degrees on the same seated right arm, spine and head as blackjack.
// Each curve settles completely before the existing lease expires.
fn poker_pose(code:u8,ms:u32)->Option<[V;5]>{
 let a=|w,x,y,z|curve(ms,w,x,y,z);
 let (lean,reach,side,wrist,roll,look)=match code{
   // Cup the near corners, glance down as they lift, hold, lay them back.
   11=>(a(0,164,312,493),0.68*a(7,157,321,492),-0.33*a(18,141,309,493),
      -0.82*a(77,184,258,395),0.94*a(111,225,288,402),a(5,150,315,534)),
   // Two knuckle taps for a check.
   12=>(0.4*a(0,127,254,443),0.78*a(8,95,265,414),-0.22*a(42,126,282,416),
      0.87*a(54,108,125,171)+a(184,239,257,311),0.18*a(36,131,243,377),0.43*a(0,124,285,458)),
   // A call or a single Play wager.
   13=>(0.82*a(0,180,270,500),0.86*a(22,167,257,460),0.22*a(45,147,238,453),
      a(95,187,233,355),-0.32*a(183,255,303,420),0.48*a(0,152,284,513)),
   // A raise, pushing the second stack next to the first.
   14=>(a(0,174,311,561),a(25,190,317,521),0.56*a(54,183,242,418)-0.24*a(219,301,359,506),
      0.79*a(93,180,211,288)+0.66*a(247,307,338,413),0.54*a(187,245,333,446),0.71*a(0,185,335,558)),
   // Slide both face-down cards out together. Return empty-handed.
   15=>(0.64*a(0,148,271,551),0.96*a(26,256,308,503),-0.82*a(65,258,326,527),
      -0.67*a(16,115,209,333)+0.54*a(226,311,360,433),-0.74*a(106,237,325,446),0.83*a(0,137,283,545)),
   // Open the palm behind the stack and sweep the whole stack forward.
   16=>(a(0,264,388,635),a(16,283,393,625),0.72*a(0,106,137,352)-0.68*a(139,328,390,552),
      -0.55*a(50,151,215,393)+0.84*a(226,355,399,501),0.98*a(73,244,377,509),a(0,181,365,650)),
   _=>return None
 };
 if lean+reach+side.abs()+wrist.abs()+roll.abs()+look<0.001{return None}
 Some([[3.7*lean,0.7*side,1.4*side],[-8.3*reach,4.6*side,10.9*reach],
       [2.1*wrist,1.8*roll,-12.5*reach],[-9.2*wrist,8.9*roll,4.6*side],
       [5.1*look,2.9*side,0.]])
}

#[cfg(test)]mod poker_gesture_tests{
 use super::*;
 #[test]fn every_seated_action_eases_out_on_the_same_five_joints(){
    for k in 11..=16{
        let mut was=[[0.;3];5];let mut moved=false;
        assert!(pose(k,0).is_none());
        for ms in 0..=665{
            let p=pose(k,ms).unwrap_or_default();
            for (a,b) in was.iter().flatten().zip(p.iter().flatten()){
                assert!(b.is_finite()&&b.abs()<=13.&&(*a-*b).abs()<0.4,"cue {k} time {ms}: {a} => {b}");
                moved|=b.abs()>5.;
            }
            was=p;
        }
        assert!(moved);assert!(pose(k,665).is_none())
    }
 }
 #[test]fn bots_and_unaccepted_presses_cannot_move_player_chips(){
    let tr=Trace{state:2,table:true,..Default::default()};
    for k in 12..=16{
       let a=PokerAction{turn:true,choice:Some(k),..Default::default()};
       let b=PokerAction{turn:false,choice:None,..a};
       let bot=PokerAction{stage:3,..b};
       assert_eq!(poker_motion(0,tr,tr,Some(a),Some(b),true),k);
       assert_eq!(poker_motion(4,tr,tr,Some(a),Some(a),true),0);
       assert_eq!(poker_motion(4,tr,tr,Some(a),Some(b),false),0);
       assert_eq!(poker_motion(4,tr,tr,Some(b),Some(bot),true),0);
       assert_eq!(poker_motion(4,tr,tr,None,None,true),4)
    }
    let done=Trace{state:4,..tr};
    let a=PokerAction::default();let win=PokerAction{won:true,..a};
    assert_eq!(poker_motion(0,tr,done,Some(a),Some(a),false),10);
    assert_eq!(poker_motion(0,tr,done,Some(a),Some(win),false),5);
    let uth=PokerAction{ultimate:true,..win};
    let arrival=PokerAction{collect:true,..uth};
    assert_eq!(poker_motion(5,Trace{state:3,..tr},done,Some(uth),Some(uth),false),0);
    assert_eq!(poker_motion(0,done,done,Some(uth),Some(arrival),false),5);
    assert_eq!(poker_motion(0,done,done,Some(arrival),Some(arrival),false),0);
 }
}


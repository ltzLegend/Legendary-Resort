//! Recorded control flow of the actual adapter against simulated SDK responses.
//! This cannot assert asset compatibility, native behaviour or visual registration.
#![allow(non_snake_case)]
use crate::{Player,Id,V,world,play,Text,bank,gap,square};
use core::{ffi::c_char,sync::atomic::{AtomicU32,Ordering}};
use std::cell::RefCell;
const PLAYER:u64=1;const EXISTS:u64=2;const USING:u64=3;const LOADED:u64=4;
const ANY_SCENARIO:u64=5;const ITEM:u64=6;const ACTIVE:u64=7;const AT_SEAT:u64=8;const CLOSEST:u64=9;
const DEAD:u64=10;const SHOOTING:u64=11;const RAGDOLL:u64=12;const MELEE:u64=13;const FALLING:u64=14;
const SWIMMING:u64=15;const FLEEING:u64=16;
#[derive(Default)]
struct Model {
 actor:Id,task:u64,base:bool,z:f32,busy:bool,can_load:bool,arms:u32,clears:u32,
 reject:i32,seat_z:f32,foreign:bool,rendering:bool,creates:u32,destroys:u32,requests:u32,stands:u32,
}
struct Game{slots:bank::Visit}
thread_local!{static WORLD:RefCell<Model>=RefCell::new(Model::default());}
fn sim<T>(f:impl FnOnce(&mut Model)->T)->T{WORLD.with(|m|f(&mut m.borrow_mut()))}
fn message(_:Text){}
unsafe fn logLine(_: *const c_char){}
unsafe fn nativeExists(_:u64)->i32{1}
fn safe(_:Id)->bool{true}
fn xy(_:V)->u64{0}
fn f(x:f32)->u64{x.to_bits()as u64}
fn read<T:Copy+'static>(n:u64,_:&[u64])->Option<T>{
 use std::any::Any;
 sim(|s|{
  let val:Box<dyn Any>=match n{
   PLAYER=>Box::new(s.actor),
   0x41A551CEC0BD72F7=>Box::new(12i32),
   0xBF1794B1E83F8039=>Box::new([0f32,0f32,s.z]),
   0xD81D29F467466460=>{s.creates+=1;Box::new(44u32)},
   _=>return None
  };val.downcast_ref::<T>().copied()
 })
}
fn yes(n:u64,a:&[u64])->bool{sim(|s|match n{
 EXISTS=>true,USING=>s.task!=0&&a[2]==s.task,ACTIVE=>s.base,LOADED=>s.can_load,
 ANY_SCENARIO=>s.task!=0,0xB7CB1BED799F158E=>!s.rendering&&!s.foreign,
 0x3AC92C60BBEA0759=>s.rendering&&!s.foreign,
 0x89B028FBEAC52BA8=>s.creates>s.destroys,
 _=>false
})}
fn no(n:u64,a:&[u64])->bool{!yes(n,a)}
fn flag(n:u64,a:&[u64])->Option<bool>{
 if n==CLOSEST{return Some(sim(|s|s.busy))}
 Some(yes(n,a))
}
fn call(n:u64,a:&[u64]){sim(|s|match n{
 AT_SEAT=>{assert_eq!(a.len(),12);assert_eq!(&a[7..9],&[0,1]);s.seat_z=f32::from_bits(a[4] as u32);s.requests+=1},
 0xE9500D321E10C3ED=>{assert_eq!(&a[2..],&[0,0]);s.stands+=1;s.task=0},
 0x1B6BD1B0CCD7EE98=>{s.rendering=a[0]!=0},
 0x2802AEBAB1981F49=>{assert_eq!(a[0],44);s.destroys+=1},
 _=>{}
})}
mod performance{
 use super::*;
 include!("performance.rs");
 unsafe fn getHookFeature(_: *const c_char)->i32{1}
 unsafe fn pedBoneRotationSet(_:Ped64,tag:i32,_:f32,_:f32,_:f32)->i32{assert_ne!(tag,0);sim(|s|{if s.reject==tag{return 0} s.arms+=1;1})}
 unsafe fn pedBoneRotationClear(_:Ped64,tag:i32){assert_ne!(tag,0);sim(|s|s.clears+=1)}
}
fn testing()->bool{false}
fn tune_text()->String{String::new()}
mod shot{use super::*;include!("shot.rs");}
#[test]fn motions_walk_sit_tap_play_stand_and_release(){
 use crate::host::Key::{A,B};
 use performance as perf;
 for (id,n) in [(&b"09"[..],3),(&b"13"[..],2),(&b"T04"[..],5),(&b"01S1"[..],0),(&b"18S1"[..],0),(&b"B08"[..],0)]{
   let m=crate::motions::mark(id,n).unwrap();
   let a=m.yaw+20f32.to_radians();
   let p=Player{p:m.foot,f:[-a.sin(),-a.cos()],who:Id(41,5),can_talk:true};
   let walk=Player{p:[m.foot[0]-p.f[0],m.foot[1]-p.f[1],m.foot[2]],..p};
   sim(|s|*s=Model{actor:p.who,z:p.p[2]+1.72,can_load:true,..Model::default()});
   let mut camera=shot::Director::default();
   assert!(!perf::update(Some(id),n,walk,100,0));
   assert_eq!(sim(|s|s.requests),1);
   assert!((sim(|s|s.seat_z)-world(m.foot)[2]-m.cushion).abs()<1e-4); // on the cushion, not on the floor
   assert_eq!(perf::input(walk,300,Some(A),true,true),None);
   assert_eq!(perf::input(walk,301,Some(B),true,true),Some(B));
   sim(|s|{s.base=true;s.task=m.action()});
   assert!(perf::our_seat(p.who,p.p));
   assert!(!perf::update(Some(id),n,p,500,0)); // standing is insufficient
   sim(|s|s.z=p.p[2]+m.cushion+0.78);
   assert!(!perf::update(Some(id),n,p,600,0));
   assert!(perf::update(Some(id),n,p,770,0));
   camera.update(Some(id),770);assert!(camera.viewing());
   assert!(!yes(0xB7CB1BED799F158E,&[])); // leased camera replaces the default
   camera.tick(1205);assert!(camera.viewing());assert!(!camera.transitioning(1205));
   let spin=m.kind==crate::motions::Kind::Cabinet;
   if spin{
     assert_eq!(perf::input(p,1210,Some(A),true,true),None);
     assert!(perf::update(Some(id),n,p,1333,0));assert!(sim(|s|s.arms)>0);
     assert_eq!(perf::input(p,1360,None,true,true),Some(A));
     assert_eq!(perf::input(p,1361,None,true,true),None);
     assert!(perf::update(Some(id),n,p,1361,1));
   }else{
     assert_eq!(perf::input(p,1210,Some(A),false,true),Some(A));
     perf::update(Some(id),n,p,1210,3);
     perf::update(Some(id),n,p,1370,0);
   }
   assert!(sim(|s|s.arms)>0);
   // Partial-rig failure clears the joints that were active, with no stranded wrist.
   sim(|s|s.reject=crate::motions::tag(b"SKEL_R_FOREARM"));
   assert!(perf::update(Some(id),n,p,1375,0));
   assert_eq!(sim(|s|s.clears),5);
   sim(|s|s.reject=0);
   assert!(perf::update(Some(id),n,p,1380,0));
   // Pose drops mid-action while the table and local player remain valid.
   if spin {assert_eq!(perf::input(p,1395,Some(A),true,true),None)}
   sim(|s|s.base=false);
   assert!(!perf::update(Some(id),n,p,1400,0));
   assert_eq!(perf::input(p,1460,Some(A),spin,true),None);
   assert!(!perf::update(Some(id),n,p,1639,0));
   assert!(perf::update(Some(id),n,p,1640,0));
   camera.update(Some(id),1640);
   assert!(camera.viewing());
   assert_eq!(perf::input(p,1645,None,spin,true),None);
   assert_eq!(perf::input(p,1660,Some(A),false,true),Some(A));
   camera.update(None,1680);perf::update(None,0,p,1680,0);perf::stop();camera.clear();
   sim(|s|assert_eq!((s.stands,s.creates,s.destroys,s.clears),(1,1,1,10)));
   assert!(perf::current().is_none());assert!(perf::beat(1430).is_none());
   // Unknown state, changed player, unavailable or occupied cushion, and
   // competing tasks must not be cancelled or animated by the casino.
   sim(|s|s.busy=true);
   assert!(perf::update(Some(id),n,p,1450,0));
   assert_eq!(sim(|s|s.requests),1);perf::stop();
   sim(|s|s.busy=false);
   assert!(!perf::update(Some(id),n,p,1460,0));sim(|s|s.task=0xabcdef);
   assert!(perf::update(Some(id),n,p,5650,0));perf::stop();
   assert_eq!(sim(|s|s.stands),1);
   sim(|s|s.task=0);
   assert!(!perf::update(Some(id),n,p,5750,0));
   sim(|s|{s.task=m.action();s.actor=Id(52,0)});
   perf::stop();assert_eq!(sim(|s|s.stands),1);
 }
}

/// At the cashier's: the eye beside the guest's right ear, the teller in the left third, wherever he stands at the counter.
#[test]fn the_cashier_view_shows_the_teller_beside_the_page(){
 for (id,d0) in [(&b"C01"[..],12.18f32),(&b"C02"[..],14.0),(&b"C03"[..],15.82)]{for x in [102.6f32,103.0,103.56,104.3]{for off in [-0.4f32,0.,0.35]{
   sim(|s|*s=Model{actor:Id(41,5),can_load:true,..Model::default()});
   let mut camera=shot::Director::default();camera.guest=[x,d0+off,7.03];
   camera.update(Some(id),770);assert!(camera.viewing(),"no camera at {}",String::from_utf8_lossy(id));
   let s=shot::at_cage_for_tests(id,camera.guest);let (eye,aim,fov)=s;
   let (ax,ad,az)=(aim[0]-eye[0],aim[1]-eye[1],aim[2]-eye[2]);let l=(ax*ax+ad*ad+az*az).sqrt();
   let (tx,td)=(105.658-eye[0],d0-eye[1]);let along=(tx*ax+td*ad)/(ax*ax+ad*ad).sqrt();let across=(td*ax-tx*ad)/(ax*ax+ad*ad).sqrt();
   let half=(fov.to_radians()*0.5).tan()*16./9.;let u=0.5+across/along/half*0.5;
   assert!((0.24..0.33).contains(&u),"teller at {u} from {x} {off}");assert!(eye[1]>d0+off+0.05||off>0.3,"the guest is in his own way");assert!(l>0.5);
   camera.update(None,1600);assert!(!camera.viewing());
 }}}
}
/// The live meters as they lie on the glass, for the pictures of meters61/look.py (METERS_OUT names the folder).
#[test]fn the_meters_lie_on_the_glass(){
 let out=std::env::var("METERS_OUT").ok();
 for id in ["16S2","21N1","00W3","00L1","00V1","00C1","00H1"]{for (n,(c,b,w)) in [(0i64,88i64,0i64),(100_000,2500,12_550),(1_234_500,30_000,0)].into_iter().enumerate(){
    let (m,seen)=crate::meters::meters(id,c,b,w,16./9.,|u,v|shot::pinhole(id.as_bytes(),u,v,16./9.));
    assert!(seen>0.99&&m.len()>12,"{id}: {seen}");
    for p in &m{if let crate::meters::Mark::Piece(k,_,[x,y,w,h])=p{if *k!=crate::meters::Ink::Word{assert!(*x>0.3&&x+w<0.7&&*y>0.4&&y+h<0.98,"{id} off the glass")}}}
    if let Some(d)=&out{let mut t=String::new();for p in &m{match p{
       crate::meters::Mark::Poly(q,c)=>t+=&format!("P {:08X} {}\n",c,q.iter().flatten().map(|v|v.to_string()).collect::<Vec<_>>().join(" ")),
       crate::meters::Mark::Line(a,b,k,c)=>t+=&format!("L {:08X} {} {} {} {} {}\n",c,a[0],a[1],b[0],b[1],k),
       crate::meters::Mark::Piece(_,s,d)=>t+=&format!("T {} {}\n",s.map(|v|v.to_string()).join(" "),d.map(|v|v.to_string()).join(" "))}}
       std::fs::write(format!("{d}/{id}-{n}.txt"),t).unwrap()}
 }}
 if let Some(d)=&out{let (p,w,h)=crate::meters::picture();let b:Vec<u8>=p.iter().flat_map(|v|v.to_le_bytes()).collect();std::fs::write(format!("{d}/picture-{w}x{h}.bgra"),b).unwrap()}
}

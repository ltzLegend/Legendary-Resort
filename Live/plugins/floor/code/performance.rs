// Adapter on the script fibre only. No forced outfit changes, entity spawning, animation assets or engine-owned task clears. He is moved by us only on his
// way to a machine's chair and off it (sitdown.rs), and is let go again by whatever ends that way.
use crate::motions::{self as m,Lease,Phase,Transition as Tr,Trace};
use crate::host::Key as Button;
const FINISH:u64=0xE9500D321E10C3ED;
const BONE:u64=0x41A551CEC0BD72F7;
const LOCATION:u64=0xBF1794B1E83F8039;
#[repr(C)]
#[derive(Copy,Clone)]
struct Ped64(u64,u64);
impl From<Id> for Ped64{fn from(a:Id)->Self{Self(a.0,a.1)}}
#[cfg(not(test))]
#[link(name="ViceHook",kind="raw-dylib")]
extern "C" {
 fn getHookFeature(name:*const c_char)->i32;
 fn pedBoneRotationSet(who:Ped64,tag:i32,x:f32,y:f32,z:f32)->i32;
 fn pedBoneRotationClear(who:Ped64,tag:i32);
}
static BODY:std::sync::Mutex<Option<Lease>>=std::sync::Mutex::new(None);
static BEAT:core::sync::atomic::AtomicU64=core::sync::atomic::AtomicU64::new(0);
fn cue(t:u32,n:u8){BEAT.store(((n as u64)<<32)|(t as u64),Ordering::Release)}
pub(super) fn beat(t:u64)->Option<(u8,u32)>{
 let v=BEAT.load(Ordering::Acquire);let age=(t as u32).wrapping_sub(v as u32);
 (v>>32!=0&&age<2300).then_some(((v>>32)as u8,age))
}
fn lease()->Option<Lease>{BODY.try_lock().ok().and_then(|s|*s)}
fn set(state:Option<Lease>){if let Ok(mut s)=BODY.try_lock(){*s=state}}
pub(super) fn current()->Option<&'static m::Mark>{lease().map(|a|a.mark)}
/// The chair of a table he really sits on.
pub(super) fn at_table()->Option<&'static m::Mark>{lease().filter(|a|a.phase==Phase::Seated&&a.owns&&a.mark.kind==m::Kind::Table).map(|a|a.mark)}
fn has(n:u64)->bool{unsafe{nativeExists(n)!=0}}
fn supported()->bool{has(BONE)&&has(LOCATION)&&has(FINISH)&&has(AT_SEAT)}
fn owns(l:Lease)->bool{
 l.owns && l.actor.valid() && read::<Id>(PLAYER,&[])==Some(l.actor)
    &&yes(EXISTS,&[l.actor.0,l.actor.1])&&(settled(&l)||yes(USING,&[l.actor.0,l.actor.1,l.mark.action()]))
}
fn safe_body(id:Id)->bool{
 let a=&[id.0,id.1];
 [DEAD,SHOOTING,RAGDOLL,MELEE,FALLING,SWIMMING,FLEEING].iter().all(|&k|no(k,a))
}
pub(super) fn our_seat(id:Id,p:V)->bool{
 lease().is_some_and(|v|v.actor==id&&v.phase!=Phase::WalkUp&&owns(v)
  &&safe_body(id)&&gap(p,v.mark.foot)<square(2.08)&&(p[2]-v.mark.foot[2]).abs()<0.9)
}
pub(super) fn guest_head(id:Id)->Option<f32>{
 if has(BONE)&&has(LOCATION){head(id).filter(|z|z.abs()>0.01)}else{None}
}
fn head(id:Id)->Option<f32>{head_point(id).map(|p|p[2])}
pub(super) fn guest_head_point(id:Id)->Option<V>{
 if !has(BONE)||!has(LOCATION){return None}
 let p=head_point(id)?;
 let [x,d,_]=crate::local(p); // The standing foot correction does not apply to a bone.
 Some([x,d,p[2]])
}
fn head_point(id:Id)->Option<V>{
 if read::<i32>(BONE,&[id.0,id.1,0x5226])?<0{return None}
 let p=read::<V>(LOCATION,&[id.0,id.1,0x5226,0,0])?;
 p.iter().all(|a|a.is_finite()).then_some(p)
}
fn valid_pose(l:Lease,p:Player)->bool{
 l.actor==p.who&&owns(l)&&(settled(&l)||yes(ACTIVE,&[l.actor.0,l.actor.1,0]))&&l.mark.pose(p.p,p.f,head(p.who))
}
fn telemetry(l:Lease,p:Player,what:&str){
 let flag_if=|n| if has(n){flag(n,&[l.actor.0,l.actor.1])}else{None};
 let at=l.mark.foot;
 let dz=head(p.who).map(|z|(100.*(z-at[2])).round() as i32);
 log(l,&format!("{} task={:?} base={:?} delta_xy={:.3}m head_cm={:?}",what,
     flag_if(0x37863328D6A1C331),flag_if(0x7648196AFD1444C6),gap(p.p,at).sqrt(),dz))
}
fn log(l:Lease,what:&str){
 let Ok(msg)=std::ffi::CString::new(format!("41Q player {} chair {} {:?} {}",
  String::from_utf8_lossy(l.mark.id),l.mark.n,l.mark.kind,what))else{return};
 unsafe{logLine(msg.as_ptr())}
}
#[cfg(not(test))] fn worked(id:&[u8])->bool{crate::adapter::things::his_own(id)}
#[cfg(test)] fn worked(_:&[u8])->bool{false}
fn animate(l:&mut Lease,rot:Option<[V;5]>){
 if rot.is_none()&&l.mask==0{return}
 if !yes(EXISTS,&[l.actor.0,l.actor.1]){l.mask=0;return}
 if let Some(frame)=rot{
   let available=m::TAG_NAMES.iter().enumerate().all(|(i,name)|l.mask&(1<<i)!=0||
        read::<i32>(BONE,&[l.actor.0,l.actor.1,m::tag(name) as u64]).is_some_and(|idx|idx>=0));
   if available{
     let mut complete=true;
     for (i,name) in m::TAG_NAMES.iter().enumerate(){
        let [x,y,z]=frame[i];
        if unsafe{pedBoneRotationSet(l.actor.into(),m::tag(name),x,y,z)}==0{complete=false;break}
        l.mask|=1<<i
     }
     if complete{return}
   }
 }
 for (i,name) in m::TAG_NAMES.iter().enumerate(){
    if l.mask&(1<<i)!=0{unsafe{pedBoneRotationClear(l.actor.into(),m::tag(name))}}
 }
 l.mask=0;
}
fn disengage(l:&mut Lease,up:Option<(Player,u32)>){
 animate(l,None);
 // from a machine's chair he gets up on its open side and steps behind it
 if up.is_some()&&l.phase==Phase::Seated&&owns(*l)&&safe_body(l.actor)&&up.is_some_and(|(p,t)|begin(p,l.mark,true,t)){log(*l,"gets up");l.owns=false;l.tap=None;return}
 // from a card table the game stands him up
 if settled(l)&&unsettle(l,up.map(|u|u.1)){log(*l,"leaves his chair");l.owns=false;l.tap=None;return}
 // Non-immediate exit lets the game perform the scenario's stand-up.
 // Any third-party task, different actor or unrelated action is left alone.
 if owns(*l)&&safe_body(l.actor)&&has(FINISH){
   call(FINISH,&[l.actor.0,l.actor.1,0,0]);log(*l,"stand requested")
 }
 l.owns=false;l.tap=None
}
pub(super) fn stop(){quit();leave(None)}
fn leave(up:Option<(Player,u32)>){
 let last=BODY.try_lock().ok().and_then(|mut s|s.take());
 if let Some(mut l)=last{if l.phase==Phase::Coming{quit()}disengage(&mut l,up);crate::display::reset_framing()}
 cue(0,0)
}
pub(super) fn clear_seat(p:Player,m:&m::Mark)->bool{
 // Ask for a very small volume over the actual cushion; even guests from
 // outside the resort roster must prevent a join. Nil means query failed.
 let mut at=world(m.foot);at[2]+=1.045;
 let mut q=Id::default();
 let ok=flag(CLOSEST,&[xy(at),f(at[2]),f(0.43),1,1,&mut q as *mut Id as u64,0,1,0,0]);
 (ok==Some(false)&&!q.valid())||(ok==Some(true)&&q==p.who)
}
/// Where the game wants the seated body: on the cushion, bar stools 6 cm further in, as players::cushion does for guests. At a machine he sits 4 cm further in: his hips are 10 cm
/// behind that point there, and he is broader than most guests (30 December 2026: the back of the chair went through his own).
fn seat_origin(m:&m::Mark)->V{
 let mut at=world(m.foot);at[2]+=m.cushion;
 let on=match m.kind{m::Kind::Stool=>0.060,m::Kind::Cabinet=>0.040,m::Kind::Table=>0.};let (sn,cs)=m.yaw.sin_cos();at[0]-=on*sn;at[1]+=on*cs;
 at
}
fn take_seat(id:Id,m:&m::Mark){let at=seat_origin(m);call(AT_SEAT,&[id.0,id.1,m.action(),xy(at),f(at[2]),f(m.yaw),u32::MAX as u64,0,1,0,f(-1.),0]);}
include!("sitting.rs");
include!("settled.rs");
include!("guest_life.rs");
fn open(p:Player,m:&'static m::Mark,t:u32)->Lease{
 let id=p.who;let a=&[id.0,id.1];
 let issue=supported()&&p.can_talk&&m.can_enter(p.p)&&safe(id)&&yes(LOADED,a)
   &&read::<Id>(PLAYER,&[])==Some(id)&&no(ANY_SCENARIO,&[id.0,id.1,0])
   &&no(ITEM,&[id.0,id.1,0])&&clear_seat(p,m);
 let mut l=Lease::start(m,id,t,issue);
 if issue&&begin(p,m,false,t){l.phase=Phase::Coming;log(l,"on his way to the chair")}
 else if issue{
    // 43 (21 Dec 2026). The game never carried out the walk-up entry (sitting 1, warp 0, floor mark): declined at
    // both cabinets and the table it was tried at, "task true, base false" after 4.1 s, the player standing beside
    // the chair. The guests' form works every time: straight onto the measured cushion, already seated.
    take_seat(id,m);log(l,"sit requested")
 }else{log(l,"approach unsupported, keeping walk-up controls")}
 l
}
pub(super) fn input(p:Player,time:u32,press:Option<Button>,spin:bool,enabled:bool)->Option<Button>{
 let Some(mut l)=lease()else{return if enabled||press==Some(Button::B){press}else{None}};
 if l.phase==Phase::Coming&&press==Some(Button::A){HURRY.store(true,Ordering::Release)}
 let tapping=l.tap.is_some();
 let ready=l.phase!=Phase::Seated||valid_pose(l,p);
 let action=l.key(time,press,spin,enabled&&ready&&l.actor==p.who&&p.can_talk);
 if !tapping&&l.tap.is_some(){cue(time,1)}
 if tapping&&l.tap.is_none()&&action!=Some(Button::A){cue(0,0)}
 set(Some(l));
 if press==Some(Button::B){press}else{action}
}
/// The new champion is on his feet: while the picture still shows the whole stage he stands up beside his chair, throws his arms into the air until the hall has done with him,
/// and sits down again. He is put there at once: getting up in the game's own way carried him too far from the table, and the tournament was over for him (seen 23 Dec 2026).
/// 0: he sits; 1: he cheers; 2: he comes to rest. The second number: since when.
fn glory(id:Option<&[u8]>,chair:u8,p:Player,t:u32)->bool{
 thread_local!{static STEP:std::cell::Cell<(u8,u32)>=const{std::cell::Cell::new((0,0))};}
 const IN_PLACE:u64=0xEDD6EAB0ADB4ABC9;const PUT:u64=0x53E25C7ADC65CCAE;const FACE:u64=0xBA3B9AE430D463F9;
 let (n,since)=STEP.get();let age=t.wrapping_sub(since);let on=id==Some(b"F1")&&crate::final41::moment()==2;let a=[p.who.0,p.who.1];
 if n!=0{crate::final41::stands(t)}
 match n{
  0=>{if !on||lease().is_none_or(|l|l.phase!=Phase::Seated){return false}let Some(m)=m::mark(b"F1",chair) else{return false};stop();call(FINISH,&[a[0],a[1],1,0]);
     // beside the chair, to his right, turned as he sat
     let (x,d)=beside(m);let w=world([x,d,m.foot[2]]);call(PUT,&[a[0],a[1],xy(w),f(w[2]+1.0),0,0,1,f(0.)]);call(FACE,&[a[0],a[1],f(m.yaw)]);crate::final41::stands(t);STEP.set((1,t));CHEERS.store(false,std::sync::atomic::Ordering::Release);true}
  1=>{if !on{call(FINISH,&[a[0],a[1],1,0]);STEP.set((2,t))}else if age>120&&!CHEERS.swap(true,std::sync::atomic::Ordering::AcqRel){call(IN_PLACE,&[a[0],a[1],crate::cheers::joaat("stand_cheer") as u64,u32::MAX as u64,0,0,f(-1.),0]);}true}
  _=>{if id!=Some(b"F1")||age>350&&no(ANY_SCENARIO,&[a[0],a[1],0])||age>3000{STEP.set((0,t));return false}true}
 }
}
static CHEERS:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
/// The place beside a chair where its guest can stand, 0.62 m to his right (site metres).
fn beside(m:&m::Mark)->(f32,f32){let (x,y)=(-m.yaw.sin(),m.yaw.cos());let look=[0.9396926*x-0.3420201*y,-0.3420201*x-0.9396926*y];(m.foot[0]-look[1]*0.62,m.foot[1]+look[0]*0.62)}
pub(super) fn update(id:Option<&[u8]>,chair:u8,p:Player,t:u32,code:u8)->bool{
 if glory(id,chair,p,t){return true}
 let next=id.and_then(|id|m::mark(id,chair));
 let mut body=lease();
 if body.is_some_and(|l|l.actor!=p.who||next.is_none_or(|s|!std::ptr::eq(l.mark,s))){
   leave(next.is_none().then_some((p,t)));body=None
 }
 stands_up(p,t);
 let Some(m)=next else{fetch(t);rise(p,t);return true};
 if body.is_none(){quit()}          // he is still getting up from another chair
 let mut l=if let Some(l)=body{l}else{
   let l=open(p,m,t);set(Some(l));
   if l.phase==Phase::WalkUp{crate::display::reset_framing()}
   return l.accepting()
 };
 if l.phase==Phase::Coming{
   if come(p,t){if !settled(&l){take_seat(p.who,m)}log(l,"he sits down");l=Lease::start(m,p.who,t,true)}
   set(Some(l));return false
 }
 let using=owns(l);let active=using&&(settled(&l)||yes(ACTIVE,&[p.who.0,p.who.1,0]));
 fade(t,active);
 let seated=active&&l.mark.pose(p.p,p.f,head(p.who));
 match l.observe(t,using,active,seated){
  Tr::Confirmed=>telemetry(l,p,"seat confirmed: active, facing, head down and at mark"),
  Tr::Declined=>{telemetry(l,p,"entry not confirmed, keeping walk-up controls");disengage(&mut l,None);crate::display::reset_framing()},
  Tr::Lost=>{telemetry(l,p,"seat lost, returned to walk-up controls");disengage(&mut l,None);cue(0,0)},
  Tr::Hold=>{}
 }
 if code!=0&&!(code==1&&beat(t as u64).is_some_and(|(n,age)|n==1&&age<285)){cue(t,code)}
 if l.phase==Phase::Seated&&seated{settle(&l,p,t)}
 if l.phase==Phase::Seated&&seated&&unsafe{getHookFeature(c"pedBoneRotationSet".as_ptr())==1&&getHookFeature(c"pedBoneRotationClear".as_ptr())==1}{
   // where his arms are worked by things::embody_own nothing is put on top of his joints here
   let pose=if l.mark.kind==m::Kind::Table&&worked(l.mark.id){None}else{beat(t as u64).and_then(|(k,age)|crate::actions03::guest(l.mark.id,l.mark.n,k,age))};animate(&mut l,pose)
 }else{animate(&mut l,None)}
 set(Some(l));l.accepting()
}
pub(super) fn trace(trial:&play::Trial,game:&Game)->Trace{
 if let Some(floor)=game.slots.floor.as_ref(){if let Some(s)=floor.session.as_ref(){
    use crate::machine::Phase as Bank;
    return Trace{state:match s.phase{Bank::Ready if floor.book.credit>=floor.bet_cents(s.level_ix)=>1,Bank::Playing=>3,_=>0},
      chips:0,cards:0,reels:true,table:false}
 }}
 trial.trace()
}

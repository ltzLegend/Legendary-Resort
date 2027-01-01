//! ViceHook only. SDK field labels and native IDs from ACDevkit/Kerosene
//! sdk/vicehook/inc/natives.h, ScriptHook VI NativeDB (CC BY 4.0), adapted to Rust.
use super::*;
use core::{ffi::{c_char,c_void},sync::atomic::{Ordering,AtomicU32}};
#[repr(C)]
struct Xyz(f32,f32,f32,f32);
mod swim_native {include!("swim_native.rs");}
#[repr(C)]
#[derive(Default)]
struct Pad{buttons:u16,left:u8,right:u8,sticks:[i16;4]}
const _:()=assert!(core::mem::size_of::<Pad>()==12);
use crate::ink::drawText;
type Key=extern "C" fn(u32,u16,u8,i32,i32,i32,i32);
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{
 fn scriptRegister(m:*mut c_void,entry:extern "C" fn());
 fn scriptUnregister(m:*mut c_void);
 fn scriptWait(ms:u32);
 fn getGameVersion()->u32;
 fn getHookVersion()->u32;
 fn logLine(line:*const c_char);
 fn nativeExists(n:u64)->i32;
 fn nativeInit(n:u64);
 fn nativePush64(value:u64);
 fn nativeCall()->*const u64;
 fn spawnPed(key:u64,p:Xyz,yaw:f32,id:*mut Id)->i32;
 fn keyboardHandlerRegister(k:Key);
 fn keyboardHandlerUnregister(k:Key);
 fn getPadState(p:*mut Pad)->i32;
 fn getMouseState(m:*mut Mouse)->i32;
 fn gameInView()->i32;
}
macro_rules! natives{
 ($($name:ident=$num:expr),*)=>{$(const $name:u64=$num;)*const IDS:&[u64]=&[$($name),*];}
}
natives!(
 PLAYER=0x6471F11FF69D8A77,TIMER=0x582C0998B0981713,HOUR=0x3D4E6E6637D30DF7,
 PLAYING=0xB7CB1BED799F158E,ON_FOOT=0x4C80A64DFE011982,DEAD=0x18AFB44582A4E077,
 RAGDOLL=0xA7E3A4AAB81B1688,MELEE=0xE152AEA6B1DF64D3,SHOOTING=0x32F80E5ECB9E97D7,
 SWIMMING=0xED6A4B3D621CD89C,POSITION=0x6C660BB25792A0F9,FORWARD=0xA44F6468DBED263F,
 EXISTS=0xD1F0E9882BD42914,ANY_SCENARIO=0x7F07AEBCA854B5CF,USING=0xA837DD93CB2953EE,
 ACTIVE=0x7D37D33C55ECA06B,CLOSEST=0x58807E9B3CC54789,MODEL=0x6DEF2C9A2589560C,
 IS_PED_MODEL=0x292E82253C0F6216,PED=0xD225B15A307E896E,IS_PLAYER=0x73934974EDACB3CB,
 VISIBLE=0x805BFB3500369134,DISPLAY=0x37B27ED0E86B4B03,ON_SCREEN=0x272487E09EC3EA2A,
 FLEEING=0xC7E07B7D44331FF4,FIGHTING=0x9959D871B7A60E03,
 FALLING=0x0E3B205C046D5EFD,SCENARIO=0xEDD6EAB0ADB4ABC9,TURN=0xF53C7A8EE2256CF5,
 RESTORE_HEADING=0x6780E0C26C46C5C8,DELETE=0x066C9A3A33F10EBF,
 ITEM=0x0742F4121381B7F0,LOADED=0xAD4630A3414E9FF6
);
/// IS_SCREEN_FADED_OUT; asked only where the game has it.
const FADED_OUT:u64=0x20D007B80AB8D37F;
fn call(n:u64,a:&[u64])->*const u64{prof::ask(n,||unsafe{
 nativeInit(n);for &v in a{nativePush64(v)}nativeCall()
})}
pub(crate) mod prof{include!("prof.rs");}
fn read<T:Copy>(n:u64,a:&[u64])->Option<T>{
 let raw=call(n,a);(!raw.is_null()).then(||unsafe{raw.cast::<T>().read_unaligned()})
}
fn flag(n:u64,a:&[u64])->Option<bool>{
 match read::<u8>(n,a){Some(0)=>Some(false),Some(1)=>Some(true),_=>None}
}
fn yes(n:u64,a:&[u64])->bool{flag(n,a)==Some(true)}
fn no(n:u64,a:&[u64])->bool{flag(n,a)==Some(false)}
fn f(x:f32)->u64{x.to_bits() as u64}
fn xy(p:V)->u64{f(p[0])|(f(p[1])<<32)}
fn message(t:Text){unsafe{logLine(t.as_ptr())}}
fn safe(id:Id)->bool{
 let a=&[id.0,id.1];
 yes(ON_FOOT,a)&&[DEAD,SHOOTING,RAGDOLL,MELEE,FALLING,SWIMMING].iter().all(|&k|no(k,a))
}
struct Game{uniform:Id,funds:economy::Session, slots:bank::Visit}
const AT_SEAT:u64=0xCB50C32EB2E09E03;
/// How much nearer to the rail a dealer stands while he deals (metres).
const CLOSER:f32=0.21;const BESIDE:f32=0.07;
/// Dealers and tellers stand upright. The game's idle scene for their posts leans on a bar that is not there: they swayed,
/// bent over the counter and into each other (seen live on 21 Dec 2026).
fn calm_post(s:&Spot)->bool{matches!(s.role,Role::Dealer)}
const HOLD_OFF:u64=0xF863094301664992;
static TURNED_AWAY:AtomicU32=AtomicU32::new(0);
/// It was the game itself that had no room (a long rest), not our own count of everybody (a short one: places come free as soon as he
/// has left another room; with the long rest the casino stood empty for up to a minute after an evening in the club, seen 24 Dec 2026).
static NO_ROOM:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(crate) const GLOW:u64=0xF206D80B2D261FB3;

impl Game{
 fn create(&mut self,s:&Spot,z:f32)->Option<Id>{
    let k=s.models[0];let [x,y,_]=world(s.p);
    if !yes(IS_PED_MODEL,&[k]) {return None}
    let _=(x,y,z);
    // made in a script of its own (maker.rs), so that nothing here stands still meanwhile
    let id=maker::take(s)?;
    // Mask the new actor while collision settles.
    // Never hide a resident, the player or an unverified handle.
    if self.matches(id,k) {
        call(DISPLAY,&[id.0,id.1,0]);
        if crate::raised_seat(s).is_some() && read::<Id>(PLAYER,&[]).is_some_and(|p|p.valid()&&p!=id){
            const BLOCK_TEMP:u64=0x9268240B607556B2;
            if unsafe{nativeExists(BLOCK_TEMP)!=0}{call(BLOCK_TEMP,&[id.0,id.1,1]);}
        }
        if s.role==Role::Dealer {dealer_native::dress(self,id,s);}
        let dz=self.feet(id).map(|p|p[2]-s.p[2]);
        if let Ok(m)=std::ffi::CString::new(format!("41Q arrival {}   initial dz {:?}   masked {}   loaded {:?} falling {:?} on_screen {:?}",s.id.to_string_lossy(),dz,!self.visible(id),flag(LOADED,&[id.0,id.1]),flag(FALLING,&[id.0,id.1]),flag(ON_SCREEN,&[id.0,id.1]))){
            unsafe{logLine(m.as_ptr())}
        }
    }
    Some(id)
 }
 fn issue_chair(&mut self,id:Id,s:&Spot)->bool{
    let Some(at)=crate::players::cushion(s) else{return false};
    let Some(alt)=crate::chair_wait(s.action) else{return false};
    let a=&[id.0,id.1];
    if !self.matches(id,s.models[0]) || !read::<Id>(PLAYER,&[]).is_some_and(|p|p.valid() && p!=id) ||
       !no(VISIBLE,a) || !no(ANY_SCENARIO,&[id.0,id.1,0]) ||
       !no(USING,&[id.0,id.1,s.action]) || !no(USING,&[id.0,id.1,alt]) ||
       !no(ACTIVE,&[id.0,id.1,0]) ||
       unsafe{nativeExists(0x37863328D6A1C331)==0||nativeExists(0xFF376882F3C34D19)==0} ||
       !no(0x37863328D6A1C331,a)|| !no(0xFF376882F3C34D19,&[id.0,id.1,0]) ||
       !self.occupant(s).is_some_and(|q|q==id||!q.valid()) {return false}
    // 41L. First submission at the measured cushion. Same motion on
    // the one guarded retry. No change to the player's seated controls.
    call(AT_SEAT,&[id.0,id.1,s.action,xy(at),f(at[2]),f(s.yaw),u32::MAX as u64,0,1,0,f(-1.),0]);
    true
 }
}

impl World for Game{
 fn statement(&self,actor:Id)->economy::Statement{
    let mut v=self.funds.statement(actor); v.vouchers=self.slots.total(actor);v
 }
 fn ticket_quote(&self,who:Id)->Option<(u64,u64)>{self.slots.quote(who)}
 fn ticket_pay(&mut self,who:Id,at:&[u8],q:(u64,u64))->Result<u64,chips::Error>{
    let result=self.slots.redeem(&mut self.funds,who,at,q);
    if let Ok(n)=result{crate::bridge::receipt(n,q.1-n)}
    result
 }
 fn deposit(&mut self,actor:Id,v:chips::View,before:u64)->Result<chips::View,chips::Error>{
    self.funds.deposit(actor,v,before)
 }
 fn chip_view(&self,actor:Id)->Result<chips::View,chips::Error>{self.funds.view(actor)}
 fn chip_exchange(&mut self,actor:Id,view:chips::View,op:chips::Exchange)->Result<chips::View,chips::Error>{
    self.funds.exchange(actor,view,op)
 }
 fn occupant(&self,s:&Spot)->Option<Id>{
    let mut at=world(s.p);at[2]+=1.045;
    let mut id=Id::default();
    let ok=flag(CLOSEST,&[xy(at),f(at[2]),f(0.94),1,1,&mut id as *mut Id as u64,0,1,0,0])?;
    // One of ours who keeps four fifths of a metre away stands on a place of his own. Three at the craps rail stand 0.85 m apart and
    // sent each other away seven times in a minute, as long as nobody looked (24 Dec 2026).
    (ok==id.valid()).then_some(if maker::waits(id)||maker::ours(id)&&self.feet(id).is_some_and(|q|crate::gap(q,s.p)>=crate::square(0.80)){Id::default()}else{id})
 }
 fn ours(&self,id:Id)->bool{maker::ours(id)}
 fn bring(&mut self,s:&Spot,post:bool)->bool{yes(IS_PED_MODEL,&[s.models[0]])&&maker::bring(s,if post{crate::post_spawn_z(s)}else{crate::guest_spawn_z(s)})}
 fn prepare(&mut self,s:&Spot){if yes(IS_PED_MODEL,&[s.models[0]]){maker::prepare(s,crate::post_spawn_z(s))}}
 fn prepare_seat(&mut self,s:&Spot){if yes(IS_PED_MODEL,&[s.models[0]]){maker::prepare(s,crate::guest_spawn_z(s))}}
 fn spawn(&mut self,s:&Spot)->Option<Id>{self.create(s,crate::guest_spawn_z(s))}
 fn spawn_at_post(&mut self,s:&Spot)->Option<Id>{self.create(s,crate::post_spawn_z(s))}
 fn crowded(&self,t:u32)->bool{let a=TURNED_AWAY.load(Ordering::Acquire);a!=0&&t.wrapping_sub(a)<if NO_ROOM.load(Ordering::Acquire){40_000}else{2_500}}
 fn exists(&self,id:Id)->Option<bool>{flag(EXISTS,&[id.0,id.1])}
 fn matches(&self,id:Id,model:u64)->bool{
    let a=&[id.0,id.1];
    id.valid()&&self.exists(id)==Some(true)&&yes(PED,a)&&no(IS_PLAYER,a)&&read::<u64>(MODEL,a)==Some(model)
 }
 fn feet(&self,id:Id)->Option<V>{read::<V>(POSITION,&[id.0,id.1,0]).filter(|q|q.iter().all(|n|n.is_finite())).map(local)}
 fn guest_head(&self,id:Id)->Option<f32>{performance::guest_head(id)}
 fn stalled(&self,id:Id,s:&Spot){
    let a=&[id.0,id.1];
    let q=self.feet(id);
    let optional=|hash,args:&[u64]|if unsafe{nativeExists(hash)}!=0{flag(hash,args)}else{None};
    let tag=s.id.to_string_lossy();
    let d=q.map(|q|[gap(q,s.p).sqrt(),q[2]-s.p[2]]);
    if let Ok(line)=std::ffi::CString::new(format!(
        "41Q waiting {} {:08X} xy_dz {:?} head {:?} loaded {:?} any {:?} using {:?} active {:?} visible {:?} task {:?} exiting {:?} loaded_kind {:?} on_foot {:?} falling {:?} air {:?}",
        tag,s.action,d,self.guest_head(id).map(|z|z-s.p[2]),flag(LOADED,a),
        flag(ANY_SCENARIO,&[id.0,id.1,0]),flag(USING,&[id.0,id.1,s.action]),
        flag(ACTIVE,&[id.0,id.1,0]),flag(VISIBLE,a),optional(0x37863328D6A1C331,a),optional(0xFF376882F3C34D19,&[id.0,id.1,0]),optional(0xD1BF6B5B6BD836B2,&[s.action,0]),flag(ON_FOOT,a),flag(FALLING,a),optional(0xB68DFF497791C813,a))){unsafe{logLine(line.as_ptr())}}
 }
 fn alternate_pose(&mut self,id:Id,s:&Spot)->bool{
    // The reference benches use a raised scenario anchor. Only a
    // physically aligned hidden NPC can try it. Do not clear another task.
    const TASK:u64=0x37863328D6A1C331;const EXIT:u64=0xFF376882F3C34D19;
    if unsafe{nativeExists(TASK)==0||nativeExists(EXIT)==0} ||
       !no(TASK,&[id.0,id.1]) || !no(EXIT,&[id.0,id.1,0]) ||
       !no(VISIBLE,&[id.0,id.1]) || !no(ANY_SCENARIO,&[id.0,id.1,0]) ||
       !no(USING,&[id.0,id.1,s.action]) || !no(ACTIVE,&[id.0,id.1,0]){return false}
    if matches!(s.action,0x1A751DE6|0x3E5C6B0D){
        return self.issue_chair(id,s)
    }
    // A cabana's first attempt already uses the mattress contact point.
    let Some([x,y,_])=read::<V>(FORWARD,&[id.0,id.1]) else{return false};
    let front=y*s.yaw.cos()-x*s.yaw.sin();
    if !front.is_finite() || front<0.85{return false}
    call(SCENARIO,&[id.0,id.1,s.action,u32::MAX as u64,1,0,f(-1.),0]);
    true
 }
 fn seated_calm(&self,id:Id,p:Id)->bool{
    let a=&[id.0,id.1];
    [DEAD,SHOOTING,RAGDOLL,MELEE,FALLING,SWIMMING,FLEEING].iter().all(|&k|no(k,a))&&no(FIGHTING,&[id.0,id.1,p.0,p.1])
 }
 fn calm(&self,id:Id,p:Id)->bool{
    safe(id)&&no(FLEEING,&[id.0,id.1])&&no(FIGHTING,&[id.0,id.1,p.0,p.1])
 }
 fn settled(&self,id:Id,s:&Spot)->bool{
    let a=&[id.0,id.1];
    self.feet(id).is_some_and(|p|ready_to_reveal(s,p,yes(LOADED,a),!no(FALLING,a)||unsafe{nativeExists(0xB68DFF497791C813)}!=0 && !no(0xB68DFF497791C813,a)))
 }
 fn visible(&self,id:Id)->bool{yes(VISIBLE,&[id.0,id.1])}
 fn in_view(&self,id:Id)->bool{yes(ON_SCREEN,&[id.0,id.1])}
 fn looking(&self,id:Id,p:Player)->bool{
    let Some([x,y,_])=read::<V>(FORWARD,&[id.0,id.1]) else{return false};
    let Some(q)=self.feet(id) else{return false};
    let d=gap(q,p.p);
    let front=(C*x-S*y)*(p.p[0]-q[0])+(-S*x-C*y)*(p.p[1]-q[1]);
    front>0. && d<square(4.2) && front*front>d*0.85
 }
 fn offscreen(&self,id:Id)->bool{no(ON_SCREEN,&[id.0,id.1])}
 fn show(&mut self,id:Id){if !self.visible(id){if yes(ON_SCREEN,&[id.0,id.1]){fade_in(id)}call(DISPLAY,&[id.0,id.1,1]);}}
 fn remove(&mut self,mut id:Id){call(DELETE,&[&mut id as *mut Id as u64]);}
 fn can_walk(&mut self)->bool{things::waypost().is_some()}
 fn rise(&mut self,id:Id){call(0x294E68AB82610485,&[id.0,id.1,0]);call(0xE9500D321E10C3ED,&[id.0,id.1,1,0]);}
 fn leaves(&mut self,id:Id,to:V,ms:u32)->bool{self.walk(id,to,0.,ms)}
 // Sent to a place of the world nobody takes a step here; told from a thing that stands somewhere they walk, also without
 // a walking mesh (found on 22 Dec 2026 with TASK_GO_STRAIGHT_TO_COORD_RELATIVE_TO_ENTITY). The thing is an unseen ball.
 fn walk(&mut self,id:Id,point:V,_yaw:f32,duration:u32)->bool{
    const GO:u64=0x1FBF2ED19E1C9F48;
    if unsafe{nativeExists(GO)}==0 || !no(ANY_SCENARIO,&[id.0,id.1,0]){return false}
    let Some((post,[a,b,c]))=things::waypost() else{return false};
    let [x,y,z]=world(point);
    call(GO,&[id.0,id.1,post.0,post.1,xy([x-a,y-b,0.]),f(z-c),f(1.),duration as u64,0]);
    true // submitted, never evidence of motion
 }
 fn idle(&mut self,id:Id,s:&Spot){
    if calm_post(s){
        const STILL:u64=0x126CE6A66E641EC1;const CLEAR:u64=0xE9500D321E10C3ED;
        if !no(ANY_SCENARIO,&[id.0,id.1,0]){call(CLEAR,&[id.0,id.1,1,0]);}
        call(STILL,&[id.0,id.1,u32::MAX as u64]);self.log(s,c"stands at the post");return
    }
    if no(ANY_SCENARIO,&[id.0,id.1,0]){
        if matches!(s.action,0x1A751DE6|0x3E5C6B0D) {
            if !self.issue_chair(id,s){self.log(s,c"chair submission skipped")}
            return
        }
        call(SCENARIO,&[id.0,id.1,s.action,u32::MAX as u64,1,0,f(-1.),0]);
        self.log(s,if s.bar()&&s.action==0xC6315488{c"requested standby"}else{c"requested activity"});
    }else{self.log(s,c"left existing task alone")}
 }
 fn stand(&mut self,id:Id,s:&Spot,on:bool){
    const CLEAR:u64=0xE9500D321E10C3ED;const STILL:u64=0x126CE6A66E641EC1;const PUT:u64=0x53E25C7ADC65CCAE;const FACE:u64=0xBA3B9AE430D463F9;
    if [CLEAR,STILL,PUT,FACE].iter().any(|&n|unsafe{nativeExists(n)}==0)||!self.matches(id,s.models[0]){return}
    let r=gap(s.p,s.at).sqrt().max(0.1);let k=if on{CLOSER/r}else{0.};
    // at a card table a hand's width toward the shoe, on his left, which both hands work with all the time
    let (du,dv)=((s.at[0]-s.p[0])/r,(s.at[1]-s.p[1])/r);let w=if on&&s.role==Role::Dealer{BESIDE}else{0.};
    let place=[s.p[0]+(s.at[0]-s.p[0])*k+dv*w,s.p[1]+(s.at[1]-s.p[1])*k-du*w,s.p[2]];let q=world(place);
    if on{
        // Asked again every few seconds: nothing happens while he still stands there.
        if no(ANY_SCENARIO,&[id.0,id.1,0])&&self.feet(id).is_some_and(|f|gap(f,place)<square(0.16)){return}
        if !no(ANY_SCENARIO,&[id.0,id.1,0]){call(CLEAR,&[id.0,id.1,1,0]);}
        call(STILL,&[id.0,id.1,u32::MAX as u64]);
    }else{steady::end(id);call(CLEAR,&[id.0,id.1,1,0]);}
    // No scratching of necks while he deals.
    for n in [0x9268240B607556B2u64]{if unsafe{nativeExists(n)}!=0{call(n,&[id.0,id.1,on as u64]);}}
    if on{if unsafe{nativeExists(0x4E646976F07FB0E2)}!=0{call(0x4E646976F07FB0E2,&[id.0,id.1]);}if unsafe{nativeExists(0xCDFA7FDB450DF3AB)}!=0{call(0xCDFA7FDB450DF3AB,&[id.0,id.1,0,0]);}}
    for n in [0x66DA58F19C8C2ECBu64,0xEADAB8BFF14FA7A2]{if unsafe{nativeExists(n)}!=0{call(n,&[id.0,id.1,!on as u64]);}}
    call(PUT,&[id.0,id.1,xy(q),f(q[2]+1.045),0,0,0,f(-1.)]);call(FACE,&[id.0,id.1,f(s.yaw)]);
    if !on{self.idle(id,s)}
    self.log(s,if on{c"stands ready to deal"}else{c"back to his own ways"});
 }
 fn settles(&mut self,id:Id,s:&Spot,t:u32)->bool{
    // at the card tables, except the Champ and the four who come and go at his stage
    let c=s.id.to_bytes();if s.action!=0x3E5C6B0D||c[0]!=b'P'||c.starts_with(b"PF1"){return true}
    let by_hand=c[1..].split(|b|*b==b'.').next().and_then(|c|std::str::from_utf8(c).ok()).is_some_and(crate::display::by_hand);
    performance::guest_settles(id,s.yaw,c.iter().fold(7u32,|a,&b|a.wrapping_mul(31).wrapping_add(b as u32)),by_hand,t)
 }
 fn animating(&self,id:Id,s:&Spot)->bool{
    if calm_post(s){return no(ANY_SCENARIO,&[id.0,id.1,0])}
    if let Some(on)=performance::guest_plays(id){return on&&self.feet(id).is_some_and(|q|crate::on_cushion(s,q,self.guest_head(id)))}
    if !yes(ACTIVE,&[id.0,id.1,0]){return false}
    if !(yes(USING,&[id.0,id.1,s.action]) ||
        crate::chair_wait(s.action).is_some_and(|a|crate::raised_seat(s).is_some() && yes(USING,&[id.0,id.1,a]))){return false}
    if matches!(s.action,0x1A751DE6|0x3E5C6B0D) && crate::raised_seat(s).is_some(){
        return self.feet(id).is_some_and(|q|crate::on_cushion(s,q,self.guest_head(id)))
    }
    true
 }
 fn face(&mut self,id:Id,p:Player){
    self.turn_to(id,p.p);
 }
 fn turn_to(&mut self,id:Id,point:V){
    let q=world(point);call(TURN,&[id.0,id.1,xy(q),f(q[2]+1.045),3900]);
 }
 fn turn_back(&mut self,id:Id,s:&Spot){call(RESTORE_HEADING,&[id.0,id.1,f(s.yaw),1100]);}
 fn log(&mut self,s:&Spot,msg:Text){
    let mut b=[0u8;96];
    for (dst,&v) in b[..95].iter_mut().zip(b"Guests41Q ".iter().chain(s.id.to_bytes()).chain(b" ").chain(msg.to_bytes())){*dst=v}
    unsafe{logLine(b.as_ptr().cast())}
 }
}
fn player(game:&Game)->Option<Player>{
    let id=read::<Id>(PLAYER,&[])?;
    if !id.valid()||game.exists(id)!=Some(true){return None}
    let p=game.feet(id)?;
    let [x,y,_]=read::<V>(FORWARD,&[id.0,id.1])?;
    if !x.is_finite()||!y.is_finite(){return None}
    let f=[C*x-S*y,-S*x-C*y];
    let seated=performance::our_seat(id,p);
    // While he rides in the lift he counts as standing where it takes him: the people there are on their feet when the doors open.
    let there=bound::bound().map(local);
    let can_talk=there.is_none()&&(seated||safe(id)&&no(ANY_SCENARIO,&[id.0,id.1,0]))&&no(ITEM,&[id.0,id.1,0]);
    Some(Player{who:id,p:there.unwrap_or(p),f,can_talk})
}
static SLOTKEY:AtomicU32=AtomicU32::new(0);
static EVENT:AtomicU32=AtomicU32::new(0);
/// The closer look in a test run ("press Z").
static ZOOM:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
/// The buttons whose keys he holds down (common/hands.rs: one table of keys for the whole house, his own if he has changed it).
static HELD:AtomicU32=AtomicU32::new(0);
extern "C" fn key(code:u32,_:u16,_:u8,_:i32,alt:i32,held:i32,up:i32){
    hands::press(&HELD,code,up);
    if alt!=0||held!=0||up!=0{return}
    let b=hands::at_game(code);
    // a button of the table goes on as the key the tables have always known for it
    let k=pad::table_key(b);
    if k!=0{let _=SLOTKEY.compare_exchange(0,k,Ordering::AcqRel,Ordering::Relaxed);}
    let e=pad::word_key(b);
    if e!=Cmd::None{let _=EVENT.compare_exchange(0,e as u32,Ordering::AcqRel,Ordering::Relaxed);}
}
/// The mouse is the guest's eyes at a table, as the right stick is: how far it went since the last picture, in widths of the window.
#[repr(C)]#[derive(Clone,Copy,Default)]struct Mouse{size:u32,x:f32,y:f32,inside:i32,buttons:u32,wheel:i32}
fn mouse()->[f32;2]{
    static LAST:std::sync::Mutex<Option<[f32;2]>>=std::sync::Mutex::new(None);let Ok(mut l)=LAST.lock()else{return [0.;2]};
    let mut m=Mouse{size:24,..Mouse::default()};if !hands::typing()||unsafe{getMouseState(&mut m)}==0{*l=None;return [0.;2]}
    let now=[m.x,m.y];let d=l.map_or([0.;2],|p|[now[0]-p[0],now[1]-p[1]]);*l=Some(now);
    // the pointer jumps back to the middle now and then: that is no look
    if d.iter().any(|v|v.abs()>0.25){[0.;2]}else{d}
}
include!("wallet_hud.rs");
fn draw(b:Bar,room:&Room,funds:&economy::Session){unsafe{
    if let Some(total)=room.window.total().filter(|_|room.offer.is_some_and(|o|o.mode==4)){
        if room.window.cage {wallet_panel(b,&room.window,funds,total);return}
        let label=cashier::display(total);
        let money=funds.label();
        words(money.as_ptr().cast(),0.5,0.800,0.018,0xFFE3A1F0,1);
        words(label.as_ptr().cast(),0.5,0.826,0.018,0xFFEDCCF0,1);
    }
    // No box: what is said stands low in the middle like the game's own subtitles, what can be pressed small in the corner.
    words(b.line.as_ptr(),0.5,0.878,0.0245,0xFFFFFFF4,1);
    let rows:Vec<_>=crate::wording::hints(&b.keys.to_string_lossy()).into_iter().rev().map(|(what,key)|match key{Some(k)=>crate::screen::Row::buttons().does(k,&what),None=>crate::screen::Row::news().aside(&what)}).collect();
    crate::bridge::told(&rows,1.,crate::bridge::aspect());
    if let Some(m)=b.metres.filter(|&m|m>0){
        if let Ok(l)=std::ffi::CString::new(format!("{} m",m.min(999))){words(l.as_ptr(),0.5,0.910,0.0175,0xFFE3A1F0,1)}
    }
}}
/// Words with a soft shadow, so that they can be read on any ground.
unsafe fn words(s:*const c_char,x:f32,y:f32,size:f32,ink:u32,align:i32){unsafe{
    for (dx,dy,a) in [(0.0007,0.0014,0x000000B8),(-0.0005,0.0006,0x00000060)]{drawText(s,x+dx,y+dy,size,a,align)}
    drawText(s,x,y,size,ink,align);
}}
/// Whoever must appear while he looks comes up softly, over seven tenths of a second, never from one picture to the next.
const FADE_MS:u32=700;const ALPHA:u64=0xE2618458F20896D4;
static FADES:std::sync::Mutex<Vec<(Id,u32)>>=std::sync::Mutex::new(Vec::new());
fn fade_in(id:Id){if let Ok(mut f)=FADES.lock(){if f.len()<24&&!f.iter().any(|x|x.0==id){call(ALPHA,&[id.0,id.1,0,0]);f.push((id,read::<u32>(TIMER,&[]).unwrap_or(0)));}}}
fn fades(t:u32){if let Ok(mut f)=FADES.lock(){f.retain(|(id,at)|{
    if !yes(EXISTS,&[id.0,id.1]){return false}
    let k=(t.wrapping_sub(*at)*255/FADE_MS).min(255);call(ALPHA,&[id.0,id.1,k as u64,0]);k<255
})}}
static SLOT_MOD:core::sync::atomic::AtomicPtr<c_void>=core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());
extern "C" fn entry(){unsafe{
    crate::bridge::set_unload(SLOT_MOD.load(Ordering::Acquire));
    if getGameVersion()!=1794606036||getHookVersion()<0x001700||IDS.iter().any(|&n|nativeExists(n)==0){
        message(c"Guests37 inactive. Version or native check failed.");loop{scriptWait(60000)}
    }
    #[cfg(native_wallet)]
    if !resort_games::vh::FEATURES.iter().all(|n|resort_games::vh::has_feature(n)){
        message(c"Floor41 unavailable. Wallet feature missing.");return
    }
    message(c"41Q Drive trial - simulated funds / portable art / normal arrival");
    message(if cfg!(native_wallet){c"Floor41 ready. Wallet on disposable save."}else{c"Floor41 ready. Session test cash."});
    // A single, exclusively claimed backing array avoids a large temporary
    // roster on the script fibre. No second callback can alias the mutable slice.
    static TAKEN:core::sync::atomic::AtomicBool=core::sync::atomic::AtomicBool::new(false);
    static mut STORE:core::mem::MaybeUninit<Roster>=core::mem::MaybeUninit::uninit();
    if TAKEN.swap(true,Ordering::AcqRel){loop{scriptWait(60000)}}
    crate::bridge::listen(SLOT_MOD.load(Ordering::Acquire));
    let ptr=core::ptr::addr_of_mut!(STORE).cast::<Roster>();
    // SAFETY: the array is aligned, uniquely owned, and fully initialized before use.
    for i in 0..SPOTS.len(){ptr.cast::<Slot>().add(i).write(Slot::default())}
    static mut DECK:core::mem::MaybeUninit<shore::Roster>=core::mem::MaybeUninit::uninit();
    let deck=core::ptr::addr_of_mut!(DECK).cast::<shore::Roster>();
    // Same ownership guard as STORE. Initialize in place off the script stack.
    for i in 0..shore::PLAN.len(){deck.cast::<shore::Guest>().add(i).write(shore::Guest::default())}
    message(c"Exterior Life / 136 interior + 134 deck / shared cap 32");
    run(&mut *ptr,&mut *deck)
}}
/// The hotel, the casino, the rooms above and the penthouse; not the pool deck.
fn in_the_house(p:V)->bool{(-80.0..-40.0).contains(&p[0])&&(84.0..112.0).contains(&p[1])&&(25.0..31.0).contains(&p[2])||(-20.0..110.0).contains(&p[0])&&(-21.5..33.6).contains(&p[1])&&(2.0..17.0).contains(&p[2])}
/// The vault and the way round behind it lie one floor below the tables: nobody deals there, and sneaking is what it is for.
fn below_the_floor(p:V)->bool{(68.0..110.0).contains(&p[0])&&(-21.5..33.6).contains(&p[1])&&(2.0..6.8).contains(&p[2])}
#[inline(never)]
fn run(roster:&mut Roster,deck:&mut shore::Roster){unsafe{
    let mut score=score::Desk::default();
    let emit=|s:&CStr|logLine(s.as_ptr());
    let mut music=ambience::Scout::default();
    let mut shore=shore::Deck::new(deck);
    let room=&mut Room::with_slots(roster);
    let mut shift=dealers::Shift::default();
    let mut outdoor=Box::<visitors::Outside>::default();
    let mut cast_log_at=None;
    let mut was_offered=false;let mut kept_at:Option<u32>=None;let mut low_at:Option<u32>=None;let mut low=false;
    let mut approach_at:Option<u32>=None;
    let mut dealer_rig=dealer_native::Rig::new();
    let mut game=Game{uniform:Id::default(),funds:economy::Session::default(),slots:bank::Visit::default()};
    // Entry owns the process-wide TAKEN guard. No large arrays on the script fibre.
    static mut TRIAL:play::Trial=play::EMPTY;
    let trial=&mut *core::ptr::addr_of_mut!(TRIAL);
    // The table that plays by itself while he walks past (demo.rs).
    static DEMO:crate::display::Kept<std::cell::RefCell<Box<play::Demo>>>=crate::display::Kept::one(||std::cell::RefCell::new(Box::default()));
    // And the tables around him, each a game of its own (see Around).
    static AROUND:crate::display::Kept<std::cell::RefCell<Around>>=crate::display::Kept::one(||std::cell::RefCell::new(Around::default()));
    static mut PATRONS:players::Players=players::EMPTY;
    let patrons=&mut *core::ptr::addr_of_mut!(PATRONS);
    let seats=nativeExists(AT_SEAT)!=0;
    let glow=nativeExists(GLOW)!=0;
    message(if seats{c"41Q cast online, seats enabled"}else{c"41Q seating not supported"});

    let mut edges=pad::Edges::default();let mut glide=pad::Glide::default();
    use crate::{focus::At,host::Key as Button};
    let mut ui=crate::focus::Native(SLOT_MOD.load(Ordering::Acquire));
    let mut home=crate::home::Home::default();
    // the money of a real evening is kept in a file beside the launcher's notes; a test run keeps nothing
    let wallet=if testing(){None}else{crate::tester_assets().ancestors().nth(3).map(|d|d.join("LegendaryWallet.txt"))};
    let mut focus=crate::focus::State::default();
    let mut shot=shot::Director::default();let mut regard=things::Regard::default();let mut acted_at:Option<u32>=None;let mut at_rail=rail::Rail::default();
    fn turned(a:f32,b:f32)->f32{let t=std::f32::consts::TAU;(b-a+t*2.5).rem_euclid(t)-t*0.5}
    // How the company takes it when a hand is over, and what people near him say to each other.
    let mut cheers=crate::cheers::Cheers::default();let mut acted:Option<(&'static [u8],i64)>=None;
    let mut last=None;let mut gate=population::LoadGate::default();let mut actor=Id::default();let mut duplicate=false;let mut moved=std::time::Instant::now();let mut turns=(0u32,0u32);
    let mut place:Option<V>=None;let mut arrived:Option<u32>=None;
    loop{
        let event=EVENT.swap(0,Ordering::AcqRel);let slotkey=SLOTKEY.swap(0,Ordering::AcqRel);
        // the sportsbook's slips: also while its own camera shows the window and this loop rests
        for o in crate::bridge::slips(){let w=crate::home::serve(o,&mut game.funds,actor);crate::bridge::tell("legendary.cash",&w);if o.take+o.give>0{home.save_now()}}
        // A camera that is not the player's own (a test's, this plugin's, the phone's, or the one the game brings when nobody has
        // touched the controller for a while) makes the game say that nobody plays. The house goes on under every one of them:
        // before, all dealers and guests went away as soon as he put the controller down (seen 24 Dec 2026). It rests behind a black screen.
        let seen=watched();let dark=nativeExists(FADED_OUT)!=0&&yes(FADED_OUT,&[]);
        let running=(seen||gameInView()!=0)&&(seen||!dark||yes(PLAYING,&[])||shot.viewing());
        let Some((t,h,p))=running.then(||Some((read::<u32>(TIMER,&[])?,read::<u32>(HOUR,&[])?,player(&game)?))).flatten().filter(|(_,h,_)|*h<24) else{
            crate::ink::rest();performance::stop();shift.rest(&game,&mut dealer_rig);patrons.stop(&game,&mut dealer_rig);cheers.clear();shot.clear();regard.stop();focus.stop(&mut ui);last=None;game.slots.input.reset();trial.clear_prompt();gate.interrupt();score.stop(emit);music.reset();room.reset();edges.reset();scriptWait(150);continue
        };
        // Crouching is sneaking to this game, and it darkens the whole picture for as long as he stays down: five times in these
        // rooms, as if somebody had put the lights out. The button that leaves a table is the one that crouches (seen 22 Dec
        // 2026). In the house he stays on his feet; who came in crouching may still get up with it.
        // Down behind the vault he has to crawl under a duct: there it stays his.
        if in_the_house(p.p)&&!below_the_floor(p.p)&&nativeExists(HOLD_OFF)!=0{
            if low_at.is_none_or(|a|t.wrapping_sub(a)>=200){low_at=Some(t);low=things::low(p.who)}
            if !low{call(HOLD_OFF,&[0,0xDB096B85,1]);}
        }
        turns.0+=1;
        // The game's clock may not have moved since the turn before (two pictures of one step). That is no pause, and it used to be
        // taken for the beginning of one: a button pressed in it was lost, and the next picture was slept over. Now the button waits for the next turn, and only a
        // clock that has stood for a quarter of a second is a pause.
        if last==Some(t)&&!duplicate&&moved.elapsed().as_millis()<250{
            turns.1+=1;if trial.seated()||game.slots.seated(){crate::focus::capture()}
            if event!=0{let _=EVENT.compare_exchange(0,event,Ordering::AcqRel,Ordering::Relaxed);}if slotkey!=0{let _=SLOTKEY.compare_exchange(0,slotkey,Ordering::AcqRel,Ordering::Relaxed);}
            scriptWait(0);continue
        }
        crate::ink::turn();things::stock_turn(t);
        if last==Some(t){
            if duplicate {performance::stop();shift.rest(&game,&mut dealer_rig);patrons.stop(&game,&mut dealer_rig);shot.clear();regard.stop();focus.stop(&mut ui);}
            // A second render pass in one timer tick can interrupt an invitation.
            // Validate the same person again. Never replay an input over a pause.
            if !duplicate && room.offer.is_some() && actor==p.who && yes(LOADED,&[actor.0,actor.1]){
                if let Some(b)=room.frame(&mut game,p,h,t,Cmd::None){if room.window.active()||room.offer.is_some_and(|o|o.mode!=4&&o.mode!=0){draw(b,room,&game.funds)}}
            }else{room.offer=None}
            duplicate=true;edges.reset();scriptWait(15);continue
        }
        duplicate=false;moved=std::time::Instant::now();prof::part("head");fades(t);maker::undress_step(p.who);
        if bound::bound().is_some()||place.is_none_or(|q|gap(q,p.p)>square(30.)){arrived=Some(t)}
        place=Some(p.p);population::QUICK.store(arrived.is_some_and(|a|t.wrapping_sub(a)<12_000),Ordering::Relaxed);population::GENTLE.store(!arrived.is_some_and(|a|t.wrapping_sub(a)<12_000),Ordering::Relaxed);
        let age=last.map(|at|t.wrapping_sub(at));
        if actor!=p.who{outdoor.pool.clear(&mut game);performance::stop();shift.rest(&game,&mut dealer_rig);patrons.stop(&game,&mut dealer_rig);shot.clear();regard.stop();trial.reset()}
        game.funds.attach(p.who);
        if actor!=p.who||age.is_none_or(|ms|ms>4000){room.reset();edges.reset();actor=p.who;gate.interrupt();score.stop(emit);music.reset()}
        last=Some(t);
        if approach_at.is_none_or(|prev|t.wrapping_sub(prev)>=2500) {
            approach_at=Some(t);
            
            let d=((p.p[0]-55.).powi(2)+(p.p[1]-10.).powi(2)).sqrt();
            let band=if d>1000. {1001} else {((d/25.).round() as i32)*25};
            if let Ok(line)=std::ffi::CString::new(format!("41Q Drive approach metres={} last_tick_ms={}",band,age.unwrap_or(0))){ logLine(line.as_ptr()); }
        }
        home.keep(&mut game.funds,p.who,t,wallet.as_deref());
        let upstairs=crate::home::near(p.p)||crate::home::machines(p.p);
        let near=upstairs||(-20.0..130.0).contains(&p.p[0])&&(-30.0..47.0).contains(&p.p[1])&&(2.0..17.0).contains(&p.p[2]);
        if !gate.ready(actor,t,yes(LOADED,&[actor.0,actor.1])){
            performance::stop();shift.rest(&game,&mut dealer_rig);patrons.stop(&game,&mut dealer_rig);shot.clear();regard.stop();focus.stop(&mut ui);room.offer=None;edges.reset();scriptWait(125);continue
        }
        // Optional, two read-only observations per area. Never issue audio events.
        music.watch(p.p,h,t,||{
            const MUSIC:u64=0xB01105C17BA003C5;
            const PLAYTIME:u64=0x3BEBAF84185F2DC2;
            (if nativeExists(MUSIC)!=0 {flag(MUSIC,&[])}else{None},
             if nativeExists(PLAYTIME)!=0 {read::<i32>(PLAYTIME,&[]).filter(|&v|v>=0)}else{None})
        },message);
        let cmd=if age.is_some_and(|ms|ms<250) && event==Cmd::Talk as u32 {Cmd::Talk}
            else if age.is_some_and(|ms|ms<250) && event==Cmd::Next as u32 {Cmd::Next}else{Cmd::None};
        let pilot=trial.handles(p) && !room.window.active();
        if (near||pilot)&& !game.funds.refresh(){
            performance::stop();shift.rest(&game,&mut dealer_rig);patrons.stop(&game,&mut dealer_rig);shot.clear();regard.stop();focus.stop(&mut ui);trial.clear_prompt();room.reset();edges.reset();
            draw(Bar{title:c"CASH UNAVAILABLE",line:c"Wallet or transaction could not be verified",keys:c"Leave the game and restart the private test",metres:None},room,&game.funds);
            scriptWait(100);continue
        }
        let allowed=near && p.can_talk && (if pilot{trial.ready(p)}else{room.offer.is_some()}) && age.is_some_and(|ms|ms>0&&ms<250);
        let mut state=Pad::default();
        let sample=if (near || game.slots.seated()) && getPadState(&mut state)!=0 {
            Some((state.buttons,state.left,state.right))
        }else{None};
        prof::part("warm");if near{crate::display::warm();things::warm();things::deck(p.p,t)}prof::part("focus");
        let valid=near && p.can_talk && age.is_some_and(|ms|ms>0&&ms<250);
        let busy=trial.seated()||game.slots.seated()||room.window.active();
        let mut offer=None;
        // The left stick and the D-pad choose; the right stick is the guest's own eyes. While something is open the left stick must not walk him away.
        focus.begin(&mut ui,p.who,valid,busy,sample,slotkey,[state.sticks[0],state.sticks[1]]);
        if busy{if let Some(k)=ordered(None){focus.action=Some(k)}}
        if busy&&unsafe{nativeExists(HOLD_OFF)}!=0{for c in [0x4D8FB4C1u64,0xFDA83190,0x8FD015D8,0xD27782E3,0x7065027D,0xB4E465B5]{call(HOLD_OFF,&[0,c,1]);}}
        // The button that sits down, plays or gets up is the table's: the game must not duck, take cover, reload, dive, jump or
        // strike with it, nor in the moment after he has got up (seen 22 Dec 2026: he crouched after leaving with B).
        if busy||was_offered{kept_at=Some(t)}
        if kept_at.is_some_and(|k|t.wrapping_sub(k)<700)&&unsafe{nativeExists(HOLD_OFF)}!=0{for c in [0xDB096B85u64,0xDE794E3E,0x750C8010,0xE30CD707,0x06052D11,0xD9D0E1C0,0xB2F377E8]{call(HOLD_OFF,&[0,c,1]);}}
        // what he holds down on the keyboard counts like the pad's sticks, trigger and shoulder; the mouse turns his head
        let keys=HELD.load(Ordering::Acquire);let mut both=Pad{buttons:state.buttons,left:state.left,right:state.right,sticks:state.sticks};hands::over(keys,&mut both.buttons,&mut both.left,&mut both.right,&mut both.sticks);
        performance::wish((both.sticks[0] as f32).hypot(both.sticks[1] as f32)>14_000.);
        let glance=if valid&&busy{mouse()}else{[0.;2]};
        shot.look(if valid&&busy{Some([both.sticks[2],both.sticks[3]])}else{None},both.buttons&0x80!=0||focus.action.is_some()&&shot.at_machine(),t);
        if glance!=[0.;2]{shot.glance(glance)}
        shot.lean_in(valid&&busy&&!room.window.active()&&(both.left>60||both.buttons&0x100!=0&&crate::display::in_hand()||ZOOM.load(Ordering::Acquire)||crate::display::show_dice()),t);
        shot.tick(t);
        prof::part("trace");let pre=performance::trace(trial,&game);let old_bj=trial.bj_action();
        if focus.joining()&&!room.window.active()&&(pilot||!room.offer.is_some_and(|b|b.mode==4)){crate::display::start_framing()}
        let view_ok=valid&&!focus.muted&&!shot.transitioning(t);
        let enabled=view_ok && (!trial.seated()||!crate::display::in_deal(t));
        if view_ok&&!enabled&&focus.action==Some(Button::A){crate::display::hurry21(t)}
        focus.action=performance::input(p,t,focus.action,pre.reels&&matches!(pre.state,1|4),enabled);
        let selected_a=focus.action==Some(Button::A);
        let old_poker=trial.poker_action(selected_a);
        prof::part("manage");let at_slot=crate::bridge::manage(&mut game.funds,&mut game.slots,p,patrons,
            !trial.seated()&&!room.window.active(),&focus,&mut offer);
        prof::part("table");use resort_games::table::Nav;
        let teller=room.offer.filter(|b|b.mode==4);
        let talker=room.offer.filter(|b|b.mode==0&&b.i<SPOTS.len());      // somebody he may talk to: asked for in the corner, like every other prompt
        let mut extra=None;
        let mut command=Cmd::None;
        if at_slot || focus.muted || !allowed {edges.reset()}
        else if trial.seated(){
            extra=match focus.action{
                Some(Button::A)=>Some(Nav::Select),Some(Button::B)=>Some(Nav::Back),
                Some(Button::Left)=>Some(Nav::Left),Some(Button::Right)=>Some(Nav::Right),
                Some(Button::Up)=>Some(Nav::Up),Some(Button::Down)=>Some(Nav::Down),
                Some(Button::X)=>Some(Nav::Take),Some(Button::Y)=>Some(Nav::Go),
                Some(Button::L)=>Some(Nav::Less),Some(Button::R)=>Some(Nav::More),_=>None};
            // On the roulette felt a held direction keeps the chip moving, half a number at a time.
            extra=extra.or(glide.tick(trial.on_felt(),sample.or(hands::typing().then_some((0,0,0))).map(|_|(both.buttons&!0x380,state.left,state.right)),[both.sticks[0],both.sticks[1]],t));
        }else if pilot && !room.window.active() {
            if trial.prompt().is_some_and(|c|focus.join(c)){command=Cmd::Talk}
        }else if let Some(at)=teller {
            if room.window.active(){
                command=room.window.control(focus.action,t)
            }else if focus.join(At::Bar(at.i,at.npc)){command=Cmd::Talk}
        }else if let Some(at)=talker{
            if talk::staff(SPOTS[at.i].role).is_some()&&focus.join(At::Bar(at.i,at.npc)){command=Cmd::Talk}
        }else if !busy{command=edges.sample(allowed,sample,cmd)}
        if command!=Cmd::None{message(c"Floor41 station action")}
        // whatever he begins now is his own: the table that played by itself is over first
        if command!=Cmd::None||at_slot||busy{DEMO.with(|d|d.borrow_mut().stop(t))}
        // the other guests at his table, or at the nearest one, are in the next hand of blackjack
        {let at=trial.id().or_else(||DEMO.with(|d|d.borrow().table()));crate::display::come(at.map_or(0,|c|guests_at(patrons,c)))}
        if at_slot{
            trial.clear_prompt();room.reset();edges.reset();
        }else if pilot && (trial.busy_seat(p,patrons) ||
          (command==Cmd::Talk&&!trial.seated()&&trial.requested(p).is_some_and(|m|!performance::clear_seat(p,m)))){
            room.reset();trial.clear_prompt();edges.reset();
            draw(Bar{title:c"SEAT IN USE",line:c"This seat is unavailable",keys:c"Choose a nearby seat",metres:None},room,&game.funds)
        }else if pilot{
            room.reset();
            // One read on a confirmed table join, restricted to the resort cast.
            let mut occupied=[[0f32;3];MAX];let mut n=0;
            if command==Cmd::Talk && trial.at_table(){
                for a in room.slots.iter().filter(|a|a.own && a.id.valid()).take(MAX){
                    if let Some(v)=game.feet(a.id){
                        occupied[n]=v;n+=1;
                    }
                }
                n+=patrons.occupied(&mut occupied[n..]);
            }
            if let Some(b)=trial.on_floor(&mut game.funds,p,t,command,extra,&occupied[..n]){
                if let Some(at)=trial.prompt().filter(|_|b.keys.to_bytes().ends_with(b"Join")){
                    let text=crate::wording::plain(&b.title.to_string_lossy());
                    let text=if trial.asked()==Some(b"F1"){crate::final41::invitation()}else{text};
                    offer=Some((at,format!("Play {}",text)));
                }else{draw(b,room,&game.funds)}
            }
        }else if near{
            trial.clear_prompt();
            if let Some(b)=room.frame(&mut game,p,h,t,command){
                if let Some(o)=room.offer.filter(|o|o.mode==4&&!room.window.active()){
                    offer=Some((At::Bar(o.i,o.npc),format!("Visit {}",b.title.to_string_lossy())));
                }else if let Some(o)=room.offer.filter(|o|o.mode==0&&o.i<SPOTS.len()){
                    if let Some(who)=talk::called(&SPOTS[o.i]){offer=Some((At::Bar(o.i,o.npc),format!("Talk to {}",who)));}
                }else{draw(b,room,&game.funds)}
            }
        }else{trial.clear_prompt();room.reset()}
        if upstairs&&!busy{
            let price=crate::home::price();
            for k in 0..4{let at=At::Home(k);if focus.join(at)&&home.press(at,t)&&game.funds.spend(p.who,price){home.bought(t);home.save_now();message(c"Floor41 the penthouse is his")}}
            // his own machines ask up here as well: only where nothing else asks the board beside the lift does
            if offer.is_none(){offer=home.offer(p.p,t,game.funds.spare(p.who),price);}
        }
        if let Some(w)=home.word(t){crate::bridge::tell("legendary.home",w)}
        let plays=DEMO.with(|d|{let mut d=d.borrow_mut();
            let free=near&&!upstairs&&command==Cmd::None&&!shot.viewing()&&!trial.seated()&&!at_slot&&!game.slots.seated()&&!room.window.active();
            d.tick(free.then_some(p),t,&mut |c|!AROUND.with(|a|a.borrow().has(c))&&lively(c)&&if c==b"T01"{room.croupier(&game,p).is_some()}else{shift.ready(&mut game,c,p)},
                &mut |c,n,at|patrons.sits(c,n)||c==b"04"&&room.stands(at));
            patrons.acts(d.act());d.id()
        });
        patrons.barred=trial.empty_chairs();
        if !trial.seated()&&plays.is_none(){crate::display::hush();for l in crate::news::nobody(){crate::bridge::tell("legendary.roulette",&l)}}
        if trial.id()!=Some(b"F1"){let l=crate::final41::VOICE.lock().ok().and_then(|mut c|c.gone());if let Some(l)=l{crate::bridge::tell("legendary.final",&l)}}
        // whose the bracelet is, for the glass case: now and then, for a plugin that came later
        {thread_local!{static TOLD:std::cell::Cell<Option<(bool,u32)>>=const{std::cell::Cell::new(None)};}let his=crate::final41::his();if TOLD.get().is_none_or(|(b,at)|b!=his||t.wrapping_sub(at)>5000){TOLD.set(Some((his,t)));crate::bridge::tell("legendary.bracelet",if his{"{\"his\":1}"}else{"{\"his\":0}"})}}
        let engaged=trial.seated()||game.slots.seated()||room.window.active();
        {thread_local!{static TOLD:std::cell::Cell<(bool,u32)>=const{std::cell::Cell::new((false,0))};}let (was,at)=TOLD.get();if was!=engaged||engaged&&t.wrapping_sub(at)>3000{TOLD.set((engaged,t));crate::bridge::tell("legendary.engaged",if engaged{"{\"on\":1}"}else{"{\"on\":0}"})}}
        // The game's wandering camera comes when it has seen no key for half a minute. At a table or a machine his keys are ours, the game sees none: in the middle of
        // a hand the picture went off to three views of its own and he sat with his chin on a fist (the owner, 31 Dec 2026, at the insurance question). While he
        // sits at something of ours that camera stays away; said again every second, because the keyboard's own guard (asks) lets go of it after 25 s.
        {const NO_WANDERING:u64=0xB1C4929E3F0CECF8;thread_local!{static HELD:std::cell::Cell<(bool,u32)>=const{std::cell::Cell::new((false,0))};}let (was,at)=HELD.get();
         if (engaged&&(!was||t.wrapping_sub(at)>1000)||was&&!engaged)&&unsafe{nativeExists(NO_WANDERING)}!=0{call(NO_WANDERING,&[engaged as u64]);HELD.set((engaged,t))}}
        let featured=game.slots.floor.as_ref().and_then(|floor|floor.session.as_ref().map(|s|floor.stations[s.st].id.as_bytes()));
        let tolerate_delay=busy&&near&&p.can_talk&&age.is_some_and(|ms|(250..=1200).contains(&ms))&&performance::current().is_some();
        let desired=if p.can_talk&&(!focus.muted||tolerate_delay){trial.id().or(featured)}else{None};
        prof::part("seat");let post=performance::trace(trial,&game);
        let cue=crate::motions::player_motion(pre,post,old_bj,trial.bj_action(),selected_a);
        let cue=crate::motions::poker_motion(cue,pre,post,old_poker,trial.poker_action(false),selected_a);
        let settled=performance::update(desired,trial.chair_no(),p,t,cue);
        let over=if trial.seated(){trial.id().and_then(|c|trial.outcome().map(|n|(c,n)))}else{DEMO.with(|d|{let d=d.borrow();d.id().and_then(|c|d.outcome().map(|n|(c,n)))})};
        if over.is_none(){acted=None}else if acted!=over&&!crate::display::show_busy(){if acted.is_none(){if let Some((at,n))=over.filter(|o|o.1!=0){cheers.over(n>0,&patrons.company(at),t)}}acted=over}
        if near{cheers.chat(&patrons.nearby_company(p,13.,trial.id()),t)}
        cheers.step(t,&mut |d|gesture::fetch(d),&mut |id,model,d,c|patrons.is_at_ease(id)&&game.visible(id)&&game.matches(id,model)&&{performance::guest_gestures(id,t);gesture::play(id,d,c)});performance::guests_live(t);
        // An open page at the cashier: the guest looks at the teller, and the page lies beside her.
        let cage=room.offer.filter(|o|room.window.active()&&p.can_talk&&!focus.muted&&o.mode==4&&o.i<SPOTS.len()&&SPOTS[o.i].role==Role::Cashier).map(|o|SPOTS[o.i].id.to_bytes());
        if settled{shot.guest=p.p;shot.update(desired.or(cage),t)}
        if desired.is_none()&&focus.joining(){crate::display::reset_framing()}
        was_offered=offer.is_some();
        focus.finish(&mut ui,t,engaged,sample,offer);
        // Local player consumes only this compact, expiring mix hint.
        score.update(t,p,h,game.slots.seated() || room.offer.is_some_and(|o|matches!(o.mode,1|2|4)),||{
            const TRACK:u64=0xB01105C17BA003C5;
            let id=&[p.who.0,p.who.1];
            (yes(ON_FOOT,id)&&no(DEAD,id)&&no(SHOOTING,id)&&no(MELEE,id)&&no(SWIMMING,id),
             if nativeExists(TRACK)!=0 {flag(TRACK,&[])}else{None})
        },emit);
        let own_at=trial.id().filter(|_|p.can_talk&&!focus.muted);let deal_at=own_at.or(plays);
        // Where real cards lie the dealer's hands move them; elsewhere the older gestures stay.
        let lifelike=deal_at.is_some_and(lively);
        prof::part("hold");shift.perform_stage(&mut game,&mut dealer_rig,p,if lifelike{None}else{own_at},viewer_seat(),beat(t as u64),crate::display::dealer_strokes(t,own_at));
        shift.hold(&mut game,if lifelike{deal_at}else{None},p,t);
        let man=if lifelike&&deal_at==Some(b"T01"){room.croupier(&game,p)}else{None};shift.borrow(&mut game,man,t);room.lent=shift.lent();
        // The canned strokes of dealers who stand alone are off: on the women they lift a hand to the head, at the wheels they look
        // like a man wiping his brow (the owner, 30 Dec 2026: "not just standing there", and films of the same night). The card
        // tables around him deal for real now; who has no game stands the way the house's staff stands.
        const STROKES_ALONE:bool=false;
        if STROKES_ALONE&&near&&!upstairs{shift.pit(&mut game,&mut dealer_rig,p,t)}
        prof::part("body");match shift.held(){Some(id)=>things::embody(id,t),None=>things::relax(t)}
        match shift.mate(){Some(id)=>things::embody_mate(id,t),None=>things::relax_mate(t)}
        // his own arms: chips on the felt, a tap for a card, a wave when he stands
        prof::part("own");let own=performance::at_table().filter(|m|p.can_talk&&own_at==Some(m.id)).map(|m|(p.who,m,cue,post.state==1));
        // at the craps rail he stands, and is turned to the table he plays at
        let rail=if own.is_none(){match own_at{Some(b"04")=>trial.place_no().and_then(crate::display::at_the_rail),Some(_)=>trial.stand(),None=>None}}else{None};
        // however he called for them, the dice come to him now
        let thrown=matches!(pre.state,1|4)&&matches!(post.state,2|3);
        let own=own.or_else(||rail.as_ref().map(|m|(p.who,m,if thrown{3}else{cue},post.state==1)));
        at_rail.tick(p,rail.as_ref(),things::own_busy(),t);
        // where everybody plays his own hand all of them are worked, each in his chair (Hold'em, Ultimate)
        let round=deal_at.filter(|c|lifelike&&std::str::from_utf8(c).is_ok_and(crate::display::by_hand)&&things::his_own(c));
        crate::players::HOUSE16.store(patrons.chairs_taken(b"16"),std::sync::atomic::Ordering::Relaxed);
        if deal_at==Some(b"16"){crate::display::SITTING.store((1..=6u8).filter(|&n|patrons.sitter(b"16",n,t).is_some()).fold(0,|a,n|a|1<<(n-1)),std::sync::atomic::Ordering::Relaxed)}
        let mut hands:Vec<Id>=vec![];
        if let Some(c)=round{let mut kept=vec![];for n in 1..=6u8{
            let his=own_at==Some(c)&&trial.chair_no()==n;let who=if his{own.as_ref().map(|o|o.0)}else{patrons.sitter(c,n,t)};
            if let (Some(id),Some(m))=(who,crate::motions::mark(c,n)){things::embody_seat(n,id,m,his,t);if !his&&things::seat_busy(n){performance::guest_busy(id,t)}hands.push(id);kept.push(n)}
        }things::relax_seats(&kept,t)}
        // the other guests at a blackjack table tap for a card and wave when they stand: the rest of the time they are their own
        else if deal_at.is_some_and(|c|lifelike&&in_company(c)){others_act(patrons,deal_at,&mut hands,t)}
        // Whoever sits at a wheel lives in his own animation like everybody else (things::sitters). Until 30 December 2026 the two on the end chairs were
        // given a pose of ours with their hands in their laps, as long as the game said that they sit at ease; bent over like that they did not count as sitting, were let go, sat
        // up, were taken again, and so on three times a second: "the guy spazzing out at the roulette table" (the owner).
        else{things::relax_seats(&[],t)}
        let own=if round.is_some(){None}else{own};
        // or those of the guest at the table that plays by itself
        let own=own.or_else(||plays.filter(|_|own_at.is_none()&&round.is_none()).and_then(|c|DEMO.with(|d|d.borrow().act()).filter(|a|a.0==c)).and_then(|(c,n,what,since)|{
            let id=patrons.sitter(c,n,t)?;let m=crate::motions::mark(c,n)?;let new=acted_at!=Some(since)&&t.wrapping_sub(since)<400;acted_at=Some(since);Some((id,m,if new{what}else{0},false))}));
        if near{if let Some(l)=crate::progressive::news(t,deal_at){crate::bridge::tell("legendary.progressive",&l)}}
        patrons.work(own.filter(|o|things::his_own(o.1.id)).map(|o|o.0).into_iter().chain(hands));
        if patrons.works(b"F1",6){crate::players::CHAMP_ASKED.store(t|1,std::sync::atomic::Ordering::Relaxed)}
        match own{Some((id,m,c,open))=>{let guest=id!=p.who;if guest&&things::own_busy(){performance::guest_busy(id,t)}things::embody_own(id,m,c,open,guest,t)}None=>things::relax_own(t)}
        // Who serves him, or has his page open, looks at him.
        prof::part("regard");regard.tick(if trial.seated()||game.slots.seated(){None}else{room.offer.map(|o|o.npc)},
            shot.face_to_face().unwrap_or([p.p[0],p.p[1],p.p[2]+1.64]),t);
        prof::part("guests");things::idle(t);
        // The tables around him play as well: blackjack and baccarat, each on a stage of its own with its own cards and chips, its dealer's
        // hands and one guest who plays. His own table and the one that plays for him are left to themselves.
        prof::part("around");
        {let here=(near&&!upstairs).then_some(p);let mut more:Vec<Id>=vec![];
         AROUND.with(|a|{let a=&mut *a.borrow_mut();
            let taken:Vec<&[u8]>=own_at.into_iter().chain(plays).chain(trial.id()).collect();
            let now:[Option<usize>;crate::display::AROUND]=std::array::from_fn(|k|a.demo[k].pinned());
            // one beginning at a time, so that no picture pays for two
            let add=t.wrapping_sub(a.asked)>=900;if add{a.asked=t}
            let want=play::seats_around(here,&taken,now,add,&mut |i|{let c=play::Demo::code_of(i);lively(c)&&shift.ready(&mut game,c,p)&&play::Demo::waits(i,&mut |c,n,_|patrons.sits(c,n))});
            for k in 0..crate::display::AROUND{crate::display::on_stage(k+1,||{
               let d=&mut a.demo[k];
               // a table that is taken from it is cleared at once: whoever plays there now brings his own cards
               if d.pinned()!=want[k]{d.pin(want[k]);if d.on(){d.stop(t);things::release()}}
               things::warm();
               // near him everybody at a blackjack table is in the hand; farther away one guest is enough
               crate::display::come(d.table().filter(|_|d.away(p)<8.5).map_or(0,|c|guests_at(patrons,c)));
               d.tick(Some(p),t,&mut |c|lively(c)&&shift.ready(&mut game,c,p),&mut |c,n,_|patrons.sits(c,n));
               let at=d.id();
               if a.told[k]!=at{a.told[k]=at;if let Ok(l)=std::ffi::CString::new(match at{Some(c)=>format!("Floor145 around {}: table {} plays",k+1,String::from_utf8_lossy(c)),None=>format!("Floor145 around {}: rests",k+1)}){logLine(l.as_ptr())}}
               shift.hold_more(k,&mut game,at.filter(|c|lively(c)),p,t);
               match shift.held_more(k){Some(id)=>things::embody(id,t),None=>things::relax(t)}
               things::relax_mate(t);let mut acting=vec![];others_act(patrons,at,&mut acting,t);more.extend(acting);
               let own=at.and_then(|c|d.act().filter(|x|x.0==c)).and_then(|(c,n,what,since)|{
                  let id=patrons.sitter(c,n,t)?;let m=crate::motions::mark(c,n)?;let new=a.acted[k]!=Some(since)&&t.wrapping_sub(since)<400;a.acted[k]=Some(since);Some((id,m,if new{what}else{0}))});
               match own{Some((id,m,c))=>{if things::his_own(m.id){more.push(id)}if things::own_busy(){performance::guest_busy(id,t)}things::embody_own(id,m,c,false,true,t)}None=>things::relax_own(t)}
               things::idle(t);
            })}
         });
         patrons.also(more.into_iter());}
        // and whoever sits at a card table near him, he too, does not lean through its padded edge
        prof::part("sitters");
        {thread_local!{static SIT:std::cell::RefCell<(u32,Vec<(Id,&'static crate::motions::Mark)>)>=const{std::cell::RefCell::new((0,Vec::new()))};}
         SIT.with(|q|{let q=&mut *q.borrow_mut();
            if t.wrapping_sub(q.0)>=250{q.0=t;q.1.clear();if near{for m in crate::motions::chairs(){if gap(p.p,m.foot)<square(9.)&&(p.p[2]-m.foot[2]).abs()<1.2{if let Some(id)=patrons.sitter(m.id,m.n,t).filter(|&id|id!=p.who){q.1.push((id,m))}}}}}
            let mut l:Vec<(Id,&'static crate::motions::Mark,f32)>=q.1.iter().map(|&(id,m)|(id,m,gap(p.p,m.foot).sqrt())).collect();if let Some(m)=performance::at_table(){l.push((p.who,m,0.))}
            things::sitters(&l,p.who,t)})}
        // a test run reads where every stage stands, every five seconds
        if testing(){maker::crowd(t);thread_local!{static SAID:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};}
           if t.wrapping_sub(SAID.get())>=5000{SAID.set(t);if let Ok(l)=std::ffi::CString::new(format!("Floor147 turns {}, the clock stood in {}",turns.0,turns.1)){logLine(l.as_ptr())}turns=(0,0);if let Ok(l)=std::ffi::CString::new(format!("Floor147 {}",things::stock_said())){logLine(l.as_ptr())}
              let line=|k:usize,who:String|{let l=format!("Floor145 stage {k}: {who}; {}; {}",crate::display::stage_said(t),things::stage_said());if let Ok(l)=std::ffi::CString::new(l){unsafe{logLine(l.as_ptr())}}};
              let first=match trial.id(){Some(c)=>format!("his own {}",String::from_utf8_lossy(c)),None=>DEMO.with(|d|d.borrow().told(t))};line(0,first);
              AROUND.with(|a|{let a=a.borrow();for k in 0..crate::display::AROUND{if a.demo[k].on(){crate::display::on_stage(k+1,||line(k+1,a.demo[k].told(t)))}}})}}
        game.uniform=shift.donor(p,room);
        if seats{
            visitors::stage(room,&shift,patrons,trial.id());prof::part("gestures");
            patrons.perform(&game,&mut dealer_rig,p,t);prof::part("nearby");
            if glow {patrons.nearby(p,t,|id,s,rgb,gain|{
                if !game.visible(id)||!game.in_view(id)||!game.matches(id,s.models[0])||!game.animating(id,s){return}
                let at=world(s.at);
                call(GLOW,&[xy(at),f(at[2]),rgb[0] as u64,rgb[1] as u64,rgb[2] as u64,f(0.89),f(gain)]);
            });}
        }
        if (near||shore::near(p.p)||leisure::near(p.p)) &&
            cast_log_at.is_none_or(|u|t.wrapping_sub(u)>=5000){
            cast_log_at=Some(t);
            let stats=patrons.observed(t);
            let d=shift.owned().iter().filter(|id|id.valid()).count();
            if testing(){maker::note_all(outdoor.loungers.ids().into_iter().chain(outdoor.pool.ids()).chain(room.slots.iter().filter(|k|k.own).map(|k|k.id)).collect())}
            worn::tell(shift.owned().iter().copied().chain(room.slots.iter().zip(SPOTS.iter()).filter(|(k,s)|k.own&&s.models[0]==dealers::FORMAL).map(|(k,_)|k.id)));
            let r=room.slots.iter().filter(|s|s.own).count();
            if let Ok(line)=std::ffi::CString::new(format!(
                "41Q site {:.1} {:.1} {:.1} roster {} dealers {} slots {} tables {} seat handles {} deck {} reclined {}/{} swimming {}/{}",
                p.p[0],p.p[1],p.p[2],r,d,stats[0],stats[1],patrons.count(),shore.count(),outdoor.loungers.visible(),
                outdoor.loungers.count(),outdoor.pool.visible(),outdoor.pool.count())){logLine(line.as_ptr())}
            // who of the house has how many people, and what the makers of the casino are at
            if testing(){let each=room::each();let (climb,reach,hold)=(population::way::climb(),population::way::reach(),population::waits());
                if let Ok(line)=std::ffi::CString::new(format!("41Q house {} people ({each:?}), of the limit {} for the casino; desk {}; climb {climb}, reach {reach:.0}, lobby first {hold}, crowded {}",each.iter().sum::<i32>(),room.limit(),maker::desk(),game.crowded(t))){logLine(line.as_ptr())}}
        }
        prof::part("outside");let grew=outdoor.tick(room,&mut game,p,h,t,&mut shore,&mut shift,patrons,seats,own_at);
        dealer_native::sync(&shift);prof::rest(|l|if let Ok(l)=std::ffi::CString::new(l){logLine(l.as_ptr())});
        if grew{scriptWait(0);continue}
        scriptWait(if near || shore::near(p.p) || leisure::near(p.p){0}else{420});
    }
}}
#[no_mangle] pub extern "system" fn DllMain(module:*mut c_void,reason:u32,_:*mut c_void)->i32{
    unsafe{match reason{
        1=>{SLOT_MOD.store(module,Ordering::Release);scriptRegister(module,entry);scriptRegister(module,maker::work);scriptRegister(module,maker::second);scriptRegister(module,maker::third);scriptRegister(module,maker::fourth);scriptRegister(module,maker::fifth);scriptRegister(module,maker::sixth);scriptRegister(module,crate::ink::painter);scriptRegister(module,things::stock_1);scriptRegister(module,things::stock_2);scriptRegister(module,things::stock_3);keyboardHandlerRegister(key)},
        0=>{keyboardHandlerUnregister(key);scriptUnregister(module)},_=>{}
    }}1
}



#[cfg(native_wallet)]
pub(super) fn wallet_actor()->Option<Id>{read::<Id>(PLAYER,&[]).filter(|id|id.valid())}
#[cfg(native_wallet)]
pub(super) fn wallet_checkpoint(actor:Id,wait:bool)->bool{
    if wait{
        economy::hold();
        unsafe{scriptWait(0)}
    }
    wallet_actor()==Some(actor)
}

/// A recorded gesture from the hips up, over whatever the legs and the seat do (cheers.rs). The block of settings is the one the game's scripts fill.
mod gesture{
    use super::*;
    const ASK:u64=0xCDE06B4B579D5D52;const HAVE:u64=0xFF64BF35D8009017;const PLAY:u64=0xB818030E885E113A;
    pub(super) fn fetch(d:u32)->bool{unsafe{if nativeExists(ASK)==0||nativeExists(HAVE)==0||nativeExists(PLAY)==0{return false}call(ASK,&[d as u64]);yes(HAVE,&[d as u64])}}
    pub(super) fn play(id:Id,d:u32,c:u32)->bool{go(id,d,c,false,0.28,0.40,true)}
    /// The whole body, for ever or once.
    pub(super) fn whole(id:Id,c:(u32,u32),again:bool,blend:f32)->bool{go(id,c.0,c.1,again,blend,blend,false)}
    fn go(id:Id,d:u32,c:u32,again:bool,into:f32,out:f32,upper:bool)->bool{
        #[repr(C,align(16))] struct Block([u8;0x100]);let mut b=Block([0;0x100]);let mut put=|at:usize,v:[u8;4]|b.0[at..at+4].copy_from_slice(&v);
        put(0x08,d.to_le_bytes());put(0x0C,c.to_le_bytes());put(0x14,1f32.to_le_bytes());put(0x18,1f32.to_le_bytes());put(0x20,into.to_le_bytes());put(0x24,out.to_le_bytes());put(0x28,(-1i32).to_le_bytes());
        put(0x38,(again as u32).to_le_bytes());if upper{put(0x40,1u32.to_le_bytes());put(0x48,0x8000u32.to_le_bytes());}put(0x50,(-1f32).to_le_bytes());
        unsafe{call(PLAY,&[id.0,id.1,b.0.as_ptr() as u64])};true
    }
}
mod rail{include!("rail.rs");}
pub(crate) mod steady{include!("steady.rs");}
/// The tables that play around him (30 Dec 2026; the owner: "dealers should also be dealing the games... not just standing there until I play at a
/// table", "Npc players should be playing"): a whole game each, as the nearest table always had it (demo.rs), on a stage of its own (display::on_stage).
const _:()=assert!(dealers::MORE==crate::display::AROUND);
struct Around{demo:[Box<play::Demo>;crate::display::AROUND],/** the last thing each one's guest did, as told */acted:[Option<u32>;crate::display::AROUND],asked:u32,/** what each plays, as the log has it */told:[Option<&'static [u8]>;crate::display::AROUND]}
impl Default for Around{fn default()->Self{Self{demo:std::array::from_fn(|_|Box::new(play::Demo::beside())),acted:[None;crate::display::AROUND],asked:0,told:[None;crate::display::AROUND]}}}
impl Around{
    /// One of them plays at this table, or is about to.
    fn has(&self,c:&[u8])->bool{self.demo.iter().any(|d|d.table()==Some(c)||d.pinned().is_some_and(|i|play::Demo::code_of(i)==c))}
}
pub(crate) mod shot{ use super::*; include!("shot.rs"); }
mod maker{use super::*;include!("maker.rs");}
pub(crate) use maker::wash_said;
#[path="../../common/room.rs"] mod room;
#[path="../../common/bound.rs"] mod bound;
pub(crate) fn release_makers(){maker::release();crate::figure::off();crate::quick::off()}

pub(crate) fn release_shot(){performance::stop();shot::release(false)}

pub(crate) fn at_station(u:f32,v:f32,z:f32)->Option<[f32;2]>{shot::at(u,v,z)}
/// Where one cell of the reels the guest plays is on the screen (its four corners, `k` of its full size).
pub(crate) fn on_glass(id:&[u8],u:f32,v:f32)->Option<[f32;2]>{shot::glass(id,u,v)}
pub(crate) fn reel_cell(id:&[u8],reel:usize,row:usize,k:f32)->Option<[[f32;2];4]>{shot::cell(id,reel,row,k)}


mod performance{use super::*;include!("performance.rs");}
pub(crate) fn beat(t:u64)->Option<(u8,u32)>{performance::beat(t)}
/// At this table real cards and chips are ready, and its dealer's hands move them.
fn lively(code:&[u8])->bool{core::str::from_utf8(code).is_ok_and(|c|things::real(c)&&(crate::display::blackjack(c)||crate::display::staged(c)||crate::display::wheel(c)&&crate::news::wheels_turn()))}
/// His own chair, at the table he sits at: the tables around him know nothing of it.
/// The other guests play along at these tables, and their own arms do it.
fn in_company(c:&[u8])->bool{std::str::from_utf8(c).is_ok_and(|c|crate::display::blackjack(c)||crate::display::baccarat(c))}
/// The chairs of this table with a guest of the house, one bit each.
fn guests_at(patrons:&players::Players,c:&[u8])->u8{(1..=5u8).filter(|&n|patrons.sits(c,n)).fold(0,|a,n|a|1<<(n-1))}
/// The other guests at the blackjack table of this stage: their arms are worked while they tap or wave, and their own the rest of the time. `hands`: whose arms are busy.
fn others_act(patrons:&players::Players,table:Option<&'static [u8]>,hands:&mut Vec<Id>,t:u32){
    let mut kept=vec![];let mut able=0u8;
    if let Some(c)=table.filter(|c|in_company(c)&&things::his_own(c)){let own=crate::display::company().0;
        for n in (1..=5u8).filter(|&n|n!=own){if let (Some(id),Some(m))=(patrons.sitter(c,n,t),crate::motions::mark(c,n)){things::embody_seat(n,id,m,false,t);if things::seat_busy(n){hands.push(id);performance::guest_busy(id,t)}if things::knows(n,id){able|=1<<(n-1)}kept.push(n)}}}
    things::leads(able);things::relax_seats(&kept,t)
}
pub(crate) fn viewer_seat()->Option<u8>{if crate::display::stage_no()!=0{return None}performance::current().map(|m|m.n).filter(|&n|n!=0)}
pub(crate) fn viewer_table()->Option<&'static [u8]>{if crate::display::stage_no()!=0{return None}performance::current().map(|m|m.id)}


pub(crate) fn available(p:Player,id:&[u8])->bool{crate::motions::mark(id,0).is_some_and(|m|performance::clear_seat(p,m))}

include!("leisure_native.rs");
mod dealer_native{include!("dealer_native.rs");}
mod worn{include!("worn.rs");}
mod merch{include!("merch.rs");}
pub(crate) mod things{include!("solid_stage.rs");include!("solid_stock.rs");include!("paper.rs");}
/// A test that is followed through the window's own picture while another program lies over it: LegendaryWatch.txt beside
/// this plugin begins with "on". Without that file the house rests while the game is covered, as before.
fn watched()->bool{
    use core::sync::atomic::{AtomicBool,AtomicU64};static BEGAN:std::sync::OnceLock<std::time::Instant>=std::sync::OnceLock::new();
    static ASKED:AtomicU64=AtomicU64::new(0);static ON:AtomicBool=AtomicBool::new(false);
    let now=BEGAN.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64+1;let was=ASKED.load(Ordering::Relaxed);
    if was==0||now-was>=2000{ASKED.store(now,Ordering::Relaxed);
        ON.store(watch_note(),Ordering::Relaxed)}
    ON.load(Ordering::Relaxed)
}
/// The note says "on", and it was written less than half a day ago: a forgotten one must not follow him into a real evening.
fn watch_note()->bool{
    let Some(f)=crate::tester_assets().parent().map(|m|m.join("LegendaryWatch.txt")) else{return false};
    let fresh=std::fs::metadata(&f).and_then(|m|m.modified()).ok().and_then(|w|std::time::SystemTime::now().duration_since(w).ok()).is_none_or(|d|d.as_secs()<12*3600);
    fresh&&std::fs::read_to_string(&f).is_ok_and(|s|s.trim_start().starts_with("on"))
}
/// One of Claude's own test starts: his bench plugin lies beside this one, or the note for a watched test did when it began.
/// Such a run has money of its own: his wallet and the book of The Final Table are neither read nor written.
pub(crate) fn tune_text()->String{crate::tester_assets().parent().map(|m|m.join("LegendaryTune.txt")).and_then(|f|std::fs::read_to_string(f).ok()).unwrap_or_default()}
pub(crate) fn testing()->bool{static T:std::sync::OnceLock<bool>=std::sync::OnceLock::new();*T.get_or_init(||crate::tester_assets().parent().is_some_and(|m|m.join("LegendaryBench44.asi").is_file())||watch_note())}
/// Only in a test run: the first cards of the next hand from the same file, "cards 7d 9c 7d Kh 1" (blackjack: guest, dealer, guest, dealer; Ultimate: his
/// two, the dealer's two, the board, the others'), once for every new line. So a jackpot can be looked at. A normal run never asks.
#[cfg(not(test))]pub(crate) fn next_cards()->Option<Vec<u8>>{
 static DONE:std::sync::Mutex<String>=std::sync::Mutex::new(String::new());
 if !testing(){return None}let t=tune_text();let l=t.lines().map(str::trim).find(|l|l.starts_with("cards "))?;
 let mut d=DONE.lock().ok()?;if *d==l{return None}*d=l.to_string();let c=named_cards(l);(!c.is_empty()).then_some(c)
}
/// "7d Kh 10s As": rank and suit.
pub(crate) fn named_cards(l:&str)->Vec<u8>{l.split_whitespace().skip(1).filter_map(|w|{let s=w.chars().last()?;let r=&w[..w.len()-s.len_utf8()];
 let suit="shdc".find(s.to_ascii_lowercase())? as u8;let rank=match r.to_ascii_uppercase().as_str(){"A"=>1,"J"=>11,"Q"=>12,"K"=>13,n=>n.parse().ok().filter(|n|(2..=10).contains(n))?};Some(resort_games::cards::card(rank,suit))}).collect()}
/// Only in a test run: the button named in LegendaryTune.txt, "press A 7", once for every new line. So a table can be played from outside.
pub(crate) fn ordered(want:Option<crate::host::Key>)->Option<crate::host::Key>{
    use crate::host::Key as K;use std::time::Instant;
    static O:std::sync::Mutex<(Option<Instant>,String,Option<K>)>=std::sync::Mutex::new((None,String::new(),None));
    if !testing(){return None}
    let mut o=O.lock().unwrap_or_else(|e|e.into_inner());
    if o.0.is_none_or(|t|t.elapsed().as_millis()>300){
        let l=tune_text().lines().rev().map(str::trim).find(|l|l.starts_with("press ")).unwrap_or("").to_string();
        if o.0.is_some()&&l!=o.1{o.2=match l.split_whitespace().nth(1){Some("A")=>Some(K::A),Some("B")=>Some(K::B),Some("X")=>Some(K::X),Some("Y")=>Some(K::Y),
            Some("left")=>Some(K::Left),Some("right")=>Some(K::Right),Some("up")=>Some(K::Up),Some("down")=>Some(K::Down),Some("L")=>Some(K::L),Some("R")=>Some(K::R),/* the closer look on and off */Some("Z")=>{ZOOM.fetch_xor(true,Ordering::AcqRel);None}_=>None}}
        o.1=l;o.0=Some(Instant::now());
    }
    let k=o.2?;if want.is_some_and(|w|w!=k){return None}
    o.2=None;Some(k)
}
pub(super) unsafe fn feature(name:&CStr)->bool{unsafe extern "C"{fn getHookFeature(name:*const c_char)->i32;}unsafe{getHookFeature(name.as_ptr())==1}}
pub(crate) fn release_dealers(){steady::off();for k in 0..crate::display::STAGES{crate::display::on_stage(k,things::release)}things::stock_shut();dealer_native::unload()}



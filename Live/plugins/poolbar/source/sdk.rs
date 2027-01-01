//! Native names/IDs adapted from the local ViceHook header (ScriptHook VI NativeDB, CC BY 4.0).
use super::*;
use core::{ffi::{c_char,c_void},sync::atomic::{AtomicPtr,Ordering}};
#[repr(C)]
struct Xyz(f32,f32,f32,f32);
impl From<V> for Xyz { fn from(v:V)->Self{Self(v[0],v[1],v[2],0.)} }
#[repr(C,align(16))]
struct Out([f32;4]);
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
    fn spawnObject(key:u64,p:Xyz,id:*mut Id)->i32;
    fn scriptSpawnCount(kind:i32,count:*mut i32,limit:*mut i32)->i32;
    fn audioPlayAt(path:*const u16,p:Xyz,range:f32,gain:f32,looped:i32)->i32;
    fn audioPlaying(id:i32)->i32;
    fn audioVolume(id:i32,volume:f32)->i32;
    fn audioStop(id:i32)->i32;
    fn pedBoneRotationSet(who:Id,tag:i32,x:f32,y:f32,z:f32)->i32;
    fn pedBoneRotationClear(who:Id,tag:i32);
}
#[link(name="kernel32")]
extern "system" {
    fn GetModuleFileNameW(m:*mut c_void,path:*mut u16,len:u32)->u32;
    fn QueryPerformanceCounter(out:*mut i64)->i32;
    fn QueryPerformanceFrequency(out:*mut i64)->i32;
}
macro_rules! natives {
 ($($name:ident=$num:expr),*$(,)?)=>{$(const $name:u64=$num;)* const IDS:&[u64]=&[$($name),*];}
}
natives!(
 PLAYER=0x6471F11FF69D8A77,TIMER=0x582C0998B0981713,HOUR=0x3D4E6E6637D30DF7,
 PLAYING=0xB7CB1BED799F158E,DEAD=0x18AFB44582A4E077,RAGDOLL=0xA7E3A4AAB81B1688,
 SWIMMING=0xED6A4B3D621CD89C,POSITION=0x6C660BB25792A0F9,EXISTS=0xD1F0E9882BD42914,
 USING=0xA837DD93CB2953EE,ACTIVE=0x7D37D33C55ECA06B,CLOSEST=0x58807E9B3CC54789,
 MODEL=0x6DEF2C9A2589560C,IS_PED_MODEL=0x292E82253C0F6216,PED=0xD225B15A307E896E,
 IS_PLAYER=0x73934974EDACB3CB,VISIBLE=0x805BFB3500369134,DISPLAY=0x37B27ED0E86B4B03,
 ON_SCREEN=0x272487E09EC3EA2A,FALLING=0x0E3B205C046D5EFD,SCENARIO=0xEDD6EAB0ADB4ABC9,
 DELETE=0x066C9A3A33F10EBF,COLLISION=0xAD4630A3414E9FF6,AT_SEAT=0xCB50C32EB2E09E03,
 BLOCK=0x9268240B607556B2,BONE=0x41A551CEC0BD72F7,HEAD=0xBF1794B1E83F8039,
 CAMERA=0x13D4BE90ACAD1FDA,PROJECT=0x3374F13934AF2850,SPHERE=0x05D67639D16BE4A0,
 FREEZE=0x294E68AB82610485,OBJECT=0x5C8A0210F5D85AB9,SET_POS=0x53E25C7ADC65CCAE,
 HEADING=0xBA3B9AE430D463F9,DIMS=0x2FAB58182347222A,DELETE_OBJ=0x78DD3D9C6CE6EBD9,
 MODEL_LOADED=0x622A2E49ED7C4747,VALID=0xF848F103C6D37271,REQUEST=0x9DB903CF05D701C5,
 NEAREST=0xC094893CA71D1F0D,ANY=0x7F07AEBCA854B5CF,
 RELEASE=0xD742B065B5269106,ALPHA=0xE2618458F20896D4,FORWARD=0xA44F6468DBED263F
);
fn call(n:u64,a:&[u64])->*const u64{unsafe{
    nativeInit(n);
    for &v in a {nativePush64(v)}
    nativeCall()
}}
fn read<T:Copy>(n:u64,a:&[u64])->Option<T>{
    let r=call(n,a);
    (!r.is_null()).then(||unsafe{r.cast::<T>().read_unaligned()})
}
fn flag(n:u64,a:&[u64])->Option<bool>{
    match read::<u8>(n,a){Some(0)=>Some(false),Some(1)=>Some(true),_=>None}
}
fn yes(n:u64,a:&[u64])->bool{flag(n,a)==Some(true)}
fn no(n:u64,a:&[u64])->bool{flag(n,a)==Some(false)}
fn f(x:f32)->u64{x.to_bits() as u64}
fn xy(v:V)->u64{f(v[0])|(f(v[1])<<32)}
fn position(id:Id)->Option<V>{read::<V>(POSITION,&[id.0,id.1,0]).filter(|v|sane(*v))}
fn note(event:&[u8],i:usize,number:u32){
    let mut msg=[0u8;124];let mut n=0;
    for part in [b"[PoolBar43] " as &[u8],event,b" ",LABEL.get(i).copied().unwrap_or(b""),b" "]{
        for b in part{if n<100{msg[n]=*b;n+=1}}
    }
    let mut k=1u32;while k<=number/10{k*=10}
    while k!=0 {msg[n]=b'0'+((number/k)%10)as u8;k/=10;n+=1}
    unsafe{logLine(msg.as_ptr().cast())}
}
fn dimensions(k:u64)->(V,V){
    let (mut lo,mut hi)=(Out([f32::NAN;4]),Out([f32::NAN;4]));
    call(DIMS,&[k,&mut lo as *mut Out as u64,&mut hi as *mut Out as u64]);
    ([lo.0[0],lo.0[1],lo.0[2]],[hi.0[0],hi.0[1],hi.0[2]])
}
fn capacity(i:usize)->bool{
    let(mut count,mut limit)=(-1,-1);
    let ok=unsafe{scriptSpawnCount(if i==DESK{2}else{0},&mut count,&mut limit)};
    ok!=0&&count>=0&&(limit==0||count<limit)&&(i==DESK||ledger_room())
}
fn offscreen(at:V,i:usize)->bool{
    let mut x=Out([0.;4]);let mut y=Out([0.;4]);
    no(SPHERE,&[xy(at),f(at[2]),f(if i==DESK{2.65}else{1.64})])
        && no(PROJECT,&[xy(at),f(at[2]),&mut x as *mut Out as u64,&mut y as *mut Out as u64])
}
// A proximity query is a veto only. Its output is never used as a target.
fn vacant(at:V,i:usize,own:Id)->bool{
    let mut nearby=AlignedId(NONE);
    let r=if i==DESK{1.23}else{0.72};
    match flag(CLOSEST,&[xy(at),f(at[2]),f(r),1,1,&mut nearby.0 as *mut Id as u64,0,1,0,0]){
        Some(false)=>nearby.0==NONE,
        Some(true)=>own.valid()&&nearby.0==own,
        None=>false
    }
}
/// Metres from the eye at which a guest may come (and fade in) in plain view, and how long the fading takes.
const FAR:f32=14.;
const FADE:u32=900;
fn permitted(at:V,i:usize,id:Id,p:V,cam:V)->bool{
    // 22 Dec 2026: from far enough nobody sees a guest fade in, so they no longer wait until he looks away.
    let far=d2(at,cam)>FAR*FAR;
    in_range(p,cam,at,i)&&(far||offscreen(at,i))&&vacant(at,i,id)
        && (far||!id.valid()||no(ON_SCREEN,&id.args()))
}
// Only successful creation results enter the ledger. Missing identity data suspends
// work. A recycled handle or a different model is never reclaimed or deleted.
fn ours(id:Id,i:usize,k:u64,player:Id)->Option<bool>{
    if !id.valid()||id==player{return Some(false)}
    let a=&id.args();
    if !flag(EXISTS,a)?{return Some(false)}
    let model=read::<u64>(MODEL,a)?;
    if model==0{return None}
    if model!=k{return Some(false)}
    if i==DESK{flag(OBJECT,a)}else{Some(flag(PED,a)?&&!flag(IS_PLAYER,a)?)}
}
/// `late`: a dancer whose steps still load may already stand there.
fn pose(i:usize,s:Slot,late:bool)->bool{
    let id=s.id;let a=&id.args();
    let Some(root)=position(id) else{return false};
    if !yes(COLLISION,a){return false}
    if (i==DESK||i==HOST||i>=WET)&& !read::<V>(FORWARD,a).is_some_and(|v|s.aim.facing(i,v)){return false}
    if i==DESK{return s.aim.aligned(i,root,None)}
    if i==DJ && s.attempt%4==3{
        return yes(ANY,&[id.0,id.1,0])&&yes(ACTIVE,&[id.0,id.1,0])&&no(FALLING,a)&&no(DEAD,a)&&no(RAGDOLL,a)&&d2(root,addz(CENTER,ORIGIN))<1.7*1.7
    }
    // 41Q observed that the generic stool can resolve to its waiting variant.
    // A random running task or another standing scenario never qualifies.
    let matches=yes(USING,&[id.0,id.1,s.aim.action]) ||
        (i>=WET && s.aim.action==STOOLS[0] && yes(USING,&[id.0,id.1,STOOLS[1]]));
    if !(yes(ACTIVE,&[id.0,id.1,0])||late&&(i==DJ||(DANCE..WET).contains(&i)))||!matches
        || !no(FALLING,a)|| !no(DEAD,a)|| !no(RAGDOLL,a)|| !no(SWIMMING,a)
        || !matches!(read::<i32>(BONE,&[id.0,id.1,0x5226]),Some(0..)){return false}
    s.aim.aligned(i,root,read::<V>(HEAD,&[id.0,id.1,0x5226,0,0]))
}
/// Why a pose is not there yet, for the log: 1 no ground, 2 faces away, 4 another activity, 8 none active, 16 falling, dead or swimming,
/// 32 no head bone, 64 not at his mark (then the metres off: across in cm, up in cm, head over the root in cm).
fn why(i:usize,s:Slot)->u32{
    let id=s.id;let a=&id.args();let Some(root)=position(id) else{return 128};let mut w=0;
    if !yes(COLLISION,a){w|=1}
    if (i<=HOST||i>=WET)&& !read::<V>(FORWARD,a).is_some_and(|v|s.aim.facing(i,v)){w|=2}
    if !(yes(USING,&[id.0,id.1,s.aim.action])||(i>=WET&&s.aim.action==STOOLS[0]&&yes(USING,&[id.0,id.1,STOOLS[1]]))){w|=4}
    if !yes(ACTIVE,&[id.0,id.1,0]){w|=8}
    if !no(FALLING,a)|| !no(DEAD,a)|| !no(RAGDOLL,a)|| !no(SWIMMING,a){w|=16}
    if !matches!(read::<i32>(BONE,&[id.0,id.1,0x5226]),Some(0..)){w|=32}
    let head=read::<V>(HEAD,&[id.0,id.1,0x5226,0,0]);
    if !s.aim.aligned(i,root,head){w|=64}
    let e=if i>=WET{s.aim.point}else{s.aim.standing(i)};let cm=|x:f32|((x*100.) as i32+500).clamp(0,999) as u32;
    let across={let (x,y)=(root[0]-e[0],root[1]-e[1]);let q=x*x+y*y;let mut r=0.;while r*r<q&&r<9.{r+=0.01}r};
    note(b"off by cm across, up, head (500 = 0)",i,cm(across)*1_000_000+cm(root[2]-e[2])*1000+head.map_or(0,|h|cm(h[2]-e[2])));
    w
}
fn visibility(id:Id,on:bool){call(DISPLAY,&[id.0,id.1,on as u64]);}
fn clear_arm(id:Id,mask:&mut u8){
    for (j,&t) in TAGS.iter().enumerate(){
        if *mask&(1<<j)!=0{unsafe{pedBoneRotationClear(id,t)}}
    }
    *mask=0
}
fn tend(scene:&mut Scene,player:Id,now:u32,gain:f32){
    let s=scene.slots[HOST];
    if !s.visible(){return}
    let gesture=if scene.slots[WET+1].visible(){service(elapsed(now,s.since),gain)}else{None};
    if (gesture.is_none()&&scene.gestures==0)||ours(s.id,HOST,s.aim.model,player)!=Some(true){return}
    if let Some(pose)=gesture{
        // the hook turns 64 bones for all plugins together; when they are taken, he waits a while before he asks again
        if scene.gestures==0&&scene.refused!=0&&now.wrapping_sub(scene.refused)<2500{return}
        for (j,&[x,y,z]) in pose.iter().enumerate(){
            if unsafe{pedBoneRotationSet(s.id,TAGS[j],x,y,z)}!=0{scene.gestures|=1<<j}
            else{scene.refused=now.max(1);break}
        }
    }else{clear_arm(s.id,&mut scene.gestures)}
}
static MODULE:AtomicPtr<c_void>=AtomicPtr::new(core::ptr::null_mut());
include!("sound.rs");
include!("director.rs");
include!("main.rs");


//! Native names/IDs adapted from the local ViceHook header (ScriptHook VI NativeDB, CC BY 4.0).
use super::*;
#[cfg(not(test))]use core::sync::atomic::AtomicPtr;
use core::{ffi::{c_char,c_void},};
#[repr(C)]
struct Xyz(f32,f32,f32,f32);
impl From<V> for Xyz { fn from(v:V)->Self{Self(v[0],v[1],v[2],0.)} }
#[repr(C,align(16))]
struct Out([f32;4]);
#[cfg(not(test))]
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
    fn unloadHandlerRegister(m:*mut c_void,handler:extern "C" fn());
    fn eventSubscribe(m:*mut c_void,name:*const c_char,cb:extern "C" fn(*const c_char,*const c_char,*mut c_void),ctx:*mut c_void)->i32;
}
#[cfg(not(test))]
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
 GO=0xB0E190742894A84B, STOP=0x126CE6A66E641EC1, TURN=0xF53C7A8EE2256CF5,
 CLEAR=0xE9500D321E10C3ED, ATTACH=0x54F86920946442C7, LINKED=0x6B68FAC1EAB5C3AD,
 TOUCH=0xF6BAC47309907DF6, SPEECH=0x66F840526F8D374B,
 PLAYER=0x6471F11FF69D8A77,TIMER=0x582C0998B0981713,
 PLAYING=0xB7CB1BED799F158E,DEAD=0x18AFB44582A4E077,RAGDOLL=0xA7E3A4AAB81B1688,
 POSITION=0x6C660BB25792A0F9,EXISTS=0xD1F0E9882BD42914,
 USING=0xA837DD93CB2953EE,CLOSEST=0x58807E9B3CC54789,
 MODEL=0x6DEF2C9A2589560C,IS_PED_MODEL=0x292E82253C0F6216,PED=0xD225B15A307E896E,
 IS_PLAYER=0x73934974EDACB3CB,VISIBLE=0x805BFB3500369134,DISPLAY=0x37B27ED0E86B4B03,
 ON_SCREEN=0x272487E09EC3EA2A,FALLING=0x0E3B205C046D5EFD,SCENARIO=0xEDD6EAB0ADB4ABC9,
 DELETE=0x066C9A3A33F10EBF,COLLISION=0xAD4630A3414E9FF6,
 BLOCK=0x9268240B607556B2,BONE=0x41A551CEC0BD72F7,
 CAMERA=0x13D4BE90ACAD1FDA,PROJECT=0x3374F13934AF2850,SPHERE=0x05D67639D16BE4A0,
 FREEZE=0x294E68AB82610485,OBJECT=0x5C8A0210F5D85AB9,SET_POS=0x53E25C7ADC65CCAE,
 HEADING=0xBA3B9AE430D463F9,DELETE_OBJ=0x78DD3D9C6CE6EBD9,
 MODEL_LOADED=0x622A2E49ED7C4747,VALID=0xF848F103C6D37271,REQUEST=0x9DB903CF05D701C5,
 RELEASE=0xD742B065B5269106,ALPHA=0xE2618458F20896D4,
);
#[cfg(not(test))]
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
    for part in [b"[Walkers76] " as &[u8],event,b" ",LABEL.get(i).copied().unwrap_or(b""),b" "]{
        for b in part{if n<100{msg[n]=*b;n+=1}}
    }
    let mut k=1u32;while k<=number/10{k*=10}
    while k!=0 {msg[n]=b'0'+((number/k)%10)as u8;k/=10;n+=1}
    unsafe{logLine(msg.as_ptr().cast())}
}
fn capacity(i:usize)->bool{
    let(mut count,mut limit)=(-1,-1);
    let ok=unsafe{scriptSpawnCount(if i>=N{2}else{0},&mut count,&mut limit)};
    ok!=0&&count>=0&&(limit==0||count<limit)&&(i>=N||ledger_room())
}
fn offscreen(at:V,i:usize)->bool{
    let mut x=Out([0.;4]);let mut y=Out([0.;4]);
    no(SPHERE,&[xy(at),f(at[2]),f(if i>=N{1.65}else{1.64})])
        && no(PROJECT,&[xy(at),f(at[2]),&mut x as *mut Out as u64,&mut y as *mut Out as u64])
}
// A proximity query is a veto only. Its output is never used as a target.
fn vacant(at:V,i:usize,own:Id)->bool{
    let mut nearby=AlignedId(NONE);
    let r=if i>=N{0.88}else{0.72};
    match flag(CLOSEST,&[xy(at),f(at[2]),f(r),1,1,&mut nearby.0 as *mut Id as u64,0,1,0,0]){
        Some(false)=>nearby.0==NONE,
        Some(true)=>own.valid()&&nearby.0==own,
        None=>false
    }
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
    if i>=N{flag(OBJECT,a)}else{Some(flag(PED,a)?&&!flag(IS_PLAYER,a)?)}
}
fn visibility(id:Id,on:bool){call(DISPLAY,&[id.0,id.1,on as u64]);}

#[cfg(test)] include!("mock.rs");
include!("driver.rs");
#[cfg(not(test))] include!("main.rs");
#[cfg(test)]mod tests{use super::*;include!("tests.rs");}
#[cfg(test)]fn ledger_room()->bool{true}

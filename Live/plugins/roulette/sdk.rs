//! ViceHook 0.23 public SDK ABI. Native IDs adapted from ScriptHook VI NativeDB (CC BY 4.0).
//! No private engine accesses. This DLL is a display client only.
use super::*;
use core::{cell::UnsafeCell,ffi::{c_char,c_void,CStr},ptr::null_mut,sync::atomic::{AtomicPtr,Ordering}};
type Module=*mut c_void;
type Fiber=extern "C" fn();
#[repr(C)]
struct Xyz(f32,f32,f32,f32);
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{
    fn scriptRegister(m:Module,entry:Fiber);
    fn scriptRegisterAdditionalThread(m:Module,entry:Fiber);
    fn unloadHandlerRegister(m:Module,callback:Fiber);
    fn scriptUnregister(m:Module);
    fn scriptWait(ms:u32);
    fn getGameVersion()->u32;
    fn getHookVersion()->u32;
    fn logLine(line:*const c_char);
    fn nativeExists(n:u64)->i32;
    fn nativeInit(n:u64);
    fn nativePush64(value:u64);
    fn nativeCall()->*const u64;
    fn spawnObject(key:u64,p:Xyz,id:*mut Id)->i32;
    fn scriptSpawnCount(kind:i32,count:*mut i32,limit:*mut i32)->i32;
    fn eventSubscribe(module:Module,name:*const c_char,handler:extern "C" fn(*const c_char,*const c_char,Module),ctx:Module)->i32;
    fn eventUnsubscribe(id:i32)->i32;
    fn eventEmit(name:*const c_char,json:*const c_char)->i32;
}
macro_rules! natives{
    ($($n:ident=$v:expr),*)=>{$(const $n:u64=$v;)* const IDS:&[u64]=&[$($n),*];}
}
natives!(
    PLAYER=0x6471F11FF69D8A77,TIMER=0x582C0998B0981713,FRAME=0x030EFF3E882056A7,
    POS=0x6C660BB25792A0F9,EXISTS=0xD1F0E9882BD42914,IS_PLAYER=0x73934974EDACB3CB,
    OBJECT=0x5C8A0210F5D85AB9,MODEL=0x6DEF2C9A2589560C,DISPLAY=0x37B27ED0E86B4B03,
    DELETE=0x78DD3D9C6CE6EBD9,COLLISION=0xF6BAC47309907DF6,FREEZE=0x294E68AB82610485,
    SET_POS=0x53E25C7ADC65CCAE,SET_ROT=0x0121BBE16337CEB2,VALID=0xF848F103C6D37271,
    LOADED=0x622A2E49ED7C4747,REQUEST=0x9DB903CF05D701C5,RELEASE=0xD742B065B5269106
);
pub(crate) fn call(n:u64,args:&[u64])->*const u64{unsafe{
    nativeInit(n);for &x in args{nativePush64(x)}nativeCall()
}}
pub(crate) fn read<T:Copy>(n:u64,args:&[u64])->Option<T>{
    let p=call(n,args);(!p.is_null()).then(||unsafe{p.cast::<T>().read_unaligned()})
}
fn flag(n:u64,args:&[u64])->Option<bool>{
    match read::<u8>(n,args){Some(1)=>Some(true),Some(0)=>Some(false),_=>None}
}
fn f(x:f32)->u64{x.to_bits() as u64}
fn xy(x:V)->u64{f(x[0])|(f(x[1])<<32)}
struct Game;
impl Game{
    fn ours(&mut self,id:Id,key:u64)->Option<bool>{
        let args=&[id.0,id.1];
        if !flag(EXISTS,args)?||!flag(OBJECT,args)?{return Some(false)}
        let k=read::<u64>(MODEL,args)?;
        if k==0{return None}
        Some(k==key)
    }
    fn hide(&mut self,id:Id,hide:bool){call(DISPLAY,&[id.0,id.1,(!hide) as u64]);}
    fn setup(&mut self,id:Id,p:V){
        let Id(a,b)=id;
        call(COLLISION,&[a,b,0,0,0]);call(FREEZE,&[a,b,1]);
        call(SET_POS,&[a,b,xy(p),f(p[2]),0,0,0,f(-1.)]);
    }
    fn move_exact(&mut self,id:Id,p:V){call(SET_POS,&[id.0,id.1,xy(p),f(p[2]),0,0,0,f(-1.)]);}
    fn rotate(&mut self,id:Id,v:V,order:u64){
        call(SET_ROT,&[id.0,id.1,xy(v),f(v[2]),order,1]);
    }
    fn destroy(&mut self,id:Id){let mut copy=id;call(DELETE,&[&mut copy as *mut Id as u64]);}
    fn request(&mut self,k:u64)->bool{
        if flag(VALID,&[k])!=Some(true){return false}
        call(REQUEST,&[k,0]);true
    }
    fn loaded(&mut self,k:u64)->bool{flag(LOADED,&[k])==Some(true)}
    fn release(&mut self,k:u64){call(RELEASE,&[k]);}
}
fn player()->Option<V>{
    let Id(a,b)=read::<Id>(PLAYER,&[])?;
    if (a|b)==0 || !flag(EXISTS,&[a,b])?||!flag(IS_PLAYER,&[a,b])?{return None}
    read::<V>(POS,&[a,b,0])
}
fn note(t:&CStr){unsafe{logLine(t.as_ptr())}}
pub(crate) fn exists(n:u64)->bool{unsafe{nativeExists(n)!=0}}
include!("host.rs");


//! Native IDs adapted from ScriptHook VI NativeDB (CC BY 4.0) via
//! https://github.com/0x000NULL/vicehook/tree/66b29fa/sdk/inc and the team's 41Q host.
//! Only the script calls SDK functions. No file reads, mixer or input on this thread.
use super::{mail::Mail,mixer::{Point,Sample,room},pods::{COUNT,WINS}};
use core::{ffi::CStr,sync::atomic::{AtomicU64,Ordering::*}};
pub static MAIL:Mail=Mail::NEW;
static NOTICE:AtomicU64=AtomicU64::new(0);
pub fn queue_win(session:u32,pod:usize,timer:u32){
    let ticket=((session as u64 & 0x00ff_ffff)<<8)|(pod as u64+1);
    if pod<COUNT{NOTICE.store(((timer as u64)<<32)|ticket,Release)}
}
pub fn site([x,y,z]:Point)->Point{
    let (a,b)=(x+116.05,y-3119.125);
    [a*0.9396926-b*0.3420201,-a*0.3420201-b*0.9396926,z]
}
pub fn publish(session:u32,timer:u32,world:Option<Point>)->Option<&'static CStr>{
    let s=Sample{timer,point:site(world.unwrap_or([0.;3])),valid:world.is_some()};
    MAIL.post(s);
    if NOTICE.load(Acquire)==0{return None}
    let bits=NOTICE.swap(0,AcqRel);
    let age=timer.wrapping_sub((bits>>32)as u32);
    if (bits as u32)>>8!=session&0x00ff_ffff || age>180 || !s.valid || room(s.point)<=0.{return None}
    WINS.get((bits as u8).checked_sub(1)? as usize).copied()
}
pub fn reset(){NOTICE.store(0,Release);MAIL.post(Sample::EMPTY)}
#[cfg(not(test))]
pub use live::{ACTIVE,MODULE};
#[cfg(not(test))]
mod live{
    use super::*;
    use crate::files::Handle;
    use core::{ffi::{c_void,c_char},ptr::null_mut,sync::atomic::{AtomicU32,AtomicPtr}};
    type Entry=extern "C" fn();
    #[link(name="ViceHook",kind="raw-dylib")]
    extern "C"{
        fn scriptRegister(module:Handle,entry:Entry);
        fn unloadHandlerRegister(module:Handle,on_exit:Entry);
        fn scriptUnregister(module:Handle);
        fn scriptWait(ms:u32);
        fn logLine(msg:*const c_char);
        fn nativeExists(id:u64)->i32;
        fn nativeInit(id:u64);
        fn nativePush64(value:u64);
        fn nativeCall()->*const u64;
        fn getGameVersion()->u32;
        fn getHookVersion()->u32;
        fn eventEmit(name:*const c_char,json:*const c_char)->i32;
    }
    pub static MODULE:AtomicPtr<c_void>=AtomicPtr::new(null_mut());
    pub static ACTIVE:AtomicU32=AtomicU32::new(0);
    static SEQUENCE:AtomicU32=AtomicU32::new(0);
    const PLAYER:u64=0x6471F11FF69D8A77;
    const EXISTS:u64=0xD1F0E9882BD42914;
    const HUMAN:u64=0x73934974EDACB3CB;
    const POS:u64=0x6C660BB25792A0F9;
    const TIMER:u64=0x582C0998B0981713;
    fn value<T:Copy>(id:u64,args:&[u64])->Option<T>{unsafe{
        nativeInit(id);for &a in args{nativePush64(a)}
        let r=nativeCall();
        (!r.is_null()).then(||r.cast::<T>().read_unaligned())
    }}
    fn player()->Option<Point>{
        let id=value::<[u64;2]>(PLAYER,&[])?;
        if id==[0,0] || value::<u8>(EXISTS,&id)?!=1 || value::<u8>(HUMAN,&id)?!=1{return None}
        value::<Point>(POS,&[id[0],id[1],0])
    }
    extern "C" fn main(){unsafe{
        if getGameVersion()!=1794606036 || getHookVersion()<0x001700 ||
          [PLAYER,EXISTS,HUMAN,POS,TIMER].iter().any(|&id|nativeExists(id)==0){
            logLine(c"[Floor76] Needs 41Q and hook 0.23 player and clock functions.".as_ptr());
            loop{scriptWait(60000)}
        }
        if ACTIVE.load(Acquire)==0{
            reset();
            let token=SEQUENCE.fetch_add(1,AcqRel).wrapping_add(1).max(1);
            ACTIVE.store(token,Release);
            if !crate::worker::submit(token){
                ACTIVE.store(0,Release);
                logLine(c"[Floor76] Could not start audio worker.".as_ptr());
                loop{scriptWait(60000)}
            }
        }
        loop{
            if let Some(t)=value::<u32>(TIMER,&[]){
                if let Some(json)=publish(ACTIVE.load(Acquire),t,player()){
                    eventEmit(c"legendary.vibe.win".as_ptr(),json.as_ptr());
                }
            }else{reset()}
            scriptWait(24)
        }
    }}
    extern "C" fn release(){
        ACTIVE.store(0,Release);
        reset();
    }
    #[no_mangle]
    pub extern "C" fn ViceHookOnLoad(){
        let m=MODULE.load(Acquire);
        unsafe{unloadHandlerRegister(m,release);scriptRegister(m,main);}
    }
    #[no_mangle]
    pub extern "system" fn DllMain(m:Handle,why:u32,reserved:Handle)->i32{
        match why{
            1=>MODULE.store(m,Release),
            0 if reserved.is_null()=>{ACTIVE.store(0,Release);unsafe{scriptUnregister(m);}}
            _=>()
        }
        1
    }
}


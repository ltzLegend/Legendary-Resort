//! Only this module knows the ViceHook SDK. No engine memory access.
//! Native IDs adapted from ScriptHook VI NativeDB (CC BY 4.0), via
//! https://github.com/0x000NULL/vicehook/tree/66b29fa/sdk/inc .
use super::{config::{self,OFF},files::Handle,map::{site,Point},mail::Mail,mixer::Sample};
use core::{ffi::c_char,sync::atomic::{AtomicU8,Ordering::*}};
pub static MAIL:Mail=Mail::NEW;
static SONG:AtomicU8=AtomicU8::new(OFF);
pub extern "C" fn receive(_: *const c_char,json:*const c_char,_:Handle){
    if json.is_null(){return}
    for n in 0..=192{
        if unsafe{*json.add(n)}==0{
            let bytes=unsafe{core::slice::from_raw_parts(json as *const u8,n)};
            if let Some(choice)=config::music_event(bytes){SONG.store(choice,Release)}
            return
        }
    }
}
pub fn publish(frame:u32,timer:u32,hour:u32,world:Option<Point>){
    MAIL.post(Sample{frame,timer,hour,request:SONG.load(Acquire),valid:world.is_some(),point:site(world.unwrap_or([0.;3]))})
}
pub fn reset(){SONG.store(OFF,Release);MAIL.post(Sample::EMPTY)}
#[cfg(not(test))]
pub use live::{ACTIVE,MODULE};
#[cfg(not(test))]
mod live{
    use super::*;
    use core::{ffi::c_void,ptr::null_mut,sync::atomic::{AtomicU32,AtomicPtr,AtomicI32}};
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
        fn eventSubscribe(module:Handle,name:*const c_char,cb:extern "C" fn(*const c_char,*const c_char,Handle),ctx:Handle)->i32;
        fn eventUnsubscribe(sub:i32)->i32;
    }
    pub static MODULE:AtomicPtr<c_void>=AtomicPtr::new(null_mut());
    pub static ACTIVE:AtomicU32=AtomicU32::new(0);
    static SEQUENCE:AtomicU32=AtomicU32::new(0);
    static SUB:AtomicI32=AtomicI32::new(0);
    const PLAYER:u64=0x6471F11FF69D8A77;
    const EXISTS:u64=0xD1F0E9882BD42914;
    const HUMAN:u64=0x73934974EDACB3CB;
    const POS:u64=0x6C660BB25792A0F9;
    const HOUR:u64=0x3D4E6E6637D30DF7;
    const TIMER:u64=0x582C0998B0981713;
    const FRAME:u64=0x030EFF3E882056A7;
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
    fn sample(){
        let f=value::<u32>(FRAME,&[]);
        let t=value::<u32>(TIMER,&[]);
        let h=value::<u32>(HOUR,&[]);
        if let (Some(frame),Some(timer),Some(hour))=(f,t,h){publish(frame,timer,hour,player())}
        else{MAIL.post(Sample::EMPTY)}
    }
    extern "C" fn main(){unsafe{
        if getGameVersion()!=1794606036 || getHookVersion()<0x001700 ||
          [PLAYER,EXISTS,HUMAN,POS,HOUR,TIMER,FRAME].iter().any(|&id|nativeExists(id)==0){
            logLine(c"[Sound76] Needs 41Q and ViceHook 0.23 player and clock functions.".as_ptr());
            loop{scriptWait(60000)}
        }
        if ACTIVE.load(Acquire)==0{
            reset();
            let sub=eventSubscribe(MODULE.load(Acquire),c"legendary.music".as_ptr(),receive,null_mut());
            if sub<=0{logLine(c"[Sound76] Penthouse events unavailable. Keeping suite silent.".as_ptr());}
            SUB.store(sub,Release);
            let token=SEQUENCE.fetch_add(1,AcqRel).wrapping_add(1).max(1);
            ACTIVE.store(token,Release);
            if !crate::worker::submit(token){
                ACTIVE.store(0,Release);
                logLine(c"[Sound76] Could not start audio worker.".as_ptr());
                loop{scriptWait(60000)}
            }
        }
        loop{sample();scriptWait(0)}
    }}
    extern "C" fn release(){
        ACTIVE.store(0,Release);
        let sub=SUB.swap(0,AcqRel);
        if sub>0{unsafe{eventUnsubscribe(sub);}}
        reset();
    }
    // Runs once per ViceHook load, even if an old worker still holds a
    // temporary library reference while it retires outside the loader lock.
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


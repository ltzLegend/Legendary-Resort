//! Worker lifetime is independent of script thread migration. A temporary
//! module reference is released by Windows AFTER the final return. A hot
//! reload can submit the next worker without waiting on the game thread.
use core::{ffi::c_char,ptr::null_mut,sync::atomic::{AtomicBool,Ordering::*}};
use super::{files::{self,Handle},config::{self,DEFAULTS,N},audio::Audio,mixer::Mixer,host::{ACTIVE,MODULE,MAIL}};
#[link(name="kernel32")]
extern "system"{
    fn GetModuleHandleExW(flags:u32,addr:*const u16,m:*mut Handle)->i32;
    fn TrySubmitThreadpoolCallback(f:unsafe extern "system" fn(Handle,Handle),ctx:Handle,env:Handle)->i32;
    fn FreeLibraryWhenCallbackReturns(inst:Handle,m:Handle);
    fn CallbackMayRunLong(inst:Handle)->i32;
    fn FreeLibrary(m:Handle)->i32;
    fn Sleep(ms:u32);
    fn GetTickCount64()->u64;
    fn OutputDebugStringA(msg:*const c_char);
}
static OWNER:AtomicBool=AtomicBool::new(false);
pub fn submit(session:u32)->bool{unsafe{
    let mut module=null_mut();
    if GetModuleHandleExW(4,work as *const () as *const u16,&mut module)==0{return false}
    if TrySubmitThreadpoolCallback(work,session as usize as Handle,null_mut())!=0{return true}
    FreeLibrary(module);false
}}
unsafe extern "system" fn work(inst:Handle,cookie:Handle){
    let token=cookie as usize as u32;
    let module=MODULE.load(Acquire);
    FreeLibraryWhenCallbackReturns(inst,module);
    CallbackMayRunLong(inst);
    while ACTIVE.load(Acquire)==token{
        if OWNER.compare_exchange(false,true,AcqRel,Relaxed).is_ok(){
            if ACTIVE.load(Acquire)==token{run(token,module)}
            OWNER.store(false,Release);
            return
        }
        Sleep(5);
    }
}
fn now()->u64{unsafe{GetTickCount64()}}
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{fn logLine(msg:*const core::ffi::c_char);} // it holds its own lock: any thread may write a line
fn message(s:&core::ffi::CStr){unsafe{OutputDebugStringA(s.as_ptr())};line(&[s.to_bytes()])}
/// One line in ViceHook.log, put together from parts.
fn line(parts:&[&[u8]]){
    let mut b=[0u8;160];let mut n=0;
    for p in parts{for &c in *p{if n<b.len()-1&&c>=32{b[n]=c;n+=1}}}
    unsafe{logLine(b.as_ptr().cast())}
}
fn two(n:usize)->[u8;2]{[b'0'+(n/10%10) as u8,b'0'+(n%10) as u8]}

fn run(session:u32,module:Handle){
    let active=||ACTIVE.load(Acquire)==session;
    let mut path=[0;files::PATH_LEN];
    let Some(base)=files::directory(module,&mut path)else{return};
    let mut bytes=[0u8;4096];
    let mut last=[0u8;4096];
    let mut length=files::read_settings(base,&mut last).unwrap_or(0);
    let Some(mut cfg)=config::parse(&last[..length]).or_else(||{
        message(c"[Floor76] Initial settings unavailable. Using built-in defaults.\n");
        config::parse(DEFAULTS)
    })else{return};
    let Some(mut audio)=Audio::open(session)else{message(c"[Floor76] No output endpoint.\n");return};
    for i in 0..N{
        if !active(){return}
        if audio.prepare(base,i).is_none(){
            message(c"[Floor76] Missing or unsupported WAV. Leaving this cue out.\n");
        }
    }
    if audio.lengths.iter().all(|&n|n==0){return}
    line(&[b"LegendaryFloor76 ready: ",&two(audio.lengths.iter().filter(|&&n|n!=0).count()),b" of ",&two(N),b" sounds of the slot floor"]);
    let mut mix=Mixer::new(audio.lengths,(now()as u32)^session.rotate_left(13));
    let mut next=now()+1000;
    while active(){
        let t=now();
        if t>=next{
            next=t+1000;
            if let Some(n)=files::read_settings(base,&mut bytes){
                if n!=length || bytes[..n]!=last[..n]{
                    match config::parse(&bytes[..n]){
                        Some(new)=>{cfg=new;message(c"[Floor76] Settings applied.\n")}
                        None=>message(c"[Floor76] Rejected partial or invalid save. Last mix kept.\n"),
                    }
                    last[..n].copy_from_slice(&bytes[..n]);length=n;
                }
            }
        }
        if let Some(s)=MAIL.peek(){
            if !active(){break}
            mix.step(&mut audio,s,&cfg,now());
        }
        unsafe{Sleep(10)}
    }
    mix.clear(&mut audio);
}

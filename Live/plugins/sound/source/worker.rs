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
    // Two small fixed buffers. A parse only follows a byte change, and a
    // partial save never replaces the last good live settings.
    let mut initial=[0u8;8192];
    let n=files::read_settings(base,&mut initial).unwrap_or(0);
    let selected=config::parse(&initial[..n]).or_else(||{
        message(c"[Sound76] Initial settings unavailable. Using built-in defaults.\n");
        config::parse(DEFAULTS)
    });
    let Some(first)=selected else{return};
    let Some(mut audio)=Audio::open() else{message(c"[Sound76] No audio endpoint.\n");return};
    for k in 0..N{
        if !active(){return}
        if audio.queue(base,&first,k).is_none(){
            if k<config::FIRST{
                message(c"[Sound76] Legacy WAV missing or unsupported. That source stays silent.\n")
            }else{
                message(c"[Sound76] Booth night.wav unavailable. Skipping the DJ selection.\n")
            }
        }
    }
    line(&[b"LegendarySound76 ready: ",&two(audio.available.iter().filter(|&&v|v).count()),b" of ",&two(N),b" songs and room sounds"]);
    let mut current=first.config;
    let mut mix=Mixer::new(audio.available);
    let mut bytes=[0u8;8192];
    let mut last=initial;
    let mut length=n;
    let mut next=now()+1000;
    while active(){
        let t=now();
        if t>=next{
            next=t+1000;
            if let Some(n)=files::read_settings(base,&mut bytes){
                if n!=length || bytes[..n]!=last[..n]{
                    match config::parse(&bytes[..n]){
                        Some(p) if p.tracks==first.tracks && p.beds==first.beds && p.booth==first.booth=>{
                            current=p.config;
                            message(c"[Sound76] Settings applied.\n")
                        }
                        Some(_)=>message(c"[Sound76] Bank paths changed. Reload plugin to remap audio.\n"),
                        None=>message(c"[Sound76] Settings rejected. Keeping last valid mix.\n"),
                    }
                    last[..n].copy_from_slice(&bytes[..n]);length=n;
                }
            }
        }
        if let Some(s)=MAIL.peek(){
            if !active(){break}
            mix.step(&mut audio,s,&current,now());
        }
        unsafe{Sleep(5)}
    }
    mix.clear(&mut audio);
    // Audio::drop destroys voices before unmapping their buffers.
}


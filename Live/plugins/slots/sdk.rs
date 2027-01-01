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
    fn eventSubscribe(module:Module,name:*const c_char,handler:extern "C" fn(*const c_char,*const c_char,Module),ctx:Module)->i32;
    fn eventUnsubscribe(id:i32)->i32;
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
fn call(n:u64,args:&[u64])->*const u64{unsafe{
    nativeInit(n);for &x in args{nativePush64(x)}nativeCall()
}}
fn read<T:Copy>(n:u64,args:&[u64])->Option<T>{
    let p=call(n,args);(!p.is_null()).then(||unsafe{p.cast::<T>().read_unaligned()})
}
fn flag(n:u64,args:&[u64])->Option<bool>{
    match read::<u8>(n,args){Some(1)=>Some(true),Some(0)=>Some(false),_=>None}
}
fn f(x:f32)->u64{x.to_bits() as u64}
fn xy(x:V)->u64{f(x[0])|(f(x[1])<<32)}
struct Game;
impl Host for Game{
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
// ViceHook dispatches scripts, subscriptions and unload serially on its script thread.
// No Rust reference to STATE crosses scriptWait or spawnObject. The SDK's out
// pointers live in separate storage so an unload can check a completed result.
struct Shared<T>(UnsafeCell<T>);
unsafe impl<T> Sync for Shared<T>{}
static STATE:Shared<Runtime>=Shared(UnsafeCell::new(INITIAL));
static PENDING:[Shared<Id>;WORKERS]=[const{Shared(UnsafeCell::new(NULL))};WORKERS];
static KEYS:[Shared<u64>;WORKERS]=[const{Shared(UnsafeCell::new(0))};WORKERS];
static SUB:Shared<i32>=Shared(UnsafeCell::new(0));
static MODULE:AtomicPtr<c_void>=AtomicPtr::new(null_mut());
extern "C" fn event(_: *const c_char,json:*const c_char,_:Module){
    if json.is_null(){return}
    let Some(t)=read::<u32>(TIMER,&[]) else{return};
    let mut n=0;
    while n<=2048&&unsafe{json.add(n).read()}!=0{n+=1}
    if n>2048{return}
    let bytes=unsafe{core::slice::from_raw_parts(json.cast::<u8>(),n)};
    if !unsafe{(&mut *STATE.0.get()).event(bytes,t)}{
        note(c"[Slots45] rejected invalid station, grid or event")
    }
}
extern "C" fn unload(){
    unsafe{
        let n=SUB.0.get().replace(0);
        if n>0{eventUnsubscribe(n);}
        (&mut *STATE.0.get()).cleanup(&mut Game);
        for i in 0..WORKERS{
            let id=PENDING[i].0.get().replace(NULL);
            let k=KEYS[i].0.get().replace(0);
            if id!=NULL&&k!=0&&Game.ours(id,k)==Some(true){
                Game.hide(id,true);Game.destroy(id)
            }
        }
    }
}
fn next_job()->Option<Job>{
    if unsafe{SUB.0.get().read()}<=0{return None}
    let frame=read::<u32>(FRAME,&[])?;
    // Not scriptSpawnCount here: it walks every object of the level with two natives each (4 ms a call, four workers a
    // frame), and the game has no limit for objects. The plugin's own limit of 80 (MAX) holds.
    unsafe{(&mut *STATE.0.get()).begin(&mut Game,frame)}
}
extern "C" fn spawn<const I:usize>(){unsafe{
    loop{
        if let Some(job)=next_job(){
            let [x,y,_]=job.at;
            let out=PENDING[I].0.get();
            KEYS[I].0.get().write(job.key);
            // spawnObject may yield internally. Stage below the lowest floor,
            // then hide the returned handle before the worker yields again.
            // No SELECT/positioning call may reveal a pending placeholder.
            let ok=spawnObject(job.key,Xyz(x,y,-8.,0.),out);
            let id=out.replace(NULL);
            KEYS[I].0.get().write(0);
            if ok!=0 && id!=NULL && Game.ours(id,job.key)==Some(true){
                Game.hide(id,true)
            }
            let sc=&mut *STATE.0.get();
            sc.finish(job,if ok!=0{id}else{NULL});
        }
        scriptWait(0)
    }
}}
extern "C" fn main(){unsafe{
    if getGameVersion()!=1794606036||getHookVersion()<0x001700||IDS.iter().any(|&n|nativeExists(n)==0){
        note(c"[Slots45] disabled, check 41Q game, ViceHook 0.23 and native list");
        loop{scriptWait(10000)}
    }
    if parse_config(CONFIG_BYTES,&mut (*STATE.0.get()).config).is_err(){
        note(c"[Slots45] bad embedded settings");loop{scriptWait(10000)}
    }
    let id=eventSubscribe(MODULE.load(Ordering::Acquire),c"legendary.slots".as_ptr(),event,null_mut());
    if id<=0{note(c"[Slots45] event subscription unavailable");loop{scriptWait(10000)}}
    SUB.0.get().write(id);
    note(c"[Slots45] subscribed legendary.slots");
    let mut warning=false;
    loop{
        let idle={
            let sc=&mut *STATE.0.get();
            match reload::poll(&mut sc.config){
                Some(Ok(()))=>note(c"[Slots45] settings applied"),
                Some(Err(_))=>note(c"[Slots45] settings missing or malformed, prior values retained"),
                None=>()
            }
            if let Some(t)=read::<u32>(TIMER,&[]){sc.tick(&mut Game,player(),t)}
            let missing=sc.requests.iter().any(|r|r.key==0&&r.retry>sc.clock.total);
            if missing&&!warning{note(c"[Slots45] model key not registered, check model lines")}
            warning=missing;
            sc.selection.n==0&&sc.slots.iter().all(|s|s.stage==Stage::Free)
        };
        scriptWait(if idle{120}else{0})
    }
}}
#[no_mangle]
pub extern "system" fn DllMain(m:Module,reason:u32,_:Module)->i32{
    unsafe{match reason{
        1=>{
            MODULE.store(m,Ordering::Release);
            unloadHandlerRegister(m,unload);
            scriptRegister(m,main);
            for s in [spawn::<0> as Fiber,spawn::<1>,spawn::<2>,spawn::<3>]{scriptRegisterAdditionalThread(m,s)}
        }
        0=>{reload::detach();scriptUnregister(m)}
        _=>()
    }}
    1
}
#[panic_handler]
fn panic(_:&core::panic::PanicInfo)->!{loop{unsafe{scriptWait(60000)}}}
#[no_mangle]pub static _fltused:i32=0;


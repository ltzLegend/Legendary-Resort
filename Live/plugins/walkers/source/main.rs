include!("../../common/room_small.rs");
static MODULE:AtomicPtr<c_void>=AtomicPtr::new(core::ptr::null_mut());
fn ticks()->i64{let mut t=0;unsafe{QueryPerformanceCounter(&mut t);} t}
#[derive(Default)]
struct Meter{max:u32,spawning:u32,over:u32,n:u32,freq:i64}
impl Meter{
    fn finish(&mut self,begin:i64,yielded:bool,debug:bool){
        if self.freq<=0{return}
        let us=((ticks()-begin).max(0)*1_000_000/self.freq)as u32;
        if yielded{self.spawning=self.spawning.max(us)}
        else{self.max=self.max.max(us);self.over+=(us>=200)as u32}
        self.n+=1;
        if self.n>=600{
            if debug||self.over!=0{
                note(b"peak tick us",N,self.max);
                note(b"ticks >= 200 us",N,self.over);
                if self.spawning>0{note(b"spawn wall us incl hook waits",N,self.spawning)}
            }
            *self=Self{freq:self.freq,..Self::default()}
        }
    }
}
extern "C" fn main(){
    let mut c=EMPTY;
    if parse_config(DEFAULTS,&mut c).is_err(){return}
    unsafe{
        if getGameVersion()!=1794606036 || getHookVersion()<0x001700 ||
            IDS.iter().any(|&n|nativeExists(n)==0){
            note(b"unsupported host or native set",N,getHookVersion());
            loop{scriptWait(10000)}
        }
        let module=MODULE.load(Acquire);
        unloadHandlerRegister(module,unload);
        if eventSubscribe(module,c"legendary.vibe.win".as_ptr(),winner,core::ptr::null_mut())<=0{
            note(b"event subscription unavailable",N,0)
        }
    }
    let mut scene=Scene::default();let mut meter=Meter::default();
    unsafe{QueryPerformanceFrequency(&mut meter.freq);}
    note(b"ready, local cap",N,N as u32);
    loop{
        let begin=ticks();
        match reload::poll(&mut c){
            Some(Ok(()))=>note(b"settings loaded, enabled",N,c.enabled as u32),
            Some(Err(line))=>note(b"settings rejected, kept previous, line",N,line),
            None=>()
        }
        ledger_write(10,scene.cast.iter().filter(|w|w.id.valid()).count());
        let Some(fr)=observe()else{unsafe{scriptWait(170)}continue};
        if scene.empty()&&!scene.wanted(0,&c,fr.p,fr.z)&&!scene.wanted(4,&c,fr.p,fr.z){
            EVENT.store(0,Relaxed);unsafe{scriptWait(165)}continue
        }
        // At most one actor per turn. A call already in the host cannot be preempted.
        let slack=meter.freq<=0||(ticks()-begin)*1_000_000 < meter.freq*85;
        let waited=slack&&tick(&mut scene,&c,fr);
        meter.finish(begin,waited,c.diagnostics!=0);
        unsafe{scriptWait(0)}
    }
}
#[no_mangle]
pub extern "system" fn DllMain(m:*mut c_void,reason:u32,_:*mut c_void)->i32{
    unsafe{
        match reason{
            1=>{MODULE.store(m,Release);scriptRegister(m,main)},
            0=>{reload::detach();scriptUnregister(m)},
            _=>{}
        }
    }
    1
}
#[panic_handler]
fn panic(_:&core::panic::PanicInfo)->!{loop{unsafe{scriptWait(60000)}}}
#[no_mangle]
pub static _fltused:i32=0;


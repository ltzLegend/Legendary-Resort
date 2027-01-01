//! ViceHook 0.23 public SDK ABI. Native IDs adapted from ScriptHook VI NativeDB (CC BY 4.0).
//! No private engine accesses. This DLL is a display client only.
use super::*;
use core::{cell::UnsafeCell,ffi::{c_char,c_void,CStr},ptr::null_mut,sync::atomic::{AtomicPtr,Ordering}};
type Module=*mut c_void;
type Fiber=extern "C" fn();
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{
    fn drawImageAdd(id:i32,x:f32,y:f32,w:f32,h:f32,tint:u32);
    fn drawLine(x:f32,y:f32,u:f32,v:f32,width:f32,rgba:u32);
    fn createTextureFromPixels(p:*const u32,w:i32,h:i32)->i32;
    fn setTexturePixels(id:i32,p:*const u32,w:i32,h:i32)->i32;
    fn releaseTexture(id:i32);
    fn scriptRegister(m:Module,entry:Fiber);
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
    fn eventSubscribe(module:Module,name:*const c_char,handler:extern "C" fn(*const c_char,*const c_char,Module),ctx:Module)->i32;
    fn eventUnsubscribe(id:i32)->i32;
}
macro_rules! natives{
    ($($n:ident=$v:expr),*)=>{$(const $n:u64=$v;)* const IDS:&[u64]=&[$($n),*];}
}
natives!(
    PLAYER=0x6471F11FF69D8A77,TIMER=0x582C0998B0981713,
    POS=0x6C660BB25792A0F9,EXISTS=0xD1F0E9882BD42914,IS_PLAYER=0x73934974EDACB3CB,
    CAM=0x13D4BE90ACAD1FDA,PROJECT=0x3374F13934AF2850,CAST=0xC22B06F181160A27,
    RESULT=0xAEF704E212175383,FADED=0x20D007B80AB8D37F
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

use paint::Draw;
use projection::Lens;
#[link(name="kernel32")]
extern "system"{
    fn QueryPerformanceCounter(t:*mut i64)->i32;
    fn QueryPerformanceFrequency(hz:*mut i64)->i32;
}
fn qpc()->i64{let mut t=0;unsafe{QueryPerformanceCounter(&mut t);}t}
fn note(t:&CStr){unsafe{logLine(t.as_ptr())}}
fn player()->Option<V>{
    let [a,b]=read::<[u64;2]>(PLAYER,&[])?;
    if (a|b)==0 || !flag(EXISTS,&[a,b])?||!flag(IS_PLAYER,&[a,b])?{return None}
    read::<V>(POS,&[a,b,0])
}
fn project(p:V)->Option<[f32;2]>{
    let mut uv=[f32::NAN.to_bits() as u64;2];
    let u=uv.as_mut_ptr();
    if !flag(PROJECT,&[xy(p),f(p[2]),u as u64,u.wrapping_add(1) as u64])?{return None}
    let uv=uv.map(|b|f32::from_bits(b as u32));
    uv.iter().all(|n|(0.0..=1.0).contains(n)).then_some(uv)
}

#[derive(Clone,Copy)]
struct Ray{
    pending:i32,stamp:u32,cam:V,zone:usize,
    ok:u8,verified:[u32;4],since:[u32;4],origins:[V;4]
}
const CLEAR:Ray=Ray{pending:0,stamp:0,cam:[0.;3],zone:0,ok:0,verified:[0;4],since:[0;4],origins:[[0.;3];4]};
impl Ray{
    fn poll(&mut self,now:u32){
        if self.pending==0{return}
        let mut hit=2u64;
        let mut end=[0u64;4];
        let mut normal=[0u64;4];
        let mut entity=[0u64;4];
        let status=read::<i32>(RESULT,&[self.pending as u64,&mut hit as *mut _ as u64,
            end.as_mut_ptr() as u64,normal.as_mut_ptr() as u64,entity.as_mut_ptr() as u64,0]);
        if status==Some(1)&&now.wrapping_sub(self.stamp)<240{return}
        self.pending=0;
        let z=self.zone;
        if status==Some(2)&&hit==0&&now.wrapping_sub(self.stamp)<180{
            if self.ok&(1<<z)==0{self.since[z]=self.stamp}
            self.ok|=1<<z;
            self.verified[z]=self.stamp;
            self.origins[z]=self.cam;
        }else{self.ok&=!(1<<z);}
        self.zone=(z+1)&3;
    }
    fn sight(&mut self,eye:V,s:&Station,now:u32)->[f32;4]{
        if self.pending==0{
            if !s.chair&&self.zone==3{self.zone=0}
            let mut p=s.targets[self.zone];
            if self.zone>=2{p[2]+=0.038;}
            // Include the player's body and guests. Never draw before a clear response.
            let id=read::<i32>(CAST,&[xy(eye),f(eye[2]),xy(p),f(p[2]),511,0,0,7]).unwrap_or(0);
            if id<=0{self.ok=0;return [0.;4]}
            self.pending=id;self.stamp=now;self.cam=eye;
        }
        let mut weights=[0.;4];
        for z in 0..4{
            if now.wrapping_sub(self.verified[z])>235||d2(eye,self.origins[z])>0.25{
                self.ok&=!(1<<z);
            }
            if self.ok&(1<<z)!=0{
                weights[z]=smooth(now.wrapping_sub(self.since[z])as f32/245.);
            }
        }
        weights
    }
}

const SIZE:usize=28;
const CAP:usize=320;
#[derive(Copy,Clone)]
struct Glow { rect:[f32;4], tint:u32 }
const DARK:Glow=Glow{rect:[0.;4],tint:0};
struct Queue{
    tex:i32,lights:[Glow;CAP],count:usize,lines:usize,end:i64
}
impl Queue{
    #[inline(never)]
    fn ready(&mut self){
        if self.tex>=0{return}
        // One smooth radial kernel shared by every station. 3 KiB, no file I/O.
        let mut image=[0u32;SIZE*SIZE];
        for (i,v) in image.iter_mut().enumerate(){
            let x=(2*(i%SIZE)+1)as f32/SIZE as f32-1.;
            let y=(2*(i/SIZE)+1)as f32/SIZE as f32-1.;
            let f=(1.-(x*x+y*y)).max(0.);
            *v=((255.*f*f*f*f+0.5)as u32)*0x01010101;
        }
        self.tex=unsafe{createTextureFromPixels(image.as_ptr(),SIZE as i32,SIZE as i32)};
    }
    fn flush(&mut self){
        for (i,g) in self.lights[..self.count].iter().enumerate(){
            if i%8==0&&qpc()>=self.end{break}
            let [x,y,w,h]=g.rect;
            unsafe{drawImageAdd(self.tex,x,y,w,h,g.tint);}
        }
        self.count=0;self.lines=0;
    }
    fn release(&mut self){
        if self.tex>=0{
            unsafe{setTexturePixels(self.tex,&0u32,1,1);releaseTexture(self.tex);}
            self.tex=-1;
        }
    }
}
impl Draw for Queue{
    fn line(&mut self,a:[f32;4],b:[f32;4],width:f32,rgba:u32){
        if (rgba&255)==0 || self.lines>=680 || self.lines%16==0&&qpc()>=self.end{return}
        let stroke=(width*0.5*(a[3]+b[3])).min(0.022);
        unsafe{drawLine(a[0],a[1],b[0],b[1],stroke,rgba);}
        self.lines+=1;
    }
    fn halo(&mut self,p:[f32;4],diameter:f32,ratio:f32,tint:u32){
        if self.tex<0 || self.count>=CAP || tint&255==0{return}
        let [x,y,sx,sy]=p;
        let scale=(0.19/(sy*diameter*ratio)).min(0.21/(sx*diameter)).min(1.);
        let (w,h)=(sx*diameter*scale,sy*diameter*ratio*scale);
        if x+w*0.5<0.||x-w*0.5>1.||y+h*0.5<0.||y-h*0.5>1.{return}
        self.lights[self.count]=Glow{rect:[x-w*0.5,y-h*0.5,w,h],tint};
        self.count+=1;
    }
}

struct Runtime{
    config:Config, anim:[Show;N], rays:[Ray;N], queue:Queue, ticks:i64, now:u64
}
impl Runtime{
    fn stamp(&mut self,ms:u32)->u64{
        self.now+=ms.wrapping_sub(self.now as u32)as u64;
        self.now
    }
    fn update(&mut self,ms:u32,start:i64)->bool{
        let now=self.stamp(ms);
        self.queue.end=start+self.ticks;
        // Drain outstanding probes even after walking away. Never wait for them.
        for ray in &mut self.rays{ray.poll(ms);}
        let player=if self.config.enabled{player()}else{None};
        let bank=player.map(|p|nearest(p,&self.config)).unwrap_or([(N,0.);MAX]);
        for (i,r) in self.rays.iter_mut().enumerate(){
            if r.ok!=0&&!bank.iter().any(|&(k,_)|k==i){r.ok=0}
        }
        if bank[0].0==N{return false}
        if flag(FADED,&[])!=Some(false){return true}
        let Some(eye)=read::<V>(CAM,&[])else{return true};
        let mut lens=None;
        let mut budget=4;
        // Prioritize live wins and player spins within the same nearest 12.
        for live in [true,false]{
            for &(k,dist) in &bank{
                if k==N||qpc()>=self.queue.end{break}
                let s=&STATIONS[k];
                let a=self.anim[k].at_time(s,now,&self.config);
                if (a.spinning||a.fade>0.)!=live{continue}
                let ray=&mut self.rays[k];
                let v=sub(eye,s.center);
                let d=length(v);
                let cos=dot(s.front,v)/d;
                if !(0.31..=21.).contains(&d)||cos<0.21||v[2].abs()>4.8{ray.ok=0;continue}
                if lens.is_none()&&budget>0{
                    lens=Lens::from(eye,s.center,project);
                    budget-=1;
                }
                let Some(ref camera)=lens else{continue};
                if camera.at(s.center).is_none(){ray.ok=0;continue}
                let gain=smooth((cos-0.21)*3.6)*smooth((self.config.radius*self.config.radius-dist)/(2.*self.config.radius));
                let vis=ray.sight(eye,s,ms).map(|x|gain*x);
                if vis.iter().any(|x|*x>0.){paint::paint(&mut self.queue,camera,s,&a,&self.config,vis)}
            }
        }
        self.queue.flush();true
    }
}

struct Shared<T>(UnsafeCell<T>);
// Accessed only by the serialized ViceHook script dispatcher, never across
// scriptWait and never by the asynchronous settings mailbox.
unsafe impl<T> Sync for Shared<T>{}
static STATE:Shared<Runtime>=Shared(UnsafeCell::new(Runtime{
    config:DEFAULT,anim:[IDLE;N],rays:[CLEAR;N],ticks:0,now:0,
    queue:Queue{tex:-1,lights:[DARK;CAP],count:0,lines:0,end:0}
}));
static SUB:Shared<i32>=Shared(UnsafeCell::new(0));
static MODULE:AtomicPtr<c_void>=AtomicPtr::new(null_mut());
extern "C" fn receive(_: *const c_char,j:*const c_char,_:Module){
    if j.is_null(){return}
    let mut n=0;
    while n<=2048&&unsafe{j.add(n).read()}!=0{n+=1}
    if n>2048{return}
    let Some((i,e))=parse_event(unsafe{core::slice::from_raw_parts(j.cast::<u8>(),n)}) else{return};
    if let Some(ms)=read::<u32>(TIMER,&[]){
        let r=unsafe{&mut *STATE.0.get()};
        let now=r.stamp(ms);
        r.anim[i].apply(&STATIONS[i],now,e,&r.config);
    }
}
extern "C" fn unload(){unsafe{
    let sub=SUB.0.get().replace(0);
    if sub>0{eventUnsubscribe(sub);}
    let r=&mut *STATE.0.get();
    r.queue.release();
    r.rays.fill(CLEAR);r.anim.fill(IDLE);
}}
extern "C" fn main(){unsafe{
    if getGameVersion()!=1794606036||getHookVersion()<0x001700||IDS.iter().any(|&n|nativeExists(n)==0){
        note(c"[NeonSlots48] needs 41Q, ViceHook 0.23, projection and sight natives");
        loop{scriptWait(10000)}
    }
    if parse_config(FILE,&mut (*STATE.0.get()).config).is_err(){
        note(c"[NeonSlots48] invalid built-in config");loop{scriptWait(10000)}
    }
    let id=eventSubscribe(MODULE.load(Ordering::Acquire),c"legendary.slots".as_ptr(),receive,null_mut());
    if id<=0{note(c"[NeonSlots48] event subscription unavailable");loop{scriptWait(10000)}}
    let mut hz=0;
    QueryPerformanceFrequency(&mut hz);
    (*STATE.0.get()).ticks=hz*226/1_000_000;
    SUB.0.get().write(id);
    (*STATE.0.get()).queue.ready();
    note(c"[NeonSlots48] subscribed legendary.slots");
    loop{
        let start=qpc();
        let active={
            let r=&mut *STATE.0.get();
            match reload::poll(&mut r.config){
                Some(Ok(()))=>note(c"[NeonSlots48] settings applied"),
                Some(Err(_))=>note(c"[NeonSlots48] settings rejected, keeping last valid values"),
                _=>{}
            }
            read::<u32>(TIMER,&[]).is_some_and(|t|r.update(t,start))
        };
        scriptWait(if active{0}else{80});
    }
}}
#[no_mangle]
pub extern "system" fn DllMain(m:Module,reason:u32,_:Module)->i32{
    unsafe{match reason{
        1=>{
            MODULE.store(m,Ordering::Release);
            unloadHandlerRegister(m,unload);
            scriptRegister(m,main);
        }
        0=>{reload::detach();scriptUnregister(m)}
        _=>()
    }}
    1
}
#[panic_handler]
fn panic(_:&core::panic::PanicInfo)->!{loop{unsafe{scriptWait(60000)}}}
#[no_mangle]pub static _fltused:i32=0;


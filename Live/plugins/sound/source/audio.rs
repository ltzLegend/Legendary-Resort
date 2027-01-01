//! XAudio2.9, Windows x64 desktop. Signatures and slot order follow the
//! Windows SDK xaudio2.h. The worker owns all voices and calls. No callback,
//! DSP, streaming, resampling, decoding or disk access on the host thread.
use super::{config::{N,Parsed},files::{self,Handle,Mapping},mixer::{Output,Timing}};
use core::ptr::null_mut;
#[cfg(not(test))]
#[link(name="ole32",kind="raw-dylib")]
extern "system"{
    fn CoInitializeEx(reserved:Handle,flags:u32)->i32;
    fn CoUninitialize();
}
#[cfg(not(test))]
#[link(name="xaudio2_9",kind="raw-dylib")]
extern "system"{ fn XAudio2Create(out:*mut Engine,flags:u32,cpu:u32)->i32; }
#[cfg(test)]use fake::{XAudio2Create,CoInitializeEx,CoUninitialize};
type Engine=*mut *const EngineTable;
type Voice=*mut *const VoiceTable;

#[repr(C,packed)]
struct Format{tag:u16,channels:u16,hz:u32,bytes:u32,align:u16,bits:u16,extra:u16}
#[repr(C,packed)]
struct Buffer{flags:u32,bytes:u32,data:*const u8,start:u32,length:u32,loop_start:u32,loop_length:u32,repeats:u32,ctx:Handle}
const _:()=assert!(core::mem::size_of::<Format>()==18 && core::mem::size_of::<Buffer>()==44);
#[repr(C)]
struct EngineTable{
    _unused0:[usize;2],release:unsafe extern "system" fn(Engine)->u32,
    _unused1:[usize;2],
    source:unsafe extern "system" fn(Engine,*mut Voice,*const Format,u32,f32,Handle,Handle,Handle)->i32,
    _unused2:usize,
    master:unsafe extern "system" fn(Engine,*mut Voice,u32,u32,u32,Handle,Handle,u32)->i32,
    run:unsafe extern "system" fn(Engine)->i32,halt:unsafe extern "system" fn(Engine)
}
// IXAudio2MasteringVoice and SourceVoice share a 19-slot IXAudio2Voice prefix.
// Read that prefix via VoiceTable. Never access source slots on the master.
#[repr(C)]
struct VoiceTable{
    _unused0:[usize;12],volume:unsafe extern "system" fn(Voice,f32,u32)->i32,
    _unused1:[usize;5],destroy:unsafe extern "system" fn(Voice)
}
#[repr(C,packed)]
struct State{context:Handle,queued:u32,played:u64}
const _:()=assert!(core::mem::size_of::<State>()==20);
#[repr(C)]
struct SourceTable{
    base:VoiceTable,
    start:unsafe extern "system" fn(Voice,u32,u32)->i32,
    stop:unsafe extern "system" fn(Voice,u32,u32)->i32,
    submit:unsafe extern "system" fn(Voice,*const Buffer,Handle)->i32,
    // FlushSourceBuffers, Discontinuity and ExitLoop precede GetState.
    _skip:[usize;3],state:unsafe extern "system" fn(Voice,*mut State,u32),
    speed:unsafe extern "system" fn(Voice,f32,u32)->i32
}
unsafe fn source(v:Voice)->*const SourceTable{ (*v).cast() }
pub struct Audio{
    engine:Engine,master:Voice,voices:[Voice;N],waves:[Mapping;N],timeline:[Timing;N],pub available:[bool;N]
}
impl Audio{
    pub fn open()->Option<Self>{unsafe{
        if CoInitializeEx(null_mut(),0)<0{return None}
        let mut a=Audio{engine:null_mut(),master:null_mut(),voices:[null_mut();N],waves:[const{Mapping::EMPTY};N],timeline:[Timing::default();N],available:[false;N]};
        if XAudio2Create(&mut a.engine,0,1)<0 || a.engine.is_null(){return None}
        let e=a.engine;
        // AudioCategory_GameMedia. Map the stereo mix to the current endpoint.
        if ((**e).master)(e,&mut a.master,2,48000,0,null_mut(),null_mut(),7)<0 || a.master.is_null(){return None}
        Some(a)
    }}
    pub fn queue(&mut self,base:&[u16],p:&Parsed<'_>,k:usize)->Option<()>{
        if self.available[k]{return Some(())}
        let wave=Mapping::wave(base,p,k)?;
        let pcm=files::pcm(wave.bytes())?;
        let align=2*pcm.channels;
        // A very short or accidental WAV must never cause a cascade of fades.
        let frames=pcm.bytes.len() as u64 / align as u64;
        if frames<pcm.rate as u64*12{return None}
        self.timeline[k]=Timing{length:frames,hz:pcm.rate,position:0};
        let f=Format{tag:1,channels:pcm.channels,hz:pcm.rate,bytes:pcm.rate*align as u32,align,bits:16,extra:0};
        let b=Buffer{flags:0,bytes:pcm.bytes.len() as u32,data:pcm.bytes.as_ptr(),start:0,length:0,loop_start:0,loop_length:0,repeats:255,ctx:null_mut()};
        let e=self.engine;
        let mut v=null_mut();
        unsafe{
            if ((**e).source)(e,&mut v,&f,0,2.,null_mut(),null_mut(),null_mut())<0 || v.is_null(){return None}
            if ((**v).volume)(v,0.,0)<0 || ((*source(v)).submit)(v,&b,null_mut())<0{
                ((**v).destroy)(v);return None
            }
        }
        self.voices[k]=v;self.waves[k]=wave;self.available[k]=true;
        Some(())
    }
}
impl Output for Audio{
    fn timing(&self,k:usize)->Option<Timing>{
        let v=self.voices[k];
        if v.is_null(){return None}
        let mut sample=State{context:null_mut(),queued:0,played:0};
        unsafe{((*source(v)).state)(v,&mut sample,0)}
        Some(Timing{position:sample.played,..self.timeline[k]})
    }
    fn rate(&mut self,k:usize,ratio:f32)->bool{
        let v=self.voices[k];!v.is_null() && unsafe{((*source(v)).speed)(v,ratio,0)>=0}
    }
    fn start(&mut self,k:usize)->bool{
        let v=self.voices[k];!v.is_null() && unsafe{((*source(v)).start)(v,0,0)>=0}
    }
    fn stop(&mut self,k:usize){
        let v=self.voices[k]; if !v.is_null(){unsafe{((**v).volume)(v,0.,0);((*source(v)).stop)(v,0,0);}}
    }
    fn gain(&mut self,k:usize,g:f32){
        let v=self.voices[k];if !v.is_null(){unsafe{((**v).volume)(v,g,0);}}
    }
    fn suspend(&mut self,paused:bool){
        let e=self.engine;
        unsafe{if paused{((**e).halt)(e)}else{((**e).run)(e);}}
    }
}
impl Drop for Audio{
    fn drop(&mut self){unsafe{
        let e=self.engine;
        if !e.is_null(){
            ((**e).halt)(e);
            for &v in &self.voices{if !v.is_null(){((**v).destroy)(v);}}
            if !self.master.is_null(){((**self.master).destroy)(self.master)}
            ((**e).release)(e);
        }
        // File mappings are dropped after this method returns. Until then
        // every buffer remains valid, even while XAudio finishes a quantum.
        CoUninitialize();
    }}
}

#[cfg(test)]
mod fake{
    //! A strict in-process endpoint. No XAudio2 DLL or output device opens.
    use super::*;
    use core::sync::atomic::{AtomicUsize,Ordering::SeqCst};
    static LIFETIME:AtomicUsize=AtomicUsize::new(0);
    static SUBMITS:AtomicUsize=AtomicUsize::new(0);
    static GO:AtomicUsize=AtomicUsize::new(0);
    static STOP:AtomicUsize=AtomicUsize::new(0);
    static RUN:AtomicUsize=AtomicUsize::new(0);
    static HALT:AtomicUsize=AtomicUsize::new(0);
    static FAULT:AtomicUsize=AtomicUsize::new(0);
    fn ensure(ok:bool){if !ok{FAULT.fetch_add(1,SeqCst);}}
    pub fn CoInitializeEx(_:Handle,_:u32)->i32{LIFETIME.fetch_add(1,SeqCst);0}
    pub fn CoUninitialize(){ensure(LIFETIME.fetch_sub(1,SeqCst)==1);}
    unsafe extern "system" fn release(e:Engine)->u32{
        drop(Box::from_raw(e));ensure(LIFETIME.fetch_sub(1,SeqCst)==2);0
    }
    unsafe extern "system" fn source(_:Engine,v:*mut Voice,f:*const Format,_:u32,_:f32,_:Handle,_:Handle,_:Handle)->i32{
        ensure((*f).bits==16 && (*f).tag==1 && matches!((*f).channels,1|2) && matches!((*f).hz,44100|48000));
        *v=Box::into_raw(Box::new(&SOURCE.base as *const VoiceTable));LIFETIME.fetch_add(1,SeqCst);0
    }
    unsafe extern "system" fn master(_:Engine,v:*mut Voice,ch:u32,rate:u32,_:u32,_:Handle,_:Handle,cat:u32)->i32{
        ensure(ch==2 && rate==48000 && cat==7);
        *v=Box::into_raw(Box::new(&MASTER as *const VoiceTable));LIFETIME.fetch_add(1,SeqCst);0
    }
    unsafe extern "system" fn run(_:Engine)->i32{RUN.fetch_add(1,SeqCst);0}
    unsafe extern "system" fn halt(_:Engine){HALT.fetch_add(1,SeqCst);}
    unsafe extern "system" fn gain(_:Voice,v:f32,_:u32)->i32{ensure((0.0..=1.0).contains(&v));0}
    unsafe extern "system" fn destroy(v:Voice){
        if core::ptr::eq(*v,&MASTER){ensure(LIFETIME.load(SeqCst)==3)}
        drop(Box::from_raw(v));LIFETIME.fetch_sub(1,SeqCst);
    }
    unsafe extern "system" fn start(_:Voice,_:u32,_:u32)->i32{GO.fetch_add(1,SeqCst);0}
    unsafe extern "system" fn stop(_:Voice,_:u32,_:u32)->i32{STOP.fetch_add(1,SeqCst);0}
    unsafe extern "system" fn submit(_:Voice,b:*const Buffer,_:Handle)->i32{
        ensure((*b).bytes>100_000 && !(*b).data.is_null() && (*b).repeats==255);
        SUBMITS.fetch_add(1,SeqCst);0
    }
    unsafe extern "system" fn state(_:Voice,x:*mut State,flags:u32){
        ensure(flags==0);(*x).played=43129;(*x).queued=1;
    }
    unsafe extern "system" fn speed(_:Voice,ratio:f32,op:u32)->i32{
        ensure(op==0 && (ratio==crate::mixer::TRIM || ratio==1.));0
    }
    const COMMON:VoiceTable=VoiceTable{_unused0:[0;12],volume:gain,_unused1:[0;5],destroy};
    static MASTER:VoiceTable=COMMON;
    static SOURCE:SourceTable=SourceTable{base:COMMON,start,stop,submit,_skip:[0;3],state,speed};
    static ENGINE:EngineTable=EngineTable{_unused0:[0;2],release,_unused1:[0;2],source,_unused2:0,master,run,halt};
    pub unsafe fn XAudio2Create(e:*mut Engine,_flags:u32,_cpu:u32)->i32{
        *e=Box::into_raw(Box::new(&ENGINE as *const EngineTable));LIFETIME.fetch_add(1,SeqCst);0
    }
    #[cfg(require_tracks)]
    #[test]
    fn bank_lifetime_double_queue_and_unload(){
        let p=crate::tests::offline_banks(crate::config::DEFAULTS);
        for _ in 0..2{
            let mut a=Audio::open().unwrap();
            let mut path=[0u16;1024];
            let base=files::directory(null_mut(),&mut path).unwrap();
            for k in 0..N{
                a.queue(base,&p,k).unwrap();
                a.queue(base,&p,k).unwrap();
                let t=a.timing(k).unwrap();assert_eq!(t.position,43129);assert!(t.length>40*t.hz as u64);
            }
            assert!(a.rate(crate::config::PULSE,crate::mixer::TRIM));
            assert!(a.rate(crate::config::PULSE,1.));
            for k in [5,1,7]{a.gain(k,0.2);assert!(a.start(k))}
            a.suspend(true);a.suspend(false);
            for k in [5,1,7]{a.stop(k)}
            drop(a);assert_eq!(LIFETIME.load(SeqCst),0)
        }
        assert_eq!(SUBMITS.load(SeqCst),2*N);
        assert_eq!(GO.load(SeqCst),6);assert_eq!(STOP.load(SeqCst),6);
        assert_eq!(RUN.load(SeqCst),2);assert_eq!(HALT.load(SeqCst),4);
        assert_eq!(FAULT.load(SeqCst),0)
    }
}


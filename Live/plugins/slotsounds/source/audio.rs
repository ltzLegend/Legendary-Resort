//! XAudio2.9, Windows x64 desktop. Signatures and slot order follow the
//! Windows SDK xaudio2.h. The worker owns all voices and calls. No callback,
//! DSP, streaming, resampling, decoding or disk access on the host thread.
use super::{config::{N,BED,LIMIT},files::{self,Handle,Mapping},mixer::Output};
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
#[repr(C)]
struct SourceTable{
    base:VoiceTable,
    start:unsafe extern "system" fn(Voice,u32,u32)->i32,
    stop:unsafe extern "system" fn(Voice,u32,u32)->i32,
    submit:unsafe extern "system" fn(Voice,*const Buffer,Handle)->i32,
    _unused:[usize;3], // FlushSourceBuffers, Discontinuity, ExitLoop
    state:unsafe extern "system" fn(Voice,*mut State,u32)
}
// ABI indices are also verified against the toolchain header in verify.py.
const _:()={
    use core::mem::offset_of;
    assert!(offset_of!(EngineTable,source)==5*8);
    assert!(offset_of!(EngineTable,master)==7*8);
    assert!(offset_of!(EngineTable,run)==8*8);
    assert!(offset_of!(EngineTable,halt)==9*8);
    assert!(offset_of!(VoiceTable,volume)==12*8);
    assert!(offset_of!(VoiceTable,destroy)==18*8);
    assert!(offset_of!(SourceTable,start)==19*8);
    assert!(offset_of!(SourceTable,stop)==20*8);
    assert!(offset_of!(SourceTable,submit)==21*8);
    assert!(offset_of!(SourceTable,state)==25*8);
};
#[repr(C,packed)]
struct State{context:Handle,buffers:u32,samples:u64}
const _:()=assert!(core::mem::size_of::<State>()==20);
unsafe fn source(v:Voice)->*const SourceTable{ (*v).cast() }
#[derive(Copy,Clone)]
struct Clip{channels:u16,hz:u32,bytes:u32,data:*const u8}
impl Clip{const EMPTY:Self=Self{channels:0,hz:0,bytes:0,data:core::ptr::null()};}
pub struct Audio{
    session:u32,engine:Engine,master:Voice,voices:[Voice;LIMIT],waves:[Mapping;N],clips:[Clip;N],pub lengths:[u32;N]
}
impl Audio{
    pub fn open(session:u32)->Option<Self>{unsafe{
        if CoInitializeEx(null_mut(),0)<0{return None}
        let mut a=Audio{session,engine:null_mut(),master:null_mut(),voices:[null_mut();LIMIT],waves:[const{Mapping::EMPTY};N],clips:[Clip::EMPTY;N],lengths:[0;N]};
        if XAudio2Create(&mut a.engine,0,1)<0 || a.engine.is_null(){return None}
        let e=a.engine;
        // AudioCategory_GameMedia. Map the stereo mix to the current endpoint.
        if ((**e).master)(e,&mut a.master,2,48000,0,null_mut(),null_mut(),7)<0 || a.master.is_null(){return None}
        Some(a)
    }}

    // This mapping is immutable until after the last source voice is destroyed.
    pub fn prepare(&mut self,base:&[u16],i:usize)->Option<()>{
        if self.lengths[i]>0{return Some(())}
        let wav=Mapping::wave(base,i)?;
        let pcm=files::pcm(wav.bytes())?;
        let frames=pcm.bytes.len() as u64/(2*pcm.channels as u64);
        let ms=(1000*frames).div_ceil(pcm.rate as u64) as u32;
        if !(1..=if i==BED{300000}else{15000}).contains(&ms){return None}
        self.clips[i]=Clip{channels:pcm.channels,hz:pcm.rate,bytes:pcm.bytes.len() as u32,data:pcm.bytes.as_ptr()};
        self.waves[i]=wav;self.lengths[i]=ms;Some(())
    }
    fn destroy(&mut self,lane:usize){
        let v=self.voices[lane];
        if v.is_null(){return}
        unsafe{((**v).volume)(v,0.,0);((*source(v)).stop)(v,0,0);((**v).destroy)(v);}
        self.voices[lane]=null_mut();
    }
}
impl Output for Audio{
    fn start(&mut self,lane:usize,k:usize,gain:f32)->bool{
        if self.lengths[k]==0 || (lane==0)!=(k==BED) || !self.voices[lane].is_null(){return false}
        let clip=self.clips[k];let align=2*clip.channels;
        let f=Format{tag:1,channels:clip.channels,hz:clip.hz,bytes:clip.hz*align as u32,align,bits:16,extra:0};
        let b=Buffer{flags:if k==BED{0}else{0x40},bytes:clip.bytes,data:clip.data,start:0,length:0,
            loop_start:0,loop_length:0,repeats:if k==BED{255}else{0},ctx:null_mut()};
        let e=self.engine;
        let mut v=null_mut();
        unsafe{
            if ((**e).source)(e,&mut v,&f,0,2.,null_mut(),null_mut(),null_mut())<0 || v.is_null(){return false}
            if ((**v).volume)(v,gain,0)<0 || ((*source(v)).submit)(v,&b,null_mut())<0 ||
                ((*source(v)).start)(v,0,0)<0{
                ((**v).destroy)(v);return false
            }
        }
        self.voices[lane]=v;true
    }
    fn stop(&mut self,lane:usize){self.destroy(lane)}
    fn done(&self,lane:usize)->bool{
        let v=self.voices[lane];if v.is_null(){return true}
        let mut state=State{context:null_mut(),buffers:0,samples:0};
        unsafe{((*source(v)).state)(v,&mut state,0x100)}
        state.buffers==0
    }
    fn gain(&mut self,lane:usize,g:f32){
        let v=self.voices[lane];if !v.is_null(){unsafe{((**v).volume)(v,g,0);}}
    }
    fn suspend(&mut self,paused:bool){
        let e=self.engine;unsafe{if paused{((**e).halt)(e)}else{((**e).run)(e);}}
    }
    fn win(&mut self,pod:usize,timer:u32){crate::host::queue_win(self.session,pod,timer)}
}
impl Drop for Audio{
    fn drop(&mut self){unsafe{
        let e=self.engine;
        if !e.is_null(){
            ((**e).halt)(e);
            for i in 0..LIMIT{self.destroy(i)}
            if !self.master.is_null(){((**self.master).destroy)(self.master)}
            ((**e).release)(e);
        }
        CoUninitialize();
    }}
}

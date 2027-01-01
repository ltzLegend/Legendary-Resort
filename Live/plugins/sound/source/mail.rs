//! A single writer (script) and one worker. Every field is atomic so even
//! a failed snapshot is race-free. The game never waits for the worker.
use core::sync::atomic::{AtomicU32,Ordering::SeqCst};
use super::mixer::Sample;
pub struct Mail{
    epoch:AtomicU32,fields:[AtomicU32;7],
}
impl Mail{
    pub const NEW:Self=Self{epoch:AtomicU32::new(0),fields:[const{AtomicU32::new(0)};7]};
    pub fn post(&self,s:Sample){
        let xyz=s.point.map(f32::to_bits);
        let values=[s.frame,s.timer,s.hour,xyz[0],xyz[1],xyz[2],s.request as u32 | (s.valid as u32)<<8];
        self.epoch.fetch_add(1,SeqCst);
        for (k,x) in values.iter().enumerate(){self.fields[k].store(*x,SeqCst)}
        self.epoch.fetch_add(1,SeqCst);
    }
    pub fn peek(&self)->Option<Sample>{
        let a=self.epoch.load(SeqCst);
        if a&1!=0{return None}
        let fields=core::array::from_fn(|i|self.fields[i].load(SeqCst));
        let [frame,timer,hour,x,d,z,flags]=fields;
        if self.epoch.load(SeqCst)!=a{return None}
        Some(Sample{frame,timer,hour,point:[x,d,z].map(f32::from_bits),request:flags as u8,valid:flags&256!=0})
    }
}


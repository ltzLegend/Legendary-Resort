//! A single script writer and a worker. No waiting, borrowing or shared mutable references.
use core::sync::atomic::{AtomicU32,Ordering::SeqCst};
use super::mixer::Sample;
pub struct Mail{epoch:AtomicU32,fields:[AtomicU32;5]}
impl Mail{
    pub const NEW:Self=Self{epoch:AtomicU32::new(0),fields:[const{AtomicU32::new(0)};5]};
    pub fn post(&self,s:Sample){
        let xyz=s.point.map(f32::to_bits);
        self.epoch.fetch_add(1,SeqCst);
        for (k,x) in [s.timer,xyz[0],xyz[1],xyz[2],s.valid as u32].iter().enumerate(){self.fields[k].store(*x,SeqCst)}
        self.epoch.fetch_add(1,SeqCst);
    }
    pub fn peek(&self)->Option<Sample>{
        let a=self.epoch.load(SeqCst);
        if a&1!=0{return None}
        let [timer,x,d,z,valid]=core::array::from_fn(|i|self.fields[i].load(SeqCst));
        if self.epoch.load(SeqCst)!=a{return None}
        Some(Sample{timer,point:[x,d,z].map(f32::from_bits),valid:valid==1})
    }
}


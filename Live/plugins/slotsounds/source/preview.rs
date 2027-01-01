//! Offline output device for the production mixer. The only inputs are clip
//! durations in milliseconds. No native bindings or game installation required.
#![allow(dead_code)]
mod pods;
mod config;
mod mixer;
use config::*;
use mixer::*;
struct Trace {
    now:u32, lens:[u32;N], until:[u32;LIMIT], events:Vec<(u32,usize,usize,f32)>, cheers:Vec<u32>,
}
impl Output for Trace {
    fn start(&mut self,i:usize,k:usize,g:f32)->bool {
        assert!(self.until[i]<=self.now);
        self.until[i]=self.now+self.lens[k];
        self.events.push((self.now,i,k,g));true
    }
    fn done(&self,i:usize)->bool {self.now>=self.until[i]}
    fn stop(&mut self,i:usize){ self.until[i]=0;self.events.push((self.now,i,N,0.)); }
    fn gain(&mut self,i:usize,g:f32){self.events.push((self.now,i,N+1,g));}
    fn suspend(&mut self,_:bool){}
    fn win(&mut self,_:usize,ms:u32){self.cheers.push(ms)}
}
fn main(){
    let cfg=parse(DEFAULTS).unwrap();
    let lens:[u32;N]=std::env::args().skip(1).map(|x|x.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
    // Pick a representative pass with an audible win and several cue families.
    for seed in 1..10000 {
        let mut out=Trace{now:0,lens,until:[0;LIMIT],events:vec![],cheers:vec![]};
        let mut mix=Mixer::new(lens,seed);
        for ms in (0..26000).step_by(10){
            out.now=ms;
            let x=48.0+0.74*ms as f32/1000.;
            mix.step(&mut out,Sample{timer:ms,point:[x,3.35,pods::FLOOR],valid:true},&cfg,ms as u64);
        }
        if out.cheers.len()!=1 || !(10000..=16300).contains(&out.cheers[0]) {continue}
        let mut seen=[false;KINDS];
        for &(_,_,k,g) in &out.events {
            if k<BED && g>0.037 {seen[k/5]=true}
        }
        if seen.iter().filter(|&&v|v).count()<6 || !seen[BIG] {continue}
        if !out.events.iter().any(|&(_,_,k,g)|[26,29].contains(&k) && g>0.085) {continue}
        eprintln!("Seed {seed} / cheer at {} ms / groups {:?}",out.cheers[0],seen);
        for (ms,i,k,g) in out.events {println!("{ms} {i} {k} {g}");}
        return
    }
    panic!("No showcase seed found");
}

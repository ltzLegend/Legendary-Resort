//! Audio worker only. Fixed voice pool, with one slot reserved for ambience.
//! A pod holds a lane for its complete sequence. A stop cannot follow a
//! different machine's spin. No gameplay event or transaction is generated.
use super::{config::*,pods::*};
pub type Point=[f32;3];
#[derive(Debug,Copy,Clone,PartialEq)]
pub struct Sample{pub timer:u32,pub point:Point,pub valid:bool}
impl Sample{pub const EMPTY:Self=Self{timer:0,point:[0.;3],valid:false};}
pub trait Output{
    fn start(&mut self,lane:usize,key:usize,gain:f32)->bool;
    fn done(&self,lane:usize)->bool;
    fn stop(&mut self,lane:usize);
    fn gain(&mut self,lane:usize,g:f32);
    fn suspend(&mut self,pause:bool);
    fn win(&mut self,pod:usize,timer:u32);
}
pub fn room([x,d,z]:Point)->f32{
    if !x.is_finite() || !d.is_finite() || !z.is_finite(){return 0.}
    let edge=(x-HALL[0]).min(HALL[1]-x).min(d-HALL[2]).min(HALL[3]-d);
    // Stay on this floor and feather the last metre on the inside of the hall.
    let inner=(1.75-(z-FLOOR).abs()).min(edge).clamp(0.,1.);
    inner*inner*(3.-2.*inner)
}
pub fn attenuation([x,d,z]:Point,i:usize,range:f32)->f32{
    let dx=x-PODS[i][0];let dd=d-PODS[i][1];let dz=z-FLOOR;
    let ds=dx*dx+dd*dd+dz*dz;
    if ds>=range*range{return 0.}
    let edge=1.-ds/(range*range);
    edge*edge/(1.+ds/36.)
}
#[derive(Copy,Clone)]
struct Lane{
    pod:usize,kind:usize,live:bool,delay:u32,sent:f32,remaining:u32
}
impl Lane{
    const EMPTY:Self=Self{pod:COUNT,kind:KINDS,live:false,delay:0,sent:0.,remaining:0};
}
pub struct Mixer{
    lanes:[Lane;LIMIT],lengths:[u32;N],previous:[usize;KINDS],last_pod:usize,
    rng:u32,tick:Option<u32>,heartbeat:u64,last:u64,paused:bool,entered:bool,
    wait:u32,cool:u32,bed_retry:u32
}
impl Mixer{
    pub fn new(lengths:[u32;N],seed:u32)->Self{Self{
        lanes:[Lane::EMPTY;LIMIT],lengths,previous:[N;KINDS],last_pod:COUNT,
        rng:seed.max(1),tick:None,heartbeat:0,last:0,paused:false,entered:false,
        wait:0,cool:0,bed_retry:0
    }}
    fn random(&mut self,limit:u32)->u32{
        let mut x=self.rng;x^=x<<13;x^=x>>17;x^=x<<5;self.rng=x;
        ((x as u64*limit as u64)>>32)as u32
    }
    fn sample(&mut self,kind:usize)->Option<usize>{
        let first=self.random(VARIANTS as u32) as usize;
        let mut alt=None;
        for i in 0..VARIANTS{
            let k=kind*VARIANTS+(i+first)%VARIANTS;
            if self.lengths[k]==0{continue}
            if k!=self.previous[kind]{return Some(k)}
            alt=Some(k);
        }
        alt
    }
    fn choose(&mut self,point:Point,range:f32)->Option<usize>{
        let mut used=0u32;
        for lane in &self.lanes[1..]{if lane.pod<COUNT{used|=1<<lane.pod}}
        let mut sum=0;let mut pick=None;let mut repeat=None;
        for i in 0..COUNT{
            if used&(1<<i)!=0{continue}
            let amount=attenuation(point,i,range);
            if amount<0.035{continue}
            if i==self.last_pod{repeat=Some(i);continue}
            sum+=(amount*4096.)as u32;
            if self.random(sum)<(amount*4096.)as u32{pick=Some(i)}
        }
        pick.or(repeat)
    }
    #[cfg(test)]
    pub fn slots(&self)->[Option<usize>;LIMIT]{
        self.lanes.map(|l|(l.pod<COUNT).then_some(l.pod))
    }
    fn retire<O:Output>(&mut self,out:&mut O,i:usize){
        if self.lanes[i].live{out.stop(i)}
        self.lanes[i]=Lane::EMPTY;
    }
    fn pause<O:Output>(&mut self,out:&mut O,on:bool){
        if self.paused!=on{out.suspend(on);self.paused=on;}
    }
    pub fn clear<O:Output>(&mut self,out:&mut O){
        for i in 0..LIMIT{self.retire(out,i)}
        self.entered=false;self.wait=0;self.bed_retry=0;
        self.pause(out,true);
    }
    fn next(&mut self,kind:usize)->usize{
        match kind{
            SPIN=>STOP,
            STOP=>match self.random(100){
                0..=18=>SMALL,19..=25=>MEDIUM,26..=35=>TEASE,36..=38 if self.cool==0=>BIG,
                39..=42=>PRINTER,_=>KINDS
            },
            TEASE=>match self.random(100){0..=34 if self.cool==0=>BIG,35..=64=>MEDIUM,_=>SMALL},
            _=>KINDS
        }
    }
    // now is the worker's monotonic time. Timer is only a game heartbeat.
    pub fn step<O:Output>(&mut self,out:&mut O,s:Sample,cfg:&Config,now:u64){
        let dt=now.saturating_sub(self.last).min(80)as u32;
        self.last=now;
        if self.tick!=Some(s.timer){self.tick=Some(s.timer);self.heartbeat=now}
        let room_gain=room(s.point)*cfg.master;
        if !s.valid || room_gain<=0. || (cfg.effects==0.&&cfg.bed==0.){
            self.clear(out);return;
        }
        if now.saturating_sub(self.heartbeat)>=160{self.pause(out,true);return}
        if !self.entered{
            self.wait=110+self.random(350);self.entered=true;
        }
        self.pause(out,false);
        self.cool=self.cool.saturating_sub(dt);
        self.wait=self.wait.saturating_sub(dt);
        self.bed_retry=self.bed_retry.saturating_sub(dt);
        if cfg.bed==0. && self.lanes[0].live{self.retire(out,0)}
        if self.lengths[BED]>0 && cfg.bed>0. && !self.lanes[0].live && self.bed_retry==0{
            if out.start(0,BED,0.){self.lanes[0].live=true}else{self.bed_retry=1000}
        }
        let mut gains=[0.;LIMIT];
        if self.lanes[0].live{
            let level=cfg.bed*room_gain;
            gains[0]=self.lanes[0].sent+(level-self.lanes[0].sent).clamp(-(dt as f32)*0.002,dt as f32*0.00042);
        }
        if cfg.effects>0. && self.wait==0{
            if let Some(i)=(1..LIMIT).find(|&i|self.lanes[i].pod==COUNT){
                if let Some(pod)=self.choose(s.point,cfg.range){
                    let kind=match self.random(100){0..=9=>CHIPS,10..=15=>PRINTER,_=>SPIN};
                    self.lanes[i]=Lane{pod,kind,..Lane::EMPTY};
                    self.last_pod=pod;
                }
            }
            self.wait=cfg.delay_lo+self.random(1+cfg.delay_hi-cfg.delay_lo);
        }
        for i in 1..LIMIT{
            let lane=self.lanes[i];if lane.pod>=COUNT{continue}
            let a=attenuation(s.point,lane.pod,cfg.range)*room_gain*cfg.effects;
            if a<=0.{self.retire(out,i);continue}
            if lane.live{
                self.lanes[i].remaining=lane.remaining.saturating_sub(dt);
                if out.done(i){
                    self.retire(out,i);
                    let kind=self.next(lane.kind);
                    if kind<KINDS{
                        let delay=if kind==STOP{8}else{65+self.random(135)};
                        self.lanes[i]=Lane{pod:lane.pod,kind,delay,..Lane::EMPTY}
                    }
                    continue
                }
                if self.lanes[i].remaining==0{self.retire(out,i);continue}
            }else{
                self.lanes[i].delay=lane.delay.saturating_sub(dt);
                if self.lanes[i].delay>0{continue}
                if lane.kind==BIG && self.cool>0{self.lanes[i].kind=MEDIUM}
            }
            let k=self.lanes[i].kind;
            gains[i]=a*cfg.levels[k];
            if !lane.live && gains[i]<0.001{self.retire(out,i);gains[i]=0.}
        }
        // Attenuate existing voices before introducing any new ones.
        let scale=0.85/gains.iter().sum::<f32>().max(0.85);
        for g in &mut gains{*g*=scale}
        for down in [true,false]{
            for i in 0..LIMIT{
                let lane=&mut self.lanes[i];let g=gains[i];
                if lane.live && g!=lane.sent && (g<lane.sent)==down{
                    out.gain(i,g);lane.sent=g;
                }
            }
        }
        for i in 1..LIMIT{
            let lane=self.lanes[i];
            if lane.live || lane.pod>=COUNT || lane.delay>0{continue}
            let kind=lane.kind;
            if kind==BIG && self.cool>0{self.retire(out,i);continue}
            let Some(key)=self.sample(kind)else{self.retire(out,i);continue};
            if !out.start(i,key,gains[i]){
                self.retire(out,i);continue
            }
            self.previous[kind]=key;
            self.lanes[i].live=true;self.lanes[i].sent=gains[i];
            // A failed device must not hold a lane forever. Natural completion
            // comes from actual endpoint state, never wall clock alone.
            self.lanes[i].remaining=self.lengths[key]+600;
            if kind==BIG{
                self.cool=cfg.cooldown;
                if cfg.cheer && gains[i]>0.018{out.win(lane.pod,s.timer)}
            }
        }
    }
}


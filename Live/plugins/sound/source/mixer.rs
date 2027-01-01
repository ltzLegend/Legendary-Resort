//! Worker-owned voice scheduler. Only commands and fixed arrays. All changes
//! happen at audio control rate, independent of the game's frame delivery.
use super::{config::*,map::{self,Point}};
pub const LIMIT:usize=6;
pub const WATCHDOG:u64=160;
#[derive(Copy,Clone,Debug)]
pub struct Sample{
    pub frame:u32,pub timer:u32,pub hour:u32,pub point:Point,pub request:u8,pub valid:bool
}
impl Sample{
    pub const EMPTY:Self=Self{frame:0,timer:0,hour:0,point:[0.;3],request:OFF,valid:false};
}

pub const CASINO_MS:u32=6000;
pub const TRIM:f32=124./126.;
#[derive(Clone,Copy,Debug,Default)]
pub struct Timing{pub position:u64,pub length:u64,pub hz:u32}
impl Timing{
    // GetState advances in source samples. A six-second overlap consumes
    // fewer samples on the deliberately slowed casino version of Pulse.
    pub fn switch_after(self,key:usize)->u64{
        let cycles=if key==BOOTH{2}else{1};
        let n=self.hz as u64 * CASINO_MS as u64/1000;
        let tail=if key==PULSE{(n*124+63)/126}else{n};
        self.length.saturating_mul(cycles).saturating_sub(tail)
    }
}
pub fn shift(hour:u32)->usize{match hour{6..=17=>0,18..=22=>1,_=>2}}
struct Rotation{phase:usize,pair:[usize;2],which:usize,origin:Option<u64>}
impl Rotation{
    const NEW:Self=Self{phase:3,pair:[NONE;2],which:0,origin:None};
    fn select<O:Output>(&mut self,phase:usize,pair:[usize;2],ready:&[bool;N],out:&O)->Option<usize>{
        if self.phase!=phase || pair!=self.pair{
            *self=Self{phase,pair,..Self::NEW};
        }
        let ok=|k:usize|k<N && ready[k];
        if !ok(pair[self.which]){
            self.which^=1;
            self.origin=None;
            if !ok(pair[self.which]){return None}
        }
        let k=pair[self.which];
        let other=pair[self.which^1];
        if k!=other && ok(other){
            if let Some(t)=out.timing(k){
                let start=*self.origin.get_or_insert(t.position);
                if t.position.saturating_sub(start)>=t.switch_after(k){
                    self.which^=1;
                    self.origin=out.timing(other).map(|q|q.position);
                    return Some(other);
                }
            }
        }
        Some(k)
    }
}
pub trait Output{
    // Sources are ready/queued before the worker enters its update loop.
    fn timing(&self,key:usize)->Option<Timing>;
    fn rate(&mut self,key:usize,ratio:f32)->bool;
    fn start(&mut self,key:usize)->bool;
    fn stop(&mut self,key:usize);
    fn gain(&mut self,key:usize,value:f32);
    fn suspend(&mut self,paused:bool);
}
#[derive(Copy,Clone)]
struct Fade{
    running:bool,from:f32,to:f32,value:f32,sent:f32,age:u32,length:u32,
}
impl Fade{
    const EMPTY:Self=Self{running:false,from:0.,to:0.,value:0.,sent:-1.,age:0,length:1};
    fn advance(&mut self,goal:f32,dt:u32,duration:u32){
        if goal!=self.to{
            self.from=self.value;self.to=goal;self.length=duration;self.age=0;
        }else{
            self.age=self.age.saturating_add(dt).min(self.length);
        }
        if self.age>=self.length{self.value=self.to;return}
        let u=self.age as f32/self.length as f32;
        let w=u*u*(3.-2.*u);
        // Smoothstep in power. Both legs running at matching levels sum
        // to unity power for every point in a crossfade, even at 3 s.
        let power=(1.-w)*self.from*self.from+w*self.to*self.to;
        use core::arch::x86_64::{_mm_set_ss,_mm_sqrt_ss,_mm_cvtss_f32};
        self.value=unsafe{_mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(power)))};
    }
}
pub struct Mixer{
    voices:[Fade;N],enabled:[bool;N],last:u64,clock:Option<u32>,latest:Option<u32>,heartbeat:u64,
    last_start:Option<u32>,paused:bool,chosen:Option<Room>,pending:Option<Room>,since:u64,rotation:Rotation,was_casino:bool,pulse_rate:f32,trim_failed:bool,
}
impl Mixer{
    pub fn new(enabled:[bool;N])->Self{Self{
        voices:[Fade::EMPTY;N],enabled,last:0,clock:None,latest:None,heartbeat:0,last_start:None,paused:false,
        chosen:None,pending:None,since:0,rotation:Rotation::NEW,was_casino:false,pulse_rate:1.,trim_failed:false,
    }}
    fn pause<O:Output>(&mut self,out:&mut O,paused:bool){
        if paused!=self.paused{out.suspend(paused);self.paused=paused;}
    }
    fn retire<O:Output>(&mut self,out:&mut O,k:usize){
        if self.voices[k].running{out.stop(k)}
        self.voices[k]=Fade::EMPTY;
    }
    pub fn clear<O:Output>(&mut self,out:&mut O){
        for k in 0..N{self.retire(out,k)}
        self.chosen=None;self.pending=None;self.rotation=Rotation::NEW;self.was_casino=false;
        self.pause(out,true);
    }
    fn select(&mut self,r:Option<Room>,now:u64)->Option<Room>{
        if self.pending!=r{self.pending=r; self.since=now;}
        // Ignore 1-2 frames of foot or network jitter. Privacy boundaries
        // and initial acquisition don't wait behind the anti-chatter latch.
        if self.chosen.is_none() || self.chosen==Some(Room::Penthouse) ||
           r==Some(Room::Penthouse) || now.saturating_sub(self.since)>=75 {self.chosen=r;}
        self.chosen
    }
    pub fn step<O:Output>(&mut self,out:&mut O,s:Sample,cfg:&Config,now:u64){
        let dt=now.saturating_sub(self.last).min(80) as u32;
        self.last=now;
        let new_frame=self.latest!=Some(s.frame);
        if self.clock!=Some(s.timer){self.heartbeat=now;}
        let halted=self.clock==Some(s.timer) && (new_frame || self.paused);
        self.clock=Some(s.timer);
        self.latest=Some(s.frame);
        if !s.valid || s.hour>=24 || map::far(s.point) || cfg.master<=0.{
            self.clear(out);return
        }
        let radius=map::dj(s.point);
        let room=map::room(s.point);
        if radius<=0. || (room==Some(Room::Penthouse) && (!cfg.music || s.request==OFF)){
            self.clear(out);return
        }
        if halted || now.saturating_sub(self.heartbeat)>=WATCHDOG{
            self.pause(out,true);return
        }
        let chosen=self.select(room,now);
        let casino=chosen==Some(Room::Casino);
        let long=casino && cfg.mode!=Mode::Single;
        let duration=if long||self.was_casino{CASINO_MS}else{cfg.fade};
        self.was_casino=long;
        let mut cue=chosen.map(|r|cfg.rooms[r as usize]).unwrap_or(Cue::SILENT);
        if casino && cfg.mode==Mode::Game{cue=Cue::SILENT}
        let mut goals=[0.;N];
        let mut track=if (6..18).contains(&s.hour){cue.day}else{cue.night};
        if chosen==Some(Room::Penthouse) && s.request>=REQUEST{track=(s.request-REQUEST) as usize}
        let rotating=casino && cfg.mode==Mode::Rotate && cfg.music;
        if rotating{
            let i=shift(s.hour);
            cue.music*=cfg.shift_gain[i];
            // Fall back to this room's configured day/night single only
            // when neither member of the pair could be opened.
            let current=self.rotation.pair[self.rotation.which];
            let overlap=current<N && self.voices[current].running &&
                self.voices.iter().enumerate().any(|(k,v)|v.running && k!=current && (k<TRACKS.len() || k==BOOTH));
            // Hold the next selection until an existing two-record overlap
            // finishes. A shift change can arrive during those six seconds.
            let mut candidates=self.enabled;
            if self.trim_failed{candidates[PULSE]=false}
            if overlap{
                track=current;
                cue.music=cfg.rooms[Room::Casino as usize].music*cfg.shift_gain[self.rotation.phase];
            }else if let Some(k)=self.rotation.select(i,cfg.pairs[i],&candidates,out){track=k}
        }else{self.rotation=Rotation::NEW}
        if cfg.music && (track<TRACKS.len() || track==BOOTH) && self.enabled[track]{
            // Keep an outgoing cue at its current rate throughout the fade.
            // Restore original speed when the gym or suite owns this cue.
            let want=if rotating{TRIM}else{1.};
            if track==PULSE && want!=self.pulse_rate{
                if out.rate(track,want){self.pulse_rate=want}
                else if rotating{self.trim_failed=true}
                else{self.enabled[PULSE]=false}
            }
            if track!=PULSE || self.pulse_rate==want{goals[track]=cue.music*cfg.master}
        }
        if cue.bed<N && self.enabled[cue.bed]{goals[cue.bed]=cue.ambience*cfg.master}
        let mut count=0;
        for (k,&goal) in goals.iter().enumerate(){
            if !self.voices[k].running{continue}
            self.voices[k].advance(goal,dt,duration);
            if self.voices[k].value<=0. && goal==0.{self.retire(out,k)}
            else{count+=1}
        }
        if self.last_start!=Some(s.frame){
            if let Some(k)=(0..N).find(|&i| goals[i]>0. && !self.voices[i].running){
                if count>=LIMIT{
                    // Very rapid lift hops can reach a fourth distinct pair
                    // before the first expires. Reclaim only an outgoing cue.
                    let mut which=NONE;
                    let mut quiet=2.;
                    for (i,v) in self.voices.iter().enumerate(){
                        if v.running && goals[i]==0. && v.value<quiet{which=i; quiet=v.value}
                    }
                    if which==NONE{return}
                    self.retire(out,which);
                }
                self.last_start=Some(s.frame);
                out.gain(k,0.);
                if out.start(k){self.voices[k].running=true;self.voices[k].advance(goals[k],0,duration)}
                else{self.enabled[k]=false}
            }
        }
        // Bound peak gain even during a succession of interrupted fades.
        let sum=self.voices.iter().map(|v|v.value).sum::<f32>();
        let gain=radius*0.94/sum.max(0.94);
        let mut active=false;
        for (k,v) in self.voices.iter_mut().enumerate(){
            if !v.running{continue}
            active=true;
            let g=v.value*gain;
            if g!=v.sent{out.gain(k,g);v.sent=g;}
        }
        self.pause(out,!active && (chosen.is_none() || (casino && cfg.mode==Mode::Game)));
    }
}


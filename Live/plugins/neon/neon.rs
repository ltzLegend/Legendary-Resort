//! Legendary neon highlights. No simulation, economy, inputs, lights or object ownership.
#![cfg_attr(not(test),no_std)]
use core::arch::x86_64::{_mm_cvtss_f32,_mm_set_ss,_mm_sqrt_ss};
const N:usize=205;
const MAX:usize=12;
type V=[f32;3];
fn dot(a:V,b:V)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn sub(a:V,b:V)->V{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn mad(a:V,b:V,t:f32)->V{[a[0]+t*b[0],a[1]+t*b[1],a[2]+t*b[2]]}
fn mix(a:V,b:V,t:f32)->V{mad(a,sub(b,a),t)}
fn length(a:V)->f32{unsafe{_mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(dot(a,a))))}}
fn d2(a:V,b:V)->f32{let d=sub(a,b);dot(d,d)}
fn smooth(t:f32)->f32{let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
fn frac(x:f32)->f32{x-(x as u32)as f32}
fn wave(x:f32)->f32{smooth(1.-(frac(x)*2.-1.).abs())}
struct Station {
    id:&'static [u8],center:V,front:V,targets:[V;4],
    colors:[V;3],seed:f32,pace:f32,paths:&'static [Path],chair:bool,drums:Drums
}
struct Path { samples:&'static [(V,f32)], tint:usize, closed:bool, zone:usize }
include!(env!("NEON_DATA"));
include!("events.rs");
include!("memory.rs");
#[cfg(not(test))]mod reload;
#[cfg(not(test))]mod sdk;
mod projection;
mod paint;
#[cfg(test)]mod tests;

#[derive(Clone,Copy,PartialEq,Debug)]
struct Config {
    enabled:bool,cores:f32,glow:f32,carpet:f32,chair:f32,
    idle:u32,spin:u32,pulse:u32,win:u32,radius:f32,count:usize,timeout:u32,
    ambient:bool,settle:bool,
}
const DEFAULT:Config=Config{enabled:true,cores:1.,glow:1.,carpet:1.,chair:1.,
    idle:5100,spin:1040,pulse:7300,win:2450,radius:14.,count:MAX,timeout:30000,
    ambient:true,settle:true};
const FILE:&[u8]=include_bytes!("LegendaryNeonSlots48.txt");
fn parse_config(bytes:&[u8],out:&mut Config)->Result<(),u32>{
    let mut next=DEFAULT;
    let mut mask=0u32;
    for (i,raw) in bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes).split(|b|*b==b'\n').enumerate(){
        let line=i as u32+1;
        let s=raw.split(|b|*b==b'#').next().unwrap().trim_ascii();
        if s.is_empty(){continue}
        let mut pair=s.split(|b|*b==b'=');
        let k=pair.next().unwrap().trim_ascii();
        let raw=pair.next().ok_or(line)?.trim_ascii();
        if raw.is_empty()||raw.len()>6||pair.next().is_some()||!raw.iter().all(u8::is_ascii_digit){return Err(line)}
        let n=raw.iter().fold(0u32,|a,&b|10*a+(b-b'0')as u32);
        let pc=n as f32 / 100.;
        let bit=match k{
            b"enabled" if n<=1=>{next.enabled=n!=0;0}
            b"cores" if n<=150=>{next.cores=pc;1}
            b"glow" if n<=150=>{next.glow=pc;2}
            b"carpet" if n<=150=>{next.carpet=pc;3}
            b"chair" if n<=150=>{next.chair=pc;4}
            b"idle_ms" if (2000..=30000).contains(&n)=>{next.idle=n;5}
            b"spin_ms" if (450..=8000).contains(&n)=>{next.spin=n;6}
            b"pulse_ms" if (2400..=60000).contains(&n)=>{next.pulse=n;7}
            b"win_ms" if (900..=8000).contains(&n)=>{next.win=n;8}
            b"radius_cm" if (100..=1400).contains(&n)=>{next.radius=pc;9}
            b"count" if (1..=12).contains(&n)=>{next.count=n as usize;10}
            b"timeout_ms" if (1000..=120000).contains(&n)=>{next.timeout=n;11}
            b"ambient45" if n<=1=>{next.ambient=n!=0;12}
            b"settle45" if n<=1=>{next.settle=n!=0;13}
            _=>return Err(line)
        };
        if mask&(1<<bit)!=0{return Err(line)}
        mask|=1<<bit;
    }
    if mask!=16383||next.spin>=next.idle{return Err(0)}
    *out=next;Ok(())
}

type Bank=[(usize,f32);MAX];
fn nearest(player:V,c:&Config)->Bank{
    let mut bank=[(N,c.radius*c.radius);MAX];
    if c.enabled{
        for (i,s) in STATIONS.iter().enumerate(){
            let d=d2(player,s.center);
            let mut j=c.count-1;
            if !d.is_finite() || d>bank[j].1 || d==bank[j].1&&bank[j].0!=N{continue}
            while j>0 && (bank[j-1].1>d||bank[j-1].0==N){bank[j]=bank[j-1];j-=1}
            bank[j]=(i,d);
        }
    }
    bank
}

// Derived from Slots-Alive-45 motion.rs. Index and reel count are matched
// by ID at build time. No shared state and no polling the other plugin.
struct Drums{period:u32,offset:u32,motion:u32,brake:u32}
#[derive(Copy,Clone)]
struct Show { start:u32, action:Action, at:f32, wait:u32 }
const IDLE:Show=Show{start:0,action:Action::Leave,at:0.,wait:0};
struct Frame { head:f32, pulse:f32, spinning:bool, win:f32, fade:f32, flash:f32 }
fn period(p:u32,pace:f32)->u32{(p as f32*pace)as u32}
fn phase(ms:u32,p:u32,pace:f32)->f32{
    let p=period(p,pace);(ms%p) as f32 / p as f32
}
impl Show {
    #[cfg(test)]
    fn frame(&self,s:&Station,ms:u32,c:&Config)->Frame{self.at_time(s,ms as u64,c)}
    fn at_time(&self,s:&Station,t:u64,c:&Config)->Frame{
        let ms=t as u32;
        let age=ms.wrapping_sub(self.start);
        let settled=age.saturating_sub(self.wait);
        let mut spinning=self.action==Action::Spin && age<c.timeout || age<self.wait;
        let win=if self.action==Action::Stop(true)&&age>=self.wait&&settled<c.win{settled as f32/c.win as f32}else{1.};
        let fade=smooth((1.-win)*4.);
        let flash=if fade>0.{1.-smooth(settled as f32/430.)}else{0.};
        let head=if spinning{
            frac(self.at+phase(age,c.spin,s.pace))
        }else if self.action==Action::Leave||self.action==Action::Spin{
            // Integrate exact on/off durations, not script turns. No phase
            // discontinuities when a free-running cabinet changes speed.
            let Drums{period:p,offset,motion,..}=s.drums;
            if c.ambient&&p!=0{
                let dt=t+offset as u64;
                let cycle=dt/p as u64;
                let age=(dt%p as u64)as u32;
                spinning=age<motion;
                let fast=cycle*motion as u64+age.min(motion)as u64;
                let rate=|n:u64,period_ms:u32| {
                    let d=period(period_ms,s.pace);
                    (n%d as u64)as f32/d as f32
                };
                frac(s.seed+rate(fast,c.spin)+rate(dt-fast,c.idle))
            }else{frac(phase(ms,c.idle,s.pace)+s.seed)}
        }else{
            frac(self.at+phase(self.wait,c.spin,s.pace)+phase(settled,c.idle,s.pace))
        };
        Frame{head,pulse:wave(phase(ms,c.pulse,2.-s.pace)+s.seed),spinning,win,flash,fade}
    }
    fn apply(&mut self,s:&Station,t:u64,a:Action,c:&Config){
        let ms=t as u32;
        let age=ms.wrapping_sub(self.start);
        self.at=self.at_time(s,t,c).head;
        self.wait=if c.settle&&matches!(a,Action::Stop(_))&&s.drums.brake>0{
            let elapsed=if self.action==Action::Spin{age}else{0};
            420u32.saturating_sub(elapsed)+s.drums.brake
        }else{0};
        self.start=ms;self.action=a;
    }
}

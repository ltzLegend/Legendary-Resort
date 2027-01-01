//! Stateless sampling in world metres. CCW around world Z from local +Y.
#[cfg(test)]
#[path="geometry/tests.rs"]
mod tests;
// One independent Ball value per wheel, no handles or thread-local data.
include!("geometry/tables.rs");
use core::f64::consts::{PI,TAU};
const TRACK_HEIGHT:f64=0.0465;
// GLB centre 0.9185 minus the felt axis 0.920. Rounded marker pocket_dz
// differs by 0.5 mm. Use the physical ball, whose radius is 9.5 mm.
// Reserve twenty micrometres for the sloped floor and host coordinate rounding.
const REST:f64=-0.00148;
const K:f64=0.46;
/// How fast it leaves his finger, clockwise in radians per ms, seen from the table.
const LET_GO:f64=0.0060;

#[inline]
pub fn dolly(t:usize,n:u8)->[f32;3] {
    DOLLIES[t][n as usize]
}

#[inline]
fn phase(t:usize,n:u8)->f64 {
    let count=if t==2 {37} else {38};
    let k=ORDER[t][..count].iter().position(|&v|v==n).unwrap_or(0);
    -TAU*(k as f64)/(count as f64)
}

#[inline]
pub fn angle(t:usize,clock_ms:u64,rpm:f32)->f32 {
    // At the specified 16 rpm a turn is exactly 3750 game milliseconds.
    // Take the integer remainder first so even a long-running timer is exact.
    let turn=if rpm==16.0 {
        (clock_ms%3750) as f64/3750.0
    } else {
        let v=clock_ms as f64*(rpm as f64/60000.0);
        v-(v as i64) as f64
    };
    (YAW[t] as f64+TAU*turn) as f32
}

#[inline]
fn smooth(a:f64,b:f64,x:f64)->f64 {
    let u=((x-a)/(b-a)).clamp(0.0,1.0);
    u*u*(3.0-2.0*u)
}
#[inline]
fn wave(a:f64,b:f64,x:f64)->f64 {
    let u=((x-a)/(b-a)).clamp(0.0,1.0);
    4.0*u*(1.0-u)
}

// CRT-free sin and cos. Reduce to the nearest quadrant, then evaluate on ±pi/4.
#[inline]
fn sc(x:f64)->(f64,f64){
    let q=(x*(2.0/PI)+if x>=0.0 {0.5} else {-0.5}) as i64;
    let x=x-(q as f64)*(PI*0.5);
    let x2=x*x;
    let s=x*(1.0-x2*(1.0/6.0-x2*(1.0/120.0-x2*(1.0/5040.0-x2*(1.0/362880.0-x2/39916800.0)))));
    let c=1.0-x2*(0.5-x2*(1.0/24.0-x2*(1.0/720.0-x2*(1.0/40320.0-x2*(1.0/3628800.0-x2/479001600.0)))));
    match q&3 {0=>(s,c),1=>(c,-s),2=>(-s,-c),_=>(-c,s)}
}

#[derive(Clone,Copy,Debug)]
struct Pose {
    // p is the signed angular offset relative to the rotor's +Y. w is
    // the clockwise speed relative to the rotor in radians per ms.
    p:f64,r:f64,z:f64,w:f64,
}

#[derive(Clone,Copy,Debug)]
pub struct Ball {
    n:u8, start:u64, length:u32, from:Pose,
    lift:f64, track:f64, drop:f64, speed:f64, delay:f64,
}

impl Ball {
    pub const fn new(n:u8)->Self {
        Self{n,start:0,length:0,from:Pose{p:0.0,r:0.0,z:0.0,w:0.0},
             lift:0.0,track:0.0,drop:0.0,speed:0.0,delay:0.0}
    }

    /// Capture the current moving pose even when taking over an ambient spin.
    /// Pick a whole-turn count, then integrate a prescribed velocity profile.
    /// A new call never rewinds the rotor or teleports a ball to a fixed launch.
    /// `from`: the place on the rim (world angle, counter-clockwise from +Y) where a hand lets it go, already on its way.
    pub fn spin(&mut self,t:usize,n:u8,now:u64,duration_ms:u32,rpm:f32,by:Option<f64>) {
        let mut from=match by{
            Some(a)=>Pose{p:a-angle(t,now,rpm) as f64,r:TRACK[t] as f64,z:TRACK_HEIGHT,w:LET_GO+rpm as f64*TAU/60000.0},
            None=>self.pose(t,now)};
        from.p-=TAU*((from.p/TAU) as i64) as f64;
        let duration=duration_ms as f64;
        let lift=(duration*0.16).min(if by.is_some(){190.0}else{530.0});
        let drop=(duration*0.40).min(1500.0);
        let track=duration-lift-drop;
        let high=((from.z-REST)/(TRACK_HEIGHT-REST)).clamp(0.0,1.0);
        let delay=lift*0.24*(1.0-high);
        // The integral of smoothstep is 1/2. Track speed tapers linearly
        // to K. The drop decelerates cubically with integral 1/4.
        let area=(lift-delay)*0.5 + track*(1.0+K)*0.5 + drop*K*0.25;
        let carried=from.w*lift*0.5;
        let goal=from.p-phase(t,n);
        let ideal=area*(1.55+rpm as f64/60.0)*TAU/1000.0+carried;
        let turns=(ideal-goal)/TAU;
        let mut path=goal+TAU*((turns+if turns>=0.0 {0.5} else {-0.5}) as i64) as f64;
        if path<=carried {path+=TAU;}
        let speed=if duration_ms>0 {(path-carried)/area} else {0.0};
        *self=Self{n,start:now,length:duration_ms,from,lift,track,drop,speed,delay}
    }

    /// When it lies in its pocket.
    pub fn rests(&self)->u64{self.start+self.length as u64}
    /// The number it lies on, or will.
    pub fn number(&self)->u8{self.n}
    fn pose(&self,t:usize,now:u64)->Pose {
        let elapsed=now.saturating_sub(self.start);
        let inside=RADIUS[t] as f64;
        if elapsed>=self.length as u64 {
            return Pose{p:phase(t,self.n),r:inside,z:REST,w:0.0}
        }
        let end=TRACK[t] as f64;
        let ms=elapsed as f64;
        if ms<self.lift {
            let u=ms/self.lift;
            let v=((ms-self.delay)/(self.lift-self.delay)).max(0.0);
            let old=u-u*u*u*(1.0-u*0.5);
            let new=v*v*v*(1.0-v*0.5);
            let p=self.from.p-self.from.w*self.lift*old-self.speed*(self.lift-self.delay)*new;
            let w=self.from.w*(1.0-smooth(0.0,1.0,u))+self.speed*smooth(0.0,1.0,v);
            // Rise above the dividers before crossing them. Reach track height
            // before the overhang. An already rolling ball stays on its track.
            let height=TRACK_HEIGHT+(TRACK_HEIGHT-self.from.z).max(0.0)*0.38;
            let r=self.from.r+(end-self.from.r)*smooth(0.18,1.0,u);
            let z=self.from.z+(height-self.from.z)*smooth(0.0,0.60,u)
                 +(TRACK_HEIGHT-height)*smooth(0.60,0.78,u);
            return Pose{p,r,z,w}
        }
        let left=self.length as f64-ms;
        let target=phase(t,self.n);
        if left>self.drop {
            let rest=left-self.drop;
            let w=self.speed*(K+(1.0-K)*rest/self.track);
            let p=target+(w+self.speed*K)*0.5*rest+self.speed*self.drop*K*0.25;
            return Pose{p,r:end,z:TRACK_HEIGHT,w}
        }
        // Relative angular velocity and its derivative vanish at settlement.
        let v=left/self.drop;
        let u=1.0-v;
        let w=self.speed*K*v*v*v;
        let p=target+w*left*0.25;
        let f=smooth(0.0,0.40,u);
        // Follow the cone over its eight deflectors. Cross the last divider at
        // rim height, descend between the frets, then roll with the pocket.
        let r=end+(inside-end)*f+0.006*wave(0.40,0.68,u)-0.003*wave(0.68,0.87,u);
        let mut z=TRACK_HEIGHT+(0.0118-TRACK_HEIGHT)*f+0.018*f*(1.0-f);
        z+=(REST-0.0118)*smooth(0.60,0.68,u);
        let last=wave(0.87,1.0,u);
        z+=0.012*wave(0.40,0.68,u)+0.006*wave(0.68,0.87,u)+0.002*last*last;
        Pose{p,r,z,w}
    }

    #[inline]
    pub fn position(&self,t:usize,now:u64,rpm:f32)->[f32;3] {
        let b=self.pose(t,now);
        let (s,c)=sc(angle(t,now,rpm) as f64+b.p);
        let [x,y,z]=CENTERS[t];
        [(x as f64-s*b.r) as f32,(y as f64+c*b.r) as f32,(z as f64+b.z) as f32]
    }
}


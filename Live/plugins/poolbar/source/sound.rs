// The hook decodes WAV and updates the distance attenuation each frame.
// Paths are relative to this ASI, even when another plugin changes the CWD.
#[inline(never)]
fn play(n:usize,range:f32)->i32{
    let mut path=[0u16;1024];
    let m=MODULE.load(Ordering::Acquire);
    if m.is_null(){return 0}
    let len=unsafe{GetModuleFileNameW(m,path.as_mut_ptr(),path.len() as u32)} as usize;
    if len==0||len>=path.len(){return 0}
    let Some(at)=path[..len].iter().rposition(|&x|x==92||x==47)else{return 0};
    let file=if n==0{b"music\\day.wav\0" as &[u8]}else{b"music\\night.wav\0"};
    if at+1+file.len()>path.len(){return 0}
    for (out,&v) in path[at+1..].iter_mut().zip(file){*out=v as u16}
    unsafe{audioPlayAt(path.as_ptr(),MIXER.into(),range,0.,1)}
}
#[derive(Default,Copy,Clone)]
struct Voice{handle:i32,level:f32,range:f32,failed:Option<u32>}
#[derive(Default)]
struct Music{tracks:[Voice;2],last:Option<u32>}
impl Music{
    fn on(&self)->bool{self.tracks.iter().any(|v|v.handle>0)}
    fn tick(&mut self,now:u32,c:&Config,booth:bool,night:bool){
        let dt=self.last.map_or(40,|last|elapsed(now,last)).min(200);
        if dt<34{return}
        self.last=Some(now);
        let next=night as usize;
        for j in [next,1-next]{
            let target=[c.day_gain,c.night_gain][j];
            let wanted=booth&&c.enabled==1&&c.music==1&&target>0.&&j==next;
            let fallback=target>0. && j!=next && booth && c.enabled==1 && c.music==1
                && self.tracks[next].failed.is_some() && [c.day_gain,c.night_gain][next]>0.;
            let v=&mut self.tracks[j];
            if v.handle>0&&unsafe{audioPlaying(v.handle)}!=1{
                *v=Voice{failed:Some(now),..Voice::default()};
                note(b"track unavailable",N,j as u32);
            }
            if v.handle==0 {
                if !(wanted||fallback)||v.failed.is_some_and(|t|elapsed(now,t)<15000){continue}
                let h=play(j,c.range_m);
                if h<=0{v.failed=Some(now);note(b"cannot start WAV",N,j as u32);continue}
                *v=Voice{handle:h,range:c.range_m,..Voice::default()};
                note(if j==1{b"night track"}else{b"day track"},DESK,c.range_m as u32);
            }
            let moving=v.range!=c.range_m;
            let up=(wanted||fallback)&&!moving;
            let duration=if moving||!booth||c.music==0{0.65}else{c.crossfade_seconds};
            let step=dt as f32*0.001/duration;
            let scale=if moving||!booth||c.music==0||target==0.{1.}else{target};
            let next_level=slew(v.level,if up{target}else{0.},step*scale);
            if v.level!=next_level{
                unsafe{audioVolume(v.handle,next_level);}
                v.level=next_level;
            }
            if !up&&v.level==0.{
                unsafe{audioStop(v.handle);}
                *v=Voice::default();
            }
        }
    }
}


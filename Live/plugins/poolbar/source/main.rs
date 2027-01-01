include!("../../common/room_small.rs");
// Worst individual active ticks, with SDK calls that can wait for frames
// reported separately. The timer stops before the regular scriptWait.
fn ticks()->i64{let mut t=0;unsafe{QueryPerformanceCounter(&mut t);} t}
#[derive(Default)]
struct Meter{max:u32,spawning:u32,over:u32,n:u32,freq:i64}
impl Meter{
    fn finish(&mut self,begin:i64,yielded:bool,debug:bool){
        if self.freq<=0{return}
        let us=((ticks()-begin).max(0)*1_000_000/self.freq)as u32;
        if yielded{self.spawning=self.spawning.max(us)}
        else{self.max=self.max.max(us);self.over+=(us>=1000)as u32}
        self.n+=1;
        if self.n>=600{
            if debug||self.over!=0{
                note(b"peak tick us",N,self.max);
                note(b"ticks >= 1 ms",N,self.over);
                if self.spawning>0{note(b"spawn wall us incl hook waits",N,self.spawning)}
            }
            *self=Self{freq:self.freq,..Self::default()}
        }
    }
}
fn observe()->Option<(Frame,u8)>{
    let player=read::<Id>(PLAYER,&[])?;
    if !player.valid()||!yes(EXISTS,&player.args())|| !yes(IS_PLAYER,&player.args()){return None}
    let p=position(player)?;
    let now=read::<u32>(TIMER,&[])?;
    let hour=read::<u32>(HOUR,&[])?;
    if hour>=24{return None}
    let cam=read::<V>(CAMERA,&[])?;
    let watch=yes(PLAYING,&[])&&sane(cam)&&d2(cam,[0.;3])>1.;
    Some((Frame{player,p,now,watch,cam},hour as u8))
}
#[inline(never)]
fn update(sc:&mut Scene,c:&Config,frame:Frame)->bool{
    let i=sc.cursor;
    sc.cursor=(sc.cursor+1)%N;
    let mut s=sc.slots[i];
    let yielded=visit_post(sc,&mut s,i,c,frame);
    sc.slots[i]=s;
    yielded
}
extern "C" fn main(){
    unsafe{
        if getGameVersion()!=1794606036 || getHookVersion()<0x001700 ||
            IDS.iter().any(|&n|nativeExists(n)==0){
            note(b"disabled: game / hook / native mismatch",N,getHookVersion());
            loop{scriptWait(10000)}
        }
    }
    let mut c=EMPTY;
    if parse_config(DEFAULTS,&mut c).is_err(){return}
    let mut scene=Scene::new();
    let mut audio=Music::default();
    let mut meter=Meter::default();
    unsafe{QueryPerformanceFrequency(&mut meter.freq);}
    let mut served=0;
    let mut came=0u32;
    note(b"ready, local cap",N,MAX as u32);
    loop{
        let begin=ticks();
        let prev=c;
        match reload::poll(&mut c){
            Some(Ok(()))=>{
                note(b"settings loaded, enabled",N,c.enabled as u32);
                if prev.desk!=c.desk||prev.reverse_desk!=c.reverse_desk||prev.desk_z_m!=c.desk_z_m{
                    scene.depth=0.;
                    scene.slots[DESK].attempt=0
                }
            }
            Some(Err(line))=>note(b"settings rejected, kept previous, line",N,line),
            None=>()
        }
        ledger_write(11,scene.count());
        let Some((frame,hour))=observe()else{
            if audio.on(){
                for v in &mut audio.tracks{
                    if v.handle>0&&unsafe{audioPlaying(v.handle)}==1{unsafe{audioStop(v.handle);}}
                }
                audio=Music::default()
            }
            unsafe{scriptWait(180)}continue
        };
        let dark=c.night(hour);
        let old=scene.inside;
        // From the casino hall nobody sees the pool: its people go. Whoever comes into the lobby sees the lobby's people first.
        let room=indoors(frame.p);
        let far=if room==2{1.0e9}else{d2(frame.p,BAR)};
        if far>EXIT*EXIT{came=0}else if came==0{came=frame.now.max(1)}
        let later=room==1&&!old&&elapsed(frame.now,came)<25_000;
        scene.shift(far,c.enabled==1&&!later,dark);
        if scene.inside!=old{
            note(if scene.inside{b"arriving, visit"}else{b"retiring, visit"},N,scene.visit+1)
        }
        let idle=!scene.inside&&!audio.on()&&scene.slots.iter().all(|s|s.phase==Phase::Free);
        if idle{unsafe{scriptWait(180)}continue}
        let now=frame.now;
        // whoever has just come fades in
        for s in &scene.slots{
            let k=elapsed(now,s.since);
            if s.phase==Phase::Visible&&k<FADE+120{call(ALPHA,&[s.id.0,s.id.1,(k.min(FADE)*255/FADE) as u64,0]);}
        }
        audio.tick(now,&c,scene.inside&&scene.slots[DESK].visible(),dark);
        if elapsed(now,served)>=45{
            let gain=if scene.inside{c.serve}else{0.};
            tend(&mut scene,frame.player,now,gain);
            served=now
        }
        // Defer the post if other work has used the first 0.55 ms. A call
        // already in the host cannot be interrupted from this script.
        let slack=meter.freq<=0 || (ticks()-begin)*100000 < meter.freq*55;
        let yielded=slack && update(&mut scene,&c,frame);
        meter.finish(begin,yielded,c.diagnostics==1);
        unsafe{scriptWait(0)}
    }
}
#[no_mangle]
pub extern "system" fn DllMain(m:*mut c_void,reason:u32,_:*mut c_void)->i32{
    unsafe{
        match reason{
            1=>{MODULE.store(m,Ordering::Release);scriptRegister(m,main)},
            0=>{reload::detach();scriptUnregister(m)},
            _=>{}
        }
    }
    1
}
#[panic_handler]
fn panic(_:&core::panic::PanicInfo)->!{loop{unsafe{scriptWait(60000)}}}
#[no_mangle]
pub static _fltused:i32=0;


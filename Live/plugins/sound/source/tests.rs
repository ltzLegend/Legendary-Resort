//! No game, ViceHook instance, speakers or original music playback.
// The single-bed and rotate tests exercise the earlier explicit room mix.
const LEGACY: &[u8] = include_bytes!("../presets/legacy/LegendarySound76.txt");
use super::*;
use config::*;
use map::Point;
use mixer::*;
use std::{alloc::{GlobalAlloc,Layout,System},ffi::CString,ptr::{null,null_mut},sync::atomic::{AtomicU64,Ordering::Relaxed},time::Instant};

struct Count;
static ALLOCS:AtomicU64=AtomicU64::new(0);
#[global_allocator]static ALLOC:Count=Count;
unsafe impl GlobalAlloc for Count{
    unsafe fn alloc(&self,l:Layout)->*mut u8{ALLOCS.fetch_add(1,Relaxed);System.alloc(l)}
    unsafe fn dealloc(&self,p:*mut u8,l:Layout){System.dealloc(p,l)}
}
#[derive(Default)]
struct Fake{
    fail_trim:bool,cursor:[Option<Timing>;N],speed:[f32;N],frame:u32,started:Option<u32>,live:[bool;N],gain:[f32;N],paused:bool,starts:[u32;N],stops:[u32;N],peak:usize
}
impl Output for Fake{
    fn timing(&self,k:usize)->Option<Timing>{self.cursor[k]}
    fn rate(&mut self,k:usize,r:f32)->bool{if self.fail_trim&&r!=1.{return false}self.speed[k]=r;true}
    fn start(&mut self,k:usize)->bool{
        assert_ne!(self.started,Some(self.frame),"second start in a frame");
        assert!(!self.live[k],"duplicate voice");
        assert_eq!(self.gain[k],0.);
        self.started=Some(self.frame);self.starts[k]+=1;self.live[k]=true;
        self.peak=self.peak.max(self.live.iter().filter(|&&b|b).count());
        assert!(self.peak<=LIMIT);true
    }
    fn gain(&mut self,k:usize,v:f32){
        assert!((0.0..=1.).contains(&v));
        assert!(v==0. || self.live[k]);self.gain[k]=v;
    }
    fn stop(&mut self,k:usize){
        assert!(self.live[k]);self.stops[k]+=1;self.live[k]=false;self.gain[k]=0.;
    }
    fn suspend(&mut self,b:bool){self.paused=b;}
}
struct Rig{mix:Mixer,out:Fake,s:Sample,cfg:Config,t:u64}
impl Rig{
    fn new()->Self{
        let mut cfg=parse(LEGACY).unwrap().config;
        // The old suite is tested against its original single-bed mix.
        cfg.mode=Mode::Single;
        let casino=&mut cfg.rooms[Room::Casino as usize];
        casino.bed=8;casino.ambience=0.48;
        Self{mix:Mixer::new([true;N]),out:Fake::default(),s:Sample{hour:14,valid:true,..Sample::EMPTY},cfg,t:0}
    }
    fn poll(&mut self){
        self.out.frame=self.s.frame;
        self.mix.step(&mut self.out,self.s,&self.cfg,self.t);
        assert!(self.out.gain.iter().sum::<f32>()<=0.941);
    }
    fn hold(&mut self,p:Point,ticks:u32){
        self.s.point=p;
        for _ in 0..ticks{
            self.s.timer=self.s.timer.wrapping_add(20);self.s.frame=self.s.frame.wrapping_add(1);
            for _ in 0..4{self.t+=5;self.poll()}
        }
    }
    fn expect(&self,want:&[usize]){
        for k in 0..N{
            assert_eq!(self.out.live[k] && self.out.gain[k]>0. && !self.out.paused,want.contains(&k),"at {:?}, gains {:?}",self.s.point,self.out.gain)
        }
    }
    fn send(&mut self,json:&str){
        let j=CString::new(json).unwrap();
        host::receive(c"legendary.music".as_ptr(),j.as_ptr(),null_mut());
        host::publish(123,234,15,Some([-116.05,3119.125,7.03]));
        self.s.request=host::MAIL.peek().unwrap().request;
    }
    fn finish(&mut self){self.mix.clear(&mut self.out);self.expect(&[]);assert_eq!(self.out.starts,self.out.stops);assert!(!self.out.live.contains(&true))}
}
const CASINO:Point=[56.,12.,7.03];
const LOBBY:Point=[0.,13.,7.03];
const POOL:Point=[61.,66.,4.45];
const TERRACE:Point=[-55.,98.,26.79];
const SUITE:Point=[-60.,94.,26.79];
const OUT:Point=[888.,122.,5.];
const ROUTE:&[(Point,Room,&[usize])]=&[
    ([0.,-19.,2.3],Room::Entrance,&[0,9]),
    ([0.,-7.,4.45],Room::Entrance,&[0,9]),
    ([0.,5.,7.03],Room::Entrance,&[0,9]),
    (LOBBY,Room::Lobby,&[0,9]),
    ([19.,14.,7.03],Room::Gallery,&[1,9]),
    ([25.,13.,7.03],Room::Spa,&[5]),
    ([24.,6.,7.03],Room::Spa,&[5]),
    ([25.,14.,7.03],Room::Gallery,&[1,9]),
    ([25.,15.,7.03],Room::Gym,&[4]),
    ([25.,24.,7.03],Room::Gym,&[4]),
    ([36.,14.,7.03],Room::Gallery,&[1,9]),
    (CASINO,Room::Casino,&[6,8]),
    ([68.,2.,12.03],Room::HighLimit,&[7,8]),
    ([90.,22.,12.03],Room::Lounge,&[1,8]),
    ([90.,22.,7.03],Room::Casino,&[6,8]),
    (POOL,Room::Pool,&[2,10]),
    ([40.9,79.,4.45],Room::Terrace,&[2,11]),
    ([18.,163.,4.45],Room::Pool,&[2,10]),
    ([-48.,81.,4.45],Room::Beach,&[2,10]),
    ([-31.10,78.03,4.45],Room::Beach,&[]),
    (TERRACE,Room::Terrace,&[2,11]),
    (SUITE,Room::Penthouse,&[])
];
#[test]
fn actual_club_roof_and_round_bar_marks(){
    let mut r=Rig::new();
    for i in 0..360{
        let a=(i as f32).to_radians();
        let p=[-31.10+a.cos()*8.25,78.03+a.sin()*8.25,4.45];
        assert_eq!(map::room(p),Some(Room::Beach));r.hold(p,1);r.expect(&[])
    }
    for [x,d] in [[-42.77,97.92],[-19.44,122.40],[18.14,107.10],[36.29,74.21],[76.46,100.98]]{
        let p=[x,d,4.45];assert_eq!(map::room(p),Some(Room::Pool));
        r.hold(p,160);
        if x==36.29{r.expect(&[])}else{r.expect(&[2,10])}
    }
    r.finish()
}
#[test]
fn every_route_return_and_quieter_upper_floor(){
    let mut r=Rig::new();
    for &(p,area,want) in ROUTE.iter().chain(ROUTE.iter().rev()){
        assert_eq!(map::room(p),Some(area));r.hold(p,140);r.expect(want);
        if matches!(area,Room::Lounge|Room::HighLimit){assert!(r.out.gain[8]<0.18)}
        if area==Room::Casino{assert!(r.out.gain[8]>0.32)}
    }
    r.finish()
}
#[test]
fn continuous_walks_at_walking_speed(){
    let mut r=Rig::new();
    let mut samples=0;
    // Scripted listener routes sampled at 50 Hz and about 1.4 m/s. These are
    // mix tests, not claims about physical walkability in the game.
    let hall:&[Point]=&[[0.,-24.,2.30],[0.,-15.,2.30],[0.,-9.,2.30],[0.,-3.,4.67],
        [0.,-1.,4.67],[0.,5.,7.03],[6.,7.8,7.03],[6.,14.,7.03],[17.,14.,7.03],
        [25.,14.,7.03],[25.,9.,7.03],[25.,4.,7.03],[25.,14.,7.03],[25.,21.,7.03],
        [25.,24.,7.03],[25.,14.,7.03],[39.,14.,7.03],[51.,14.,7.03],CASINO];
    let deck:&[Point]=&[[0.,26.,4.45],[-3.4,40.,4.45],[-3.4,65.,4.45],[-31.10,78.03,4.45],
        [-48.,81.,4.45],[-42.77,97.92,4.45],[-19.44,122.40,4.45],[18.14,107.10,4.45],
        [36.29,74.21,4.45],[40.9,79.,4.45],[76.46,100.98,4.45]];
    let upper:&[Point]=&[[68.,2.,12.03],[88.,2.,12.03],[88.,23.,12.03],[104.,23.,12.03]];
    let suite:&[Point]=&[SUITE,[-55.,95.2,26.79],TERRACE,[-55.,108.,26.79]];
    for path in [hall,deck,upper,suite]{
        for direction in [1,-1]{
            for k in 0..path.len()-1{
                let (a,b)=if direction==1{(path[k],path[k+1])}else{(path[path.len()-k-1],path[path.len()-k-2])};
                let v=std::array::from_fn::<_,3,_>(|i|b[i]-a[i]);
                let n=(v.iter().map(|x|x*x).sum::<f32>().sqrt()/0.028).ceil() as u32;
                for j in 1..=n{
                    let p=std::array::from_fn(|i|a[i]+j as f32/n as f32*v[i]);
                    r.hold(p,1);
                    if map::dj(p)==0. || map::room(p)==Some(Room::Penthouse){r.expect(&[])}
                    samples+=1;
                }
            }
        }
    }
    println!("{samples} route samples, four round trips");
    r.finish();
}
#[test]
fn fade_length_does_not_depend_on_frame_rate(){
    for ms in [1500,2100,3000]{
        for step in [8,16,33,67]{
            let mut r=Rig::new();r.s.point=POOL;r.cfg.fade=ms;
            let mut t=0;
            while t<=ms+100{
                r.s.frame+=1;r.s.timer+=step;r.t=t as u64;r.poll();
                let full=r.cfg.rooms[Room::Pool as usize].music*r.cfg.master;
                if t>=ms{assert!((r.out.gain[2]-full).abs()<0.00001)}
                if t<ms/2{assert!(r.out.gain[2]<0.72*full)}
                t+=step;
            }
            r.finish()
        }
    }
}
#[test]
fn border_dwell_and_jitter(){
    let mut r=Rig::new();
    let mut n=0;
    for &map::Zone(_,bounds) in map::ZONES{
        let [x1,x2,d1,d2,z1,z2]=bounds;
        for side in 0..6{
            let mut p=[(x1+x2)*0.5,(d1+d2)*0.5,(z1+z2)*0.5];
            p[side/2]=bounds[side];
            r.hold(p,180);
            let starts=r.out.starts;
            r.hold(p,250);
            assert_eq!(r.out.starts,starts);
            n+=1
        }
    }
    r.hold([42.1,14.,7.03],180);r.expect(&[6,8]);
    let n0=r.out.starts;
    for i in 0..90{r.hold([if i%2==0{41.99}else{42.01},14.,7.03],1)}
    assert_eq!(r.out.starts,n0);r.finish();
    println!("{n} zone faces held, no repeated start at rest")
}
#[test]
fn enter_dj_at_exact_radius_and_leave(){
    let mut r=Rig::new();
    for (distance,ticks) in [(55.,150),(47.,15),(45.,1),(44.,50),(1.,50),(49.,150)]{
        r.hold([-3.4+distance,65.,5.55],ticks);
        if distance<=45.{r.expect(&[]);assert!(!r.out.live.contains(&true))}
        else if distance==47.{assert!(r.out.gain[2]>0. && r.out.gain[2]<0.20)}
        else{r.expect(&[2,10])}
    }
    r.hold(OUT,1);r.expect(&[]);r.finish()
}
#[test]
fn fake_sender_privacy_and_lift(){
    host::reset();
    let mut r=Rig::new();
    r.hold(LOBBY,150);r.expect(&[0,9]);r.hold(SUITE,1);r.expect(&[]);
    for bad in [r#"{"room":"lobby","track":"velvet","on":1}"#,r#"{"room":"penthouse","track":"OHNO","on":1}"#,
         r#"{"room":"penthouse","on":1,"on":0}"#,r#"{"room":"penthouse","on":10}"#,r#"{"room":"penthouse","on":1}x"#]{
        r.send(bad);assert_eq!(r.s.request,OFF)
    }
    r.send(&"x".repeat(210));host::receive(null(),null(),null_mut());r.hold(SUITE,30);r.expect(&[]);
    r.send(r#"{"room":"penthouse","track":"velvet","on":1}"#);r.hold(SUITE,155);r.expect(&[7]);
    r.send(r#"{ "on" : 1, "track" : "spa", "room" : "penthouse" }"#);r.hold(SUITE,155);r.expect(&[5]);
    r.send(r#"{"room":"penthouse","on":0}"#);r.hold(SUITE,1);r.expect(&[]);
    r.send(r#"{"room":"penthouse","on":1}"#);r.hold(SUITE,155);r.expect(&[7]);
    r.hold(TERRACE,160);r.expect(&[2,11]);r.hold(CASINO,160);r.expect(&[6,8]);
    r.finish();host::reset();assert!(!host::MAIL.peek().unwrap().valid)
}
#[test]
fn evening_midnight_and_dawn_keep_bed(){
    let mut r=Rig::new();
    r.s.hour=17;r.hold(POOL,155);r.expect(&[2,10]);
    r.s.hour=18;r.hold(POOL,52);r.expect(&[2,3,10]);
    assert!((r.out.gain[2]-r.out.gain[3]).abs()<0.02);
    r.hold(POOL,60);r.expect(&[3,10]);
    let starts=r.out.starts;
    for h in [23,0,1,5]{r.s.hour=h;r.hold(POOL,10);r.expect(&[3,10])}
    assert_eq!(r.out.starts,starts);
    r.s.hour=6;r.hold(POOL,155);r.expect(&[2,10]);
    assert_eq!(r.out.starts[10],1);r.finish()
}
#[test]
fn pause_on_frozen_timer_or_lost_heartbeat(){
    let mut r=Rig::new();
    r.s.timer=u32::MAX-40;r.s.frame=u32::MAX-2;
    r.hold(CASINO,150);r.expect(&[6,8]);
    let (g,n)=(r.out.gain,r.out.starts);
    r.s.frame+=1;r.t+=20;r.poll();assert!(r.out.paused);
    r.t+=3100;r.poll();assert!(r.out.paused);assert_eq!(r.out.gain,g);
    r.hold(CASINO,1);r.expect(&[6,8]);
    r.t+=WATCHDOG;r.poll();assert!(r.out.paused);
    r.hold(CASINO,1);r.expect(&[6,8]);assert_eq!(r.out.starts,n);
    r.s.valid=false;r.poll();assert!(r.out.paused);r.finish()
}
#[test]
fn controls_and_bad_save(){
    let s=std::str::from_utf8(LEGACY).unwrap().replace("casino_mode game","casino_mode single")
        .replace("0.36   none    0.00","0.36   floor   0.48");
    for bad in [s.replace("master 0.72","master 1.4"),s.replace("music 1","music 2"),s.replace("fade_seconds 2.10","fade_seconds 0.1"),
        s.replace("fade_seconds 2.10","fade_seconds 3.1"),s.replace("master 0.72","master NaN"),s.trim_end().strip_suffix("end").unwrap().to_string(),
        s.replace("lounge ","casino "),s.replace("latin   ","invalid "),s.replace("sounds\\resort","\\\\server\\else") ]{
        assert!(parse(bad.as_bytes()).is_none(),"{bad}")
    }
    let mut r=Rig::new();
    r.hold(CASINO,165);r.expect(&[6,8]);
    let tuned=s.replace("music 1","music 0");
    r.cfg=parse(tuned.as_bytes()).unwrap().config;
    r.hold(CASINO,165);r.expect(&[8]);assert_eq!(r.out.starts[8],1);
    let tuned=s.replace("casino       casino","casino       velvet").replace("master 0.72","master 0.40");
    r.cfg=parse(tuned.as_bytes()).unwrap().config;
    r.hold(CASINO,165);r.expect(&[7,8]);assert!((r.out.gain[7]-0.144).abs()<0.001);
    r.cfg.master=0.;r.hold(CASINO,1);r.expect(&[]);r.finish()
}
#[test]
fn measured_publisher_bridge_with_fake_sender(){
    // Excludes the seven host-provider calls, which only a live hook can time.
    host::reset();
    let before=ALLOCS.load(Relaxed);
    let start=Instant::now();
    let mut worst=0;
    let mut n=0;
    for batch in 0..500{
        let a=Instant::now();
        for i in 0..200{
            n+=1;
            if i==0{
                host::receive(c"legendary.music".as_ptr(),c"{\"room\":\"penthouse\",\"track\":\"velvet\",\"on\":1}".as_ptr(),null_mut());
            }
            let x=batch as f32*0.01;
            host::publish(n,n*16,12,Some([-116.05+x,3119.125,7.03]));
            let s=std::hint::black_box(host::MAIL.peek().unwrap());
            assert_eq!(s.frame,n);assert_eq!(s.request,REQUEST+7);
            assert!((s.point[0]-x*0.93969262).abs()<0.0005)
        }
        worst=worst.max(a.elapsed().as_nanos()/200);
    }
    let avg=start.elapsed().as_nanos()/n as u128;
    assert_eq!(before,ALLOCS.load(Relaxed));
    println!("{n} publications + snapshots + 500 events. Mean {avg} ns. Slowest 200-frame batch mean {worst} ns. Zero Rust allocations.");
    assert!(avg<30_000);
    host::reset()
}
#[test]
fn rapid_switches_and_no_frame_allocations(){
    let mut r=Rig::new();
    r.hold(CASINO,150);
    let before=ALLOCS.load(Relaxed);
    let start=Instant::now();
    for _ in 0..200{
        for p in [LOBBY,POOL,[24.,8.,7.03],[24.,23.,7.03],CASINO,[76.,5.,12.03],TERRACE]{
            r.hold(p,10)
        }
    }
    let ticks=200*7*10;
    let ns=start.elapsed().as_nanos()/ticks;
    assert_eq!(ALLOCS.load(Relaxed),before);
    assert_eq!(r.out.peak,LIMIT);r.finish();
    println!("{ticks} fake frames / 4 worker polls each. Peak {} voices. Zero Rust allocations. Mean {ns} ns/frame.",r.out.peak);
    assert!(ns<30_000);
}
#[test]
#[cfg(require_tracks)]
fn stock_pcm_and_beds(){
    let base=std::fs::canonicalize("..").unwrap();
    let mut base:Vec<u16>=base.to_str().unwrap().encode_utf16().collect();base.push(92);
    let mut module=[0u16;1024];assert!(files::directory(null_mut(),&mut module).is_some());
    let mut data=[0u8;8192];
    let n=files::read_settings(&base,&mut data).unwrap();
    let p=offline_banks(&data[..n]);
    for k in 0..N{
        let mapped=files::Mapping::wave(&base,&p,k);
        let f=mapped.unwrap_or_else(||panic!("missing WAV {k}"));
        let w=files::pcm(f.bytes()).unwrap();
        let seconds=w.bytes.len() as f64 / (2.*w.channels as f64*w.rate as f64);
        assert!(seconds>=40.);
        let key=if k==BOOTH{"night"}else if k<8{TRACKS[k]}else{BEDS[k-8]};
        println!("{} / {key}: {} Hz PCM16, {} channel(s), {seconds:.3} s",if k==BOOTH{"booth"}else if k<8{"music"}else{"bed"},w.rate,w.channels);
        assert!(files::pcm(&f.bytes()[..f.bytes().len()-1]).is_none())
    }
}
#[test]
fn missing_track_and_nonfinite_coordinates(){
    let mut r=Rig::new();
    let mut on=[true;N];on[6]=false;r.out.paused=false;r.mix=Mixer::new(on);
    r.hold(CASINO,150);r.expect(&[8]);
    r.hold([0.,f32::NAN,4.45],1);r.expect(&[]);
    r.hold([0.,0.,f32::INFINITY],1);r.expect(&[]);r.finish()
}
#[test]
fn world_to_site(){
    let [x,d,z]=map::site([-141.48,3059.21,5.55]);
    assert!((x+3.4).abs()<0.02 && (d-65.).abs()<0.02 && z==5.55)
}


#[cfg(require_tracks)]
pub fn offline_banks(bytes:&[u8])->Parsed<'_>{
    let mut p=parse(bytes).unwrap();
    // Always require explicit archive roots. Never open paths from the ASI config in tests.
    p.tracks=env!("OFFLINE_76_TRACKS"); p.beds=env!("OFFLINE_76_BEDS"); p.booth=env!("OFFLINE_76_BOOTH");
    p
}
const PRESET:&[u8]=include_bytes!("../presets/rotation/LegendarySound76.txt");
fn rig76()->Rig{
    let mut r=Rig::new();
    r.cfg=parse(PRESET).unwrap().config;
    for k in 0..N{
        r.out.cursor[k]=Some(Timing{position:73523,length:44100*(if k==BOOTH{64}else{132}),hz:44100});
        r.out.speed[k]=1.;
    }
    r
}
#[test]
fn settings_modes_and_six_cues(){
    let default=std::str::from_utf8(LEGACY).unwrap();
    let s=std::str::from_utf8(PRESET).unwrap();
    assert_eq!(default.replace("casino_mode game","casino_mode rotate"),s);
    assert_eq!(parse(DEFAULTS).unwrap().config.mode,Mode::Game);
    let r=rig76();
    assert_eq!(r.cfg.mode,Mode::Rotate);
    assert_eq!(r.cfg.pairs,[[6,1],[2,BOOTH],[3,PULSE]]);
    for invalid in [s.replace("casino_mode rotate","casino_mode bad"),
        s.replace("casino    latin","casino    missing"),s.replace("booth   0.98","booth   -1"),
        s.replace("pulse   1.00","pulse   1.01"),s.replace("booth music","booth \\\\server\\share"),
        s.replace("casino_late","casino_day"),s.replace("day       booth","day       none"),
        s.replace("booth   0.98","booth   0.98 abc")] {
        assert!(parse(invalid.as_bytes()).is_none(),"{invalid}");
    }
}
#[test]
fn passthrough_and_reload_across_room_thresholds(){
    let mut r=rig76();r.cfg=parse(LEGACY).unwrap().config;
    for h in 0..24{r.s.hour=h;r.hold(CASINO,20);r.expect(&[])}
    assert_eq!(r.out.starts,[0;N]);
    r.hold(LOBBY,160);r.expect(&[0,9]);
    r.hold(CASINO,160);r.expect(&[0,9]);
    r.hold(CASINO,160);r.expect(&[]);
    r.s.hour=7;r.cfg=parse(PRESET).unwrap().config;
    r.hold(CASINO,305);r.expect(&[6]);
    let base=r.out.gain[6];
    let s=std::str::from_utf8(PRESET).unwrap().replace("latin   0.94","latin   0.47");
    r.cfg=parse(s.as_bytes()).unwrap().config;
    r.hold(CASINO,305);assert!((r.out.gain[6]-base*0.5).abs()<0.000001);
    assert_eq!(r.out.starts[6],1);
    r.cfg=parse(LEGACY).unwrap().config;r.hold(CASINO,305);r.expect(&[]);
    r.finish()
}
#[test]
fn sample_clock_and_six_second_equal_power(){
    for (i,h) in [9,19,0].into_iter().enumerate(){
        let mut r=rig76();r.s.hour=h;r.hold(CASINO,310);
        let [a,b]=r.cfg.pairs[i];r.expect(&[a]);
        for (first,next) in [(a,b),(b,a)]{
            let gain=r.out.gain[first];
            let t=r.out.cursor[first].as_mut().unwrap();
            let delta=match first{
                BOOTH=>122*44100,
                PULSE=>132*44100-6*44100*124/126,
                _=>126*44100,
            };
            t.position+=delta-1;r.hold(CASINO,2);r.expect(&[first]);
            r.out.cursor[first].as_mut().unwrap().position+=1;
            // Poll at the exact start of the fade. Hold the cursor still for
            // the next six seconds to separate scheduling from interpolation.
            r.s.timer+=20;r.s.frame+=1;r.t+=5;r.poll();
            for step in 1..=300{
                r.hold(CASINO,1);
                let x=r.out.gain[first]/gain;
                let y=r.out.gain[next]/gain;
                assert!((x*x+y*y-1.).abs()<0.000002);
                if step==150{assert!((x-y).abs()<0.00001)}
                if step<300{assert!(x>0. && y>0.)}
            }
            r.expect(&[next]);
        }
        if i==2{
            assert_eq!(r.out.speed[PULSE],TRIM);
            r.hold([25.,24.,7.03],320);r.expect(&[PULSE]);
            assert_eq!(r.out.speed[PULSE],1.);
        }
        r.finish()
    }
}
#[test]
fn shift_clock_pause_and_midnight(){
    let mut r=rig76();
    for (h,k) in [(17,6),(18,2),(22,2),(23,3),(0,3),(5,3),(6,6)]{
        r.s.hour=h;r.hold(CASINO,310);r.expect(&[k]);
        let starts=r.out.starts;
        r.s.frame+=1;r.t+=20;r.poll();assert!(r.out.paused);
        r.t+=200_000;r.poll();assert!(r.out.paused);
        r.hold(CASINO,5);r.expect(&[k]);assert_eq!(r.out.starts,starts);
    }
    assert_eq!((r.out.starts[2],r.out.starts[3]),(1,1));
    r.finish()
}
#[test]
fn missing_pair_cue_and_shared_track_do_not_stack(){
    let mut r=rig76();r.s.hour=19;
    let mut on=[true;N];on[BOOTH]=false;r.mix=Mixer::new(on);
    r.hold(CASINO,315);r.expect(&[2]);r.out.cursor[2].as_mut().unwrap().position+=50_000_000;
    r.hold(CASINO,315);r.expect(&[2]);assert_eq!(r.out.starts[2],1);r.finish();
    on[2]=false;r.out.paused=false;r.mix=Mixer::new(on);r.hold(CASINO,315);r.expect(&[6]);r.finish();
    on[6]=false;r.out.paused=false;r.mix=Mixer::new(on);r.hold(CASINO,315);r.expect(&[]);r.finish();
    let mut r=rig76();r.cfg.pairs[0]=[1,1];
    r.hold([22.,14.,7.03],180);r.expect(&[1,9]);
    r.hold(CASINO,320);r.expect(&[1]);assert_eq!(r.out.starts[1],1);
    r.finish()
}
#[test]
fn refused_rate_keeps_the_other_cue_and_gym(){
    let mut r=rig76();
    r.out.fail_trim=true;r.s.hour=0;r.hold(CASINO,306);r.expect(&[3]);
    r.out.cursor[3].as_mut().unwrap().position+=80_000_000;
    r.hold(CASINO,325);r.expect(&[3]);assert_eq!(r.out.starts[PULSE],0);
    r.hold([25.,24.,7.03],320);r.expect(&[PULSE]);assert_eq!(r.out.speed[PULSE],1.);
    r.finish()
}
#[test]
fn floor_74_walkable_envelope(){
    let mut n=0;
    for x in 46*4..=108*4{for d in -8*4..=26*4{
        let p=[x as f32/4.,d as f32/4.,7.03];
        assert_eq!(map::room(p),Some(Room::Casino));assert_eq!(map::dj(p),1.);n+=1;
    }}
    println!("{n} floor samples across the 74 hall at 25 cm intervals");
}
#[test]
fn rotating_worker_and_game_time_budget(){
    let mut r=rig76();r.hold(CASINO,320);
    let start=Instant::now();let before=ALLOCS.load(Relaxed);
    let mut worst=0;
    for batch in 0..500{
        let begin=Instant::now();
        for _ in 0..200{
            r.s.hour=((batch/16)%24) as u32;
            for k in 0..N{if r.out.live[k]{
                let t=r.out.cursor[k].as_mut().unwrap();t.position+=(882.*r.out.speed[k]) as u64
            }}
            r.hold(CASINO,1);
        }
        worst=worst.max(begin.elapsed().as_nanos()/200);
    }
    let ns=start.elapsed().as_nanos()/100_000;
    assert_eq!(before,ALLOCS.load(Relaxed));
    println!("100,000 rotating frames with 4 mocked worker polls. Mean {ns} ns. Slowest batch mean {worst} ns. Zero Rust allocations.");
    assert!(ns<30_000);assert_eq!(r.out.peak,2);r.finish()
}

#[test]
fn release_uses_in_game_music_and_lobby_ambience() {
    let mut r = Rig::new();
    r.cfg = parse(include_bytes!("../LegendarySound76.txt")).unwrap().config;
    assert_eq!(r.cfg.mode, Mode::Game);
    r.hold(CASINO, 305);
    r.expect(&[]);
    r.hold(LOBBY, 305);
    r.expect(&[9]);
    r.finish();
}

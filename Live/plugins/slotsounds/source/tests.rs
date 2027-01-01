//! All output calls are intercepted. No endpoint, hook, game, window or active folder.
use super::{config::*,mixer::*,pods::*,host,mail::Mail,files};
use std::{hint::black_box,time::Instant};

const AT:Point=[55.5,1.05,7.03];
fn sample(t:u64)->Sample{Sample{timer:t as u32,valid:true,point:AT}}
fn world([x,d,z]:Point)->Point{
    [x*0.9396926-d*0.3420201-116.05,3119.125-x*0.3420201-d*0.9396926,z]
}
fn metadata()->[u32;N]{
    let ms=[850,130,700,1500,800,2800,1100,350,35000];
    core::array::from_fn(|k|ms[k/5])
}
struct Fake {
    lengths:[u32;N],keys:[usize;LIMIT],end:[u64;LIMIT],gain:[f32;LIMIT],
    seen:[u32;N],peak:usize,time:u64,paused:bool,failed:bool,stuck:bool,
    wins:Vec<(usize,u32)>,last:[usize;KINDS],all_variants:bool,latest_big:Option<(u64,usize)>
}
impl Fake{
    fn new(lengths:[u32;N])->Self{
        Self{lengths,keys:[N;LIMIT],end:[0;LIMIT],gain:[0.;LIMIT],seen:[0;N],peak:0,time:0,
             paused:false,failed:false,stuck:false,wins:Vec::new(),last:[N;KINDS],
             all_variants:true,latest_big:None}
    }
    fn n(&self)->usize{self.keys.iter().filter(|&&k|k<N).count()}
    fn update(&mut self,m:&mut Mixer,cfg:&Config,s:Sample,t:u64){
        self.time=t;
        m.step(self,s,cfg,t);
        let slots=m.slots();
        let mut used=0;
        for (lane,slot) in slots.iter().enumerate().skip(1){
            if let Some(i)=*slot{
                assert_eq!(used&(1<<i),0);
                used|=1<<i;
                assert!(attenuation(s.point,i,cfg.range)>0.);
            }else{assert_eq!(self.keys[lane],N)}
        }
        if let Some((started,i))=self.latest_big{
            if started==t && cfg.cheer && self.gain[i]>0.018{
                assert_eq!(self.wins.last(),Some(&(slots[i].unwrap(),s.timer)));
            }
        }
        assert!(self.n()<=LIMIT);
    }
    fn check_gain(&self){assert!(self.gain.iter().sum::<f32>()<=0.85001)}
}
impl Output for Fake{
    fn start(&mut self,i:usize,k:usize,g:f32)->bool{
        assert!(!self.paused);
        assert_eq!(self.keys[i],N);
        assert_eq!(i==0,k==BED);
        assert_ne!(self.lengths[k],0);
        if self.failed{return false}
        if k<BED{
            if self.all_variants{assert_ne!(self.last[k/VARIANTS],k)}
            self.last[k/VARIANTS]=k;
        }
        self.keys[i]=k;
        self.gain[i]=g;
        self.check_gain();
        self.seen[k]+=1;
        self.peak=self.peak.max(self.n());
        self.end[i]=self.time+self.lengths[k] as u64;
        if k/VARIANTS==BIG{self.latest_big=Some((self.time,i))}
        true
    }
    fn done(&self,i:usize)->bool{
        assert!(i>0 && self.keys[i]<BED);
        !self.stuck && self.end[i]<=self.time
    }
    fn stop(&mut self,i:usize){
        assert_ne!(self.keys[i],N);
        self.keys[i]=N;
        self.gain[i]=0.;
    }
    fn gain(&mut self,i:usize,g:f32){
        assert!(self.keys[i]<N && (0.0..=1.0).contains(&g));
        self.gain[i]=g;self.check_gain();
    }
    fn suspend(&mut self,p:bool){self.paused=p}
    fn win(&mut self,pod:usize,t:u32){
        let (when,i)=self.latest_big.unwrap();
        assert_eq!(self.time,when);assert_eq!(self.time as u32,t);
        assert!(pod<COUNT && self.gain[i]>0.018);
        assert_eq!(self.keys[i]/5,BIG);
        self.wins.push((pod,t));
    }
}
#[test]fn settings_transaction(){
    let original=core::str::from_utf8(DEFAULTS).unwrap();
    let cfg=parse(DEFAULTS).unwrap();
    assert_eq!(cfg.delay_lo,450);
    assert_eq!(cfg.bed,0.);
    assert_eq!(cfg.delay_hi,1200);
    assert_eq!(cfg.cooldown,75000);
    for (a,b) in [
        ("master 0.72","master NaN"),("master 0.72","master 1.1"),
        ("master 0.72","master -1"),("range_m 22.0","range_m 250"),
        ("interval_min 0.45","interval_min 2.0"),("interval_max 1.20","interval_max 0"),
        ("send_cheer 1","send_cheer 9"),("big_cooldown 75","big_cooldown 3"),
        ("chips 0.50","chips 0.50\nchips 0.51"),("chips 0.50",""),
        ("\nend","\n"),("\nend","\nend\njunk")]{
        assert!(parse(original.replace(a,b).as_bytes()).is_none(),"{a} {b}");
    }
    let next=parse(original.replace("master 0.72","master 0").as_bytes()).unwrap();
    assert_eq!(next.master,0.);
    assert_eq!(parse(format!("\u{feff}{}",original).as_bytes()),Some(cfg));
}
#[test]fn every_pod_and_boundary(){
    for (i,&[x,d]) in PODS.iter().enumerate(){
        let pt=[x,d,FLOOR];
        let p=host::site(world(pt));
        for j in 0..3{assert!((pt[j]-p[j]).abs()<0.001)}
        assert_eq!(room(pt),1.);
        let mut old=2.;
        for j in 0..=150{
            let gain=attenuation([x+0.1*j as f32,d,FLOOR],i,15.);
            assert!(gain<=old);old=gain;
        }
        assert!(old<0.00001);
        assert_eq!(WINS[i].to_str().unwrap(),format!("{{\"pod\":{i},\"x\":{x:?},\"d\":{d:?}}}"));
    }
    for xyz in [[45.999,0.,FLOOR],[108.001,0.,FLOOR],[60.,-8.01,FLOOR],
                [60.,26.01,FLOOR],[60.,0.,FLOOR+1.8],[60.,0.,FLOOR-1.8],
                [f32::NAN,0.,FLOOR],[60.,0.,f32::INFINITY]]{
        assert_eq!(room(xyz),0.);
    }
    assert_eq!(room([46.5,0.,FLOOR]),0.5);
}
fn exercise(lengths:[u32;N]){
    let mut m=Mixer::new(lengths,316);
    let mut cfg=parse(DEFAULTS).unwrap();
    // Exercise the optional ambient bed, disabled by default since Dec 31.
    cfg.bed=0.5;
    let mut out=Fake::new(lengths);
    let mut previous=[N;LIMIT];
    let mut places=[None;LIMIT];
    let mut witnessed=0u32;
    for tick in 0..720000u64{
        let t=tick*10;
        out.update(&mut m,&cfg,sample(t),t);
        for (i,slot) in m.slots().into_iter().enumerate().skip(1){
            if let Some(p)=slot{
                witnessed|=1<<p;
                if out.keys[i]<BED{
                    let group=out.keys[i]/5;
                    if previous[i]!=group{
                        match group{
                            STOP=>assert_eq!(previous[i],SPIN),
                            SMALL|MEDIUM|BIG=>assert!(matches!(previous[i],STOP|TEASE)),
                            TEASE=>assert_eq!(previous[i],STOP),
                            _=>()
                        }
                        if matches!(group,STOP|SMALL|MEDIUM|TEASE|BIG){assert_eq!(places[i],slot)}
                        previous[i]=group;places[i]=slot;
                    }
                }
            }else{previous[i]=N;places[i]=None;}
        }
    }
    assert_eq!(out.seen[BED],1);
    assert!(out.seen.iter().all(|&c|c>0),"{:?}",out.seen);
    assert!(out.wins.len()>15);
    assert!(out.wins.windows(2).all(|w|w[1].1-w[0].1>=cfg.cooldown));
    assert!(witnessed.count_ones()>=9);
    println!("2 h simulated, {} starts, {} pods in earshot, {} cheer notices, max {} voices",
             out.seen.iter().sum::<u32>(),witnessed.count_ones(),out.wins.len(),out.peak);
    m.clear(&mut out);assert_eq!(out.n(),0);assert!(out.paused);
}
#[test]fn two_hours_fake(){exercise(metadata())}
#[test]fn saturated_floor_never_nine(){
    let mut cfg=parse(DEFAULTS).unwrap();
    cfg.delay_lo=300;cfg.delay_hi=300;cfg.master=1.;cfg.effects=1.;cfg.levels=[1.;KINDS];cfg.bed=1.;
    let mut m=Mixer::new([15000;N],37);let mut out=Fake::new([15000;N]);
    for t in (0..120000).step_by(10){out.update(&mut m,&cfg,sample(t),t)}
    assert_eq!(out.peak,8);
    out.update(&mut m,&cfg,Sample::EMPTY,120000);assert_eq!(out.n(),0);
}


#[test]fn pause_resume_and_independent_mutes(){
    let mut cfg=parse(DEFAULTS).unwrap();
    // Exercise the optional ambient bed, disabled by default since Dec 31.
    cfg.bed=0.5;
    let mut out=Fake::new(metadata());
    let mut m=Mixer::new(metadata(),1);
    for t in (0..500).step_by(10){out.update(&mut m,&cfg,sample(t),t)}
    assert!(out.n()>=2 && out.keys[0]==BED);
    let before=out.seen;
    out.update(&mut m,&cfg,sample(490),660);assert!(out.paused);
    out.update(&mut m,&cfg,sample(490),730);assert_eq!(out.seen,before);
    cfg.effects=0.;
    out.update(&mut m,&cfg,sample(740),740);assert!(!out.paused);
    assert_eq!(out.n(),1);assert_eq!(out.keys[0],BED);
    cfg.effects=0.7;cfg.bed=0.;cfg.cheer=false;
    for t in (750..360000).step_by(10){out.update(&mut m,&cfg,sample(t),t)}
    assert_eq!(out.keys[0],N);assert!(out.wins.is_empty());
    assert!(out.seen[25..30].iter().sum::<u32>()>0);
    cfg.master=0.;
    out.update(&mut m,&cfg,sample(360000),360000);assert_eq!(out.n(),0);
    cfg=parse(DEFAULTS).unwrap();
    cfg.bed=0.5;
    out.update(&mut m,&cfg,sample(360010),360010);assert_eq!(out.n(),1);
    out.update(&mut m,&cfg,Sample{point:[0.,0.,7.03],..sample(360020)},360020);
    assert_eq!(out.n(),0);
}
#[test]fn failed_missing_and_stalled_audio(){
    let mut cfg=parse(DEFAULTS).unwrap();
    let mut lengths=metadata();lengths[25..30].fill(0);lengths[BED]=0;
    let mut m=Mixer::new(lengths,612);let mut out=Fake::new(lengths);
    out.failed=true;
    for t in (0..10000).step_by(10){out.update(&mut m,&cfg,sample(t),t)}
    assert_eq!(out.n(),0);
    out.failed=false;
    for t in (10000..610000).step_by(10){out.update(&mut m,&cfg,sample(t),t)}
    assert_eq!(out.seen[BED],0);assert!(out.wins.is_empty());
    assert!(out.seen[0]>0);
    m.clear(&mut out);cfg.delay_lo=6000;cfg.delay_hi=6000;out.stuck=true;
    for t in (610000..614000).step_by(10){out.update(&mut m,&cfg,sample(t),t)}
    assert_eq!(out.n(),0);
}
#[test]fn payload_age_reset_and_overflow(){
    host::reset();let p=Some(world(AT));
    for i in 0..COUNT{
        host::queue_win(1,i,u32::MAX-40);
        assert_eq!(host::publish(1,8,p),Some(WINS[i]));
        assert_eq!(host::publish(1,9,p),None);
    }
    for (session,age,pos) in [(1,181,p),(2,15,p),(1,20,None),(1,99,Some(world([0.,0.,7.03])))]{
        host::queue_win(1,4,100);assert_eq!(host::publish(session,100+age,pos),None);
    }
    host::queue_win(1,7,30);host::reset();
    assert_eq!(host::MAIL.peek(),Some(Sample::EMPTY));
    assert_eq!(host::publish(1,40,p),None);
}
#[test]fn mailbox_never_torn(){
    let m=Mail::NEW;
    std::thread::scope(|scope|{
        let worker=scope.spawn(||{
            for _ in 0..300000{
                if let Some(s)=m.peek(){
                    let n=s.timer as f32;assert_eq!(s.point,[n,n*2.,n*3.]);
                    assert_eq!(s.valid,s.timer!=0);
                }
            }
        });
        for i in 1..150000{
            let n=i as f32;
            m.post(Sample{timer:i,point:[n,n*2.,n*3.],valid:true});
        }
        worker.join().unwrap();
    });
}
#[test]fn script_local_timing(){
    let mut ns=[0.;100];
    host::reset();
    let p=Some(world(AT));
    for (batch,ns) in ns.iter_mut().enumerate(){
        let start=Instant::now();
        for i in 0..10000{
            if i%200==0{host::queue_win(3,(i as usize+batch)%COUNT,i)}
            black_box(host::publish(3,black_box(i),black_box(p)));
            black_box(host::MAIL.peek());
        }
        *ns=start.elapsed().as_nanos()as f64/10000.;
    }
    ns.sort_by(f64::total_cmp);
    println!("1M host snapshots + queue + mailbox read (single thread), arithmetic and atomics only, mean {:.3} us, p99 batch {:.3} us",ns.iter().sum::<f64>()/100000.,ns[98]/1000.);
    assert!(ns[98]<40000.);
}
#[cfg(require_sounds)]
#[test]fn actual_mapping_parse_and_scheduling(){
    let base:Vec<u16>="..\\".encode_utf16().collect();
    let mut settings=[0u8;4096];
    let n=files::read_settings(&base,&mut settings).unwrap();assert_eq!(settings[..n],*DEFAULTS);
    let mut lengths=[0u32;N];
    for (k,length) in lengths.iter_mut().enumerate(){
        let file=files::Mapping::wave(&base,k).expect("missing file");
        let pcm=files::pcm(file.bytes()).expect("PCM16 header");
        let frames=pcm.bytes.len() as u64/(2*pcm.channels as u64);
        *length=(1000*frames).div_ceil(pcm.rate as u64)as u32;
        assert!((1..=if k==BED{300000}else{15000}).contains(length));
        assert!(files::pcm(&file.bytes()[..file.bytes().len()-1]).is_none());
    }
    println!("41 mapped WAVs in milliseconds {lengths:?}");
    exercise(lengths);
}

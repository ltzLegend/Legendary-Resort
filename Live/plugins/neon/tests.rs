use super::*;
use paint::*;
use projection::*;
#[test]
fn settings_atomic(){
    let mut c=DEFAULT;
    parse_config(FILE,&mut c).unwrap();assert_eq!(c,DEFAULT);
    let src=std::str::from_utf8(FILE).unwrap();
    parse_config(src.replace("count=12","count=1").as_bytes(),&mut c).unwrap();
    assert_eq!(c.count,1);
    for bad in ["count=0","count=13","count=2.7","unknown=7","count=2\ncount=5","","count=0000001"]{
        assert!(parse_config(src.replace("count=12",bad).as_bytes(),&mut c).is_err());
        assert_eq!(c.count,1);
    }
}
#[test]
fn wire(){
    for s in STATIONS.iter(){
        for (e,a) in [(r#""spin""#,Action::Spin),(r#""leave""#,Action::Leave),
        (r#""stop","win":2.5e-3"#,Action::Stop(true)),
        (r#""stop","win":0.00,"cells":[[1,2,0],[1,4,6],[7,0,0]]"#,Action::Stop(false)),
        (r#""stop","cells":[["A","B","C","D","E"],[7,0,0,1,1],[1,2,3,4,5],[0,1,2,3,4]],"win":240"#,Action::Stop(true))]{
            let data=format!(r#"{{"e":{},"id":"{}"}}"#,e,std::str::from_utf8(s.id).unwrap());
            let (i,action)=parse_event(data.as_bytes()).unwrap();assert_eq!(STATIONS[i].id,s.id);assert_eq!(action,a);
        }
    }
    for bad in [r#"{"id":"00","e":"spin"}"#,r#"{"id":"01S1","e":"stop","win":1,"win":2}"#,r#"{"id":"01S1","e":"stop","win":02}"#,r#"{"id":"01S1","e":"stop","win":1,"cells":[["A"]]}"#, r#"{"id":"01S1","e":"spin","win":20}"#,r#"{"id":"01S1","e":"stop","win":"7"}"#]{
        assert!(parse_event(bad.as_bytes()).is_none());
    }
}
#[test]
fn nearest_bruteforce(){
    for s in STATIONS.iter(){
        for count in [1,6,12]{
            for delta in [[0.,0.,0.],[3.2,7.3,-1.4],[-9.,12.,0.],[0.,0.,14.],[0.,0.,14.001]]{
                let p=mad(s.center,delta,1.);
                let mut all=STATIONS.iter().enumerate().map(|(i,r)|(i,d2(r.center,p))).filter(|x|x.1<=196.).collect::<Vec<_>>();
                all.sort_by(|a,b|a.1.total_cmp(&b.1));
                all.truncate(count);
                let got=nearest(p,&Config{count,..DEFAULT}).into_iter().filter(|x|x.0!=N).collect::<Vec<_>>();
                assert_eq!(got,all);
            }
        }
    }
}
#[test]
fn timer_and_event_transitions(){
    let a=&STATIONS[0];let c=Config{ambient:false,settle:false,..DEFAULT};
    let mut show=IDLE;
    let start=u32::MAX-150;
    let x=show.frame(a,start,&c);
    show.apply(a,(start)as u64,Action::Spin,&c);
    let spin=show.frame(a,start,&c);assert_eq!(spin.head,x.head);
    let now=start.wrapping_add(180);
    let f=show.frame(a,now,&c);
    assert!(f.spinning);assert!(frac(1.+f.head-x.head)>0.14);
    assert!(!show.frame(a,start.wrapping_add(c.timeout),&c).spinning);
    show.apply(a,(now)as u64,Action::Stop(true),&c);
    assert!(show.frame(a,now,&c).flash>0.99);
    assert_eq!(show.frame(a,now+500,&c).flash,0.);
    assert_eq!(show.frame(a,now+c.win,&c).fade,0.);
    show.apply(a,(now+200)as u64,Action::Leave,&c);
    assert_eq!(show.frame(a,now+200,&c).fade,0.);
    show.apply(a,(now+210)as u64,Action::Stop(false),&c);
    assert_eq!(show.frame(a,now+210,&c).fade,0.);
}
#[test]
fn ambient_and_settling(){
    let mut reels=0;
    for s in &STATIONS{
        let d=&s.drums;
        if d.period==0{continue}
        reels+=1;
        let t=(d.period-d.offset)as u64;
        for dt in [0,d.motion-1,d.motion,d.period-1,d.period]{
            let frame=IDLE.at_time(s,t+dt as u64,&DEFAULT);
            assert_eq!(frame.spinning,dt%d.period<d.motion);
            let next=IDLE.at_time(s,t+dt as u64+1,&DEFAULT);
            assert!(frac(1.+next.head-frame.head)<0.003);
        }
        let mut show=IDLE;
        show.apply(s,t,Action::Spin,&DEFAULT);
        show.apply(s,t+200,Action::Stop(true),&DEFAULT);
        let done=t+420+d.brake as u64;
        let prior=show.at_time(s,done-1,&DEFAULT);
        assert!(prior.spinning&&prior.flash==0.);
        let frame=show.at_time(s,done,&DEFAULT);
        assert!(!frame.spinning&&frame.flash==1.);
    }
    assert_eq!(reels,192);
}
#[test]
fn independent_neighbors(){
    for (i,s) in STATIONS.iter().enumerate(){
        for t in &STATIONS[..i]{
            let a=IDLE.frame(s,0,&DEFAULT);let b=IDLE.frame(t,0,&DEFAULT);
            assert!(a.head!=b.head||s.pace!=t.pace);
        }
    }
}
#[derive(Default)]
struct Tally{lines:usize,halos:usize}
impl Draw for Tally{
    fn line(&mut self,a:[f32;4],b:[f32;4],_:f32,_:u32){assert!(a.iter().chain(&b).all(|x|x.is_finite()));self.lines+=1}
    fn halo(&mut self,p:[f32;4],_:f32,_:f32,_:u32){assert!(p.iter().all(|x|x.is_finite()));self.halos+=1}
}
#[test]
fn project_every_path_and_paint(){
    let mut worst=0.0f32;
    for s in STATIONS.iter(){
        let (c,f)=(s.center,s.front);
        let r=[-f[1],f[0],0.];
        for side in [-1.1,0.0,1.1]{
            let eye=mad(mad(c,f,3.8),r,side);
            let p=|v|{let x=sub(v,eye);let d=-dot(x,f);Some([0.5+0.56*dot(x,r)/d,0.5-x[2]/d])};
            let lens=Lens::from(eye,c,p).unwrap();
            for path in s.paths{
                for &(v,_) in path.samples{
                    let uv=lens.at(v).unwrap();
                    let exact=p(v).unwrap();
                    worst=worst.max((uv[0]-exact[0]).abs()*1920.).max((uv[1]-exact[1]).abs()*1080.);
                }
            }
            let mut tally=Tally::default();
            for action in [Action::Leave,Action::Spin,Action::Stop(true)]{
                let mut show=IDLE;show.apply(s,500,action,&DEFAULT);
                let frame=show.frame(s,655,&DEFAULT);
                let mut empty=Tally::default();
                paint(&mut empty,&lens,s,&frame,&DEFAULT,[0.;4]);
                assert_eq!(empty.lines+empty.halos,0);
                let prev=tally.lines;
                paint(&mut tally,&lens,s,&frame,&DEFAULT,[1.;4]);
                assert!(tally.lines>prev);
            }
            assert!(tally.halos>=6);
        }
    }
    println!("Worst pinhole projection error {worst:.4} px at 1920x1080.");
    assert!(worst<0.1);
}

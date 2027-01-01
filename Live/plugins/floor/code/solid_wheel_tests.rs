#[cfg(test)]
mod wheel_tests{
 use super::*;use crate::news::Wheel;
 fn ring()->&'static [u8]{&resort_games::roulette::WHEEL}
 fn table(state:State,placed:&[(usize,u32)],id:&'static str)->Public{
    let mut p=vec![0;resort_games::roulette::SPOT_COUNT];for &(k,a) in placed{p[k]=a}
    Public{single:false,placed:p,face:Face::Wheel(ring(),None),title:"Roulette",id,state,age:0,limit:(5,500),bet:0,paid:0,stake:0,chip:5,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}
 }
 /// The wheel as its own plugin turns it, in the table's metres.
 fn pocket(c:&Croupier,n:u8,clock:u32)->P3{let a=c.pocket(ring(),n,clock);c.round_it(a,POCKET,0.)}
 #[test]fn the_pockets_are_where_the_wheel_plugin_has_them(){
    // geometry/tables.rs of the wheel: middle, heading and order of 07; number 0 lies along its own +Y at the clock's zero
    let c={let mut c=Croupier::default();c.sit("07",ring(),0.);c};let cloth=Cloth::of("07").unwrap();
    let world=|p:[f32;3]|{let (s,k)=(20f64.to_radians().sin(),20f64.to_radians().cos());let (x,d)=(p[0] as f64,p[1] as f64);(-116.05+k*x-s*d,3119.125-s*x-k*d)};
    let hub_=world(cloth.site(c.hub,0.,0.));assert!((hub_.0+40.570337).abs()<0.002&&(hub_.1-3090.950292).abs()<0.002,"{hub_:?}");
    for (clock,n) in [(0u32,0u8),(937,17),(2500,37),(3749,32)]{
       let k=ring().iter().position(|&x|x==n).unwrap() as f64;let turn=2.792526803+std::f64::consts::TAU*((clock%3750) as f64/3750.-k/38.);
       let want=(hub_.0-turn.sin()*0.257,hub_.1+turn.cos()*0.257);let p=pocket(&c,n,clock);let q=world(cloth.site(p[0],p[1],p[2]));
       assert!((q.0-want.0).hypot(q.1-want.1)<0.002,"{clock} {n}: {q:?} {want:?}");
    }
 }
 #[derive(Default)]struct Log{said:Vec<(f32,String)>,din:Vec<(f32,&'static str)>,worst:Vec<(f32,f32)>,/** how far an arm had to stretch, when; where he stood at the end */long:(f32,f32),stood:(f32,f32),fast:f32,jump:f32,deep:f32,at:f32,lines:Vec<String>}
 /// One round from sitting down to the next bets, with the whole man.
 fn round(bets:&[(usize,u32)],n:u8,rest:u8,wait:f32,hurry:f32,seed:u32)->Log{
    let mut c=Croupier::default();let mut doll=Doll::new();let post=(-0.35,0.98);doll.hips.0=add3(doll.hips.0,[post.0-doll.at.0,post.1-doll.at.1,0.]);doll.at=post;
    let mut p=Puppet::new(doll.bare(),post);let mut log=Log::default();let mut was:Option<[P3;2]>=None;let mut said_spin=None;let mut slide=[0.;3];
    let spin=9000f32;let call=wait;let land=call+spin;let open=land+hurry;let end=open+6000.;let mut t=0f32;let top=0.92;let mut v0=[[0f32;3];2];let mut spun=None;
    hear(&format!("{{\"id\":\"07\",\"n\":{rest},\"ms\":0}}"));
    while t<end{
       let clock=seed+t as u32;let round=t>=call&&t<land;let state=if t<call||t>=open{State::Betting}else if round{State::Revealing{until:0}}else{State::Result{until:0}};
       let v=table(state,if t>=open{&[]}else{bets},"07");let w=Wheel{round,betting:state==State::Betting,number:if t<call{rest}else{n},left:(land-t).max(0.) as u64};
       let mut out=vec![];let s=c.turn(&v,w,1000.+t as f64,clock,2,t>600.,&mut out);
       for q in c.heard(){log.din.push((t,q.0))}
       for l in c.told(){if l.contains("spin"){said_spin=Some(t);let from=l.split("from\":").nth(1).and_then(|s|s.trim_end_matches('}').parse::<f32>().ok());spun=Some((t,from))}log.said.push((t,l))}
       assert!(t<40.||s.is_some(),"he is asked for from the first moment on");
       if let Some(s)=s{
          let to=s.stand.map_or([0.;3],|q|[q.0-post.0,q.1-post.1,0.]);slide=to;doll.slide=slide;
          let k=p.step(&doll.read(),&s,top,0.016);if t>1500.{for q in k.stretch{if q>log.long.0{log.long=(q,t)}}}log.stood=s.stand.unwrap_or_default();doll.turns=Some(k.clone());let d=doll.shape();
          for a in 0..2{
             let tip=Doll::tip(&d,a,s.hands[a].hold.tip);let tip=[tip[0],tip[1],tip[2]-top];let miss=len3(sub3(tip,s.hands[a].at));if t>1500.{log.worst.push((miss,t))}
             if let Some(w)=was{let v1=mul3(sub3(tip,w[a]),1./0.016);let sp=len3(v1);log.fast=log.fast.max(if t>1500.{sp}else{0.});let j=len3(sub3(v1,v0[a]));if t>1500.{if j>log.jump{log.jump=j;log.at=t}}v0[a]=v1}
          }
          was=Some(std::array::from_fn(|a|{let tip=Doll::tip(&d,a,s.hands[a].hold.tip);[tip[0],tip[1],tip[2]-top]}));log.deep=log.deep.max(p.back().lean);
          if (t as u32/16)%16==0||(wait==900.&&(15820.0..16000.).contains(&t)){log.lines.push(format!("{:6.0} L {:6.3} {:6.3} {:6.3} R {:6.3} {:6.3} {:6.3} miss {:4.1} {:4.1} mm stands {:5.2} {:5.2} lean {:4.1} turn {:5.1} {:?} {:?} props {}",t,s.hands[0].at[0],s.hands[0].at[1],s.hands[0].at[2],s.hands[1].at[0],s.hands[1].at[1],s.hands[1].at[2],
             len3(sub3(was.unwrap()[0],s.hands[0].at))*1000.,len3(sub3(was.unwrap()[1],s.hands[1].at))*1000.,s.stand.unwrap().0,s.stand.unwrap().1,p.back().lean,p.back().turn,c.orb,c.mark,out.len()))}
       }
       t+=16.;
    }
    let _=(said_spin,spun,slide);log
 }
 #[test]fn a_whole_round_with_his_own_hands(){
    let bets=[(15+16,5),(51+30,10),(0,25),(7,25),(15+18,5),(15+35,5),(4,10)];
    let l=round(&bets,17,4,9000.,9000.,12345);
    std::fs::write("../build/wheel-round.txt",l.lines.join("\n")).unwrap();
    let kinds:Vec<String>=l.said.iter().map(|q|q.1.split("\"e\":\"").nth(1).unwrap().chars().take_while(|c|c.is_alphabetic()).collect()).collect();
    println!("{:?}",l.said);println!("fast {:.2} m/s, jump {:.2} m/s a picture at {:.0}, lean {:.0}",l.fast,l.jump,l.at,l.deep);
    let mut far:Vec<(f32,f32)>=vec![];for q in &l.worst{if q.0>0.05{if far.last().is_some_and(|f|q.1-f.1<200.){let f=far.last_mut().unwrap();f.0=f.0.max(q.0);f.1=q.1}else{far.push(*q)}}}println!("misses {far:?}");
    assert!(kinds==["open","take","spin","result","open","take"]||kinds==["open","take","spin","result","take","open"],"{kinds:?}");
    let at=|k:&str|l.said.iter().find(|q|q.1.contains(k)).unwrap().0;// he brings the ball from where his hand rests to the rim first (0.44 s), then it leaves his fingers
    assert!((at("spin")-9000.-920.).abs()<40.,"{}",at("spin"));
    // the ball is heard once and comes to rest with the picture; the marker is set down twice, what lost goes into the tray, and each of the three who won gets a stack
    let run:Vec<_>=l.din.iter().filter(|q|q.1.starts_with("ball_run")).collect();assert_eq!(run.len(),1,"{:?}",l.din);let long:f32=run[0].1.split('_').nth(2).unwrap().parse().unwrap();assert!((run[0].0+long-18000.).abs()<40.,"{:?}",run[0]);
    let n=|k:&str|l.din.iter().filter(|q|q.1.starts_with(k)).count();println!("{:?}",l.din);assert_eq!((n("roulette_dolly"),n("chips_take")),(2,1));assert!(n("chips_stack")+n("chips_cut")>=1&&n("chip_tray")>=2);
 }
 /// He is in a hurry: the ball is called before he has it, and the next bets go down before he is through. Nothing is left out,
 /// the ball always has time enough to run, and no hand is torn away.
 #[test]fn hurried_guests_do_not_upset_him(){
    let bets=[(15+16,5),(51+30,10),(0,25),(7,25),(15+18,5),(15+35,5),(4,10)];
    for (wait,hurry,seed) in [(1300.,700.,1u32),(1700.,2500.,900),(2500.,4200.,2100),(5000.,1200.,3300),(900.,6000.,1500),(3300.,3300.,77)]{
       let l=round(&bets,17,31,wait,hurry,seed);let s=|k:&str|l.said.iter().filter(|q|q.1.contains(k)).collect::<Vec<_>>();
       assert_eq!((s("\"spin\"").len(),s("\"result\"").len(),s("\"open\"").len()),(1,1,2),"{:?}",l.said);
       let sp=s("\"spin\"")[0];let left:f32=sp.1.split("\"ms\":").nth(1).unwrap().split(',').next().unwrap().parse().unwrap();assert!(left>=5400.,"{wait} {hurry}: {left}");assert!(sp.1.contains("from"));
       assert!((sp.0+left-wait-9000.).abs()<20.);let t1=s("take");assert!((1..=2).contains(&t1.len())&&t1[0].0<sp.0&&t1.get(1).is_none_or(|q|q.0>sp.0+left),"the ball is never in two places: {:?}",l.said);
       if wait==900.{std::fs::write("../build/wheel-hurry.txt",l.lines.join("\n")).unwrap()}
       let run:Vec<_>=l.din.iter().filter(|q|q.1.starts_with("ball_run")).collect();assert_eq!(run.len(),1);let long:f32=run[0].1.split('_').nth(2).unwrap().parse().unwrap();assert!((run[0].0+long-wait-9000.).abs()<40.,"{wait} {hurry} {:?}",run[0]);
       println!("wait {wait} hurry {hurry}: spun {:.0} ms after the call, took it at {:?}, fast {:.2}, jump {:.2} at {:.0}",sp.0-wait,t1.iter().map(|q|q.0).collect::<Vec<_>>(),l.fast,l.jump,l.at);
    }
 }
 /// Wherever the ball fell, he puts the marker down, pays, brings it back and stands at the wheel with the ball again: at no time
 /// are his hands further apart than his arms are long, and he does not stay bent over the table.
 #[test]fn he_comes_back_to_the_wheel(){
    for (n,bets) in [(36u8,vec![(51+30,10),(0usize,25u32),(15+35,5)]),(1,vec![(0,25)]),(17,vec![(7,25)]),(34,vec![(15+33,10)]),(0,vec![(0,5)]),(37,vec![(15+2,5)])]{for (wait,hurry) in [(9000.,6000.),(5000.,2500.),(3300.,9000.)]{
       let l=round(&bets,n,4,wait,hurry,777+n as u32*311);
       if n==36&&wait==9000.{std::fs::write("../build/wheel-back.txt",l.lines.join("\n")).unwrap()}
       println!("{n} {wait} {hurry}: arm {:.2} at {:.0}, stands {:.2} {:.2}, fast {:.2}, jump {:.2} at {:.0}",l.long.0,l.long.1,l.stood.0,l.stood.1,l.fast,l.jump,l.at);
       assert!(l.long.0<1.23,"{n} {wait} {hurry}: arm stretched {:?}",l.long);
       assert!((l.stood.0-BY_WHEEL.0).hypot(l.stood.1-BY_WHEEL.1)<0.06,"{n}: he stands at {:?}",l.stood);
       assert_eq!(l.din.iter().filter(|q|q.1=="roulette_dolly").count(),2);
    }}
 }
}

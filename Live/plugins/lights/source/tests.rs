use super::*;
include!("probes.rs");

fn preset()->Config{
    let mut c=EMPTY;
    parse_config(DEFAULTS,&mut c).unwrap();
    c
}
fn world(p:Pt)->Pt{at(p[0],p[1],p[2]-2.)}
fn power(r:&Packed)->f32{f32::from_bits(r[6] as u32)}
fn frame(c:&Config,p:Pt,t:f32)->Vec<Packed>{
    let mut a=Vec::new();
    let (n,_)=LightPass::default().frame(c,world(p),t,0,true,||Some(4321),|row|a.push(row));
    assert_eq!(n,a.len());
    assert!(n+3<=52);
    a
}
fn field(r:&[Packed],site:Pt)->f32{
    // Relative comparison only. This estimate has no shadow, tone map or exposure.
    r.iter().map(|r|{
        let d2=dist2(world(site),xyz(r[0],r[1]));
        let radius=f32::from_bits(r[5] as u32);
        power(r)*(1.-d2/(radius*radius)).max(0.).powi(2)/(1.+d2)
    }).sum()
}
#[test]
fn all_41q_cameras(){
    let c=preset();
    for t in [0.,0.5,1.]{
        let mut min=[100_f32;6];
        for (id,k,p,b) in SHOTS {
            let a=frame(&c,p,t);
            let upper=p[2]>12.;
            assert!(if upper{a.len()>=26}else{a.len()==49},"{id} at {p:?} got {}",a.len());
            let zone=if upper{2}else{0}+usize::from(k>2);
            min[zone]=min[zone].min(field(&a,b));
            min[4]=min[4].min(field(&a,[p[0],p[1],if upper{13.25}else{8.25}]));
            if k>2{
                let idx=(if upper{VIP}else{TABLE}).find(|&i| &IDS[i][6..]==id.as_bytes()).unwrap();
                let expected=fixture(&c,idx,t);
                assert!(a.contains(&cells(&expected,1.)));
                let off=if id=="04" {0.45}else{0.01}; assert!((local_x(expected.p)-b[0]).abs()<off && (local_d(expected.p)-b[1]).abs()<off,"{id}"); // the craps lamp hangs over the shooter's end of the felt
                assert!((expected.p[2]-b[2])>1.3); // 43: 0.5 m lower than 42, still 2.4 m above the floor
            }
        }
        for (id,p) in CHAIRS{
            let r=frame(&c,p,t);let e=field(&r,p);
            assert!(e>0.25,"{id} {e} {p:?}");
            min[5]=min[5].min(e);
        }
        println!("blend {t} minima [slots, tables, upper slots, upper tables, faces, chairs] {min:?}");
        assert!(min.iter().all(|v|*v>0.15));
    }
}
#[test]
fn counters_and_lobby(){
    let c=preset();
    for t in [0.,1.]{
        for d in [12.18,14.,15.82]{
            let a=frame(&c,[103.56,d,8.65],t);
            assert!(field(&a,[105.658,d,8.60])>0.6);
            for i in CASH {assert!(a.contains(&cells(&fixture(&c,i,t),1.)))}
        }
        for x in [-1.48,1.48]{
            let a=frame(&c,[x,13.7,8.64],t);
            assert!(field(&a,[x,10.65,8.6])>0.7);
            for i in DESK {assert!(a.contains(&cells(&fixture(&c,i,t),1.)))}
        }
    }
}
#[test]
fn clock_transitions_and_glitches(){
    let c=preset();
    for (h,m,t) in [(5,0,1.),(5,30,0.5),(6,0,0.),(18,0,0.),(18,30,0.5),(19,0,1.)]{
        assert_eq!(dusk(h,m),t)
    }
    let eye=world([71.,6.,8.74]);let mut pass=LightPass::default();
    for k in 0..10{
        let mut a=Vec::new();
        pass.frame(&c,eye,if k==0{1.}else{0.},0,k==0,||None,|r|a.push(r));
        assert_eq!(a.len(),49);
        assert!(a.contains(&cells(&fixture(&c,TABLE.start,1.),1.)));
        let mut l=fixture(&c,AISLE.start,1.);l.rgb=alive(l.rgb,l.p,0);assert!(a.contains(&cells(&l,1.)));
    }
    for v in [f32::NAN,f32::INFINITY,9000.]{
        assert_eq!(pass.frame(&c,[v,3000.,8.],0.,0,true,||None,|_|panic!()).0,0)
    }
}
#[test]
fn every_fixture_tunable(){
    let c=preset();
    let text=std::str::from_utf8(DEFAULTS).unwrap();
    let win=format!("\u{feff}{}",text.replace('\n',"\r\n"));
    parse_config(win.as_bytes(),&mut EMPTY.clone()).unwrap();
    let edit=text.lines().find(|l|l.starts_with("Table-09")).unwrap();
    for row in ["","# missing","Table-09 0 2 8 255 200 2 1 1","Table-09 1 2 NaN 255 1 2 1 4 1","Table-09 1 2 8 255 200 256 1 4 1","Table-09 1 2 8 255 200 1 1 4 -1","Table-09 1 2 8 255 200 1 1 4 5 6","Table-01 1 2 8 255 200 1 1 4 5","Table-09 1 2 8 255 200 1 0 4 1"]{
        assert!(parse_config(text.replace(edit,row).as_bytes(),&mut EMPTY.clone()).is_err())
    }
    let mut alt=c;
    parse_config(text.replace(edit,"Table-09 71 6 10 42 64 88 7 0 8.7 # tune").as_bytes(),&mut alt).unwrap();
    let day=frame(&alt,[72.,8.,9.],0.);
    let night=frame(&alt,[72.,8.,9.],1.);
    assert_eq!(day.len(),49);
    assert!(night.contains(&cells(&Light{p:world([71.,6.,10.]),rgb:[42,64,88],range:7.,power:8.7,far:128.},1.)));
}
#[test]
fn sweeps(){
    let c=preset();
    let mut peak=0;
    for t in [0.,0.5,1.]{
        for z in [3.8,7.4,8.8,9.6,11.2,12.8,15.0,30.]{
            for x in (-35..=131).step_by(2){
                for d in (-40..=160).step_by(3){
                    let r=frame(&c,[x as f32,d as f32,z],t);
                    peak=peak.max(r.len());
                    for a in &r{
                        assert!(power(a)>0. && power(a)<=400000.);          // the hall by day, seen from the drive (blaze)
                        assert!(xyz(a[0],a[1]).iter().all(|v|v.is_finite()))
                    }
                }
            }
        }
    }
    assert_eq!(peak,49);
    for i in 0..1060 {
        let x=i as f32*0.10;
        assert!(field(&frame(&c,[x,14.,8.9],0.),[x,14.,8.5])>0.08,"gallery gap at {x}");
    }
}


#[test]
fn the_hall_burns_for_the_drive_by_day_and_calms_down_with_the_exposure(){
    let mut c=EMPTY;parse_config(DEFAULTS,&mut c).unwrap();
    let lamp=fixture(&c,HALL.start+1,0.).power;
    // the strongest lamp of the hall that is sent
    let run=|pass:&mut LightPass,eye:Pt,t:f32|{let mut a=std::vec::Vec::new();pass.frame(&c,world(eye),t,0,true,||None,|r|a.push(r));a.len()};
    assert!(lamp>0.);
    assert!((blaze(1.)-399.3).abs()<1.&&blaze(0.)==1.);
    let mut pass=LightPass::default();
    assert!(run(&mut pass,[2.6,-33.,4.6],0.)>8);assert_eq!(pass.glow,Some(1.));
    // through the doors: the lamps come down within 0.8 s
    let mut last=1.;
    for k in 1..=60{pass.clock=k*16;run(&mut pass,[0.,-12.,5.],0.);let g=pass.glow.unwrap();assert!(g<=last);last=g}
    assert_eq!(last,0.);
    for k in 61..=140{pass.clock=k*16;run(&mut pass,[0.,-30.,5.],0.);}
    assert_eq!(pass.glow,Some(1.));
    // a pass that starts indoors never burns
    let mut p2=LightPass::default();run(&mut p2,[0.,-12.,5.],0.);assert_eq!(p2.glow,Some(0.));
}

#[test]
fn the_street_side_has_its_lamps_and_the_pools_keep_theirs(){
    let c=preset();
    let names=|p:Pt,t:f32|{let r=frame(&c,p,t);(0..COUNT).filter(|&i|{let f=cells(&fixture(&c,i,t),1.);r.iter().any(|q|q[0]==f[0]&&q[1]==f[1])}).map(|i|String::from_utf8_lossy(IDS[i]).into_owned()).collect::<Vec<_>>()};
    // on the lawn between the two gate signs, at the casino's foot, in the palm garden, before the canopy
    for (p,want) in [([-66.,-98.,5.],vec!["Arrival-01","Arrival-02","Arrival-03","Arrival-04"]),
                     ([60.,-20.,4.6],vec!["Arrival-06","Arrival-07","Arrival-08","Arrival-09"]),
                     ([66.,-54.,4.8],vec!["Arrival-15","Arrival-16","Arrival-17"]),
                     ([0.,-62.,5.],vec!["Arrival-40","Street-10"]),
                     ([4.,-46.,4.6],vec!["Arrival-40","Street-08","Street-09","Street-10","Street-11","Street-12"]),
                     ([-60.,-2.,6.],vec!["Arrival-25","Arrival-26","Arrival-27"])]{
        let have=names(p,1.);println!("{p:?} {} {have:?}",have.len());
        for w in want{assert!(have.iter().any(|h|h==w),"{w} is dark at {p:?}")}
    }
    // by the pools, on the deck, up on the terrace: none of them
    for p in [[20.,60.,6.],[60.,40.,6.],[90.,90.,6.],[-54.8,100.,28.4],[0.,120.,20.]]{
        let have=names(p,1.);assert!(!have.iter().any(|h|h.starts_with("Arrival")),"{have:?}");
        assert!(have.iter().any(|h|h.starts_with("Grounds"))||p[0]< -50.,"{p:?} {have:?}");
    }
    // by day they are off
    assert!(!names([-66.,-98.,5.],0.).iter().any(|h|h.starts_with("Arrival")));
    // no lamp jumps while driving in from the road: 0.25 m steps, the change of any lamp stays small
    let mut last:std::collections::HashMap<[u64;2],f32>=Default::default();let mut worst=0f32;
    for k in 0..900{
        let s=k as f32/900.;let p=[-66.+70.*s,-110.+70.*s,4.8];
        let now:std::collections::HashMap<[u64;2],f32>=frame(&c,p,1.).iter().map(|r|([r[0],r[1]],power(r))).collect();
        if k>0{for (q,v) in now.iter().chain(last.iter()){let (a,b)=(now.get(q).copied().unwrap_or(0.),last.get(q).copied().unwrap_or(0.));let _=v;worst=worst.max((a-b).abs())}}
        last=now;
    }
    let top=(0..COUNT).map(|i|fixture(&c,i,1.).power).fold(0f32,f32::max);println!("largest step of one lamp {worst} of {top}");assert!(worst/top<0.012);
}
#[test]
fn party_lamps_drift_and_warm_ones_stay(){
    let p=[-116.,3119.,10.];
    for c in [[255,219,173],[255,150,58],[255,255,255]]{for t in (0..60_000).step_by(700){assert_eq!(alive(c,p,t),c)}}
    for c in [[112u8,24,255],[255,22,160]]{
        let mut last=alive(c,p,0);let mut seen=std::collections::HashSet::new();
        for t in (0..52_000).step_by(16){let n=alive(c,p,t);for k in 0..3{assert!(n[k].abs_diff(last[k])<3)}last=n;seen.insert(n);}
        assert!(seen.len()>60);
    }
}

#[test]
fn a_lamp_may_change_its_colour_after_dark(){
    let text=core::str::from_utf8(DEFAULTS).unwrap();
    let row=text.lines().find(|l|l.starts_with("Table-09")).unwrap();
    let with=|end:&str|text.replace(row,&format!("Table-09 71 6 10 42 64 88 7 10 20{end}"));
    let mut c=EMPTY;parse_config(with(" 200 10 255").as_bytes(),&mut c).unwrap();
    let i=IDS.iter().position(|a|*a==b"Table-09").unwrap();
    assert_eq!((fixture(&c,i,0.).rgb,fixture(&c,i,1.).rgb),([42,64,88],[200,10,255]));
    assert_eq!((fixture(&c,i,0.).power,fixture(&c,i,1.).power),(10.,20.));
    parse_config(with("").as_bytes(),&mut c).unwrap();
    assert_eq!(fixture(&c,i,1.).rgb,[42,64,88]);
    for bad in [" 1"," 1 2"," 1 2 3 4"," 1 2 256"," 1 2 .5x"," 1 2 2.5"]{assert!(parse_config(with(bad).as_bytes(),&mut EMPTY.clone()).is_err(),"{bad}")}
}
#[test]
fn the_exposure_goes_with_him_through_the_glass_fronts(){
    let him=|x,d,z|Some(world([x,d,z]));
    // the boutique: he stands before the hoodies, the camera hangs before the glass front
    for t in [0.,1.]{assert_eq!(mood_room(world([-53.46,113.80,5.57]),him(-55.6,114.2,5.5),t),(1.,0.,t));}
    assert_eq!(mood_room(world([-53.46,113.80,5.57]),None,1.).0,0.);
    // on the deck, and when his picture is taken from far away, nothing changes
    assert_eq!(mood_room(world([-46.,113.,6.]),him(-48.,113.5,5.5),1.).0,0.);
    assert_eq!(mood_room(world([-40.,113.,9.]),him(-55.6,114.2,5.5),1.).0,0.);
    // HEADLINER, day and night
    for t in [0.,1.]{assert_eq!(mood_room(world([-56.,79.,6.]),None,t),(1.,0.,t));}
    // the barber: a room at night, by day his window is full of daylight; before his door it is the street's exposure
    assert_eq!(mood_room(world([-53.2,145.2,6.4]),None,1.),(1.,0.,1.));assert_eq!(mood_room(world([-53.2,145.2,6.4]),None,0.).0,0.);
    assert_eq!(mood_room(world([-56.,142.,6.4]),None,1.).0,0.);assert_eq!(mood_room(world([-56.,142.6,6.4]),him(-56.,146.,5.5),1.).0,1.);
    // no window: the club and the vault keep the night
    assert_eq!(mood_room(world([-60.,100.,6.]),None,0.),(1.,1.,1.));assert_eq!(mood_room(world([55.6,12.7,6.]),None,0.),(1.,1.,1.));
    assert_eq!(mood_room(world([76.,-4.,6.]),None,0.),(1.,1.,1.));
    // the lobby by day from outside: the lamps burn for the daylight there, so the exposure stays with the camera
    assert_eq!(mood_room(world([2.6,-44.,4.6]),him(2.6,-42.,3.3),0.).0,0.);
    // under the roof of the drive a little of it by day, nothing at night
    assert_eq!(mood_room(world([2.6,-33.,4.6]),him(2.6,-31.,3.3),0.).0,1.);assert_eq!(mood_room(world([2.6,-33.,4.6]),him(2.6,-31.,3.3),1.).0,0.);
    // the casino floor over the vault is as before
    let f=mood_room(world([60.,5.,9.]),None,0.);assert!(f.0>0.9&&f.1>0.9&&f.2==0.,"{f:?}");
}
/// By day the gym and the drive get a part of the exposure, all others and every place at night all of it, and it never jumps on the way.
#[test]
fn every_room_gets_its_share_by_day(){
    let at=|p:[f32;3],t:f32|(mood_share(world(p),t)*100.).round() as i32;
    for (p,day) in [([26.2,29.4,8.7],75),([22.0,25.0,8.7],75),([30.6,24.4,8.9],75),([18.9,32.4,8.7],75),([25.2,23.,8.7],75),([25.2,17.7,8.7],100),([25.2,16.0,8.7],100),([24.,6.,8.7],100),([0.,14.,8.7],100),([60.,5.,8.7],100),([0.3,-12.,4.2],100),([0.3,-33.,4.0],45),
      ([-62.,96.,28.4],100),([-61.6,92.,25.3],100),([-66.2,100.,25.3],100),([-57.,79.,6.],100),([-59.,121.,6.],100)]{
        assert_eq!((at(p,0.),at(p,1.),at(p,0.5)),(day,100,100),"{p:?}");
        let mut last=at(p,0.);for k in 1..=100{let a=at(p,k as f32/100.);assert!((0..=7).contains(&(a-last)),"{p:?} at {k}: {last} {a}");last=a}
    }
    // from the hall by the lobby into the gym, and from the street through the doors
    for (a,b) in [([25.2,16.,8.7],[25.2,27.,8.7]),([0.3,-46.,4.0],[0.3,-8.,4.2])]{let mut last=at(a,0.);
        for k in 1..=400{let u=k as f32/400.;let v=at([a[0]+(b[0]-a[0])*u,a[1]+(b[1]-a[1])*u,a[2]+(b[2]-a[2])*u],0.);assert!((v-last).abs()<=9,"{a:?} {u}: {last} {v}");last=v}}
}
#[test]
fn the_vault_has_the_same_lamps_all_day(){
    let mut c=EMPTY;parse_config(DEFAULTS,&mut c).unwrap();
    let run=|t:f32|{let mut a=std::vec::Vec::new();LightPass::default().frame(&c,world([60.,12.,6.]),t,0,true,||None,|r|a.push(r));a};
    assert_eq!(run(0.),run(1.));
}

#[test]
fn onyx_comparison(){
 let mut c=EMPTY;parse_config(include_bytes!("../LegendaryLights41.txt"),&mut c).unwrap();
 let mut records=Vec::new();
 for p in [[-37.,191.36,4.02],[-32.,190.7,3.73],[-34.12,194.5,6.24],[-18.,190.5,5.5],[-65.15,97.12,25.06],[-65.825,95.3,25.13],[-65.825,97.68,25.13],[-65.63,94.19,25.13],[86.6,-6.22,8.78],[81.5,0.66,8.3],[76.48,0.59,8.3],[0.25,49.,6.53],[-4.1,48.3,7.0],[-16.4,222.1,5.95],[-64.34,101.58,28.4],[2.,-30.,3.86],[-23.,198.,5.9],[0.,-3.,5.],[56.,2.,8.],[100.,5.,9.],[82.,1.,15.],[52.,53.,8.],[-49.,74.,6.],[74.,-3.,5.6],[-14.,224.,5.95]] {
    for t in [0.,0.5,1.]{
      let a=frame(&c,p,t);
      records.push(a);
    }
 }
 std::fs::write("frames.json",format!("{:?}",records)).unwrap();
}
#[test]
fn onyx_local_limits(){
 let mut cfg=EMPTY;
 parse_config(include_bytes!("../LegendaryLights41.txt"),&mut cfg).unwrap();
 for ix in -13..=7{
  for id in 0..=48{
   let p=[ix as f32*4.,168.+id as f32,4.25];
   for t in [0.,0.15,0.55,1.]{
       let rows=frame(&cfg,p,t);
       assert!(rows.len()<=49);
       assert!(rows.iter().all(|r|power(r).is_finite()));
   }
  }
 }
}#[test]
fn the_lawns_are_lit_at_night(){
    // with weight 0 none of them ever got a place among the thirty (seen in the game on 27 December 2026)
    let mut c=EMPTY;parse_config(DEFAULTS,&mut c).unwrap();
    for (eye,near) in [([26.,100.,8.2],[22.,91.]),([-43.,152.,6.6],[-49.,153.5]),([-14.,78.,6.2],[-4.,84.]),([-33.,172.,6.2],[-31.,176.])]{
        let a=frame(&c,eye,1.);assert!(a.iter().any(|r|{let p=[f32::from_bits(r[0] as u32),f32::from_bits((r[0]>>32) as u32),0.];(local_x(p)-near[0]).abs()<0.2&&(local_d(p)-near[1]).abs()<0.2&&power(r)>5000.}),"{eye:?}");
        assert!(!frame(&c,eye,0.).iter().any(|r|{let p=[f32::from_bits(r[0] as u32),f32::from_bits((r[0]>>32) as u32),0.];(local_x(p)-near[0]).abs()<0.2&&(local_d(p)-near[1]).abs()<0.2}));
    }
}

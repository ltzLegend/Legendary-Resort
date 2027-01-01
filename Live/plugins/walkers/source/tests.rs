#[test]fn geometry_and_basis(){
 assert_eq!(PODS.len(),21);assert_eq!(AVOID.len(),413);
 for i in 0..N{
    let r=lane(i);
    for (j,&a) in r.iter().enumerate(){
        let b=r[next(i,j)];
        assert!(clear(a,b)&&clear(b,a));assert!((P::site(a.w(ROOT))-a).len()<0.0003);
        for &(p,d) in AVOID{assert!(segment2(a,b,p)>sq(d+0.025))}
        let v=(b-a).unit();
        let yaw=v.yaw();let host_x=C*v.0-S*v.1;let host_y=-S*v.0-C*v.1;
        assert!((yaw.sin()+host_x).abs()<0.004&&(yaw.cos()-host_y).abs()<0.004)
    }
 }
}
#[test]fn steer_and_stand(){
 let mut scene=Scene::default();
 let (a,b)=(P(83.6,13.4),P(87.6,13.4));
 let fresh=scene.steer(0,a,b,P(91.,12.6),|_|true).unwrap();
 let shifted=scene.steer(0,a,b,P(85.3,13.4),|_|true).unwrap();
 assert_ne!(fresh,shifted);
 scene.cast[6].stage=Step::Walking;scene.cast[6].pos=P(85.3,13.4);
 let near=scene.steer(0,a,b,P(90.,13.),|_|true).unwrap();
 assert_ne!(fresh,near);
 assert!(scene.steer(0,a,b,P(90.,13.),|_|false).is_none());
 assert!(!clear(P(61.,14.),P(69.,14.)));
 assert!(!clear(P(70.,13.),P(72.,7.8)));
 assert!(!clear(P(40.,14.),P(42.,13.0)));
}
#[test]fn hot_reload_rejects_partial_or_invalid(){
 let mut c=opts();let original=c;
 let s=std::str::from_utf8(DEFAULTS).unwrap();
 for invalid in ["",s.replace("staff_pace 1.11","staff_pace 1.88").as_str(),s.replace("tray_choice 1","tray_choice 3.7").as_str(),s.replace("diagnostics 0","diagnostics NaN").as_str()]{
   assert!(parse_config(invalid.as_bytes(),&mut c).is_err());assert_eq!(c,original)
 }
 parse_config(s.replace("cheers 1","cheers 0").as_bytes(),&mut c).unwrap();assert_eq!(c.cheers,0)
}
#[test]fn callback_bounds_and_all_pods(){
 for (i,p) in PODS.iter().enumerate(){
   let data=format!("{{\"pod\":{},\"x\":{:.4},\"d\":{:.4}}}",i,p.0,p.1);
   assert_eq!(pod_from(data.as_bytes()),Some(i))
 }
 for x in [r#"{"pod":0,"x":50.9,"d":-3.3}"#,r#"{"pod":3.5,"x":50.9,"d":-3.55}"#,r#"{"pod":21,"x":50.9,"d":-3.55}"#,"","x"]{
   assert_eq!(pod_from(x.as_bytes()),None)
 }
}
fn signal(){
 let payload=c"{\"pod\":19,\"x\":65.4000,\"d\":14.0000}";
 winner(core::ptr::null(),payload.as_ptr(),core::ptr::null_mut());
}
#[test]fn arrival_limit_disablement_and_unload(){
 let _g=reset();let mut s=Scene::default();let mut c=opts();
 host().screen=true;play(&mut s,&c,145);assert_eq!(host().creations,0);
 host().screen=false;host().permit=false;play(&mut s,&c,185);assert_eq!(host().creations,0);
 host().permit=true;play(&mut s,&c,300);
 let n=s.cast.iter().filter(|x|x.visible()).count();
 println!("Visible at approach {}. Stock objects {}",n,host().trays);
 assert_eq!(n,8);assert_eq!(host().trays,2);
 for j in 0..2{assert!(linked(&s.cast[j]))}
 host().screen=true;c.enabled=0;play(&mut s,&c,14);assert!(host().drops<10);
 play(&mut s,&c,94);assert!(s.empty());assert_eq!(host().drops,10);
 host().screen=false;c.enabled=1;play(&mut s,&c,270);
 assert_eq!(s.cast.iter().filter(|x|x.visible()).count(),8);
 unload();let h=host();assert_eq!(h.requested,0);assert_eq!(h.bad,0);
 assert!(h.ents.iter().all(|a|!a.id.valid()));
}
#[test]fn hidden_if_camera_turns_or_tray_refused(){
 let _g=reset();let mut s=Scene::default();let c=opts();
 host().nav=false;play(&mut s,&c,80);assert!(host().creations>0);assert_eq!(host().reveals,0);
 host().screen=true;host().nav=true;play(&mut s,&c,450);assert_eq!(host().reveals,0);
 host().broken_link=true;host().screen=false;play(&mut s,&c,270);
 for j in 0..2{assert!(!s.cast[j].visible())}
 unload();assert_eq!(host().requested,0)
}
#[test]fn never_reclaim_recycled_handles(){
 let _g=reset();let mut scene=Scene::default();let c=opts();
 play(&mut scene,&c,180);
 let id=scene.cast[0].id;assert!(id.valid());
 host().ents[(id.0-1) as usize].key=0x12345;
 host().player=P(140.,11.);
 play(&mut scene,&c,200);unload();
 let h=host();assert_eq!(h.bad,0);assert_eq!(h.requested,0);
 assert_eq!(h.ents.iter().filter(|e|e.id.valid()).count(),1);assert_eq!(h.ents[(id.0-1) as usize].key,0x12345);
}
#[test]fn big_win_uses_two_existing_guests_only(){
 let _g=reset();let mut sc=Scene::default();let c=opts();host().now=u32::MAX-4800;
 play(&mut sc,&c,180);
 let before=host().creations;
 signal();play(&mut sc,&c,60);assert_eq!(host().cheers,2);
 signal();play(&mut sc,&c,215);assert_eq!(host().cheers,2);assert_eq!(before,host().creations);
 assert!(sc.cast.iter().all(|w|w.watch.is_none()&&!w.reacting));
 signal();advance(1900);play(&mut sc,&c,60);assert_eq!(host().cheers,2);
 let mut muted=c;muted.cheers=0;signal();play(&mut sc,&muted,50);assert_eq!(host().cheers,2);
 unload()
}
#[test]fn host_cost_and_simulation(){
 let _g=reset();let mut sc=Scene::default();let mut c=opts();c.near_m=50.;
 host().player=P(60.,18.2);
 let mut elapsed_ns=Vec::new();let mut total=0;let mut peak=0;
 let mut min_sep=10.0f32;let mut walked=[0f32;N];let mut reached=[[false;32];N];let mut count=0;
 for step in 0..18000{
    advance(17);
    if step%1250==500{signal()}
    let i=sc.cursor;
    let old=sc.cast[i];
    let start=Instant::now();
    tick(&mut sc,&c,observe().unwrap());
    let ns=start.elapsed().as_nanos();
    elapsed_ns.push(ns);total+=ns;
    let now=sc.cast[i];
    if old.visible()&&now.visible(){
      walked[i]+=(now.pos-old.pos).len();
      reached[i][now.mark]=true;
    }
    let h=host();
    let n=h.ents.iter().filter(|e|e.id.valid()&&!e.is_object).count();
    let t=h.ents.iter().filter(|e|e.id.valid()&&e.is_object).count();
    for (j,person) in h.ents.iter().enumerate(){
        if person.id.valid()&&person.shown&&!person.is_object{
            let a=P::site(person.where_);
            assert!(clear(a,a), "off path {:?}", a);
            for other in h.ents[j+1..].iter().filter(|e|e.id.valid()&&e.shown&&!e.is_object){
                min_sep=min_sep.min((P::site(other.where_)-a).len());
            }
        }
    }
    count+=n;peak=peak.max(n);
    assert!(n<=8&&t<=2);
 }
 elapsed_ns.sort_unstable();
 let n=elapsed_ns.len();
 let mean=total/n as u128;
 println!("18,000 turns at 17 ms. Mean {} ns, median {} ns, p99 {} ns, max {} ns including mocked calls.",mean,elapsed_ns[n/2],elapsed_ns[n*99/100],elapsed_ns[n-1]);
 println!("Peak {}, mean {:.2} bodies. SDK mock calls total {}",peak,count as f32/n as f32,host().calls);
 println!("Walk metres {:?}",walked);
 println!("Distinct target marks {:?}",reached.map(|row|row.iter().filter(|v|**v).count()));
 println!("Spawn attempts {}. Closest walkers {:.3} m.",host().creations,min_sep);
 assert!(min_sep>0.56);
 assert_eq!(peak,8);assert!(walked.iter().all(|m|*m>200.));
 for (i,row) in reached.iter().enumerate(){assert!(row[..lane(i).len()].iter().all(|ok|*ok));}
 assert!(elapsed_ns[n*99/100]<200_000);
 unload();assert!(host().ents.iter().all(|a|!a.id.valid()))
}
#[test]fn complete_round_trips(){
 let _g=reset();let mut sc=Scene::default();let mut c=opts();c.near_m=50.;c.staff=0;
 host().player=P(60.,18.2);
 let mut extremes=[(111f32,0f32);4];
 for _ in 0..16800{
    play(&mut sc,&c,1);
    for j in 4..N{if sc.cast[j].visible(){let p=sc.cast[j].pos;let q=&mut extremes[j-4];q.0=q.0.min(p.0);q.1=q.1.max(p.0);}}
 }
 println!("round trips {:?} spawns {}",extremes,host().creations);
 assert!(host().creations<=8);assert!(extremes.iter().all(|e|e.0<9.2&&e.1>71.));
 unload()
}
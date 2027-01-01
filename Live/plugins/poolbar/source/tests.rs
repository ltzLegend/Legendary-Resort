use super::*;
fn config()->Config{let mut c=EMPTY;parse_config(DEFAULTS,&mut c).unwrap();c}
fn close(a:V,b:V){assert!(d2(a,b)<0.000002,"{a:?} vs {b:?}")}
#[test]fn bad_edits_are_atomic(){
    let c=config();
    let text=std::str::from_utf8(DEFAULTS).unwrap();
    let mut live=c;
    for bad in ["night_style nan","night_style -1","night_style 0","night_style 2.3","night_style 2 extra",
        "night_style 4","night_style 2\nnight_style 2","unknown 2",""]{
        let edit=text.replace("enabled 1","enabled 0").replace("night_style 2",bad);
        assert!(parse_config(edit.as_bytes(),&mut live).is_err());
        assert_eq!(live,c)
    }
    for invalid in [vec![],DEFAULTS[..100].to_vec(),DEFAULTS.iter().copied().chain([0]).collect::<Vec<u8>>(),
        text.replace("night_start 19","night_start 7").into_bytes()]{
        assert!(parse_config(&invalid,&mut live).is_err());
        assert_eq!(live,c)
    }
}
#[test]fn windows_live_edit(){
    let mut c=config();
    let text=format!("\u{feff}{}",std::str::from_utf8(DEFAULTS).unwrap().replace("\n","\r\n")
        .replace("day_gain 0.42","day_gain 0.51").replace("music 1","music 0"));
    parse_config(text.as_bytes(),&mut c).unwrap();
    assert_eq!(c.day_gain,0.51);assert_eq!(c.music,0);
    assert!(c.night(6)&&!c.night(7)&&!c.night(18)&&c.night(19));
}
#[test]fn exhaustive_cap_and_rotation(){
    let mut c=config();
    for dark in [false,true]{for dance in 0..=4{for wet in 0..=2{for rot in 0..8{
        c.day_dancers=dance;c.night_dancers=dance;c.pool_standing=wet;c.seat_rotation=rot;
        let mut used=[0;8];
        for v in 0..8{
            let on=|i:usize|active(i,&c,dark,v);
            let expected=(14+dance+wet).min(17)as usize;   // the DJ and his desk stand at the stage now
            assert_eq!((1..N).filter(|&i|on(i)).count(),expected);
            assert!((WET..TOP).all(on)&&on(HOST)&&!on(DJ));
            for j in 0..8{used[j]+=on(TOP+j)as u32}
        }
        assert!(used[0]>=5&&used.iter().all(|&n|n==used[0]));
    }}}}
}
#[test]fn arrival_and_exit_use_separate_thresholds(){
    let mut s=Scene::new();
    for (distance,enabled,dark,inside) in [(79.,true,false,false),(78.,true,false,true),(99.,true,true,true),
        (100.,true,true,true),(100.001,true,true,false),(84.,true,true,false),(30.,true,true,true),(10.,false,true,false)]{
        s.shift(distance*distance,enabled,dark);assert_eq!(s.inside,inside);
        if distance==100.{assert!(!s.night)}
    }
    assert!(s.night);assert_eq!(s.visit,1)
}
#[test]fn both_target_and_bar_must_be_near_and_camera_clear(){
    let p=addz(BAR,77.);
    assert!(in_range(p,p,BAR,HOST));
    assert!(!in_range(p,p,addz(BAR,-2.),HOST));
    assert!(!in_range(addz(BAR,79.),p,addz(BAR,3.),HOST));
    assert!(!in_range(p,BAR,BAR,HOST));
    assert!(!in_range([f32::NAN;3],p,BAR,DJ))
}
#[test]fn the_rooms_of_the_house_are_known(){
    let w=|u:f32,d:f32,z:f32|[-116.05+0.9396926*u-0.3420201*d,3119.125-0.3420201*u-0.9396926*d,z];
    for (u,d,z,r) in [(0.6,15.4,8.1,1),(78.,14.,8.,2),(95.,24.,13.,2),(24.,26.,8.,1),(-60.,100.,27.8,1),(-10.,50.,5.4,0),(10.,40.,5.4,0),(80.,40.,5.4,0),(0.,-30.,3.3,0),(-60.,60.,10.,0)]{
        assert_eq!(indoors(w(u,d,z)),r,"{u} {d}")
    }
    assert_eq!(indoors(BAR),0)
}
#[test]fn handles_are_opaque_pairs(){
    assert!(Id(0,1).valid()&&Id(1,0).valid()&&Id(u64::MAX,4).valid());
    assert!(!NONE.valid());assert_ne!(Id(20,12),Id(20,13));
}
#[test]fn caps_include_hidden_and_deleting_handles(){
    let mut s=Scene::new();
    for i in 0..=MAX{
        s.slots[i].id=Id(i as u64+1,0x1ff);
        s.slots[i].phase=[Phase::Created,Phase::Hidden,Phase::Visible,Phase::Leaving,Phase::Deleting][i%5];
    }
    assert_eq!(s.count(),18);s.slots[3].release(999);assert_eq!(s.count(),17)
}
#[test]fn lift_and_anchor(){
    let c=config();
    for i in 1..N{
        let a=person(i,&c,false,0,1.,0);
        let floor=match i{1|5..=8=>4.45,2=>3.70,3|4=>3.4,9..=13=>3.2,_=>5.884};
        assert!((a.spawn(i,&c)[2]-floor-0.045).abs()<0.0001);
        close(addz(a.spawn(i,&c),1.),a.standing(i));
        let target=if i>=WET{a.point}else{a.standing(i)};
        assert!(a.aligned(i,target,Some(addz(target,0.64))));
        assert!(!a.aligned(i,target,None));
        assert!(!a.aligned(i,addz(target,1.),Some(addz(target,1.64))));
        assert!(!a.aligned(i,addz(target,-0.24),Some(addz(target,0.64))));
        assert!(!a.aligned(i,target,Some([0.;3])));
    }
}
#[test]fn seat_pairs_track_the_two_counters(){
    let c=config();
    let mut anchors=vec![];
    for i in WET..N{
        let a=person(i,&c,true,2,0.8,0);
        let v=[-a.yaw.sin(),a.yaw.cos(),0.];
        assert!(a.facing(i,v)&&!a.facing(i,[-v[0],-v[1],0.]));
        assert!(anchors.iter().all(|&p|d2(a.point,p)>0.79));
        anchors.push(a.point)
    }
    assert_eq!(anchors.len(),13)
}
#[test]fn reversed_and_offset_desks_preserve_pad(){
    let mut c=config();
    for r in [0,1] { c.reverse_desk=r;
        for j in 0..3{
            let (a,depth)=desk(&c,j,[-0.84,-0.2,-0.11],[1.56,0.8,1.09]).unwrap();
            assert_eq!(a.model,DESKS[j]);assert_eq!(depth,1.);
            let (sine,cosine)=a.yaw.sin_cos();
            let [x,y,z]=a.point;
            close([x+0.36*cosine-0.3*sine,y+0.36*sine+0.3*cosine,z-0.11],CENTER);
            assert!(a.facing(DESK,[-sine,cosine,0.]));
        }
    }
    for hi in [[3.21,1.,1.],[2.,1.31,1.],[2.,1.,2.2],[2.,1.,0.1],[f32::NAN,1.,1.]]{
        assert!(desk(&c,0,[0.;3],hi).is_none())
    }
}
#[test]fn operator_faces_bar_and_has_clearance(){
    let mut c=config();
    for depth in [0.30,0.7,1.30]{for gap in [0.35,0.48]{
        c.dj_gap_m=gap;
        let a=person(DJ,&c,true,1,depth,0);
        let front=[-a.yaw.sin(),a.yaw.cos(),0.];
        assert!(a.facing(DJ,front));
        let delta=|b:V|[b[0]-a.point[0],b[1]-a.point[1]];
        let [x,y]=delta(BAR);
        assert!((front[0]*x+front[1]*y)/(x*x+y*y).sqrt()>0.90);
        let [x,y]=delta(CENTER);
        assert!(((x*x+y*y).sqrt()-0.5*depth-gap).abs()<0.001)
    }}
}
#[test]fn limited_dance_and_all_dj_styles(){
    let mut c=config();
    for v in 0..20{for n in 0..20{
        for i in DANCE..WET{
            let a=person(i,&c,false,v,1.,n);
            if a.action==0xC8C29E86{assert_eq!(SWIM.iter().position(|&k|k==a.model).unwrap()%2,0)}
        }
    }}
    // four ways to stand at the desk, one after the other, whatever the style (changed 22 Dec: the first ones looked stiff in the game)
    for (n,act) in [0xBC467459,0x431C74E2,0x7785B0CE,0x31903812].iter().enumerate(){assert_eq!(person(DJ,&c,false,0,1.,n).action,*act)}
    let dj=|v|person(DJ,&c,false,v,1.,0);
    assert_ne!(dj(0).model,dj(1).model);
}
#[test]fn service_releases_and_respects_gain(){
    assert_eq!(TAGS[4],0x5226);assert_eq!(TAGS[2],0xd3ab);
    assert!(service(8000,0.).is_none()&&service(0,1.).is_none()&&service(11000,1.).is_none());
    let mut peak=0f32;
    for ms in 0..11900{
        if let Some(turns)=service(ms,1.){
            for f in turns.iter().flatten(){assert!(f.is_finite());peak=peak.max(f.abs())}
        }
    }
    assert!((12.5..13.6).contains(&peak))
}
#[test]fn wrapping_timer_and_unstable_pose(){
    let mut s=Slot::default();
    assert!(!s.settled(true,u32::MAX-130));assert!(!s.settled(true,100));
    assert!(s.settled(true,133));assert!(!s.settled(false,134));assert!(!s.settled(true,600));
}
#[test]fn smooth_fade(){
    let mut x=0.;let mut y=0.42;
    for _ in 0..80{x=slew(x,0.55,0.55/80.);y=slew(y,0.,0.42/80.)}
    assert!((x-0.55).abs()<0.0001&&y<0.0001)
}


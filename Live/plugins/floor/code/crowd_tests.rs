
#[test]
fn crowd_cold_boot_camera_return_change_of_actor_and_load_failure(){
    let mut g=population::LoadGate::default();
    for t in (0..CLEAR).step_by(100){assert!(!g.ready(ME,t,true))}
    assert!(g.ready(ME,CLEAR,true));
    g.interrupt();
    assert!(!g.ready(ME,12000,true));
    assert!(!g.ready(ME,12399,true));
    assert!(g.ready(ME,12400,true));
    assert!(!g.ready(ME,12401,false));
    assert!(!g.ready(ME,12900,true));
    assert!(g.ready(ME,13300,true));
    assert!(!g.ready(ME,33301,true));
    assert!(!g.ready(ME,33701,true));
    for t in (34000..44000).step_by(100){g.ready(ME,t,true);}
    assert!(g.ready(ME,44000,true));
    assert!(!g.ready(Id(10,20),44100,true));
    assert!(!g.ready(Id(10,20),44500,true));
    assert!(!g.ready(Id::default(),44900,true));
}
#[test]
fn crowd_short_return_across_clock_wrap(){
    let mut g=population::LoadGate::default();
    for a in (0..=10100).step_by(100){g.ready(ME,u32::MAX-10200+a,true);}
    g.interrupt();
    assert!(!g.ready(ME,60,true));
    assert!(g.ready(ME,460,true));
}
#[test]
fn crowd_no_vertical_prompts_no_leak_through_private_salon(){
    let p=Player{p:[91.5,20.4,12.03],..approach(0)};
    let s=&SPOTS[index_of(c"G12")];
    assert!(p.populate(s,false));
    assert!(!p.close(s) && !p.interested(s,s.p));
    assert!(!p.populate(&SPOTS[index_of(c"H09")],true));
    assert!(!Player{p:[91.5,23.,12.03],..p}.populate(s,false));
    let (mut w,mut r,_,_)=staffed(index_of(c"G10"),true);
    assert!(r.frame(&mut w,p,20,100,Cmd::Talk).is_none());
    let a=Player{p:[63.5,-3.,9.54],..p};
    assert!(a.populate(&SPOTS[index_of(c"HL03")],false));
    assert!(a.populate(&SPOTS[index_of(c"G10")],false));
    assert!(!a.populate(&SPOTS[index_of(c"C02")],false));
}
#[test]
fn crowd_protected_shifts_and_independent_post_vacancies(){
    for (k,s) in SPOTS.iter().enumerate(){
        assert!(s.hours.0<s.hours.1 || s.hours.1<s.hours.0);
        assert!(!SPOTS[..k].iter().any(|q|q.id==s.id));
        if ((42..67).contains(&k) || k>=70) && s.role!=Role::Pit {assert_eq!(s.grace(),900)}
        else {assert_eq!(s.grace(), if s.dedicated {1200}else{1500})}
        if k>=70 {
            assert!(!s.dedicated && s.action!=0);
            // from 112 on: the drive, the entrance hall, spa, gym, dining bays and the penthouse, staff among them
            if k<112 {assert!(s.role==Role::Ambient && s.p[0]<98.6 && !(12.2..15.8).contains(&s.p[1]));}
            for a in &SPOTS[..k]{
                if (a.p[2]-s.p[2]).abs()<0.8 {
                    // at the rail of the craps table people stand shoulder to shoulder
                    let near=if s.role==Role::TableFan&&a.role==Role::TableFan{0.72}else if s.id.to_bytes()[0]==b'Y'{1.15}else{1.24};
                    assert!(gap(s.p,a.p)>=square(near) && gap(s.p,a.at)>=square(near),"{:?} {:?}",s.id,a.id);
                }
            }
        }
    }
    let i=index_of(c"B11");let s=&SPOTS[i];
    let mut w=Mock::default();let p=approach(i);
    let mut a=Slot::default();
    for t in [100,999]{a.update(&mut w,s,p,19,t,true)}
    assert_eq!(w.attempts,0);
    let _resident=w.add(s,false);
    a.update(&mut w,s,p,19,1001,true);
    assert_eq!(w.attempts,0);
}
#[test]
fn crowd_peak_and_overnight_populate_both_levels_at_rail(){
    for h in [0,3,6,12,20,23] {
        let mut r=Room::default();let mut w=Mock::default();let mut last=None;
        let p=Player{p:[91.5,20.4,12.03],..approach(0)};
        for tick in 0..900u32 {
            let t=(u32::MAX-2000).wrapping_add(tick*20);
            let attempts=w.attempts;
            r.next(&mut w,p,h,t);
            if w.attempts!=attempts {
                assert!(last.is_none_or(|l|t.wrapping_sub(l)>=SPAWN_MS));
                assert_eq!(w.attempts,attempts+1);last=Some(t)
            }
            assert!(r.slots.iter().filter(|k|k.own).count()<=MAX);
        }
        let n=|upper:bool|r.slots.iter().zip(SPOTS.iter()).filter(|(k,s)|k.own && w.visible(k.id) && (s.p[2]>9.)==upper).count();
        assert!(n(true)>=4 && n(false)>=5,"hour {h}: {} above {} below",n(true),n(false));
        if h==20 {assert!(n(false)+n(true)>=26)}
    }
}
#[test]
fn crowd_partner_turn_requires_two_safe_present_active_owned_guests(){
    for &(a,b) in &PAIRS{
        let i=index_of(a);let j=index_of(b);let s=&SPOTS[i];let mate=&SPOTS[j];
        assert_eq!(s.hours,mate.hours);
        assert!((1.25..1.9).contains(&gap(s.p,mate.p).sqrt()));
        for defect in 0..8{
            let (mut w,mut r,p,id)=staffed(i,true);
            w.edit(id).animation=Some(s.action);r.slots[i].confirmed=true;
            let target=w.add(mate,true);
            w.edit(target).animation=Some(mate.action);w.edit(target).visible=true;
            r.slots[j]=Slot{own:true,id:target,confirmed:true,..Slot::default()};
            match defect {
                0=>r.slots[j].own=false, 1=>w.edit(target).visible=false,
                2=>w.edit(target).p[0]+=1.,3=>w.edit(target).calm=false,
                4=>w.edit(target).animation=None,5=>w.edit(id).calm=false,
                6=>w.edit(id).model=9,_=>{}
            }
            r.mingle(&mut w,p,20,21000,i);
            if defect!=7{assert!(w.events.is_empty());continue}
            assert_eq!(w.events,vec![(id,"companion")]);
            r.mingle(&mut w,p,20,22000,i);assert_eq!(w.events.len(),1);
            r.slots[i].update(&mut w,s,p,20,26000,true);
            assert_eq!(w.events.last(),Some(&(id,"back")));
            r.slots[i].confirmed=true;
            r.mingle(&mut w,p,20,28000,i);
            assert_eq!(w.count("companion"),1);
        }
    }
}
/// The gaming floor has one cast, and with the dealers it fits into the number of people the house may own.
#[test]
fn crowd_the_cast_of_the_gaming_floor_fits(){
    population::FIXED.with(|f|f.set(true));
    for h in [0,3,6,9,12,15,18,20,23]{
        let on=|s:&&Spot|population::of_the_floor(s)&&population::in_cast(s)&&on_duty(s,h);
        let stand=SPOTS.iter().filter(on).count();let staff=SPOTS.iter().filter(on).filter(|s|s.staff()).count();
        let seats=players::furniture().iter().filter(on).count();let banks=players::chairs().iter().filter(on).count();
        println!("{h}: standing {stand} (staff {staff}), machines {banks}, tables {}, dealers {}",seats-banks,dealers::TARGET);
        assert!(stand+seats+dealers::TARGET<=MAX,"hour {h}: {}",stand+seats+dealers::TARGET);
    }
    println!("staff: {:?}",SPOTS.iter().filter(|s|population::of_the_floor(s)&&s.staff()).map(|s|s.id.to_str().unwrap()).collect::<Vec<_>>());
}

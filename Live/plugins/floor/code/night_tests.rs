#[test]
fn night_new_guests_have_location_specific_answers_and_public_approaches(){
    let mut replies=vec![];
    assert_eq!(SPOTS.len(),164);
    for i in 42..67{
        let s=&SPOTS[i];
        if !s.social(){assert_eq!(s.role,Role::Ambient);continue}
        for n in 0..3{
            let (mut w,mut r,p,id)=staffed(i,true);
            assert!(r.frame(&mut w,p,21,0,Cmd::None).is_some());
            r.frame(&mut w,p,21,100,Cmd::Talk).unwrap();
            for step in 0..n{r.frame(&mut w,p,21,200+step*100,Cmd::Next).unwrap();}
            let b=r.frame(&mut w,p,21,800,Cmd::Talk).unwrap();
            assert!(!r.guide.active() && r.lines.mode==2);
            assert!(!replies.contains(&b.line));replies.push(b.line);
            assert_eq!(w.events,vec![(id,"face")]);
            assert!(r.frame(&mut w,Player{p:[p.p[0],p.p[1],p.p[2]+5.],..p},21,910,Cmd::Talk).is_none());
        }
    }
    assert_eq!(replies.len(),15);
}
#[test]
fn night_welcome_once_and_return_to_post(){
    for name in [c"F01",c"R03",c"HL03"]{
        let i=index_of(name);let s=&SPOTS[i];
        let (mut w,mut r,mut p,_)=staffed(i,true);
        p.p=[s.p[0]-2.2*p.f[0],s.p[1]-2.2*p.f[1],s.p[2]];
        let k=&mut r.slots[i]; k.confirmed=true;
        k.update(&mut w,s,p,20,3000,true);
        assert_eq!(w.count("face"),1);
        k.update(&mut w,s,p,20,8000,true);
        assert_eq!(w.count("back"),1);
        k.confirmed=true;
        k.update(&mut w,s,p,20,15000,true);
        assert_eq!(w.count("face"),1);
    }
}
#[test]
fn night_no_guest_tasks_for_residents(){
    let i=index_of(c"G06");
    let (mut w,mut r,p,_)=staffed(i,false);
    for (t,c) in [Cmd::None,Cmd::Talk,Cmd::Talk].into_iter().enumerate(){r.frame(&mut w,p,20,t as u32*100,c).unwrap();}
    assert_eq!(r.lines.mode,2);
    assert!(w.events.is_empty());
}
#[test]
fn night_no_duplicate_and_reserve_staff_at_peak(){
    for h in [0,3,9,17,20,21,23]{
        let mut r=Room::default();let mut w=Mock::default();let mut t=0;
        for p in [[48.,14.,7.03],[67.,8.,7.03],[90.,13.,7.03],[90.,16.,12.03],[66.,2.,12.03],[3.,14.,7.03]] {
            let player=Player{p,..approach(R07)};
            for _ in 0..310{
                for a in &mut w.actors{a.away=gap(a.p,p)>square(17.)||(a.p[2]-p[2]).abs()>2.}
                r.next(&mut w,player,h,t);t+=100;
                assert!(r.slots.iter().filter(|k|k.own).count()<=MAX);
            }
            for (i,a) in w.actors.iter().enumerate(){
                if a.alive==Some(true){assert!(!w.actors[..i].iter().any(|b|b.alive==Some(true) && gap(a.p,b.p)<1. && (a.p[2]-b.p[2]).abs()<1.));}
            }
            if p[0]==66.{for j in 0..4{assert!(r.slots[j].id.valid())}}
        }
    }
}

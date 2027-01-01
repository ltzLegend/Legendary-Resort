fn index_of(id:Text)->usize{SPOTS.iter().position(|s|s.id==id).unwrap()}

#[test]
fn hotel_existing_staff_and_correct_night_group_do_not_swap_in_view(){
    for (post,hour,cast) in EVENING{
        let i=index_of(post);let s=&SPOTS[i];let mut p=approach(i);
        // who looks at nobody in particular is approached from the side
        if gap(p.p,s.p)<square(1.9){p.p=[s.p[0]+2.6,s.p[1],s.p[2]]}
        assert_ne!(s.models,cast);
        assert_eq!(s.cast(hour-1),s.models);
        assert_eq!(s.cast(hour),cast);
        if s.hours.0>s.hours.1{assert_eq!(s.cast(0),cast)}
        let mut k=Slot::default();let mut w=Mock::default();
        k.update(&mut w,s,p,hour-1,0,true);
        k.update(&mut w,s,p,hour-1,4800,true);
        assert!(!k.night);let day=k.id;
        k.update(&mut w,s,p,hour-1,4900,true);
        k.update(&mut w,s,p,hour,6400,true);
        assert_eq!(k.id,day);assert_eq!(w.attempts,1);
        let far=Player{p:[-80.,0.,7.03],..p};
        w.edit(day).away=true;
        k.update(&mut w,s,far,hour,6500,true);
        assert!(!k.id.valid());
        k.update(&mut w,s,p,hour,6600,true);
        k.update(&mut w,s,p,hour,11500,true);
        assert!(k.night,"{post:?}");assert_ne!(k.id,day);
        k.update(&mut w,s,p,hour,11600,true);
        assert_eq!(w.actor(k.id).model,cast[0]);
        k.update(&mut w,s,p,hour,13000,true);
        assert_eq!(w.count("idle"),2);
    }
}

#[test]
fn hotel_lobby_has_a_desk_and_a_pair_even_overnight(){
    for h in 0..24{
        let mut w=Mock::default();let mut r=Room::default();
        let p=Player{p:[4.6,14.,7.03],..approach(R07)};
        for n in 0..180{r.next(&mut w,p,h,100*n)}
        let live=|id|r.slots[index_of(id)].own;
        assert!(live(c"R01")||live(c"R05"),"hour {h}");
        assert!(live(c"G01")&&live(c"G02"));
        assert_eq!(live(c"G03"),h>=6||h<2);
        if h==20{
            for id in [c"R03",c"R07",c"R01",c"R05",c"R08",c"W08"]{assert!(live(id),"{:?}",id)}
        }
        for (i,s) in SPOTS.iter().enumerate(){
            if !r.slots[i].own{continue}
            assert!(!r.slots[i].confirmed);
            if s.role!=Role::Desk{
                for x in [-1.48,1.48]{assert!(gap(s.p,[x,12.83,7.03])>square(1.))}
            }
        }
    }
}
#[test]
fn hotel_guest_has_no_prompt_or_claim_over_a_staff_conversation(){
    for id in [c"G01",c"G02",c"G03",c"G04",c"G05"]{
        let i=index_of(id);let (mut w,mut r,p,_)=staffed(i,true);
        assert!(r.frame(&mut w,p,20,0,Cmd::None).is_none());
        assert!(r.frame(&mut w,p,20,100,Cmd::Talk).is_none());
        assert!(w.events.is_empty());
    }
    let visitor=SPOTS[index_of(c"R04")];
    let (mut w,mut r,_,staff)=staffed(R07,true);
    let p=Player{p:[6.96,14.3,7.03],f:[-0.35,-0.94],..approach(R07)};
    let id=w.add(&visitor,false);w.edit(id).animation=Some(visitor.action);
    let i=index_of(c"R04");r.slots[i]=Slot{id,..Slot::default()};
    assert!(p.interested(&visitor,visitor.p));
    assert!(gap(p.p,visitor.p)<gap(p.p,SPOTS[R07].p));
    assert_eq!(r.person(&w,p,17),Some((R07,staff)));
}
#[test]
fn hotel_lobby_casino_return_reuses_people_and_respects_vacancy(){
    let mut w=Mock::default();let mut r=Room::default();let mut t=0;
    let native=w.add(&SPOTS[index_of(c"G01")],false);
    w.edit(native).animation=Some(SPOTS[index_of(c"G01")].action);
    for x in [4.6,26.,46.5,26.,4.6]{
        let p=Player{p:[x,14.,7.03],..approach(R07)};
        for _ in 0..220{
            for a in &mut w.actors{a.away=gap(a.p,p.p)>square(17.)}
            r.next(&mut w,p,20,t); t+=100;
            assert!(r.slots.iter().filter(|k|k.own).count()<=MAX);
            for (i,a) in w.actors.iter().enumerate(){
                if a.alive!=Some(true){continue}
                for b in &w.actors[..i]{if b.alive==Some(true){assert!(gap(a.p,b.p)>square(1.))}}
            }
        }
        if x==4.6{
            assert_eq!(r.slots[index_of(c"G01")].id,native);
            assert!(!r.slots[index_of(c"G01")].own);
            for id in [c"R01",c"R05",c"R03",c"R07",c"G02",c"G03"]{
                assert!(r.slots[index_of(id)].own,"{:?}",id)
            }
        }
        if x==46.5{for id in [c"F01",c"G04",c"G05"]{assert!(r.slots[index_of(id)].own)}}
    }
    assert!(!w.events.iter().any(|(i,_)|*i==native))
}

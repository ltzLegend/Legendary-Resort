#[test]
fn late_arrivals_are_shown_once_at_valid_stations() {
    for post in [c"R01",c"R05",c"F01",c"G06",c"HL01",c"HL02",c"HL04"]{
        let i=index_of(post);
        let (mut w,mut r,p,id)=staffed(i,true);
        w.edit(id).visible=false;
        let k=&mut r.slots[i];
        k.reveal=3;
        k.created=u32::MAX-400;
        k.update(&mut w,&SPOTS[i],p,18,4100,true);
        assert_eq!(w.count("show"),1);
        assert_eq!(k.reveal,0);
        assert!(w.actor(id).visible);
        w.edit(id).visible=false;
        k.update(&mut w,&SPOTS[i],p,18,5100,true);
        assert_eq!(w.count("show"),1);
    }
}
#[test]
fn delayed_actors_are_never_revealed_through_floors_or_past_end_of_shift(){
    let i=index_of(c"R05");
    for case in 0..6{
        let (mut w,mut r,p,id)=staffed(i,case!=4);
        let a=w.edit(id);
        a.visible=false;
        if case==0 {a.p[2]+=1.;}
        if case==1 {a.p[0]+=1.;}
        if case==2 {a.model=999;}
        let k=&mut r.slots[i];
        k.reveal=3;
        k.update(&mut w,&SPOTS[i],p,if case==3{11}else{18},if case==5{16000}else{4300},true);
        assert_eq!(w.count("show"),0);
    }
}
#[test]
fn next_tick_checks_the_latest_actor_without_waiting_for_the_roster(){
    let i=index_of(c"R05");
    let (mut w,mut r,p,id)=staffed(i,true);
    w.edit(id).visible=false;
    r.slots[i].reveal=3;
    r.settling=Some(i as u8);
    r.cursor=index_of(c"R01");
    r.next(&mut w,p,18,350);
    assert_eq!(w.count("show"),1);
    assert_eq!(w.attempts,0);
    assert_eq!(r.settling,None);
}

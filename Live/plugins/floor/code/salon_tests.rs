#[test]
fn service_wait_is_bounded_and_requires_positive_observation(){
    for (post,primary,msg) in [(c"HL01",0x671519D0,c"observed tablet"),(c"HL02",0x34609DAC,c"observed notebook"),(c"U06",0xBAE80858,c"observed bar cleaning")]{
        let i=index_of(post);let s=&SPOTS[i];
        assert_eq!(s.shift(false).action,primary);
        let (mut w,mut r,p,id)=staffed(i,true);
        let k=&mut r.slots[i]; k.greeted=true;
        k.update(&mut w,s,p,20,1300,true);
        assert!(k.idling && !k.standby && !k.confirmed);
        w.edit(id).animation=Some(s.shift(true).action);
        k.update(&mut w,s,p,20,4300,true);
        assert!(!k.confirmed);
        w.edit(id).animation=None;
        k.update(&mut w,s,p,20,16000,true);
        k.update(&mut w,s,p,20,45000,true);
        assert!(k.standby && !k.confirmed && w.count("idle")==2);
        w.edit(id).animation=Some(0xC6315488);
        k.update(&mut w,s,p,20,46700,true);
        assert!(k.confirmed && w.logs.contains(&c"observed standby") && !w.logs.contains(&msg));
        let (mut w,mut r,p,id)=staffed(i,true);
        w.edit(id).animation=Some(primary);
        r.slots[i].update(&mut w,s,p,20,3000,true);
        assert!(w.logs.contains(&msg) && !w.logs.contains(&c"observed standby"));
    }
}
#[test]
fn turned_welcome_goes_back_to_work_and_never_auto_selects(){
    for post in [c"HL01",c"HL02",c"HL04",c"U06",c"G06",c"G17",c"G19"]{
        let i=index_of(post);let s=&SPOTS[i];let (mut w,mut r,p,id)=staffed(i,true);
        let before=r.frame(&mut w,p,20,50,Cmd::None).unwrap().line;
        w.edit(id).animation=Some(s.shift(false).action);
        for t in [1500,3000,4100]{r.slots[i].update(&mut w,s,p,20,t,true);}
        let hello=r.frame(&mut w,p,20,4150,Cmd::None).unwrap().line;
        assert_eq!(w.count("face"),1);
        assert_ne!(before,hello);
        assert_eq!(r.lines.mode,0);
        assert!(!r.guide.active());
        w.edit(id).animation=None;
        for t in [8000,9400]{r.slots[i].update(&mut w,s,p,20,t,true);}
        assert_eq!(w.events,vec![(id,"face"),(id,"back"),(id,"idle")]);
        assert_eq!(r.frame(&mut w,p,20,9500,Cmd::None).unwrap().line,before);
        w.edit(id).animation=Some(s.shift(false).action);
        for t in [13000,17000]{r.slots[i].update(&mut w,s,p,20,t,true);}
        assert_eq!(w.count("face"),1);assert!(r.slots[i].confirmed);
    }
}
#[test]
fn high_limit_has_two_distinct_crowds_at_peak(){
    let mut w=Mock::default();let mut r=Room::default();let p=approach(2);
    for t in 0..350{r.next(&mut w,p,21,100*t);}
    for i in (0..4).chain(58..67){assert!(r.slots[i].own,"{:?}",SPOTS[i].id);}
    for i in 58..67 {
        let s=SPOTS[i];assert_eq!(s.role,Role::Ambient);
        for o in &SPOTS[58..i]{assert_ne!(s.models[0],o.models[0]);}
        assert_eq!(s.p[2],12.03);assert!(!s.dedicated);
        assert!(on_duty(&s,20));
    }
}
#[test]
fn a_busy_or_unowned_bar_worker_is_never_retasked(){
    let i=index_of(c"U06");let s=&SPOTS[i];
    for own in [false,true]{
        let (mut w,mut r,p,id)=staffed(i,own);
        if own {w.edit(id).calm=false;}
        for t in [1500,15000,70000]{r.slots[i].update(&mut w,s,p,20,t,true);}
        assert!(w.events.is_empty());
    }
}

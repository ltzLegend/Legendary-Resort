// Fix 02 (21 Dec 2026). Standing posts are asked for at their floor mark, because the SDK's
// spawnPed puts a new actor one metre above the height it is given, and the game does not let a
// distant new actor fall. `Mock{sdk:true,..}` places new actors the way the game does and, like
// the game at a distance, leaves them where they were put.
#[test]
fn fix02_post_request_puts_every_standing_actor_on_its_mark(){
    for s in SPOTS.iter(){
        let feet=sdk_feet_z(post_spawn_z(s));
        assert!((feet-s.p[2]).abs()<0.00001,"{:?}",s.id);
        assert!(ready_to_reveal(s,[s.p[0],s.p[1],feet],true,false),"{:?}",s.id);
        if raised_seat(s).is_none() && !leisure::mattress(s){
            // The plain request is the one that left people hanging a metre up.
            let plain=sdk_feet_z(guest_spawn_z(s));
            assert!((plain-s.p[2]-1.0).abs()<0.00001,"{:?}",s.id);
            assert!(!ready_to_reveal(s,[s.p[0],s.p[1],plain],true,false),"{:?}",s.id);
        }
    }
}
fn fix02_arrive(i:usize)->Option<(Mock,Slot,&'static Spot,Player,u32)>{
    let s=&SPOTS[i];
    let p=approach(i);
    let mut w=Mock{sdk:true,..Mock::default()};
    let mut k=Slot::default();
    let mut t=0;
    while !k.id.valid(){
        // Some posts are not staffed at this hour or from this approach: they are not this test's subject.
        if t>=30_000 {return None}
        k.update(&mut w,s,p,18,t,true);
        t+=100;
    }
    Some((w,k,s,p,t))
}
#[test]
fn fix02_a_new_post_actor_stands_on_its_mark_is_shown_and_is_kept(){
    let mut covered=0;
    for i in 0..SPOTS.len(){
        let Some((mut w,mut k,s,p,t))=fix02_arrive(i) else{continue};
        let id=k.id;
        assert!(k.own && w.attempts==1,"{:?}",s.id);
        assert!((w.actor(id).p[2]-s.p[2]).abs()<0.00001,"{:?} starts off its mark",s.id);
        assert!(!w.actor(id).visible,"{:?}",s.id);
        k.update(&mut w,s,p,18,t+STEP,true);
        assert_eq!(w.count("show"),1,"{:?}",s.id);
        assert!(w.actor(id).visible,"{:?}",s.id);
        // Out of the camera for half a minute: it is in place, so nothing recycles it.
        w.edit(id).away=true;
        for n in 1..=300{k.update(&mut w,s,p,18,t+STEP+n*100,true)}
        assert_eq!(k.id,id,"{:?}",s.id);
        assert_eq!((w.count("remove"),w.attempts),(0,1),"{:?}",s.id);
        covered+=1;
    }
    assert!(covered>=60,"only {covered} posts arrived in this harness");
    let bar=SPOTS.iter().position(|s|s.id==c"B17").unwrap();
    assert!(fix02_arrive(bar).is_some());
}
#[test]
fn fix02_the_plain_request_hangs_hidden_and_is_recycled_as_on_21_dec(){
    // What the Drive session logged 470 times: created a metre up, never shown, removed after 2.2 s.
    let i=SPOTS.iter().position(|s|s.id==c"B17").unwrap();
    let s=&SPOTS[i];
    let p=approach(i);
    let mut w=Mock{sdk:true,..Mock::default()};
    let id=w.spawn(s).unwrap();
    assert!((w.actor(id).p[2]-s.p[2]-1.0).abs()<0.00001);
    let mut k=Slot{id,own:true,created:0,reveal:3,..Slot::default()};
    w.edit(id).away=true;
    for t in (100..=2200).step_by(100){k.update(&mut w,s,p,18,t,true)}
    assert_eq!((w.count("show"),w.count("remove")),(0,0));
    k.update(&mut w,s,p,18,2300,true);
    assert_eq!((w.count("show"),w.count("remove")),(0,1));
    assert!(!k.id.valid());
}

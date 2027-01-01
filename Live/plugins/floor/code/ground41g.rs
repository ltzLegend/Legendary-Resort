#[test]
fn guests41g_mask_survives_late_ground_and_a_second_drop(){
    let i=index_of(c"R05");
    let s=&SPOTS[i];
    let p=approach(i);
    let mut k=Slot::default();
    let mut w=Mock::default();
    let start=u32::MAX-s.grace()-100;
    for t in [start,start+s.grace()] {k.update(&mut w,s,p,18,t,true)}
    assert!(k.own&&!w.visible(k.id));
    for (t,z) in [(10,0.5),(80,0.),(150,0.40),(260,0.)]{
        w.edit(k.id).p[2]=s.p[2]+z;
        k.update(&mut w,s,p,18,t,true);
        assert!(!w.visible(k.id));
    }
    k.update(&mut w,s,p,18,360,true);
    assert!(w.visible(k.id));
    assert_eq!(w.attempts,1);
    assert_eq!(w.count("show"),1);
}
#[test]
fn guests41g_approach_primes_population_without_early_commands(){
    let hall=Player{p:[32.,14.,7.03], f:[1.,0.], ..approach(0)};
    let q=dealers::station_for_test(b"09");
    assert!(hall.populate(&q,false) && !hall.close(&q) && !hall.interested(&q,q.p));
    assert!(shore::arriving([9.,22.,7.03],[12.,47.,4.45],false));
    assert!(MAX+headroom()<=108 && SPAWN_MS>=STEP); // the game lets all plugins of the house together own 120
}

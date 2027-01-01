include!("seated_patron_tests.rs");
#[test]
fn seats_are_separated_with_both_pilots_free(){
    let all=players::chairs();
    assert_eq!(all.len(),57);
    assert_eq!(all.iter().filter(|s|s.p[2]>10.).count(),12);
    for (i,s) in all.iter().enumerate(){
        assert!(![c"01S1",c"01N1",c"01S2",c"06S1",c"06S2"].contains(&s.id));
        for other in &all[..i] {
            assert_ne!(s.id,other.id);
            assert!((s.p[2]-other.p[2]).abs()>1.||gap(s.p,other.p)>square(1.15))
        }
        assert!(gap(s.p,s.at)>0.2 && gap(s.p,s.at)<0.36)
    }
}
#[test]
fn unknown_or_occupied_never_creates_and_unconfirmed_never_flashes(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
    let p=patio([53.,0.,7.03]);
    w.unknown=true;
    for t in (1000..5000).step_by(40){a.tick(&mut r,&mut w,p,t,0);}
    assert_eq!(w.attempts,0);w.unknown=false;
    let visitor=w.add(&players::chairs()[0],false);
    for t in (5000..30000).step_by(40){
        a.tick(&mut r,&mut w,p,t,0);
        a.nearby(p,t,|_,_,_,_|panic!("unverified activity"));
        for x in &mut w.actors{if x.created_here{x.away=true;assert!(!x.visible)}}
    }
    assert!(w.count("idle")>0 && w.count("remove")>0);
    assert!(w.actor(visitor).visible);
    assert!(w.actors.iter().skip(1).all(|a|gap(a.p,w.actor(visitor).p)>1.));
}
#[test]
fn paired_rosters_keep_tellers_and_confirmed_seats_within_budget(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
    let mut roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut roster);
    let p=patio([54.,1.,7.03]);let mut peak=0;let mut flashes=0;
    for t in (1000..24000).step_by(40){
        if !a.tick(&mut r,&mut w,p,t,deck.count()){
            deck.tick_reserved(&mut r,&mut w,p,20,t,a.reserved(p))
        }
        for x in &mut w.actors{
            if players::chairs().iter().any(|s|x.p==s.p) && w.events.contains(&(x.id,"idle")) {x.animation=Some(0x1A751DE6)}
        }
        let mut count=0;
        a.nearby(p,t,|id,s,_,gain|{
            assert!(w.visible(id)&&w.animating(id,s)&&gain>=0.);
            count+=1;flashes+=1;
        });
        assert!(count<=3);
        assert!(deck.count()+r.slots.iter().filter(|s|s.own).count()+a.count()<=MAX);
        peak=peak.max(a.count());
        assert!(a.count()<=players::LIMIT);
    }
    assert!(peak>=6 && flashes>10,"{peak} {flashes}");
    assert!(w.logs.contains(&c"first ambient reel cycle"));
    let far=patio([100.,45.,4.45]);
    for x in &mut w.actors{x.away=true}
    for t in (24000..30000).step_by(40){a.tick(&mut r,&mut w,far,t,0);}
    assert_eq!(a.count(),0);
}
#[test]
fn no_new_seats_when_full_and_no_cross_floor_fill(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
    let p=patio([54.,1.,7.03]);
    for t in (1000..5000).step_by(40){a.tick(&mut r,&mut w,p,t,MAX);}
    assert_eq!(w.attempts,0);
    let mut z=players::chairs().last().unwrap().p;z[0]+=3.;
    for t in (5000..10000).step_by(40){a.tick(&mut r,&mut w,patio(z),t,0);}
    assert!(a.count()>0 && w.actors.iter().all(|x|x.p[2]>10.));
}

#[test]
fn chair41j_measured_root_and_head_disallow_standing_and_floor(){
 for s in players::furniture(){
    let z=raised_seat(s).unwrap()[2];
    let mut q=s.p;
    assert!(!on_cushion(s,q,Some(s.p[2]+1.69)));
    q[2]=z-1.045;
    assert!(on_cushion(s,q,Some(z+0.75)));
    assert!(!on_cushion(s,q,None));
    assert!(!on_cushion(s,q,Some(z+1.22)));
    q[2]=s.p[2]-1.045;
    assert!(!on_cushion(s,q,Some(z+0.75)));
 }
}
#[test]
fn chair41j_delayed_retry_matches_cushion_without_premature_removal(){
 for i in [0,players::chairs().len()]{
    let s=&players::furniture()[i];
    let mut w=Mock{recoverable:true,..Mock::default()};
    let id=w.add(s,true);
    w.edit(id).away=true;
    let p=Player{p:[s.p[0]-4.,s.p[1],s.p[2]],f:[1.,0.],..approach(0)};
    let mut hold=players::hold41h::<Mock>(i,id,p,0);
    for t in (0..=21300).step_by(100){
        w.edit(id).animation=None;
        assert!(!hold(&mut w,t).2);
        assert_eq!(w.actor(id).alive,Some(true));
    }
    assert_eq!(w.count("recovery"),1);
    w.edit(id).animation=Some(s.action);
    assert!(!hold(&mut w,21400).2);
    assert!(hold(&mut w,21600).2);
 }
}

fn patio(q:V)->Player{Player{p:q,..approach(0)}}
fn walker()->(Mock,shore::Guest,Player,Id){
    let mut w=Mock::default();let s=&shore::PLAN[0].spot;
    let id=w.add(s,true);w.edit(id).visible=true;
    let g=shore::Guest{slot:Slot{id,own:true,..Default::default()},..Default::default()};
    (w,g,patio([-11.,40.,4.45]),id)
}
#[test]fn deck_legs_and_portraits_have_bounded_slots(){
    assert_eq!(shore::PLAN.len(),134);
    assert_eq!(shore::PLAN.iter().filter(|v|v.timeout!=0).count(),20);
    for (i,v) in shore::PLAN.iter().enumerate(){
        assert!(!SPOTS.iter().any(|s|s.id==v.spot.id));
        assert!(!shore::PLAN[..i].iter().any(|q|q.spot.id==v.spot.id));
        assert!(v.spot.yaw.abs()<=3.142 && v.back.abs()<=3.142);
        assert!(v.spot.models[0]>u32::MAX as u64);
        let mut a=world(v.spot.p);a[2]+=1.045;
        assert!(gap(v.spot.p,local(a))<1e-6);
        if v.timeout!=0 {assert!(v.timeout<38000 && v.timeout>=9000 && gap(v.end,v.spot.p)>square(4.1))}
    }
}
#[test]fn deck_requires_observed_motion_then_dwell_before_return(){
    let (mut w,mut g,p,id)=walker();let v=&shore::PLAN[0];
    g.maintain(&mut w,p,14,4000,0,false);
    assert_eq!(w.walks,vec![(id,v.end,v.spot.yaw,v.timeout)]);
    assert!(!w.logs.contains(&c"observed forward movement"));
    w.edit(id).p[0]+=2.;g.maintain(&mut w,p,14,5900,0,false);
    assert!(w.logs.contains(&c"observed forward movement"));
    w.edit(id).p=v.end;g.maintain(&mut w,p,14,18100,0,false);
    g.maintain(&mut w,p,14,20600,0,false);assert_eq!(w.walks.len(),1);
    g.maintain(&mut w,p,14,31000,0,false);
    assert_eq!(w.walks[1],(id,v.spot.p,v.back,v.timeout));
    assert_eq!(w.count("idle"),0)
}
#[test]fn deck_never_commands_visitor_borrowed_injured_or_replaced_actor(){
    for mode in 0..6{
        let (mut w,mut g,mut p,id)=walker();
        match mode{0=>p.who=id,1=>{w.edit(id).created_here=false;g.slot.own=false},
            2=>w.edit(id).model+=1,3=>w.edit(id).calm=false,4=>w.edit(id).alive=None,
            _=>w.edit(id).p[2]-=1.1}
        for t in [4000,8000,50000]{g.maintain(&mut w,p,15,t,0,false)}
        assert!(w.events.is_empty())
    }
}
#[test]fn deck_unknown_or_blocked_request_does_not_dispatch(){
    let (mut w,mut g,p,_)=walker();
    g.maintain(&mut w,patio([-11.,46.,4.45]),14,4000,0,false);
    w.unknown=true;g.maintain(&mut w,p,14,5000,0,false);w.unknown=false;
    let v=&shore::PLAN[0];
    let id=w.add(&Spot{p:v.end,..v.spot},false);
    g.maintain(&mut w,p,14,6000,0,false);
    assert!(w.walks.is_empty());w.edit(id).alive=Some(false);
    g.maintain(&mut w,p,14,7000,0,false);assert_eq!(w.walks.len(),1)
}
#[test]fn deck_stalls_are_bounded_and_do_not_teleport(){
    for decline in [false,true]{
        let (mut w,mut g,p,id)=walker();w.decline=decline;
        for n in 1..160{g.maintain(&mut w,p,12,n*2000,0,false)}
        assert_eq!(w.walks.len(),if decline{0}else{2});
        assert_eq!(w.actor(id).p,shore::PLAN[0].spot.p);
        assert!(!w.logs.contains(&c"observed arrival"));
        assert_eq!(w.count("remove"),0)
    }
}
#[test]fn deck_clears_only_offscreen_and_calm_at_end_of_shift(){
    let (mut w,mut g,p,id)=walker();
    g.maintain(&mut w,p,24,6000,0,false);assert_eq!(w.count("remove"),0);
    w.edit(id).away=true;w.edit(id).calm=false;
    g.maintain(&mut w,p,24,9000,0,false);assert_eq!(w.count("remove"),0);
    w.edit(id).calm=true;g.maintain(&mut w,p,24,10200,0,false);
    assert_eq!(w.count("remove"),1);assert!(!g.slot.id.valid());
}
#[test]fn deck_keeps_residents_and_handles_clock_rollover(){
    let mut w=Mock::default();let mut r=Room::default();
    let mut roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut roster);
    let native=w.add(&shore::PLAN[0].spot,false);
    for i in 0u32..320 {
        let t=(u32::MAX-1250).wrapping_add(i*40);
        deck.tick(&mut r,&mut w,patio([-12.,52.,4.45]),14,t);
        assert!(!deck.guests[0].slot.id.valid())
    }
    assert!(deck.count()>12 && !w.events.iter().any(|(id,_)|*id==native))
}
#[test]fn deck_ramp_bar_pool_b_counts(){
    for (loc,p) in [("stairs",[0.,42.,4.45]),("bar",[-3.,73.,4.45]),("pool B",[40.,68.,4.45]),("lagoon",[1.,98.,4.45])] {
        for hour in [3,8,14,19,23]{
            let mut w=Mock::default();let mut r=Room::default();
            let mut roster=[shore::Guest::default();shore::PLAN.len()];
            let mut deck=shore::Deck::new(&mut roster);
            let mut check=[0;3];let mut last=None;
            for i in 0..=300{
                let t=i*40;
                let before=w.attempts;
                deck.tick(&mut r,&mut w,patio(p),hour,t);
                if before!=w.attempts {
                    assert_eq!(before+1,w.attempts);
                    if let Some(k)=last{assert!(t-k>=SPAWN_MS)}
                    last=Some(t)
                }
                assert!(deck.count()+r.slots.iter().filter(|s|s.own).count()<=MAX);
                match t{3000=>check[0]=deck.count(),6000=>check[1]=deck.count(),12000=>check[2]=deck.count(),_=>()}
            }
            println!("Deck {loc} {hour}h {check:?} legs {}",w.walks.len());
            if hour==3{assert!((1..=10).contains(&deck.count()))}
            if hour==14 || hour==19 {
                assert!(check[0]>=5);
                assert!(w.walks.len()>=2);
                if loc!="lagoon"{assert!(check[2]>=19)}
            }
        }
    }
}
#[test]fn deck_round_trip_and_offsite_cleanup(){
    let mut w=Mock::default();let mut r=Room::default();let mut t=0;
    let mut roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut roster);
    for q in [[0.,12.,7.03],[0.,32.,7.03],[0.,42.,4.45],[-3.,73.,4.45],[44.,82.,4.45],[0.,12.,7.03],[200.,341.,4.5]]{
        let visit=patio(q);
        for _ in 0..300{
            for a in &mut w.actors{a.away=gap(a.p,q)>square(20.)}
            deck.tick(&mut r,&mut w,visit,19,t);t+=40;
            assert!(deck.count()+r.slots.iter().filter(|k|k.own).count()<=MAX)
        }
        println!("Crossing {:?} outdoors {} indoors {}",q,deck.count(),r.slots.iter().filter(|k|k.own).count());
        if q[1]==42.{assert!(deck.count()>=20)}
        if q[1]==32.{assert!(deck.count()>0)}
        if q[1]==12.{assert!(deck.count()==0)}
        if q[1]==73.{assert!(deck.count()>=18)}
    }
    assert_eq!(deck.count(),0);assert!(r.slots.iter().all(|k|!k.own))
}

#[test]fn deck_guest_can_notice_a_nearby_player_once(){
    let mut w=Mock::default();let s=&shore::PLAN[32].spot;
    assert_eq!(s.action,0x240964F6);
    let id=w.add(s,true);w.edit(id).visible=true;w.edit(id).animation=Some(s.action);
    let mut g=shore::Guest{slot:Slot{id,own:true,..Default::default()},..Default::default()};
    let mut p=patio([s.p[0]-1.55,s.p[1],4.45]);p.f=[-1.,0.];p.can_talk=true;
    for t in [2000,4000]{g.maintain(&mut w,p,12,t,32,false)}
    assert_eq!(w.count("face"),0);
    p.f=[1.,0.];
    for t in [5200,6200,14000,17000,20000,30000]{g.maintain(&mut w,p,12,t,32,false)}
    assert_eq!(w.count("face"),1);assert_eq!(w.count("back"),1)
}
#[test]fn deck_walker_only_looks_at_confirmed_nearby_group(){
    let mut w=Mock::default();let mut r=Room::default();let mut roster=[shore::Guest::default();shore::PLAN.len()];
    let i=1;let v=&shore::PLAN[i];
    let id=w.add(&v.spot,true);w.edit(id).visible=true;
    let p=patio([18.,51.,4.45]);
    roster[i].slot=Slot{id,own:true,..Default::default()};
    roster[i].maintain(&mut w,p,15,4100,i,false);
    assert_eq!(w.walks.len(),1);
    w.edit(id).p=v.end;
    let (j,b)=shore::PLAN.iter().enumerate().find(|(_,b)|b.timeout==0 && on_duty(&b.spot,15) && gap(v.end,b.spot.p)<square(5.8)).unwrap();
    let mate=w.add(&b.spot,true);w.edit(mate).visible=true;
    roster[j].slot=Slot{id:mate,own:true,confirmed:true,..Default::default()};
    let mut deck=shore::Deck::new(&mut roster);deck.tick(&mut r,&mut w,p,15,18000);
    assert_eq!(w.count("companion"),1);
}

#[test]fn deck_approach_with_slow_streaming(){
    for (speed,delay) in [(1.6,0),(1.6,200),(2.9,320)]{
        let mut w=Mock::default();let mut r=Room::default();let mut t=0u32;
        let mut roster=[shore::Guest::default();shore::PLAN.len()];
        let mut deck=shore::Deck::new(&mut roster);
        let mut pending=[0;4];let mut n=0;
        while t<52000 {
            // 10s in reception. Then follow the grand stair survey line.
            // Guests behind the camera and over 7m away are marked offscreen.
            let d=(14.+t.saturating_sub(10000) as f32*speed/1000.).min(43.);
            let pos=[3.13,d,7.03-2.58*((d-33.95)/4.62).clamp(0.,1.)];
            let mut p=patio(pos);p.f=[0.,1.];
            for a in &mut w.actors {a.away=a.p[1]<d-7.}
            let calls=w.attempts;
            deck.tick(&mut r,&mut w,p,19,t);
            assert!(deck.count()+r.slots.iter().filter(|s|s.own).count()<=MAX);
            if n<4 && d >= [31.,34.,38.57,43.][n]{
                pending[n]=deck.count();n+=1
            }
            t+=40+if w.attempts>calls{delay}else{0};
        }
        println!("Approach {speed} m/s plus {delay} ms per spawn {pending:?} settled {}",deck.count());
        assert!(pending[1]>=2 && pending[2]>=5 && pending[3]>=8 && deck.count()>=23);
    }
}
#[test]fn deck_keeps_main_stair_line_open(){
    for v in shore::PLAN.iter(){
        for x in [0.,3.13,-3.13]{
            assert!(shore::lateral([x,43.,4.45],v.spot.p,v.end)>square(2.))
        }
    }
}


#[test]
fn stalled_leg_tests_a_shorter_path_and_finishes_only_after_the_real_goal(){
    let (mut w,mut g,p,id)=walker();
    let v=&shore::PLAN[0];
    g.maintain(&mut w,p,14,4000,0,false);
    g.maintain(&mut w,p,14,7300,0,false);
    assert!(w.logs.contains(&c"deck sample under 20 cm"));
    g.maintain(&mut w,p,14,32000,0,false);
    g.maintain(&mut w,p,14,46000,0,false);
    assert_eq!(w.walks.len(),2);
    assert_eq!(w.walks[1].1,[-15.5,46.,4.45]);
    assert!(w.walks[1].3<v.timeout);
    w.edit(id).p=w.walks[1].1;
    g.maintain(&mut w,p,14,51000,0,false);
    assert!(w.logs.contains(&c"observed short leg"));
    assert!(!w.logs.contains(&c"observed arrival") && !g.reverse);
    g.maintain(&mut w,p,14,69000,0,false);
    assert_eq!(w.walks[2].1,v.end);
    w.edit(id).p=v.end;
    g.maintain(&mut w,p,14,80000,0,false);
    assert!(w.logs.contains(&c"observed arrival") && g.reverse && !g.short_used);
}

#[test]
fn double_stall_rests_only_at_a_clear_origin_no_repeat_walk(){
    for mode in 0..6{
        let (mut w,mut g,mut p,id)=walker();
        for t in [4000,32000,46000,62000] {g.maintain(&mut w,p,14,t,0,false)}
        assert!(g.resting);
        match mode {
            1=>w.unknown=true,
            2=>w.edit(id).calm=false,
            3=>p.p=w.actor(id).p,
            4=>w.edit(id).p[0]+=0.4,
            5=>w.edit(id).model+=1,
            _=>{}
        }
        for t in [73000,75000,100000,200000] {g.maintain(&mut w,p,14,t,0,false)}
        assert_eq!(w.walks.len(),2);
        assert_eq!(w.count("idle"),if mode==0 {2}else{0},"mode {mode}");
        assert!(!w.logs.contains(&c"observed activity"));
        assert!(!w.logs.contains(&c"observed arrival"));
    }
}

#[test]
fn no_short_retry_through_a_guest_or_player(){
    let (mut w,mut g,p,_)=walker();
    for t in [4000,32000] {g.maintain(&mut w,p,14,t,0,false)}
    g.maintain(&mut w,patio([-17.,46.,4.45]),14,47000,0,false);
    assert_eq!(w.walks.len(),1);
    w.add(&Spot{p:[-15.5,46.,4.45],..shore::PLAN[0].spot},false);
    g.maintain(&mut w,p,14,52000,0,false);
    assert_eq!(w.walks.len(),1);
}

#[test]
fn partial_progress_never_turns_a_guest_back_to_a_probe(){
    let (mut w,mut g,p,id)=walker();
    g.maintain(&mut w,p,14,4000,0,false);
    w.edit(id).p[0]+=6.;
    for t in [7500,32000,47000] {g.maintain(&mut w,p,14,t,0,false)}
    assert_eq!(w.walks[1].1,shore::PLAN[0].end);
    assert!(w.logs.contains(&c"deck sample advancing"));
    assert!(!w.logs.contains(&c"observed arrival"));
}

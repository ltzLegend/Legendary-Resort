impl leisure::Recline for Mock{
    // Earlier PE02 tests run against their fully furnished map fixture.
    fn ledges_installed(&self)->bool{!self.no_ledge_mesh}
}

mod leisure_tests{
    use super::*;
    use crate::leisure::{Leisure,PLACES,LIMIT,Kind};
    fn approach_place(k:&str,dx:f32,dd:f32)->Player{
        let [x,d,_]=PLACES.iter().find(|r|r.key==k).unwrap().s.p;
        Player{p:[x+dx,d+dd,4.45],..approach(0)}
    }
    #[test]
    fn pool_b_first_aligned_deadline_sample_still_needs_repeat_pose_proof(){
        for (age,dz) in [(6906u32,-0.04122),(10810,-0.05091),(12000,-0.051)]{
            let i=PLACES.iter().position(|r|r.key=="TB-2").unwrap();
            let s=PLACES[i].s;
            let mut w=Mock{upright:true,..Mock::default()};
            let id=w.add(&s,true);
            let start=u32::MAX-200;
            let mut step=leisure::hold41h::<Mock>(i,id,approach_place("TB-2",10.,0.),start);
            w.edit(id).p[2]+=1.;
            assert_eq!(step(&mut w,start),(true,false,false));
            w.edit(id).p[2]=s.p[2]+dz;
            let now=start.wrapping_add(age);
            assert_eq!(step(&mut w,now),(true,true,false));
            assert_eq!(step(&mut w,now+100),(true,true,false));
            assert_eq!(w.count("idle"),1);
            assert_eq!(w.count("show"),0);
            w.edit(id).p[2]=s.p[2]-1.045;
            w.edit(id).animation=Some(s.action);
            assert_eq!(step(&mut w,now+1300),(true,true,false));
            assert_eq!(step(&mut w,now+1659),(true,true,false));
            assert_eq!(step(&mut w,now+1660),(true,true,true));
            assert_eq!(w.count("show"),1);
        }
    }
    #[test]
    fn pool_b_does_not_relax_vacancy_identity_fit_or_time(){
        for case in 0..11 {
            let key=if case==8{"TA-1"}else{"TB-1"};
            let i=PLACES.iter().position(|r|r.key==key).unwrap();
            let s=PLACES[i].s;
            let mut w=Mock::default();
            let id=w.add(&s,true);
            let mut p=approach_place(key,10.,0.);
            let mut age=10810;
            match case{
                0=>w.unknown=true,
                1=>{w.add(&s,false);},
                2=>w.edit(id).p[2]+=1.,
                3=>w.edit(id).p[0]+=0.233,
                4=>w.edit(id).calm=false,
                5=>w.edit(id).visible=true,
                6=>p.p=s.p,
                7=>age=12001,
                8=>{},
                9=>w.no_ledge_mesh=true,
                _=>w.edit(id).model^=1,
            }
            let mut step=leisure::hold41h::<Mock>(i,id,p,0);
            let (_,sent,shown)=step(&mut w,age);
            assert!(!sent && !shown,"case {case}");
            assert_eq!(w.count("idle")+w.count("show"),0);
            if case==1 || case==0{assert!(w.logs.contains(&c"pool B late vacancy unconfirmed"))}
            if case==7{assert_eq!(w.count("remove"),1)}
        }
    }
    #[test]
    fn pool_b_hidden_timeout_can_wake_only_on_approach_with_fresh_vacancy(){
        for blocked in [false,true]{
            let (mut seats,mut r,mut w)=scene();
            let cap=r.limit()-1;
            let s=PLACES.iter().find(|v|v.key=="TB-2").unwrap().s;
            for site in PLACES.iter().filter(|q|q.key!="TB-2"){w.add(&site.s,false);}
            let far=approach_place("TB-2",0.,-30.);
            let near=approach_place("TB-2",0.,-11.);
            for t in (0..=400).step_by(40){
                if seats.tick(&mut r,&mut w,far,14,t,cap){
                    w.actors.last_mut().unwrap().p[2]+=1.;
                }
            }
            assert_eq!(w.attempts,1);
            seats.tick(&mut r,&mut w,far,14,9100,cap);
            assert_eq!(w.count("remove"),1);
            assert_eq!(w.count("idle")+w.count("show"),0);
            for t in (9200..11299).step_by(40){seats.tick(&mut r,&mut w,near,14,t,cap);}
            for t in (11300..16100).step_by(40){seats.tick(&mut r,&mut w,far,14,t,cap);}
            assert_eq!(w.attempts,1);
            // A short approach, return to the original distance, then
            // approach again. The second approach must recheck twice.
            seats.tick(&mut r,&mut w,near,14,16200,cap);
            seats.tick(&mut r,&mut w,far,14,16300,cap);
            seats.tick(&mut r,&mut w,near,14,16700,cap);
            seats.tick(&mut r,&mut w,near,14,16860,cap);
            assert_eq!(w.attempts,1);
            if blocked {w.add(&s,false);}
            seats.tick(&mut r,&mut w,near,14,16900,cap);
            assert_eq!(w.attempts,if blocked{1}else{2});
            assert_eq!(w.count("show"),0);
        }
    }
    #[test]
    fn pool_b_timing_does_not_extend_submitted_tasks_or_bypass_near_failures(){
        let i=PLACES.iter().position(|r|r.key=="TB-1").unwrap();
        let s=PLACES[i].s;
        let p=approach_place("TB-1",10.,0.);
        let mut w=Mock::default();
        let id=w.add(&s,true);
        let mut step=leisure::hold41h::<Mock>(i,id,p,0);
        assert_eq!(step(&mut w,10810),(true,true,false));
        assert_eq!(step(&mut w,10810+18001),(false,false,false));
        assert_eq!(w.count("show"),0);
        assert!(!w.logs.contains(&c"pool B placement missed, recheck on approach"));
        let id=w.add(&s,true);
        w.edit(id).p[2]+=1.;
        let mut step=leisure::hold41h::<Mock>(i,id,p,0);
        assert_eq!(step(&mut w,10810),(false,false,false));
        assert!(!w.logs.contains(&c"pool B placement missed, recheck on approach"));
    }
    #[test]
    fn absent_pe02_keeps_all_ten_empty_and_preserves_beds(){
        let mut ledges=0;
        let mut beds=0;
        for place in &PLACES{
            let (mut group,mut r,mut w)=scene();
            w.no_ledge_mesh=true;
            let p=approach_place(place.key,-9.,-8.);
            for t in (0..=5500).step_by(40){group.tick(&mut r,&mut w,p,14,t,0);respond(&mut w);}
            assert!(w.actors.iter().all(|a|!PLACES.iter().any(|x|
                x.kind==Kind::Ledge && gap(a.p,x.s.p)<square(0.10))));
            if place.kind==Kind::Ledge{ledges+=1}else{
                beds+=1;
                assert!(group.visible()>0,"no bed active near {}",place.key);
            }
        }
        assert_eq!((ledges,beds),(10,36));
    }
    #[test]
    fn sdk_height_correction_is_limited_to_verified_chairs_and_beds(){
        let seats=players::furniture();
        assert_eq!(seats.len(),114);
        for s in seats{
            assert!((guest_spawn_z(s)+1.-1.045-s.p[2]).abs()<0.00001);
            let mut wrong=*s;
            wrong.action=0;
            assert_eq!(guest_spawn_z(&wrong),wrong.p[2]+1.045);
        }
        for s in SPOTS.iter().chain(PLACES.iter().filter(|p|p.kind==Kind::Ledge).map(|p|&p.s)){
            assert_eq!(guest_spawn_z(s),s.p[2]+1.045)
        }
    }
    #[test]
    fn bed41j_only_exact_pad_requests_compensate_the_observed_sdk_metre(){
        let mut count=0;
        for r in PLACES.iter().filter(|r|r.kind!=Kind::Ledge){
            for backup in [false,true]{
                let mut s=r.s;
                if backup{s.models.swap(0,1)}
                if s.action==0xE2BCA31D{s.yaw-=core::f32::consts::PI.copysign(s.yaw)}
                assert!((guest_spawn_z(&s)+1.-1.045-r.reference[2]).abs()<0.00001);
                for what in 0..5{
                    let mut bad=s;
                    match what{
                        0=>bad.action=0,1=>bad.id=c"other",2=>bad.models[0]=1,
                        3=>{bad.p[2]+=0.05;bad.at=bad.p;},_=>bad.role=Role::Dealer,
                    }
                    assert_eq!(guest_spawn_z(&bad),bad.p[2]+1.045)
                }
                count+=1;
            }
        }
        assert_eq!(count,72)
    }

    #[test]
    fn bed41j_checks_real_head_end_height_and_pillow_clearance(){
        let mut water=0;
        for r in PLACES.iter().filter(|r|r.kind!=Kind::Ledge){
            let [x,d,z]=r.s.p;let [u,v]=r.axis;
            let bone=|a:f32,b:f32,h:f32|[x+a*u-b*v,d+a*v+b*u,z+h];
            assert!(r.accepts_head(bone(-0.57,0.,0.14)));
            for q in [bone(0.57,0.,0.14),bone(-0.57,0.,1.56),
                      bone(-0.57,0.,-0.06),bone(-0.57,0.21,0.14),
                      bone(-0.57,0.,f32::NAN)]{assert!(!r.accepts_head(q))}
            if r.kind==Kind::Water{
                // Recover the artist's original x,d basis from the new diagonal.
                let (a,b)=(0.5*u+0.8660254*v,0.5*v-0.8660254*u);
                let dx=x-r.reference[0];let dd=d-r.reference[1];
                assert!((a*dx+b*dd-0.23).abs()<0.0001);
                assert!((b*dx-a*dd-0.14).abs()<0.0001);
                assert!(!r.accepts_head(bone(-0.60,0.15,0.14))); // pillow
                assert!(!r.accepts_head(bone(-0.76,0.,0.14))); // mattress edge
                water+=1
            }
        }
        assert_eq!(water,5)
    }

    #[test]
    fn bed41j_one_accepted_retry_can_settle_after_old_expiry_across_wrap(){
        for key in ["W4","W5","C01","C03"]{
            let i=PLACES.iter().position(|r|r.key==key).unwrap();
            let s=PLACES[i].s;
            let mut w=Mock{recoverable:true,..Mock::default()};
            let id=w.add(&s,true);w.edit(id).away=true;
            let start=u32::MAX-17000;
            let mut step=leisure::hold41h::<Mock>(i,id,approach_place(key,10.,0.),start);
            let tick=|elapsed|start.wrapping_add(elapsed);
            assert_eq!(step(&mut w,tick(0)),(true,true,false));
            assert_eq!(step(&mut w,tick(11100)),(true,true,false));
            assert_eq!(w.count("recovery"),1);
            w.edit(id).animation=None; // accepted, still waiting on native activity
            for ms in [18001,22300,23800]{
                assert_eq!(step(&mut w,tick(ms)),(true,true,false));
            }
            assert_eq!(w.count("show"),0);assert_eq!(w.count("recovery"),1);
            w.edit(id).animation=Some(s.action);w.edit(id).p[2]-=0.88;
            assert_eq!(step(&mut w,tick(24000)),(true,true,false));
            assert_eq!(step(&mut w,tick(24400)),(true,true,true));
            assert_eq!(w.count("show"),1);
        }
    }

    #[test]
    fn bed41j_no_unbounded_retries_or_extension_for_refused_tasks(){
        let i=PLACES.iter().position(|r|r.key=="W4").unwrap();
        let s=PLACES[i].s;
        for ok in [true,false]{
            let mut w=Mock{recoverable:ok,..Mock::default()};
            let id=w.add(&s,true);
            let mut step=leisure::hold41h::<Mock>(i,id,approach_place("W4",10.,0.),0);
            assert_eq!(step(&mut w,0),(true,true,false));
            assert_eq!(step(&mut w,11000),(true,true,false));
            w.edit(id).animation=None;
            let limit=if ok{29000}else{18000};
            assert_eq!(step(&mut w,limit),(true,true,false));
            assert_eq!(step(&mut w,limit+1),(false,false,false));
            assert_eq!(w.count("show"),0);
            assert_eq!(w.count("recovery"),ok as usize);
            assert_eq!(w.count("remove"),1);
        }
    }
    #[test]
    fn chaise41m_late_recovery_requires_a_stable_reclining_guest(){
        for key in ["TA-1","TA-2","TC-1","TC-2"]{
            let i=PLACES.iter().position(|r|r.key==key).unwrap();
            let s=PLACES[i].s;
            let mut w=Mock{recoverable:true,upright:true,..Mock::default()};
            let id=w.add(&s,true);
            let start=u32::MAX-17000;
            let mut step=leisure::hold41h::<Mock>(i,id,approach_place(key,10.,0.),start);
            let tick=|ms|start.wrapping_add(ms);
            assert_eq!(step(&mut w,tick(0)),(true,true,false));
            assert_eq!(step(&mut w,tick(11200)),(true,true,false));
            assert_eq!(w.count("recovery"),1);
            // Accepted at 11.2 s, but no animation at the original deadline.
            w.edit(id).animation=None;
            for ms in [18001,22300,22800]{
                assert_eq!(step(&mut w,tick(ms)),(true,true,false));
            }
            // Even an active task while standing must remain masked.
            w.edit(id).animation=Some(s.action);
            for ms in [23000,23500]{
                assert_eq!(step(&mut w,tick(ms)),(true,true,false));
            }
            w.edit(id).p[2]=s.p[2]-1.045;
            assert_eq!(step(&mut w,tick(24000)),(true,true,false));
            assert_eq!(step(&mut w,tick(24359)),(true,true,false));
            assert_eq!(step(&mut w,tick(24360)),(true,true,true));
            assert_eq!(w.count("recovery"),1);
            assert_eq!(w.count("show"),1);
        }
    }

    #[test]
    fn chaise41m_accepted_retry_is_bounded_and_a_refusal_gets_no_extra_time(){
        let i=PLACES.iter().position(|r|r.key=="TA-1").unwrap();
        for accepted in [false,true]{
            let mut w=Mock{recoverable:accepted,..Mock::default()};
            let id=w.add(&PLACES[i].s,true);
            let mut step=leisure::hold41h::<Mock>(i,id,approach_place("TA-1",10.,0.),0);
            assert_eq!(step(&mut w,0),(true,true,false));
            assert_eq!(step(&mut w,11200),(true,true,false));
            w.edit(id).animation=None;
            let last=if accepted{29200}else{18000};
            for ms in (11400..=last).step_by(200){
                assert_eq!(step(&mut w,ms),(true,true,false));
            }
            assert_eq!(step(&mut w,last+1),(false,false,false));
            assert_eq!(w.count("recovery"),accepted as usize);
            assert_eq!(w.count("show"),0);
            assert_eq!(w.count("remove"),1);
        }
    }
    fn respond(w:&mut Mock){
        for actor in w.actors.iter_mut().filter(|a|a.created_here&&a.alive==Some(true)){
            if w.events.contains(&(actor.id,"idle")){
                let a=&PLACES.iter().find(|q|gap(q.s.p,actor.p)<0.01).unwrap().s;
                actor.animation=Some(a.action);
                // The engine origin follows the pelvis down, while World::feet
                // keeps subtracting the standing offset.
                actor.away=true;actor.p[2]=a.p[2]-0.88
            }
        }
    }
    fn scene()->(Leisure,Room,Mock){
        (Leisure::default(),Room::default(),Mock::default())
    }
    #[test]
    fn covered_places_match_both_cabana_models_and_all_pe02_sites(){
        let mut stats=[0;3];
        let mut poses=std::collections::BTreeSet::new();
        let mut actors=std::collections::BTreeSet::new();
        for (i,r) in PLACES.iter().enumerate(){
            let s=&r.s;
            let (_,k,p)=*amenities::CONTACTS.iter().find(|q|q.0==r.key).unwrap();
            assert!(gap(r.reference,p)<square(0.0002)&&(r.reference[2]-p[2]).abs()<0.0002);
            assert!(leisure::near(s.p));
            assert!(!leisure::near([s.p[0],s.p[1],12.03]));
            let max=match r.kind{
                Kind::Ledge=>{
                    assert_eq!(k,amenities::Kind::Chaise);
                    assert!((s.p[2]-p[2]+0.095).abs()<0.001);
                    assert_eq!(s.action,0x18171368);stats[2]+=1;0.001
                }
                Kind::Land=>{stats[0]+=1;0.141}
                Kind::Water=>{stats[1]+=1;0.433}
            };
            if r.kind!=Kind::Ledge{
                assert_eq!(k,amenities::Kind::Bed);
                assert_eq!(s.p[2],p[2]);
                assert!(matches!(s.action,0xB8843E57|0xE2BCA31D))
            }
            assert!(gap(s.p,p)<square(max));
            poses.insert(s.action);actors.insert(s.models[0]);
            let [x,y]=r.axis;
            assert!((C*x-S*y+s.yaw.sin()).abs()<0.0001);
            assert!((-S*x-C*y-s.yaw.cos()).abs()<0.0001);
            assert!(shore::PLAN.iter().any(|visit|visit.spot.models.contains(&s.models[1])));
            for a in [-0.83,0.,0.83]{
                let end=[s.p[0]+a*x,s.p[1]+a*y,s.p[2]];
                for walk in &shore::PLAN{
                    assert!(shore::lateral(end,walk.spot.p,walk.end)>square(1.22),"{} {:?}",r.key,walk.spot.id)
                }
            }
            for prev in &PLACES[..i]{
                assert_ne!(prev.key,r.key);assert_ne!(prev.s.id,s.id);
                assert!(gap(prev.s.p,s.p)>square(1.49));
                if gap(prev.s.p,s.p)<square(8.){
                    assert_ne!(prev.s.models[0],s.models[0],"{} {}",prev.key,r.key)
                }
            }
        }
        assert_eq!(stats,[31,5,10]);
        assert_eq!(poses.len(),3);assert!(actors.len()>=17)
    }
    #[test]
    fn arrival_grace_repeated_pose_proof_and_offscreen_release(){
        for name in ["TA-1","C05","W2","TL-2"]{
            let (mut group,mut r,mut w)=scene();
            let p=approach_place(name,-9.,-8.);
            let cap=r.limit()-1;
            for t in (0..=800).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
            assert_eq!(group.count(),1);assert_eq!(w.count("idle"),1);
            assert_eq!(group.visible(),0);
            assert_eq!(w.count("show"),0);
            respond(&mut w);
            for t in (840..=1080).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
            assert_eq!(w.count("show"),0);
            w.actors[0].animation=None;
            group.tick(&mut r,&mut w,p,14,1120,cap);respond(&mut w);
            for t in (1160..=1440).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
            assert_eq!(w.count("show"),0);
            for t in (1480..=2200).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
            assert_eq!(group.visible(),1);
            assert_eq!(w.count("show"),1);
            w.actors[0].away=false;
            let far=Player{p:[0.,0.,12.03],..p};
            group.tick(&mut r,&mut w,far,4,2550,cap);
            assert_eq!(group.count(),1);
            w.actors[0].away=true;
            group.tick(&mut r,&mut w,far,4,2640,cap);
            assert_eq!(group.count(),0);
            assert_eq!(w.count("remove"),1);
            assert_eq!(w.walks.len(),0);
        }
    }
    #[test]
    fn measured_daybeds_and_chaises_can_all_hold_pose_without_teleporting(){
        for key in ["TA-1","TB-1","TC-2","TL-3","C13","C20","C29","W5","W2"]{
            let (mut group,mut r,mut w)=scene();
            let p=approach_place(key,3.,-12.);
            let mut last=None;
            for t in (0u32..6000).step_by(40){
                let now=(u32::MAX-840).wrapping_add(t);
                if group.tick(&mut r,&mut w,p,14,now,0){
                    if let Some(prev)=last{assert!(t-prev>=SPAWN_MS)}last=Some(t)
                }
                respond(&mut w);
                assert!(group.count()<=LIMIT);
            }
            let s=&PLACES.iter().find(|q|q.key==key).unwrap().s;
            assert!(w.actors.iter().any(|a|a.visible&&a.animation==Some(s.action)&&gap(a.p,s.p)<0.001),"{key}");
            assert_eq!(w.count("show"),group.visible());
            assert_eq!(group.count(),group.visible(),"{key}");
            assert_eq!(w.count("remove"),0);
            let retained=w.actors.iter().find(|a|gap(a.p,s.p)<0.001).unwrap().id;
            for t in (6000..13000).step_by(80){
                group.tick(&mut r,&mut w,Player{p:s.p,..p},15,t,0);respond(&mut w)
            }
            assert_eq!(w.actor(retained).alive,Some(true));
            assert_eq!(w.actor(retained).visible,true);
        }
    }
    #[test]
    fn no_standing_fallback_and_never_use_the_player_or_a_resident(){
        let (mut group,mut r,mut w)=scene();
        let cap=r.limit()-1;
        let p=approach_place("TB-1",0.,10.);
        let s=&PLACES.iter().find(|q|q.key=="TB-1").unwrap().s;
        let guest=w.add(s,false);
        for t in (0..=1000).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        assert_eq!(group.count(),1);
        assert!(gap(w.actors[1].p,s.p)>1.);
        assert!(w.events.iter().all(|(q,_)|*q!=guest));
        assert_eq!(w.count("idle"),1);
        let id=w.actors[1].id;
        let attempt=Player{who:id,..p};
        for t in (1040..9100).step_by(40){group.tick(&mut r,&mut w,attempt,14,t,cap);}
        assert_eq!(w.count("show")+w.count("remove"),0);
        w.edit(id).model^=2;
        group.tick(&mut r,&mut w,p,14,21000,cap);
        assert_eq!(w.count("show")+w.count("remove"),0);
        w.edit(id).model^=2;
        group.tick(&mut r,&mut w,p,14,21080,cap);
        assert_eq!(w.count("show"),0);
        assert_eq!(w.count("remove"),1);
        assert_eq!(w.actor(guest).alive,Some(true));
    }
    #[test]
    fn active_cap_can_follow_guests_from_cabanas_to_the_tanning_ledge(){
        let (mut group,mut r,mut w)=scene();
        let start=approach_place("C11",0.,5.);
        let dest=approach_place("TB-2",0.,11.);
        for t in (0..=6000).step_by(40){
            group.tick(&mut r,&mut w,start,14,t,0);respond(&mut w)
        }
        assert_eq!(group.count(),LIMIT);
        let s=PLACES.iter().find(|q|q.key=="TB-2").unwrap();
        assert!(w.actors.iter().all(|a|gap(a.p,s.s.p)>1.));
        for t in (6080..=12500).step_by(40){
            group.tick(&mut r,&mut w,dest,14,t,0);respond(&mut w);
            assert!(group.count()<=LIMIT)
        }
        assert!(w.actors.iter().any(|a|a.alive==Some(true)&&a.visible&&gap(a.p,s.s.p)<0.001));
    }
    #[test]
    fn alternate_cast_still_requires_a_real_reclining_pose(){
        let (mut group,mut r,mut w)=scene();
        // Occupy every other place first, so the only qualifying
        // vacancy remains the one that initially refused the model.
        for site in PLACES.iter().filter(|q|q.key!="TL-3"){w.add(&site.s,false);}
        let p=approach_place("TL-3",0.,-12.);
        let cap=r.limit()-1;
        w.spawn_fails=true;
        for t in (0..=1600).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        assert_eq!(group.count(),0);
        w.spawn_fails=false;
        for t in (1640..=4000).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        assert_eq!(group.count(),1);
        let chosen=w.actors.iter().find(|a|a.created_here).unwrap();
        let site=PLACES.iter().find(|q|gap(q.s.p,chosen.p)<0.001).unwrap();
        assert_eq!(chosen.model,site.s.models[1]);
        assert_eq!(w.count("show"),0);
        respond(&mut w);
        for t in (4040..=4900).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        assert_eq!(group.visible(),1);
    }
    #[test]
    fn blocked_ends_lost_queries_zone_and_shared_budget_hold(){
        let (mut group,mut r,mut w)=scene();
        let p=approach_place("TA-2",0.,11.);
        let cap=r.limit();
        for t in (0..800).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        assert_eq!(w.attempts,0);
        w.unknown=true;
        for t in (800..1600).step_by(40){group.tick(&mut r,&mut w,p,14,t,0);}
        assert_eq!(w.attempts,0);
        w.unknown=false;
        for s in &PLACES{
            let mut tip=s.s;
            tip.p[0]+=1.38*s.axis[0];tip.p[1]+=1.38*s.axis[1];tip.p[2]-=0.69;
            w.add(&tip,false);
        }
        for t in (1600..8600).step_by(40){group.tick(&mut r,&mut w,p,14,t,0);}
        assert_eq!(w.attempts,0);assert!(w.events.is_empty());
        assert!(!leisure::near([p.p[0],p.p[1],12.03]))
    }
    #[test]
    fn cannot_reveal_a_drifting_interrupted_or_obstructed_pose(){
        let (mut group,mut r,mut w)=scene();
        let p=approach_place("C30",0.,-12.);
        let cap=r.limit()-1;
        for t in (0..=800).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        assert_eq!(group.count(),1);respond(&mut w);
        let id=w.actors[0].id;let orig=w.actor(id).p;
        w.edit(id).p[0]+=1.;
        for t in (840..=1800).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        w.edit(id).p=orig;w.edit(id).calm=false;
        for t in (1840..=2700).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        w.edit(id).calm=true;w.unknown=true;
        for t in (2800..=3500).step_by(40){group.tick(&mut r,&mut w,p,14,t,cap);}
        assert_eq!(w.count("show"),0);
        assert_eq!(w.actor(id).alive,Some(false));
    }
}

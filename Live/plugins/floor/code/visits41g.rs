// The actor registry simulates a working task API. Geometry, controller order,
// rosters, vacancy rules, budgets, retention and the timer are production code.
// These tests cannot prove visual quality or native availability.
#[derive(Default)]
struct Arrivals{
    w:Mock,room:Room,staff:dealers::Shift,out:visitors::Outside,
    gate:population::LoadGate, last:Option<u32>, now:u32, high:usize,
}
impl Arrivals{
    fn step(&mut self,deck:&mut shore::Deck,g:&mut players::Players,q:V,f:[f32;2],h:u32){
        self.now=self.now.wrapping_add(20);
        let t=self.now;let p=Player{p:q,f,..patio(q)};
        if !self.gate.ready(p.who,t,true){return}
        let w=&mut self.w;
        w.advance_swimmers(t);
        for a in &mut w.actors{
            if a.alive!=Some(true){continue}
            let delta=gap(q,a.p);
            a.away=delta>square(58.) || (a.p[0]-q[0])*f[0]+(a.p[1]-q[1])*f[1]<0. || separated(q,a.p) || (a.p[2]-q[2]).abs()>3.;
            if a.animation.is_none() && w.events.contains(&(a.id,"idle")){
                a.animation=players::furniture().iter().chain(leisure::PLACES.iter().map(|u|&u.s))
                    .chain(SPOTS.iter()).find(|s|s.p==a.p).map(|s|s.action);
            }
        }
        visitors::stage(&self.room,&self.staff,g,None);
        let before=w.attempts;
        let yielded=self.out.tick(&mut self.room,w,p,h,t,deck,&mut self.staff,g,true,None);
        if before!=w.attempts{
            assert!(yielded && w.attempts==before+1);
            if let Some(last)=self.last{assert!(t.wrapping_sub(last)>=SPAWN_MS)}
            self.last=Some(t);
        }
        let live=w.actors.iter().filter(|a|a.created_here&&a.alive==Some(true)).count();
        let booked=deck.count()+self.out.loungers.count()+self.out.pool.count()+g.count()+
            self.room.slots.iter().filter(|a|a.own).count()+self.staff.owned().iter().filter(|a|a.valid()).count();
        assert_eq!(booked,live,"count mismatch at {q:?}");
        assert!(live<=MAX+headroom(),"shared limit exceeded at {q:?}: {live}");
        // the room beyond the usual is only ever for those of the lobby who still stand behind him
        let lobby=self.room.slots.iter().zip(SPOTS.iter()).filter(|(k,s)|k.own&&population::entrance(s.p)).count();assert!(live-lobby.min(live)<=MAX,"more than the floor's own at {q:?}: {live} with {lobby} of the lobby");
        self.high=self.high.max(live);
    }
    fn snapshot(&self,g:&players::Players,label:&str)->[usize;7]{
        let [slots,tables]=g.observed(self.now);
        let mut counts=[slots,tables,0,0,0,self.out.pool.visible(),0];
        for a in &self.w.actors{
            if !a.visible||a.alive!=Some(true){continue}
            if let Some(place)=leisure::PLACES.iter().find(|l|l.s.p==a.p){
                assert_eq!(a.animation,Some(place.s.action));
                counts[match place.kind{leisure::Kind::Land=>2,leisure::Kind::Water=>3,leisure::Kind::Ledge=>4}]+=1
            }
            if self.staff.owned().contains(&a.id){counts[6]+=1}
        }
        println!("41Q simulated {label} slots {} tables {} cabanas {} overwater {} ledge {} swimming {} dealers {} peak {}",
          counts[0],counts[1],counts[2],counts[3],counts[4],counts[5],counts[6],self.high);
        counts
    }
}
#[test]
fn visits41g_lobby_threshold_pit_and_return(){
    for h in [14,22]{
        let mut deck_roster=[shore::Guest::default();shore::PLAN.len()];
        let mut deck=shore::Deck::new(&mut deck_roster);
        let mut g=players::EMPTY;
        let mut a=Arrivals{now:u32::MAX-16_000,..Arrivals::default()};
        for i in 0..=1050{
            let x=4.+i as f32*0.04;
            a.step(&mut deck,&mut g,[x,14.,7.03],[1.,0.],h);
        }
        let at=a.snapshot(&g,"casino doorway");
        assert!(at[0]>=6 && at[1]>=3 && at[6]>=3);
        for i in 0..=600{
            a.step(&mut deck,&mut g,[46.+i as f32*0.04,14.-i as f32*0.01,7.03],[1.,0.],h);
        }
        let at=a.snapshot(&g,"main pit");
        assert!(at[0]>=8 && at[1]>=6 && at[6]>=5);
        for i in 0..=120{
            a.step(&mut deck,&mut g,[70.-i as f32*0.04,8.,7.03],[-1.,0.],h);
        }
        let at=a.snapshot(&g,"look back");
        assert!(at[0]>=6 && at[1]>=5);
    }
}
#[test]
fn visits41g_terrace_to_pool_and_overwater(){
    let mut deck_roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut deck_roster);
    let mut g=players::EMPTY;
    let mut a=Arrivals::default();
    for i in 0..=900{
        let d=19.+i as f32*0.05;
        let z=7.03-2.58*((d-28.)/14.).clamp(0.,1.);
        a.step(&mut deck,&mut g,[4.,d,z],[0.,1.],14);
    }
    let stats=a.snapshot(&g,"pool A");
    assert!(stats[2]>=1 && stats[4]>=1 && stats[5]>=2 && deck.count()>4);
    for i in 0..=1250{
        let p=i as f32/1250.;
        a.step(&mut deck,&mut g,[4.-22.*p,64.+60.*p,4.45],[0.,1.],14);
    }
    let stats=a.snapshot(&g,"W4 approach");
    assert!(stats[3]>=1 && stats[5]>=1);
}

#[test]
fn visits41g_full_floor_to_private_rooms(){
    let mut deck_roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut deck_roster);
    let mut g=players::EMPTY;
    let mut a=Arrivals::default();
    for _ in 0..600{
        a.step(&mut deck,&mut g,[66.,7.,7.03],[1.,0.],21);
    }
    a.snapshot(&g,"pre-stairs");
    for i in 0..=360{
        let f=i as f32/360.;
        a.step(&mut deck,&mut g,[64.,0.1-5.7*(std::f32::consts::PI*f).sin(),7.03+5.*f],[0.,if f<0.5{-1.}else{1.}],21);
    }
    for i in 0..=155{
        a.step(&mut deck,&mut g,[64.+i as f32*0.04,0.1,12.03],[1.,0.],21);
    }
    a.snapshot(&g,"private threshold");
    let on_floor=|a:&Arrivals,tables:bool|a.w.actors.iter().filter(|actor|
        actor.alive==Some(true)&&actor.visible&&actor.p[2]>11. && players::furniture().iter()
            .any(|s|s.p==actor.p && s.id.to_bytes().starts_with(b"P")==tables && actor.animation==Some(s.action))).count();
    assert!(on_floor(&a,true)>=3,"private tables were empty");
    for i in 0..=400{
        a.step(&mut deck,&mut g,[70.2-i as f32*0.04,0.1,12.03],[-1.,0.],21);
    }
    a.snapshot(&g,"private banks");
    assert!(on_floor(&a,false)>=4,"private slot banks were empty");
    for i in 0..=260{
        a.step(&mut deck,&mut g,[54.2+i as f32*0.04,0.1,12.03],[1.,0.],21);
    }
    for i in 0..=360{
        let f=i as f32/360.;
        a.step(&mut deck,&mut g,[64.,0.1-5.7*(std::f32::consts::PI*f).sin(),12.03-5.*f],[0.,if f<0.5{-1.}else{1.}],21);
    }
    a.snapshot(&g,"downstairs landing");
    let low=|tables:bool|a.w.actors.iter().filter(|actor|
        actor.alive==Some(true)&&actor.visible&&actor.p[2]<8. && players::furniture().iter()
            .any(|s|s.p==actor.p && s.id.to_bytes().starts_with(b"P")==tables && actor.animation==Some(s.action))).count();
    assert!(low(true)>=3,"downstairs tables were empty");
    assert!(low(false)>=4,"downstairs banks were empty");
}

#[test]
fn visits41g_upright_body_is_hidden_even_when_task_reports_active(){
    let mut roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut roster);
    let mut g=players::EMPTY;
    let mut a=Arrivals::default();
    a.w.upright=true;
    for i in 0..775{
        let q=if i<440{[66.,7.,7.03]}else{[4.,64.,4.45]};
        a.step(&mut deck,&mut g,q,[1.,0.],14);
        assert_eq!(g.observed(a.now),[0,0]);
        assert_eq!(a.out.loungers.visible(),0);
        assert!(!a.w.actors.iter().any(|x|x.visible && x.alive==Some(true) &&
            (players::furniture().iter().any(|s|s.p==x.p) || leisure::PLACES.iter().any(|s|s.s.p==x.p))));
    }
    assert!(a.w.logs.contains(&c"seat requested")&&a.w.logs.contains(&c"lounger requested"));
}

#[test]
fn visits41g_silent_task_recovers_once_on_mark_then_proves_pose(){
    for outdoor in [false,true]{
        let mut w=Mock{recoverable:true,..Mock::default()};
        let mut r=Room::default();
        let mut g=players::EMPTY;
        let mut u=leisure::Leisure::default();
        let p=patio(if outdoor{[4.,64.,4.45]}else{[65.,6.,7.03]});
        for t in (0..16500).step_by(40){
            if outdoor{u.tick(&mut r,&mut w,p,14,t,0);}
            else{g.tick(&mut r,&mut w,p,t,0);}
            for a in &w.actors{
                if a.visible{assert!(a.animation.is_some()&&w.events.contains(&(a.id,"recovery")))}
            }
            if t<11000{assert_eq!(w.count("show"),0)}
        }
        assert!(w.count("recovery")>=1 && w.count("show")>=1);
        for a in &w.actors{
            assert!(w.events.iter().filter(|e|**e==(a.id,"recovery")).count()<=1)
        }
    }
}
#[test]
fn visits41g_preserves_occupied_visible_and_unrelated_tasks(){
    let s=&players::chairs()[0];
    for case in 0..7{
        let mut w=Mock{recoverable:true,..Mock::default()};
        let id=w.add(s,true);
        let mut p=patio([s.p[0]+5.,s.p[1],s.p[2]]);
        match case{
            0=>w.edit(id).visible=true,
            1=>w.edit(id).animation=Some(1234),
            2=>w.edit(id).calm=false,
            3=>w.edit(id).p[2]+=0.48,
            4=>p.who=id,
            5=>{w.add(s,false);},
            _=>p.p=s.p,
        }
        assert!(!w.recover_pose(id,s,p));
        assert!(w.events.is_empty())
    }
}

#[test]
fn visits41g_primary_target_is_the_correct_cushion_not_another_seat(){
    for s in players::furniture(){
        let a=raised_seat(s).unwrap();
        let ground=world(s.p);
        assert_eq!(gap(a,ground),0.);
        let mark=motions::MARKS.iter().find(|m|m.foot==s.p).unwrap();
        assert_eq!(mark.yaw,s.yaw);
        assert_eq!(a[2],s.p[2]+mark.cushion);
        assert!(raised_seat(&Spot{action:0,..*s}).is_none())
    }
    assert!(leisure::PLACES.iter().all(|p|raised_seat(&p.s).is_none()))
}

#[test]
fn visits41g_extra_routes(){
 for (speed,ms) in [(1.6,0),(2.0,220),(3.6,0),(4.8,220),(6.0,320)]{
    let mut deck_roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut deck_roster);
    let mut g=players::EMPTY;
    let mut a=Arrivals::default();
    let mut next=0;
    let mut threshold=false;
    for i in 0..2000{
        let x=4.+i as f32*0.02*speed;
        if !threshold && x>=46.0{
            let [slots,tables,_,_,_,_,staff]=a.snapshot(&g,&format!("door {speed}m/s spawn gap {ms}ms"));
            threshold=true;
            assert!(slots>=2&&staff>=1&&slots+tables+staff>=7);      // eight until the residents were no longer waited for (29 December 2026); three makers bring them three times as fast as this one does
            if speed<=2.0{assert!(slots>=8&&slots+tables>=18&&tables>=6&&staff>=2)}      // eight at the tables until every table got its dealer (31 Dec 2026); three until 24 Dec 2026; the two beside the podium come first now
            if speed<=4.8{assert!(slots>=4&&slots+tables+staff>=14&&staff>=2)}     // the dealers come first since 25 Dec 2026
        }
        if x>=66.{break}
        if i<next{a.now=a.now.wrapping_add(20);continue}
        let old=a.w.attempts;
        a.step(&mut deck,&mut g,[x,14.,7.03],[1.,0.],14);
        if a.w.attempts!=old{next=i+1+ms/20}
    }
    a.snapshot(&g,&format!("central aisle {speed}m/s spawn gap {ms}ms"));
 }
}

/// 30 Dec 2026, measured in the game: he stood in the hall between the lobby and the floor with his back to the floor until the lobby
/// was full, then ran to the tables at five metres a second. Nobody was made for the floor until he stood at its edge. Now the floor
/// is made while he is on his way, and those of the lobby who are far behind him go first.
#[test]
fn visits41g_the_floor_is_ready_when_he_runs_in_from_a_full_lobby(){
    let mut deck_roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut deck_roster);
    let mut g=players::EMPTY;
    let mut a=Arrivals::default();
    let count=|a:&Arrivals|{let mut n=[0usize;2];for x in &a.w.actors{if x.alive!=Some(true){continue}
        if population::entrance(x.p){n[0]+=1}else if x.p[0]>=46.&&(x.p[2]-7.03).abs()<0.6{n[1]+=1}}n};
    for _ in 0..2250{a.step(&mut deck,&mut g,[20.,13.5,7.03],[-1.,0.],14)}
    let [lobby,floor]=count(&a);println!("41Q simulated after 45 s in the hall, his back to the floor: lobby {lobby}, floor {floor}");
    assert!(lobby>=30&&floor<=24,"{lobby} {floor}");
    let (mut at,mut marks,mut told,mut leg)=([20f32,13.5],vec![30u32,46,58,70],vec![],0);
    for _ in 0..1500{
        let to=[[58.,13.5],[78.5,3.9]][leg];let d=(to[0]-at[0]).hypot(to[1]-at[1]);if d<0.12{if leg==1{break}leg=1;continue}
        let f=[(to[0]-at[0])/d,(to[1]-at[1])/d];at=[at[0]+f[0]*0.1,at[1]+f[1]*0.1];
        a.step(&mut deck,&mut g,[at[0],at[1],7.03],f,14);
        if marks.first().is_some_and(|&m|at[0]>=m as f32){let m=marks.remove(0);let [lobby,floor]=count(&a);let [slots,tables,_,_,_,_,staff]=a.snapshot(&g,&format!("run in from a full lobby, at x {m}"));
            println!("41Q simulated run in, at x {m}: lobby {lobby}, floor {floor} (slots {slots}, tables {tables}, dealers {staff}), peak {}",a.high);told.push((m,floor,staff))}
    }
    let [lobby,floor]=count(&a);let [slots,tables,_,_,_,_,staff]=a.snapshot(&g,"run in from a full lobby, at the tables");
    println!("41Q simulated run in, at the tables: lobby {lobby}, floor {floor} (slots {slots}, tables {tables}, dealers {staff}), peak {}",a.high);
    // at the edge of the floor (x 58) its people are there, the dealers among them
    let edge=told.iter().find(|q|q.0==58).unwrap();assert!(edge.1>=40&&edge.2>=8,"{told:?}");
    assert!(floor>=55&&staff>=10,"{floor} {staff}");
}

/// The evening of 31 December 2026 as he walked it: in by the front doors, through the lobby and the passage onto the gaming floor, round the floor, up to the high limit rooms, down again
/// and back to the lobby. The floor is complete before he sets foot on it, nobody comes out of nothing near him, and nobody of the floor goes while he walks about on it.
#[test]
fn visits_the_whole_floor_is_there_before_he_is(){
    population::FIXED.with(|f|f.set(true));population::KIND.with(|f|f.set(true));
    let mut deck_roster=[shore::Guest::default();shore::PLAN.len()];let mut deck=shore::Deck::new(&mut deck_roster);let mut g=players::EMPTY;let mut a=Arrivals::default();
    let cast=SPOTS.iter().chain(players::furniture().iter()).filter(|s|population::of_the_floor(s)&&population::in_cast(s)&&on_duty(s,20)).count()+dealers::TARGET;
    let at=|a:&Arrivals|{let mut n=[0usize;3];for x in &a.w.actors{if x.alive!=Some(true)||!x.visible{continue}if population::entrance(x.p){n[0]+=1}else if x.p[0]>=46.&&(x.p[2]-7.03).abs()<0.6{n[1]+=1}else if x.p[2]>11.{n[2]+=1}}n};
    // where he goes, how fast, and how long he stays there (s)
    let way:&[(&str,[f32;3],f32,f32)]=&[("front doors",[0.,-22.,2.30],2.,6.),("up the stairs",[0.,4.,7.03],2.,1.),("the lobby",[4.,14.,7.03],2.,3.),("the edge of the floor",[47.,14.,7.03],2.2,0.),("the middle",[62.,14.,7.03],2.2,2.),("the tables",[78.5,3.9,7.03],2.2,5.),
        ("the stage",[95.,2.,7.03],2.2,5.),("the cage",[103.,14.,7.03],2.2,3.),("the poker room",[84.,17.,7.03],2.2,5.),("the west end",[50.,14.,7.03],2.2,3.),("the stairs",[63.6,-1.5,7.03],2.2,0.),("half way",[63.6,-5.6,9.5],1.6,0.),("the landing",[64.8,0.5,12.03],1.6,0.),
        ("high limit",[80.,-2.4,12.03],2.2,20.),("the landing again",[64.8,0.5,12.03],2.2,0.),("half way down",[63.6,-5.6,9.5],1.6,0.),("the foot",[63.6,0.8,7.03],1.6,0.),("the tables again",[78.5,3.9,7.03],2.2,3.),("the way out",[44.,14.,7.03],2.2,0.),("the lobby again",[6.,14.,7.03],2.2,15.),("the edge again",[47.,14.,7.03],2.2,0.),("the tables once more",[78.5,3.9,7.03],2.2,3.)];
    let mut p=[0f32,-30.,2.30];let mut f=[0f32,1.];let mut sudden=vec![];let mut gone=vec![];
    for &(name,to,speed,stay) in way{
        let far=(to[0]-p[0]).hypot(to[1]-p[1]);let from=p;let n=(far/speed/0.02).ceil().max(1.) as usize;if far>0.1{f=[(to[0]-p[0])/far,(to[1]-p[1])/far]}
        for i in 0..n+(stay/0.02) as usize{
            let k=((i+1) as f32/n as f32).min(1.);p=core::array::from_fn(|c|from[c]+(to[c]-from[c])*k);
            // he looks round where he stays
            let look=if i<n{f}else{let w=(i-n) as f32*0.02*0.9;[f[0]*w.cos()-f[1]*w.sin(),f[0]*w.sin()+f[1]*w.cos()]};
            let before=a.w.events.len();a.step(&mut deck,&mut g,p,look,20);
            for &(id,e) in &a.w.events[before..]{let x=a.w.actor(id);let d=gap(x.p,p).sqrt();
                if e=="show"&&!x.away&&d<24.&&(x.p[2]-p[2]).abs()<1.4{let s=SPOTS.iter().chain(players::furniture().iter()).find(|s|s.p==x.p);sudden.push((name,s.map(|s|s.id.to_str().unwrap()).unwrap_or("dealer"),s.is_none_or(|s|s.staff()),d))}
                if e=="remove"&&x.visible&&x.p[0]>=46.&&(x.p[2]-7.03).abs()<0.6&&p[0]>=46.&&(p[2]-7.03).abs()<0.6{gone.push((name,SPOTS.iter().chain(players::furniture().iter()).find(|s|s.p==x.p).map(|s|s.id.to_str().unwrap()).unwrap_or("dealer"),d))}}
        }
        let n=at(&a);println!("{name}: lobby {}, floor {} of {cast}, high limit {}, peak {}",n[0],n[1],n[2],a.high);
        match name{"the lobby"=>assert!(n[0]>=30,"lobby {}",n[0]),"the edge of the floor"|"the edge again"=>assert!(n[1]+8>=cast,"{name}: {} of {cast}",n[1]),"the tables"|"the west end"|"the tables once more"=>assert!(n[1]+8>=cast,"{name}: {} of {cast}",n[1]),"high limit"=>assert!(n[2]>=30,"high limit {}",n[2]),"the lobby again"=>assert!(n[0]>=30,"back in the lobby {}",n[0]),_=>{}}
    }
    println!("before his eyes and near: {sudden:?}\nwent while he was on the floor: {gone:?}");
    assert!(sudden.iter().filter(|x|!x.2&&!["front doors","up the stairs","the lobby"].contains(&x.0)).count()==0,"{sudden:?}");
}

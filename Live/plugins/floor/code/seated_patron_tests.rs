// 41Q offline actor and rig doubles. A mock pose is not an in-game hand contact.
fn seat_fixture(w:&mut Mock)->usize{
    let mut seated=0;
    for a in &mut w.actors{
        if !a.created_here||a.alive!=Some(true){continue}
        let Some(s)=players::furniture().iter().find(|s|s.p==a.p)else{continue};
        if w.events.contains(&(a.id,"idle")){a.animation=Some(s.action)}
        if a.visible{assert_eq!(a.animation,Some(s.action));seated+=1}
    }
    seated
}
fn seat_path(w:&mut Mock,r:&mut Room,g:&mut players::Players,p:Player,begin:u32,end:u32){
    for t in (begin..end).step_by(40){
        seat_fixture(w);
        g.tick(r,w,p,t,0);
        assert!(g.count()<=players::LIMIT+5);
    }
}
#[test]
fn seats_41g_true_table_coordinates_staff_and_clear_approach(){
    let all=players::furniture();
    let mut games=std::collections::BTreeMap::<String,usize>::new();
    let mut banks=0;
    for (i,s) in all.iter().enumerate(){
        for other in &all[..i]{
            // chairs 3 and 4 of a poker table stand side by side: he has one of them, his opponent the other, never two guests
            let pair=|c:&str|["13","14","15"].iter().any(|k|c==format!("P{k}.4"))&&other.id.to_str()==Ok(&c.replace(".4",".3"));
            // the first two at the Ultimate table sit elbow to elbow, as one does there
            let two=s.id.to_bytes()==b"P16.2"&&other.id.to_bytes()==b"P16.1";
            assert!(s.id!=other.id && ((s.p[2]-other.p[2]).abs()>0.7 || gap(s.p,other.p)>square(if two{0.69}else if pair(s.id.to_str().unwrap()){0.85}else{1.15})))
        }
        // round a wheel they stand close beside the one who sits
        for other in SPOTS.iter(){let wheel=other.id.to_bytes()[0]==b'Y'&&matches!(s.id.to_bytes(),b"P07.4"|b"P08.4"|b"PT01.4");assert!((s.p[2]-other.p[2]).abs()>0.7||gap(s.p,other.p)>square(if wheel{0.66}else{1.05}),"{:?} {:?}",s.id,other.id)}
        let (id,n)=if let Some(k)=s.id.to_bytes().strip_prefix(b"P"){
            let mut fields=k.split(|&x|x==b'.');
            let code=fields.next().unwrap();
            let n=fields.next().unwrap()[0]-b'0';
            assert!(code!=b"04");
            *games.entry(String::from_utf8(code.to_vec()).unwrap()).or_default()+=1;
            (code,n)
        }else{banks+=1;(s.id.to_bytes(),0)};
        let mark=motions::mark(id,n).unwrap();
        assert_eq!(mark.foot,s.p);
        assert_eq!(mark.yaw,s.yaw);
        assert_eq!(mark.action(),s.action);
        if n>0 && id!=b"T01"{
            let dealer=dealers::station_for_test(id);
            assert!(gap(s.p,dealer.p)>square(1.05));
            let mut f=economy::Session::default();
            let p=table_approach(id);
            let mut trial=play::EMPTY;
            f.attach(p.who);
            trial.frame(&mut f,p,100,Cmd::None);
            // chairs 3 and 4 of a poker table: a guest takes them only as his opponent, never the one he would sit on himself
            // at a wheel he is offered a place to stand
            if matches!(id,b"07"|b"08"){assert!(trial.requested(p).is_none());continue}
            let own=trial.requested(p).unwrap();
            if matches!(id,b"13"|b"14"|b"15"){assert!(matches!(own.n,3|4))}else{assert_ne!(own.n,n)}
        }
    }
    assert!(banks>50);
    assert_eq!(games.len(),22);
    for k in ["13","14","15"]{assert_eq!(games[k],6)}
}
#[test]
fn seats_41g_load_approach_keep_on_short_cut_and_rebalance_near_poker(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
    let p=Player{f:[1.,0.],..patio([36.,1.,7.03])};
    seat_path(&mut w,&mut r,&mut a,p,1000,4800);
    let warm=seat_fixture(&mut w);
    assert!(warm>=6,"only {warm} guests before approach");
    let p=patio([55.,1.,7.03]);
    seat_path(&mut w,&mut r,&mut a,p,4800,8500);
    let initial:Vec<_>=w.actors.iter().filter(|x|x.visible&&x.alive==Some(true)).map(|x|x.id).collect();
    assert!(initial.len()>=36,"only {} confirmed",initial.len());
    for x in &mut w.actors{x.away=true}
    seat_path(&mut w,&mut r,&mut a,patio([54.,2.,12.03]),8500,10200);
    seat_path(&mut w,&mut r,&mut a,p,10200,11700);
    assert!(initial.iter().all(|&id|w.actor(id).alive==Some(true)));
    a.staffed(|c|c==b"14"||c==b"13"||c==b"15");
    let p=patio([84.,17.,7.03]);
    seat_path(&mut w,&mut r,&mut a,p,11700,22400);
    let mut spots=[[0.;3];30];let n=a.occupied(&mut spots);
    let poker=spots[..n].iter().filter(|p|p[1]>21.).count();
    eprintln!("seat map preloaded {warm}, confirmed {}, rebalanced to {poker} poker seats",initial.len());
    assert!(poker>=4,"{n} table chairs, only {poker} in poker room");
    assert!(!a.busy(b"13"));
    let mut out=[[0.;3];1];assert_eq!(a.occupied(&mut out),1);
}
#[test]
fn seats_41g_high_limit_and_no_recruitment_to_a_table_in_play(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
    a.protect(Some(b"T03"));a.staffed(|c|c==b"T04");
    let p=patio([70.,1.6,12.03]);
    seat_path(&mut w,&mut r,&mut a,p,0,8800);
    let mut out=[[0.;3];26];let n=a.occupied(&mut out);
    assert!(n>=4&&seat_fixture(&mut w)>=n+4);
    assert!(w.actors.iter().all(|x|x.p[2]>10.));
    assert!(out[..n].iter().all(|&q|players::furniture().iter().any(|s|s.p==q&&!s.id.to_bytes().starts_with(b"PT03."))));
    assert!(out[..n].iter().any(|&q|players::furniture().iter().any(|s|s.p==q&&s.id.to_bytes().starts_with(b"PT04."))));
}
#[test]
fn seats_41g_gestures_require_native_confirmation_and_clean_up(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;let mut rig=DealerRig::default();
    let p=patio([84.,17.,7.03]);
    a.staffed(|c|c==b"13");
    for ms in (0..12000u32).step_by(40){
        let t=(u32::MAX-1415).wrapping_add(ms);
        if ms>1700{seat_fixture(&mut w);}
        a.tick(&mut r,&mut w,p,t,0);
        a.perform(&w,&mut rig,p,t);
        if ms<=1700{assert!(rig.calls.is_empty()&&w.actors.iter().all(|x|!x.visible))}
    }
    assert!(!rig.calls.is_empty());
    // Both a bank of machines and the poker end chairs face this aisle. At the tables the arms belong to the table.
    assert!(rig.calls.iter().any(|c|w.actor(c.0).animation==Some(0x1A751DE6)));
    assert!(!rig.calls.iter().any(|c|w.actor(c.0).animation==Some(0x3E5C6B0D)));
    for &(id,_,v) in &rig.calls {
        let a=w.actor(id);
        let seat=players::furniture().iter().find(|s|s.p==a.p).unwrap();
        assert!(a.visible&&a.animation==Some(seat.action)&&v.iter().all(|n|n.is_finite()&&n.abs()<30.),"{:?} {:?} {} {:?} {:?}",id,a.p,a.visible,a.animation,v)
    }
    a.stop(&w,&mut rig);
    assert!(rig.calls.iter().all(|(id,tag,_)|rig.restored.contains(&(*id,*tag))));
    let n=rig.calls.len();
    for x in &mut w.actors{x.calm=false}
    for t in (12000..20000).step_by(40){a.perform(&w,&mut rig,p,t)}
    assert_eq!(n,rig.calls.len());
}
#[test]
fn seats_41g_partial_rotation_refusal_rolls_back_and_keeps_the_task(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
    let mut rig=DealerRig{fail:Some(2),..Default::default()};
    let p=patio([53.,0.,7.03]);
    for t in (0..6800).step_by(40){
        seat_fixture(&mut w);a.tick(&mut r,&mut w,p,t,0);a.perform(&w,&mut rig,p,t);
    }
    assert_eq!(rig.calls.len(),2);
    assert_eq!(rig.restored.len(),2);
    let actor=w.actor(rig.calls[0].0);
    assert!(actor.visible&&actor.animation==Some(0x1A751DE6));
    assert!(w.events.iter().all(|e|e.1!="remove"));
}

#[test]
fn seats_41g_short_late_task_gap_never_evicts_an_established_guest(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
    let p=patio([54.,0.,7.03]);
    seat_path(&mut w,&mut r,&mut a,p,0,14000);
    let id=w.actors.iter().find(|q|q.visible&&q.alive==Some(true)).unwrap().id;
    let pose=w.actor(id).animation;
    let seat=w.edit(id);seat.away=true;seat.animation=None;
    for t in (14000..15800).step_by(40){a.tick(&mut r,&mut w,p,t,0);}
    assert!(w.actor(id).alive==Some(true));
    w.edit(id).animation=pose;
    seat_path(&mut w,&mut r,&mut a,p,15800,20500);
    assert_eq!(w.actor(id).alive,Some(true));
    assert_eq!(w.events.iter().filter(|x|x.0==id&&x.1=="show").count(),1);
}
#[test]
fn seats_41g_falling_and_pending_guests_never_flash_or_take_input(){
    let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
    let p=patio([84.,17.,7.03]);
    let mut live=None;
    for t in (0..5000).step_by(40){
        a.tick(&mut r,&mut w,p,t,0);
        if let Some(x)=w.actors.iter_mut().find(|x|x.created_here && x.alive==Some(true)){
            let (_,z)=*live.get_or_insert((x.id,x.p[2]));
            // In the native binding a masked model can be sampled during a fall.
            x.p[2]=if t%80==0{z+0.5}else{z};
        }
    }
    let (id,_)=live.unwrap();
    assert!(!w.events.contains(&(id,"show")));
    assert!(!w.actor(id).visible);
    let mut taken=[[0.;3];26];assert!(a.occupied(&mut taken)>0);
    let mut rig=DealerRig::default();a.perform(&w,&mut rig,p,5050);
    assert!(rig.calls.is_empty());
}
#[test]
fn five_opponents_come_to_his_holdem_table_and_leave_him_his_chair(){
    for (seat,n,from) in [([82.17,23.535,7.03],3u8,84.),([81.31,23.535,7.03],4,79.)]{
        let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
        // he walks up along the aisle, then takes his chair
        let p=patio([from,17.,7.03]);
        seat_path(&mut w,&mut r,&mut a,p,0,6000);
        let near=patio([seat[0],24.4,7.03]);
        seat_path(&mut w,&mut r,&mut a,near,6000,9000);
        a.protect(Some(b"13"));
        let p=patio(seat);
        seat_path(&mut w,&mut r,&mut a,p,9000,16000);
        let mut spots=[[0.;3];40];let k=a.occupied(&mut spots);
        let at:Vec<_>=spots[..k].iter().filter(|q|gap(**q,[81.74,22.4,7.03])<square(2.6)).collect();
        eprintln!("chair {n}: {} opponents, {k} at tables",at.len());
        assert_eq!(at.len(),5);
        assert!(at.iter().all(|q|gap(**q,seat)>square(0.8)));
    }
}
#[test]
fn wherever_he_comes_from_a_poker_table_has_a_chair_for_him(){
    // he stood at table 14 and was set down behind 13, 14 and 15 in turn; walking along the aisle; and from the other side
    let trips:[&[([f32;3],u32)];4]=[&[([86.,25.6,7.03],10000),([81.40,24.55,7.03],14000)],&[([81.4,25.6,7.03],10000),([86.2,24.75,7.03],14000)],
        &[([86.6,24.9,7.03],9000),([91.3,24.9,7.03],9000),([86.6,24.9,7.03],9000),([82.2,24.6,7.03],9000),([81.2,24.6,7.03],9000)],&[([78.,24.6,7.03],9000),([81.2,24.6,7.03],9000),([82.3,24.6,7.03],9000)]];
    for (k,trip) in trips.iter().enumerate(){
        let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;let mut t=0;
        for &(at,ms) in *trip{seat_path(&mut w,&mut r,&mut a,patio(at),t,t+ms);t+=ms;}
        let mut spots=[[0.;3];60];let n=a.occupied(&mut spots);let taken=|c:[f32;3]|spots[..n].iter().any(|q|gap(*q,c)<square(0.45));
        for (table,x,d) in [("13",[82.17,81.31],23.535),("14",[86.97,86.11],23.755),("15",[91.77,90.91],23.755)]{let m=[taken([x[0],d,7.03]),taken([x[1],d,7.03])];eprintln!("trip {k}, table {table}: the middle {m:?}");
            assert!(m!=[true,true],"trip {k}: table {table} is full");}
    }
}
/// Whatever table of the pit he walks up to, its two house guests sit there before he does, also when every place of the floor is taken and nobody is far off.
#[test]
fn the_table_he_walks_up_to_has_its_guests(){
    let table=|code:&str|->Vec<[f32;3]>{players::furniture().iter().filter(|s|s.id.to_str().is_ok_and(|i|i.starts_with(&format!("P{code}.")))).map(|s|s.p).collect()};
    let mut late=0;
    for code in ["05","06","09","10","11","12","01","02","03"]{
        let chairs=table(code);let middle:[f32;3]=std::array::from_fn(|k|chairs.iter().map(|c|c[k]).sum::<f32>()/chairs.len() as f32);
        let mut w=Mock::default();let mut r=Room::default();let mut a=players::EMPTY;
        // he has stood in the pit's middle for a while: everybody who fits has come, and none of them is more than seventeen metres away
        seat_path(&mut w,&mut r,&mut a,Player{f:[1.,0.],..patio([74.,2.6,7.03])},1000,40_000);
        for x in &mut w.actors{x.away=true}
        // from there he goes to that table, at a walk, and is looked at three metres behind its chairs
        let from=[74.,2.6f32];let side=if matches!(code,"01"|"02"|"03"){-1.}else{1.};let to=[middle[0],middle[1]+2.9*side];let far=((to[0]-from[0]).powi(2)+(to[1]-from[1]).powi(2)).sqrt();let steps=((far/1.5)*5.).max(1.) as usize;
        for k in 0..steps{let u=k as f32/steps as f32;let q=[from[0]+(to[0]-from[0])*u,from[1]+(to[1]-from[1])*u,7.03];seat_path(&mut w,&mut r,&mut a,patio(q),40_000+200*k as u32,40_200+200*k as u32)}
        let end=40_000+200*steps as u32;let q=[to[0],to[1],7.03];
        let sits=|w:&Mock|w.actors.iter().filter(|x|x.visible&&x.alive==Some(true)&&chairs.contains(&x.p)).count();
        let mut t=end;while sits(&w)<chairs.len()&&t<end+12_000{seat_path(&mut w,&mut r,&mut a,patio(q),t,t+200);t+=200}
        eprintln!("table {code}: {} of {} chairs taken {} ms after he is there, {} guests in all",sits(&w),chairs.len(),t-end,a.count());
        assert_eq!(sits(&w),chairs.len(),"table {code}");late=late.max(t-end);assert!(a.count()<=players::LIMIT+3,"{}",a.count());
    }
    assert!(late<=9000,"{late}");
}

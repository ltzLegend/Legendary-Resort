// Integrated with the existing in-memory actor registry. This verifies requests,
// timing and ownership. It cannot verify game physics or actual limb contact.
#[derive(Default)]
struct DealerRig{
    calls:Vec<(Id,i32,V)>, restored:Vec<(Id,i32)>, fail:Option<usize>, blocked:bool,
}
impl dealers::Rig for DealerRig{
    fn compatible(&self,_:Id,_:u64)->bool{!self.blocked}
    fn set(&mut self,id:Id,b:i32,q:V)->bool{
        if self.fail==Some(self.calls.len()){return false}
        self.calls.push((id,b,q));true
    }
    fn clear(&mut self,id:Id,b:i32){self.restored.push((id,b))}
}
fn table_approach(t:&[u8])->Player{
    let s=dealers::station_for_test(t);
    Player{who:ME,p:s.at,can_talk:true,f:[0.,-1.]}
}
fn dealer_ready(t:&[u8])->(Mock,Room,dealers::Shift,Player,Id){
    let mut shift=dealers::Shift::default();let mut r=Room::default();let mut w=Mock::default();
    let p=table_approach(t);
    for i in 0..=39{
        shift.tick(&mut r,&mut w,p,18,i*40,0,Some(t));
        if i*40<dealers::station_for_test(t).grace(){assert_eq!(w.attempts,0)}
    }
    assert_eq!(w.attempts,1);
    let id=shift.owned().into_iter().find(|k|k.valid()).unwrap();
    assert_eq!(w.actor(id).p,dealers::station_for_test(t).p);
    assert_eq!(shift.donor(p,&r),id);
    (w,r,shift,p,id)
}
#[test]
fn dealer_gestures_follow_live_table_only(){
    for tag in [b"09".as_slice(),b"05",b"13",b"16",b"T05",b"T06"]{
        let (mut w,_,mut shift,p,id)=dealer_ready(tag);
        let mut bones=DealerRig::default();
        shift.perform(&mut w,&mut bones,p,Some(b"14"),Some(1),Some((3,237)));
        assert!(bones.calls.is_empty());
        shift.perform(&mut w,&mut bones,p,Some(tag),Some(1),Some((3,237)));
        assert_eq!(bones.calls.len(),8);
        assert!(bones.calls.iter().all(|q|q.0==id && q.1!=0));
        shift.perform(&mut w,&mut bones,p,Some(tag),Some(1),Some((3,260)));
        assert!(bones.restored.is_empty());
        shift.perform(&mut w,&mut bones,p,None,None,None);
        assert_eq!(bones.restored.len(),8);
        assert!(bones.restored.iter().all(|&(i,b)|i==id && bones.calls.iter().any(|q|b==q.1)));
        shift.perform(&mut w,&mut bones,p,None,None,None);
        assert_eq!(bones.restored.len(),8);
    }
}
#[test]
fn dealer_half_pose_rolls_back_and_no_edits_on_unknown_or_recycled_id(){
    let tag=b"09".as_slice();
    let (mut w,_,mut shift,p,id)=dealer_ready(tag);
    let cue=Some((4,260));let mut bones=DealerRig{fail:Some(3),..Default::default()};
    shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
    assert_eq!(bones.calls.len(),3);assert_eq!(bones.restored.len(),3);
    bones.fail=None;
    shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
    assert_eq!(bones.calls.len(),3);
    assert!(bones.restored.iter().all(|q|q.0==id));
    let (mut w,_,mut shift,p,id)=dealer_ready(tag);
    let mut bones=DealerRig::default();
    w.edit(id).calm=false;
    shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
    assert_eq!(bones.calls.len(),0);
    w.edit(id).calm=true;
    shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
    assert_eq!(bones.calls.len(),8);
    w.edit(id).alive=None;
    shift.motion.stop(&w,&mut bones);
    assert_eq!(bones.restored.len(),0);
    w.edit(id).alive=Some(true);
    shift.motion.stop(&w,&mut bones);
    assert_eq!(bones.restored.len(),8);
    shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
    w.edit(id).model=1;
    shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
    assert_eq!(bones.calls.len(),16);
    assert_eq!(bones.restored.len(),8);
}
#[test]
fn dealer_blocks_do_not_steal_residents_or_starve_next_table(){
    let mut w=Mock::default();let mut r=Room::default();let mut shift=dealers::Shift::default();
    let p=table_approach(b"09");let spot=dealers::station_for_test(b"09");
    let other=w.add(&spot,false);
    for i in 0..120{shift.tick(&mut r,&mut w,p,21,40*i,0,None);}
    assert!(w.attempts>0);
    assert!(w.actors.iter().all(|a|a.id==other || a.p!=spot.p));
    assert!(w.events.iter().all(|&(id,_)|id!=other));
    assert!(!shift.owned().contains(&other));
}
#[test]
fn dealer_shared_cap_and_streaming_spacing_across_wrap(){
    let mut w=Mock::default();let mut r=Room::default();let mut shift=dealers::Shift::default();
    let p=table_approach(b"06");
    let mut last:Option<u32>=None;
    for i in 0..800{
        let t=(u32::MAX-2600).wrapping_add(i*40);
        let before=w.attempts;
        let extra=if i<50{r.limit()}else{0};
        let yielded=shift.tick(&mut r,&mut w,p,20,t,extra,None);
        if i<50{assert_eq!(w.attempts,0)}
        if !yielded{r.advance(&mut w,p,20,t,extra+shift.reserved())}
        if w.attempts>before {
            assert_eq!(w.attempts,before+1);
            if let Some(a)=last{assert!(t.wrapping_sub(a)>=SPAWN_MS)}
            last=Some(t)
        }
        let n=shift.owned().into_iter().filter(|a|a.valid()).count();
        // the dealer of The Final Table may be the one too many
        assert!(n<=dealers::TARGET+1 && n+r.slots.iter().filter(|k|k.own).count()<=MAX);
    }
    assert!(shift.owned().into_iter().filter(|a|a.valid()).count()>=5);
}
#[test]
fn dealer_stays_while_visible_and_leaves_when_clear(){
    let (mut w,mut r,mut shift,mut p,id)=dealer_ready(b"13");
    p.p=[15.,17.,7.03];
    shift.tick(&mut r,&mut w,p,21,3600,0,None);
    assert_eq!(w.actor(id).alive,Some(true));
    w.edit(id).away=true;
    shift.tick(&mut r,&mut w,p,21,4300,0,None);
    assert_eq!(w.actor(id).alive,Some(false));
    assert!(!shift.owned().contains(&id));
}
#[test]
fn dealer_active_pit_with_ambient_banks_deck_and_teller_budget(){
    let mut w=Mock::default();let mut r=Room::default();let mut shift=dealers::Shift::default();
    let mut patrons=players::EMPTY;
    let mut roster=[shore::Guest::default();shore::PLAN.len()];
    let mut deck=shore::Deck::new(&mut roster);
    let mut t=0;
    let mut high=0;
    for (p,preferred) in [(patio([54.,1.,7.03]),None),
            (table_approach(b"09"),Some(b"09".as_slice())),
            (table_approach(b"14"),Some(b"14")),
            (table_approach(b"T02"),Some(b"T02")),
            (patio([103.56,14.,7.03]),None)]{
        for i in 0..500{
            t+=40;
            for x in &mut w.actors{
                x.away=gap(p.p,x.p)>square(14.) || (p.p[2]-x.p[2]).abs()>3.;
                if let Some(s)=players::chairs().iter().find(|s|s.p==x.p){
                    if w.events.contains(&(x.id,"idle")){x.animation=Some(s.action)}
                }
            }
            let focused=if i>300{preferred}else{None};
            if !shift.tick(&mut r,&mut w,p,20,t,deck.count()+patrons.count(),focused)
             && !patrons.tick(&mut r,&mut w,p,t,deck.count()+shift.reserved()){
                deck.tick_reserved(&mut r,&mut w,p,20,t,shift.reserved()+patrons.reserved(p))
            }
            let n=deck.count()+patrons.count()+r.slots.iter().filter(|k|k.own).count()
                  +shift.owned().into_iter().filter(|k|k.valid()).count();
            high=high.max(n);
            assert!(n<=MAX,"{n} residents at {t}");
        }
        if let Some(table)=preferred{
            let s=dealers::station_for_test(table);
            assert!(shift.owned().into_iter().any(|id|id.valid() && w.actor(id).p==s.p),
                "dealer missing from {:?} at {t}",s.id);
        }
    }
    assert!(high>=22);
    assert!(r.slots[index_of(c"C02")].own);
}
#[test]
fn dealer_relief_for_close_selected_rail_without_visible_evictions(){
    let mut w=Mock::default();let mut r=Room::default();let mut shift=dealers::Shift::default();
    let mut p=table_approach(b"06");
    // the house is so full that only fourteen of the eighteen tables have their dealer
    let full=r.limit()-14;
    for i in 0..400{shift.tick(&mut r,&mut w,p,20,i*40,full,None);}
    let held:Vec<_>=shift.owned().into_iter().filter(|a|a.valid()).collect();
    assert_eq!(held.len(),14);
    let tag=[b"05",b"06",b"09",b"10",b"11",b"12",b"01",b"02",b"03",b"13",b"14",b"15",b"16"].into_iter()
        .find(|&t|!held.iter().any(|&i|w.actor(i).p==dealers::station_for_test(t).p)).unwrap();
    let s=dealers::station_for_test(tag);
    p.p=core::array::from_fn(|n|s.p[n]+(s.at[n]-s.p[n])*1.53/gap(s.p,s.at).sqrt());
    let ready=400+s.grace()/40;
    for i in 400..ready{
        shift.tick(&mut r,&mut w,p,20,i*40,full,Some(tag));
        assert_eq!(w.attempts,held.len(),"must still wait before calling spawnPed");
    }
    assert!(shift.tick(&mut r,&mut w,p,20,ready*40,full,Some(tag)));
    assert_eq!(w.attempts,held.len()+1);
    assert!(shift.owned().into_iter().any(|id|id.valid()&&w.actor(id).p==s.p));
    assert!(held.iter().all(|id|shift.owned().contains(id)));
    assert_eq!(w.count("remove"),0);
}
/// He walks from the pit to the poker room and stays there: the tables round him have their dealers, whoever stands far behind the slots gives up his place, and nobody is sent to and fro
/// (31 December 2026: the ultimate table 13.6 m from him had none for as long as he was there).
#[test]
fn the_tables_round_him_have_their_dealers_before_the_far_ones(){
    let mut w=Mock::default();let mut r=Room::default();let mut shift=dealers::Shift::default();let mut p=table_approach(b"10");
    let away=|w:&mut Mock|w.actors.iter_mut().for_each(|a|a.away=true);
    for i in 0..500{away(&mut w);shift.tick(&mut r,&mut w,p,20,i*40,0,None);}
    let staffed=|w:&Mock,shift:&dealers::Shift,t:&[u8]|shift.owned().into_iter().any(|id|id.valid()&&w.actor(id).p==dealers::station_for_test(t).p);
    p.p=[84.2,26.4,7.03];p.f=[0.,-1.];
    for i in 500..1100{away(&mut w);shift.tick(&mut r,&mut w,p,20,i*40,0,None);}
    for t in [b"13".as_slice(),b"14",b"15",b"16"]{assert!(staffed(&w,&shift,t),"nobody deals at {}",String::from_utf8_lossy(t))}
    let made=w.attempts;for i in 1100..2600{away(&mut w);p.f=[0.,if i/100%2==0{1.}else{-1.}];shift.tick(&mut r,&mut w,p,20,i*40,0,None);}
    assert!(w.attempts<=made+1,"dealers are sent to and fro: {} more",w.attempts-made);
}
#[test]
fn dealer_refuses_spawn_through_player_at_poker_dealer_side_chair(){
    let mut w=Mock::default();let mut r=Room::default();let mut shift=dealers::Shift::default();
    let mut p=table_approach(b"13");p.p=[81.74,21.26,7.03];
    for i in 0..110{shift.tick(&mut r,&mut w,p,20,i*40,0,Some(b"13"));}
    assert_eq!(w.attempts,0);
}

#[test]
fn dealer_selected_poker_spot_with_observer_present_first() {
    let mut r=Room::default(); let mut w=Mock::default(); let mut shift=dealers::Shift::default();
    let p=table_approach(b"14");
    let visitor=w.add(&SPOTS[index_of(c"B33")],false);
    let mark=dealers::station_for_test(b"14");
    assert!(gap(mark.p,w.actor(visitor).p)>square(1.15));
    let busy=r.limit();
    for i in 0..40 { shift.tick(&mut r,&mut w,p,20,i*40,busy,Some(b"14")); }
    assert_eq!(w.actor(visitor).alive,Some(true));
    assert_eq!(w.events.iter().find(|e|e.0==visitor),None);
    assert!(shift.owned().into_iter().any(|id|id.valid() && w.actor(id).p==mark.p));
    assert_eq!(w.attempts,1);
    assert!(busy+1<=MAX-3);
}
#[test]
fn dealer_all_dedicated_markers_are_clear_of_ambient_seats() {
    for t in [b"01".as_slice(),b"02",b"03",b"04",b"04S",b"05",b"06",b"07",b"08",b"09",b"10",b"11",b"12",b"13",b"14",b"15",b"16",b"T02",b"T03",b"T04",b"T05",b"T06"] {
        let mark=dealers::station_for_test(t);
        for s in SPOTS.iter().chain(players::chairs().iter()) {
            assert!((mark.p[2]-s.p[2]).abs()>=1. || gap(mark.p,s.p)>square(1.05),"{:?} touches {:?}",mark.id,s.id);
        }
    }
}

include!("bj_motion_tests.rs");

#[test]
fn restore_guard_partial_rollback_for_either_dealer_model(){
    for tag in [b"09".as_slice(),b"05"] {
        for fail in 0..8 {
            let (mut w,_,mut shift,p,id)=dealer_ready(tag);
            let mut bones=DealerRig{fail:Some(fail),..Default::default()};
            let cue=Some((4,260));
            shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
            assert_eq!(bones.calls.len(),fail);
            assert_eq!(bones.restored,bones.calls.iter().map(|q|(id,q.1)).collect::<Vec<_>>());
            bones.fail=None;
            shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
            assert_eq!(bones.calls.len(),fail);
            shift.rest(&w,&mut bones);
            assert_eq!(bones.restored.len(),fail);
        }
    }
}
#[test]
fn restore_guard_unknown_deleted_and_recycled_handles(){
    for tag in [b"09".as_slice(),b"05"] {
        let (mut w,_,mut shift,p,id)=dealer_ready(tag);
        let mut bones=DealerRig::default();
        let cue=Some((4,260));
        shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
        assert_eq!(bones.calls.len(),8);
        w.edit(id).alive=None;
        shift.rest(&w,&mut bones);
        assert_eq!(bones.restored.len(),0);
        w.edit(id).alive=Some(true);
        shift.rest(&w,&mut bones);
        shift.rest(&w,&mut bones);
        assert_eq!(bones.restored.len(),8);
        for gone in [false,true] {
            let (mut w,_,mut shift,p,id)=dealer_ready(tag);
            let mut bones=DealerRig::default();
            shift.perform(&mut w,&mut bones,p,Some(tag),None,cue);
            assert_eq!(bones.calls.len(),8);
            if gone{w.edit(id).alive=Some(false)}
            else{w.edit(id).model=if tag==b"05"{dealers::FORMAL}else{dealers::LADY}}
            shift.rest(&w,&mut bones);
            assert!(bones.restored.is_empty());
        }
    }
}
/// 30 December 2026, the first evening with every table around him playing: the dealers of those tables are held, so the only one the
/// house could send away to staff a table near him was the dealer of The Final Table, and his stage, which comes before every other
/// post, asked for him again at once. He came and went 98 times in five minutes, out of sight each time, every coming cost a picture
/// of up to 28 ms, and the table near him never got its dealer.
#[test]
fn the_final_table_keeps_its_dealer_while_the_tables_around_play(){
    let mut w=Mock::default();let mut r=Room::default();let mut shift=dealers::Shift::default();
    let around:[&[u8];8]=[b"09",b"05",b"10",b"06",b"01",b"02",b"12",b"03"];
    let mut t=0u32;
    let mut turn=|shift:&mut dealers::Shift,r:&mut Room,w:&mut Mock,p:Player,play:bool|{
        t+=40;shift.tick(r,w,p,20,t,0,None);
        if play{shift.hold(w,Some(b"11"),p,t);for (k,a) in around.iter().enumerate(){shift.hold_more(k,w,Some(a),p,t)}}
        // nobody is in the picture and nobody is excited: the house may send away whom it likes
        for id in shift.owned(){if id.valid()&&w.actor(id).alive==Some(true){let a=w.edit(id);a.away=true;a.calm=true}}
    };
    // he comes in from the hall, and the house staffs its fourteen posts as they lie before him
    let door=Player{who:ME,p:[58.,13.5,7.03],can_talk:true,f:[1.,0.]};
    for _ in 0..900{turn(&mut shift,&mut r,&mut w,door,false)}
    // then he stands among the tables
    let p=Player{who:ME,p:[78.47,4.04,7.03],can_talk:true,f:[0.87,-0.5]};
    for _ in 0..200{turn(&mut shift,&mut r,&mut w,p,true)}
    let stage=dealers::station_for_test(b"F1");
    let his=|shift:&dealers::Shift,w:&Mock|shift.owned().into_iter().find(|&id|id.valid()&&w.actor(id).alive==Some(true)&&w.actor(id).p==stage.p);
    let first=his(&shift,&w).expect("The Final Table has no dealer");
    let made=w.attempts;
    for _ in 0..1500{turn(&mut shift,&mut r,&mut w,p,true)}
    println!("dealers made {made}, then {} more in a minute; {} at their posts",w.attempts-made,shift.owned().into_iter().filter(|id|id.valid()).count());
    assert_eq!(his(&shift,&w),Some(first),"the dealer of The Final Table was sent away while his stage was in sight");
    assert!(w.attempts<=made+3,"dealers were sent away and asked for again: {} in a minute",w.attempts-made);
}

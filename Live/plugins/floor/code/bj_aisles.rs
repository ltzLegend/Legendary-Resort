use super::*;
fn view(q:&Trial)->Public{q.game.as_ref().unwrap().show_state(&FLOOR[q.active.unwrap()],q.level)}
fn dealer(v:&Public)->&[u8]{let Face::Hands(ref r)=v.face else{panic!()}; &r[0].cards}
fn capture(q:&Trial,f:&mut economy::Session,b:&mut crate::display::Board,time:u32,name:&str){
 if !matches!(q.place,Some(k) if PLACES[k].n==3&&FLOOR[PLACES[k].site].code==b"09"){return}
 let Some(Game::G0(g))=q.game.as_ref()else{panic!()};
 let mut h=Host{bank:f.purse(true),time,key:None,table:true,quiet:false};
 let p=g.panel(&mut h,g.elapsed());
 b.build(&view(q),&p,time);
 if !name.is_empty(){crate::display_tests::save(&format!("take09-{name}"),b)}
}
#[test]
fn replay_all_forty_five_occupied_chairs_double_take_settlement_once_and_exit(){
    let mut count=0;
    let mut beyond=0;
    for (k,a) in PLACES.iter().enumerate(){
        let sit=a.site;
        let site=&FLOOR[sit];if !matches!(site.game,0|29..=31){continue}
        // Use the recorded shuffle, changing only the synthetic actor used to build the seed.
        let who=Id(180 ^ (1000u64<<32) ^ 6u64.rotate_left(8) ^ (sit as u64).rotate_left(24),6);
        let mut p=Player{who,p:a.feet,can_talk:true,f:[0.,1.]};
        let mut f=economy::Session::default();f.attach(who);
        f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
        let mut q=EMPTY;q.live_controls=true;
        if !here(sit,p,true){beyond+=1}
        assert_eq!(target(p),Some(sit));q.frame(&mut f,p,974,Cmd::None);
        q.frame(&mut f,p,1000,Cmd::Talk);
        assert_eq!(q.place,Some(k));assert!(q.at_place&&q.seated());
        assert_eq!(view(&q).state,State::Betting);
        q.step(&mut f,p,1650,Cmd::None,Some(Nav::More));
        assert_eq!(view(&q).bet,2*site.min);
        let mut b=crate::display::Board::new();
        capture(&q,&mut f,&mut b,1700,"bet");
        q.step(&mut f,p,1800,Cmd::None,Some(Nav::Select));
        capture(&q,&mut f,&mut b,1800,"");
        capture(&q,&mut f,&mut b,2480,"deal");
        capture(&q,&mut f,&mut b,3200,"choice");
        let v=view(&q);assert_eq!(v.state,State::Playing);
        assert_eq!(dealer(&v),&[0x16,0]);assert_eq!(v.stake,2*site.min);
        let before=q.trace();let start=q.bj_action();
        for (time,action) in [(3250,None),(3450,Some(Nav::Right)),(3650,Some(Nav::Right)),(3950,Some(Nav::Select))]{
            q.step(&mut f,p,time,Cmd::None,action);
            capture(&q,&mut f,&mut b,time,if time==3650{"double"}else{""});
        }
        let v=view(&q);assert!(matches!(v.state,State::Revealing{..}),"{:?}",v.state);
        assert_eq!(v.stake,4*site.min);assert_eq!(dealer(&v),&[0x16,0]);
        let reveal=q.trace();let hold=q.bj_action();
        assert_eq!(crate::motions::player_motion(before,reveal,start,hold,true),7);
        assert_eq!(hold.unwrap().returned,0);
        let mut paid=0;
        for i in 1..=130{
            let t=3950+i*16;
            q.step(&mut f,p,t,Cmd::None,None);
            let v=view(&q);
            assert_eq!(q.place,Some(k));assert!(q.seated());
            let elapsed=i*16;
            capture(&q,&mut f,&mut b,t,match i{27=>"down",48=>"flip",65=>"turn",102=>"draw",122=>"paid",_=>""});
            if elapsed<425{assert_eq!(dealer(&v),&[0x16,0]);}
            else if elapsed<1025{assert_eq!(dealer(&v),&[0x16,0x1a]);}
            else{assert_eq!(dealer(&v),&[0x16,0x1a,0x2b]);}
            if elapsed<1625{assert!(v.placed.is_empty());assert_eq!(v.paid,0);assert!(v.result.is_empty())}
            else{assert_eq!(v.paid,8*site.min);assert_eq!(v.placed,vec![v.paid]);paid=v.paid}
        }
        assert_eq!(paid,8*site.min);
        assert_eq!(crate::motions::player_motion(reveal,q.trace(),hold,q.bj_action(),false),5);
        q.step(&mut f,p,6300,Cmd::None,Some(Nav::Back));assert!(!q.seated());
        let expected=500000+4*site.min as u64*100;
        assert_eq!(f.view(who).unwrap().redeemable,expected);
        q.frame(&mut f,p,7000,Cmd::None);q.frame(&mut f,p,7020,Cmd::Talk);
        assert_eq!(q.place,Some(k));assert_eq!(view(&q).state,State::Betting);
        p.p[2]+=5.;q.frame(&mut f,p,7050,Cmd::None);
        assert!(!q.seated());assert_eq!(f.view(who).unwrap().redeemable,expected);
        count+=1;
    }
    assert_eq!((count,beyond),(45,12));
}

#[test]
fn actual_pair_and_advance_do_not_signal_a_spurious_hit(){
 use crate::motions::player_motion;
 let seat=PLACES.iter().find(|a|FLOOR[a.site].code==b"09"&&a.n==3).unwrap();
 for seed in 1..=4096u64{
    let who=Id(seed ^ (1000u64<<32) ^ 6u64.rotate_left(8) ^ (seat.site as u64).rotate_left(24),6);
    let p=Player{who,p:seat.feet,can_talk:true,f:[0.,1.]};
    let mut f=economy::Session::default();f.attach(who);
    f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
    let mut q=EMPTY;q.live_controls=true;
    q.frame(&mut f,p,974,Cmd::None);q.frame(&mut f,p,1000,Cmd::Talk);
    q.step(&mut f,p,1800,Cmd::None,Some(Nav::Select));
    if view(&q).state!=State::Playing{continue}
    for t in [3560,3710,3860]{q.step(&mut f,p,t,Cmd::None,Some(Nav::Right));}
    let initial=q.trace();let a=q.bj_action();
    q.step(&mut f,p,4060,Cmd::None,Some(Nav::Select));
    let b=q.bj_action().unwrap();
    if b.hands!=2 || b.active!=0 || view(&q).state!=State::Playing{continue}
    assert_eq!(player_motion(initial,q.trace(),a,Some(b),true),8);
    q.step(&mut f,p,4960,Cmd::None,Some(Nav::Right));
    let pre=q.trace();
    q.step(&mut f,p,5210,Cmd::None,Some(Nav::Select));
    let c=q.bj_action().unwrap();
    if c.active!=1 || view(&q).state!=State::Playing || q.trace().cards!=pre.cards+1{continue}
    assert_eq!(player_motion(pre,q.trace(),Some(b),Some(c),true),9);
    assert_eq!(c.returned,0);
    eprintln!("Split and advance through game controls, seed {seed}");
    return
 }
 panic!("never saw a real split and stand on first hand")
}

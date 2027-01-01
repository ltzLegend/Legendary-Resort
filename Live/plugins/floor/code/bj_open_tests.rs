use super::*;
fn rows(v:&Public)->&[CardRow]{
    let Face::Hands(r)=&v.face else{panic!("blackjack felt missing")};
    r
}
#[test]
fn opening_actions_wait_for_card_four_across_clock_wrap(){
    let mut n=0;
    for site in FLOOR.iter().filter(|s|matches!(s.game,0|29..=31)){
        n+=1;
        let mut f=economy::Session::default();let who=Id(7,11);f.attach(who);assert!(f.refresh());
        f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
        f.enter_for(site.min,2).unwrap();
        let mut h=Host{bank:f.purse(true),time:u32::MAX-550,key:None,table:true,quiet:false};
        let mut game=Game::make(site.game,180);
        let mut level=0;
        game.seat().sit(&mut h);game.seat().tick(&mut h,true);
        let start=h.time;
        let init=h.balance().unwrap();
        let mut act=|g:&mut Game,h:&mut Host<'_>,ms:u32,k:Nav|{
            h.time=start.wrapping_add(ms);
            g.press(h,&mut level,k);
            g.seat().tick(h,true);
            g.show_state(site,level)
        };
        let initial=act(&mut game,&mut h,0,Nav::Select);
        assert_eq!(initial.state,State::Playing);
        assert_eq!(rows(&initial)[0].cards[1],0);
        let wager=site.min as i64;
        for (t,k) in [(1,Nav::Right),(2,Nav::Right),(70,Nav::Select),(125,Nav::Back),(424,Nav::Select),(800,Nav::Right),(1584,Nav::Select)]{
            let v=act(&mut game,&mut h,t,k);
            assert_eq!(v.state,State::Playing,"early action at {t} ms, {}",v.id);
            assert_eq!(v.cursor,initial.cursor,"early choice at {t} ms");
            assert_eq!(v.stake as i64,wager);
            assert_eq!(rows(&v)[0].cards,rows(&initial)[0].cards);
            assert_eq!(rows(&v)[1].cards,rows(&initial)[1].cards);
            assert_eq!(h.balance(),Some(init-wager));
        }
        // The scripted 11 against a six. No press from the opening is queued.
        act(&mut game,&mut h,1585,Nav::Right);
        act(&mut game,&mut h,1610,Nav::Right);
        let st=act(&mut game,&mut h,1660,Nav::Select);
        assert!(matches!(st.state,State::Revealing{..}));
        assert_eq!(st.stake as i64,wager*2);
        assert_eq!(rows(&st)[0].cards[1],0);
        for (ms,up) in [(424,1),(425,2),(1024,2),(1025,3)]{
            let v=act(&mut game,&mut h,1660+ms,Nav::Select);
            assert!(matches!(v.state,State::Revealing{..}));
            assert_eq!(rows(&v)[0].cards.iter().filter(|&&n|n!=0).count(),up);
            assert!(v.result.is_empty());assert_eq!(v.paid,0);
            assert_eq!(h.balance(),Some(init-2*wager));
        }
        h.time=start.wrapping_add(12_000);
        game.seat().tick(&mut h,true);
        let done=game.show_state(site,0);
        assert!(matches!(done.state,State::Result{..}));
        assert_eq!(done.paid as i64,4*wager);
        assert_eq!(h.balance(),Some(init+2*wager));
        game.seat().tick(&mut h,false);
        assert_eq!(h.balance(),Some(init+2*wager));
    }
    assert_eq!(n,9);
}

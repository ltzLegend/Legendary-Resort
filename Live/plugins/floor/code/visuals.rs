use super::*;
use crate::{display::Board,display_tests::save};
#[test] fn actual_game_displays(){
    let mut seen=vec![];
    for location in FLOOR{
        if seen.contains(&location.game){continue}
        seen.push(location.game);
        let table=location.min!=0;
        let mut f=economy::Session::default();let who=Id(3,4);f.attach(who);assert!(f.refresh());
        if table{
            f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
            f.enter_for(location.min,2).unwrap();
        }
        let mut h=Host{bank:f.purse(table),time:1000,key:None,table,quiet:false};
        let mut g=Game::make(location.game,7924);
        let mut level=0;
        let mut b=Board::new();
        let funds=h.balance();
        g.seat().sit(&mut h);g.seat().tick(&mut h,true);assert_eq!(h.balance(),funds);
        let draw=|g:&Game,h:&mut Host<'_>,b:&mut Board,l:u32,s:&str|{
            let v=g.show_state(location,l);
            let p=match g{
                Game::G0(a)=>a.panel(h,a.elapsed()),Game::G1(a)=>a.panel(h,a.elapsed()),
                Game::G2(a)=>a.panel(h,a.elapsed()),Game::G3(a)=>a.panel(h,a.elapsed()),
                Game::G4(a)=>a.panel(h,a.elapsed()),Game::G5(a)=>a.panel(h,a.elapsed()),
                Game::G6(a)=>a.panel(h,a.elapsed()),Game::G7(a)=>a.panel(h,a.elapsed()),
                Game::G8(a)=>a.panel(h,a.elapsed()),Game::G9(a)=>a.panel(h,a.elapsed()),
                Game::G10(a)=>a.panel(h,a.elapsed()),Game::G11(a)=>a.panel(h,a.elapsed()),
                Game::G12(a)=>a.panel(h,a.elapsed()),Game::G13(a)=>a.panel(h,a.elapsed()),
            };
            b.build(&v,&p,h.time);assert!(if location.min!=0||matches!(g,Game::G8(_)){!b.rows.is_empty()&&b.rows.len()<=5}else{b.items.len()>10},"{}",location.game);
            if let Ok(f)=std::env::var("ROWS_OUT"){use std::io::Write;let mut o=std::fs::OpenOptions::new().create(true).append(true).open(f).unwrap();writeln!(o,"{} {s}",v.title).unwrap();for r in b.rows.iter().rev(){writeln!(o,"      {}",r.words()).unwrap()}}
            save(&format!("game-{:02}-{s}",location.game),b);
        };
        draw(&g,&mut h,&mut b,level,"entry");
        if !table{
            g.press(&mut h,&mut level,Nav::Right);
            assert_eq!(h.balance(),funds);
            g.press(&mut h,&mut level,Nav::Left);assert_eq!(level,0);
            g.press(&mut h,&mut level,Nav::Select);g.seat().tick(&mut h,true);
            assert!(h.balance()<funds,"game {}",location.game);
            for i in 1..=30{
                h.time+=100;g.seat().tick(&mut h,true);
                if i==9||i==29{draw(&g,&mut h,&mut b,level,if i==9{"mid"}else{"done"})}
            }
        }
    }
    assert_eq!(seen.len(),15);
}

#[test] fn every_wager_reachable_both_wheels(){
    use resort_games::table::neighbor;
    for n in [resort_games::single::SPOT_COUNT,resort_games::roulette::SPOT_COUNT]{
        for start in 0..n+2{
            let mut seen=vec![start];
            let mut i=0;
            while i<seen.len(){
                for nav in [Nav::Up,Nav::Down,Nav::Left,Nav::Right]{
                    let j=neighbor(seen[i],n,nav);
                    if !seen.contains(&j){seen.push(j)}
                }
                i+=1;
            }
            assert_eq!(seen.len(),n+2,"from {start} missing {:?}",(0..n+2).filter(|i|!seen.contains(i)).collect::<Vec<_>>());
        }
    }
}
#[test] fn press_at_table_never_charges_on_entry_and_clears_armed_bets(){
 for site in FLOOR.iter().filter(|l| l.min>0&&l.game!=33){
    let mut f=economy::Session::default();let who=Id(7,11);f.attach(who);assert!(f.refresh());
    f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
    f.enter_for(site.min,2).unwrap();
    let mut h=Host{bank:f.purse(true),time:1000,key:None,table:true,quiet:false};
    let mut g=Game::make(site.game,1433);
    let mut level=0;
    let funds=h.balance().unwrap();
    g.seat().sit(&mut h);g.seat().tick(&mut h,true);
    let v=g.show_state(site,0);
    assert_eq!(Some(funds),h.balance());
    let mut act=|game:&mut Game,h:&mut Host<'_>,n:Nav|{
        h.time+=50;game.press(h,&mut level,n);game.seat().tick(h,true);game.show_state(site,level)
    };
    if v.single{
        let next=act(&mut g,&mut h,Nav::More);
        assert!(next.bet>v.bet);assert_eq!(Some(funds),h.balance());
        let reset=act(&mut g,&mut h,Nav::Less);assert_eq!(reset.bet,site.min);
        let have=act(&mut g,&mut h,Nav::Select);
        assert!(g.seat().in_round()||matches!(have.state,State::Result{..}));
        assert_eq!(have.stake,site.min);
        if site.game==0&&have.state==State::Playing{
           let Game::G0(s)=&g else{panic!()};
           let mut b=Board::new();let panel=s.panel(&mut h,s.elapsed());b.build(&have,&panel,h.time);
           save("blackjack-dealing",&b);
           let Face::Hands(ref hands)=have.face else{panic!()};
           assert_eq!(hands[0].cards[1],0,"Dealer hole card entered the draw list");
           b.build(&have,&panel,h.time.wrapping_add(600));
           save("blackjack-pass",&b);
           b.build(&have,&panel,h.time.wrapping_add(1400));
           save("blackjack-turn",&b);
        }
    }else{
        let chosen=act(&mut g,&mut h,Nav::Select);assert_eq!(Some(funds),h.balance());
        assert!(chosen.bet>0,"{:?}",site.code);
        if (5..=7).contains(&site.game){assert_eq!(chosen.bet,site.min)}
        assert_eq!(act(&mut g,&mut h,Nav::Back).bet,0);assert_eq!(Some(funds),h.balance());
        if matches!(site.game,2|28){
           let chosen=act(&mut g,&mut h,Nav::Select);
           assert_eq!(chosen.placed[0],if site.game==28{100}else{10});
           // A chip more on the same spot, one back again, then the start button.
           let more=act(&mut g,&mut h,Nav::Select);assert!(more.placed[0]>chosen.placed[0]&&!g.seat().in_round());
           let less=act(&mut g,&mut h,Nav::Take);assert!(less.placed[0]<more.placed[0]);
           let chosen=if less.placed[0]==chosen.placed[0]{less}else{act(&mut g,&mut h,Nav::Back);act(&mut g,&mut h,Nav::Select)};
           let spin=act(&mut g,&mut h,Nav::Go);
           assert!(g.seat().in_round());assert_eq!(h.balance(),Some(funds-chosen.bet as i64));
           if let Face::Wheel(_,pos)=spin.face{assert!(pos.is_none())}else{panic!()}
           assert_eq!(spin.placed,chosen.placed,"Wager vanished at spin");assert!(spin.ball.is_some());
           for _ in 0..104{h.time+=100;g.seat().tick(&mut h,true);}
           assert!(!g.seat().in_round());
           // The start button with an empty layout puts the same bets out again, and only then spins.
           for _ in 0..40{h.time+=100;g.seat().tick(&mut h,true);}
           let again=act(&mut g,&mut h,Nav::Go);assert!(!g.seat().in_round());assert_eq!(again.placed,spin.placed);
        }else{
           act(&mut g,&mut h,Nav::Back);assert!(!g.seat().seated());assert_eq!(h.balance(),Some(funds))
        }
    }
 }
}
#[test] fn roulette_amounts_stay_until_settlement_and_no_shadow_board(){
 for site in FLOOR.iter().filter(|l|matches!(l.game,2|28)){
    let mut account=economy::Session::default();
    let who=Id(3,1);account.attach(who);assert!(account.refresh());
    account.exchange(who,account.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
    account.enter_for(site.min,2).unwrap();
    let mut host=Host{bank:account.purse(true),time:1000,key:None,table:true,quiet:false};
    let mut game=Game::make(site.game,1433);
    let mut level=0;
    let mut board=Board::new();
    game.seat().sit(&mut host);
    let mut snap=|ms,press:Option<Nav>,tag:&str|{
        host.time=ms;
        if let Some(n)=press{game.press(&mut host,&mut level,n)}
        game.seat().tick(&mut host,true);
        let v=game.show_state(site,level);
        let p=match &game{
           Game::G2(s)=>s.panel(&mut host,s.elapsed()),
           Game::G9(s)=>s.panel(&mut host,s.elapsed()), _=>panic!()
        };
        board.build(&v,&p,ms);
        // The only large surface allowed is the shallow command strip.
        for e in &board.items{
           if let crate::display::Item::Poly(ref z,_)=e{
              let range=|k:usize|{let c=z.iter().skip(k).step_by(2).copied();c.clone().fold(f32::MIN,f32::max)-c.fold(f32::MAX,f32::min)};
              assert!(range(1)<100.||range(0)<100.,"Duplicated a table or wheel")
           }
        }
        save(&format!("wheel-{}-{}",v.id,tag),&board);
        v
    };
    snap(1100,None,"approach");
    let chosen=snap(1200,Some(Nav::Select),"armed");assert!(chosen.bet>0);
    let launched=snap(1310,None,"launch");
    assert_eq!(launched.placed,chosen.placed);
    for (t,label) in [(1330,"closed"),(5120,"rolling"),(10328,"drop"),(10330,"landed")]{
        let v=snap(t,if t==1330{Some(Nav::Go)}else{None},label);
        let Face::Wheel(_,pos)=v.face else{panic!()};
        assert_eq!(pos.is_none(),t<10330);assert_eq!(v.ball.is_some(),t<10330);
        assert_eq!(launched.placed,v.placed);
    }
    let next=snap(10410,Some(Nav::Select),"new");
    assert_eq!(next.bet,0);assert!(next.placed.iter().all(|&x|x==0));
 }
}

#[test] fn poker_first_buy_in_stages_then_deals_without_revealing_opponents(){
 for site in FLOOR.iter().filter(|s|(5..=7).contains(&s.game)){
    let mut funds=economy::Session::default();let who=Id(4,6);funds.attach(who);assert!(funds.refresh());
    funds.exchange(who,funds.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
    funds.enter_for(site.min,2).unwrap();
    let mut h=Host{bank:funds.purse(true),time:1000,key:None,table:true,quiet:false};
    let mut g=Game::make(site.game,6339);
    let mut level=0;
    let mut b=Board::new();
    g.seat().sit(&mut h);
    let before=h.balance().unwrap();
    for k in 0..2{
       g.press(&mut h,&mut level,Nav::Select);g.seat().tick(&mut h,true);
       if k==0{assert_eq!(h.balance(),Some(before));assert_eq!(g.show_state(site,0).bet,site.min)}
       h.time+=45;
    }
    assert_eq!(h.balance(),Some(before-site.min as i64));
    let mut ready=false;
    for i in 0..200{
       g.seat().tick(&mut h,true);
       let snap=g.show_state(site,level);
       let pot=snap.pot.as_ref().unwrap();
       if snap.state!=State::Playing{break}
       assert!(pot.others.iter().flatten().all(|s|s.face==[0,0]));
       let Game::G5(s)=&g else{panic!()};
       let panel=s.panel(&mut h,s.elapsed());
       b.build(&snap,&panel,h.time);
       if i>15{
         if pot.turn.is_none(){save(&format!("poker-{}-turn",snap.id),&b);ready=true;break}
       }
       h.time+=80;
    }
    assert!(ready);
 }
}

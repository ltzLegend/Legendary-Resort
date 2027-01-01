use super::*;
use resort_games::{
    core_lib::ChipBank,table::{Actions,Step},uth::{self,Uth},wager::BetSlip,
};
use uth_shown::Shown;
use Nav::*;
fn station()->&'static Site{
    FLOOR.iter().find(|s|s.code==b"16"&&s.game==4).unwrap()
}
fn act(game:&mut Game,h:&mut Host<'_>,dt:u32,nav:Option<Nav>)->Public{
    h.time=h.time.wrapping_add(dt);
    if let Some(n)=nav{game.press(h,&mut 0,n)}
    game.seat().tick(h,true);
    game.show_state(station(),0)
}
fn rows(p:&Public)->&[CardRow]{
    let Face::Hands(rows)=&p.face else{panic!("missing UTH rows")};
    rows
}
fn hidden(p:&Public,stage:u32,n:usize,dealer:bool){
    assert_eq!(p.placed.len(),9);assert_eq!(p.placed[4],stage);
    assert!(p.result.is_empty());assert_eq!(p.paid,0);
    assert_eq!(&p.placed[5..],&[0;4]);
    let r=rows(p);assert_eq!(r.len(),3);
    assert_eq!(r[0].cards.len(),2);assert_eq!(r[1].cards.len(),5);assert_eq!(r[2].cards.len(),2);
    assert!(r[0].cards.iter().all(|&x|(x!=0)==dealer));
    assert!(r[1].cards[..n].iter().all(|&x|x!=0));
    assert!(r[1].cards[n..].iter().all(|&x|x==0));
    assert!(r[2].cards.iter().all(|&x|(x!=0)==(stage!=1||p.age>=2025)));
}
#[test]fn seed_234_public_16_from_chips_through_repeat_and_fold(){
    let who=Id(7,18);let site=station();
    let mut f=economy::Session::default();f.attach(who);assert!(f.refresh());
    f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(100_000)).unwrap();
    f.enter_for(site.min,16).unwrap();
    let mut h=Host{bank:f.purse(true),time:u32::MAX-900,key:None,table:true,quiet:false};
    let mut g=Game::make(4,234);
    g.seat().sit(&mut h);
    let before=act(&mut g,&mut h,0,None);
    assert!(rows(&before).is_empty());assert_eq!(h.balance(),Some(1000));
    // Adding a chip on the live rail focuses Deal. Return to the Ante
    // for a second $10 then Trips, rather than feeding a fabricated slip.
    for key in [Select,Left,Left,Left,Left,Select,Left,Left,Left,Select]{
        act(&mut g,&mut h,40,Some(key));
    }
    let offer=g.show_state(site,0);
    assert_eq!(offer.cursor,4);assert_eq!(offer.bet,50);
    assert_eq!(&offer.placed[..4],&[20,20,10,0]);
    let deal=act(&mut g,&mut h,70,Some(Select));
    assert_eq!(deal.age,0);assert_eq!(h.balance(),Some(950));
    hidden(&deal,1,0,false);
    for (dt,age,key) in [(100,100,Right),(1924,2024,Select),(1,2025,Right),(384,2409,Select)]{
        let v=act(&mut g,&mut h,dt,Some(key));
        hidden(&v,1,0,false);assert_eq!(v.age,age);assert_eq!(v.cursor,0);
        let Game::G4(s)=&g else{unreachable!()};
        let panel=s.panel(&mut h,s.elapsed());
        assert!(panel.cursor.is_none());
        if age<2025{assert_eq!(panel.lines.as_slice()[0].bytes(),b"You: ? ?")}
        else{assert_eq!(rows(&v)[2].cards,[49,26])}
        assert_eq!(panel.lines.as_slice()[2].bytes(),b"Dealer: ? ?");
    }
    assert_eq!(act(&mut g,&mut h,1,Some(Right)).cursor,1);
    assert_eq!(act(&mut g,&mut h,100,Some(Right)).cursor,2);
    let play=act(&mut g,&mut h,150,Some(Select));
    assert_eq!(&play.placed[..5],&[20,20,10,80,4]);
    assert_eq!(play.stake,130);assert_eq!(h.balance(),Some(870));
    let mut last=0;
    for (ms,shown,show_d) in [
        (0,0,false),(699,0,false),(700,3,false),(1499,3,false),
        (1500,4,false),(2299,4,false),(2300,5,false),(3099,5,false),
        (3100,5,true),(4399,5,true)
    ]{
        let v=act(&mut g,&mut h,ms-last,Some(Select));last=ms;
        assert_eq!(v.age,ms as u64);hidden(&v,4,shown,show_d);
        assert_eq!(&rows(&v)[1].cards[..shown],&[4,1,33,20,19][..shown]);
        if show_d{assert_eq!(rows(&v)[0].cards,[21,45]);}
        assert_eq!(h.balance(),Some(870));
    }
    let won=act(&mut g,&mut h,1,None);
    assert!(matches!(won.state,State::Result{..}));
    assert_eq!(won.paid,370);assert_eq!(&won.placed[5..],&[40,80,90,160]);
    assert_eq!(h.balance(),Some(1240));
    let reset=act(&mut g,&mut h,100,Some(Select));
    assert_eq!(reset.state,State::Betting);
    assert!(rows(&reset).is_empty());assert_eq!(reset.placed,[0u32;9]);
    assert_eq!(reset.paid+reset.stake,0);
    for k in [Left,Left,Select,Right,Right,Right,Right,Select]{act(&mut g,&mut h,80,Some(k));}
    assert_eq!(h.balance(),Some(1190));
    hidden(&act(&mut g,&mut h,2410,Some(Select)),2,0,false);
    hidden(&act(&mut g,&mut h,299,Some(Select)),2,0,false);
    hidden(&act(&mut g,&mut h,1,Some(Right)),2,3,false);
    hidden(&act(&mut g,&mut h,799,Some(Select)),2,3,false);
    hidden(&act(&mut g,&mut h,1,Some(Select)),3,3,false);
    hidden(&act(&mut g,&mut h,299,Some(Select)),3,3,false);
    hidden(&act(&mut g,&mut h,1,Some(Right)),3,4,false);
    hidden(&act(&mut g,&mut h,799,Some(Select)),3,4,false);
    hidden(&act(&mut g,&mut h,1,Some(Select)),3,5,false);
    hidden(&act(&mut g,&mut h,799,Some(Select)),3,5,false);
    assert_eq!(act(&mut g,&mut h,1,Some(Right)).cursor,1);
    let folded=act(&mut g,&mut h,130,Some(Select));
    hidden(&folded,7,5,false);assert_eq!(&folded.placed[..4],&[20,20,10,0]);
    hidden(&act(&mut g,&mut h,699,Some(Back)),7,5,false);
    hidden(&act(&mut g,&mut h,1,Some(Select)),7,5,true);
    let lost=act(&mut g,&mut h,1300,None);
    assert!(lost.result.starts_with("Folded"));assert_eq!(lost.paid,0);
    assert_eq!(h.balance(),Some(1190));
    act(&mut g,&mut h,70,Some(Back));
    assert!(!g.seat().seated());
    f.exit().unwrap();assert_eq!(f.view(who).unwrap().redeemable,119_000);
}

#[derive(Default)]
struct Desk {
    amount:i64, now:u32, key:Option<Nav>, paid:usize, notices:usize, denied:bool,
}
impl Bank for Desk{
    fn balance(&mut self)->Option<i64>{Some(self.amount)}
    fn take(&mut self,n:u32)->bool{
        if self.amount<n as i64{return false}self.amount-=n as i64;true
    }
    fn pay(&mut self,n:u32)->bool{
        if self.denied{return false}self.amount+=n as i64;self.paid+=1;true
    }
}
impl TableHost for Desk{
    fn now_ms(&mut self)->u32{self.now}
    fn log(&mut self,_:&LogLine){}
    fn notice(&mut self,_:&LogLine){self.notices+=1}
    fn offer(&mut self,_:Option<&LogLine>){}
    fn offer_taken(&mut self)->bool{false}
    fn nav(&mut self)->Option<Nav>{self.key.take()}
    fn seat_lock(&mut self){}
    fn hold_saves(&mut self){}
    fn draw(&mut self,_:&Panel){}
}
fn seed(seed:u64,amount:i64,trips:bool)->(Session<Shown>,Desk,BetSlip){
    let Game::G4(mut s)=Game::make(4,seed) else{unreachable!()};
    let mut h=Desk{now:u32::MAX-1000,amount,..Default::default()};
    s.sit(&mut h);s.tick(&mut h,true);
    s.slip.add(&uth::SPOTS[0],20,uth::LIMITS).unwrap();
    if trips{s.slip.add(&uth::SPOTS[1],10,uth::LIMITS).unwrap()}
    let slip=s.slip;
    s.begin(&mut h,0);
    s.tick(&mut h,true);
    (s,h,slip)
}
fn advance(s:&mut Session<Shown>,h:&mut Desk,dt:u32,key:Option<Nav>){
    h.now=h.now.wrapping_add(dt);h.key=key;
    s.tick(h,true);
}
#[test]fn all_decisions_match_untimed_game_for_600_hands(){
    use uth::{CHECK,BET1,BET2,BET3,BET4,FOLD};
    let mut coverage=[false;5];
    for seedno in 1..=120{
        for ids in [&[BET4][..],&[BET3],&[CHECK,BET2],&[CHECK,CHECK,BET1],&[CHECK,CHECK,FOLD]]{
            let (mut s,mut h,slip)=seed(seedno,1000,seedno%2==0);
            let mut g=Uth::new(seedno);g.meter=s.game.inner.meter;
            let mut bank=ChipBank::new(1000-g.stake(&slip) as i64);
            assert_eq!(g.start(&slip),Step::Continue);
            for (turn,&id) in ids.iter().enumerate(){
                let wait=[2410,1100,1900][turn];
                advance(&mut s,&mut h,wait-1,Some(Select));
                assert_eq!(s.game.inner,g);
                assert_eq!(h.amount,bank.chips);
                assert_eq!(s.panel(&mut h,s.elapsed()).n_rows,0);
                advance(&mut s,&mut h,1,None);
                let mut actions=Actions::default();
                g.actions(&mut bank,&mut actions);
                let panel=s.panel(&mut h,s.elapsed());
                assert_eq!(actions.len(),panel.n_rows);
                for i in 0..actions.len(){assert_eq!(*actions.label(i),panel.rows[i]);}
                let row=(0..actions.len()).find(|&i|actions.id(i)==Some(id)).unwrap();
                for _ in 0..row{advance(&mut s,&mut h,1,Some(Down))}
                advance(&mut s,&mut h,1,Some(Select));
                let step=g.act(&mut bank,id).unwrap();
                assert_eq!(s.game.inner,g);assert_eq!(h.amount,bank.chips);
                if let Step::Settled(pay)=step{
                    let total=[4400,3600,2000][turn];
                    assert_eq!(s.game.reveal_ms(),total as u64);
                    assert_eq!(s.owed(),pay as u64);
                    assert_eq!(h.paid,0);
                    advance(&mut s,&mut h,total-1,Some(Select));
                    assert_eq!(h.amount,bank.chips);
                    assert_eq!(h.notices,0);
                    advance(&mut s,&mut h,1,None);
                    assert!(matches!(s.state,State::Result{..}));
                    assert_eq!(h.amount,bank.chips+pay as i64);
                    assert_eq!(s.game.breakdown().iter().sum::<u32>(),pay);
                    assert_eq!(s.owed(),0);
                    for _ in 0..3{advance(&mut s,&mut h,5,None)}
                    assert_eq!(h.paid,usize::from(pay>0));assert_eq!(h.notices,1);
                    let (player,dealer)=(g.hand(&g.player),g.hand(&g.dealer));
                    coverage[0]|=player>dealer;coverage[1]|=player==dealer;
                    coverage[2]|=player<dealer;coverage[3]|=!g.qualifies();
                    coverage[4]|=g.folded&&pay>0;
                }
            }
        }
    }
    assert_eq!(coverage,[true;5]);
}
#[test]fn pending_refused_and_walk_away_cannot_double_pay(){
    for quit in [0,1,2,3,4]{
        let (mut s,mut h,_)=seed(234,1000,true);
        let (owed,end)=if quit==0{(90,1040)}else{
            advance(&mut s,&mut h,2410,Some(Down));
            advance(&mut s,&mut h,24,Some(Down));
            advance(&mut s,&mut h,40,Some(Select));
            assert_eq!(s.owed(),370);assert_eq!(h.amount,870);
            (370,1240)
        };
        h.denied=true;
        match quit{
            0|1=>{s.tick(&mut h,false);},
            2=>{s.shutdown(&mut h);},
            3=>{advance(&mut s,&mut h,4400,None);},
            _=>{advance(&mut s,&mut h,4399,Some(Back));s.tick(&mut h,false);},
        }
        assert_eq!(s.owed(),owed);
        assert_eq!(h.paid,0);
        h.denied=false;
        for _ in 0..4{s.tick(&mut h,false);}
        assert_eq!(s.owed(),0);
        assert_eq!(h.paid,1);assert_eq!(h.amount,end);
    }
}
#[test]fn trips_survive_a_voluntary_fold_and_short_bank_can_only_check_or_fold(){
    let (mut s,mut h,_)=seed(234,50,true);
    for (time,label) in [(2410,"Check"),(1100,"Check"),(1900,"Fold (lose ante and blind)")]{
        advance(&mut s,&mut h,time,None);
        let p=s.panel(&mut h,s.elapsed());
        assert_eq!(p.n_rows,1);assert_eq!(p.rows[0].bytes(),label.as_bytes());
        advance(&mut s,&mut h,15,Some(Select));
    }
    assert!(s.game.inner.folded);
    assert_eq!(s.owed(),90);
    advance(&mut s,&mut h,1999,Some(Select));assert_eq!(h.amount,0);
    advance(&mut s,&mut h,1,None);assert_eq!(h.amount,90);
    assert_eq!(s.game.breakdown(),[0,0,90,0]);assert_eq!(h.paid,1);
}

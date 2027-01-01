use super::*;
use crate::display::{Item,Board};
use crate::display_tests::save;
fn paint(g:&Game,h:&mut Host<'_>,site:&Site,b:&mut Board,name:&str)->(usize,usize){
    let panel=match g{ Game::G4(s)=>s.panel(h,s.elapsed()),Game::G5(s)=>s.panel(h,s.elapsed()),_=>panic!()};
    b.build(&g.show_state(site,0),&panel,h.time);
    if name!=""{save(name,b)}
    let mut cards=0;let mut up=0;
    for it in &b.items{
        if let Item::Tile(8,n,x,y,w,z,..)=it{
            assert!(*x>=0.&&*y>=0.&&x+w<1024.&&y+z<701.,"{it:?}");
            cards+=1;if *n!=52{up+=1}
        }
    }
    (cards,up)
}
#[test]fn game_16_draws_only_released_cards_across_wrap(){
    use Nav::*;
    let site=FLOOR.iter().find(|s|s.code==b"16").unwrap();
    let mut f=economy::Session::default();let who=Id(4,6);f.attach(who);assert!(f.refresh());
    f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(100000)).unwrap();
    f.enter_for(20,16).unwrap();
    let mut h=Host{bank:f.purse(true),time:u32::MAX-660,key:None,table:true,quiet:false};
    let mut g=Game::make(4,234);
    let mut b=Board::new();
    g.seat().sit(&mut h);g.seat().tick(&mut h,true);
    for key in [Select,Left,Left,Left,Left,Select,Left,Left,Left,Select]{
        h.time=h.time.wrapping_add(40);
        g.press(&mut h,&mut 0,key);g.seat().tick(&mut h,true);
    }
    assert_eq!(paint(&g,&mut h,site,&mut b,"uth-bets"),(0,0));
    h.time=h.time.wrapping_add(80);g.press(&mut h,&mut 0,Select);
    let start=h.time;
    for (age,n,up,label) in [(0,0,0,""),(175,0,0,""),(400,2,0,"uth-pitch"),(1800,9,0,""),(2024,9,0,"uth-down"),(2500,9,2,"uth-choice")]{
        h.time=start.wrapping_add(age);g.seat().tick(&mut h,true);
        assert_eq!(paint(&g,&mut h,site,&mut b,label),(n,up));
    }
    for key in [Right,Right,Select]{
        h.time=h.time.wrapping_add(50);g.press(&mut h,&mut 0,key);g.seat().tick(&mut h,true);
    }
    let start=h.time;
    for (age,up,label) in [(695,2,""),(1200,5,"uth-flop"),(1999,6,""),(3099,7,"uth-river"),(3599,9,"uth-show"),(4400,9,"uth-payout")]{
        h.time=start.wrapping_add(age);g.seat().tick(&mut h,true);
        assert_eq!(paint(&g,&mut h,site,&mut b,label),(9,up));
        assert_eq!(h.balance(),Some(if age<4400{870}else{1240}));
    }
}
#[test]fn six_seat_games_do_not_skip_pitch_after_long_idle(){
    for site in FLOOR.iter().filter(|s|(5..=7).contains(&s.game)){
        let mut f=economy::Session::default();let who=Id(4,6);f.attach(who);assert!(f.refresh());
        f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
        f.enter_for(site.min,2).unwrap();
        let mut h=Host{bank:f.purse(true),time:1000,key:None,table:true,quiet:false};
        let mut g=Game::make(site.game,6339);
        let mut b=Board::new();
        g.seat().sit(&mut h);
        for _ in 0..2{
            h.time+=7500;g.press(&mut h,&mut 0,Nav::Select);g.seat().tick(&mut h,true);
        }
        let start=h.time;
        for (age,n,up) in [(0,0,0),(310,1,0),(3060,12,0),(3399,12,2)]{
            h.time=start+age;
            g.press(&mut h,&mut 0,Nav::Select);g.seat().tick(&mut h,true);
            assert_eq!(g.show_state(site,0).placed[..2],[3400,age]);
            let file=if age==3399{format!("hold-{}-pitch",site.game)}else{String::new()};
            assert_eq!(paint(&g,&mut h,site,&mut b,&file),(n,up));
        }
    }
}

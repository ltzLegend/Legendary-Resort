use super::*;
use resort_games::table::{Session,Nav,TableHost,Panel};

#[derive(Default)]struct Desk{
    cash:i64, now:u32, payments:usize, notices:usize, refused:bool, input:Option<Nav>,
    locks:u32, description:Vec<u8>,
}
impl Bank for Desk{
    fn balance(&mut self)->Option<i64>{Some(self.cash)}
    fn take(&mut self,n:u32)->bool{if self.cash<n as i64{return false}self.cash-=n as i64;true}
    fn pay(&mut self,n:u32)->bool{
        if self.refused{return false}
        self.payments+=1;self.cash+=n as i64;true
    }
}
impl TableHost for Desk{
    fn now_ms(&mut self)->u32{self.now}
    fn log(&mut self,_:&LogLine){}
    fn notice(&mut self,_:&LogLine){self.notices+=1}
    fn offer(&mut self,_:Option<&LogLine>){}
    fn offer_taken(&mut self)->bool{false}
    fn nav(&mut self)->Option<Nav>{self.input.take()}
    fn seat_lock(&mut self){self.locks+=1}
    fn hold_saves(&mut self){}
    fn draw(&mut self,p:&Panel){
        self.description=p.lines.as_slice().first().map_or(Vec::new(),|x|x.bytes().to_vec());
    }
}

fn enter<G:TableGame>(g:G)->(Session<G>,Desk){
    let mut s=Session::new(g);
    let mut h=Desk{cash:1_000_000,now:u32::MAX-2048,..Desk::default()};
    s.sit(&mut h);s.tick(&mut h,true);
    press(&mut s,&mut h,Nav::Select);
    (s,h)
}
fn press<G:TableGame>(s:&mut Session<G>,h:&mut Desk,n:Nav){
    h.now=h.now.wrapping_add(151);
    s.rail(h,n,true,false,&mut 0);
    s.tick(h,true);
}
fn choose<G:TableGame>(s:&mut Session<G>,h:&mut Desk,mode:usize){
    let mut n=0;
    while s.state==State::Playing {
        let mut options=Actions::default();
        s.game.actions(h,&mut options);
        let idx=if n==0 && mode<options.len(){mode}else{1};
        for _ in 0..idx{press(s,h,Nav::Right)}
        press(s,h,Nav::Select);
        n+=1;assert!(n<=4)
    }
}

macro_rules! cases{
    ($rule:ident,$test:ident,$lo:expr,$hi:expr)=>{
      #[test] fn $test(){
        let mut coverage=[false;8];
        for seed in 1..=120u64{
            let raw=resort_games::$rule::Blackjack::new(seed);
            let (mut direct,mut wallet)=enter(raw);
            let (mut s,mut h)=enter(Reveal::new(resort_games::$rule::Blackjack::new(seed)));
            assert_eq!((s.game.limits().min,s.game.limits().max),($lo,$hi));
            assert_eq!(s.game.staked(),$lo);
            let natural=s.state!=State::Playing;
            if !natural{
                assert_eq!(s.game.dealer_view(s.state,0),[s.game.dealer()[0],0]);
            }
            choose(&mut direct,&mut wallet,(seed%4) as usize);
            choose(&mut s,&mut h,(seed%4) as usize);
            let State::Revealing{until}=s.state else{panic!("no reveal")};
            let start=s.elapsed();let at=h.now;
            let intro=s.game.intro;
            assert_eq!(until-start,intro+600*(s.game.dealer().len()-1) as u64);
            if natural {let ten=resort_games::cards::rank(s.game.dealer()[0])>=10;assert_eq!(intro,1145+crate::display::BEFORE as u64+if ten{(crate::display::GAP+crate::display::peek_for(0,0)) as u64}else{0})}
            let cards=s.game.dealer().to_vec();
            let start_cash=h.cash;
            assert_eq!(s.game.staked(),direct.game.staked());
            assert_eq!(s.game.returned(),direct.game.returned());
            assert_eq!(s.owed(),s.game.returned() as u64);
            coverage[0]|=natural;
            coverage[1]|=s.game.hands().len()>1;
            coverage[2]|=s.game.staked()>$lo && s.game.hands().len()==1;
            coverage[3]|=cards.len()>2;
            coverage[4]|=intro==0;
            let mut probes=vec![0,intro.saturating_sub(1)];
            for i in 0..cards.len()-1{
                let first=intro+i as u64*600;
                probes.extend([first,first+599]);
            }
            probes.sort_unstable();probes.dedup();
            for age in probes{
                h.now=at.wrapping_add(age as u32);
                // Controller rail and queued legacy input both stay locked.
                for key in [Nav::Select,Nav::Back,Nav::Up,Nav::Right] {s.rail(&mut h,key,true,false,&mut 0)}
                h.input=Some(Nav::Select);
                s.tick(&mut h,true);
                assert_eq!(s.state,State::Revealing{until});
                assert_eq!((h.cash,h.payments,h.notices),(start_cash,0,0));
                let n=if age<intro{1}else{2+((age-intro)/600)as usize};
                let shown=s.game.dealer_view(s.state,age);
                assert_eq!(&shown[..n],&cards[..n]);
                assert_eq!(shown.len(),n.max(2));
                if n==1 {assert_eq!(shown[1],0)}
                let mut partial=Cards::new();for &c in &cards[..n]{partial.push(c)}
                let mut text=LogLine::from(b"Dealer: ");partial.write(&mut text,None);
                if n==1{text.text(b"  ?");}else{
                    text.text(b"  (").int(resort_games::$rule::count(partial.as_slice()).total as i64).text(b")");
                }
                assert_eq!(h.description,text.bytes());
            }
            let leave=seed%6==0;
            h.refused=seed%5==0 && s.owed()>0;
            coverage[5]|=h.refused;
            coverage[6]|=leave && s.owed()>0;
            coverage[7]|=h.refused && leave;
            if !leave{h.now=at.wrapping_add((until-start) as u32)}
            s.tick(&mut h,!leave);
            if h.refused{assert!(s.owed()>0);assert_eq!(h.cash,start_cash)}
            h.refused=false;
            for _ in 0..5{h.now=h.now.wrapping_add(16);s.tick(&mut h,!leave);}
            assert_eq!(s.owed(),0);
            assert_eq!((h.cash,h.payments),(wallet.cash,wallet.payments));
            assert_eq!(h.notices,usize::from(!leave));
            if leave{assert_eq!(s.state,State::Idle)}else{
                assert!(matches!(s.state,State::Result{..}));
                assert_eq!(s.game.dealer_view(s.state,0),cards)
            }
        }
        assert!(coverage.iter().all(|x|*x),"{coverage:?}");
      }
    }
}
// thirty dollars more than the hand itself: the two side bets
cases!(blackjack,public_reveal,10,530);
cases!(bj100,salon_100,100,5_000);
cases!(bj500,salon_500,500,25_000);
cases!(bj1000,salon_1000,1000,50_000);
#[test]fn the_sevens_among_three_cards(){
    use resort_games::cards::card;use crate::progressive::{MEGA,MAJOR,MINOR};let m=[12_406,5_618,2_794];
    let p=|a:(u8,u8),b:(u8,u8),c:(u8,u8)|sevens([card(a.0,a.1),card(b.0,b.1),card(c.0,c.1)],m);
    // as it stands on the screen: diamonds, another suit, one color, any three, the first two, one of the first two
    assert_eq!(p((7,2),(7,2),(7,2)),(12_406,"three sevens of diamonds",Some(MEGA)));assert_eq!(p((7,0),(7,0),(7,0)),(5_618,"three suited sevens",Some(MAJOR)));assert_eq!(p((7,1),(7,1),(7,1)).2,Some(MAJOR));
    assert_eq!(p((7,1),(7,2),(7,2)),(2_794,"three sevens of one color",Some(MINOR)));assert_eq!(p((7,0),(7,3),(7,0)).2,Some(MINOR));assert_eq!(p((7,0),(7,1),(7,0)),(1000,"three sevens",None));
    assert_eq!(p((7,0),(7,1),(13,0)).0,125);assert_eq!(p((7,0),(13,1),(9,0)).0,10);assert_eq!(p((13,0),(7,1),(9,0)).0,10);
    // the dealer's seven only counts after two of his own
    assert_eq!(p((7,0),(13,1),(7,0)).0,10);assert_eq!(p((1,0),(13,1),(7,0)),(0,"",None));
}
/// Every hand of six decks once, weighed: what a dollar brings back on both bets.
#[test]fn what_the_side_bets_give_back(){
    use resort_games::cards::card;let deck:Vec<u8>=(0..52u8).map(|k|card(k%13+1,k/13)).collect();let left=|used:&[u8],c:u8|6-used.iter().filter(|&&u|u==c).count() as u64;
    let (mut n,mut s7,mut s3,mut hits)=(0u64,0u64,0u64,[0u64;5]);
    for &a in &deck{for &b in &deck{let w2=6*left(&[a],b);for &c in &deck{let w=w2*left(&[a,b],c);n+=w;
        s7+=w*sevens([a,b,c],[10_000,5_000,2_500]).0 as u64;let (o,_)=triple([a,b,c]);if o>0{s3+=w*(o as u64+1)}hits[match o{0=>0,5=>1,10=>2,20=>3,_=>4}]+=w}}}
    assert_eq!(n,312*311*310);let f=|k:usize|hits[k] as f64/n as f64*100.;let (b7,b3)=(s7 as f64/n as f64/5.,s3 as f64/n as f64);
    println!("Legendary 7's give back {b7:.4} (the meters where they begin), Triple Legend {b3:.4}: flush {:.2} %, straight {:.2} %, three of a kind {:.3} %, straight flush {:.3} %",f(1),f(2),f(3),f(4));
    assert!((0.52..0.56).contains(&b7),"{b7}");assert!((0.84..0.90).contains(&b3),"{b3}");assert!((f(1)-5.84).abs()<0.03&&(f(2)-3.10).abs()<0.03&&(f(3)-0.525).abs()<0.01&&(f(4)-0.207).abs()<0.01);
}
#[test]fn the_three_card_bonus(){
    use resort_games::cards::card;let p=|a:(u8,u8),b:(u8,u8),c:(u8,u8)|triple([card(a.0,a.1),card(b.0,b.1),card(c.0,c.1)]);
    assert_eq!(p((5,1),(7,1),(6,1)),(30,"a straight flush"));assert_eq!(p((1,3),(13,3),(12,3)).0,30);assert_eq!(p((2,3),(1,3),(3,3)).0,30);assert_eq!(p((9,0),(9,0),(9,0)).0,20);assert_eq!(p((9,0),(9,1),(9,2)),(20,"three of a kind"));
    assert_eq!(p((10,0),(12,1),(11,2)).0,10);assert_eq!(p((1,0),(2,1),(13,2)).0,0);assert_eq!(p((2,2),(9,2),(13,2)),(5,"a flush"));assert_eq!(p((9,0),(9,1),(10,2)),(0,""));
}
#[test]fn the_side_bets_go_along_until_he_takes_them_off(){
    use resort_games::table::Session;
    let (mut plain,mut paid,mut three)=(0,[0;2],0);
    for seed in 0..400u64{
        let mut s=Session::new(Reveal::new(resort_games::blackjack::Blackjack::new(seed)));let mut h=Desk{cash:100_000,now:5_000,..Desk::default()};s.sit(&mut h);s.tick(&mut h,true);
        // right of the ring the sevens, on or off; left of it the three card bonus, five, ten, twenty-five and off again; X both together
        let mut go=|s:&mut Session<_>,h:&mut Desk,n:Nav|s.rail(h,n,true,false,&mut 0);
        go(&mut s,&mut h,Nav::Right);assert_eq!(s.extra(),[5,0]);go(&mut s,&mut h,Nav::Right);assert_eq!(s.extra(),[0,0]);for want in [5,10,25,0]{go(&mut s,&mut h,Nav::Left);assert_eq!(s.extra(),[0,want])}
        go(&mut s,&mut h,Nav::Take);assert_eq!(s.extra(),[5,5]);if seed%2==1{go(&mut s,&mut h,Nav::Left)}let own=if seed%2==1{10}else{5};let chip=s.chip();go(&mut s,&mut h,Nav::Up);assert!(s.chip()>chip);go(&mut s,&mut h,Nav::Down);assert_eq!(s.chip(),chip);
        let had=h.cash;let t0=h.now;go(&mut s,&mut h,Nav::Select);s.game.opened(h.now);assert!(s.game.dealing(h.now));
        assert_eq!(s.game.side,[5,own],"seed {seed}");let c:Vec<u8>=s.game.inner.hands()[0].cards.as_slice()[..2].iter().chain(&s.game.inner.dealer()[..1]).copied().collect();
        let (want,_,falls)=sevens([c[0],c[1],c[2]],[0;3]);if falls.is_none(){assert_eq!(s.game.side_paid[0],want,"seed {seed}")}else{assert!(s.game.side_paid[0]>2000)}
        let (odds,_)=triple([c[0],c[1],c[2]]);assert_eq!(s.game.side_paid[1],if odds>0{own*(odds+1)}else{0},"seed {seed}");
        let mut asked=0;
        for _ in 0..4000{h.now=h.now.wrapping_add(40);s.tick(&mut h,true);if matches!(s.state,State::Result{..}){break}if s.state==State::Playing&&!s.game.dealing(h.now){if asked==0{asked=h.now-t0}if h.now-t0>asked+80{assert!(s.game.sides_known())}go(&mut s,&mut h,Nav::Down);go(&mut s,&mut h,Nav::Select)}}
        // he is not asked before the dealer has settled both
        if asked>0{assert!(asked as u64>=OPENING+3*SPACING+settling(s.game.side,s.game.side_paid),"{asked}")}
        assert!(matches!(s.state,State::Result{..}));let main:i64=s.game.inner.hands().iter().map(|x|x.delta).sum::<i64>()+s.game.inner.insurance_paid() as i64-s.game.inner.insurance() as i64;assert_eq!(h.cash-had,main-5-own as i64+s.game.side_paid.iter().sum::<u32>() as i64,"seed {seed}");
        if s.game.side_paid[0]==0{plain+=1}else{paid[(s.game.side_paid[0]>10) as usize]+=1}three+=(s.game.side_paid[1]>0) as i32;
        go(&mut s,&mut h,Nav::Take);assert_eq!(s.extra(),[0,0]);go(&mut s,&mut h,Nav::Select);if s.in_round(){assert_eq!(s.game.side,[0,0])}
    }
    println!("of 400 hands {plain} without a seven, {} with one, {} with more; the three card bonus {three} times",paid[0],paid[1]);assert!((310..365).contains(&plain)&&paid[0]>40&&(20..60).contains(&three));
}
#[test]fn without_the_money_it_is_the_hand_alone(){
    use resort_games::table::Session;let mut s=Session::new(Reveal::new(resort_games::blackjack::Blackjack::new(3)));let mut h=Desk{cash:14,now:5_000,..Desk::default()};s.sit(&mut h);s.tick(&mut h,true);
    s.rail(&mut h,Nav::Take,true,false,&mut 0);s.rail(&mut h,Nav::Select,true,false,&mut 0);assert_eq!(s.game.side,[0,0]);assert!(s.game.inner.hands()[0].bet==10);
}

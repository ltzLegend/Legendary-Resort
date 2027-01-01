// Emit compact, public action cues only after a rules transition. Neither the input
// event alone nor an animation return value is authority for the balance or outcome.
/// At the wheels people stand (the owner, 29 Dec 2026: "standing should be the go to, not everyone sitting"): one stool is left, at the far end of
/// the numbers.
fn stands_at(k:usize)->bool{let q=&PLACES[k];matches!(FLOOR[q.site].code,b"07"|b"08"|b"T01")&&q.n!=4}
impl Trial {
 pub(crate) fn chair_no(&self)->u8{self.place.filter(|&k|!stands_at(k)).map(|k|PLACES[k].n).unwrap_or(0)}
 /// Where he stands at a wheel, turned to it.
 pub(crate) fn stand(&self)->Option<crate::motions::Mark>{let k=self.place.filter(|&k|stands_at(k))?;crate::display::at_the_wheel(FLOOR[PLACES[k].site].code,PLACES[k].feet)}
 pub(crate) fn requested(&self,p:Player)->Option<&'static crate::motions::Mark>{
    let i=self.invited?;
    let n=if FLOOR[i].min==0{0}else{let k=pick(i,p,self.held(i),|_|false)?;if stands_at(k){return None}PLACES[k].n};
    crate::motions::mark(FLOOR[i].code,n)
 }
 pub(crate) fn bj_action(&self)->Option<crate::motions::BlackjackAction>{
    macro_rules! bj {($s:ident)=>{{
        let g=&$s.game.inner;
        Some(crate::motions::BlackjackAction{hands:g.hands().len(),active:g.active(),
            returned:if matches!($s.state,State::Result{..}){$s.game.returned()}else{0},asked:g.asking()&&matches!($s.state,State::Playing)})
    }}}
    match self.game.as_ref()?{
        Game::G0(s)=>bj!(s),Game::G10(s)=>bj!(s),Game::G11(s)=>bj!(s),Game::G12(s)=>bj!(s),
        _=>None,
    }
 }
 pub(crate) fn trace(&self)->crate::motions::Trace{
    use crate::motions::Trace;
    fn tr<G:TableGame>(s:&Session<G>,len:usize,reels:bool,table:bool)->Trace{
        Trace{state:match s.state{State::Betting=>1,State::Playing=>2,State::Revealing{..}=>3,State::Result{..}=>4,_=>0},
         chips:if s.state==State::Betting{s.slip.total()}else{s.game.staked()},
         cards:len,reels,table}
    }
    let Some(g)=self.game.as_ref()else{return Trace::default()};
    macro_rules! bj{($s:ident)=>{tr($s,$s.game.hands().iter().map(|x|x.cards.as_slice().len()).sum(),false,true)}}
    match g{
        Game::G0(s)=>bj!(s),Game::G10(s)=>bj!(s),Game::G11(s)=>bj!(s),Game::G12(s)=>bj!(s),
        Game::G1(s)=>tr(s,0,false,true),Game::G13(s)=>tr(s,0,false,true),
        Game::G2(s)=>tr(s,0,false,false),Game::G9(s)=>tr(s,0,false,false),Game::G3(s)=>tr(s,0,false,false),
        Game::G4(s)=>tr(s,s.game.shown(),false,true),
        Game::G5(s)=>tr(s,s.game.shown,false,true),
        Game::G6(s)=>tr(s,0,true,false),Game::G7(s)=>tr(s,0,true,false),Game::G8(s)=>tr(s,0,false,false),
    }
 }
}


#[cfg(test)]
mod performance_sequence{
 use super::*;
 use crate::motions::{self,Kind};
 #[test]fn chair_and_session_agree_for_every_open_seat(){
  let (mut total,mut pilots)=(0,0);
  let pilot=crate::bank::stations().unwrap();
  for m in motions::MARKS{
   if m.id==b"F1"{continue} // one chair is his, and he begins with one press (final_play)
   let p=Player{p:m.foot,f:[0.,-1.],who:Id(44,5),can_talk:true};
   if let Some(i)=pilot.iter().position(|a|a.id.as_bytes()==m.id){
     assert_eq!(crate::bank::candidate(&pilot,p),Some(i),"pilot at {:?}",m.id);
     pilots+=1;continue
   }
   let who=p.who;
   let mut funds=economy::Session::default();funds.attach(who);assert!(funds.refresh());
   funds.exchange(who,funds.view(who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
   let mut q=EMPTY;q.live_controls=true;
   let site=FLOOR.iter().find(|a|a.code==m.id).unwrap();
   q.step(&mut funds,p,550,Cmd::None,None);
   // at a wheel he stands before the numbers, only the last place there is a stool
   let stands=matches!(m.id,b"07"|b"08"|b"T01")&&m.n!=4;
   if stands{assert!(q.requested(p).is_none())}else{let expect=q.requested(p).unwrap();assert_eq!(expect.id,m.id);assert_eq!(expect.n,m.n);assert!(q.stand().is_none())}
   q.step(&mut funds,p,610,Cmd::Talk,None);
   assert_eq!(q.id(),Some(m.id));assert_eq!(q.chair_no(),if stands{0}else{m.n});
   if stands{let k=q.stand().unwrap();assert_eq!(q.place_no(),Some(m.n));assert_eq!(k.id,m.id);assert!((k.yaw-m.yaw).abs()<1e-4&&(0.19..0.27).contains(&gap(k.foot,m.foot).sqrt())&&(k.foot[0]-m.foot[0]).abs()<1e-3,"{k:?} {m:?}")}else{assert!(q.stand().is_none())}
   let begin=q.trace();assert_eq!(begin.state,1);
   q.step(&mut funds,p,1970,Cmd::None,None);assert_eq!(q.trace(),begin);
   q.step(&mut funds,p,2020,Cmd::None,Some(Nav::Select));
   let next=q.trace();
   if matches!(site.game,0|29..=31){
     assert_eq!(begin.cue(next,true),3,"blackjack dealer");
   }else if (5..=7).contains(&site.game){
     assert_eq!(begin.cue(next,true),2,"stage a buy-in");
     q.step(&mut funds,p,2410,Cmd::None,Some(Nav::Select));
     assert_eq!(next.cue(q.trace(),true),3,"poker deal");
   }else if m.kind==Kind::Cabinet&&begin.reels{
     assert_eq!(begin.cue(next,true),1,"reel trigger at {}",String::from_utf8_lossy(m.id));
   }
   total+=1;
  }
  assert_eq!((total,pilots),(114,211));
 }
}


// Public edges used to choose a player gesture. Do not retain the deck,
// wager outcomes during a reveal, or bot decisions as a local player choice.
impl Trial{
 pub(crate) fn poker_action(&self,select:bool)->Option<crate::motions::PokerAction>{
    use crate::motions::PokerAction;
    let game=self.game.as_ref()?;
    match game{
       Game::G4(s)=>{
          let g=&s.game;
          Some(PokerAction{
              ultimate:true, stage:g.stage,
              peek:s.state==State::Playing&&g.stage==1&&(1875..2410).contains(&g.age),
              won:matches!(s.state,State::Result{..})&&g.returned()>0,
              // Reach only once chips arrive. If the result was dismissed
              // before the dealer paid, no delayed arm motion survives.
              collect:matches!(s.state,State::Result{..})&&g.returned()>0
                 &&(745..1050).contains(&g.age.saturating_sub(g.reveal_ms())),
              folded:g.stage==7,..Default::default()
          })
       }
       Game::G5(s)=>{
          let g=&s.game;
          let p=&g.seats[holdem::PLAYER];
          let (duration,age)=g.window(s.elapsed());
          let turn=s.state==State::Playing&&g.phase==holdem::Phase::Hand&&g.to_act==holdem::PLAYER;
          let choice=if turn&&select{
             let mut rows=resort_games::table::Actions::default();
             g.choices(&mut rows);
             rows.id(s.picked()).map(|id|match id{
                holdem::FOLD=>15,
                holdem::CALL if g.current==p.bet=>12,
                holdem::CALL if p.stack<=g.current.saturating_sub(p.bet)=>16,
                holdem::CALL=>13,
                holdem::ALL_IN=>16,
                _=>14,
             })
          }else{None};
          Some(PokerAction{
             turn,choice,folded:p.folded,committed:p.put_in,stage:g.shown as u32,
             peek:s.state==State::Playing&&duration==3400&&age>=2940,
             won:matches!(s.state,State::Result{..})&&p.won>0,..Default::default()
          })
       }
       _=>None
    }
 }
}

#[cfg(test)]mod poker_signals{
 use super::*;
 use crate::motions;
 #[test]fn real_table_16_odd_clock_and_cue_sequence(){
    let m=motions::mark(b"16",3).unwrap();
    let p=Player{p:m.foot,f:[0.,-1.],who:Id(44,5),can_talk:true};
    let mut funds=economy::Session::default();funds.attach(p.who);assert!(funds.refresh());
    funds.exchange(p.who,funds.view(p.who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
    let mut q=EMPTY;q.live_controls=true;
    q.step(&mut funds,p,550,Cmd::None,None);
    q.step(&mut funds,p,600,Cmd::Talk,None);
    let mut frame=|t,nav|{
       let accept=nav==Some(Nav::Select);
       let a=q.trace();let old=q.poker_action(accept);
       q.step(&mut funds,p,t,Cmd::None,nav);
       let b=q.trace();
       motions::poker_motion(a.cue(b,accept),a,b,old,q.poker_action(false),accept)
    };
    assert_eq!(frame(610,Some(Nav::Select)),2);
    assert_eq!(frame(710,Some(Nav::Select)),3);
    assert_eq!(frame(810,Some(Nav::Select)),0);
    assert_eq!(frame(2610,None),11);
    assert_eq!(frame(2740,None),0);
    assert_eq!(frame(3119,Some(Nav::Select)),0);
    assert_eq!(frame(3120,Some(Nav::Select)),12);
    assert_eq!(frame(4219,Some(Nav::Select)),0);
    assert_eq!(frame(4220,Some(Nav::Select)),12);
    assert_eq!(frame(6120,Some(Nav::Right)),0);
    assert_eq!(frame(6200,Some(Nav::Select)),15);
    assert_eq!(frame(6900,Some(Nav::Select)),0);
    assert_eq!(frame(8200,None),0);
 }
 #[test]fn poker_hole_lift_times_all_three_levels(){
    for id in [b"13",b"14",b"15"]{
       let m=motions::mark(id,3).unwrap();
       let p=Player{p:m.foot,f:[0.,-1.],who:Id(44,5),can_talk:true};
       let mut funds=economy::Session::default();funds.attach(p.who);assert!(funds.refresh());
       funds.exchange(p.who,funds.view(p.who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
       let mut q=EMPTY;q.live_controls=true;
       q.step(&mut funds,p,550,Cmd::None,None);
       q.step(&mut funds,p,600,Cmd::Talk,None);
       q.step(&mut funds,p,680,Cmd::None,Some(Nav::Select));
       q.step(&mut funds,p,925,Cmd::None,Some(Nav::Select));
       let mut peeks=0;
       for ms in [100,1600,2939,2940,3000,3180,3399,3400]{
          let a=q.trace();let old=q.poker_action(false);
          q.step(&mut funds,p,925+ms,Cmd::None,None);
          let b=q.trace();
          let code=motions::poker_motion(a.cue(b,false),a,b,old,q.poker_action(false),false);
          if code==11{peeks+=1;assert_eq!(ms,2940)}
          else{assert_eq!(code,0)}
       }
       assert_eq!(peeks,1);
    }
 }
}


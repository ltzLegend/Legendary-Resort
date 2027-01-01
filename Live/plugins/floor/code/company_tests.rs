// A blackjack table with several guests, played from the first bet to the empty felt: the real rules, the real clock and the picture of the table, picture by
// picture. Built with `--cfg paced`, because the other checks run the rules at the written pace and the table at its own.
use super::*;use crate::display::{Board,Seat21,Thing,Prop};use std::collections::HashMap;
fn dist(a:[f32;3],b:[f32;3])->f32{(0..3).map(|i|(a[i]-b[i]).powi(2)).sum::<f32>().sqrt()}
struct Run{trial:Trial,f:economy::Session,p:Player,b:Board,t:u32,own:u8,chairs:u8,cards:HashMap<u32,([f32;3],Thing)>,hands:Option<[[f32;3];2]>,/** the quickest hand and the longest step of a card, with where */quick:(f32,String),jump:(f32,String),/** what the others did with their hands, and when; since when his own money may be drawn in */deeds:Vec<(u32,u8,crate::display::Did)>,paid:Option<u32>}
impl Run{
 fn new(code:&[u8],own:u8,chairs:u8,seed:u32)->Self{
    let k=PLACES.iter().position(|q|FLOOR[q.site].code==code&&q.n==own).unwrap();let mut p=Player{who:Id(123,6),p:PLACES[k].feet,can_talk:true,f:[1.,0.]};p.p=PLACES[k].feet;
    let mut f=economy::Session::default();f.attach(p.who);let v=f.view(p.who).unwrap();f.exchange(p.who,v,chips::Exchange::Buy(800_000)).unwrap();
    let mut b=Board::new();b.real=true;b.half=true;b.seat=own;b.able=0b11111;
    let mut r=Run{trial:Trial{live_controls:true,..EMPTY},f,p,b,t:100_000+seed*977,own,chairs,cards:HashMap::new(),hands:None,quick:(0.,String::new()),jump:(0.,String::new()),deeds:vec![],paid:None};
    r.trial.on_floor(&mut r.f,p,r.t,Cmd::None,None,&[]);r.t+=8;r.trial.on_floor(&mut r.f,p,r.t,Cmd::Talk,None,&[]);assert!(r.trial.seated(),"no seat");r
 }
 fn mates(&self)->Vec<Seat21>{match self.trial.game.as_ref().unwrap(){Game::G0(s)=>s.game.mates.clone(),Game::G10(s)=>s.game.mates.clone(),Game::G11(s)=>s.game.mates.clone(),Game::G12(s)=>s.game.mates.clone(),_=>unreachable!()}}
 fn stack(&mut self,c:&[u8]){let fill=resort_games::cards::card(5,1);match self.trial.game.as_mut().unwrap(){Game::G0(s)=>s.game.inner.shoe.stack(c,fill),Game::G10(s)=>s.game.inner.shoe.stack(c,fill),Game::G11(s)=>s.game.inner.shoe.stack(c,fill),Game::G12(s)=>s.game.inner.shoe.stack(c,fill),_=>unreachable!()}}
 /// One picture, eight milliseconds later. Gives what the table shows.
 fn turn(&mut self,nav:Option<Nav>)->(crate::display::Public,Vec<Prop>){
    self.t+=8;let t=self.t;let blocked=self.b.held||self.b.busy(t);self.trial.on_floor(&mut self.f,self.p,t,Cmd::None,nav.filter(|_|!blocked),&[]);
    let l=&FLOOR[self.trial.active.unwrap()];let (own,chairs,level)=(self.own,self.chairs,self.trial.level);let g=self.trial.game.as_mut().unwrap();
    macro_rules! come{($s:ident)=>{if matches!($s.state,State::Betting|State::Idle|State::Offered){$s.game.company(own,chairs&!(1<<(own-1)))}}}
    match g{Game::G0(s)=>come!(s),Game::G10(s)=>come!(s),Game::G11(s)=>come!(s),Game::G12(s)=>come!(s),_=>{}}
    let v=g.show_state(l,level);self.b.mates=self.mates();
    let panel=resort_games::table::Panel::default();let c=self.b.clock(t);self.b.build(&v,&panel,c);let mut out=vec![];
    let s=self.b.play(&v,self.b.fine_(t as f64),t,own,&mut out).unwrap();
    let h=[s.hands[0].at,s.hands[1].at];if let Some(q)=self.hands{for k in 0..2{let z=dist(h[k],q[k])/0.008;if z>self.quick.0{self.quick=(z,format!("hand {k} at {:?} from {:?}, {:?}, ms {} cards {:?}",h[k],q[k],v.state,t,self.b.told21(t)))}}}self.hands=Some(h);
    {let mut k:Vec<u32>=out.iter().map(|q|q.key).collect();k.sort_unstable();let n=k.len();k.dedup();assert_eq!(k.len(),n,"a name twice at {t}");}
    let now:HashMap<u32,([f32;3],Thing)>=out.iter().filter(|q|q.thing.is_card()&&(0x100..0x400).contains(&q.key)).map(|q|(q.key,(q.at,q.thing))).collect();
    for (k,(a,_)) in &now{if let Some((o,_))=self.cards.get(k){let j=dist(*a,*o);if j>self.jump.0{self.jump=(j,format!("card {k:x} {:?} ms {t} from {o:?} to {a:?} {:?}",v.state,self.b.told21(t)))}}}
    // a tap and a wave only while it is his turn: his hand lies on the table then
    let turn=self.b.turn21(c);for (chair,did,_) in self.b.asks_of_others(v.id.starts_with('T'),c){if matches!(did,crate::display::Did::Tap|crate::display::Did::Wave){assert!(turn>>(chair-1)&1==1,"chair {chair} {did:?} out of turn");}self.deeds.push((t,chair,did))}
    if self.b.paid.get(){self.paid.get_or_insert(t);}else{self.paid=None}
    self.cards=now;(v,out)
 }
 fn chips(out:&[Prop],chair:u8)->(usize,usize){let k=0x7000+0x40*chair as u32;(out.iter().filter(|q|(k..k+0x20).contains(&q.key)).count(),out.iter().filter(|q|(k+0x20..k+0x40).contains(&q.key)).count())}
}
fn total(c:&[u8])->u32{resort_games::blackjack::count(c).total}
/// He went over 21: his bet and his cards are taken at once.
fn over_(m:&Seat21)->bool{m.plays&&total(&m.cards)>21}
/// One hand from the open bets to the open bets. He takes cards up to `until`. Says how long it took.
fn hand(r:&mut Run,until:u32,stacked:Option<&[u8]>)->String{hand_(r,until,stacked.unwrap_or(&[]),&mut |_|{})}
fn hand_(r:&mut Run,until:u32,stacked:&[u8],look:&mut dyn FnMut(&Run))->String{
    // the bets come one after the other, each to its ring
    let mut paid=None;let mut l=vec![];for _ in 0..450{l=r.turn(None).1}
    let mates=r.mates();let guests:Vec<u8>=(1..=5u8).filter(|&c|r.chairs>>(c-1)&1!=0&&c!=r.own).collect();assert_eq!(mates.len(),guests.len());
    for m in &mates{assert!(m.bet>0&&m.bet%2==0&&m.cards.is_empty());assert!(Run::chips(&l,m.chair).0>0,"no bet at chair {}",m.chair)}
    if !stacked.is_empty(){r.stack(stacked)}
    let start=r.t;r.turn(Some(Nav::Select));let mates=r.mates();assert!(mates.iter().all(|m|m.cards.len()>1),"nobody was dealt in: {mates:?}");
    let (mut asked,mut turned,mut result,mut over)=(None,None,None,None);let mut seen:HashMap<u32,u32>=HashMap::new();let mut won:HashMap<u8,bool>=HashMap::new();let mut waited=0;let mut lay:HashMap<u8,usize>=HashMap::new();
    for i in 0..9000u32{
       let blocked=r.b.held||r.b.busy(r.t);let mut nav=None;
       let playing=match r.trial.game.as_ref().unwrap(){Game::G0(s)=>s.state==State::Playing,Game::G10(s)=>s.state==State::Playing,Game::G11(s)=>s.state==State::Playing,Game::G12(s)=>s.state==State::Playing,_=>false};
       if playing&&!blocked{waited+=1;if waited==60{waited=0;nav=Some(Nav::Select)}}
       let (v,out)=if nav.is_some(){
          // the row he wants: hit or stand, no insurance
          let Some((asking,sum))=(match r.trial.game.as_ref().unwrap(){Game::G0(s)=>Some((s.game.inner.asking(),total(s.game.inner.hands()[0].cards.as_slice()))),Game::G10(s)=>Some((s.game.inner.asking(),total(s.game.inner.hands()[0].cards.as_slice()))),Game::G11(s)=>Some((s.game.inner.asking(),total(s.game.inner.hands()[0].cards.as_slice()))),Game::G12(s)=>Some((s.game.inner.asking(),total(s.game.inner.hands()[0].cards.as_slice()))),_=>None}) else{unreachable!()};
          if !asking{if asked.is_none(){asked=Some(r.t);
             // everybody before him has all his cards now, and they lie there
             for m in mates.iter().filter(|m|m.chair>r.own){for k in 0..m.cards.len(){let key=0x300+0x10*m.chair as u32+k as u32;assert!(r.cards.contains_key(&key)!=over_(m),"chair {} card {k} of {:?} when he is asked",m.chair,m.cards)}}
             for m in mates.iter().filter(|m|m.chair<r.own&&m.plays){assert!(!r.cards.contains_key(&(0x302+0x10*m.chair as u32)),"chair {} was served before him",m.chair)}}}
          if !asking&&sum>=until{r.turn(Some(Nav::Down));r.turn(Some(Nav::Select))}else{r.turn(Some(Nav::Select))}
       }else{r.turn(None)};
       for k in r.cards.keys(){seen.entry(*k).or_insert(r.t);}
       if let crate::display::Face::Hands(rows)=&v.face{if turned.is_none()&&rows[0].cards.get(1).is_some_and(|&c|c!=0){turned=Some(r.t);
          for m in mates.iter(){for k in 0..m.cards.len(){let key=0x300+0x10*m.chair as u32+k as u32;assert!(r.cards.contains_key(&key)!=over_(m),"chair {} card {k} when the dealer shows his: {mates:?}",m.chair)}}}}
       if matches!(v.state,State::Result{..}){if result.is_none(){result=Some(r.t)}for m in &mates{let (a,b)=Run::chips(&out,m.chair);if b>0{won.insert(m.chair,true);}lay.insert(m.chair,a);if over_(m){assert!(a==0&&b==0,"the bet of chair {} still lies there",m.chair)}}}
       if let Some(p)=r.paid{paid=Some(p)}if result.is_some()&&v.state==State::Betting{over=Some((r.t,i));break}if result.is_some(){look(r)}
    }
    let (over,_)=over.expect("the hand never ended");let last=r.mates();let _=last;
    for m in &mates{
       // nobody is dealt more or fewer cards than the rules say
       for k in 0..8{assert_eq!(seen.contains_key(&(0x300+0x10*m.chair as u32+k)),(k as usize)<m.cards.len(),"chair {} card {k} of {:?}",m.chair,m.cards)}}
    // everybody put his bet down himself, once, and whoever won drew it in, and his hand was back before the bets are open
    use crate::display::Did;for m in &mates{let of=|d:Did|r.deeds.iter().filter(|q|q.1==m.chair&&q.2==d&&q.0<=over).map(|q|q.0).collect::<Vec<_>>();assert_eq!(of(Did::Bet).len(),1,"chair {} bet {:?}, laid {:?}, mates {mates:?}, start {start} now {}",m.chair,r.deeds,r.b.laid,r.t);
       let back=last.iter().find(|q|q.chair==m.chair).map_or(0,|q|q.back);let _=back;let draws=of(Did::Draw);assert_eq!(draws.len(),won.contains_key(&m.chair) as usize,"chair {} draws {draws:?} won {won:?}",m.chair);
       if let Some(&d)=draws.first(){assert!(over-d>=1500,"chair {} has {} ms to draw it in",m.chair,over-d)}}
    if let Some(p)=paid{assert!(over-p>=1400,"he has {} ms to draw it in",over-p)}else{panic!("his bets were never settled")}
    // and then the felt is clear again
    r.deeds.clear();for _ in 0..900{r.turn(None);}assert!(r.cards.is_empty(),"cards are left: {:x?}",r.cards.keys().collect::<Vec<_>>());
    format!("whole {} ms, asked after {}, shown after {}, called after {}, open after {}",r.t-start,asked.map_or(0,|a:u32|a-start),turned.map_or(0,|a:u32|a-start),result.map_or(0,|a:u32|a-start),over-start)
}
#[test]fn a_whole_table_plays(){
    for (code,chairs) in [(&b"09"[..],0b10001u8),(b"10",0b01010),(b"T02",0b10001),(b"T02",0b01010)]{for own in 1..=5u8{if chairs>>(own-1)&1!=0{continue}
       if !PLACES.iter().any(|q|FLOOR[q.site].code==code&&q.n==own){continue}
       for seed in 0..5{let mut r=Run::new(code,own,chairs,seed*31+own as u32);let mut said=vec![];for n in 0..3{said.push(hand(&mut r,[17,12,22][n],None));}
          println!("{} chair {own} seed {seed}: quick {:.1} jump {:.3}",String::from_utf8_lossy(code),r.quick.0,r.jump.0);if seed==0{for s in said{println!("   {s}")}}
          if r.quick.0>5.6{println!("   {}",r.quick.1)}if r.jump.0>0.05{println!("   {}",r.jump.1)}
          assert!(r.quick.0<6.2&&r.jump.0<0.04,"{} chair {own} seed {seed}: {:?} {:?}",String::from_utf8_lossy(code),r.quick,r.jump);}
    }}
}

fn dealer(r:&Run)->Vec<u8>{match r.trial.game.as_ref().unwrap(){Game::G0(s)=>s.game.inner.dealer().to_vec(),_=>unreachable!()}}
/// The hands that do not go the usual way, with the cards laid ready: his first, the dealer's first, his second, the dealer's second, then the two of each
/// of the others from the dealer's left, then what they ask for, then his, then the dealer's.
#[test]fn hands_that_end_early(){
    let mut r=Run::new(b"09",3,0b10001,7);
    let mut go=|r:&mut Run,until:u32,c:&[u8]|{let bets:Vec<(u8,u32)>=r.mates().iter().map(|m|(m.chair,m.bet)).collect();let _=bets;let mut last=(vec![],vec![]);
       // what the rules said when the hand was over: looked at while the result stands
       let said=hand_(r,until,c,&mut |r|{if r.mates().iter().any(|m|!m.cards.is_empty()){last=(dealer(r),r.mates())}});println!("{said}");last};
    // the dealer has it under a ten: nobody plays, everybody loses
    let (d,m)=go(&mut r,17,&[0x09,0x0A,0x19,0x11,0x05,0x06,0x07,0x08]);assert_eq!(d.len(),2);assert!(m.iter().all(|m|m.cards.len()==2&&m.back==0&&!m.plays),"{m:?}");
    // an ace, no insurance, nothing under it: the first guest stands on 20, the last one has a blackjack, he stands; the dealer has 20
    let (d,m)=go(&mut r,17,&[0x09,0x01,0x19,0x19,0x0A,0x1A,0x11,0x1B]);assert_eq!(d.len(),2);assert_eq!(m.iter().map(|m|(m.chair,m.back)).collect::<Vec<_>>(),[(5,m[0].bet),(1,m[1].bet/2*5)]);
    // he has a blackjack himself and is paid; the others play on, and the dealer draws for them: 6, 10 and a 5
    let (d,m)=go(&mut r,17,&[0x01,0x06,0x1C,0x0A,0x0A,0x18,0x05,0x04,0x0A,0x15]);let _=m;assert!(d.len()>2,"{d:?}");
    // he goes over 21; two others still play, so the dealer draws
    let (d,m)=go(&mut r,17,&[0x0A,0x06,0x16,0x1A,0x0A,0x18,0x0B,0x19,0x1C,0x05]);assert_eq!(d,[0x06,0x1A,0x05]);assert!(m.iter().all(|m|m.cards.len()==2&&m.back==0),"{m:?}");
    // everybody goes over: the dealer only shows his second card
    let (d,m)=go(&mut r,17,&[0x0A,0x0A,0x16,0x15,0x1A,0x06,0x1B,0x05,0x2A,0x1C,0x2C,0x07]);assert_eq!(d.len(),2,"{d:?}");assert!(m.iter().all(|m|m.cards.len()==3&&m.back==0),"{m:?}");
    println!("quick {:?} jump {:?}",r.quick,r.jump);assert!(r.quick.0<6.2&&r.jump.0<0.04);
}
/// A pair of eights is split, the first hand goes over 21: its bet and its cards are off the felt before the second hand gets its card, with and without company.
#[test]fn a_split_hand_over_21_is_taken_at_once(){
    for chairs in [0u8,0b10001]{
       let mut r=Run::new(b"09",3,chairs,5);for _ in 0..450{r.turn(None);}
       let mut c=vec![0x08,0x06,0x18,0x1A];if chairs!=0{c.extend([0x0A,0x1B,0x2A,0x09])}c.extend([0x0C,0x0D,0x1C,0x05]);r.stack(&c);
       r.turn(Some(Nav::Select));let mut step=0;let mut calm=0;let (mut gone,mut new,mut paid)=(None,None,None);let mut first:Vec<u32>=vec![];let mut all=vec![];
       for _ in 0..9000{
          let blocked=r.b.held||r.b.busy(r.t);let (state,hands)=match r.trial.game.as_ref().unwrap(){Game::G0(s)=>(s.state,s.game.inner.hands().iter().map(|h|h.cards.as_slice().to_vec()).collect::<Vec<_>>()),_=>unreachable!()};
          calm=if state==State::Playing&&!blocked{calm+1}else{0};
          let out=if calm==40{calm=0;step+=1;match step{
             1=>{for _ in 0..3{r.turn(Some(Nav::Down));}r.turn(Some(Nav::Select)).1}      // the last row: split
             2=>{first=r.b.keys21(1);assert_eq!(first.len(),2,"{hands:?}");r.turn(Some(Nav::Select)).1}      // a card for the first hand: 28
             3=>{assert_eq!(hands.len(),2);assert!(total(&hands[0])>21&&total(&hands[1])==18,"{hands:?}");r.turn(Some(Nav::Down));r.turn(Some(Nav::Select)).1}
             _=>panic!("asked once more: {hands:?}")}}else{r.turn(None).1};
          if step==2&&r.b.keys21(1).len()==3{first=r.b.keys21(1)}
          if step>=2&&first.len()==3{let lies=first.iter().any(|k|r.cards.contains_key(k));if !lies{gone.get_or_insert(r.t);}
             if r.b.keys21(2).iter().filter(|k|r.cards.contains_key(k)).count()==2{new.get_or_insert(r.t);}}
          let bets=out.iter().filter(|q|(0x1000..0x5000).contains(&q.key)).count();if step>=2&&bets==1&&paid.is_none(){paid=Some(r.t)}all.push(bets);
          if step==3&&matches!(state,State::Betting){break}
       }
       let (gone,new,paid)=(gone.expect("its cards are never taken"),new.expect("the second hand never got its card"),paid.expect("its bet is never taken"));
       println!("chairs {chairs:05b}: bet away {paid}, cards away {gone}, the next card lies there {new}; quick {:?} jump {:?}",r.quick,r.jump);
       assert!(paid<gone&&gone<new&&new-gone<2600,"{paid} {gone} {new}");assert!(r.quick.0<6.2&&r.jump.0<0.04);
       for _ in 0..900{r.turn(None);}assert!(r.cards.is_empty());
    }
}

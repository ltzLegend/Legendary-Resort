// A hand of Hold'em move by move. The rules only tell how it stands now; the dealer's scene and the players' own hands need to know
// who has just bet, checked or thrown his cards away, and what lay before everyone in each street.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Tale{
 /** a hand is on, or its end is being shown */pub on:bool,/** 0 before the flop, 3 the river */pub street:usize,/** who got cards at all */pub dealt:[bool;6],
 /** what everyone put in, by street. He himself is 0 */pub bets:[[u32;6];4],/** the street in which he threw his cards away */pub out:[Option<u8>;6],
 /** the last move of a street was a bet: the dealer waits until it lies there */pub late:[bool;4],/** what he has left, without what he wins */pub left:[u32;6],pub won:[u32;6],pub over:bool,
 /** every single bet in the order it was made: street, seat, chips */pub adds:Vec<(u8,u8,u32)>,ins:[u32;6],act:u8}
fn street_of(shown:usize)->usize{match shown{0=>0,3=>1,4=>2,_=>3}}
impl Tale{
 /// A hand seen for the first time at its end, or in a test: everything lies in the first street.
 pub fn guess(p:&Pot,own:bool,out:bool,shown:usize,over:bool)->Tale{
    let mut t=Tale{on:true,over,street:street_of(shown),left:p.stacks,..Tale::default()};
    t.dealt[0]=own;t.put(0,0,p.live);if out{t.out[0]=Some(0)}
    for (j,o) in p.others.iter().enumerate(){if let Some(o)=o{t.dealt[j+1]=true;t.put(0,j+1,o.stake)}}
    t
 }
 fn put(&mut self,q:usize,i:usize,w:u32){if w>0{self.bets[q][i]+=w;self.adds.push((q as u8,i as u8,w))}}
 /// Which of his bets in this street the last one was, counted from 0.
 pub fn last_put(&self,i:usize)->usize{let Some(&(q,..))=self.adds.iter().rev().find(|a|a.1==i as u8) else{return 0};self.adds.iter().filter(|a|a.0==q&&a.1==i as u8).count()-1}
 /// The table as it is now. What has changed since: who has done what, and how long after now (ms). `small`: the small blind.
 pub fn hear(&mut self,p:&Pot,shown:usize,done:bool,small:usize)->Vec<(usize,Did,u32)>{
    let sum=|a:&[u32;6]|a.iter().sum::<u32>();let street=street_of(shown);let mut deeds=vec![];
    if done{
       if !self.on||self.over{return deeds}
       // the rules have paid out already: the last one put in what the pot has more than was known
       let q=self.street;let more=sum(&p.won).saturating_sub(sum(&self.ins));let a=self.act as usize;
       if a<6{if p.out>>a&1==1&&self.out[a].is_none(){self.out[a]=Some(q as u8);self.late[q]=false;deeds.push((a,Did::Fold,0))}
          else if more>0{self.put(q,a,more);self.ins[a]+=more;self.late[q]=true;deeds.push((a,Did::Bet,0))}
          else{self.late[q]=false;deeds.push((a,Did::Knock,0))}}
       self.over=true;self.won=p.won;self.left=std::array::from_fn(|i|p.stacks[i].saturating_sub(p.won[i]));self.street=street.max(q);return deeds
    }
    if !self.on||self.over||sum(&p.ins)<sum(&self.ins){
       *self=Tale::default();if sum(&p.ins)==0{return deeds}
       // a new hand: both blinds lie there before the first card comes
       *self=Tale{on:true,street,dealt:std::array::from_fn(|i|p.out>>i&1==0),left:p.stacks,ins:p.ins,act:p.act,..Tale::default()};
       for k in 0..6{let i=(small+k)%6;if p.ins[i]>0{self.put(street,i,p.ins[i]);deeds.push((i,Did::Bet,0))}}
       return deeds
    }
    let q=self.street;
    for i in 0..6{
       let more=p.ins[i].saturating_sub(self.ins[i]);
       if more>0{self.put(q,i,more);self.late[q]=true;deeds.push((i,if p.stacks[i]==0{Did::Shove}else{Did::Bet},0))}
       else if p.out>>i&1==1&&self.dealt[i]&&self.out[i].is_none(){self.out[i]=Some(q as u8);self.late[q]=false;deeds.push((i,Did::Fold,0))}
       else if i==self.act as usize&&(p.act!=self.act||street!=q){self.late[q]=false;deeds.push((i,Did::Knock,0))}
    }
    self.ins=p.ins;self.act=p.act;self.left=p.stacks;self.street=street;deeds
 }
 /// Another number whenever the scene has to be told anew.
 pub fn mark(&self)->u64{let mut h=self.street as u64+8*self.over as u64+16*self.adds.len() as u64;for o in self.out{h=h*7+o.map_or(0,|q|q as u64+1)}for l in self.late{h=h*2+l as u64}h.wrapping_mul(0x9E37_79B9_7F4A_7C15)}
 /// Who still has his cards.
 pub fn live(&self,i:usize)->bool{self.dealt[i]&&self.out[i].is_none()}
}
#[cfg(test)]
mod tale_tests{
 use super::*;use resort_games::{holdem::{*,bots::Move},table::TableGame,wager::BetSlip};
 fn pot(g:&Holdem)->Pot{let n=|f:&dyn Fn(usize)->u32|std::array::from_fn(|j|f((PLAYER+j)%SEATS));
    Pot{tour:None,stack:0,total:g.pot(),live:g.seats[PLAYER].put_in,min:0,turn:None,others:[None;5],stacks:n(&|i|g.seats[i].stack),ins:n(&|i|g.seats[i].put_in),won:n(&|i|g.seats[i].won),
       out:(0..6).fold(0,|a,j|a|(g.seats[(PLAYER+j)%SEATS].folded as u8)<<j),act:if g.phase==Phase::Hand{((g.to_act+SEATS-PLAYER)%SEATS) as u8}else{255},tale:Tale::default()}}
 /// Whole hands of the real rules: every move is told once, by the one who made it, and the chips add up.
 #[test]fn every_move_is_told_and_the_chips_add_up(){
    let mut moves=[0usize;5];
    for seed in 1..400u64{
       let mut g=Holdem::new(&LOW,seed);
       for h in 0..6{
          if g.seats[PLAYER].stack<20{g.seats[PLAYER].stack=200}g.start(&BetSlip::default());let mut t=Tale::default();let mut told=vec![];let before:u32=g.seats.iter().map(|s|s.stack+s.put_in).sum();
          let first=t.hear(&pot(&g),g.shown,g.phase==Phase::Done,(g.small_blind()+SEATS-PLAYER)%SEATS);assert_eq!(first.len(),2,"two blinds");assert!(first.iter().all(|d|d.1==Did::Bet));
          let mut dice=seed.wrapping_mul(0x9E37_79B9).wrapping_add(h);let mut guard=0;
          while g.phase==Phase::Hand{guard+=1;assert!(guard<200);
             let a=(g.to_act+SEATS-PLAYER)%SEATS;dice^=dice<<13;dice^=dice>>7;dice^=dice<<17;
             let mv=match dice%10{0|1=>Move::Fold,2=>Move::RaiseTo(g.current+g.stakes.big*2),3 if dice>>9&7==0=>Move::RaiseTo(1_000_000),_=>if dice>>20&1==0{Move::Check}else{Move::Call}};
             g.apply(mv);let d=t.hear(&pot(&g),g.shown,g.phase==Phase::Done,0);assert_eq!(d.len(),1,"one move, one deed: {d:?}");assert_eq!(d[0].0,a);
             moves[match d[0].1{Did::Bet=>0,Did::Shove=>1,Did::Fold=>2,Did::Knock=>3,_=>4}]+=1;told.push(d[0]);
             assert!(t.hear(&pot(&g),g.shown,g.phase==Phase::Done,0).is_empty(),"told twice");
          }
          let all:u32=t.bets.iter().flatten().sum();let won:u32=t.won.iter().sum();assert_eq!(all,won,"seed {seed} hand {h}");assert_eq!(all,t.adds.iter().map(|a|a.2).sum::<u32>());
          assert_eq!(before,t.left.iter().sum::<u32>()+won);assert!(t.over&&(0..6).any(|i|t.live(i)));
       }
    }
    assert!(moves[..4].iter().all(|&n|n>40),"{moves:?}");assert_eq!(moves[4],0);
 }
}

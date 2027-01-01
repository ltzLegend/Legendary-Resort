// The dealer's hands follow what moves on the cloth: the left one draws from the shoe, the right one takes the card at the
// pass, lays it down, turns the hole card, takes and pays, and gathers the cards. Points are where the fingers are, in the
// cloth's metres. None: the arm goes back to the dealer's own stance by itself.
type Spot3=(f32,f32,f32);
pub type Hands=[Option<Spot3>;2];
fn between(a:Spot3,b:Spot3,k:f32,lift:f32)->Spot3{let k=ease(k);(blend(a.0,b.0,k),blend(a.1,b.1,k),blend(a.2,b.2,k)+lift*(std::f32::consts::PI*k).sin())}
/// Ready to take the next card, a hand's width in front of the chip tray.
const READY:Spot3=(-0.06,0.330,0.060);
const LEAD:u32=180;
/// The left hand lets go of a card at this part of its way, the right hand has it from here on.
const TAKEN:f32=0.42;
const HOLD:u32=50;
/// The money is done; from here the right hand goes for the cards.
const DONE:f32=1180.;
/// `cards`: place and arrival of every card, in any order.
pub fn dealing(cards:&[(Spot3,Arrival)],t:u32)->Hands{
 let mut out=[None;2];let age=|a:&Arrival|t.wrapping_sub(a.when) as i32;let taken=(SLIDE as f32*0.5) as i32;
 // left: the first card that is not yet out of its hand
 if let Some((to,a)) = cards.iter().filter(|(_,a)|!a.flip&&age(a)>=-(LEAD as i32)&&age(a)<taken).max_by_key(|(_,a)|age(a)){
    let k=age(a);
    let last=cards.iter().filter(|(_,b)|!b.flip&&b.when!=a.when&&{let d=a.when.wrapping_sub(b.when) as i32;d>0&&d<=LEAD as i32+taken}).max_by_key(|(_,b)|b.when);
    let from=last.map_or((0.30,0.345,0.075),|(p,_)|{let q=thrown(*p,ease(taken as f32/SLIDE as f32));(q.0,q.1,q.2+0.004)});
    let begin=last.map_or(-(LEAD as i32),|(_,b)|taken-a.when.wrapping_sub(b.when) as i32);
    out[0]=Some(if k<0{between(from,MOUTH,(k-begin) as f32/(-begin).max(1) as f32,0.02)}else{let p=thrown(*to,ease(k as f32/SLIDE as f32));(p.0,p.1,p.2+0.004)});
 }
 // right: the card it has or gets next, and where it was before
 let mine=|a:&Arrival|if a.flip{(-150,SLIDE as i32+HOLD as i32)}else{(-(LEAD as i32),SLIDE as i32+HOLD as i32)};
 let now=cards.iter().filter(|(_,a)|{let (from,to)=mine(a);age(a)>=from&&age(a)<to}).max_by_key(|(_,a)|age(a));
 if let Some((to,a))=now{
    let k=age(a);
    out[1]=Some(if a.flip{
       let edge=(to.0+0.030,to.1+0.01,to.2+0.012);
       if k<0{between(READY,edge,1.+k as f32/150.,0.03)}else{let q=ease(k as f32/SLIDE as f32);(edge.0-0.050*q,edge.1,edge.2+0.035*(std::f32::consts::PI*q).sin())}
    }else{
       let before=cards.iter().filter(|(_,b)|b.when!=a.when&&{let d=a.when.wrapping_sub(b.when) as i32;d>0&&d<700}).min_by_key(|(_,b)|a.when.wrapping_sub(b.when));
       let q=ease(k.max(0) as f32/SLIDE as f32);
       if q<TAKEN{
          let from=before.map_or(READY,|(p,_)|*p);let pass=thrown(*to,TAKEN);
          let begin=before.map_or(-(LEAD as i32),|(_,b)|SLIDE as i32+HOLD as i32-a.when.wrapping_sub(b.when) as i32);
          let end=(SLIDE as f32*0.44) as i32;
          between(from,pass,(k-begin) as f32/(end-begin).max(1) as f32,0.035)
       }else{let p=thrown(*to,q);(p.0,p.1,p.2+0.004)}
    });
 }
 out
}
impl Board{
 /// Left and right hand of the dealer at the player's table.
 pub fn dealer_hands(&self,v:&Public,t:u32,chair:u8)->Hands{
    if self.station!=v.id||v.state==State::Betting{return [None;2]}
    let Face::Hands(rows)=&v.face else{return [None;2]};
    let mut cards=Vec::new();
    if v.single{self.blackjack_cards(v,rows,t,chair,|_,to,_,a,slid|if !slid{cards.push((to,a))})}else{return [None;2]}
    if let Some(ms)=self.since_result(v,t){return self.settling(v,rows,&cards,ms,chair)}
    dealing(&cards,t)
 }
 fn settling(&self,v:&Public,rows:&[CardRow],cards:&[(Spot3,Arrival)],ms:u32,chair:u8)->Hands{
    let (hand,wager)=blackjack_anchors(v.id.starts_with('T'),chair);let up=unit((hand.0-wager.0,hand.1-wager.1));let right=(up.1,-up.0);
    let ring=(wager.0,wager.1,0.022);let tray=(TRAY.0,TRAY.1-0.02,0.050);let t=ms as f32;let mut out=[None;2];
    let bet=rows.get(1).map_or(0,|r|if r.bet==0{v.stake}else{r.bet});let back=v.placed.first().copied().unwrap_or(0);
    if t<DONE{
       out[1]=if bet==0{None}else if back==0{
          Some(if t<LOST.0{between(READY,ring,t/LOST.0,0.05)}else if t<LOST.0+LOST.1{let k=ease((t-LOST.0)/LOST.1);(blend(ring.0,tray.0,k),blend(ring.1,tray.1,k),0.024+TRAY.2*k)}else{between(tray,READY,(t-LOST.0-LOST.1)/80.,0.0)})
       }else if back>bet{
          let to=(ring.0+right.0*0.046,ring.1+right.1*0.046,0.030);
          Some(if t<WON.0{between(READY,tray,t/WON.0,0.02)}else if t<WON.0+WON.1{let k=ease((t-WON.0)/WON.1);(blend(tray.0,to.0,k),blend(tray.1,to.1,k),0.045+0.05*k*(1.-k))}else{between(to,READY,(t-WON.0-WON.1)/260.,0.04)})
       }else{None};
       return out
    }
    let (from,long)=(SWEEP.0 as f32,SWEEP.1 as f32);
    let first=cards.iter().skip_while(|(p,_)|(p.1-0.262).abs()<1e-4).last().or(cards.last()).map_or(READY,|c|c.0);
    if t<from{out[1]=Some(between(READY,first,(t-DONE)/(from-DONE),0.04))}
    else if t<from+long{let k=ease((t-from)/long);out[1]=Some((blend(first.0,DISCARD.0,k),blend(first.1,DISCARD.1,k),blend(first.2,DISCARD.2,k)+0.034*(std::f32::consts::PI*k).sin()))}
    else if t<from+long+160.{out[1]=Some(between(DISCARD,READY,(t-from-long)/160.,0.03))}
    out
 }
}
#[cfg(test)]
mod hand_tests{
 use super::*;
 fn four()->Vec<(Spot3,Arrival)>{
    let to=[(0.,-0.22,0.001),(-0.036,0.262,0.001),(0.027,-0.208,0.002),(0.036,0.262,0.002)];
    (0..4).map(|n|(to[n],Arrival{card:cards::card(n as u8+2,1),when:1180+300*n as u32,flip:false})).collect()
 }
 fn far(a:Spot3,b:Spot3)->f32{((a.0-b.0).powi(2)+(a.1-b.1).powi(2)+(a.2-b.2).powi(2)).sqrt()}
 #[test]fn the_hands_move_smoothly_through_an_opening_deal(){
    let c=four();let mut last:Hands=[None;2];
    for t in 1000..2700u32{
       let h=dealing(&c,t);
       for s in 0..2{if let (Some(a),Some(b))=(last[s],h[s]){assert!(far(a,b)<0.016,"hand {s} jumps {:.3} at {t}: {a:?} {b:?}",far(a,b))}}
       last=h;
    }
    assert_eq!(dealing(&c,900),[None;2]);assert_eq!(dealing(&c,2700),[None;2]);
 }
 #[test]fn a_card_is_always_in_a_hand_until_it_lies(){
    let c=four();
    for (to,a) in &c{for k in 0..SLIDE{
       let h=dealing(&c,a.when+k);let p=thrown(*to,ease(k as f32/SLIDE as f32));
       let near=h.iter().flatten().map(|q|far(*q,p)).fold(9.,f32::min);
       assert!(near<0.085,"{k}: {near}");
    }}
 }
 #[test]fn the_left_hand_is_at_the_shoe_when_a_card_leaves_it(){
    let c=four();for (_,a) in &c{let h=dealing(&c,a.when)[0].unwrap();assert!(far(h,MOUTH)<0.02,"{h:?}")}
 }
 #[test]fn settling_pays_takes_and_clears_without_a_jump(){
    let mut b=Board::new();b.station="12";
    for (stake,placed) in [(25,vec![0]),(25,vec![50]),(25,vec![25])]{
       let v=Public{single:true,placed,face:Face::Hands(vec![CardRow::new("Dealer",&[12,8]),CardRow::new("Your hand",&[8,7])]),title:"Blackjack",id:"12",
          state:State::Result{until:9000},age:0,limit:(10,500),bet:25,paid:0,stake,chip:25,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]};
       let Face::Hands(rows)=&v.face else{unreachable!()};let c=four();let mut last:Hands=[None;2];
       for ms in 0..2200{let h=b.settling(&v,rows,&c,ms,3);if let (Some(a),Some(q))=(last[1],h[1]){assert!(far(a,q)<0.02||ms==DONE as u32,"{ms} {a:?} {q:?}")}last=h}
       assert_eq!(b.settling(&v,rows,&c,2200,3),[None;2]);
    }
 }
}

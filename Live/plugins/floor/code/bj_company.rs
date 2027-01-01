// The other guests of a blackjack table are in the hand as well (31 December 2026; the owner, a dealer himself: "Npc players should be playing").
// They get their cards in the order a dealer serves them, first the guest at his left; those before the player play before he is asked, the others when
// he has finished; then the dealer draws, and settles one bet after the other from his right to his left. The rules (bj_reveal.rs) decide a whole hand
// when it begins, this file says when each part of it is seen. Both count with the same milliseconds, so neither has to wait for the other.
/// One of them in one hand.
#[derive(Clone,Debug,PartialEq,Default)]
pub(crate) struct Seat21{pub chair:u8,pub bet:u32,/** all his cards, also those he will ask for */pub cards:Vec<u8>,/** what comes back to him when it is over */pub back:u32,
 /** he has his turn: not with a blackjack, and not when the dealer has one */pub plays:bool}
/// He turns to the guest, the guest thinks, a card comes, he turns away: milliseconds by the clock on the wall.
const TO_HIM:f32=640.;const THINKS:f32=560.;const SERVES:f32=900.;const FROM_HIM:f32=300.;
/// Over 21: this hand is out.
fn out21(cards:&[u8])->bool{cards.iter().all(|&c|c!=0)&&resort_games::blackjack::count(cards).total>21}
/// How long the dealer is with a guest who ends with so many cards; whoever goes over 21 loses his bet and his cards at once.
fn with_guest(salon:bool,m:&Seat21)->f32{if !m.plays||m.cards.len()<2{return 0.}let more=(m.cards.len()-2) as f32;TO_HIM+SERVES*more+if out21(&m.cards){THINKS*more+sweep(salon,m.chair)[7]}else{THINKS*(more+1.)+FROM_HIM}}
/// A hand that has gone over 21 is off the felt before the dealer goes on, whoever still plays: its bet goes into the rack, its cards into the holder. Every dealer does it
/// that way; until 31 December 2026 both lay there to the end. Milliseconds from when its last card lies: over the chips, he has them, in the rack, let go; over the cards, he has
/// them, over the holder, dropped.
pub(crate) fn sweep(salon:bool,chair:u8)->[f32;8]{
 let (hand,w)=seat_cards(salon,chair);let up=unit((hand.0-w.0,hand.1-w.1));let spot=[w.0+up.0*0.027,w.1+up.1*0.027,0.];let cards=[hand.0,hand.1,0.];let rack=[0.045,0.405,0.];
 let way=|a:P3,b:P3,fast:f32,least:f32|(len3(sub3(b,a))/fast*1000.).max(least);
 // the hand that gave him the card is still there, or the other one comes from the rack
 let a=260.+way(if hand.0>0.6{by_rack().at}else{cards},spot,1.60,300.);let c=a+100.+way(spot,rack,1.70,480.);let e=c+110.+way(rack,cards,1.80,380.);let g=e+110.+way(cards,HOLDER,1.95,460.);
 [a,a+100.,c,c+110.,e,e+110.,g,g+130.]
}
/// When his card number `i` (2 is the first he asks for) leaves the shoe, counted from the beginning of his turn.
fn asked_for(i:usize)->f32{TO_HIM+THINKS*(i as f32-1.)+SERVES*(i as f32-2.)}
/// The same for the player's own hand, counted from when the rules take his last card for laid: the hand that lays it needs a moment more.
pub(crate) fn sweep_own(salon:bool,chair:u8)->f32{sweep(salon,chair)[7]+LAYS}
const LAYS:f32=SERVES-(SLIDE as f64*STEP) as f32;
/// How long he is with all of these, one after the other.
pub(crate) fn with_all<'a>(salon:bool,l:impl Iterator<Item=&'a Seat21>)->u64{l.map(|m|with_guest(salon,m)).sum::<f32>().ceil() as u64}
/// When the cards of the opening leave the shoe, counted from the first, in the deal's own milliseconds. `chairs`: in the order he serves them; twice round,
/// and a card of his own after each round. Where his right hand has just laid a card far away it needs a moment more before it takes the next one.
pub(crate) fn opening(salon:bool,chairs:&[u8])->Vec<u32>{
 let s=shoe(salon);let n=chairs.len()+1;let mut t=0;let mut l=Vec::with_capacity(2*n);
 let right=|k:usize|chairs.get(k%n).map(|&c|seat_cards(salon,c)).filter(|a|a.0.0<=0.6).filter(|_|k<2*n);
 for k in 0..2*n{
    // the left hand has just laid the dealer's own card, and lays that of the guest beside the shoe as well
    l.push(t);let mut gap=if n<3||k%n!=n-1{300}else if seat_cards(salon,chairs[0]).0.0>0.6{360}else{335};
    if let (Some((h,w)),Some(_))=(right(k),right(k+1)){
       let u=unit((h.0-w.0,h.1-w.1));let d=Dealt{key:0,to:[h.0,h.1,0.],up:[u.0,u.1,0.],card:0,t:0.,way:Way::Right};
       let back=len3(sub3([h.0,h.1,0.05],pass(&s).0))/2.0*1000.;gap=gap.max(((d.done(&s)+75.+back-OVER) as f64/STEP).ceil() as u32);
    }
    t+=gap;
 }
 l
}
/// The moment the last card of the opening lies there, in the same milliseconds, with the wave before the first one.
pub(crate) fn opened(salon:bool,chairs:&[u8])->u32{BEFORE+opening(salon,chairs).last().copied().unwrap_or(900)+SLIDE}
/// Who is served in which order: the guests and the player's own chair, from the dealer's left to his right.
pub(crate) fn served(own:u8,mates:&[Seat21])->Vec<u8>{let mut l:Vec<u8>=mates.iter().map(|m|m.chair).chain(Some(own)).collect();l.sort_unstable_by(|a,b|b.cmp(a));l.dedup();l}
/// With a ten up the dealer looks at his second card before anybody plays; an ace has its question first.
fn looks_for(up:u8)->f32{if resort_games::cards::rank(up)>=10{GAP+peek_for(0,0)}else{0.}}
/// From one bet to the next one when it is another guest's: his hand has a longer way, except by way of the rack. By what the two bets were (`kind`).
const ACROSS:[[f32;3];3]=[[70.,60.,90.],[400.,120.,400.],[400.,100.,400.]];
/// One bet at the end of a hand: whose (none: the player's hand `j`), when his hand turns to it, and what comes back.
#[derive(Clone,Copy,Debug,PartialEq)]
struct Due{mate:Option<usize>,j:usize,off:f32,bet:u32,back:u32,spot:P3,up:(f32,f32),right:(f32,f32),/** what is won lies here, counted from the bet */won:P3,name:u32}
/// A hand over 21 on its way off the felt: whose (none: the player's hand `j`), since when its last card lies there, and the moments of `sweep`.
#[derive(Clone,Copy,Debug,PartialEq)]
struct Swept{mate:Option<usize>,j:usize,chair:u8,ms:f32,t:[f32;8]}
/// The dealer's right hand when it has just dropped cards into the holder.
fn dropped()->Hand{hand(1,[HOLDER[0]+0.012,HOLDER[1]-0.010,0.112],8.,-26.,8.,OPEN)}
/// How far lost chips are from their place when they have made `k` of the way into the rack.
fn carried_off(spot:P3,slot:P3,k:f32)->P3{sub3(add3(blend3(spot,slot,k),[0.,0.,0.050*16.*k*k*(1.-k)*(1.-k)+0.012*k]),spot)}
/// The names of a guest's things on the felt: his cards, his bet, and with 0x20 more what he has won.
fn mate_card(chair:u8,i:usize)->u32{0x300+0x10*chair as u32+i as u32}
fn mate_chips(chair:u8)->u32{0x7000+0x40*chair as u32}
fn slot_in(slots:&[u32],order:usize)->u32{match slots.last(){None=>300*order as u32,Some(&end)=>slots.get(order).copied().unwrap_or_else(||end+300*(order+1-slots.len()) as u32)}}
impl Deal{
 /// Before a new hand: who is in it. Without anybody else it is dealt as it always was.
 fn table(&mut self,salon:bool,own:u8,mates:&[Seat21]){
    self.seat=(salon,own);
    let chairs=if mates.is_empty(){vec![own]}else{served(own,mates)};
    self.seats=chairs.len();self.rank=chairs.iter().position(|&c|c==own).unwrap_or(0);self.slots=if mates.is_empty(){vec![]}else{opening(salon,&chairs)};
 }
 /// When card number `order` of the opening leaves the shoe.
 fn slot(&self,order:usize)->u32{slot_in(&self.slots,order)}
 /// From the player's second card to the dealer's second one, the last of the opening.
 fn after_second(&self)->u32{if self.slots.is_empty(){300}else{self.slot(2*self.seats+1)-self.slot(self.seats+1+self.rank)}}
 /// The first two cards of everybody else, together with the player's.
 fn serve(&mut self,own:u8,mates:&[Seat21],t:u32){
    let chairs=served(own,mates);self.turns=vec![None;mates.len()];self.answer=None;
    self.mates=mates.iter().map(|m|{let r=chairs.iter().position(|&c|c==m.chair).unwrap_or(0);
       m.cards.iter().take(2).enumerate().map(|(i,&card)|Arrival{card,when:t.wrapping_add(BEFORE+self.slot(i*chairs.len()+i+r)),flip:false,id:i as u8}).collect()}).collect();
    self.ready=t.wrapping_add(BEFORE+self.slot(2*chairs.len()+1)+SLIDE);
 }
 /// The turns of the others: those before him as soon as the dealer is free for them, the rest when he has finished. `sides`: so long the side bets take.
 fn crew(&mut self,v:&Public,own:u8,mates:&[Seat21],sides:f32,t:u32){
    if self.mates.is_empty()||self.mates.len()!=mates.len(){return}
    let units=|ms:f32|(ms as f64/STEP) as u32;let salon=self.seat.0;let up=self.rows.first().and_then(|r|r.first()).map_or(0,|a|a.card);let ace=resort_games::cards::rank(up)==1;
    let asking=matches!(v.prog[8],1|2);if asking{self.answer=Some((false,t))}else if let Some((false,_))=self.answer{self.answer=Some((true,t))}
    let over=matches!(v.state,State::Revealing{..}|State::Result{..});
    // an ace: first the question, then the look under it, then the first guest
    let mut free=self.ready.wrapping_add(units(sides+looks_for(up)));
    if ace{if let Some((true,at))=self.answer{let q=at.wrapping_add(units(peek_for(v.prog[6],v.prog[7])));if (q.wrapping_sub(free) as i32)>0{free=q}}}
    if v.state!=State::Playing&&!over||asking{return}
    if over{
       // his last card has to lie there first
       // (and if he went over 21, his hand has to be off the felt)
       let gone=units(sweep_own(salon,own));let last=self.rows.iter().skip(1).filter_map(|r|r.last().map(|a|a.when.wrapping_add(SLIDE+if out21(&r.iter().map(|a|a.card).collect::<Vec<_>>()){gone}else{0}))).max_by_key(|w|w.wrapping_sub(self.ready) as i32).unwrap_or(t);
       if (last.wrapping_sub(free) as i32)>0{free=last}if self.turns.iter().any(|q|q.is_none())&&(t.wrapping_sub(free) as i32)>0{free=t}
    }
    let mut at=free;let mut order:Vec<usize>=(0..mates.len()).collect();order.sort_by_key(|&i|std::cmp::Reverse(mates[i].chair));
    for i in order{
       let m=&mates[i];if m.chair<own&&!over{continue}
       if let Some((_,b))=self.turns[i]{if (b.wrapping_sub(at) as i32)>0{at=b}continue}
       let end=at.wrapping_add(units(with_guest(salon,m)));self.turns[i]=Some((at,end));
       for (k,&card) in m.cards.iter().enumerate().skip(2){if m.plays{self.mates[i].push(Arrival{card,when:at.wrapping_add(units(asked_for(k))),flip:false,id:k as u8})}}
       at=end;
    }
 }
 /// Somebody who sits before him still has his turn, or it has not even begun.
 fn others_first(&self,v:&Public,own:u8,mates:&[Seat21],t:u32)->bool{
    v.state==State::Playing&&!matches!(v.prog[8],1|2)&&self.mates.len()==mates.len()&&mates.iter().zip(&self.turns).any(|(m,q)|m.chair>own&&q.is_none_or(|(_,b)|(b.wrapping_sub(t) as i32)>0))
 }
 /// And when he has finished: the rest.
 fn others_after(&self,v:&Public,t:u32)->bool{matches!(v.state,State::Revealing{..}|State::Result{..})&&self.turns.iter().flatten().any(|&(_,b)|(b.wrapping_sub(t) as i32)>0)}
}
impl Board{
 /// For the checks: which cards are on their way, in milliseconds from now, and the turns.
 #[cfg(test)]pub(crate) fn told21(&self,t:u32)->String{let c=self.clock(t);let ms=|w:u32|(w.wrapping_sub(c) as i32 as f64*STEP) as i32;format!("his {:?} others {:?} turns {:?}",self.deal.rows.iter().map(|r|r.iter().map(|a|ms(a.when)).collect::<Vec<_>>()).collect::<Vec<_>>(),self.deal.mates.iter().map(|r|r.iter().map(|a|ms(a.when)).collect::<Vec<_>>()).collect::<Vec<_>>(),self.deal.turns.iter().map(|q|q.map(|(a,b)|(ms(a),ms(b)))).collect::<Vec<_>>())}
 /// Whether the others play this hand with him.
 fn many(&self)->bool{!self.mates.is_empty()&&self.deal.mates.len()==self.mates.len()}
 /// These hands went over 21 and are taken off the felt at once: any guest's, and the player's own if somebody else, or another hand of his, is in play.
 fn mate_out(&self,k:usize)->bool{self.many()&&self.mates[k].plays&&out21(&self.mates[k].cards)}
 fn own_out(&self,rows:&[CardRow],j:usize)->bool{(self.many()||rows.len()>2)&&j>0&&rows.get(j).is_some_and(|r|out21(&r.cards))}
 fn swept(&self,rows:&[CardRow],salon:bool,chair:u8,now:f64)->Vec<Swept>{
    let since=|w:u32|((now-w as f64)*STEP) as f32;let mut l=vec![];
    if self.many(){for (k,(m,q)) in self.mates.iter().zip(&self.deal.turns).enumerate(){if let Some((a,b))=*q{if a!=b&&self.mate_out(k){let t=sweep(salon,m.chair);l.push(Swept{mate:Some(k),j:0,chair:m.chair,ms:since(b)+t[7],t})}}}}
    for j in 1..rows.len(){if self.own_out(rows,j){if let Some(a)=self.deal.rows.get(j).and_then(|r|r.last()){l.push(Swept{mate:None,j,chair,ms:since(a.when+SLIDE)-LAYS,t:sweep(salon,chair)})}}}
    l
 }
 /// Whether this card belongs to that hand.
 fn of_hand(&self,q:&Swept,key:u32)->bool{match q.mate{Some(_)=>(mate_card(q.chair,0)..mate_card(q.chair,0)+0x10).contains(&key),None=>self.deal.rows.get(q.j).is_some_and(|r|r.iter().any(|a|0x200+a.id as u32==key))}}
 /// What is heard of it since the last picture.
 pub(crate) fn swept_heard(&self,v:&Public,chair:u8,now:f64)->Vec<(&'static str,f32)>{
    let was=self.swept_at.replace(now);let step=((now-was)*STEP) as f32;let mut l=vec![];let Face::Hands(rows)=&v.face else{return l};if !(0.0..500.).contains(&step)||self.station!=v.id||v.state==State::Betting{return l}
    for q in self.swept(rows,v.id.starts_with('T'),chair,now){let mut at=|t:f32,n:&'static str,loud:f32|if q.ms>=t&&q.ms-step<t{l.push((n,loud))};let two=q.chair as usize%2;
       at(q.t[1],"chip_2",0.42);at(q.t[2]-20.,["chip_tray_1","chip_tray_2"][two],0.58);at(q.t[5]+30.,["card_sweep_1","card_sweep_2"][two],0.52);at(q.t[7]-20.,["card_lay_1","card_lay_2"][two],0.46);}
    l
 }
 /// For the checks: the names of the cards of the player's hand `j`.
 #[cfg(test)]pub(crate) fn keys21(&self,j:usize)->Vec<u32>{self.deal.rows.get(j).map_or(vec![],|r|r.iter().map(|a|0x200+a.id as u32).collect())}
 /// What lies before one of the others.
 fn mate_cards(&self,salon:bool,now:f64,out:&mut Vec<Dealt>){
    for (k,(m,row)) in self.mates.iter().zip(&self.deal.mates).enumerate(){
       let (hand,wager)=seat_cards(salon,m.chair);let up=unit((hand.0-wager.0,hand.1-wager.1));let right=(up.1,-up.0);
       for (i,a) in row.iter().enumerate(){
          // what he asks for comes in his turn: before that his hands know nothing of it
          if i>1&&self.deal.turns.get(k).copied().flatten().is_none_or(|(a,_)|a as f64>now){continue}
          let (x,y)=fan(i,1);out.push(Dealt{key:mate_card(m.chair,i),to:[hand.0+right.0*x+up.0*y,hand.1+right.1*x+up.1*y,CARD_THICK*(0.8+i as f32)],up:[up.0,up.1,0.],card:a.card,
             t:((a.when as f64-now)*STEP) as f32,way:if hand.0>0.6{Way::Left}else{Way::Right}});
       }
    }
 }
 /// Both hands of a dealer who waits for this guest: a finger beside his cards, the other hand over the shoe; and the place of the card on top.
 fn waits_for(&self,s:&Shoe,salon:bool,k:usize,now:f64)->([Hand;2],P3){
    let m=&self.mates[k];let (hand,wager)=seat_cards(salon,m.chair);let up=unit((hand.0-wager.0,hand.1-wager.1));let right=(up.1,-up.0);
    let lie=self.deal.mates[k].iter().filter(|a|(a.when as f64)<now).count().max(1)-1;let (x,y)=fan(lie,1);let top=[hand.0+right.0*(x*0.5)+up.0*y,hand.1+right.1*(x*0.5)+up.1*y,0.];
    if hand.0>0.6{([pointing(0,top,[up.0,up.1,0.]),by_rack()],top)}else{([cover(s),pointing(1,top,[up.0,up.1,0.])],top)}
 }
 /// Where his hands are while the others play: with one after the other, on the way from one to the next, and at the end where `then` says. `his`: with the player, from whom he may come.
 /// None: nobody has a turn now or had one a moment ago.
 fn round(&self,s:&Shoe,salon:bool,chair:u8,now:f64,his:[Hand;2],then:[Hand;2])->Option<([Hand;2],Option<P3>)>{
    if self.deal.turns.iter().flatten().next().is_none(){return None}
    let mut l:Vec<(f64,f64,usize)>=self.deal.turns.iter().enumerate().filter_map(|(k,q)|q.filter(|q|q.0!=q.1).map(|(a,b)|(a as f64,b as f64,k))).collect();l.sort_by(|a,b|a.0.total_cmp(&b.0));
    let rest=[cover(s),by_rack()];let ms=|a:f64|((now-a)*STEP) as f32;
    // he leaves a guest from beside his cards, or from the holder when he has taken them away
    let leaves=|k:usize|if self.mate_out(k){[cover(s),dropped()]}else{self.waits_for(s,salon,k,now).0};
    let mix=|a:&[Hand;2],b:&[Hand;2],k:f32|->[Hand;2]{std::array::from_fn(|h|{let (p,q)=(a[h].flat(),b[h].flat());let mut o=Hand::of(&std::array::from_fn(|c|p[c]+(q[c]-p[c])*k));o.at[2]+=0.10*len3(sub3(a[h].at,b[h].at)).min(0.6)*(std::f32::consts::PI*k).sin();o})};
    // nobody before the player wanted anything: his hands come from the shoe and the rack
    let Some(i)=l.iter().rposition(|q|q.0<=now) else{
       let last=self.deal.turns.iter().zip(&self.mates).filter(|(_,m)|m.chair>chair).filter_map(|(q,_)|q.map(|q|q.1 as f64)).fold(f64::MIN,f64::max);let k=ms(last)/WAYS;return (0.0..1.0).contains(&k).then(||(mix(&rest,&then,swing(k)),None))};
    let q=l[i];
    if now>=q.1{let k=ms(q.1)/WAYS;return if k<1.{Some((mix(&leaves(q.2),&then,swing(k)),None))}else{None}}
    // he comes from the guest before, from the player, or from the shoe and the rack
    let from=if i>0&&q.0-l[i-1].1<8.{leaves(l[i-1].2)}else if self.mates[q.2].chair<chair{his}else{rest};let (to,top)=self.waits_for(s,salon,q.2,now);
    Some((mix(&from,&to,swing(ms(q.0)/WAYS)),Some(top)))
 }
 /// The others whose turn it is, was a moment ago or will be in a moment, one bit a chair: their hands lie on the table. Until 31 December 2026 a guest's hand went back to his chin after
 /// every tap, through his long hair, and tore it out over the table.
 pub(crate) fn turn21(&self,t:u32)->u8{
    let units=|ms:f32|(ms as f64/STEP) as u32;
    self.mates.iter().zip(&self.deal.turns).filter_map(|(m,q)|q.filter(|q|q.0!=q.1&&m.plays).map(|(a,b)|(m.chair,(a,if out21(&m.cards){b.wrapping_sub(units(sweep(self.deal.seat.0,m.chair)[7]))}else{b})))).filter(|(_,(a,b))|(t.wrapping_sub(a.wrapping_sub(units(300.))) as i32)>=0&&(b.wrapping_add(units(450.)).wrapping_sub(t) as i32)>=0).fold(0,|l,(c,_)|l|1<<(c.clamp(1,8)-1))
 }
 /// What the others do with their hands since the last picture: their bets, a tap for a card, a wave when they stand, and what they have won drawn in; the chair, what, and where on the cloth.
 pub(crate) fn asks_of_others(&self,salon:bool,t:u32)->Vec<(u8,Did,(f32,f32))>{
    let was=self.told.replace(t);let mut l:Vec<(u8,Did,(f32,f32))>=self.deeds.borrow_mut().drain(..).collect();if was==0||t.wrapping_sub(was)>400{return l}
    let units=|ms:f32|(ms as f64/STEP) as u32;let now=|w:u32|w.wrapping_sub(was).wrapping_sub(1)<t.wrapping_sub(was);
    for (m,q) in self.mates.iter().zip(&self.deal.turns){let Some((a,b))=*q else{continue};if !m.plays||a==b{continue}let at=seat_cards(salon,m.chair).0;
       // his hand is on the felt when the dealer takes the card
       for i in 2..m.cards.len(){if now(a.wrapping_add(units(asked_for(i)-500.))){l.push((m.chair,Did::Tap,at))}}
       if resort_games::blackjack::count(&m.cards).total<21&&now(b.wrapping_sub(units(FROM_HIM+THINKS-90.))){l.push((m.chair,Did::Wave,at))}}
    l
 }
 /// What is heard since the last picture when a hand is over: a lost bet in the rack, a win beside its bet, the two knocks of a push, the cards on their way to the holder.
 pub(crate) fn rattle(&self,v:&Public,chair:u8,real:u32)->Vec<(&'static str,f32)>{
    let mut l=vec![];let Face::Hands(rows)=&v.face else{return l};let Some((DealerStroke::Gather,_))=self.deal.strokes[0].filter(|_|matches!(v.state,State::Result{..})&&self.station==v.id) else{self.ended.set(None);return l};
    let (since,was)=self.ended.get().unwrap_or((real,-1.));let ms=real.wrapping_sub(since) as f32;self.ended.set(Some((since,ms)));if ms-was>500.{return l}let now=|at:f32|at>was&&at<=ms;
    let dues=self.dues(v,rows,v.id.starts_with('T'),chair);let of=|k:usize,a:[&'static str;2]|a[(k+since as usize/7)%2];
    for (k,d) in dues.iter().enumerate(){let mine=if d.mate.is_none(){1.}else{0.72};
       match kind(d.bet,d.back){0=>{if now(d.off+TAKE.1){l.push(("chip_2",0.45*mine))}if now(d.off+TAKE.2-20.){l.push((of(k,["chip_tray_1","chip_tray_2"]),0.62*mine))}}
          1=>{if now(d.off+PAY.1){l.push((of(k,["chips_cut_1","chips_cut_2"]),0.40*mine))}if now(d.off+PAY.2){l.push((of(k,["chips_stack_1","chips_stack_2"]),0.70*mine))}}
          _=>{if now(d.off+610.){l.push(("felt_tap_1",0.62*mine))}if now(d.off+850.){l.push(("felt_tap_2",0.55*mine))}}}}
    let e=self.old.borrow().end();if now(e.pick.1+30.){l.push((of(1,["card_sweep_1","card_sweep_2"]),0.60))}if now(e.gone-20.){l.push((of(0,["card_lay_1","card_lay_2"]),0.50))}
    l
 }
 /// Every bet of the table when the hand is over, in the order he settles them: from his right to his left.
 fn dues(&self,v:&Public,rows:&[CardRow],salon:bool,chair:u8)->Vec<Due>{
    let n=rows.len().saturating_sub(1).max(1);let mut l:Vec<Due>=vec![];
    let ring=|c:u8|{let (h,w)=seat_cards(salon,c);let up=unit((h.0-w.0,h.1-w.1));([w.0+up.0*0.027,w.1+up.1*0.027,0.],up,(up.1,-up.0))};
    let mate=|k:usize|{let m=&self.mates[k];let (spot,up,right)=ring(m.chair);Due{mate:Some(k),j:0,off:0.,bet:m.bet,back:m.back,spot,up,right,won:[right.0*0.046,right.1*0.046,0.],name:mate_chips(m.chair)}};
    let mut order:Vec<usize>=if self.deal.mates.len()==self.mates.len(){(0..self.mates.len()).collect()}else{vec![]};order.sort_by_key(|&k|self.mates[k].chair);
    l.extend(order.iter().filter(|&&k|self.mates[k].chair<chair&&!self.mate_out(k)).map(|&k|mate(k)));
    let (at,up,right)=ring(chair);
    for j in (1..=n).rev(){let bet=rows.get(j).map_or(0,|q|if q.bet==0&&n==1{v.stake}else{q.bet});let back=v.placed.get(j-1).copied().unwrap_or(0);if bet==0||self.own_out(rows,j){continue}
       let x=bet_lane(j,n);l.push(Due{mate:None,j,off:0.,bet,back,spot:[at[0]+right.0*x,at[1]+right.1*x,0.],up,right,won:if n==1{[right.0*0.046,right.1*0.046,0.]}else{[up.0*0.043,up.1*0.043,0.]},name:0x1000*self.deal.bets.get(j).copied().unwrap_or(j as u8) as u32})}
    l.extend(order.iter().filter(|&&k|self.mates[k].chair>chair&&!self.mate_out(k)).map(|&k|mate(k)));
    for i in 1..l.len(){let (a,b)=(l[i-1],l[i]);let (p,q)=(kind(a.bet,a.back),kind(b.bet,b.back));l[i].off=a.off+THEN[p][q]+if a.mate==b.mate{0.}else{ACROSS[p][q]}}
    l
 }
 /// The bets of the others: each is pushed onto its ring while the bets are open, and at the end goes into the rack or gets its win beside it.
 #[allow(clippy::too_many_arguments)]
 fn mates_money(&self,v:&Public,cloth:Cloth,salon:bool,real:u32,open:bool,since:Option<f32>,dues:&[Due],money:&[Option<P3>],swept:&[Swept],out:&mut Vec<Prop>){
    let mut laid=self.laid.borrow_mut();
    // after a hand everybody bets anew, also when the felt is clear at once (0x80: a hand has ended)
    if since.is_some(){self.drawn.set(self.drawn.get()|0x80)}else{if self.drawn.get()&0x80!=0{*laid=[None;7];self.laid_by.set(0)}self.drawn.set(0)}
    if self.mates.is_empty(){*laid=[None;7];self.laid_by.set(0);return}let betting=v.state==State::Betting;
    for (k,m) in self.mates.iter().enumerate(){
       let c=(m.chair as usize).min(6);let bit=1u8<<c;let led=self.able&bit>>1!=0;if m.bet==0||betting&&!open||!betting&&self.station!=v.id{laid[c]=None;self.laid_by.set(self.laid_by.get()&!bit);continue}
       let (h,w)=seat_cards(salon,m.chair);let up=unit((h.0-w.0,h.1-w.1));let right=(up.1,-up.0);let spot=[w.0+up.0*0.027,w.1+up.1*0.027,0.];let key=mate_chips(m.chair);
       // each in his own time; who was slow does it while the dealer closes the bets
       let at=match laid[c]{None if betting=>real.wrapping_add(700+(m.bet.wrapping_mul(37)+m.chair as u32*413)%1500),Some(a) if betting||(a.wrapping_sub(real) as i32)<=200=>a,_=>real.wrapping_add(60+90*k as u32)};laid[c]=Some(at);
       // with his hand from before him to the ring; if his arms cannot be led they slide there
       let ms=real.wrapping_sub(at) as i32;if ms<0{self.laid_by.set(self.laid_by.get()&!bit);continue}let mut hand=self.laid_by.get()&bit!=0;if !hand&&led&&ms<120{self.laid_by.set(self.laid_by.get()|bit);self.deeds.borrow_mut().push((m.chair,Did::Bet,(spot[0],spot[1])));hand=true}
       let far=if hand{0.}else{0.12*(1.-swing(ms as f32/430.))};let lies=[spot[0]-up.0*far,spot[1]-up.1*far,0.];
       // over 21: into the rack at once
       if let Some(q)=swept.iter().find(|q|q.mate==Some(k)&&q.ms>=q.t[1]){if q.ms<q.t[2]{let p=add3(spot,carried_off(spot,[channel(m.bet),0.405,0.],swing((q.ms-q.t[1])/(q.t[2]-q.t[1]))));pile(out,cloth,key,(p[0],p[1],p[2]),right,m.bet)}continue}
       let Some((ms,due))=since.zip(dues.iter().position(|d|d.mate==Some(k))) else{pile(out,cloth,key,(lies[0],lies[1],0.),right,m.bet);continue};let ms=ms-dues[due].off;
       if m.back==0{if ms<TAKE.2{let p=add3(spot,money.get(due).copied().flatten().filter(|_|ms>TAKE.1).unwrap_or([0.;3]));pile(out,cloth,key,(p[0],p[1],p[2]),right,m.bet)}}
       else{pile(out,cloth,key,(spot[0],spot[1],0.),right,m.bet);if m.back>m.bet&&ms>=PAY.1-40.{if let Some(p)=money.get(due).copied().flatten(){pile(out,cloth,key+0x20,(p[0],p[1],p[2]),right,m.back-m.bet)}
             // the dealer has let go of it: he draws it in, his bet with it
             if led&&ms>=PAY.2+DRAWN&&ms<PAY.2+DRAWN+700.&&self.drawn.get()&bit==0{self.drawn.set(self.drawn.get()|bit);self.deeds.borrow_mut().push((m.chair,Did::Draw,(spot[0]+right.0*0.023,spot[1]+right.1*0.023)))}}}
    }
 }
 /// The table is busy with others: his buttons wait. `t` in the deal's milliseconds.
 fn company_holds(&self,v:&Public,rows:&[CardRow],salon:bool,chair:u8,t:u32)->bool{
    if self.mates.is_empty()||self.deal.mates.len()!=self.mates.len(){return false}
    // (and until the dealer's hand has come from the guest before him to his cards)
    if self.deal.others_first(v,chair,&self.mates,t.wrapping_sub((WAYS as f64/STEP) as u32))||self.deal.others_after(v,t){return true}
    // the money of a whole table takes its time: until the last bet is settled
    matches!(v.state,State::Result{..})&&self.since_result(v,t).is_some_and(|ms|(ms as f64*STEP)<(self.dues(v,rows,salon,chair).last().map_or(0.,|d|d.off)+1360.) as f64)
 }
}
/// So long after the dealer has laid it down a guest reaches for what he has won.
const DRAWN:f32=420.;
/// So long his hands take from one guest to the next.
const WAYS:f32=560.;
/// How long the result of a hand stays before the bets are open again: until everybody is paid. `own`: so many hands of the player's are still there, `others`: of the guests'.
pub(crate) fn settling_all(own:usize,others:usize)->u64{let more=1500*own.saturating_sub(1) as u64;match (own,others){(0,0)=>2600,(_,0)=>resort_games::table::RESULT_MS+more,_=>(if own==0{1500}else{3400})+1900*others as u64+more}}

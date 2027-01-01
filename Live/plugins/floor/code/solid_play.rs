// The blackjack table as it is played: every card, every bet and both of the dealer's hands at one moment, all from the same
// clock. A card is wherever the hand that holds it is; nothing travels by itself.
/// Real milliseconds in one step of the deal's own clock.
const STEP:f64=2.8;
/// The middle of the discard holder, and how high its cards go in over the rim.
const HOLDER:P3=[-0.600,0.366,0.0];
/// The money leaves or comes first, then the cards are picked up: milliseconds after the result.
const TAKE:(f32,f32,f32)=(560.,660.,1240.);
const PAY:(f32,f32,f32)=(470.,580.,1260.);
const CLEAR:f32=2900.;
const PICK:(f32,f32,f32,f32)=(CLEAR+430.,CLEAR+540.,CLEAR+1080.,CLEAR+1720.);
const GONE:f32=PICK.3+130.;
/// The same when there are several hands: `late` later, because one bet after the other is settled, and with the way of his hand along all of them.
#[derive(Clone,Copy)]struct End{clear:f32,pick:(f32,f32,f32,f32),gone:f32}
/// How long after one bet (lost, won, nobody's) he begins with the next one: longer when his hand has to go all the way between the rack and the rings.
const THEN:[[f32;3];3]=[[1370.,1160.,1420.],[1090.,1490.,1150.],[570.,960.,620.]];
fn kind(bet:u32,back:u32)->usize{if back==0{0}else if back>bet{1}else{2}}
/// From one hand to the next one when he picks the cards up.
const NEXT_HAND:f32=170.;
fn along(hands:usize)->f32{NEXT_HAND*(hands.max(1)-1) as f32}
/// When a hand that travels like `swing` has made this much of its way.
fn unswing(q:f32)->f32{let (mut a,mut b)=(0f32,1f32);for _ in 0..18{let m=0.5*(a+b);if swing(m)<q{a=m}else{b=m}}0.5*(a+b)}
fn end_after(late:f32,hands:usize)->End{let along=along(hands)*1.2;End{clear:CLEAR+late,pick:(PICK.0+late,PICK.1+late,PICK.2+late+along,PICK.3+late+along),gone:GONE+late+along}}
/// The cards lie a little nearer to the dealer than the flat picture had them, over the print, where his arm reaches them.
const NEAR:f32=0.055;
fn seat_cards(salon:bool,chair:u8)->((f32,f32),(f32,f32)){let (h,w)=blackjack_anchors(salon,chair);let up=unit((h.0-w.0,h.1-w.1));((h.0+up.0*NEAR,h.1+up.1*NEAR),w)}
/// From where and at what a guest looks who wants to see the cards from close by: his own and the dealer's, in site metres.
pub fn closer(id:&str,chair:u8)->Option<([f32;3],[f32;3],f32)>{
 let c=Cloth::of(id)?;let (h,w)=seat_cards(id.starts_with('T'),chair);let up=unit((h.0-w.0,h.1-w.1));
 let aim=(blend(h.0,0.02,0.40),blend(h.1,0.262,0.40));
 Some((c.site(h.0-up.0*0.33,h.1-up.1*0.33,0.60),c.site(aim.0,aim.1,0.),46.))
}
/// The same at the Ultimate table: his own two cards, the five for all, the dealer's; from before his face, so that his head is not in the way.
pub fn closer16(chair:u8)->Option<([f32;3],[f32;3],f32)>{
 let c=Cloth::of("16")?;let h=moves51::uth_cards(chair.clamp(1,6) as usize-1);let d=(-h.0,0.17-h.1);let l=d.0.hypot(d.1).max(0.1);
 Some((c.site(h.0-d.0/l*0.03,h.1-d.1/l*0.03,0.70),c.site(h.0+d.0*0.44,h.1+d.1*0.44,0.),60.))
}
/// The two side bets beside the ring at the blackjack tables of the main floor: along the guest's right and toward the dealer from the ring's middle, as the
/// cloth has them printed (tall124/felt124.py). First the red sensor of the sevens, then the spot of the three card bonus; and how high a chip lies there.
pub(crate) const ASIDE:[(f32,f32,f32);2]=[(0.110,0.040,0.0036),(-0.110,0.034,0.)];
/// What the dealer's right hand does with them after the deal: it lifts a lost bet, brings what it has lifted to the rack, pays, and takes back the chip from
/// the sensor (the bet on the sevens does not come back).
#[derive(Clone,Copy,Debug,PartialEq)]pub(crate) enum Aside{Lift(usize),Home,Pay(usize),Back}
/// One of these moves with its moments, in milliseconds by the clock on the wall from when the fourth card lies: over it, it has it, there, let go.
#[derive(Clone,Copy,Debug,PartialEq)]pub(crate) struct Deed{what:Aside,t:[f32;4]}
/// In which order and when; and when he has finished with it. A long way (from the rack to the spots or back) takes him half a second and more.
pub(crate) fn asides(bet:[u32;2],back:[u32;2])->(Vec<Deed>,f32){
 let mut l:Vec<Deed>=vec![];let mut t=150.;let mut there=false;
 for k in [1,0]{if bet[k]>0&&back[k]==0{let a=t+if there{250.}else{520.};l.push(Deed{what:Aside::Lift(k),t:[a,a+90.,0.,0.]});t=a+90.;there=true}}
 if !l.is_empty(){l.push(Deed{what:Aside::Home,t:[t,t,t+620.,t+710.]});t+=750.;there=false}
 for k in [1,0]{if bet[k]>0&&back[k]>0{
    let a=t+if there{600.}else{220.};l.push(Deed{what:Aside::Pay(k),t:[a,a+90.,a+710.,a+810.]});t=a+880.;there=true;
    if k==0{l.push(Deed{what:Aside::Back,t:[t+130.,t+210.,t+800.,t+890.]});t+=930.;there=false}}}
 if l.is_empty(){t=0.}(l,t)
}
/// The insurance line runs across the layout this far from a ring toward the dealer (the same numbers as on the cloths, tall124/words124.py).
pub(crate) fn insure(salon:bool,chair:u8)->f32{if !salon{0.348}else{[0.300,0.330,0.345,0.330,0.300][(chair.clamp(1,5)-1) as usize]}}
/// After the answer the dealer looks at his second card, and takes an insurance that is lost: over the card, it is up, down again; over the chips, he has
/// them, in the rack, let go; and when he has finished, with and without that.
/// With a ten up he looks without a question, so long after the deal and the side bets.
pub(crate) const GAP:f32=180.;
const PEEK:[f32;3]=[300.,480.,760.];const LOST:[f32;4]=[1330.,1420.,2040.,2130.];
pub(crate) fn peek_for(insurance:u32,paid:u32)->f32{if insurance>0&&paid==0{2170.}else{900.}}
/// An insurance that is won is paid after the bet has been settled: milliseconds after the result.
const MADE_GOOD:[f32;4]=[1500.,1590.,2330.,2430.];
/// Which channel of the rack a chip lives in.
fn channel(worth:u32)->f32{match worth{1000..=u32::MAX=>-0.235,500..=999=>-0.145,100..=499=>-0.050,25..=99=>0.045,5..=24=>0.140,_=>0.235}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Stance{pub hands:[Hand;2],/** where they will be when his back has followed */pub soon:[Hand;2],pub look:P3,pub held:Option<Held>,/** the first name of the chips he has in his fingers, and how firmly */pub chips:Option<(u32,f32)>,/** how far he bends over the table while he works, in degrees */pub stoop:f32,pub salon:bool,
 /** what the left hand has at the same time */pub also:Option<Held>,/** stacks that go with a hand: first name, which hand, how firmly */pub follow:[Option<(u32,u8,f32)>;24],
 /** the middle of a wheel in front of him */pub wheel:Option<f32>,/** where he stands, when he does not stay at his post */pub stand:Option<(f32,f32)>,/** how far he may lean, in degrees */pub deep:f32}
/// The cards of the hand just finished, for as long as they still lie there, and how far the dealer is with them.
#[derive(Default)]
pub(crate) struct Old{table:&'static str,/** name, place, which way its top points, the card, and the how manieth hand from the guest's left */cards:Vec<(u32,P3,P3,u8,u8)>,/** how much later than after one hand, and how many hands there were */late:f32,hands:usize,/** when his hand comes to each guest's cards, when there are several guests */run:Vec<f32>,at:f32,seen:f64,/** where his right hand was when the hand was over */from:Option<Hand>}
impl Old{fn end(&self)->End{match self.run.last(){None=>end_after(self.late,self.hands),Some(&way)=>{let mut e=end_after(self.late,1);e.pick.2+=way;e.pick.3+=way;e.gone+=way;e}}}}
/// What both hands did a moment ago: the plan, what was shown of it, and from where, since when, a hand is being brought over.
#[derive(Default)]
pub(crate) struct Calm{table:&'static str,at:u32,plan:Option<[Hand;2]>,shown:Option<[Hand;2]>,from:[Option<(Hand,u32)>;2]}
/// So long it takes to bring a hand over.
const SOFT:f32=260.;
impl Calm{
 /// A plan that changes in the middle of a move would make a hand leap: it goes over to the new one in a quarter of a second instead.
 fn over(&mut self,table:&'static str,real:u32,plan:[Hand;2])->[Hand;2]{
    let dt=real.wrapping_sub(self.at) as f32;if self.table!=table||dt>150.{*self=Self{table,..Self::default()}}
    if let (Some(p),Some(s))=(self.plan,self.shown){for k in 0..2{if len3(sub3(plan[k].at,p[k].at))>0.030+0.0055*dt{self.from[k]=Some((s[k],real))}}}
    let shown=std::array::from_fn(|k|{let Some((f,t))=self.from[k] else{return plan[k]};let w=real.wrapping_sub(t) as f32/SOFT;
       if w>=1.{self.from[k]=None;return plan[k]}let w=swing(w);let (a,b)=(f.flat(),plan[k].flat());Hand::of(&std::array::from_fn(|c|a[c]+(b[c]-a[c])*w))});
    self.at=real;self.plan=Some(plan);self.shown=Some(shown);shown
 }
}
/// A card or a stack somewhere on the table, in its own axes.
struct Lying{key:u32,at:P3,ax:M3,card:u8}
impl Cloth{
 /// Pitch, roll and heading the game takes, for a thing whose axes are `ax` in the cloth's.
 fn prop(self,key:u32,thing:Thing,at:P3,ax:&M3)->Prop{
    // the model's own axes in the table's: heading about z, then pitch about x, then roll about y
    let pitch=ax[1][2].clamp(-1.,1.).asin();
    let (roll,yaw)=if ax[1][2].abs()<0.9995{((-ax[0][2]).atan2(ax[2][2]),(-ax[1][0]).atan2(ax[1][1]))}else{(0.,ax[0][1].atan2(ax[0][0]))};
    Prop{key,thing,at:self.site(at[0],at[1],at[2]),turn:[pitch,roll,self.heading(0.,1.)+yaw]}
 }
}
impl Board{
 /// Where the cards of this hand belong and when they leave the shoe, in milliseconds from now.
 fn dealt(&self,v:&Public,rows:&[CardRow],now:f64,chair:u8,out:&mut Vec<Dealt>,turns:&mut Vec<(Dealt,f32)>,still:&mut Vec<Lying>){
    // nearer to the dealer, all of them the same way: also the one that lies across a doubled hand
    let (hand,wager)=seat_cards(v.id.starts_with('T'),chair);let near=unit((hand.0-wager.0,hand.1-wager.1));
    self.blackjack_cards(v,rows,now,chair,|key,mut to,up,a,slid|{
       if key>=0x200{to.0+=near.0*NEAR;to.1+=near.1*NEAR}
       let t=((a.when as f64-now)*STEP) as f32;let up=[up.0,up.1,0.];
       let way=if key<0x200{if a.card==0{Way::Under}else{Way::Left}}else if hand.0>0.6{Way::Left}else{Way::Right};
       let d=Dealt{key,to:[to.0,to.1,to.2],up,card:a.card,t,way};
       if slid{still.push(Lying{key,at:d.to,ax:facing(up,[0.,0.,1.]),card:a.card})}
       else if a.flip{turns.push((d,t))}else{out.push(d)}
    });
    self.mate_cards(v.id.starts_with('T'),now,out);
    out.sort_by(|a,b|a.t.total_cmp(&b.t));
 }
 /// The whole table at this moment. `now` is the deal's own clock with its fractions, `real` the clock on the wall.
 pub fn play(&self,v:&Public,now:f64,real:u32,chair:u8,out:&mut Vec<Prop>)->Option<Stance>{
    let Face::Hands(rows)=&v.face else{return None};let cloth=Cloth::of(v.id)?;let salon=v.id.starts_with('T');let s=shoe(salon);
    let (hand_,wager)=seat_cards(salon,chair);let up=unit((hand_.0-wager.0,hand_.1-wager.1));let right=(up.1,-up.0);
    // the side bets: where they lie, and what the dealer pays beside them
    let at_side=|k:usize|{let (a,n,z)=ASIDE[k];[wager.0+right.0*a+up.0*n,wager.1+right.1*a+up.1*n,z]};let paid_at=|k:usize|{let p=at_side(k);[p[0]+up.0*0.047,p[1]+up.1*0.047,0.]};
    let sides=[at_side(0),at_side(1)];let beside=[paid_at(0),paid_at(1)];
    let (side_bet,side_back)=if v.id.starts_with('T'){([0;2],[0;2])}else{([v.prog[0],v.prog[3]],[v.prog[1],v.prog[4]])};
    // the bet lies at the dealer's side of its ring, where his arm reaches it
    let wager=(wager.0+up.0*0.027,wager.1+up.1*0.027);
    let (up3,ring)=([up.0,up.1,0.],[wager.0,wager.1,0.]);let cards_at=[hand_.0,hand_.1,0.];
    // so many hands he has, and where the bet of each lies
    let n=rows.len().saturating_sub(1).max(1);let bet_at=|x:f32|[ring[0]+right.0*x,ring[1]+right.1*x,0.];
    let betting=v.state==State::Betting;
    // when a hand is over: which bet is settled when, from his left to his right, and what comes back for it; those of the other guests with them
    // (with nothing left to settle he picks up the cards at once)
    let dues=self.dues(v,rows,salon,chair);let late=dues.last().map_or(400.-CLEAR,|d|d.off);let many=self.many();
    let mut dealt=Vec::new();let mut turns=Vec::new();let mut still=Vec::new();self.paid.set(false);
    if self.station==v.id&&!betting{self.dealt(v,rows,now,chair,&mut dealt,&mut turns,&mut still)}
    // hands over 21 on their way off the felt, where their cards lie, and those cards from the moment he has them
    let swept=if self.station==v.id&&!betting{self.swept(rows,salon,chair,now)}else{vec![]};let mut away:Vec<(usize,Dealt)>=vec![];
    let lay:Vec<P3>=swept.iter().map(|q|{let l:Vec<P3>=dealt.iter().filter(|d|self.of_hand(q,d.key)).map(|d|d.to).collect();if l.is_empty(){cards_at}else{mul3(l.iter().fold([0.;3],|a,p|add3(a,*p)),1./l.len() as f32)}}).collect();
    for (i,q) in swept.iter().enumerate().filter(|(_,q)|q.ms>=q.t[5]){dealt.retain(|d|{let his=self.of_hand(q,d.key);if his&&q.ms<q.t[7]{away.push((i,*d))}!his})}
    // ---- how far the dealer is with the end of a hand
    let since=self.since_result(v,now as u32).map(|_|match self.deal.strokes[0]{Some((DealerStroke::Gather,when))=>((now-when as f64)*STEP) as f32,_=>30_000.});
    // his own hand waits for the dealer's: until 31 December 2026 it went for the first chips it found, and in company those were his neighbour's
    if let Some(ms)=since{self.paid.set(dues.iter().filter(|d|d.mate.is_none()).all(|d|ms-d.off>=if d.back==0{TAKE.2}else if d.back>d.bet{PAY.2+180.}else{900.})&&(v.prog[7]==0||ms>=MADE_GOOD[3]))}
    let ms={let mut q=self.old.borrow_mut();
       if let Some(ms)=since{
          if q.cards.is_empty()||q.at>ms||q.table!=self.station{q.from=self.calm.borrow().shown.map(|s|s[1])}
          q.table=self.station;q.at=ms;q.seen=now;
          // the hands that still lie there, from his right to his left: a guest's chair, or the player's hand
          let mut left:Vec<(u8,usize)>=if many{self.mates.iter().enumerate().filter(|(k,_)|!self.mate_out(*k)).map(|(_,m)|(m.chair,0)).collect()}else{vec![]};left.extend((1..=n).filter(|&j|!self.own_out(rows,j)).map(|j|(chair,n-j)));left.sort_unstable();
          let place=|key:u32|{let whose=if key>=0x300{(((key-0x300)>>4) as u8,0)}else{(chair,self.deal.rows.iter().enumerate().skip(1).find(|(_,r)|r.iter().any(|a|0x200+a.id as u32==key)).map_or(0,|(j,_)|n.saturating_sub(j)))};left.iter().position(|q|*q==whose).unwrap_or(0) as u8};
          q.late=late;q.hands=left.len();
          q.cards=dealt.iter().map(|d|(d.key,d.to,d.up,d.card)).chain(turns.iter().map(|(d,_)|(d.key,d.to,d.up,d.card))).chain(still.iter().map(|l|(l.key,l.at,l.ax[1],l.card))).map(|(k,p,u,c)|(k,p,u,c,if k<0x200{0}else{place(k)})).collect();
          // his hand goes along all of them, from his right to his left: when it comes to each
          q.run.clear();if many{let mut at=0.;let mut was=clear_from(&q.cards,0).0;for g in 0..q.hands{let p=clear_from(&q.cards,g as u8).0;at+=if g==0{0.}else{(len3(sub3(p,was))/1.35*1000.).max(NEXT_HAND)};was=p;q.run.push(at)}}Some(ms)
       }else if q.table==v.id&&!q.cards.is_empty(){
          // the guest goes on before the cards are picked up: he clears them all the same
          let e=q.end();let ms=q.at.max(e.clear)+((now-q.seen)*STEP) as f32;if ms>=e.gone+if betting{430.}else{0.}{q.cards.clear();None}else{Some(ms)}
       }else{None}
    };
    let end=self.old.borrow().end();
    // ---- both hands
    let asking=matches!(v.prog[8],1|2);let first=self.deal.others_first(v,chair,&self.mates,now as u32);let playing=v.state==State::Playing&&!asking&&!first;let low=hand_.0>0.6;
    let turn_of=rows.iter().position(|q|q.label=="Playing").unwrap_or(1);let (fx,fy)=fan(rows.get(turn_of).map_or(2,|r|r.cards.len()).max(1)-1,n);
    let on_felt=|x:f32,y:f32|[cards_at[0]+right.0*x+up.0*y,cards_at[1]+right.1*x+up.1*y,0.];let top=on_felt(lane(turn_of,n)+0.5*fx,fy);
    let mut ask=pointing(low as usize^1,top,up3);
    // now and then he taps once beside the cards: well?
    let beat=(real%9000) as f32;let tap=swing((beat-7000.)/620.)*(1.-swing((beat-7700.)/760.));ask.at[2]+=0.017*tap;ask.at[0]-=up.0*0.020*tap;ask.at[1]-=up.1*0.020*tap;ask.pitch+=4.*tap;
    let mine=if low{[ask,by_rack()]}else{[cover(&s),ask]};let after=if playing{mine}else{[cover(&s),by_rack()]};
    let fresh=self.deal.rows.iter().flatten().all(|a|(a.when as f64-now)*STEP> -4200.-(self.deal.slot(2*self.deal.seats.max(1)+1)-900) as f64*STEP);
    // while the others play his hands are with them
    let gone_=(1..=n).any(|j|self.own_out(rows,j)&&rows.get(j+1).is_none());let round=if many&&!betting&&self.station==v.id{self.round(&s,salon,chair,now,if gone_{[cover(&s),dropped()]}else{mine},after)}else{None};let after=round.map_or(after,|r|r.0);
    // while he takes a hand off the felt his left lies on the shoe
    let taking=swept.iter().position(|q|(0.0..q.t[7]).contains(&q.ms));let after=if taking.is_some(){[cover(&s),after[1]]}else{after};
    let home=if let Some(r)=round{r.0[1]}else if playing&&!fresh&&!low{ask}else{by_rack()};
    let recent:Vec<Dealt>=dealt.iter().copied().filter(|d|d.t> -2600.).collect();
    let mut tracks=deal_tracks(&s,&recent,home,after);
    let mut look=[wager.0-0.36*up.0,wager.1-0.36*up.1,0.44];
    // ---- a pair is drawn apart: his hand lies on the upper card, takes it along and lets go of it; then the next card comes out of the shoe
    let (apart,parting)=self.spread(now);let parted=self.deal.pair_at.is_some()&&(0.0..(PAIR as f64*STEP) as f32).contains(&parting);
    if parted&&self.station==v.id&&!betting{
       let arm=low as usize^1;let place=|k:f32|{let (x,y)=self.lies(self.deal.pair,0,false,k);on_felt(x,y)};
       let on=|k:f32,h:f32,hold:Hold|{let p=place(k);hand(arm,[p[0]+up.0*0.014,p[1]+up.1*0.014,h],5.,-24.,4.,hold)};
       let r=&mut tracks[arm];let from=-parting+if arm==1{1590.}else{1400.};let later:Vec<_>=std::mem::take(&mut r.0).into_iter().filter(|m|m.t>from).collect();
       r.stop(-parting,pointing(arm,place(0.),up3),0.);r.stop(APART.0-70.-parting,on(0.,0.013,FLAT),0.022);r.stop(APART.0-parting,on(0.,0.011,FLAT),0.);
       r.stop(APART.1-parting,on(1.,0.011,FLAT),0.);r.stop(APART.1+110.-parting,on(1.,0.034,OPEN),0.);if later.is_empty(){r.stop(APART.1+560.-parting,after[arm],0.020)}r.0.extend(later);
       look=place(apart);
    }
    // ---- his own word: the wave. "No more bets" before the first card, "place your bets" when the felt is clear again. The right
    // hand passes flat over the layout, inwards or outwards as at the other tables; the left one stays on the shoe.
    let (age,closes)={let mut q=self.signal.borrow_mut();
       if q.0!=v.id{*q=(v.id,betting,real,false)}else if q.1!=betting{*q=(v.id,betting,real,true)}else if betting&&ms.is_some(){q.2=real}
       (real.wrapping_sub(q.2) as f32,q.3)};
    let mut waves=false;
    if self.station==v.id||betting{
       let over=|p:P3|hand(1,p,0.,-10.,2.,FLAT);
       let way=if !betting&&closes&&age<WAVE{Some(([-0.40,0.13,0.165],[0.06,0.09,0.150],0.))}
               else if betting&&(OPENS..OPENS+WAVE).contains(&age){Some(([-0.05,0.10,0.155],[-0.42,0.13,0.165],OPENS))}else{None};
       if let Some((a,b,from))=way{
          let r=&mut tracks[1];let later:Vec<_>=std::mem::take(&mut r.0).into_iter().filter(|m|m.t>from+WAVE-age).collect();
          r.stop(from-age,by_rack(),0.);r.stop(from+320.-age,over(a),0.020);r.stop(from+680.-age,over(b),0.);r.home(from+WAVE-age,by_rack(),0.020);r.0.extend(later);
          waves=true;look=if betting{[wager.0-0.36*up.0,wager.1-0.36*up.1,0.44]}else{[0.,-0.10,0.05]};
       }
    }
    // the hole card: the right hand takes its edge and lays it over
    for (d,t) in &turns{if *t> -1500.{
       let r=&mut tracks[1];let edge=add3(d.to,[-0.036,0.004,0.012]);let h=hand(1,edge,10.,-22.,8.,PINCH);
       let keep=recent.iter().any(|q|q.way==Way::Right&&q.t+q.done(&s)+430.>*t-420.);if !keep{r.0.clear();r.stop(t-430.,home,0.)}
       r.stop(t-30.,h,0.026);r.past(t+FLIP*0.5,h.moved([0.034,0.,0.040]));r.stop(t+FLIP,h.moved([0.072,0.,0.002]),0.);r.stop(t+FLIP+90.,h.moved([0.070,0.006,0.020]).with(OPEN),0.);r.stop(t+FLIP+520.,after[1],0.024);
       if (-FLIP-150. ..500.).contains(t){look=d.to}
    }}
    // ---- the side bets, right after the deal: the lost ones into the rack in one go, then what has won is paid
    let (plan,done_by)=if betting||self.station!=v.id{(vec![],0.)}else{asides(side_bet,side_back)};
    // since the fourth card lies there; the second card of the hand is the third of the deal
    let side_age=dealt.iter().find(|d|d.key==0x201).map_or(1e6,|d|-(d.t+((self.deal.after_second()+SLIDE) as f64*STEP) as f32));let siding=!plan.is_empty()&&side_age<done_by+720.;
    if siding&&side_age> -900.{
       let r=&mut tracks[1];let start=30.-side_age;let from=r.at(start).unwrap_or_else(by_rack);r.stop(start,from,0.);
       let chip=|p:P3,h:f32,hold:Hold|hand(1,[p[0],p[1],p[2]+h],6.,-26.,10.,hold);let slot=|a:u32|[channel(a),0.405,0.];let mut has=0;
       for d in &plan{let [a,b,c,e]=d.t.map(|t|t-side_age);match d.what{
          Aside::Lift(k)=>{r.stop(a,chip(sides[k],0.020,OPEN),0.045);r.stop(b,chip(sides[k],0.020,PINCH),0.);has=side_bet[k]}
          Aside::Home=>{r.stop(c,chip(slot(has),0.034,PINCH),0.050);r.stop(e,chip(slot(has),0.040,OPEN),0.)}
          Aside::Pay(k)=>{let sum=side_back[k]-if k==1{side_bet[1]}else{0};
             r.stop(a,chip(slot(sum),0.034,OPEN),0.040);r.stop(b,chip(slot(sum),0.034,PINCH),0.);r.stop(c,chip(beside[k],0.020,PINCH),0.050);r.stop(e,chip(beside[k],0.028,OPEN),0.)}
          Aside::Back=>{r.stop(a,chip(sides[0],0.020,OPEN),0.020);r.stop(b,chip(sides[0],0.020,PINCH),0.);r.stop(c,chip(slot(5),0.034,PINCH),0.050);r.stop(e,chip(slot(5),0.040,OPEN),0.)}
       }}
       r.stop(done_by-side_age+if matches!(plan.last().map(|d|d.what),Some(Aside::Pay(_))){640.}else{420.},after[1],0.024);
       if side_age>0.&&side_age<done_by{look=match plan.iter().find(|p|p.t[3].max(p.t[1])>side_age).map(|p|p.what){Some(Aside::Lift(k)|Aside::Pay(k))=>sides[k],Some(Aside::Back)=>sides[0],_=>sides[1]}}
    }
    // ---- insurance: the open hand along the line, the look under the ace, the chips
    let insured={let q=insure(salon,chair)-0.027;[wager.0+up.0*q,wager.1+up.1*q,0.]};
    let (answered,was)={let (mut asked,mut at,mut h)=self.asked.get();if betting||self.station!=v.id{(asked,at,h)=(false,None,None)}if asking{asked=true;at=None}else if asked&&at.is_none(){at=Some(real)}self.asked.set((asked,at,h));(at,h)};
    let ten=v.prog[8]==0&&rows.first().and_then(|r|r.cards.first()).is_some_and(|&c|resort_games::cards::rank(c)>=10);
    let look_age=answered.map_or(if ten{side_age-done_by-GAP}else{1e6},|a|real.wrapping_sub(a) as f32);let look_done=peek_for(v.prog[6],v.prog[7]);let lost=v.prog[6]>0&&v.prog[7]==0;
    self.looks.set(matches!(v.state,State::Playing|State::Revealing{..})&&(-GAP-1.0..look_done).contains(&look_age)&&v.prog[8]!=3);// a blackjack: he keeps the card and turns it over
    let caught=matches!(v.state,State::Revealing{..});let peeking=(-420.0..look_done+520.).contains(&look_age)&&since.is_none()&&turns.iter().all(|t|t.1>0.)&&v.prog[8]!=3;
    if asking{
       let a=side_age-done_by-GAP;if (-500.0..WAVE+300.).contains(&a){let r=&mut tracks[1];let start=30.-a;let from=r.at(start).unwrap_or_else(by_rack);r.stop(start,from,0.);let over=|p:P3|hand(1,p,0.,-10.,2.,FLAT);
          r.stop(start+300.,over([-0.34,0.075,0.150]),0.020);r.stop(start+700.,over([0.16,0.075,0.150]),0.);r.stop(start+WAVE,after[1],0.020);if a>0.{waves=true;look=[wager.0-0.36*up.0,wager.1-0.36*up.1,0.44]}}
    }else if peeking{
       let r=&mut tracks[1];let start=-look_age;let from=if answered.is_some(){was}else{r.at(start)}.unwrap_or_else(by_rack);r.stop(start,from,0.);let edge=hand(1,[0.036-0.036,0.262+0.004,0.012+CARD_THICK],10.,-22.,8.,PINCH);let chip=|p:P3,h:f32,hold:Hold|hand(1,[p[0],p[1],p[2]+h],6.,-26.,10.,hold);
       r.stop(PEEK[0]-look_age,edge,0.026);r.stop(PEEK[1]-look_age,edge.moved([0.004,0.,0.018]),0.);r.stop(PEEK[1]+90.-look_age,edge.moved([0.004,0.,0.018]),0.);r.stop(PEEK[2]-look_age,edge,0.);
       if lost{let slot=[channel(v.prog[6]),0.405,0.];r.stop(LOST[0]-look_age,chip(insured,0.020,OPEN),0.045);r.stop(LOST[1]-look_age,chip(insured,0.020,PINCH),0.);r.stop(LOST[2]-look_age,chip(slot,0.034,PINCH),0.050);r.stop(LOST[3]-look_age,chip(slot,0.040,OPEN),0.)}
       if caught{r.stop(look_done-look_age+420.,edge,0.)}else{r.stop(look_done-look_age+420.,after[1],0.024)}if look_age<PEEK[2]+80.{look=[0.036,0.262,0.]}else if lost&&look_age<LOST[2]{look=insured}
    }
    // what has been won is laid beside the bet, or before it when there are several
    let mut follow=[None;24];let mut money:Vec<Option<P3>>=vec![None;dues.len()];let mut chips=None;let firm=|from:f32,to:f32,ms:f32|swing((ms-from+70.)/70.)*(1.-swing((ms-to)/130.));
    // ---- over 21: the bet into the rack, the cards into the holder, and then he goes on
    if let Some(i)=taking{
       let q=&swept[i];let (spot,amount)=match q.mate{Some(k)=>{let m=&self.mates[k];let (h,w)=seat_cards(salon,m.chair);let up=unit((h.0-w.0,h.1-w.1));([w.0+up.0*0.027,w.1+up.1*0.027,0.],m.bet)}None=>(bet_at(bet_lane(q.j,n)),rows.get(q.j).map_or(0,|r|r.bet).max(1))};
       let at=|t:f32|t-q.ms;let r=&mut tracks[1];let was=r.at(at(0.)).unwrap_or_else(by_rack);let (mut early,mut later)=(vec![],vec![]);for m in std::mem::take(&mut r.0){if m.t<at(0.){early.push(m)}else if m.t>at(q.t[7]){later.push(m)}}r.0=early;
       let chip=|p:P3,h:f32,hold:Hold|hand(1,[p[0],p[1],h],6.,-26.,10.,hold);let slot=[channel(amount),0.405,0.];let mid=lay[i];let grab=|h:f32,hold:Hold|hand(1,[mid[0]-0.012,mid[1]+0.020,h],8.,-22.,6.,hold);
       r.stop(at(0.),was,0.);r.stop(at(q.t[0]),chip(spot,0.020,OPEN),0.045);r.stop(at(q.t[1]),chip(spot,0.020,PINCH),0.);r.stop(at(q.t[2]),chip(slot,0.034,PINCH),0.050);r.stop(at(q.t[3]),chip(slot,0.040,OPEN),0.);
       r.stop(at(q.t[4]),grab(0.014,OPEN),0.040);r.stop(at(q.t[5]),grab(0.012,PINCH),0.);r.stop(at(q.t[6]),hand(1,[HOLDER[0]+0.010,HOLDER[1]-0.014,0.118],8.,-30.,8.,PINCH),0.050);r.stop(at(q.t[7]),dropped(),0.);
       if later.is_empty(){r.stop(at(q.t[7]+430.),after[1],0.020)}r.0.extend(later);
       if (q.t[1]-80.0..q.t[2]+140.).contains(&q.ms){let name=match q.mate{Some(k)=>mate_chips(self.mates[k].chair),None=>0x1000*self.deal.bets.get(q.j).copied().unwrap_or(q.j as u8) as u32};let firm=firm(q.t[1],q.t[2],q.ms);chips=Some((name,firm));if q.mate.is_none(){follow[2]=Some((name+0x400,1,firm))}}
       look=if q.ms<q.t[2]{spot}else if q.ms<q.t[5]{mid}else{HOLDER};
    }
    if let Some(ms)=ms{
       let r=&mut tracks[1];
       let rest=by_rack();r.0.clear();r.stop(-ms,if since.is_some(){self.old.borrow().from.unwrap_or(ask)}else{rest},0.);
       let chip=|p:P3,h:f32,hold:Hold|hand(1,[p[0],p[1],h],6.,-26.,10.,hold);
       if since.is_some(){for (due,&Due{off,bet,back,spot,up,right,won:won_at,name,mate,..}) in dues.iter().enumerate(){
          let ms=ms-off;let done=due+1==dues.len();
          if back==0{
             let slot=[channel(bet),0.405,0.];
             r.stop(TAKE.0-ms,chip(spot,0.020,OPEN),0.045);r.stop(TAKE.1-ms,chip(spot,0.020,PINCH),0.);
             r.stop(TAKE.2-ms,chip(slot,0.034,PINCH),0.050);r.stop(TAKE.2+110.-ms,chip(slot,0.040,OPEN),0.);if done{r.stop(TAKE.2+560.-ms,rest,0.020)}
             let k=swing((ms-TAKE.1)/(TAKE.2-TAKE.1));money[due]=Some(sub3(add3(blend3(spot,slot,k),[0.,0.,0.050*16.*k*k*(1.-k)*(1.-k)+0.012*k]),spot));
             if (TAKE.1-80.0..TAKE.2+140.).contains(&ms){let firm=firm(TAKE.1,TAKE.2,ms);chips=Some((name,firm));if mate.is_none(){follow[2]=Some((name+0x400,1,firm))}}
          }else if back>bet{
             let slot=[channel(back-bet),0.405,0.];let to=add3(spot,won_at);
             r.stop(PAY.0-ms,chip(slot,0.034,OPEN),0.030);r.stop(PAY.1-ms,chip(slot,0.034,PINCH),0.);
             r.stop(PAY.2-ms,chip(to,0.020,PINCH),0.050);r.stop(PAY.2+120.-ms,chip(to,0.028,OPEN),0.);if done{r.stop(PAY.2+640.-ms,rest,0.030)}
             let k=swing((ms-PAY.1)/(PAY.2-PAY.1));money[due]=Some(add3(blend3(slot,to,k),[0.,0.,0.050*16.*k*k*(1.-k)*(1.-k)+0.014*(1.-k)]));
             if (PAY.1-80.0..PAY.2+140.).contains(&ms){chips=Some((name+if mate.is_some(){0x20}else{0x800},firm(PAY.1,PAY.2,ms)))}
          }else{
             // nobody wins: two knocks beside the bet
             let by=add3(spot,if n==1||mate.is_some(){[right.0*0.060+up.0*0.030,right.1*0.060+up.1*0.030,0.]}else{[up.0*0.066,up.1*0.066,0.]});let flat=|h:f32|hand(1,[by[0],by[1],h],4.,-18.,4.,FLAT);
             r.stop(500.-ms,flat(0.040),0.030);r.stop(610.-ms,flat(0.010),0.);r.stop(740.-ms,flat(0.036),0.);r.stop(850.-ms,flat(0.010),0.);if done{r.stop(1400.-ms,rest,0.024)}
          }
       }}
       if v.prog[7]>0&&since.is_some(){let slot=[channel(v.prog[6]*2),0.405,0.];let to=[insured[0]+right.0*0.046,insured[1]+right.1*0.046,0.];
          r.stop(MADE_GOOD[0]-ms,chip(slot,0.034,OPEN),0.030);r.stop(MADE_GOOD[1]-ms,chip(slot,0.034,PINCH),0.);r.stop(MADE_GOOD[2]-ms,chip(to,0.020,PINCH),0.050);r.stop(MADE_GOOD[3]-ms,chip(to,0.028,OPEN),0.);r.stop(MADE_GOOD[3]+460.-ms,rest,0.030);}
       let q=self.old.borrow();let End{clear,pick,gone}=end;
       if ms<gone+430.&&!q.cards.is_empty()&&(since.is_none()||ms>clear-60.){
          let (mine,his)=clear_from(&q.cards,0);let grab=|p:P3,h:f32,hold:Hold|hand(1,[p[0]-0.012,p[1]+0.020,h],8.,-22.,6.,hold);
          r.stop(clear-ms,rest,0.);r.stop(pick.0-ms,grab(mine,0.014,OPEN),0.040);r.stop(pick.1-ms,grab(mine,0.012,PINCH),0.);
          // along the other hands, which come along under his fingers
          if q.run.is_empty(){let last=clear_from(&q.cards,q.hands.max(1) as u8-1).0;if q.hands>1{r.stop(pick.1+along(q.hands)-ms,grab(last,0.013,PINCH),0.)}}
          else{for (g,&at) in q.run.iter().enumerate().skip(1){r.stop(pick.1+at-ms,grab(clear_from(&q.cards,g as u8).0,0.013,PINCH),0.012)}}
          r.stop(pick.2-ms,grab(his,0.018,PINCH),0.030);r.stop(pick.3-ms,hand(1,[HOLDER[0]+0.010,HOLDER[1]-0.014,0.118],8.,-30.,8.,PINCH),0.050);
          r.stop(gone-ms,hand(1,[HOLDER[0]+0.012,HOLDER[1]-0.010,0.112],8.,-26.,8.,OPEN),0.);r.stop(gone+430.-ms,rest,0.020);
          if (clear+100.0..gone).contains(&ms){look=if ms<pick.2{mine}else{HOLDER}}
       }
    }
    let hands=self.calm.borrow_mut().over(v.id,real,[tracks[0].at(0.)?,tracks[1].at(0.)?]);let soon=[tracks[0].at(LEAD)?,tracks[1].at(LEAD)?];if asking{let q=self.asked.get();self.asked.set((q.0,q.1,Some(hands[1])))}
    // ---- the cards: the next one lies in the shoe's mouth, of the same deck as those on the felt
    out.push(cloth.prop(NEXT,Thing::Card(0),[s.at[0],s.at[1],s.at[2]+0.0006],&facing(s.long(),slope_of(&s))));
    let mut held=None;
    let clearing=ms.is_some_and(|ms|ms>=end.pick.1);
    if !clearing{
       for l in &still{out.push(cloth.prop(l.key,Thing::Card(face(l.card)),l.at,&l.ax))}
       for d in &dealt{
          if d.key==0x101&&d.card==0&&(PEEK[0]..PEEK[2]).contains(&look_age){
             // one long side up as far as he needs to see the corner
             let k=0.13*swing((look_age-PEEK[0])/(PEEK[1]-PEEK[0]))*(1.-swing((look_age-PEEK[1]-90.)/(PEEK[2]-PEEK[1]-90.)));let ax=both(&facing(d.up,[0.,0.,1.]),&about(1,180.*(k-1.)));
             out.push(cloth.prop(d.key,Thing::Card(0),[d.to[0],d.to[1],d.to[2]+0.5*CARD_WIDE*(std::f32::consts::PI*k).sin()],&ax));continue}
          if let Some((at,ax,h))=flight(&s,d,0.,&hands){out.push(cloth.prop(d.key,Thing::Card(face(d.card)),at,&ax));if h.is_some(){held=h}}
          if d.t<120.&&d.t> -d.done(&s)-60.{look=if d.t> -170.{[s.at[0],s.at[1],0.04]}else{d.to}}
       }
       for (d,t) in &turns{
          let k=swing(-t/FLIP);let ax=if *t>0.{facing(d.up,[0.,0.,-1.])}else{both(&facing(d.up,[0.,0.,1.]),&about(1,180.*(k-1.)))};
          let lift=(std::f32::consts::PI*k).sin();
          out.push(cloth.prop(d.key,Thing::Card(face(if *t>0.{0}else{d.card})),[d.to[0],d.to[1],d.to[2]+0.5*CARD_WIDE*lift],&ax))
       }
    }
    // ---- those of a hand over 21, gathered under his fingers and dropped into the holder
    for (n,(i,d)) in away.iter().enumerate(){let q=&swept[*i];let lie=facing(d.up,[0.,0.,1.]);let k=swing((q.ms-q.t[5])/260.);
       let packet=add3([hands[1].at[0]+0.012,hands[1].at[1]-0.020,(hands[1].at[2]-0.012).max(0.001)],[0.,0.,CARD_THICK*n as f32]);let mut p=blend3(d.to,packet,k);
       if q.ms>q.t[6]{let z=swing((q.ms-q.t[6])/(q.t[7]-q.t[6]+40.));p=[blend(p[0],HOLDER[0],z),blend(p[1],HOLDER[1],z),blend(PACKET,0.012+CARD_THICK*n as f32,z*z)]}
       out.push(cloth.prop(d.key,Thing::Card(face(d.card)),p,&part(&lie,&facing([0.,1.,0.],[0.,0.,1.]),k)));
    }
    // ---- cards on their way to the discard holder
    if let Some(ms)=ms{
       let q=self.old.borrow();let End{pick,gone,..}=end;
       if clearing||since.is_none(){for (n,(key,at,up,card,nth)) in q.cards.iter().enumerate(){
          if ms>=gone+60.{break}
          let dealer=*key%0x8000<0x200;let from=if dealer{pick.2}else if let Some(&at)=q.run.get(*nth as usize){pick.1+at-if *nth>0{60.}else{0.}}else{pick.1+along(q.hands)*unswing(*nth as f32/(q.hands.max(2)-1) as f32)};let lie=facing(*up,[0.,0.,1.]);
          let key=if since.is_some(){*key}else{*key+0x8000};
          if ms<from{out.push(cloth.prop(key,Thing::Card(face(*card)),*at,&lie));continue}
          // gathered into one packet under his fingers, then carried off and dropped
          let k=swing((ms-from)/170.);let packet=add3([hands[1].at[0]+0.012,hands[1].at[1]-0.020,(hands[1].at[2]-0.012).max(0.001)],[0.,0.,CARD_THICK*n as f32]);
          let mut p=[blend(at[0],packet[0],k),blend(at[1],packet[1],k),blend(at[2],packet[2],k)];
          let ax=part(&lie,&facing([0.,1.,0.],[0.,0.,1.]),k);
          if ms>pick.3{let d=swing((ms-pick.3)/(gone-pick.3+40.));p=[blend(p[0],HOLDER[0],d),blend(p[1],HOLDER[1],d),blend(PACKET,0.012+CARD_THICK*n as f32,d*d)]}
          if ms>=gone{continue}
          out.push(cloth.prop(key,Thing::Card(face(*card)),p,&ax));
       }}
    }
    // ---- the insurance on its line
    if v.prog[6]>0&&!betting&&self.station==v.id{let carried=|p:P3|[p[0],p[1],(p[2]-0.020).max(0.)];let sum=v.prog[6];
       if lost&&(answered.is_none()||look_age>=LOST[3]){}
       else if lost&&look_age>=LOST[1]{let p=carried(hands[1].at);pile(out,cloth,0x6000,(p[0],p[1],p[2]),right,sum);chips=Some((0x6000,swing((look_age-LOST[1])/60.)*(1.-swing((look_age-LOST[2])/90.))))}
       else{pile(out,cloth,0x6000,(insured[0],insured[1],0.),right,sum)}
       if let Some(ms)=since.filter(|_|v.prog[7]>0){let won=2*sum;let to=(insured[0]+right.0*0.046,insured[1]+right.1*0.046,0.);
          if ms>=MADE_GOOD[3]{pile(out,cloth,0x6400,to,right,won)}else if ms>=MADE_GOOD[1]-40.{let p=carried(hands[1].at);pile(out,cloth,0x6400,(p[0],p[1],p[2]),right,won);chips=Some((0x6400,swing((ms-MADE_GOOD[1]+40.)/60.)*(1.-swing((ms-MADE_GOOD[2])/100.))))}}
    }
    // ---- the side bets: on their spots, between his fingers, paid beside them
    for k in 0..2{let (key,sum)=(0x5000+0x800*k as u32,side_bet[k]);if sum==0{continue}let spot=sides[k];
       if betting{pile(out,cloth,key,(spot[0],spot[1],spot[2]),right,sum);continue}if self.station!=v.id||v.stake==0{continue}
       // lifted at one moment, in the rack at another
       let when=|w:Aside|plan.iter().find(|p|p.what==w).map(|p|p.t);
       let (up_at,home_at)=if side_back[k]==0{(when(Aside::Lift(k)).map(|t|t[1]),when(Aside::Home).map(|t|t[3]))}else if k==0{let t=when(Aside::Back);(t.map(|t|t[1]),t.map(|t|t[3]))}else{(None,None)};
       let carried=|p:P3|[p[0],p[1],(p[2]-0.020).max(0.)];
       match (up_at,home_at){
          (Some(a),Some(b)) if side_age>=b=>{let _=a;}
          (Some(a),Some(b)) if side_age>=a=>{
             // the first one lifted rides on the one after it
             let over=if k==1&&side_back[0]==0{when(Aside::Lift(0)).map_or(0.,|t|0.0036*swing((side_age-t[0])/90.))}else{0.};let p=carried(hands[1].at);
             pile(out,cloth,key,(p[0],p[1],p[2]+over),right,sum);let firm=swing((side_age-a)/60.)*(1.-swing((side_age-b+90.)/90.));if chips.is_none(){chips=Some((key,firm))}else{follow[k]=Some((key,1,firm))}}
          _=>pile(out,cloth,key,(spot[0],spot[1],spot[2]),right,sum),
       }
       if side_back[k]>0{let won=side_back[k]-if k==1{sum}else{0};if let Some([_,a,c,e])=when(Aside::Pay(k)){let to=beside[k];
          if side_age>=e{pile(out,cloth,key+0x400,(to[0],to[1],0.),right,won)}
          else if side_age>=a-40.{let p=carried(hands[1].at);pile(out,cloth,key+0x400,(p[0],p[1],p[2]),right,won);let firm=swing((side_age-a+40.)/60.)*(1.-swing((side_age-c)/100.));if chips.is_none(){chips=Some((key+0x400,firm))}}}}
    }
    #[cfg(not(test))]if !v.id.starts_with('T'){let there=side_bet[0]>0&&(betting||side_age<plan.iter().find(|p|matches!(p.what,Aside::Lift(0)|Aside::Back)).map_or(0.,|p|p.t[1]));
       crate::progressive::EYES.store(if there{v.id.parse::<u16>().unwrap_or(0)<<8|1<<(chair.clamp(1,5)-1)}else{0},std::sync::atomic::Ordering::Relaxed)}
    // ---- the money
    if betting{if v.bet>0{pile(out,cloth,0x1000,(wager.0,wager.1,0.),right,v.bet)}}
    else if v.stake>0&&self.station==v.id{for (i,r) in rows.iter().skip(1).enumerate(){
       let j=i+1;let amount=if n==1&&r.bet==0{v.stake}else{r.bet};if amount==0{continue}
       // while a pair is drawn apart the bets make room; the new one is put down by the guest, where it belongs
       let x=if parted&&j!=self.deal.pair+1&&self.deal.was.len()==rows.len(){blend(bet_lane(self.deal.was[j].0,n-1),bet_lane(j,n),apart)}else{bet_lane(j,n)};
       let spot=bet_at(x);let key=0x1000*self.deal.bets.get(j).copied().unwrap_or(j as u8) as u32;
       // a doubled bet is two stacks beside each other; with several hands the second one lies behind the first
       let two=r.cards.len()>2&&v.chip>0&&v.chip.checked_mul(2)==Some(amount);let behind=if n==1{[-right.0*0.042,-right.1*0.042,0.]}else{[-up.0*0.043,-up.1*0.043,0.]};
       let mut stacks=|m:P3|{let p=add3(spot,m);pile(out,cloth,key,(p[0],p[1],p[2]),right,if two{amount/2}else{amount});if two{let p=add3(p,behind);pile(out,cloth,key+0x400,(p[0],p[1],p[2]),right,amount/2)}};
       // over 21: into the rack at once
       if let Some(q)=swept.iter().find(|q|q.mate.is_none()&&q.j==j&&q.ms>=q.t[1]){if q.ms<q.t[2]{stacks(carried_off(spot,[channel(amount),0.405,0.],swing((q.ms-q.t[1])/(q.t[2]-q.t[1]))))}continue}
       let Some((ms,(due,o)))=since.zip(dues.iter().position(|d|d.mate.is_none()&&d.j==j).map(|k|(k,dues[k].off))) else{stacks([0.;3]);continue};let ms=ms-o;
       let returned=v.placed.get(i).copied().unwrap_or(0);
       if returned==0{if ms<TAKE.2{stacks(money[due].filter(|_|ms>TAKE.1).unwrap_or([0.;3]))}}
       else{
          stacks([0.;3]);
          if returned>amount&&ms>=PAY.1-40.{if let Some(m)=money[due]{pile(out,cloth,key+0x800,(m[0],m[1],m[2]),right,returned-amount)}}
       }
    }}
    self.mates_money(v,cloth,salon,real,betting&&ms.is_none(),since,&dues,&money,&swept,out);
    // ---- where he looks
    // he keeps his eyes on the cards and only glances at the guest
    if let Some(at)=round.and_then(|r|r.1).filter(|_|held.is_none()){if (real%5200)<4300{look=at}}
    else if playing&&held.is_none()&&dealt.iter().all(|d|d.t< -900.)&&turns.is_empty(){if (real%6800)<5100{look=top}}
    else if betting && ms.is_none() && !waves && held.is_none() && chips.is_none(){look=bj_wait_look(real,chair,look,ring)}
    if let (Some(ms),true)=(ms,since.is_some()){if let Some(d)=dues.iter().rev().find(|d|ms>=d.off).filter(|_|ms<late+TAKE.2){look=d.spot}}
    let busy=waves||swept.iter().any(|q|(200.0..q.t[7]).contains(&q.ms))||siding&&side_age> -300.&&side_age<done_by||look_age<look_done||recent.iter().any(|d|d.t<700.&&d.t> -d.done(&s)-250.)||turns.iter().any(|(_,t)|(-900.0..500.).contains(t))||ms.is_some_and(|ms|(200.0..end.gone).contains(&ms));
    Some(Stance{hands,soon,look,held,chips,stoop:if busy{13.}else{4.5},salon,also:None,follow,wheel:None,stand:None,deep:46.})
 }
}
const FLIP:f32=380.;
/// The name of the card that waits in the shoe.
pub const NEXT:u32=0x7F00;
/// His back starts this much before his hands, because it follows slowly.
const LEAD:f32=250.;
/// How long a wave of the hand lasts, and how long the felt lies empty before he opens the bets.
const WAVE:f32=980.;const OPENS:f32=260.;
/// How high the packet is when he lets it go into the holder.
const PACKET:f32=0.106;
fn blend3(a:P3,b:P3,k:f32)->P3{[blend(a[0],b[0],k),blend(a[1],b[1],k),blend(a[2],b[2],k)]}
/// The middle of one of the guest's hands (counted from his left) and of the dealer's own cards.
fn clear_from(cards:&[(u32,P3,P3,u8,u8)],nth:u8)->(P3,P3){
 let mid=|dealer:bool|{let mut s=[0.;3];let mut n=0.;for c in cards.iter().filter(|c|(c.0%0x8000<0x200)==dealer&&(dealer||c.4==nth)){s=add3(s,c.1);n+=1.}if n>0.{Some(mul3(s,1./n))}else{None}};
 let his=mid(true).unwrap_or([0.,0.262,0.]);(mid(false).unwrap_or(his),his)
}
#[cfg(test)]
mod wave_tests{
 use super::*;
 fn table(state:State,cards:bool)->Public{Public{single:true,placed:vec![],face:Face::Hands(if cards{vec![CardRow::new("Dealer",&[12,0]),CardRow::new("Your hand",&[8,7])]}else{vec![CardRow::new("Dealer",&[]),CardRow::new("Your hand",&[])]}),title:"Blackjack",id:"05",state,age:0,limit:(10,500),bet:10,paid:0,stake:if cards{10}else{0},chip:10,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}}
 /// He sits down: the dealer opens the bets with his right hand; the deal begins with the other wave, and the first card
 /// leaves the shoe when that hand is back.
 #[test]fn the_right_hand_opens_and_closes_the_bets(){
    let mut b=Board::new();b.real=true;b.half=true;let rest=by_rack().at;
    let mut way=|b:&mut Board,v:&Public,from:u32,ms:u32|{let mut u=vec![];let mut low=1f32;
       for k in 0..ms/16{let t=from+16*k;let c=b.clock(t);if let Face::Hands(r)=&v.face{let r=r.clone();b.deal.sync(v,&r,c);}b.station="05";let mut out=vec![];
          let s=b.play(v,b.fine_(t as f64),t,3,&mut out).unwrap();let h=s.hands[1].at;u.push(h);low=low.min(h[2]);assert!(h.iter().all(|x|x.is_finite()))}(u,low)};
    let (open,low)=way(&mut b,&table(State::Betting,false),50_000,2600);
    let at=|u:&Vec<P3>,ms:usize|u[ms/16];
    assert!(at(&open,560)[0]> -0.10&&at(&open,960)[0]< -0.38,"{:?} {:?}",at(&open,560),at(&open,960));assert!(len3(sub3(*open.last().unwrap(),rest))<0.01);assert!(low>0.0);
    let (close,_)=way(&mut b,&table(State::Playing,true),60_000,1200);
    assert!(at(&close,330)[0]< -0.36&&at(&close,690)[0]>0.02,"{:?} {:?}",at(&close,330),at(&close,690));
    // over the felt, not through the rack or the cards
    for p in open.iter().chain(&close[..60]){if p[1]<0.20{assert!(p[2]>0.10,"{p:?}")}}
 }
}
#[cfg(test)]
mod aside_tests{
 use super::*;
 fn table(state:State,chair_cards:bool,prog:[u32;6])->Public{Public{single:true,placed:vec![],face:Face::Hands(if chair_cards{vec![CardRow::new("Dealer",&[12,0]),CardRow::new("Your hand",&[0x27,0x17])]}else{vec![CardRow::new("Dealer",&[]),CardRow::new("Your hand",&[])]}),title:"Blackjack",id:"09",state,age:0,limit:(10,500),bet:if chair_cards{0}else{10},paid:0,stake:if chair_cards{10+prog[0]+prog[3]}else{0},chip:10,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:{let mut q=[0;9];q[..6].copy_from_slice(&prog);q}}}
 #[test]fn how_quick_the_deal_is_without_them(){
    for chair in 1..=5u8{let mut b=Board::new();b.real=true;b.half=true;let mut t=70_000u32;let mut hand:Option<[P3;2]>=None;let mut quick=[(0f32,0);2];
       for step in 0..1400{t+=8;if step==200{b.deal=Deal::default()}let v=if step<200{table(State::Betting,false,[0,0,12_406,0,0,0])}else{table(State::Playing,true,[0,0,12_406,0,0,0])};let own=t as f64/STEP;if let Face::Hands(r)=&v.face{let r=r.clone();b.deal.sync(&v,&r,own as u32);}b.station="09";let mut out=vec![];
          let s=b.play(&v,own,t,chair,&mut out).unwrap();let p=[s.hands[0].at,s.hands[1].at];if let Some(q)=hand{for k in 0..2{let z=len3(sub3(p[k],q[k]))/0.008;if z>quick[k].0{quick[k]=(z,step)}}}hand=Some(p);}
       assert!(quick[1].0<4.0,"chair {chair}: {:?}",quick);}
 }
 /// An ace: the open hand along the line, the answer, the look under the card; a lost insurance goes into the rack, one that is won is paid two to one, even
 /// money at once; and with a blackjack he turns the card over from where he has looked.
 #[test]fn the_insurance_from_the_question_to_the_end(){
    for id in ["09","T02"]{for chair in 1..=5u8{for what in 0..5{ // no insurance, lost, won, even money, declined and the dealer has it
       let c0=Cloth::of(id).unwrap();let salon=id.starts_with('T');let (h,w)=blackjack_anchors(salon,chair);let up=unit((h.0-w.0,h.1-w.1));let line=(w.0+up.0*insure(salon,chair),w.1+up.1*insure(salon,chair));
       let (bet,paid)=match what{1=>(5,0),2=>(5,15),_=>(0,0)};let over=what>1;let wait=if what==3{0}else{peek_for(bet,paid) as u32};
       let mut b=Board::new();b.real=true;b.half=true;let mut t=90_000u32;let mut was=std::collections::HashMap::<u32,[f32;3]>::new();let mut hand:Option<P3>=None;let (mut jump,mut quick,mut lift,mut swept)=(0f32,0f32,0f32,0f32);let mut waits=0u32;let mut seen=[false;2];let mut off=0f32;
       for step in 0..2000u32{t+=8;let ago=step.saturating_sub(1000)*8;let state=if step<300{0}else if step<1000{1}else if over&&ago>=wait+(420.*STEP) as u32{3}else{2};if step==300{b.deal=Deal::default()}
          let mut v=table(match state{0=>State::Betting,3=>State::Result{until:1<<40},2 if over=>State::Revealing{until:1<<40},_=>State::Playing},state>0,[0;6]);v.id=id;
          if state>0{v.face=Face::Hands(vec![CardRow::new("Dealer",if state>1&&over&&ago>=wait{&[0x21,0x1D]}else{&[0x21,0]}),CardRow::new("Your hand",if what==3{&[0x21,0x1C]}else{&[0x2A,0x19]})]);}
          if state==1{v.prog[8]=if what==3{2}else{1}}if state>=2{v.prog[6]=bet;v.prog[7]=paid;if what==3{v.prog[8]=3}}if state==3{v.placed=vec![if what==3{2*v.stake}else{0}]}
          let own=t as f64/STEP;if let Face::Hands(r)=&v.face{let r=r.clone();b.deal.sync(&v,&r,own as u32);}b.station=id;let mut out=vec![];
          let s=b.play(&v,own,t,chair,&mut out).unwrap();let p=s.hands[1].at;if let Some(q)=hand{let z=len3(sub3(p,q))/0.008;if z>5.0{eprintln!("{id} chair {chair} what {what} step {step}: {z:.1} from {q:?} to {p:?}")}quick=quick.max(z)}hand=Some(p);if b.looks.get(){waits+=8}
          if state==1&&step>650{swept=swept.max(p[0])}
          if let Some(q)=out.iter().find(|q|q.key==0x101){let z=q.at[2]-c0.at[2]-c0.top;if state==2&&ago<900{lift=lift.max(z)}
             // while the card turns, his fingers are on its edge
             if state>1&&z>0.012&&(wait..wait+1500).contains(&ago){off=off.max((p[0]-0.036).abs())}}
          let chips:Vec<&Prop>=out.iter().filter(|q|(0x6000..0x7000).contains(&q.key)).collect();if state<2{assert!(chips.is_empty())}
          for q in &chips{let k=(q.key-0x6000) as usize/0x400;seen[k]=true;if let Some(o)=was.get(&q.key){jump=jump.max(len3(sub3(q.at,*o)))}else if k==0{assert!(len3(sub3(q.at,c0.site(line.0,line.1,0.)))<0.001,"not on the line")}}
          was=chips.iter().map(|q|(q.key,q.at)).collect();
          if step==999||step==1999{assert!(len3(sub3(p,by_rack().at))<0.012||!over&&p[2]<0.2,"{id} {chair} {what} step {step}: {p:?}")}
       }
       assert!(jump<0.036&&quick<5.0,"{id} {chair} {what}: jump {jump} quick {quick}");assert!(what==3||(0.004..0.030).contains(&lift),"{id} {chair} {what}: the card {lift}");assert!(swept>0.10,"the hand along the line {swept}");
       assert!(off<0.075,"{id} {chair} {what}: away from the card he turns: {off}");
       let due=wait as f32;assert!((waits as f32-due).abs()<=16.,"{id} {chair} {what}: {waits} for {due}");
       assert_eq!((was.contains_key(&0x6000),was.contains_key(&0x6400)),(what==2,what==2));assert_eq!(seen,[bet>0,what==2]);
    }}}
 }
 /// A ten up: after the deal he looks for a blackjack by himself, before the guest is asked anything; and turns it over if it is there.
 #[test]fn with_a_ten_he_looks_by_himself(){
    for id in ["09","T02"]{for chair in 1..=5u8{for caught in [false,true]{
       let c0=Cloth::of(id).unwrap();let mut b=Board::new();b.real=true;b.half=true;let mut t=90_000u32;let mut hand:Option<P3>=None;let (mut quick,mut lift,mut off)=(0f32,0f32,0f32);let mut waits=0u32;
       // the rules show the second card when he has looked (bj_reveal.rs, `check`)
       let turned=300+(((crate::display::BEFORE+SLIDE+900) as f64*STEP) as f32+GAP+peek_for(0,0)) as u32/8;
       for step in 0..1500u32{t+=8;if step==300{b.deal=Deal::default()}
          let mut v=table(if step<300{State::Betting}else if caught{State::Revealing{until:1<<40}}else{State::Playing},step>=300,[0;6]);v.id=id;
          if step>=300{v.face=Face::Hands(vec![CardRow::new("Dealer",if caught&&step>=turned{&[0x1A,0x21]}else{&[0x1A,0]}),CardRow::new("Your hand",&[0x2A,0x19])]);}
          let own=t as f64/STEP;if let Face::Hands(r)=&v.face{let r=r.clone();b.deal.sync(&v,&r,own as u32);}b.station=id;let mut out=vec![];
          let s=b.play(&v,own,t,chair,&mut out).unwrap();let p=s.hands[1].at;if let Some(q)=hand{let z=len3(sub3(p,q))/0.008;if z>5.0{eprintln!("{id} chair {chair} caught {caught} step {step}: {z:.1} from {q:?} to {p:?}")}quick=quick.max(z)}hand=Some(p);if b.looks.get(){waits+=8}
          if let Some(q)=out.iter().find(|q|q.key==0x101){let z=q.at[2]-c0.at[2]-c0.top;if step>turned-110&&step<turned{lift=lift.max(z)}if caught&&z>0.012&&step>turned{off=off.max((p[0]-0.036).abs())}}
       }
       assert!((waits as f32-GAP-peek_for(0,0)).abs()<=16.,"{id} {chair} {caught}: {waits}");assert!((0.004..0.030).contains(&lift),"{id} {chair} {caught}: the card {lift}");assert!(quick<5.0&&off<0.075,"{id} {chair} {caught}: {quick} {off}");
    }}}
 }
 #[test]fn the_plan_of_his_hand(){
    use Aside::*;let of=|b,k|asides(b,k).0.iter().map(|p|p.what).collect::<Vec<_>>();
    assert_eq!(asides([0,0],[0,0]),(vec![],0.));assert_eq!(of([5,10],[0,0]),[Lift(1),Lift(0),Home]);assert_eq!(of([5,10],[10,0]),[Lift(1),Home,Pay(0),Back]);assert_eq!(of([5,10],[125,60]),[Pay(1),Pay(0),Back]);assert_eq!(of([0,5],[0,0]),[Lift(1),Home]);
    for (b,k) in [([5,5],[0,0]),([5,25],[10,0]),([5,25],[0,150]),([5,25],[12_406,775])]{let (l,end)=asides(b,k);assert!(l.windows(2).all(|w|w[1].t[2].max(w[1].t[1])>w[0].t[3].max(w[0].t[1]))&&end<3700.&&end>=l.last().unwrap().t[3],"{l:?} {end}")}
 }
 /// The whole deal with both side bets at every chair: the chips lie where they are printed, go with his hand and never jump, and all is done when the guest is asked.
 #[test]fn the_side_bets_are_settled_after_the_deal(){
    for chair in 1..=5u8{for (back7,back3) in [(0,0),(10,0),(125,60),(0,110)]{
       let prog=[5,back7,12_406,10,back3,0];let mut b=Board::new();b.real=true;b.half=true;let mut t=70_000u32;let mut was=std::collections::HashMap::<u32,[f32;3]>::new();let mut hand:Option<P3>=None;let (mut jump,mut quick,mut far)=(0f32,0f32,0f32);let mut end=0u32;let c09=Cloth::of("09").unwrap();
       let (h,w)=blackjack_anchors(false,chair);let up=unit((h.0-w.0,h.1-w.1));let right=(up.1,-up.0);let place=|k:usize|{let (a,n,_)=ASIDE[k];(w.0+right.0*a+up.0*n,w.1+right.1*a+up.1*n)};let mut seen=[false;4];let mut start=None;
       for step in 0..1400{t+=8;if step==200{b.deal=Deal::default()}let v=if step<200{table(State::Betting,false,[5,0,12_406,10,0,0])}else{table(State::Playing,true,prog)};let own=t as f64/STEP;if let Face::Hands(r)=&v.face{let r=r.clone();b.deal.sync(&v,&r,own as u32);}b.station="09";let mut out=vec![];
          let s=b.play(&v,own,t,chair,&mut out).unwrap();let p=s.hands[1].at;if let Some(q)=hand{let z=len3(sub3(p,q))/0.008;if z>4.6{eprintln!("chair {chair} back {back7} {back3} step {step} speed {z:.1} at {p:?}")}quick=quick.max(z)}hand=Some(p);
          let chips:Vec<&Prop>=out.iter().filter(|q|(0x5000..0x6000).contains(&q.key)).collect();
          if step==199{assert_eq!(chips.len(),2);start=Some(t);for (k,key) in [(0usize,0x5000u32),(1,0x5800)]{let at=c09.site(place(k).0,place(k).1,ASIDE[k].2);let q=chips.iter().find(|q|q.key==key).unwrap();assert!(len3(sub3(q.at,at))<0.001,"{:?} {at:?}",q.at)}}
          for q in &chips{if let Some(o)=was.get(&q.key){let j=len3(sub3(q.at,*o));if j>0.03{eprintln!("chair {chair} back {back7} {back3} step {step} key {:x} jump {j:.3} from {o:?} to {:?} hand {p:?}",q.key,q.at)}jump=jump.max(j)}let i=(q.key-0x5000) as usize/0x400;seen[i]=true;far=far.max((q.at[0]-c09.at[0]).hypot(q.at[1]-c09.at[1]))}
          was=chips.iter().map(|q|(q.key,q.at)).collect();if s.stoop>10.{end=t}
       }
       // paid beside the spots, the sensor empty, a lost bet gone
       assert_eq!(was.contains_key(&0x5000),false,"chair {chair}: the sensor");assert_eq!(was.contains_key(&0x5400),back7>0);assert_eq!(was.contains_key(&0x5800),back3>0);assert_eq!(was.contains_key(&0x5C00),back3>0);assert_eq!(seen,[true,back7>0,true,back3>0]);
       assert!(jump<0.030,"chair {chair} {back7} {back3}: a jump of {jump}");assert!(quick<4.8,"chair {chair}: his hand at {quick} m/s");assert!(far<1.25);let whole=end-start.unwrap();
       // the rules wait for so long before they ask him (bj_reveal.rs)
       let rule=(crate::display::BEFORE+SLIDE+900) as f64*STEP+asides([5,10],[back7,back3]).1 as f64+(GAP+peek_for(0,0)) as f64;assert!((whole as f64)<rule+420.&&(whole as f64)>rule-900.,"{whole} {rule}");
    }}
 }
}
#[cfg(test)]mod split_tests{include!("split_tests.rs");}

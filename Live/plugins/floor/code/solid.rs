// Real things on the felt: cards, chips, dice, the ball. This file only says what lies where at a moment, from the same public
// picture and the same clock the flat view was painted from. solid_stage.rs puts it into the game.
include!("solid_keys.rs");
include!("solid_tables.rs");
include!("solid_pool.rs");
/// The dealing was written for a flat picture and is far too fast for hands. The live table runs the same clock slower, so that
/// a card comes every 0.84 s; the tests keep the written numbers. Numerator, denominator.
pub(crate) const PACE:(u64,u64)=if cfg!(all(test,not(paced))){(1,1)}else{(14,5)};
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Thing{Card(u8),Chips(u8,u8),Ball,Dolly,Rotor(bool),Die,/** the ON and OFF puck of craps */Button,/** the dealer button of Hold'em */Dealer,/** the stickman's stick at craps */Stick,Number(u8),Bead(u8),/** something on the glass of a video poker machine (solid_glass.rs) */Glass(u8)}
impl Thing{
 /// The model's name as the game counts it. Card 0 has a back on both sides; 1 to 52 are suit x 13 + rank.
 pub fn key(self)->u64{match self{
    Thing::Card(n)=>CARDS[(n as usize).min(52)],
    Thing::Chips(value,part)=>CHIPS[value as usize%7][part as usize%7],
    Thing::Ball=>SINGLES[0],Thing::Dolly=>SINGLES[1],Thing::Rotor(false)=>SINGLES[2],Thing::Rotor(true)=>SINGLES[3],
    Thing::Die=>SINGLES[4],Thing::Button=>SINGLES[5],Thing::Dealer=>DEALER,Thing::Stick=>STICK,
    Thing::Number(n)=>NUMBERS[n as usize%38],Thing::Bead(n)=>BEADS[n as usize%3],Thing::Glass(n)=>GLASS[n as usize%GLASS.len()],
 }}
 pub fn is_card(self)->bool{matches!(self,Thing::Card(_))}
}
/// `at` in site metres. `turn`: pitch, roll and heading in radians, applied roll first, then pitch, then heading.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Prop{pub key:u32,pub thing:Thing,pub at:[f32;3],pub turn:[f32;3]}
/// A table's own metres as its guests see them: u to the right, v toward the dealer, height over the cloth.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Cloth{at:[f32;3],g:[f32;2],top:f32}
impl Cloth{
 pub fn of(id:&str)->Option<Self>{TABLES.iter().find(|t|t.0==id).map(|&(_,at,g,top)|Cloth{at,g,top})}
 pub fn site(self,u:f32,v:f32,over:f32)->[f32;3]{
    let [a,b]=self.g;[self.at[0]+b*u-a*v,self.at[1]-a*u-b*v,self.at[2]+self.top+over]
 }
 /// The other way round: a site point in the cloth's own metres.
 pub fn own(self,p:[f32;3])->(f32,f32,f32){let [a,b]=self.g;let (x,d)=(p[0]-self.at[0],p[1]-self.at[1]);(b*x-a*d,-a*x-b*d,p[2]-self.at[2]-self.top)}
 pub fn top(self)->f32{self.top}
 /// The same table from its other side: whoever works there has his own left and right, and the middle of the table before him.
 pub fn turned(self)->Self{Cloth{g:[-self.g[0],-self.g[1]],..self}}
 /// World heading of a thing whose far side points along (u,v).
 pub fn heading(self,u:f32,v:f32)->f32{
    let [a,b]=self.g;let (x,d)=(b*u-a*v,-a*u-b*v);
    let (e,n)=(0.9396926*x-0.3420201*d,-0.3420201*x-0.9396926*d);
    (-e).atan2(n)
 }
}
/// The shoe's mouth, the point where the dealer's left hand passes a card to the right, the chip tray and the discard holder.
const MOUTH:(f32,f32,f32)=(0.505,0.318,0.045);
const PASS:(f32,f32,f32)=(0.16,0.335,0.055);
const TRAY:(f32,f32,f32)=(0.0,0.42,0.030);
const DISCARD:(f32,f32,f32)=(-0.52,0.330,0.030);
const CARD_THICK:f32=0.0006;
const CARD_WIDE:f32=0.0635;
const CHIP_THICK:f32=0.0033;
fn face(c:u8)->u8{let n=card_index(c,false);if n>=52{0}else{n+1}}
/// The way of a card from the shoe to its place: out of the mouth, past the dealer's middle, down onto the cloth.
fn thrown(to:(f32,f32,f32),k:f32)->(f32,f32,f32){
 let k=k.clamp(0.,1.);let q=1.-k;let mix=|a:f32,b:f32,c:f32|q*q*a+2.*q*k*b+k*k*c;
 (mix(MOUTH.0,PASS.0,to.0),mix(MOUTH.1,PASS.1,to.1),mix(MOUTH.2,PASS.2,to.2))
}
fn unit(a:(f32,f32))->(f32,f32){let r=a.0.hypot(a.1).max(1e-4);(a.0/r,a.1/r)}
/// A bet as whole stacks, the biggest value at the bottom, a second column when it gets high.
pub fn pile(out:&mut Vec<Prop>,cloth:Cloth,key:u32,at:(f32,f32,f32),aside:(f32,f32),amount:u32){
 let (mut left,mut high,mut column,mut n)=(amount,0u32,0u32,0u32);
 for (value,&worth) in VALUES.iter().enumerate(){
    let mut count=left/worth;left%=worth;
    while count>0{
       let room=20-high;
       if room==0{column+=1;high=0;if column==4{return}continue}
       let part=PARTS.iter().position(|&p|p as u32<=count.min(room)).unwrap_or(6);
       let p=PARTS[part] as u32;let s=0.043*column as f32;
       // no two chips of a real stack lie exactly alike
       let spin=(key.wrapping_mul(2654435761).wrapping_add(n.wrapping_mul(40503))%628) as f32*0.01;
       out.push(Prop{key:key+n,thing:Thing::Chips(value as u8,part as u8),
          at:cloth.site(at.0+aside.0*s,at.1+aside.1*s,at.2+high as f32*CHIP_THICK),turn:[0.,0.,spin]});
       high+=p;count-=p;n+=1;
       if n==15{return}
    }
 }
}
/// The same money in smaller chips, by value: how a player's stack or a pot really looks. At most twenty of a kind.
pub fn split(amount:u32,want:u32)->[u32;7]{
 let mut left=amount;
 let mut n=VALUES.map(|v|{let k=(left/v).min(20);left-=k*v;k});
 while n.iter().sum::<u32>()<want{
    let Some(i)=(0..6).find(|&i|n[i]>0&&n[i+1]+VALUES[i]/VALUES[i+1]<=20) else{break};
    n[i]-=1;n[i+1]+=VALUES[i]/VALUES[i+1];
 }
 n
}
/// One column of equal chips.
/// Chips on edge in a row, as they stand in the grooves of the craps table's chip rail. `at`: the middle of the first chip's outer
/// face; the row runs from there the way of `along` (the cloth's metres). Returns how long it is.
pub fn chip_row(out:&mut Vec<Prop>,cloth:Cloth,key:u32,at:(f32,f32,f32),along:(f32,f32),value:u8,count:u8)->f32{
 let a=unit(along);let ax:M3=[[-a.1,a.0,0.],[0.,0.,1.],[a.0,a.1,0.]];let (mut left,mut far,mut n)=(count.min(40),0f32,0u32);
 while left>0{
    let part=PARTS.iter().position(|&p|p<=left).unwrap_or(6);
    out.push(cloth.prop(key+n,Thing::Chips(value,part as u8),[at.0+a.0*far,at.1+a.1*far,at.2],&ax));
    far+=PARTS[part] as f32*CHIP_THICK;left-=PARTS[part];n+=1;
 }
 far
}
pub fn column(out:&mut Vec<Prop>,cloth:Cloth,key:u32,at:(f32,f32,f32),value:u8,count:u8){
 let (mut left,mut high,mut n)=(count.min(20),0u8,0u32);
 while left>0{
    let part=PARTS.iter().position(|&p|p<=left).unwrap_or(6);
    let spin=(key.wrapping_mul(2654435761).wrapping_add(n.wrapping_mul(40503))%628) as f32*0.01;
    out.push(Prop{key:key+n,thing:Thing::Chips(value,part as u8),at:cloth.site(at.0,at.1,at.2+high as f32*CHIP_THICK),turn:[0.,0.,spin]});
    high+=PARTS[part];left-=PARTS[part];n+=1;
 }
}
fn lay(out:&mut Vec<Prop>,cloth:Cloth,key:u32,at:(f32,f32,f32),up:(f32,f32),c:u8,roll:f32,pitch:f32){
 out.push(Prop{key,thing:Thing::Card(face(c)),at:cloth.site(at.0,at.1,at.2),turn:[pitch,roll,cloth.heading(up.0,up.1)]});
}
/// One card on its way (or arrived), and turning over if it does. `age` in ms since it left the shoe.
#[allow(clippy::too_many_arguments)]
fn deal_card(out:&mut Vec<Prop>,cloth:Cloth,key:u32,to:(f32,f32,f32),up:(f32,f32),a:Arrival,age:i32,slide:u32){
 let k=ease(age as f32/slide as f32);
 if a.flip{
    // Turned over its long edge where it lies: the far edge comes up and over.
    let s=(std::f32::consts::PI*k).sin();
    lay(out,cloth,key,(to.0+0.006*s,to.1,to.2+0.5*CARD_WIDE*s),up,if age<0{0}else{a.card},if age<0{0.}else{std::f32::consts::PI*(1.-k)},0.);
    return
 }
 if age<0{return}
 let p=thrown(to,k);
 let from=(-0.55f32,0.83f32);let dir=unit((blend(from.0,up.0,k),blend(from.1,up.1,k)));
 lay(out,cloth,key,p,dir,a.card,0.,-0.10*(1.-k)*k*4.);
}
impl Board{
 /// Everything that lies on the player's table at time `t`. None: this table has no real things yet, keep the flat ones.
 pub fn solids(&self,v:&Public,t:u32,chair:u8,out:&mut Vec<Prop>)->bool{
    let Some(cloth)=Cloth::of(v.id)else{return false};
    match &v.face{
       Face::Hands(_) if matches!(v.id,"01"|"02"|"03"|"T03"|"T06")=>{self.baccarat_things(cloth,v,t,chair,out);true}
       _=>false
    }
 }
 /// How far a pair is drawn apart just now (1: there is none on its way), and since when, by the clock on the wall.
 fn spread(&self,t:f64)->(f32,f32){
    match self.deal.pair_at{Some(b)=>{let ms=((t-b as f64)*STEP) as f32;(swing((ms-APART.0)/(APART.1-APART.0)),ms)},None=>(1.,f32::MAX)}
 }
 /// Card `i` of hand `j` among all hands of this guest, along his right and up toward the dealer: while a pair is drawn apart, on the way there.
 fn lies(&self,j:usize,i:usize,double:bool,k:f32)->(f32,f32){
    let of=|j:usize,n:usize,i:usize|{let (x,y)=if double{(0.020,0.028)}else{fan(i,n)};(lane(j,n)+x,y)};
    let n=self.deal.rows.len().saturating_sub(1);let to=of(j,n,i);if k>=1.||self.deal.was.len()!=n+1{return to}
    let (row,first)=self.deal.was[j];let from=of(row,n-1,i+first);(blend(from.0,to.0,k),blend(from.1,to.1,k))
 }
 /// Where every card of the blackjack hand belongs: its key, the place, which way its top points, and its arrival; and whether it is being drawn apart.
 fn blackjack_cards(&self,v:&Public,rows:&[CardRow],t:f64,chair:u8,mut each:impl FnMut(u32,(f32,f32,f32),(f32,f32),Arrival,bool)){
    let (hand,wager)=blackjack_anchors(v.id.starts_with('T'),chair);
    let up=unit((hand.0-wager.0,hand.1-wager.1));let right=(up.1,-up.0);let (k,_)=self.spread(t);
    for (j,row) in self.deal.rows.iter().enumerate(){
       for (i,&a) in row.iter().enumerate(){
          if j==0{each(0x100+i as u32,(-0.036+0.072*i as f32,0.262,CARD_THICK*(0.8+i as f32)),(0.,1.),a,false);continue}
          let double=i==2&&rows.get(j).is_some_and(|r|v.chip>0&&v.chip.checked_mul(2)==Some(r.bet));
          // what lay there when the pair was split goes along with it, the card on top over the other one
          let slid=self.deal.pair_at.is_some_and(|b|(b.wrapping_sub(a.when) as i32)>0);
          let high=if slid&&k<1.{i as f32+(1.-k)*self.deal.was.get(j).map_or(0.,|w|w.1 as f32)}else{i as f32};
          let (x,y)=self.lies(j,i,double,if slid{k}else{1.});
          each(0x200+a.id as u32,(hand.0+right.0*x+up.0*y,hand.1+right.1*x+up.1*y,CARD_THICK*(0.8+high)),if double{right}else{up},a,slid);
       }
    }
 }
 /// Since the result was called, in the same clock. Money and cards leave the table by it.
 fn since_result(&self,v:&Public,t:u32)->Option<u32>{
    matches!(v.state,State::Result{..}).then(||match self.deal.strokes[0]{Some((DealerStroke::Gather,when))=>t.wrapping_sub(when),_=>5000})
 }
 fn baccarat_things(&self,cloth:Cloth,v:&Public,t:u32,chair:u8,out:&mut Vec<Prop>){
    let result=matches!(v.state,State::Result{..});
    if v.state!=State::Betting&&self.station==v.id{
       for (j,row) in self.deal.rows.iter().enumerate().take(2){
          let spots=if j==0{BAC_PLAYER}else{BAC_BANKER};
          for (i,&a) in row.iter().enumerate().take(3){
             let age=t.wrapping_sub(a.when) as i32;
             let over=CARD_THICK*(0.8+i as f32);
             deal_card(out,cloth,0x100*(j as u32+1)+i as u32,(spots[i].0,spots[i].1,over),if i==2{(1.,0.)}else{(0.,1.)},a,age,SLIDE);
          }
       }
    }
    let _=result;
    for (k,&sum) in v.placed.iter().enumerate(){
       if sum==0{continue}
       if let Some((u,w,_))=stake41(v.id,chair,k){pile(out,cloth,0x1000*(k as u32+1),(u,w,0.),(1.,0.),sum)}
    }
 }
}
#[cfg(test)]
mod solid_tests{
 use super::*;
 #[test]fn every_table_has_a_cloth_and_its_guests_look_at_the_dealer(){
    for &(id,at,g,top) in &TABLES{
       let c=Cloth::of(id).unwrap();assert!((0.7..0.93).contains(&top));
       let q=c.site(0.,0.,0.);assert!((q[0]-at[0]).abs()<1e-4&&(q[2]-at[2]-top).abs()<1e-4);
       // v grows away from the guests
       let far=c.site(0.,1.,0.);assert!(((far[0]-at[0])*g[0]+(far[1]-at[1])*g[1]+1.).abs()<1e-3);
       // u is to the right of somebody looking along v, seen from above in the world
       let w=|p:[f32;3]|(0.9396926*p[0]-0.3420201*p[1],-0.3420201*p[0]-0.9396926*p[1]);
       let (o,r,f)=(w(c.site(0.,0.,0.)),w(c.site(1.,0.,0.)),w(far));
       let (rx,ry,fx,fy)=(r.0-o.0,r.1-o.1,f.0-o.0,f.1-o.1);
       assert!((fx*ry-fy*rx+1.).abs()<1e-3,"{id}");
       let h=c.heading(0.,1.);assert!((-h.sin()-fx).abs()<1e-3&&(h.cos()-fy).abs()<1e-3);
    }
 }
 #[test]fn piles_add_up_and_stay_low(){
    let c=Cloth::of("12").unwrap();
    for amount in [1,5,7,10,65,99,100,435,500,1000,2375,9999,25000,100000]{
       let mut o=Vec::new();pile(&mut o,c,0x1000,(0.,0.,0.),(1.,0.),amount);
       let sum:u32=o.iter().map(|p|match p.thing{Thing::Chips(a,b)=>VALUES[a as usize]*PARTS[b as usize] as u32,_=>0}).sum();
       assert_eq!(sum,amount,"{amount}");assert!(o.len()<=15);
       assert!(o.iter().all(|p|p.at[2]-c.site(0.,0.,0.)[2]<20.*CHIP_THICK));
       let mut keys:Vec<_>=o.iter().map(|p|p.key).collect();keys.dedup();assert_eq!(keys.len(),o.len());
    }
 }
 #[test]fn a_card_leaves_the_shoe_and_lands_flat(){
    let c=Cloth::of("09").unwrap();let to=(-0.4,-0.17,0.001);
    let a=Arrival{card:cards::card(1,3),when:0,flip:false,id:0};
    let mut o=Vec::new();deal_card(&mut o,c,1,to,(0.,1.),a,-1,SLIDE);assert!(o.is_empty());
    for (age,want) in [(0,MOUTH),(SLIDE as i32,to),(9000,to)]{
       o.clear();deal_card(&mut o,c,1,to,(0.,1.),a,age,SLIDE);
       let q=c.site(want.0,want.1,want.2);assert!((0..3).all(|i|(o[0].at[i]-q[i]).abs()<1e-4));
       assert_eq!(o[0].thing,Thing::Card(3*13+1));
    }
    assert!(o[0].turn[0].abs()+o[0].turn[1].abs()<1e-5);
 }
 #[test]fn a_hidden_card_never_names_its_face_before_it_turns(){
    let c=Cloth::of("09").unwrap();let a=Arrival{card:cards::card(10,0),when:0,flip:true,id:0};
    let mut o=Vec::new();deal_card(&mut o,c,1,(0.,0.2,0.001),(0.,1.),a,-1,SLIDE);assert_eq!(o[0].thing,Thing::Card(0));
    o.clear();deal_card(&mut o,c,1,(0.,0.2,0.001),(0.,1.),a,0,SLIDE);
    assert_eq!(o[0].thing,Thing::Card(10));assert!((o[0].turn[1]-std::f32::consts::PI).abs()<1e-5,"face down at first");
    o.clear();deal_card(&mut o,c,1,(0.,0.2,0.001),(0.,1.),a,SLIDE as i32,SLIDE);assert!(o[0].turn[1].abs()<1e-5);
    assert_eq!(face(0),0);
 }
}

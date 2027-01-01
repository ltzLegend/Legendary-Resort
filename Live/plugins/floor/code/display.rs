//! One source for the runtime graphics and offline review. No separate outcome generator.
use resort_games::{table::{State,Panel},dice::Roll,cards,core_lib::LogLine};
use std::f32::consts::TAU;
include!("icons.rs");
#[derive(Clone)]
pub struct CardRow{label:&'static str,pub(crate) cards:Vec<u8>,pub(crate) bet:u32}
impl CardRow{pub fn new(label:&'static str,c:&[u8])->Self{Self{label,cards:c.to_vec(),bet:0}} pub(crate) fn with_bet(mut self,n:u32)->Self{self.bet=n;self}}
#[derive(Clone)]
pub enum Face{
 None,Reels{art:u8,cells:[[u8;5];3],wins:[u8;3],age:Option<u64>,step:u64,free:Option<u32>},
 Poker([u8;5],[bool;5],&'static str),Hands(Vec<CardRow>),Wheel(&'static [u8],Option<usize>),Dice(Option<Roll>,Option<u8>)
}
#[derive(Clone)]
pub struct Public{
 pub ball:Option<[f32;3]>,pub trail:[Option<[f32;3]>;4],pub pot:Option<Pot>,
 /// Ultimate: who else plays along, and the cards that are there for them (only ever for the scene on the felt).
 pub mates:Vec<Mate>,pub spare:[[u8;2];5],
 /// The progressive: his bet on it, what it has paid him, how high the meter stands (dollars; at blackjack Mega's); at blackjack also his bet on the three
 /// card bonus and what has come back for it; and 1 as soon as the dealer has settled both, right after the deal.
 /// Then, at every blackjack table, the insurance: what lies on its line, what has come back for it, and whether he is being asked (2: for even money; 3: he has taken it).
 pub prog:[u32;9],
 pub single:bool,pub placed:Vec<u32>,pub face:Face,pub title:&'static str,pub id:&'static str,pub state:State,pub age:u64,pub limit:(u32,u32),
 pub go:u8,pub bet:u32,pub paid:u32,pub stake:u32,pub chip:u32,pub result:String,pub cursor:usize,
}
#[derive(Clone,Debug)]
pub enum Item {
 Rect(f32,f32,f32,f32,u32),Line(f32,f32,f32,f32,f32,u32),Poly(Vec<f32>,u32),
 Label(f32,f32,f32,u32,i32,i32,String,f32),Tile(u8,u8,f32,f32,f32,f32,f32,f32)
}
const GOLD:u32=0xEFC382FF;const WARM:u32=0xFFF2CBFF;const WHITE:u32=0xFFFFF6FF;
const MUTED:u32=0xABC1CFFF;const INK:u32=0x051121FF;const ICE:u32=0x70F4D5FF;
const THEMES:[(u32,u32);8]=[(0x5D1126FF,0xFF7273FF),(0x132D69FF,0x68C2FFFF),(0x601039FF,0xFFA5C1FF),(0x503217FF,0xFFC965FF),
 (0x084831FF,0x99EFB5FF),(0x14165BFF,0x76DAFFFF),(0x25154DFF,0xB2ABFFFF),(0x084140FF,0x75F1C6FF)];
fn label(l:&LogLine)->&str{std::str::from_utf8(l.bytes()).unwrap_or_default()}
fn mix(a:u32,b:u32,s:f32)->u32{
 let mut c=255;for i in [8,16,24]{let (x,y)=(((a>>i)&255)as f32,((b>>i)&255)as f32);c|=((x+(y-x)*s.clamp(0.,1.))as u32)<<i}c
}
fn cash(n:u32)->String{if n>=1000{format!("${},{:03}",n/1000,n%1000)}else{format!("${}",n)}}

// Site coordinates, in metres facing the dealer. Only projection crosses from the
// table into screen space. Never replace a missing table/camera with a second layout.
/// The ring where the next chip goes: warm and fine.
const AIM:u32=0xFFE3A6F0;
const TOP:f32=0.077;
const SCALE:f32=0.846/800.;
type Point=(f32,f32);
#[cfg(test)]include!("projection_test.rs");
#[cfg(test)]include!("corner_tests.rs");
fn felt(u:f32,v:f32,z:f32)->Option<Point>{
 #[cfg(test)]if let Some(xy)=TEST_PROJECTION.with(|q|q.get()){
    let i=if z>0.93{3}else if z>0.909{1}else if (u-0.04).abs()<0.001&&(v-0.262).abs()<0.001{2}else{0};
    return Some(xy[i])
 }
 #[cfg(test)] {let _=z;Some((512.+u*297.,382.-v*297.))}
 #[cfg(not(test))] {
    let [x,y]=crate::adapter::at_station(u,v,z)?;
    let (center,aspect,_,_)=COMPOSE.with(|a|a.get());
    Some((512.+(x-center[0])*aspect/SCALE,(y-TOP)/SCALE))
 }
}
#[derive(Clone,Copy)]
pub struct Other{pub face:[u8;2],pub active:bool,pub stake:u32}
#[derive(Clone)]
pub struct Pot{
 pub stack:u32,pub total:u32,pub live:u32,pub min:u32,pub turn:Option<&'static str>,pub others:[Option<Other>;5],
 /// What everyone has in front of him, he himself first. Hold'em also tells what each has put in in this hand, who has thrown his
 /// cards away (one bit each), who is to act (255: nobody), what each has won, and how it came to that (poker_tale.rs).
 pub stacks:[u32;6],pub ins:[u32;6],pub out:u8,pub act:u8,pub won:[u32;6],pub tale:Tale,
 /// The Final Table is a tournament.
 pub tour:Option<Tourney>,
}
/// Its blinds, the hand, everybody's place (0 as long as he plays), who fell in the last hand, the champion's second lives; whether it is over, what he takes home, whether one is open, whether the house invites him.
#[derive(Clone)]
pub struct Tourney{pub blinds:(u32,u32),pub hand:u32,pub places:[u8;6],pub fell:u8,pub back:u8,pub over:bool,pub prize:u32,pub open:bool,pub ticket:bool,/** of the last pot: what nobody called and went back */pub returned:u32}
include!("poker_tale.rs");
// Legacy six usable seats around tables 13–16. Anchor a hand radially
// in front of its chair until their production hand markers are supplied.
include!("poker_felt.rs");
include!("uth_table.rs");

include!("felt41f.rs");
fn cell(k:usize,n:usize)->Option<Point>{
 // Splits, corners, streets and lines come after the numbers, each at its own place on the felt.
 match n{
    resort_games::single::SPOT_COUNT=>EU_CELLS.get(k).copied().or_else(||resort_games::inside::SINGLE.get(k-EU_CELLS.len()).map(|b|b.at)),
    resort_games::roulette::SPOT_COUNT=>US_CELLS.get(k).copied().or_else(||resort_games::inside::DOUBLE.get(k-US_CELLS.len()).map(|b|b.at)),
    _=>None
 }
}
fn ease(t:f32)->f32{let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
fn blend(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
fn anchor(n:usize)->(f32,f32,f32){if n==37{(0.4091,0.2561,0.918)}else{(0.4105,0.257,0.9185)}}
// From the call to the stop (SPIN_MS), seven turns (+/- half), the last 2.4 s
// off the nickel race. The new T01 zero points to guest -Y, across from the 07/08 origin.
pub fn rolling(index:usize,n:usize,ms:u64)->[f32;3]{
 let (rail,pocket,z)=anchor(n);
 let whole=resort_games::roulette::SPIN_MS;
 let t=ms.min(whole) as f32/whole as f32;
 let secs=whole as f32/1000.;
 let d=(t*secs-(secs-2.4)).max(0.)/2.4;
 let target=index as f32/n as f32;
 let turns=7.+if target>0.5{target-1.}else{target};
 let a=TAU*turns*(t*(1.78-0.78*t));
 let bump=(d*13.).sin().abs()*(1.-d);
 let r=blend(rail-0.012,pocket,ease(d))+0.017*bump;
 let dir=if n==37{-1.}else{1.};
 [hub(n)+dir*r*a.sin(),dir*r*a.cos(),blend(0.967,z,ease(d))+0.017*bump]
}
#[derive(Clone,Copy)]
struct Arrival{card:u8,when:u32,flip:bool,/** the how manieth card of this guest: it keeps its name when his hands are split */id:u8}
const SLIDE:u32=245;
/// Before the first card of a hand the blackjack dealer closes the bets with a wave: the deal's own milliseconds.
pub(crate) const BEFORE:u32=440;
/// So long he takes to draw a pair apart before the next card comes, in the same milliseconds; and when his hand lies on the card and when it lets go
/// again, by the clock on the wall.
pub(crate) const PAIR:u32=520;
/// From one card of the same guest to the next, when several come one after the other: the same hand has to fetch both.
pub(crate) const AGAIN:u32=470;
const APART:(f32,f32)=(400.,900.);
/// Where hand `j` (1 is played first) of `n` lies: so far to the guest's right of his place. They are played from his right to his left, as the
/// dealer goes round the table, and all of them keep the middle.
fn lane(j:usize,n:usize)->f32{((n.max(1)-1) as f32*0.5-(j.max(1)-1) as f32)*[0.,0.,0.124,0.120,0.104][n.min(4)]}
/// The bets of split hands stand closer together, between the two side bets.
fn bet_lane(j:usize,n:usize)->f32{((n.max(1)-1) as f32*0.5-(j.max(1)-1) as f32)*0.045}
/// Where card `i` of a hand lies on the first one: to the right, and up toward the dealer. The more hands, the steeper, so that none lies on its neighbour.
fn fan(i:usize,n:usize)->(f32,f32){let i=i as f32;match n{0|1=>(0.027*i,0.012*i),2=>((0.024*i).min(0.054),0.014*i),_=>((0.014*i).min(if n==3{0.050}else{0.034}),0.017*i)}}
#[derive(Default)]
struct Deal{
 strokes:DealerStrokes,
 /// When a pair was split, which row plays its upper card, and where every hand lay before that: its row, and with which of its cards it begins now.
 pair_at:Option<u32>,pair:usize,was:Vec<(usize,usize)>,
 /// The next card's name, and a name for every hand's own bet.
 next:u8,bets:Vec<u8>,
 station:&'static str,phase:Option<State>,rows:Vec<Vec<Arrival>>,start:u32,span:u32,
 /// Everybody at a blackjack table plays (bj_company.rs): so many guests, the how manieth the player is, when each card of the opening leaves the shoe.
 seats:usize,rank:usize,slots:Vec<u32>,
 /// The cards of the others, from when to when the dealer is with each of them, when the opening lies there, and whether the question about insurance is answered, since when.
 mates:Vec<Vec<Arrival>>,turns:Vec<Option<(u32,u32)>>,ready:u32,answer:Option<(bool,u32)>,
 /// The high limit room, and the player's chair.
 seat:(bool,u8),
}
include!("bj_strokes.rs");
impl Deal{
 fn active(&self,t:u32)->bool{t.wrapping_sub(self.start)<self.span}
 /// The next picture begins a new hand.
 fn fresh(&self,v:&Public)->bool{self.station!=v.id||self.rows.is_empty()||matches!((self.phase,v.state),(Some(State::Result{..}),s) if Some(s)!=self.phase)}
 fn sync(&mut self,v:&Public,rows:&[CardRow],t:u32){
    let fresh=self.fresh(v);let many=v.single&&!self.slots.is_empty();let slots=if fresh&&many{self.slots.clone()}else{vec![]};

    // Observe the same public card transition for throws and arm motion.
    // A split transfers the existing second card into the other hand FIRST.
    // If a second copy of that card comes out of the shoe it is still a draw.
    if fresh||!v.single||self.pair_at.is_some_and(|b|t.wrapping_sub(b)>=PAIR){
       self.pair_at=None;
    }
    // The card on top stays with the hand in play, at his right; the one under it makes the hand to its left. All others keep what they have.
    if v.single&&!fresh&&self.rows.len()>=2&&rows.len()==self.rows.len()+1{
       let has=|mine:&[Arrival],now:&CardRow|mine.len()<=now.cards.len()&&mine.iter().zip(&now.cards).all(|(a,&c)|a.card==c);
       let pair=(1..self.rows.len()).find(|&j|self.rows[j].len()==2&&rows[j].cards.first()==Some(&self.rows[j][1].card)
          &&rows[j+1].cards.first()==Some(&self.rows[j][0].card)&&(1..j).all(|k|has(&self.rows[k],&rows[k]))&&(j+1..self.rows.len()).all(|k|has(&self.rows[k],&rows[k+1])));
       if let Some(j)=pair{
          let under=self.rows[j].remove(0);
          self.was=(0..=self.rows.len()).map(|k|if k<j{(k,0)}else if k==j{(j,1)}else{(k-1,0)}).collect();
          self.rows.insert(j+1,vec![under]);let new=self.bets.iter().max().map_or(1,|b|b+1);self.bets.resize(self.rows.len()-1,1);self.bets.insert(j+1,new);
          self.pair_at=Some(t);self.pair=j;
       }
    }
    let split=self.pair_at==Some(t);
    self.note_stroke(v,rows,fresh,t);
    if fresh{self.rows.clear();self.span=0;self.next=0;self.bets.clear();}
    self.station=v.id;self.phase=Some(v.state);
    self.rows.resize_with(rows.len(),Vec::new);
    while self.bets.len()<rows.len(){let n=self.bets.len() as u8;self.bets.push(n)}self.bets.truncate(rows.len());
    let mut last=None;let gone=(sweep_own(self.seat.0,self.seat.1) as f64/STEP) as u32;let (mut wait,mut tail)=(0u32,0u32);
    for (j,r) in rows.iter().enumerate(){
       let lane=&mut self.rows[j];lane.truncate(r.cards.len());
       for (i,&c) in r.cards.iter().enumerate(){
           if lane.get(i).is_some_and(|a|a.card==c){continue}
           let flip=lane.get(i).is_some_and(|a|a.card==0&&c!=0);
           // Opening deal alternates player, dealer up, player, dealer down.
           let order=if fresh&&many{i*(self.seats+1)+if j==0{self.seats}else{self.rank}}else if fresh&&v.single{if j==0&&i>=2{i+2}else{2*i+usize::from(j==0)}}else if fresh&&r.label=="Banker"{2*i+1}
                else if fresh&&r.label=="Player"{2*i}else{last.map_or(0,|o|o+1)};
           last=Some(order.max(last.unwrap_or(0)));
           let delay=if fresh&&many{BEFORE+slot_in(&slots,order)}else if v.single{(if fresh{BEFORE}else if split{PAIR}else{180})+(if fresh{300}else{AGAIN})*order as u32+wait}else{70+135*order as u32};
           let id=if j==0{i as u8}else if let Some(a)=lane.get(i){a.id}else{self.next+=1;self.next-1};
           let item=Arrival{card:c,when:t.wrapping_add(delay),flip,id};
           if i<lane.len(){lane[i]=item}else{lane.push(item)}
           tail=wait;if v.single&&!fresh&&j>0&&rows.len()>2&&i+1==r.cards.len()&&out21(&r.cards){wait+=gone;if v.state==State::Playing{tail=wait}}
       }
    }
    if let Some(k)=last{
       let duration=if fresh&&many{BEFORE+self.slot(k)+SLIDE}else if v.single{(if fresh{BEFORE}else if split{PAIR}else{180})+(if fresh{300}else{AGAIN})*k as u32+SLIDE+tail}else{70+135*k as u32+SLIDE};
       self.span=duration.max(self.span.saturating_sub(t.wrapping_sub(self.start)));
       self.start=t;
    }
 }
}
// Chair references run left to right. The agent's seat markers run right to left.
// Each entry is player hand followed by the wager circle, already rotated by 180°.
fn blackjack_anchors(salon:bool,chair:u8)->(Point,Point){
 let i=if (1..=5).contains(&chair){(chair-1)as usize}else{2};
 let sign=if i<2{-1.}else{1.};
 let (x,y,u,v)=match (salon,i.min(4-i)){
    (false,0)=>(0.6681,-0.0546,0.8279,-0.0956),
    (false,1)=>(0.4233,-0.1742,0.5244,-0.3045),
    (false,_)=>(0.,-0.22,0.,-0.385),
    (true,0)=>(0.8213,0.2619,0.9327,0.1403),
    (true,1)=>(0.4909,-0.0472,0.5505,-0.201),
    (true,_)=>(0.,-0.162,0.,-0.327),
 };
 ((x*sign,y),(u*sign,v))
}



#[cfg(test)] fn deck_ready()->bool{true}
// The game exposes a card as (suit << 4) | rank, not a texture index.
// A hidden or invalid value always selects the sealed blue back.
fn card_index(c:u8,sideways:bool)->u8{
 let (s,r)=(cards::suit(c),cards::rank(c));
 if s>3||r==0||r>13{return 52}
 s*13+(r-1)+if sideways{64}else{0}
}
fn card_crop(n:u8)->Option<(f32,f32,f32,f32)>{
 match n{
    0..=52=>Some(((n%16)as f32*128.+2.,(n/16)as f32*180.+2.,124.,176.)),
    64..=116=>{let k=n-64;Some(((k%11)as f32*180.+2.,(k/11)as f32*128.+722.,176.,124.))},
    _=>None
 }
}
impl Board{
 fn bj_face(&mut self,x:f32,y:f32,wide:f32,c:u8,sideways:bool,active:bool,turn:f32,have:bool){
    if self.real{return}
    let tex=card_index(c,sideways);
    let (w,h)=if sideways{(wide*1.29,wide)}else{(wide,wide*1.29)};
    // Flip about the card's long edge, retaining its height all the way through.
    let w=w*turn;
    if w<1.8{self.line(x,y-h*0.5,x,y+h*0.5,1.6,WARM);return}
    if !have{
       self.facelet(x,y,w.min(wide),if tex==52{0}else{c},active);
       return
    }
    let (l,top)=(x-w*0.5,y-h*0.5);
    self.boxx(l+1.3,top+2.7,w+0.9,h+1.3,2.5f32.min(w*0.25),0x01080E7A);
    self.boxx(l-0.7,top-0.5,w+1.4,h+1.7,2.5f32.min(w*0.25),if active{GOLD}else{0x442B1AC0});
    self.items.push(Item::Tile(8,tex,l,top,w,h,0.,1.));
 }
 // Keep the original wager in place until the gather actually begins.
 // Extra chips travel from the dealer. A push returns the original stack alone.
 fn pay_chips(&mut self,at:Point,pot:Point,stake:u32,returned:u32,ms:u32){
    if self.real{return}
    let (x,y)=at;
    if ms>=850{return}
    if returned==0{
       let k=ease((ms as f32-170.)/475.);
       if k<1.{self.chips(blend(x,pot.0,k),blend(y,pot.1,k),stake,12.5*(1.-0.78*k))}
    }else{
       let k=ease((ms as f32-330.)/385.);
       if k<1.{
          let h=12.5*(1.-k);
          let yy=y+k*25.;
          self.chips(x,yy,stake,h);
          if returned>stake{
             let a=ease(ms as f32/325.);
             self.chips(blend(pot.0,x+29.,a),blend(pot.1,yy,a),returned-stake,h*(0.5+0.5*a))
          }
       }
    }
 }
 fn bj_bet(&mut self,spot:Point,amount:u32,offer:bool,active:bool,offset:f32){
    // real chips say it themselves
    if amount==0||self.real{return}
    if let Some((x,y))=felt(spot.0,spot.1,0.91){
       let x=x+offset;
       if offer||active{self.ring(x,y,17.,1.4,if offer{GOLD}else{ICE})}
       if !offer&&!self.real{self.chips(x,y,amount,12.5)}
       // Leave the lower controls unobstructed from the corner chairs.
       let (x,row)=if offer{(x,y-9.)}else if y>659.{(x+49.,y-9.)}else{(x,y+19.)};
       self.boxx(x-26.,row,52.,18.,4.,0x082124EC);
       self.mid(x,row+0.4,13.,if offer{GOLD}else{WARM},&cash(amount),48.);
    }
 }
}

#[cfg(test)] mod card_faces{
 use super::*;
 fn view()->Public{Public{single:true,placed:vec![],face:Face::None,title:"Blackjack",id:"09",
      state:State::Playing,age:0,limit:(10,500),bet:10,paid:0,stake:30,chip:10,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}}
 fn textures(b:&Board)->Vec<u8>{b.items.iter().filter_map(|it|if let Item::Tile(8,n,..)=it{Some(*n)}else{None}).collect()}
 #[test]fn all_faces_and_crop_bounds(){
   for s in 0..4{for r in 1..=13{for side in [true,false]{
      let n=card_index(cards::card(r,s),side);
      assert_eq!(n,s*13+r-1+if side{64}else{0});
      let (x,y,w,h)=card_crop(n).unwrap();
      assert!(x>=2.&&y>=2.&&x+w<2048.&&y+h<2048.);
      assert_eq!(w>h,side)
   }}}
   for n in [0,14,16,63,64,255]{assert_eq!(card_index(n,true),52)}
   assert!(card_crop(53).is_none()&&card_crop(117).is_none())
 }
 #[test]fn split_wagers_double_and_hole(){
    let v=view();
    let mut b=Board::new();
    let mut rows=[CardRow::new("Dealer",&[5,0]),CardRow::new("Hand 1",&[8,3,29]).with_bet(20),
        CardRow::new("Playing",&[24,2,4]).with_bet(10)];
    b.hands(&v,&rows,0);
    b.items.clear();b.hands(&v,&rows,2500);
    assert_eq!(textures(&b),[4,52,7,2,89,20,1,3]);
    for val in [cash(10),cash(20)]{assert!(b.items.iter().any(|it|matches!(it,Item::Label(_,_,_,_,_,_,s,_) if *s==val)))}
    assert!(b.items.iter().any(|it|matches!(it,Item::Tile(8,89,_,_,w,h,..) if w>h)));
    rows[0].cards[1]=6;
    b.items.clear();b.hands(&v,&rows,2600);assert_eq!(textures(&b)[1],52);
    b.items.clear();b.hands(&v,&rows,3200);assert_eq!(textures(&b)[1],5);
 }
 #[test]fn fallback_and_non_blackjack_keep_vector_draws(){
    let mut b=Board::new();
    b.bj_face(200.,180.,52.,0,false,false,1.,false);
    assert!(textures(&b).is_empty()&&!b.items.is_empty());
    let mut v=view();v.single=false;v.id="13";
    let rows=[CardRow::new("Your hand",&[7,8])];
    b.hands(&v,&rows,0);b.items.clear();b.hands(&v,&rows,3600);
    assert!(textures(&b).is_empty()&&!b.items.is_empty())
 }
 #[test]fn betting_has_preview_but_no_cards(){
    let mut b=Board::new();let mut v=view();v.state=State::Betting;
    b.hands(&v,&[],0);
    assert!(textures(&b).is_empty());
    assert!(b.items.iter().any(|it|matches!(it,Item::Label(_,_,_,_,_,_,s,_) if *s==cash(10))))
 }
}


#[cfg(test)] mod pair_slide{
 use super::*;
 use DealerStroke::*;
 fn setup(id:&'static str)->Public{
    Public{single:true,placed:vec![],face:Face::None,title:"Blackjack",id,state:State::Playing,
        age:0,limit:(10,500),bet:10,paid:0,stake:20,chip:10,result:String::new(),
        cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}
 }
 fn visible(b:&Board,n:u8)->(f32,f32,f32){
    b.items.iter().find_map(|a|if let Item::Tile(8,id,x,y,w,h,..)=*a{
       (id==n).then_some((x+0.5*w,y+0.5*h,w))
    }else{None}).unwrap()
 }
 fn paints(b:&Board)->usize{b.items.iter().filter(|a|matches!(a,Item::Tile(8,..))).count()}
 #[test]fn aces_land_before_hole_turn_all_four_rulesets(){
    for site in ["09","T02","T04","T05"]{
       let mut v=setup(site);
       let mut d=Deal::default();
       let now=u32::MAX-248;
       let at=|ms:u32|now.wrapping_add(ms);
       let mut rows=vec![CardRow::new("Dealer",&[6,0]),CardRow::new("Your hand",&[1,17])];
       d.sync(&v,&rows,now.wrapping_sub(2000));
       let orig=[d.rows[1][0].when,d.rows[1][1].when];
       v.state=State::Revealing{until:3000};
       // the ace on top stays with the first hand, the one under it makes the second
       rows[1].cards=vec![17,10];
       rows.push(CardRow::new("Hand 2",&[1,9]));
       d.sync(&v,&rows,now);
       assert_eq!(d.strokes[0],Some((Give(2),now)));
       for j in 1..3{
           assert_eq!(d.rows[j][0].when,orig[2-j]);
           assert_eq!(d.rows[j][1].when,at(if j==1{PAIR}else{PAIR+AGAIN}));
       }
       let end=PAIR+AGAIN+SLIDE;
       assert!(d.active(at(end-1)));
       assert!(!d.active(at(end)));
       d.sync(&v,&rows,at(end-1));
       assert_eq!(d.strokes[0],Some((Give(2),now)));
       assert_eq!(d.rows[0][1].card,0);
       assert!(d.pair_at.is_none());
       rows[0].cards[1]=7;
       d.sync(&v,&rows,at(end));
       assert!(d.rows[0][1].flip);
       assert_eq!(d.strokes,[Some((Turn,at(end))),Some((Give(2),now))]);
       assert_eq!(d.rows[0][1].when,at(end+180));
    }
 }
 #[test]fn cards_slide_once_without_shoe_replay_or_advance_jump(){
    let v=setup("09");
    let mut b=Board::new();
    let mut rows=vec![CardRow::new("Dealer",&[6,0]),CardRow::new("Your hand",&[8,24])];
    b.hands(&v,&rows,0);b.items.clear();b.hands(&v,&rows,1600);
    let before=(visible(&b,7),visible(&b,20));
    rows[1].cards=vec![24,4];
    rows.push(CardRow::new("Hand 2",&[8]));
    b.items.clear();b.hands(&v,&rows,1700);
    let left=visible(&b,7);let right=visible(&b,20);
    assert_eq!((left,right),before);
    assert_eq!(b.deal.strokes[0],Some((Give(1),1700)));
    b.items.clear();b.hands(&v,&rows,1700+PAIR/2);
    let mid=(visible(&b,7),visible(&b,20));
    assert_eq!(paints(&b),4);
    b.items.clear();b.hands(&v,&rows,1700+PAIR-1);
    assert_eq!(paints(&b),4);
    let end_=1700+PAIR+SLIDE;b.items.clear();b.hands(&v,&rows,end_);
    let end=(visible(&b,7),visible(&b,20));
    assert!(end.0.0<mid.0.0&&mid.0.0<left.0);
    assert!(end.1.0>mid.1.0&&mid.1.0>right.0);
    assert_eq!(paints(&b),5);
    assert!(!b.deal.active(end_));
    rows[2].cards.push(11);
    b.items.clear();b.hands(&v,&rows,2700);
    assert_eq!(end.1,visible(&b,20));
    assert_eq!(b.deal.strokes[0],Some((Give(1),2700)));
    assert_eq!(b.deal.rows[2][1].when,2880);
    assert!(b.deal.pair_at.is_none());
 }
 #[test]fn identical_cards_are_not_deduplicated_or_replayed(){
    let mut d=Deal::default();let mut v=setup("09");
    let mut r=vec![CardRow::new("Dealer",&[4,0]),CardRow::new("Your hand",&[9,9])];
    d.sync(&v,&r,0);
    let when=d.rows[1][1].when;
    r.push(CardRow::new("Hand 2",&[9]));
    d.sync(&v,&r,1500);d.sync(&v,&r,1530);
    assert_eq!(d.rows[1][0].when,when);
    assert_eq!(d.rows[1][1].when,1500+PAIR);
    assert_eq!(d.pair_at,Some(1500));
    assert_eq!(d.strokes[0],Some((Give(1),1500)));
    v.id="T04";d.sync(&v,&r,1560);
    assert!(d.pair_at.is_none());assert_eq!(d.strokes[0],Some((Opening,1560)));
 }
}

fn lane_shift(j:usize,n:usize)->f32{((n.max(1)-1) as f32*0.5-(j.max(1)-1) as f32)*(364./n.max(1) as f32)}
fn dealer_row(y:f32,mark:Option<Point>,hand:Option<Point>)->f32{
    // Keep the dealer above both 24px hand labels and the player's tallest card.
    if let (Some((_,wy)),Some((_,hy)))=(mark,hand){
       y.min(hy.min(wy-56.*0.645-20.)-108.)
    }else{y}
}


#[test]fn paid_chips_only_draw_from_a_public_settlement(){
 let mut b=Board::new();
 for (paid,want) in [(0,vec!["20"]),(20,vec!["20"]),(40,vec!["20","20"]),(50,vec!["20","30"])]{
   b.items.clear();
   b.pay_chips((412.,617.),(520.,335.),20,paid,320);
   let labels:Vec<_>=b.items.iter().filter_map(|a|if let Item::Label(_,_,_,_,_,_,text,_)=a{Some(text.as_str())}else{None}).collect();
   assert_eq!(labels,want);
   b.items.clear();b.pay_chips((412.,617.),(520.,335.),20,paid,850);
   assert!(b.items.is_empty())
 }
}
pub struct Board{pub items:Vec<Item>,station:&'static str,deal:Deal,pub(crate) real:bool,pub(crate) half:bool,/** the dealer plays a written scene here: nothing of it is painted */pub(crate) shows:bool,/** what the dealer says while he works */pub(crate) says:Option<String>,/** Hold'em: the end of the hand lies open on the felt */known:bool,/** the hands lie open while the board still grows: so many cards of it */pub(crate) open:Option<usize>,pub(crate) seat:u8,/** the other guests in this hand of blackjack (bj_company.rs), when the bet of each was laid, and whether the table is busy with them */pub(crate) mates:Vec<Seat21>,pub(crate) laid:std::cell::RefCell<[Option<u32>;7]>,pub(crate) held:bool,/** the player is in a hurry: the dealer works faster until the player's turn; how far the table's clock is behind (or ahead of) the one on the wall */pub(crate) quick:bool,pub(crate) lag:u32,/** when the others were last asked what they do; since when a hand is over, and how far its end was heard */pub(crate) told:std::cell::Cell<u32>,/** the others whose arms can be led (one bit a chair): their chips come and go with their hands; whose bet and whose win were told already, and what they do besides taps and waves */pub(crate) able:u8,pub(crate) laid_by:std::cell::Cell<u8>,pub(crate) drawn:std::cell::Cell<u8>,pub(crate) deeds:std::cell::RefCell<Vec<(u8,Did,(f32,f32))>>,/** the dealer has let go of the last of the player's own money */pub(crate) paid:std::cell::Cell<bool>,/** when it was last listened for a hand on its way off the felt (the deal's clock) */pub(crate) swept_at:std::cell::Cell<f64>,pub(crate) ended:std::cell::Cell<Option<(u32,f32)>>,pub(crate) old:std::cell::RefCell<Old>,/** the bets of which table are open or closed since when, and whether he has seen the other before */pub(crate) signal:std::cell::RefCell<(&'static str,bool,u32,bool)>,/** the question about insurance in this hand: he is asked, he has answered at, and where the dealer's right hand was then */pub(crate) asked:std::cell::Cell<(bool,Option<u32>,Option<Hand>)>,/** the dealer looks at his second card, or takes a lost insurance */pub(crate) looks:std::cell::Cell<bool>,/** what his hands did a moment ago */pub(crate) calm:std::cell::RefCell<Calm>,/** the lines in the corner of the screen, the lowest first */pub rows:Vec<crate::screen::Row>,/** the other buttons and what they do */pads:Vec<(String,String)>,/** what the hands on the felt count */counts:Vec<(String,String)>}
impl Board{
 fn rect(&mut self,x:f32,y:f32,w:f32,h:f32,c:u32){self.items.push(Item::Rect(x,y,w,h,c))}
 fn line(&mut self,x:f32,y:f32,u:f32,v:f32,w:f32,c:u32){self.items.push(Item::Line(x,y,u,v,w,c))}
 fn poly(&mut self,p:&[(f32,f32)],c:u32){self.items.push(Item::Poly(p.iter().flat_map(|&(x,y)|[x,y]).collect(),c))}
 fn circle(&mut self,x:f32,y:f32,r:f32,c:u32){
    self.items.push(Item::Poly((0..24).flat_map(|i|{let (s,d)=(i as f32*TAU/24.).sin_cos();[x+s*r,y+d*r]}).collect(),c))
 }
 fn boxx(&mut self,x:f32,y:f32,w:f32,h:f32,k:f32,c:u32){
    let r=x+w;let b=y+h; self.poly(&[(x+k,y),(r-k,y),(r,y+k),(r,b-k),(r-k,b),(x+k,b),(x,b-k),(x,y+k)],c)
 }
 fn tx(&mut self,x:f32,y:f32,z:f32,c:u32,align:i32,font:i32,t:&str,m:f32){
    if !t.is_empty(){self.items.push(Item::Label(x,y,z,c,align,font,t.to_string(),m))}
 }
 fn mid(&mut self,x:f32,y:f32,z:f32,c:u32,t:&str,m:f32){self.tx(x,y,z,c,1,0,t,m)}
 fn frame(&mut self,v:&Public,d:u32,a:u32){
    self.boxx(0.,0.,1024.,800.,26.,0x100F16FF);self.boxx(4.,4.,1016.,792.,24.,GOLD);
    self.boxx(7.,7.,1010.,786.,22.,INK);self.boxx(13.,13.,998.,774.,18.,0x915F35FF);
    self.boxx(15.,15.,994.,770.,17.,mix(INK,d,0.26));
    for i in 0..24{let f=i as f32/24.;self.rect(34.,18.+f*115.,956.,5.,mix(INK,d,(f*3.14159).sin()*0.76))}
    for side in [-1.,1.]{
        let x=512.+side*358.;
        for i in 0..7{let k=(i as f32-3.)*0.19;let r=54.-(i as f32-3.).abs()*6.;self.line(x+side*k.cos()*8.,83.+k.sin()*8.,x+side*k.cos()*r,83.+k.sin()*r,2.,GOLD)}
        self.circle(x,83.,4.,a);self.line(512.+side*308.,83.,x-side*11.,83.,1.,GOLD);
        self.line(512.+side*100.,38.,512.+side*155.,38.,1.,0xAB794DFF)
    }
    self.mid(512.,27.,16.,GOLD,"L E G E N D A R Y",174.);
    self.tx(512.,49.,53.,WARM,1,5,v.title.trim_end_matches(" High Limit"),582.);
    self.tx(49.,29.,16.,MUTED,0,3,v.id,180.);
    self.tx(973.,29.,15.,MUTED,2,3,if v.title.contains("High Limit")||v.id.starts_with('T'){"HIGH LIMIT"}else{""},215.);
    for y in [126.,712.]{self.line(43.,y,981.,y,1.3,GOLD)}
 }
 fn footer(&mut self,l:&str,cta:&str,r:&str,c:u32){
    self.mid(207.,737.,20.,MUTED,l,302.);self.boxx(358.,721.,308.,57.,13.,c);
    self.mid(512.,732.,25.,INK,cta,287.);self.mid(818.,737.,20.,WARM,r,290.)
 }
 fn meters(&mut self,v:&Public,p:&Panel,a:u32){
    let total=label(&p.footer).split("   Bet").next().unwrap_or("").trim_start_matches("Cash ");
    let paid=if matches!(v.state,State::Revealing{..}|State::Playing){"—".to_string()}else{cash(v.paid)};
    let amount=cash(if matches!(v.state,State::Revealing{..}|State::Playing){v.stake}else{v.bet});
    for (i,(x,n,m)) in [(193.,"C A S H",total),(512.,"B E T",amount.as_str()),(831.,"P A I D",paid.as_str())].into_iter().enumerate(){
        self.mid(x,630.,15.,GOLD,n,251.);self.mid(x,650.,35.,if i==2&&v.paid>0{a}else{WHITE},m,270.);
        if i<2{self.line(x+159.,633.,x+159.,687.,1.,0x755943FF)}
    }
 }
 fn reels(&mut self,v:&Public,p:&Panel,t:u32){
    let Face::Reels{art,cells,wins,age,step,free}=v.face else{return};
    let (dark,bright)=THEMES[art as usize];
    self.frame(v,dark,bright);
    let cols=if art<4{3}else{5};
    let lines=if cols==3{5}else{20};
    let ms=age.unwrap_or_default();
    let spinning=age.is_some()&&ms<step*cols as u64;
    let w=870./cols as f32;
    let h=127.;let x=77.;let y=183.;
    let alert=label(&p.message);
    let headline=if alert.starts_with("Not ")||alert.starts_with("Bet must"){alert.to_owned()}
        else if let Some(left)=free{format!("FREE SPINS     × 2       /       {} LEFT",left)}
        else if spinning{"GOOD LUCK".to_string()}
        else if age.is_some()&&v.paid>0{format!("P A I D      {}",cash(v.paid))}
        else if age.is_some(){"TRY ANOTHER SPIN".to_string()}
        else{format!("{} LINES     /     {} – {} PER SPIN",lines,cash(v.limit.0),cash(v.limit.1))};
    self.mid(512.,134.,23.,bright,&headline,822.);
    self.boxx(x-12.,y-12.,894.,405.,10.,0x896439FF);
    self.boxx(x-10.,y-10.,890.,401.,9.,WARM);self.boxx(x-7.,y-7.,884.,395.,6.,INK);
    for c in 0..cols{
        let u=x+c as f32*w;
        let moving=spinning&&ms<step*(c as u64+1);
        self.rect(u+1.,y,w-2.,3.*h,mix(INK,dark,if c%2==0{0.46}else{0.21}));
        for row in 0..3{
            let top=y+row as f32*h;
            if row!=0{self.line(u+5.,top,u+w-5.,top,1.,0xFFDF9224)}
            if !spinning && (wins[row]>>c)&1==1{
                let f=(t as f32*0.008).sin()*0.25+0.72;
                self.boxx(u+3.,top+2.,w-6.,h-4.,9.,mix(dark,GOLD,f));
                self.boxx(u+6.,top+5.,w-12.,h-10.,7.,mix(dark,bright,0.20));
            }
        }
        let remain=(step*(1+c as u64)).saturating_sub(ms) as f32;
        let distance=if moving{if remain>=130.{(remain-65.)/55.}else{remain*remain/14300.}}else{0.};
        let sy=distance.fract();
        for row in 0..4{
            let source=row+distance.floor()as usize;
            let symbol=if age.is_none(){if cols==5{[[2,8,5,6,3],[7,3,0,4,9],[4,6,2,7,1]][row%3][c]}else{[[3,5,1],[5,6,4],[1,2,7]][row%3][c]}}
                else if source<3{cells[source][c]}
                else{((source*7+c*3+art as usize)%(if cols==3{8}else{11}))as u8};
            let top=(row as f32-sy)*h;
            let (a,b)=((0f32).max(-top),h.min(h*3.-top));
            if b<=a+0.1{continue}
            let tw=if cols==3{240.}else{160.};
            let dw=h*tw/148.;
            self.items.push(Item::Tile(art,symbol,u+(w-dw)/2.,y+top+a,dw,b-a,a/h,b/h))
        }
        for n in 0..6{let d=n as f32*3.;let shade=(72-n*10)as u32;self.rect(u,y+d,w,3.,shade);self.rect(u,y+378.-d,w,3.,shade)}
        if c>0{self.line(u,y,u,y+h*3.,1.25,0xCFBB8370)}
    }
    for (x,sign) in [(45.,1.),(979.,-1.)]{self.poly(&[(x,364.),(x+sign*13.,374.),(x,384.)],GOLD)}
    let tip=if cols==3{"5 PAYLINES    ·    MATCH ACROSS THREE REELS"}else{"20 PAYLINES    ·    3+ SCATTERS TRIGGER 10 FREE SPINS"};
    self.mid(512.,586.,18.,WARM,tip,915.);
    self.meters(v,p,bright);
    if matches!(v.state,State::Playing|State::Revealing{..}){self.footer("","SPINNING","",GOLD)}
    else{self.footer("‹    Change bet    ›","A     S P I N","B    Leave",bright)}
 }
 pub fn teller(&mut self,w:&crate::cashier::Window,pocket:u64,chips:u64,b:&crate::Bar){
    use crate::cashier::{AMOUNTS,SERVICES,price};
    let money=|n:u64|String::from_utf8_lossy(&price(n)).trim_end_matches(char::from(0)).to_string();
    let title=if w.phase==2{"Review exchange"}else if w.phase==3{if w.paid{"Receipt"}else{"Cashier"}}else if w.buying{"Buy value chips"}else{"Cashier"};
    self.boxx(2.,3.,1020.,609.,24.,0x030A0FEA);
    self.boxx(8.,7.,1008.,596.,20.,0xB69968FF);
    self.boxx(10.,9.,1004.,592.,19.,0x08191FFF);
    self.boxx(16.,15.,992.,580.,15.,0x112629FF);
    self.boxx(17.,16.,990.,578.,14.,0x071718FF);
    // Fluted crest and champagne inlay, matching the fan on the counter.
    for j in -6..=6{
        let a=j as f32*0.203;let r=39.5-f32::abs(j as f32)*1.4;
        self.line(89.+a.sin()*5.,99.-a.cos()*5.,89.+a.sin()*r,99.-a.cos()*r,if j%2==0{3.}else{1.5},GOLD)
    }
    self.line(67.,104.,111.,104.,2.,GOLD);self.line(75.,109.,103.,109.,1.4,GOLD);
    self.tx(155.,43.,17.,GOLD,0,0,"L E G E N D A R Y",300.);
    self.tx(154.,62.,46.,WHITE,0,5,title,650.);
    self.tx(960.,50.,18.,GOLD,2,0,&b.title.to_string_lossy().replace("   /   ","    "),260.);
    self.tx(960.,83.,17.,MUTED,2,0,"Open 24 hours",220.);
    self.line(54.,137.,970.,137.,1.3,0xA3865FFF);
    self.line(411.,162.,411.,492.,1.2,0x586057FF);
    for (i,(n,amt,col)) in [("CASH",Some(pocket),WHITE),("VALUE CHIPS",Some(chips),GOLD),("SLOT TICKETS",w.statement.vouchers,ICE)].into_iter().enumerate(){
        let y=174.+111.*i as f32;
        self.tx(66.,y,17.,MUTED,0,0,n,317.);
        self.tx(65.,y+23.,37.,col,0,0,&amt.map(&money).unwrap_or_else(||"Unavailable".to_owned()),314.);
        if i!=2{self.line(66.,y+85.,366.,y+85.,1.,0x2F4748FF)}
    }
    if w.phase==1{
        let selected=if w.buying{w.option}else{w.page};
        for i in 0..5{
            let y=164.+67.*i as f32;
            let on=selected==i;let col=if on{INK}else{WHITE};
            if on{
                self.boxx(444.,y,524.,59.,9.,0xF7DBA4FF);
                self.line(458.,y+2.,954.,y+2.,1.2,WHITE);
            }else if i>0&&selected+1!=i {self.line(460.,y-4.,955.,y-4.,1.,0x254042FF)}
            let text=if w.buying{money(AMOUNTS[i])}else{SERVICES[i].to_owned()};
            self.tx(477.,y+12.,26.,col,0,0,&text,395.);
            if w.buying && AMOUNTS[i]>pocket{
                self.tx(939.,y+17.,17.,if on{INK}else{MUTED},2,3,"Insufficient cash",190.)
            }else if i<4||w.buying{
                let c=if on{INK}else{0xB89D6DFF};
                self.line(932.,y+23.,939.,y+30.,2.,c);self.line(939.,y+30.,932.,y+37.,2.,c)
            }
        }
    }else{
        let line=b.line.to_string_lossy();
        self.tx(457.,186.,18.,GOLD,0,0,if w.phase==2{"CONFIRM TRANSACTION"}else{"TRANSACTION STATUS"},484.);
        if w.phase==2{
            let amount=if w.option<5{AMOUNTS[w.option]}else{w.amount.unwrap_or(chips/100*100)};
            let (pay,receive)=match w.option{0..=4=>("cash","value chips"),5=>("chips","cash"),6=>("chips","in checking"),_=>("tickets","cash")};
            self.tx(457.,232.,25.,WHITE,0,0,&format!("Give {} in {}",money(amount),pay),492.);
            self.tx(457.,279.,31.,ICE,0,0,&format!("Receive {} {}",money(amount),receive),492.);
            if w.option==6||w.option==7||w.option==5{
                let available=if w.option==7{w.statement.vouchers.unwrap_or(0)}else{chips};
                self.tx(457.,342.,19.,MUTED,0,0,&format!("{} remains in {}",money(available.saturating_sub(amount)),pay),495.)
            }
            self.boxx(458.,398.,485.,60.,8.,GOLD);
            self.mid(700.,413.,23.,INK,"A    Confirm exchange",445.);
        }else{
            self.tx(457.,241.,32.,if w.paid{ICE}else{WARM},0,5,&line,488.);
            if w.paid{if let Some(n)=w.amount.or_else(||AMOUNTS.get(w.option).copied()){self.tx(457.,302.,39.,WHITE,0,0,&money(n),478.)}}
            self.tx(457.,410.,21.,MUTED,0,0,"A    Done",445.)
        }
    }
    self.line(54.,521.,970.,521.,1.3,0x987849FF);
    if w.phase==1 {self.tx(65.,544.,21.,MUTED,0,0,"Left stick or D-pad to choose",540.)}
    for (x,k,n,c) in [(695.,"A",if w.phase==2{"Confirm"}else if w.phase==3{"Done"}else{"Select"},ICE),
                       (860.,"B",if w.phase==2{"Cancel"}else if w.buying&&w.phase==1{"Back"}else{"Exit"},0xFFB49BFF)]{
        self.circle(x,558.,16.,c);self.mid(x,545.,20.,INK,k,21.);self.tx(x+28.,545.,21.,WHITE,0,0,n,115.)
    }
 }
 fn suit(&mut self,c:u8,x:f32,y:f32,r:f32,col:u32){
    let s=cards::suit(c);
    if s==2{
        self.poly(&[(x,y-r),(x+r*0.75,y),(x,y+r),(x-r*0.75,y)],col)
    }else if s==1||s==0{
        let side=if s==1{1.}else{-1.};
        for a in [-1.,1.]{self.circle(x+r*a*0.38,y-r*0.27*side,0.47*r,col)}
        self.poly(&[(x-0.755*r,y+0.01*side*r),(x,y+0.91*side*r),(x+0.755*r,y+0.01*side*r),(x,y-0.37*r*side)],col);
    }else{
        self.circle(x,y-0.47*r,r*0.43,col);
        for a in [-1.,1.]{self.circle(x+a*r*0.47,y+0.09*r,r*0.415,col)}
    }
    if s==0||s==3{self.poly(&[(x,y-0.26*r),(x+0.32*r,y+0.86*r),(x-0.32*r,y+0.86*r)],col)}
 }
 fn card(&mut self,x:f32,y:f32,w:f32,c:u8,active:bool){
    let h=w*1.395;
    self.boxx(x-2.,y+4.,w+4.,h+4.,w*0.065,0x00000079);
    if active{self.boxx(x-5.,y-5.,w+10.,h+10.,0.08*w,GOLD)}
    self.boxx(x,y,w,h,w*0.06,0xFFFCF2FF);
    if c==0{
        self.boxx(x+w*0.04,y+w*0.04,w*0.92,h-w*0.08,w*0.04,0x781E38FF);
        self.boxx(x+w*0.11,y+w*0.11,w*0.78,h-w*0.22,w*0.13,GOLD);
        self.boxx(x+w*0.13,y+w*0.13,w*0.74,h-w*0.26,w*0.12,0x671C30FF);
        self.tx(x+w*0.5,y+h*0.34,w*0.37,WARM,1,5,"L",w*0.51);return
    }
    let col=if matches!(cards::suit(c),1|2){0xBC1836FF}else{0x111827FF};
    let rank=std::str::from_utf8(cards::rank_text(c)).unwrap_or("?");
    self.mid(x+w*0.187,y+w*0.021,w*0.251,col,rank,w*0.30);
    self.suit(c,x+w*0.5,y+h*0.5,w*0.289,col);
    self.mid(x+w*0.81,y+h-w*0.31,w*0.241,col,rank,w*0.30)
 }
 /// Video poker is played on the machine's own glass (solid_glass.rs). In the corner stand the keys and the money, as at the slots.
 fn poker(&mut self,v:&Public,p:&Panel){
    use crate::screen::{Btn,Row};
    let Face::Poker(hand,held,_)=v.face else{return};
    let playing=v.state==State::Playing;let result=matches!(v.state,State::Result{..});
    let verb=if !playing{"Deal"}else if v.cursor>=5{"Draw"}else if held[v.cursor]{"Release"}else{"Hold"};
    let mut keys=Row::buttons().does(Btn::A,verb).does(Btn::LeftRight,if playing{"Choose"}else{"Bet"});
    if !playing{keys=keys.does(Btn::B,"Leave")}else if v.cursor<5{keys=keys.does(Btn::Y,"Draw")}
    let more=Row::buttons().does(Btn::Lt,"Hold to look closer");
    let mut money=Row::money().pair("Bet",&cash(if playing||result{v.stake}else{v.bet}));
    if result&&v.paid>0{money=money.pair("Paid",&cash(v.paid))}
    let total=label(&p.footer).split("   Bet").next().unwrap_or("").trim_start_matches("Cash ").trim();if !total.is_empty(){money=money.pair("Cash",total)}
    let alert=label(&p.message);let mut news=Row::news();if alert.starts_with("Not enough"){news=news.said(alert,false)}
    // without the real things the cards stand here in words
    let mut list=Row::choices();if !self.real&&v.stake>0{for (i,&c) in hand.iter().enumerate(){let mut w=LogLine::new();resort_games::poker::write_cards(&[c],&mut w);list=list.choice(label(&w),held[i]||playing&&v.cursor==i)}}
    self.rows.extend([keys,more,money,list,news].into_iter().filter(|r|!r.is_empty()));
 }
 fn die(&mut self,x:f32,y:f32,n:u8){
    if self.shows{return}
    self.big_die(x,y,n)
 }
 fn big_die(&mut self,x:f32,y:f32,n:u8){
    self.boxx(x-24.,y-24.,48.,48.,6.,WHITE);
    self.boxx(x-22.,y-22.,44.,44.,5.,0xB61939FF);
    for row in -1i8..=1{for col in -1i8..=1{
        if (row==0&&col==0&&n%2==1)||(col==row&&col!=0&&n>=2)||(col==-row&&col!=0&&n>=4)||(row==0&&col!=0&&n==6){
            self.circle(x+col as f32*13.,y+row as f32*13.,3.5,WHITE)
        }
    }}
 }

 fn ring(&mut self,x:f32,y:f32,r:f32,k:f32,c:u32){
    let point=|j:usize|{let (s,d)=(j as f32*TAU/28.).sin_cos();(x+s*r,y+d*r)};
    let mut a=point(0);
    for j in 1..=28{let b=point(j);self.line(a.0,a.1,b.0,b.1,k,c);a=b}
 }
 fn chips(&mut self,x:f32,y:f32,value:u32,r:f32){
    if self.shows{return}
    let main=match value{0..=4=>WHITE,5..=24=>0xC63743FF,25..=99=>0x13866CFF,100..=499=>0x14182AFF,500..=999=>0x784389FF,_=>0xDF9340FF};
    let edge=if value<5{0x368DAFFF}else{WHITE};
    self.circle(x+1.,y+3.,r+1.,0x040914AB);
    let top=y-((value/5).min(4)as f32);
    self.circle(x,y,r+0.3,mix(main,INK,0.53));
    self.circle(x,top,r+0.65,INK);self.circle(x,top,r,main);
    for i in 0..7{
       let (a,b)=(i as f32*TAU/7.).sin_cos();
       self.line(x+a*r*0.72,top+b*r*0.72,x+a*r*0.97,top+b*r*0.97,r*0.23,edge)
    }
    self.circle(x,top,r*0.69,GOLD);self.circle(x,top,r*0.60,INK);
    self.mid(x,top-r*0.40,r*0.65,WARM,&value.to_string(),r*1.09)
 }
 fn roulette(&mut self,ring:&[u8],pos:Option<usize>,v:&Public,t:u32){
    let selecting=v.state==State::Betting;
    let single=ring.len()==37;
    let n=v.placed.len();
    let win=pos.map(|i|ring[i]);
    let winning=|k:usize|{
       let mask=if single{resort_games::single::mask(k as u8)}else{resort_games::roulette::mask(k as u8)};
       win.is_some_and(|n|mask&(1<<n)!=0)
    };
    let core=if single{49}else{51};
    let winner=win.map(|k|match k{0=>12,37=>13,_=>core-37+k as usize});
    let pulse=(t%1680)as f32*TAU/1680.;
    for (k,&amount) in v.placed.iter().enumerate(){
        let aim=selecting&&v.cursor==k;
        let landed=!selecting&&winner==Some(k);
        if !aim&&!landed&&amount==0{continue}
        if let Some((x,y))=cell(k,n).and_then(|(a,b)|felt(a,b,0.926)){
           if aim||landed{
               // a fine warm ring where the next chip goes, no more
               let c=if landed{GOLD}else{AIM};
               let r=if k>=core||!single&&k==14{11.}else{14.5}+0.8*pulse.sin();
               self.ring(x,y,r,3.2,0x04060A78);
               self.ring(x,y,r,1.5,c);
               // Every number an inside bet covers lights up, on the layout and on the racetrack.
               if k>=12{
                  let cover=if single{resort_games::single::mask(k as u8)}else{resort_games::roulette::mask(k as u8)};
                  for (j,&number) in ring.iter().enumerate().filter(|(_,&a)|cover&(1<<a)!=0){
                      if k>=core||!single&&k==14{
                          let at=match number{0=>12,37=>13,m=>core-37+m as usize};
                          if let Some((a,b))=cell(at,n).and_then(|(a,b)|felt(a,b,0.926)){self.ring(a,b,12.,1.2,c&!255|0xB0)}
                      }
                      if single{let (a,b)=TRACK[j];if let Some((a,b))=felt(a,b,0.926){self.ring(a,b,10.,1.2,c&!255|0xB0)}}
                  }
               }
           }
           // real chips lie there when their models are in
           if amount>0&&!self.real&&(win.is_none()||selecting||winning(k)){
              self.chips(x,y+3.,amount,10.3)
           }
        }
    }
    // One ball. It rests in the last pocket while bets go down, runs once the wheel is called, and a short
    // streak behind it keeps the eye from seeing two of them.
    // With real wheels on the tables their own plugin has the ball.
    if crate::news::wheels_turn(){return}
    let rest=resort_games::roulette::SPIN_MS;
    let ball=v.ball.or_else(||Some(rolling(pos.unwrap_or(0),ring.len(),rest)));
    if v.ball.is_some(){
       for (k,q) in v.trail.iter().enumerate().rev(){
          if let Some((x,y))=q.and_then(|[a,b,c]|felt(a,b,c)){
             self.circle(x,y,5.4-0.6*k as f32,[0xFFFFF66E,0xFFFFF650,0xFFFFF636,0xFFFFF61E][k]);
          }
       }
    }
    if let Some((x,y))=ball.and_then(|[a,b,c]|felt(a,b,c)){
        self.circle(x+1.,y+2.,6.2,0x080716BF);
        self.circle(x,y,5.8,0xE9CFA1FF);self.circle(x-1.,y-1.4,4.,WHITE);
    }
 }
 /// The other buttons and what they do, for the lines in the corner.
 fn keys(&mut self,items:&[(&str,String)]){self.pads.extend(items.iter().map(|(k,t)|(k.to_string(),t.clone())))}
 fn facelet(&mut self,x:f32,y:f32,w:f32,c:u8,active:bool){
    if self.shows{return}
    // Foreshortened face and shadow. Index remains upright for seated readability.
    let h=w*1.18;
    self.boxx(x-0.52*w,y-0.48*h,w+3.,h+3.,4.,0x00000085);
    if active{self.boxx(x-w*0.5-2.,y-h*0.5-2.,w+4.,h+4.,4.,GOLD)}
    self.boxx(x-w*0.5,y-h*0.5,w,h,3.,0xFFF9E9FF);
    if w<9.{return}
    if c==0{
        self.boxx(x-w*0.452,y-h*0.455,w*0.904,h*0.91,2.,0x6F112DFF);
        self.boxx(x-w*0.39,y-h*0.39,w*0.78,h*0.78,1.,GOLD);
        self.boxx(x-w*0.366,y-h*0.366,w*0.732,h*0.732,1.,0x78193DFF);
        self.tx(x,y-w*0.29,w*0.44,WARM,1,5,"L",w*0.56);return
    }
    let ink=if matches!(cards::suit(c),1|2){0xAB1130FF}else{0x0A131FFF};
    let rank=std::str::from_utf8(cards::rank_text(c)).unwrap_or("?");
    self.mid(x-w*0.25,y-h*0.51,w*0.41,ink,rank,w*0.43);
    self.suit(c,x+w*0.11,y+h*0.118,w*0.31,ink);
 }
 fn hands(&mut self,v:&Public,rows:&[CardRow],t:u32){
    #[cfg(test)]let poker_chair=3;
    #[cfg(not(test))]let poker_chair=crate::adapter::viewer_seat().unwrap_or(3);
    if v.id=="16"{self.ultimate(v,rows,t,poker_chair);return}
    if v.pot.is_some(){self.live_holdem(v,rows,t,poker_chair);return}

    // the chair of whoever plays this table's game, also where one of the house's guests does (demo.rs)
    let chair=self.seat;
    let (hand,wager)=blackjack_anchors(v.id.starts_with('T'),chair);
    let baccarat=baccarat(v.id);
    if baccarat{self.fabric(v,chair,t)}
    if v.state==State::Betting {
        self.deal=Deal::default();self.held=false;
        if v.single{self.bj_bet(wager,v.bet,true,false,0.)}
        return
    }
    let salon=v.id.starts_with('T');let begins=v.single&&self.deal.fresh(v);if begins{self.deal.table(salon,chair,&self.mates)}
    self.deal.sync(v,rows,t);
    if begins{self.deal.serve(chair,&self.mates,t)}
    if v.single{let sides=if salon{0.}else{asides([v.prog[0],v.prog[3]],[v.prog[1],v.prog[4]]).1};let mates=std::mem::take(&mut self.mates);self.deal.crew(v,chair,&mates,sides,t);self.mates=mates;self.held=self.company_holds(v,rows,salon,chair,t)}
    if baccarat{self.bac_cards(rows,t);return}
    let shoe=felt(0.505,0.318,0.942).unwrap_or((722.,268.));
    let moving=self.deal.active(t);
    for (j,r) in rows.iter().enumerate(){
        if r.cards.is_empty(){continue}
        let split=v.single&&rows.len()>2&&j>0;
        let (u,vv)=match r.label{
           "Dealer"=>(0.04,0.262),
           "Board"=>(0.,0.),
           "Banker"=>(0.39,0.045),
           "Player"=>(-0.39,0.045),
           _ if split=>hand,
           _ if v.single=>hand,
           _=>(0.,-0.34)
        };
        let (x,y)=felt(u,vv,0.906).unwrap_or((512.+u*285.,423.-vv*310.));
        let width:f32=if split{49.}else if r.label=="Board"{45.}else{56.};
        let stride=(width+3.).min((if split{84.}else{276.})/(r.cards.len().saturating_sub(1).max(1)as f32));
        let x=if split{x+lane_shift(j,rows.len()-1)}else{x};
        let y=if v.single{
            let pos=felt(wager.0,wager.1,0.91);
            if j==0{dealer_row(y,pos,felt(hand.0,hand.1,0.906))}
            else{pos.map_or(y,|(_,by)|y.min(by-width*0.645-20.))}
        }else{y};
        let active=r.label=="Playing";
        for i in 0..self.deal.rows[j].len(){
            let event=self.deal.rows[j][i];
            let age=t.wrapping_sub(event.when)as i32;
            if age<0&&!event.flip{continue}
            let a=ease(age as f32/SLIDE as f32);
            let slots=if split{r.cards.len().max(2)}else{r.cards.len()};
            let u=x+(i as f32-(slots-1)as f32*0.5)*stride;
            if v.single{

                // For the first 180 ms, slide the two already exposed cards
                // along the felt. The first new pitch leaves the shoe at 180.
                if split&&i==0{
                    if let Some(began)=self.deal.pair_at{
                        let k=ease(t.wrapping_sub(began) as f32/PAIR as f32);
                        let (x0,y0)=felt(hand.0,hand.1,0.906)
                            .unwrap_or((512.+hand.0*285.,423.-hand.1*310.));
                        let y0=felt(wager.0,wager.1,0.91)
                            .map_or(y0,|(_,by)|y0.min(by-56.*0.645-20.));
                        let x0=x0+if j==1{29.5}else{-29.5};
                        self.bj_face(blend(x0,u,k),blend(y0,y,k),blend(56.,width,k),
                            event.card,false,active,1.,deck_ready());
                        continue
                    }
                }
                let side=j>0&&i==2&&v.chip>0&&v.chip.checked_mul(2)==Some(r.bet);
                if event.flip{
                    let visible=if a<0.5{0}else{event.card};
                    self.bj_face(u,y,width,visible,false,active,(a*2.-1.).abs(),deck_ready())
                }else{
                    self.bj_face(blend(shoe.0,u,a),blend(shoe.1,y,a)-50.*a*(1.-a),
                        width*(0.74+0.26*a),event.card,side,active,1.,deck_ready())
                }
                continue
            }
            if event.flip{
                let w=(a*2.-1.).abs()*width;
                if w>4.{self.facelet(u,y,w,if a<0.5{0}else{event.card},active)}
            }else{
                self.facelet(blend(shoe.0,u,a),blend(shoe.1,y,a)-50.*a*(1.-a),width*(0.74+0.26*a),event.card,active);
            }
        }
        if moving||r.label=="Board"{continue}
        // what a hand counts stands with the money in the corner; nothing lies beside the cards
        // with three hands and more only the one in play is counted for him
        if v.single&&!r.cards.contains(&0)&&(rows.len()<=3||active||r.label=="Dealer"){
            let count=resort_games::blackjack::count(&r.cards);
            let name=if r.label=="Dealer"{"Dealer"}else{r.label};
            self.counts.push((name.to_string(),format!("{}{}",if count.soft&&count.total<21{"soft "}else{""},count.total)));
        }
    }
    if v.single&&v.stake>0{
       let split=rows.len()>2;
       for (i,r) in rows.iter().skip(1).enumerate(){
          // One physical wager per hand. Never duplicate the entire split stake.
          let spot=wager;
          let amount=if !split&&r.bet==0{v.stake}else{r.bet};
          let offset=if split{lane_shift(i+1,rows.len()-1)}else{0.};
          if matches!(v.state,State::Result{..}){
             let elapsed=match self.deal.strokes[0]{
                Some((DealerStroke::Gather,when))=>t.wrapping_sub(when),_=>1000
             };
             if let (Some((x,y)),Some(&returned))=(felt(wager.0,wager.1,0.91),v.placed.get(i)){
                 let pot=felt(0.,0.35,0.925).unwrap_or((512.,260.));
                 self.pay_chips((x+offset,y),pot,amount,returned,elapsed)
             }
          }else{
             self.bj_bet(spot,amount,false,r.label=="Playing",offset)
          }
       }
    }
 }

 fn table(&mut self,v:&Public,p:&Panel,t:u32){
    self.held=false;
    // the new champion: nothing stands in the picture but one line and the way on
    if v.id=="F1"&&crate::final41::moment()==2{
        use crate::screen::{Btn,Row};self.rows=vec![Row::buttons().does(Btn::A,"Continue"),Row::news().said("Legendary Champion",true).said("$20,000 and the bracelet",true)];return
    }
    let betting=v.state==State::Betting;
    let reveal=matches!(v.state,State::Revealing{..});
    let result=matches!(v.state,State::Result{..});
    let wheel=matches!(v.face,Face::Wheel(..));
    let mut action=String::new();
    let mut hint=String::new();
    let mut wait=reveal;
    let mut info=String::new();
    let mut total=format!("Bet   {}",cash(if betting{v.bet}else{v.stake}));
    let bal=label(&p.footer).trim_start_matches("Cash ").split("   Bet").next().unwrap_or("");
    if self.station!=v.id{self.station=v.id;self.deal=Deal::default()}
    if !matches!(v.face,Face::Hands(_)){self.deal=Deal::default()}
    match &v.face{
        Face::Wheel(ring,pos)=>{
            self.roulette(ring,*pos,v,t);
            let n=v.placed.len();
            if betting{
                if v.cursor==n{
                    action=format!("Change chip   {}",cash(v.chip));hint="Up to the felt".into();
                }else if v.cursor>n{
                    action="Spin".into();hint="Up to the felt".into();
                    if v.bet==0{action="Pick a bet first".into();wait=true;}
                }else{
                    let amount=if ring.len()==38&&v.cursor<12&&v.placed[v.cursor]==0{v.chip.max(10)}else{v.chip};
                    let desc=p.cursor.map(|i|label(&p.rows[i])).unwrap_or("");
                    let name=desc.split("  ").next().unwrap_or("");
                    action=format!("{}    +{}",name,cash(amount));
                    let odds=desc.split("(pays ").nth(1).and_then(|s|s.split(')').next()).unwrap_or("");
                    let stake=v.placed[v.cursor];
                    info=if stake>0{format!("{} on {}     ·     Pays {}",cash(stake),name,odds)}
                       else{format!("{}     ·     Pays {}",name,odds)};
                }
            }else if reveal{action="No more bets".into();hint="Wheel in play".into()}
        },
        Face::Dice(roll,point)=>{
            info=if reveal{String::new()}else{point.map_or("Come out".to_string(),|k|format!("Point   {}",k))};
            self.fabric(v,7,t);
            if !reveal&&!self.shows{self.on_point(*point)}
            // the real dice are small: what they say stands large under the headline
            if self.shows&&self.says.is_some(){if let Some(d)=roll{self.big_die(482.,86.,d.a);self.big_die(542.,86.,d.b)}}
            if reveal||roll.is_some(){
                let d=roll.unwrap_or(Roll::new(1+(v.age/75%6)as u8,6-(v.age/110%6)as u8));
                let k=if reveal{ease(v.age as f32/2000.)}else{1.};
                let hop=(v.age as f32*0.012).sin().abs()*(1.-k)*0.22;
                for (i,n) in [d.a,d.b].into_iter().enumerate(){
                   // Seat 7 throws to the -X wing. Both simulated dice stay inside the bed.
                   let side=if i==0{-1.}else{1.};
                   let xx=blend(-0.52,0.90,k)+side*(0.047+k*0.056);
                   let yy=blend(-0.493,side*0.076,k);
                   if let Some((x,y))=felt(xx,yy,0.7206+hop){self.die(x,y,n)}
                }
                if reveal{action="Dice out".into()}
            }
        },
        Face::Hands(rows)=>self.hands(v,rows,t),
        _=>{}
    }
    let sides=v.single&&v.prog[2]>0;
    if v.state==State::Playing||betting&&!wheel{
        if v.single&&betting{
            action=format!("Deal   {}",cash(v.bet+v.prog[0]+v.prog[3]));
            hint="Adjust bet".into();
            info=format!("Table limits   {} – {}",cash(v.limit.0),cash(v.limit.1));
            // with the meters: what lies left and right of the ring has its buttons in the row above
            if sides{hint=if v.prog[0]+v.prog[3]>0{format!("Bet   {}",cash(v.bet))}else{"Side bets left and right".into()};
                info=if v.prog[0]>0{format!("Mega   {}     ·     Three 7's of diamonds take it all",cash(v.prog[2]))}else if v.prog[3]>0{"Flush 5   ·   Straight 10   ·   Three of a kind 20   ·   Straight flush 30 to 1".into()}else{info}}
        }else if let Some(i)=p.cursor{
            let s=label(&p.rows[i]);
            action=s.split("  (pays").next().unwrap_or("").to_string();
            if s.starts_with("Chip  < "){action=format!("Change chip   {}",cash(v.chip))}
            if let Some((_,odds))=s.split_once("(pays "){hint=format!("Pays {}",odds.split(')').next().unwrap_or(""))}
            else if betting{hint=format!("Chip   {}",cash(v.chip))}
            else if p.n_rows>1{
                let next=if i+1<p.n_rows{Some(i+1)}else if !p.more_below&&!p.more_above{Some(0)}else{None};
                hint=next.map(|q|format!("{}    ›",label(&p.rows[q]))).unwrap_or_else(||"More choices    ›".into());
            }else{hint="Your turn".into()}
            if let Some(ref pot)=v.pot{
                if pot.tour.is_some()&&betting{}else if s.starts_with("Buy in") {
                    action=if pot.stack==0&&v.bet==0{format!("Buy in   {}",cash(pot.min.max(v.chip)))}else{format!("Top up   {}",cash(v.chip))};
                }
            }
        }else{action="Waiting for action".into();wait=true}
    }
    // an ace: the question, and what it is worth
    if v.single&&v.state==State::Playing&&v.prog[8]>0{info=if v.prog[8]>1{"You have blackjack     ·     Even money pays 1 to 1 now, playing on 3 to 2".into()}else{"The dealer shows an ace     ·     Insurance pays 2 to 1".into()}}
    // what the side bets have brought is said as soon as the dealer has settled them
    if sides&&!betting&&!result&&v.prog[5]>0&&v.prog[1]+v.prog[4]>0{
        let mut l=vec![];if v.prog[1]>0{l.push(format!("Legendary 7's pays   {}",cash(v.prog[1])))}if v.prog[4]>0{l.push(format!("Triple Legend pays   {}",cash(v.prog[4]-v.prog[3])))}info=l.join("     ·     ");
    }
    if reveal&&action.is_empty(){action=if v.single{"Dealer plays"}else{"Dealing"}.into()}
    if result{
       action=if v.single{format!("Deal   {}",cash(v.chip))}else{"Next round".into()};
       hint=format!("Paid   {}",cash(v.paid));
       info=v.result.clone();
       if v.single{
          let delta=v.paid.abs_diff(v.stake);
          if delta!=0{
             info=format!("{}   {}{}",info,if v.paid>v.stake{"+"}else{"−"},cash(delta))
          }
       }
    }
    if let Some(ref pot)=v.pot{
        let say=|n:u32|if pot.tour.is_some(){crate::final41::big(n)}else{cash(n)};
        if !betting {total=format!("Pot   {}",say(pot.total))}
        if result{hint=format!("Stack   {}",say(pot.stack))}
        else if !betting{info=format!("Your stack   {}     ·     In play   {}",say(pot.stack),say(pot.live))}
        else if pot.stack>0{info=format!("Your stack   {}",say(pot.stack))}
        if let Some(c)=&pot.tour{
            let left=c.places.iter().filter(|p|**p==0).count();
            if c.hand==0{total="The Final Table".into()}else if betting||result{total=format!("Hand {}",c.hand)}
            if betting{
                wait=false;hint.clear();
                if c.open{action="Next hand".into();info=format!("Your stack   {}     ·     Blinds   {} / {}     ·     {left} left",say(pot.stack),say(c.blinds.0),say(c.blinds.1))}
                else{action=if c.ticket{"Shuffle up and deal".into()}else{"Take your seat   $5,000".into()};info=if c.ticket{"Your first seat is on the house     ·     First prize   $20,000 and the bracelet".into()}else{"6 players     ·     $20,000, $7,000, $3,000     ·     The winner wears the bracelet".into()}}
            }else if result{action=if !c.over{"Next hand"}else if c.places[0]==1{"You are the champion"}else{"The tournament is over"}.into();if c.over{hint.clear()}}
        }
        if let Some(name)=pot.turn{action=format!("{} to act",name);wait=true}
    }
    let alert=label(&p.message);
    if !alert.is_empty()&&!result&&!reveal{
       info=if alert.contains("Not enough cash"){"Not enough chips".to_string()}else{alert.to_string()}
    }
    if self.deal.active(t){action="Dealing".into();hint.clear();info.clear();wait=true}
    // the others at the table play and are paid as well
    else if v.single&&self.held{if result{action="Dealer settles the table".into()}else{action="Other players".into();hint.clear();info.clear()}wait=true}
    // his buttons wait while the dealer settles the side bets, and while he looks under the ace
    else if v.single&&(v.state==State::Playing||reveal)&&self.looks.get(){action="Dealer looks".into();hint.clear();info.clear();wait=true}
    else if sides&&v.state==State::Playing&&v.prog[0]+v.prog[3]>0&&v.prog[5]==0{action="Side bets".into();hint.clear();info.clear();wait=true}
    if v.id=="16" && v.placed.len()==9{
        let stage=v.placed[4];
        if betting{
            if v.cursor==0{action=format!("Ante + Blind   {} each",cash(v.chip))}
            if v.cursor==2{action=if v.prog[0]>0{"Progressive is on".into()}else{"Progressive   $5".into()};hint="Your two cards and the flop".into();info=format!("Jackpot   {}     ·     Royal flush takes it all",cash(v.prog[2]))}
            if v.cursor==4&&v.bet>0{action=format!("Deal   {}",cash(v.bet))}
            if v.cursor==0||v.cursor==1{hint="Blind matches Ante".into()}
        }else if !result && (v.age<action_delay(stage)||reveal){
            action=match stage{
                1 if v.age<2025=>"Dealing",
                1=>"Your hand",
                2=>"Flop",
                3 if v.age<1100=>"Turn",
                3=>"River",
                7 if v.age<700=>"Fold",
                _ if v.age>=dealer_time(stage)=>"Dealer reveals",
                _ if v.age<700=>"Play",
                4 if v.age<1500=>"Flop",
                4 if v.age<2300=>"Turn",
                5 if v.age<1500=>"Turn",
                _=>"River",
            }.into();
            hint.clear();info.clear();wait=true
        }
    }
    if v.pot.is_some()&&v.placed.len()==5&&v.placed[0]>0&&!betting&&!result{
        action=match v.placed[0]{3400=>"Dealing",3000=>"Flop",_=>match &v.face{
            Face::Hands(r) if r.first().is_some_and(|b|b.cards.len()==4)=>"Turn",_=>"River"}}.into();
        hint.clear();wait=true
    }
    // the dealer has the word while his hands are at work
    if self.shows{if let Some(s)=self.says.take(){
       if result{let delta=v.paid.abs_diff(v.stake);info=if delta==0||v.pot.is_some(){v.result.clone()}else{format!("{}     {}{}",v.result,if v.paid>v.stake{"+"}else{"−"},cash(delta))}}
       else if !betting&&v.pot.is_none(){info.clear()}
       action=s;hint="A     Faster".into();wait=true;
       // how a hand of poker ends is not said before the cards show it
       if result&&v.pot.is_some()&&!self.known{info.clear();if let Some(p)=v.pot.as_ref(){let n:u32=p.won.iter().sum::<u32>()-p.tour.as_ref().map_or(0,|c|c.returned);total=format!("Pot   {}",if p.tour.is_some(){crate::final41::big(n)}else{cash(n)})}}
       if result&&v.id=="16"&&!self.known{info.clear()}
       if let Some(l)=self.open.and_then(|n|crate::final41::chances(v,n)){info=l}
    }}
    let can_switch=betting&&!sides||v.state==State::Playing&&p.n_rows>1||result&&v.single&&!sides;
    let out=v.id=="F1"&&crate::final41::leaving();
    let leave=if out{"Stay after all"}else if wait{""}else if betting&&!v.single&&v.bet>0{"Clear bets"}else if betting||result{"Leave"}else if v.id=="F1"&&v.state==State::Playing{"Leave after this hand"}else{""};
    if betting&&v.pot.is_none(){
       let go=if wheel{"Spin"}else if matches!(v.face,Face::Dice(..)){"Roll"}else{"Deal"};
       let mut row=vec![("LB",String::new()),("RB",format!("Chip {}",cash(v.chip)))];
       if v.bet>0&&!v.single{row.push(("X","Take back".into()));}
       if sides{let on=|name:&str,sum:u32|if sum>0{format!("{name}   {}",cash(sum))}else{name.to_string()};row.insert(0,(">",on("Legendary 7's",v.prog[0])));row.insert(0,("<",on("Triple Legend",v.prog[3])))}
       if v.go==2||v.single{row.push(("Y",go.into()));}else if v.go==1{row.push(("Y","Same bets".into()));}
       self.keys(&row);
    }else if self.real&&(v.single||v.id=="F1")&&v.state==State::Playing&&!wait{self.keys(&[("LT","Hold to look closer".into())])}
    // What he has to know stands in small lines in the lower right corner, as at the machines, and nothing lies over the table (the owner,
    // 24 Dec 2026: "the ui is terrible. It actually looks pretty good on the slots, its smaller and cleaner, looks like it belongs in the game").
    let under=match v.pot.as_ref().and_then(|p|p.tour.as_ref()){Some(c)=>format!("Blinds   {} / {}",crate::final41::big(c.blinds.0),crate::final41::big(c.blinds.1)),None=>format!("Chips   {}",bal)};
    let won=result&&v.paid>v.stake;let tidy=|s:&str|s.split_whitespace().collect::<Vec<_>>().join(" ");let split=|s:&str|{let mut w=s.splitn(2,"   ");(w.next().unwrap_or("").trim().to_string(),w.next().unwrap_or("").trim().to_string())};
    let list=if !wait&&!wheel&&!matches!(v.face,Face::Dice(..))&&(v.state==State::Playing||betting&&!v.single){self.words(p)}else{None};
    use crate::screen::{Btn,Row};
    let mut keys=Row::buttons();
    if let Some(l)=hint.strip_prefix("A     "){keys=keys.does(Btn::A,l)}else if !wait{keys=keys.does(Btn::A,&tidy(&action))}
    if !wait{
       if wheel||matches!(v.face,Face::Dice(..)){if betting{keys=keys.does(Btn::Cross,"Move")}}
       else if can_switch{keys=keys.does(Btn::LeftRight,if v.single&&(betting||result){"Bet"}else{"Choose"})}
    }
    if !leave.is_empty(){keys=keys.does(Btn::B,leave)}
    let mut more=Row::buttons();let pads=std::mem::take(&mut self.pads);let mut i=0;
    while i<pads.len(){let (k,t)=&pads[i];
       if k=="LB"&&pads.get(i+1).is_some_and(|q|q.0=="RB"){more=more.both(Btn::Lb,Btn::Rb,&pads[i+1].1);i+=2;continue}
       // what the first button does already is not said twice
       let k=match k.as_str(){"X"=>Btn::X,"Y"=>Btn::Y,"LT"=>Btn::Lt,"<"=>Btn::Left,">"=>Btn::Right,"A"=>Btn::A,_=>Btn::Lb};if !(k==Btn::Y&&action.starts_with(t.as_str())){more=more.does(k,&tidy(t))}i+=1}
    let mut money=Row::money();
    for (name,n) in std::mem::take(&mut self.counts){money=money.pair(&name,&n)}
    for s in [&total,&under]{let (n,m)=split(s);if !n.is_empty()&&m!="$0"{money=money.pair(&n,&m)}}
    if result&&!v.single{if let Some((n,m))=hint.split_once("   "){if n=="Paid"||n=="Stack"{money=money.pair(n,m.trim())}}}
    let info=info.split("     ").map(|w|w.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|w|!w.is_empty()).collect::<Vec<_>>().join("  ");
    let aside=match hint.as_str(){"Adjust bet"|"Side bets left and right"|"Your turn"|"Wheel in play"|"Up to the felt"=>"",h if h.contains('›')||["A     ","Chip","Bet ","Paid","Stack"].iter().any(|w|h.starts_with(w))=>"",h=>h};
    let mut news=Row::news();
    if !info.is_empty(){news=news.said(&info,won)}
    /* "1-3 (4), the point is 4": then the crew's "4" beside it is one too many */if wait&&!action.is_empty()&&!matches!(action.as_str(),"Waiting for action"|"Dealing"|"Side bets"|"Dealer looks"|"Dice out"){if !(info.contains("point is")&&info.ends_with(&tidy(&action))){news=news.aside(&tidy(&action))}}else if !aside.is_empty()&&!wait{news=news.aside(&tidy(aside))}
    self.rows.clear();self.rows.extend([keys,more,money].into_iter().chain(list).chain([news]).filter(|r|!r.is_empty()));
 }
 /// The choices of this moment beside each other, the chosen one bright; nothing when there are too many for a line.
 fn words(&self,p:&Panel)->Option<crate::screen::Row>{
    if !(2..=7).contains(&p.n_rows)||p.more_below||p.more_above{return None}
    let all:Vec<String>=(0..p.n_rows).map(|i|label(&p.rows[i]).split("  (").next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    if all.iter().any(|w|w.is_empty()||w.starts_with("Chip"))||all.iter().map(|w|w.chars().count()+2).sum::<usize>()>74{return None}
    Some(all.iter().enumerate().fold(crate::screen::Row::choices(),|r,(i,w)|r.choice(w,p.cursor==Some(i))))
 }
 pub fn new()->Self{Self{items:Vec::with_capacity(184),station:"",deal:Deal::default(),real:false,half:false,shows:false,says:None,known:true,open:None,seat:3,mates:vec![],laid:Default::default(),held:false,quick:false,lag:0,told:Default::default(),able:0,laid_by:Default::default(),drawn:Default::default(),deeds:Default::default(),paid:Default::default(),swept_at:Default::default(),ended:Default::default(),old:Default::default(),signal:Default::default(),asked:Default::default(),looks:Default::default(),calm:Default::default(),rows:vec![],pads:vec![],counts:vec![]}}
 /// The deal's own clock: half speed at blackjack, so hands can follow it (PACE).
 pub(crate) fn clock(&self,t:u32)->u32{if self.half{(t as u64*PACE.1/PACE.0) as u32}else{t}}
 pub(crate) fn fine_(&self,t:f64)->f64{if self.half{t*PACE.1 as f64/PACE.0 as f64}else{t}}
 /// The same clock with its fractions: hands and cards move by it.
 pub(crate) fn fine(&self,t:u32)->f64{if self.half{t as f64*PACE.1 as f64/PACE.0 as f64}else{t as f64}}
 /// A card is on its way, by the clock on the wall.
 #[cfg(test)]pub(crate) fn busy(&self,t:u32)->bool{self.deal.active(self.clock(t))}
 pub fn build(&mut self,v:&Public,p:&Panel,t:u32){
    self.items.clear();self.rows.clear();self.pads.clear();self.counts.clear();
    match v.face{Face::Reels{..}=>self.reels(v,p,t),Face::Poker(..)=>self.poker(v,p),_=>self.table(v,p,t)}
 }
}
include!("table_sound.rs");
include!("voice.rs");
include!("solid.rs");
include!("solid_arms.rs");
include!("solid_tune.rs");
include!("solid_moves.rs");
include!("solid_play.rs");
include!("bj_company.rs");
include!("solid_wheel.rs");
include!("solid_puppet.rs");
include!("solid_clear.rs");
include!("solid_doll.rs");
include!("solid_puppet_tests.rs");
include!("solid_wheel_tests.rs");
include!("moves_baccarat.rs");
include!("solid_show.rs");
include!("bac_company.rs");
include!("solid_guest.rs");
include!("solid_glass.rs");
/// The tables with a wheel whose dealer works with his own hands.
pub fn wheel(id:&str)->bool{matches!(id,"07"|"08"|"T01")}
/// Every model the tables use, so all of them can be in memory before the first hand.
/// The tables whose hand is the player's alone against the dealer.
pub fn blackjack(id:&str)->bool{matches!(id,"05"|"06"|"09"|"10"|"11"|"12"|"T02"|"T04"|"T05")}
pub fn every_key()->&'static [u64]{
 static ALL:std::sync::OnceLock<Vec<u64>>=std::sync::OnceLock::new();
 ALL.get_or_init(||CARDS.iter().chain(CHIPS.iter().flatten()).chain(SINGLES.iter()).chain(std::iter::once(&DEALER)).chain(NUMBERS.iter()).chain(BEADS.iter()).copied().collect())
}
#[cfg(not(test))]
include!("stage.rs");

#[cfg(test)]
mod display_tests{
 use super::*;
 use resort_games::table::{Nav,neighbor};
 #[test]fn zeroes_and_columns_match_real_layout(){
    use resort_games::{inside,roulette,single};
    let (us,eu)=(roulette::SPOT_COUNT,single::SPOT_COUNT);
    assert_eq!((us,eu),(161,157));
    let spot=|n:usize,name:&str|{let l=if n==us{&roulette::SPOTS[..]}else{&single::SPOTS[..]};
        l.iter().position(|s|s.label==name.as_bytes()).unwrap_or_else(||panic!("no {name}"))};
    let walk=|n:usize,from:&str,way:Nav,path:&[&str]|{let mut i=spot(n,from);
        for &p in path{let j=neighbor(i,n,way);assert_eq!(j,spot(n,p),"{n}: {from} {way:?} -> {p}");i=j}};
    // Half a number at a time, the edge between two numbers before the next number.
    walk(us,"17",Nav::Right,&["Split 17-20","20","Split 20-23","23"]);
    walk(us,"17",Nav::Up,&["Split 17-18","18"]);
    walk(us,"17",Nav::Down,&["Split 16-17","16","Street 16-17-18","2nd 12"]);
    walk(us,"Split 17-20",Nav::Up,&["Corner 17-18-20-21","Split 18-21"]);
    walk(us,"Split 17-20",Nav::Down,&["Corner 16-17-19-20","Split 16-19","Line 16 to 21"]);
    walk(us,"Street 1-2-3",Nav::Right,&["Line 1 to 6","Street 4-5-6"]);
    walk(us,"Street 1-2-3",Nav::Left,&["Basket 0-00-1-2-3"]);
    walk(us,"3",Nav::Left,&["Split 00-3","00"]);
    walk(us,"1",Nav::Left,&["Split 0-1","0"]);
    walk(us,"2",Nav::Left,&["Trio 0-00-2","Split 0-00"]);
    walk(us,"Split 0-1",Nav::Up,&["Trio 0-1-2","Split 0-2","Trio 0-00-2","Split 00-2","Trio 00-2-3","Split 00-3"]);
    walk(us,"00",Nav::Down,&["Split 0-00","0"]);walk(us,"0",Nav::Up,&["Split 0-00","00"]);
    walk(eu,"1",Nav::Left,&["Split 0-1","0"]);walk(eu,"2",Nav::Left,&["Split 0-2","0"]);
    walk(eu,"Split 0-1",Nav::Up,&["Trio 0-1-2","Split 0-2","Trio 0-2-3","Split 0-3"]);
    walk(eu,"Split 0-1",Nav::Down,&["First four 0-1-2-3"]);
    walk(eu,"34",Nav::Right,&["Column 1-34"]);
    // The chip lies where a dealer looks for it: in the middle of the numbers it covers, streets and lines on the
    // players' edge, and nothing further than half a number from what it pays.
    for (n,core) in [(us,51),(eu,49)]{for k in core..n{
        let m=if n==us{roulette::mask(k as u8)}else{single::mask(k as u8)};
        let (u,v)=cell(k,n).unwrap();
        let at:Vec<Point>=(0..38).filter(|p|m&(1<<p)!=0).map(|p|cell(match p{0=>12,37=>13,q=>core-37+q},n).unwrap()).collect();
        let (mu,mv)=(at.iter().map(|p|p.0).sum::<f32>()/at.len()as f32,at.iter().map(|p|p.1).sum::<f32>()/at.len()as f32);
        let kind=inside::DOUBLE.len().min(n);let _=kind;
        let zero=m&(1|1<<37)!=0;
        if !zero{assert!((u-mu).abs()<0.0005,"{k}");if at.len()==2||at.len()==4{assert!((v-mv).abs()<0.0005,"{k}")}else{assert!(v<mv-0.12&&v>mv-0.2,"{k}")}}
        else{assert!((u-mu).abs()<0.09&&(v-mv).abs()<0.21,"{k} {u} {v} / {mu} {mv}")}
    }}
    let public=[(0.4150,-0.4250),(0.6250,-0.4250),(0.8350,-0.4250),(0.2050,-0.4250),(-0.0050,-0.4250),(1.0450,-0.4250),(0.1000,-0.3250),(0.5200,-0.3250),(0.9400,-0.3250),(1.2025,-0.2125),(1.2025,-0.0875),(1.2025,0.0375),(-0.1625,-0.1813),(-0.1625,0.0063),(-0.1100,-0.2750),(-0.0575,-0.2125),(-0.0575,-0.0875),(-0.0575,0.0375),(0.0475,-0.2125),(0.0475,-0.0875),(0.0475,0.0375),(0.1525,-0.2125),(0.1525,-0.0875),(0.1525,0.0375),(0.2575,-0.2125),(0.2575,-0.0875),(0.2575,0.0375),(0.3625,-0.2125),(0.3625,-0.0875),(0.3625,0.0375),(0.4675,-0.2125),(0.4675,-0.0875),(0.4675,0.0375),(0.5725,-0.2125),(0.5725,-0.0875),(0.5725,0.0375),(0.6775,-0.2125),(0.6775,-0.0875),(0.6775,0.0375),(0.7825,-0.2125),(0.7825,-0.0875),(0.7825,0.0375),(0.8875,-0.2125),(0.8875,-0.0875),(0.8875,0.0375),(0.9925,-0.2125),(0.9925,-0.0875),(0.9925,0.0375),(1.0975,-0.2125),(1.0975,-0.0875),(1.0975,0.0375)];
    for (k,(x,y)) in public.into_iter().enumerate(){
        let (u,v)=cell(k,us).unwrap();
        assert!((x-u).abs()<0.0001&&(y-v).abs()<0.0001,"spot {k} at {u},{v}");
    }
    for n in [eu,us]{
        let mut cells=Vec::new();
        for k in 0..n{
            let p=cell(k,n).unwrap();assert!(!cells.contains(&p));
            cells.push(p);
        }
        assert!(cell(n,n).is_none()&&cell(n+1,n).is_none());
    }
 }
 #[test]fn landing_matches_the_drawn_american_and_salon_wheels(){
    for n in [37,38]{
       for i in 0..n{
          let mut last=rolling(i,n,0);
          let (_,r,z)=anchor(n);
          for t in (1..=resort_games::roulette::SPIN_MS).step_by(10){
             let q=rolling(i,n,t);
             let jump=(last[0]-q[0]).hypot(last[1]-q[1]);
             assert!(jump<0.041);
             last=q;
          }
          let end=rolling(i,n,resort_games::roulette::SPIN_MS);
          let (s,c)=(TAU*i as f32/n as f32).sin_cos();
          let (x,dir)=if n==37{(-0.9327,-1.)}else{(-0.936,1.)};
          assert!((end[0]-x-dir*r*s).abs()<0.0001&&(end[1]-dir*r*c).abs()<0.0001&&(end[2]-z).abs()<0.0001);
       }
    }
 }
 #[test]fn blackjack_chair_facing_and_cue_order(){
    for high in [false,true]{
       let mut x=-2.;
       for chair in 1..=5{
          let ((u,_),(w,_))=blackjack_anchors(high,chair);
          assert!(u>x&&w.abs()>=u.abs());
          x=u
       }
    }
    let mut v=Public{single:true,placed:vec![],face:Face::None,title:"Blackjack",id:"05",
       state:State::Playing,age:0,limit:(10,500),bet:10,paid:0,stake:10,chip:10,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]};
    let mut deal=Deal::default();
    let start=u32::MAX-390;
    let rows=[CardRow::new("Dealer",&[12,0]),CardRow::new("Your hand",&[8,7])];
    deal.sync(&v,&rows,start);
    for (lane,key,delay) in [(1,0,BEFORE),(0,0,BEFORE+300),(1,1,BEFORE+600),(0,1,BEFORE+900)]{
        assert_eq!(deal.rows[lane][key].when.wrapping_sub(start),delay);
    }
    deal.sync(&v,&rows,start.wrapping_add(500));
    assert!(deal.active(start.wrapping_add(BEFORE+1144)));
    assert!(!deal.active(start.wrapping_add(BEFORE+1145)));
    v.state=State::Result{until:4200};
    deal.sync(&v,&[CardRow::new("Dealer",&[12,8]),CardRow::new("Your hand",&[8,7])],start.wrapping_add(1720));
    assert!(deal.rows[0][1].flip);
 }
 #[test]fn commands_keep_ninety_percent_visible(){
    let bound=950.*82.+574.*40.;
    for ar in [1.14,4./3.,16./9.,21./9.]{
        assert!(bound*SCALE*SCALE/ar<0.10);
    }
 }
}


#[cfg(test)]pub(crate) fn reset_framing(){}
#[cfg(test)]pub(crate) fn start_framing(){}
#[cfg(test)]pub(crate) fn place(_p:[f32;3],_aspect:f32,_hit:Option<[f32;2]>,_age:u32){}
#[cfg(test)]pub(crate) fn show_busy()->bool{false}
#[cfg(test)]pub(crate) fn show_hurry(){}
#[cfg(test)]thread_local!{pub(crate) static CLOCK_HELD:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(test)]pub(crate) fn show_holds()->bool{CLOCK_HELD.with(|h|h.get())}
#[cfg(test)]pub(crate) fn show_due(_s:State)->Option<u64>{None}
#[cfg(test)]pub(crate) fn show_dice()->bool{false}
#[cfg(test)]pub(crate) fn place_of()->Option<u8>{None}

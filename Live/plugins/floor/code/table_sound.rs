// What the player hears at the table they sit at: chips going down, cards leaving the shoe, the ball. Reads the same
// public picture the painter gets (no hidden card, no result before it is shown) and only answers with sounds.
pub(crate) trait Speaker{fn play(&mut self,name:&'static str,volume:f32,looped:bool)->i32;fn stop(&mut self,id:i32);}
#[derive(Default)]
pub(crate) struct Ear{
 /** the end of a hand is heard from the dealer's hands */by_hand:bool,id:&'static str,state:Option<State>,chips:u32,last:u32,hum:i32,ball:i32,later:Vec<(u32,&'static str,f32)>,turn:u8,
}
fn due(at:u32,from:u32,to:u32)->bool{at.wrapping_sub(from).wrapping_sub(1)<to.wrapping_sub(from)}
impl Ear{
 fn one(&mut self,set:[&'static str;3])->&'static str{self.turn=(self.turn+1)%3;set[self.turn as usize]}
 pub(crate) fn stop(&mut self,s:&mut impl Speaker){
    for id in [self.hum,self.ball]{if id>0{s.stop(id)}}
    *self=Self::default();
 }
 /// The ball that runs now: it is stopped when the guest gets up.
 pub(crate) fn runs(&mut self,id:i32,s:&mut impl Speaker){if self.ball>0&&self.ball!=id{s.stop(self.ball)}self.ball=id}
 fn follow(&mut self,v:&Public,deal:&Deal,t:u32,s:&mut impl Speaker){self.hear(v,deal,t,s,false)}
 /// `shown`: the dealer plays a written scene, whose sounds come from the scene. Here only the guest's own chips are left.
 fn hear(&mut self,v:&Public,deal:&Deal,t:u32,s:&mut impl Speaker,shown:bool){
    const CHIP:[&str;3]=["chip_1","chip_2","chip_3"];const CARD:[&str;3]=["card_1","card_2","card_3"];
    let wheel=matches!(v.face,Face::Wheel(..));let dice=matches!(v.face,Face::Dice(..));
    if self.id!=v.id{
       self.stop(s);self.id=v.id;self.state=Some(v.state);self.last=t;self.chips=v.placed.iter().sum();
       if wheel{self.hum=s.play("roulette_wheel",0.50,true)}
       return
    }
    if matches!(v.face,Face::Poker(..)){self.state=Some(v.state);self.last=t;return}          // the machine has its own voice (solid_glass.rs)
    let from=core::mem::replace(&mut self.last,t);
    // Chips the player puts down or takes back. Blackjack stakes with the deal, so its chip sounds then.
    let chips=if v.placed.is_empty(){v.stake*u32::from(v.state!=State::Betting)}else{v.placed.iter().sum()};
    let was=self.state.replace(v.state);
    let betting=v.state==State::Betting&&was==Some(State::Betting);
    if chips!=self.chips&&(betting||v.placed.is_empty()&&chips>self.chips){
       let name=self.one(CHIP);s.play(name,if chips>self.chips{0.75}else{0.45},false);
    }
    self.chips=chips;
    if shown{return}
    let closed=|x:Option<State>|matches!(x,Some(State::Revealing{..}|State::Playing));
    if closed(Some(v.state))&&!closed(was){
       if wheel{self.ball=s.play("roulette_spin",0.85,false)}
       if dice{s.play("dice_roll",0.8,false);}
    }
    // at a blackjack table with real hands every chip is heard when it is moved (bj_company.rs)
    if matches!(v.state,State::Result{..})&&!matches!(was,Some(State::Result{..}))&&!self.by_hand{
       self.ball=0;
       if wheel{self.later.push((t.wrapping_add(250),"roulette_dolly",0.7));}
       let wait=if wheel{900}else{650};
       if v.stake>0{self.later.push((t.wrapping_add(wait),if v.paid>v.stake{"chips_pay"}else if v.paid==0{"chips_take"}else{"chip_2"},0.7));}
       if matches!(v.face,Face::Hands(_))&&v.pot.is_none(){self.later.push((t.wrapping_add(1500),"card_sweep",0.6));}
    }
    // Every card as it leaves the shoe, in step with the picture.
    for a in deal.rows.iter().chain(&deal.mates).flatten(){
       if due(a.when,from,t){let name=if a.flip{"card_flip"}else{self.one(CARD)};s.play(name,0.7,false);}
    }
    let mut i=0;
    while i<self.later.len(){
       let (at,name,volume)=self.later[i];
       if t.wrapping_sub(at)<u32::MAX/2{self.later.swap_remove(i);s.play(name,volume,false);}else{i+=1}
    }
 }
}
#[cfg(test)]
mod table_sound_tests{
 use super::*;
 #[derive(Default)] struct Tape{log:Vec<(&'static str,bool)>,stopped:Vec<i32>}
 impl Speaker for Tape{fn play(&mut self,n:&'static str,v:f32,l:bool)->i32{assert!((0.0..=1.0).contains(&v));self.log.push((n,l));self.log.len()as i32} fn stop(&mut self,id:i32){self.stopped.push(id)}}
 fn view(id:&'static str,face:Face,placed:Vec<u32>,state:State)->Public{
    Public{ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9],single:false,placed,face,title:"",id,state,age:0,limit:(5,100),bet:0,paid:0,stake:0,chip:5,result:String::new(),cursor:0}
 }
 #[test]fn a_spin_from_the_first_chip_to_the_dolly(){
    let (mut e,mut tape,deal)=(Ear::default(),Tape::default(),Deal::default());
    let ring=&resort_games::roulette::WHEEL;let show=|p:Vec<u32>,s:State|view("07",Face::Wheel(ring,None),p,s);
    e.follow(&show(vec![0,0],State::Betting),&deal,1000,&mut tape);assert_eq!(tape.log,[("roulette_wheel",true)]);
    e.follow(&show(vec![5,0],State::Betting),&deal,1016,&mut tape);e.follow(&show(vec![5,5],State::Betting),&deal,1032,&mut tape);
    e.follow(&show(vec![5,5],State::Betting),&deal,1048,&mut tape);assert_eq!(tape.log.len(),3,"one sound for each chip");
    for t in (1064..10000).step_by(16){e.follow(&show(vec![5,5],State::Revealing{until:10064}),&deal,t,&mut tape)}
    assert_eq!(tape.log.iter().filter(|a|a.0=="roulette_spin").count(),1);
    let mut won=show(vec![5,5],State::Result{until:13000});won.stake=10;won.paid=180;
    for t in (10064..12000).step_by(16){e.follow(&won,&deal,t,&mut tape)}
    assert_eq!(tape.log[4..].iter().map(|a|a.0).collect::<Vec<_>>(),["roulette_dolly","chips_pay"]);
    e.stop(&mut tape);assert_eq!(tape.stopped,[1],"the wheel's hum ends with the seat");
 }
 #[test]fn every_card_once_and_the_hole_card_turned(){
    let (mut e,mut tape,mut deal)=(Ear::default(),Tape::default(),Deal::default());
    let mut v=view("05",Face::None,vec![],State::Betting);v.single=true;
    e.follow(&v,&deal,500,&mut tape);v.state=State::Playing;v.stake=10;
    let rows=[CardRow::new("Dealer",&[12,0]),CardRow::new("Your hand",&[8,7])];
    for t in (516..3000).step_by(16){deal.sync(&v,&rows,t);e.follow(&v,&deal,t,&mut tape)}
    assert_eq!(tape.log.iter().filter(|a|a.0.starts_with("card_")).count(),4);assert_eq!(tape.log.iter().filter(|a|a.0.starts_with("chip_")).count(),1);
    let rows=[CardRow::new("Dealer",&[12,9]),CardRow::new("Your hand",&[8,7])];
    for t in (3000..4000).step_by(16){deal.sync(&v,&rows,t);e.follow(&v,&deal,t,&mut tape)}
    assert_eq!(tape.log.iter().filter(|a|a.0=="card_flip").count(),1);
 }
}

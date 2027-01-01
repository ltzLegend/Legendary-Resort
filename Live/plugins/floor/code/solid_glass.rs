// The video poker machines of the slot bar are played on their own glass (30 December 2026; the owner: "the tacky ui thats blue green is on the screen"). Until then a panel in blue and
// teal lay over his picture. Now the table of pays, the five cards, HELD, the line that pays and the button are thin shining things on the machine's glass, and in the corner
// stand only the few words every other game has there. Names and places: glass_keys.rs, written by the maker of the models (models/poker147).
include!("glass_keys.rs");
/// The numbers of Thing::Glass: a card is its own number (0: its back).
const G_BASE:u8=53;const G_COLUMN:u8=54;const G_LINE:u8=59;const G_HELD:u8=68;const G_DEAL:u8=69;const G_DRAW:u8=70;const G_PICK:u8=71;const G_PRESS:u8=72;const G_LAMP:u8=73;
/// The heading of everything that looks to the guests of that bar.
const BAR_YAW:f32=-0.34906585;
/// Milliseconds: from the press to the first card, from card to card, how long one takes to come in.
const FIRST:u64=140;const EACH:u64=105;const COMES:u64=95;
/// The hands in the order of the table on the glass.
const HANDS_41:[&str;9]=["Royal flush","Straight flush","Four of a kind","Full house","Flush","Straight","Three of a kind","Two pair","Jacks or better"];
/// The middle of the machine of a station, if it has such a glass.
pub(crate) fn glass_of(id:&str)->Option<f32>{let n=id.strip_prefix('B')?.parse::<usize>().ok()?;VP_MIDDLE.get(n.checked_sub(1)?).copied()}
/// What shows on the glass at this moment.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub(crate) struct Glass{
 /** the cards that are there, 1 to 52 */pub cards:[u8;5],/** how far each has come in, 0 to 1 */pub come:[f32;5],pub held:[bool;5],
 /** the column of his bet, 1 to 5 */pub coins:u8,/** the line that pays */pub line:Option<u8>,/** the card or (5) the button he is on */pub at:Option<u8>,pub draw:bool,
}
impl Glass{
 pub fn of(v:&Public)->Option<Self>{
    let Face::Poker(hand,held,name)=v.face else{return None};
    let playing=v.state==State::Playing;let result=matches!(v.state,State::Result{..});let coin=v.limit.0.max(1);
    let mut g=Glass{coins:((if playing||result{v.stake}else{v.bet})/coin).clamp(1,5) as u8,draw:playing,..Default::default()};
    if v.stake==0{return Some(g)}
    // after the deal all five come, after the draw those he let go
    let (mut k,mut last)=(0,0);
    for i in 0..5{
       let new=playing||result&&!held[i];g.come[i]=1.;
       if new{let from=FIRST+EACH*k;k+=1;last=from+COMES;g.come[i]=(v.age.saturating_sub(from) as f32/COMES as f32).min(1.);if v.age<from{g.come[i]=0.;continue}}
       g.cards[i]=face(hand[i]);
    }
    if playing||result||v.state==State::Betting{g.held=held}
    if v.age>=last||!playing&&!result{g.line=HANDS_41.iter().position(|h|*h==name).map(|n|n as u8)}
    if playing{g.at=Some(v.cursor.min(5) as u8)}
    Some(g)
 }
 /// As things on the machine whose middle is at `x`.
 pub fn lay(&self,x:f32,out:&mut Vec<Prop>){
    let (s,c)=VP_PANE.2.sin_cos();
    let mut put=|key:u32,n:u8,at:(f32,f32),over:f32|out.push(Prop{key,thing:Thing::Glass(n),at:[x+at.0,VP_PANE.0-c*at.1+s*over,VP_PANE.1+s*at.1+c*over],turn:[VP_PANE.2,0.,BAR_YAW]});
    put(1,G_BASE,(0.,0.),0.0011);
    put(2,G_COLUMN+self.coins.clamp(1,5)-1,VP_COLUMN[self.coins.clamp(1,5) as usize-1],0.0017);
    if let Some(n)=self.line{put(3,G_LINE+n.min(8),VP_LINE[n.min(8) as usize],0.0017)}
    put(4,if self.draw{G_DRAW}else{G_DEAL},VP_GO,0.0017);
    for i in 0..5{
       let on=self.at==Some(i as u8);let up=if on{0.0024}else{0.};
       if self.cards[i]!=0{let k=ease(self.come[i]);put(10+i as u32,self.cards[i],(VP_SLOT[i].0+0.013*(1.-k),VP_SLOT[i].1+up),0.0017+0.0004*(1.-k))}
       if self.held[i]&&self.cards[i]!=0{put(20+i as u32,G_HELD,VP_TAG[i],0.0017)}
       if on&&self.cards[i]!=0{put(30,G_PICK,(VP_SLOT[i].0,VP_SLOT[i].1+up),0.0023)}
    }
    if self.at==Some(5){put(30,G_PRESS,VP_GO,0.0023)}
    // the key under a card he keeps shines
    let (s,c)=VP_KEYS.2.sin_cos();let over=0.0005;
    for i in 0..5{if self.held[i]&&self.cards[i]!=0{out.push(Prop{key:40+i as u32,thing:Thing::Glass(G_LAMP),at:[x+VP_KEY_X[i],VP_KEYS.0+s*over,VP_KEYS.1+c*over],turn:[VP_KEYS.2,0.,BAR_YAW]})}}
 }
}
/// What the machine lets him hear: a soft tick for every card, a click for HOLD, and a tune that grows with what he has won.
#[derive(Default)]
pub(crate) struct Chimes{id:&'static str,was:Option<(State,Glass)>}
impl Chimes{
 pub fn hear(&mut self,v:&Public,g:&Glass,mut say:impl FnMut(&'static str,f32)){
    if self.id!=v.id{*self=Chimes{id:v.id,was:Some((v.state,*g))};return}
    let Some((state,old))=self.was.replace((v.state,*g)) else{return};
    if v.state==State::Playing&&state!=State::Playing{say("vp_deal",0.55)}
    if (0..5).any(|i|g.cards[i]!=0&&old.cards[i]!=g.cards[i]){say("vp_card",0.60)}
    if v.state==State::Playing&&state==State::Playing{
       if g.held!=old.held{say(if (0..5).any(|i|g.held[i]&&!old.held[i]){"vp_hold"}else{"vp_free"},0.55)}
       else if g.at!=old.at{say("vp_step",0.35)}
    }
    if matches!(v.state,State::Betting)&&g.coins!=old.coins{say("vp_step",0.45)}
    if matches!(v.state,State::Result{..})&&g.line.is_some()&&(old.line.is_none()||!matches!(state,State::Result{..}))&&v.paid>0{
       say(match g.line{Some(0..=2)=>"vp_win_l",Some(3..=5)=>"vp_win_m",_=>"vp_win_s"},0.70)
    }
 }
}
#[cfg(test)]mod glass_tests{
 use super::*;
 fn view(state:State,age:u64,held:[bool;5],name:&'static str)->Public{
    Public{single:false,placed:vec![],face:Face::Poker([resort_games::cards::card(1,0),resort_games::cards::card(1,1),resort_games::cards::card(13,2),resort_games::cards::card(5,3),resort_games::cards::card(9,0)],held,name),title:"Jacks or Better 9/6",id:"B02",state,age,
       limit:(5,25),bet:15,paid:0,stake:15,chip:5,result:String::new(),cursor:1,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}
 }
 #[test]fn every_machine_of_the_bar_has_its_glass_and_nothing_else_has(){
    for n in 1..=8{assert!(glass_of(&format!("B0{n}")).is_some())}
    for id in ["B09","B00","09","01S1","T04",""]{assert!(glass_of(id).is_none(),"{id}")}
    let mut l=GLASS.to_vec();l.sort();l.dedup();assert_eq!(l.len(),74);assert_eq!(G_LAMP as usize+1,GLASS.len());
 }
 #[test]fn the_cards_come_one_by_one_and_the_line_after_them(){
    let at=|age|Glass::of(&view(State::Playing,age,[false;5],"Jacks or better")).unwrap();
    assert_eq!(at(0).cards,[0;5]);assert_eq!(at(FIRST+5).cards.iter().filter(|c|**c!=0).count(),1);
    let g=at(FIRST+4*EACH+COMES);assert!(g.cards.iter().all(|&c|c!=0)&&g.come==[1.;5]);assert_eq!(g.line,Some(8));assert_eq!(at(FIRST+4*EACH).line,None);
    assert_eq!(g.coins,3);assert_eq!(g.at,Some(1));assert!(g.draw);
 }
 #[test]fn after_the_draw_only_what_he_let_go_comes_anew(){
    let held=[true,true,false,false,true];
    let at=|age|Glass::of(&view(State::Result{until:9000},age,held,"Three of a kind")).unwrap();
    let g=at(0);assert!(g.cards[0]!=0&&g.cards[1]!=0&&g.cards[2]==0&&g.cards[3]==0&&g.cards[4]!=0);assert_eq!(g.line,None);
    let g=at(FIRST+EACH+COMES);assert!(g.cards.iter().all(|&c|c!=0));assert_eq!(g.line,Some(6));assert!(!g.draw&&g.at.is_none());assert_eq!(g.held,held);
 }
 #[test]fn everything_lies_on_the_glass_and_never_two_things_at_one_height(){
    let g=Glass::of(&view(State::Playing,5000,[true;5],"Two pair")).unwrap();let mut l=vec![];g.lay(50.9,&mut l);
    let mut k:Vec<u32>=l.iter().map(|p|p.key).collect();k.sort();k.dedup();assert_eq!(k.len(),l.len());
    for p in &l{assert!((p.at[0]-50.9).abs()<0.22&&(-4.80..-4.50).contains(&p.at[1])&&(13.16..13.26).contains(&p.at[2]),"{p:?}")}
    // the far edge is higher than the near one
    let of=|n:u8|l.iter().find(|p|p.thing==Thing::Glass(n)).unwrap().at;assert!(of(G_HELD)[2]<of(G_PICK)[2]);
    let empty=Glass::of(&Public{stake:0,..view(State::Betting,9000,[false;5],"")}).unwrap();let mut l=vec![];empty.lay(50.9,&mut l);assert_eq!(l.len(),3);
 }
 #[test]fn the_machine_sounds_once_for_each_thing(){
    let mut c=Chimes::default();let mut heard:Vec<&str>=vec![];
    let mut step=|v:&Public|{let g=Glass::of(v).unwrap();c.hear(v,&g,|n,l|{assert!((0.0..=1.0).contains(&l));heard.push(n)})};
    step(&Public{stake:0,..view(State::Betting,0,[false;5],"")});
    for age in (0..900).step_by(16){step(&view(State::Playing,age,[false;5],"Two pair"))}
    step(&view(State::Playing,920,[true,false,false,false,false],"Two pair"));
    for age in (0..900).step_by(16){step(&Public{paid:30,..view(State::Result{until:5000},age,[true,false,false,false,false],"Two pair")})}
    let n=|w:&str|heard.iter().filter(|h|**h==w).count();
    assert_eq!((n("vp_deal"),n("vp_card"),n("vp_hold"),n("vp_win_s")),(1,9,1,1));
 }
}

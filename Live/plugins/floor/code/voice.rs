// What the dealers call at a table (VOICE-126 of the other agent: a machine's voices from typed words, sounds/voice). Every table has its own man. Like the
// ear next door this reads only what the guest may know, and the moment comes from the dealer's own hands: his wave, his last card, the marker on the number,
// the dice at rest.
/// All calls there are, and how long each one takes in milliseconds.
static CALLS:&[(&str,u32)]=include!("voice_calls.in");
/// Two men share the card tables and the dice, the third has the wheels and baccarat.
/// The tables where a woman deals (dealer_posts.rs): her calls are the same words in a woman's voice, under w_ (voice151.py; the owner, 31 Dec 2026: "the girl dealer has a guy voice").
pub(crate) fn woman(id:&str)->bool{matches!(id,"05"|"10"|"12"|"T04"|"02")}
fn voice_of(id:&str)->&'static str{match id{"07"|"08"|"T01"|"01"|"02"|"03"|"T03"|"T06"=>"m3","05"|"10"|"12"|"14"|"16"|"T02"|"T04"=>"m1",_=>"m2"}}
#[derive(Default)]
pub(crate) struct Caller{table:&'static str,state:Option<State>,/** the wave that was answered last */wave:(bool,u32,bool),n:u32,busy:u32,later:Vec<(u32,String)>,/** craps: the point before the dice went out */point:Option<u8>,jack:bool,spoke:u32,/** the question about insurance at the last look */asked:u8,/** then the dealer has looked at his second card: nobody home, if the round goes on */home:Option<u32>}
impl Caller{
 fn say(&mut self,at:u32,what:impl Into<String>){if self.later.len()<4{self.later.push((at,what.into()))}}
 fn own(&mut self,at:u32,what:&str){let w=format!("{}_{what}",voice_of(self.table));self.say(at,w)}
 /// He has sat down here, or another table plays now.
 fn sits(&mut self,v:&Public,t:u32){*self=Self{table:v.id,state:Some(v.state),n:t/997,spoke:t,busy:t,..Self::default()};if let Face::Dice(_,p)=&v.face{self.point=*p}}
 /// One picture of a card table he deals himself. `sig`: whether the bets are open, since when, and whether he has seen the other before.
 pub(crate) fn blackjack(&mut self,v:&Public,sig:(bool,u32,bool),t:u32){
    if self.table!=v.id{self.sits(v,t)}
    let (open,since,seen)=sig;if self.wave.0!=open||self.wave.1!=since{self.wave=(open,since,false)}
    let age=t.wrapping_sub(since);
    if !self.wave.2&&age>=if open{OPENS as u32+60}else{120}&&age<5000{self.wave.2=true;self.n=self.n.wrapping_add(1);
       if open{if !seen||self.n%3>0{self.own(t,"bets")}}else if seen{match self.n%6{0=>{}1=>self.own(t,"luck"),3=>self.own(t,"luck_all"),_=>self.own(t,"closed")}}}
    // an ace: the question, the answer, the look under the card
    let ask=v.prog[8] as u8;let had=std::mem::replace(&mut self.asked,ask);let open=|a:u8|matches!(a,1|2);
    if open(ask)&&!open(had){self.own(t+90,"insurance")}
    if open(had)&&ask==3{self.own(t+80,"even_money")}else if open(had)&&!open(ask)&&v.state==State::Playing{self.own(t+40,"insurance_closed");self.home=Some(t.wrapping_add(peek_for(v.prog[6],v.prog[7]) as u32+260))}
    if let Some(h)=self.home{if v.state!=State::Playing{self.home=None}else if t.wrapping_sub(h)<0x8000_0000{self.home=None;self.own(t,"nobody")}}
    // three sevens of one colour or better
    let jack=v.state!=State::Betting&&v.prog[5]>0&&v.prog[1]>=2000;if jack&&!self.jack{self.own(t+500,"jackpot")}self.jack=jack;
    let was=self.state.replace(v.state);let over=|s:Option<State>|matches!(s,Some(State::Result{..}));
    if over(Some(v.state))&&!over(was){if let Face::Hands(rows)=&v.face{
       let of=|k:usize|rows.get(k).map(|r|resort_games::blackjack::count(&r.cards));let (Some(house),Some(mine))=(of(0),of(1)) else{return};let split=rows.len()>2;
       if v.prog[8]==3||!split&&mine.blackjack&&!house.blackjack{self.own(t+150,"blackjack");return}
       if (1..rows.len()).all(|k|of(k).is_some_and(|c|c.total>21)){return}
       if house.blackjack{self.own(t+150,"dealer_blackjack")}else{match house.total{17..=21=>self.own(t+150,&format!("dealer{}",house.total)),22..=40=>self.own(t+150,"bust"),_=>{}}}
       if v.paid>v.stake{match self.n%4{0=>self.own(t+1500,"winner"),2=>self.own(t+1500,"nice_hand"),_=>{}}}else if v.paid==v.stake&&v.stake>0{self.own(t+1500,"push")}
    }}
 }
 /// The man at the wheel: 1 the bets are open, 2 they are closed, 3 the number.
 pub(crate) fn wheel(&mut self,v:&Public,what:(u8,u8),t:u32){
    if self.table!=v.id{self.sits(v,t)}
    match what.0{1=>self.own(t+300,"bets"),2=>self.own(t,"closed"),_=>{let n=what.1;self.say(t+200,if n==37{"roulette_00".into()}else{format!("roulette_{n}")});if v.paid>v.stake&&v.stake>0{self.own(t+2600,"winner")}}}
 }
 /// The dealer of a written scene does this now (its cue). `w` has the whole round.
 pub(crate) fn cue(&mut self,v:&Public,w:&Public,cue:&str,t:u32){
    if self.table!=v.id{self.sits(v,t)}
    // the poker room keeps quiet, and the Final Table has its own host
    if v.pot.is_some(){return}
    match (cue,&w.face){
       ("Bets open",_)=>{self.n=self.n.wrapping_add(1);if self.n%3>0{self.own(t+200,"bets")}}
       ("No more bets",_)=>self.own(t+60,"closed"),
       ("Banker",Face::Hands(r)) if !matches!(v.id,"16")&&r.len()>1&&r.iter().take(2).any(|r|r.cards.len()>=2&&resort_games::baccarat::total(&r.cards[..2])>=8)=>self.say(t+500,"bac_natural"),
       ("Player wins"|"Panda 8",Face::Hands(r))=>if let Some(r)=r.first(){self.say(t+100,format!("bac_player_{}",resort_games::baccarat::total(&r.cards)))},
       ("Banker wins"|"Dragon 7",Face::Hands(r))=>if let Some(r)=r.get(1){self.say(t+100,format!("bac_banker_{}",resort_games::baccarat::total(&r.cards)))},
       ("Tie",_)=>self.say(t+100,"bac_tie"),
       ("Dice out",_)=>if self.point.is_none(){self.say(t+100,"craps_coming_out")},
       ("Call dice",Face::Dice(Some(r),_))=>for (k,l) in stick(self.point,r.a,r.b).into_iter().enumerate(){self.say(t+120+1500*k as u32,l)},
       _=>{}
    }
 }
 /// After the scene's own cues: what it has brought him at Ultimate, and the point for the next throw.
 pub(crate) fn scene(&mut self,v:&Public,t:u32){
    if self.table!=v.id{self.sits(v,t)}
    if let (State::Betting,Face::Dice(_,p))=(v.state,&v.face){self.point=*p}
    let was=self.state.replace(v.state);let over=|s:Option<State>|matches!(s,Some(State::Result{..}));
    if v.id=="16"&&over(Some(v.state))&&!over(was)&&v.stake>0{if v.paid>v.stake{self.own(t+400,"winner")}else if v.paid==v.stake{self.own(t+400,"push")}}
 }
 /// The calls that are due, one after the other; what comes too late is not said any more.
 pub(crate) fn due(&mut self,t:u32,mut play:impl FnMut(&str)){
    self.later.sort_by_key(|q|q.0.wrapping_sub(self.spoke));
    while let Some((at,_))=self.later.first(){
       let late=t.wrapping_sub(*at) as i32;if late<0||(self.busy.wrapping_sub(t) as i32)>0&&late<1600{break}
       let (_,l)=self.later.remove(0);if late>1600{continue}
       let hers=woman(self.table).then(||format!("w_{l}"));let l=hers.filter(|h|CALLS.iter().any(|c|c.0==*h)).unwrap_or(l);
       if let Some(c)=CALLS.iter().find(|c|c.0==l){self.busy=t.wrapping_add(c.1+120);self.spoke=t;play(c.0)}
    }
 }
}
/// What the stickman calls: the point before the throw, and the two dice.
fn stick(point:Option<u8>,a:u8,b:u8)->Vec<&'static str>{
 let n=a+b;let hard=a==b;let ways=|n:u8|match n{4=>Some("craps_hard_four"),6=>Some("craps_hard_six"),8=>Some("craps_hard_eight"),10=>Some("craps_hard_ten"),_=>None};
 match (point,n){
    (None,7)=>vec!["craps_winner_seven"],(Some(_),7)=>vec!["craps_seven_out"],(_,11)=>vec!["craps_yo_eleven"],
    (_,2)=>vec!["craps_craps_two"],(_,3)=>vec!["craps_craps_three"],(_,12)=>vec!["craps_craps_twelve"],
    (None,_)=>vec![match n{4=>"craps_the_point_is_four",5=>"craps_the_point_is_five",6=>"craps_the_point_is_six",8=>"craps_the_point_is_eight",9=>"craps_the_point_is_nine",_=>"craps_the_point_is_ten"}],
    (Some(p),_) if p==n=>{let mut l=vec![];if hard{l.extend(ways(n))}l.push("m2_winner");l.push("craps_same_good_shooter");l}
    _=>if hard{ways(n).into_iter().collect()}else{vec![]}
 }
}
#[cfg(test)]
mod voice_tests{
 use super::*;
 fn known(n:&str)->bool{CALLS.iter().any(|c|c.0==n)}
 /// Where a woman deals she has a voice of her own for every word of her table, and nowhere else.
 #[test]fn a_woman_deals_in_a_womans_voice(){
    let posts=include_str!("dealer_posts.rs");let ladies:Vec<&str>=posts.lines().filter(|l|l.contains("models:[LADY;2]")).filter_map(|l|l.split("code:b\"").nth(1)?.split('"').next()).collect();assert_eq!(ladies.len(),5);
    for id in ["01","02","03","05","07","08","09","10","11","12","13","14","16","T01","T02","T03","T04","T05","T06"]{assert_eq!(woman(id),ladies.contains(&id),"{id}")}
    for id in ladies{let v=voice_of(id);assert!(CALLS.iter().filter(|c|c.0.starts_with(v)).all(|c|known(&format!("w_{}",c.0))),"{id}")}
    for n in 1..=9{assert!(known(&format!("w_bac_player_{n}"))&&known(&format!("w_bac_banker_{n}")))}
 }
 #[test]fn every_word_he_may_need_is_there(){
    for v in ["m1","m2","m3"]{for w in ["bets","closed","luck","winner","push","blackjack","bust","dealer17","dealer18","dealer19","dealer20","dealer21","jackpot","insurance","insurance_closed","even_money","nobody","dealer_blackjack","luck_all","nice_hand"]{assert!(known(&format!("{v}_{w}")),"{v} {w}")}}
    for n in 0..=36{assert!(known(&format!("roulette_{n}")))}assert!(known("roulette_00"));for n in 1..=9{assert!(known(&format!("bac_player_{n}"))&&known(&format!("bac_banker_{n}")))}assert!(known("bac_tie")&&known("bac_natural")&&known("craps_coming_out"));
    for p in [None,Some(4),Some(5),Some(6),Some(8),Some(9),Some(10)]{for a in 1..=6{for b in 1..=6{for l in stick(p,a,b){assert!(known(l),"{l}")}}}}
    assert_eq!(stick(None,3,4),["craps_winner_seven"]);assert_eq!(stick(Some(8),4,4),["craps_hard_eight","m2_winner","craps_same_good_shooter"]);assert_eq!(stick(Some(8),6,1),["craps_seven_out"]);assert_eq!(stick(None,6,4),["craps_the_point_is_ten"]);assert!(stick(Some(6),3,2).is_empty());
    assert!(CALLS.iter().all(|c|(300..3200).contains(&c.1)));
 }
 fn table(state:State,dealer:&[u8],mine:&[u8],stake:u32,paid:u32)->Public{Public{single:true,placed:vec![],face:Face::Hands(vec![CardRow::new("Dealer",dealer),CardRow::new("Your hand",mine)]),title:"",id:"09",state,age:0,limit:(10,500),bet:10,paid,stake,chip:10,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}}
 /// An ace up: the question, the answer, nobody home; and never a word about the second card before the round is over.
 #[test]fn the_ace_is_called(){
    let run=|after:u32,natural:bool|{let mut c=Caller::default();let mut out:Vec<(u32,String)>=vec![];let t0=50_000u32;
       for k in 0..1300u32{let t=t0+k*16;let ms=k*16;let state=if ms<2000{State::Betting}else if ms<if natural{9000}else{14_000}{State::Playing}else{State::Result{until:1<<40}};let sig=if ms<2000{(true,t0,false)}else{(false,t0+2000,true)};
          let over=matches!(state,State::Result{..});let mut v=table(state,if over&&natural{&[0x21,0x1A]}else if over{&[0x21,0x17]}else{&[0x21,0]},&[0x2A,0x19],10,if over&&!natural{20}else{0});v.prog[8]=if (4000..7000).contains(&ms){if after==3{2}else{1}}else if ms>=7000{after}else{0};
          c.blackjack(&v,sig,t);c.due(t,|l|out.push((ms,l.into())));}out};
    let at=|o:&[(u32,String)],w:&str|o.iter().find(|q|q.1==w).map(|q|q.0);
    let o=run(0,false);assert!(at(&o,"m2_insurance").is_some_and(|q|(4000..4400).contains(&q))&&at(&o,"m2_insurance_closed").is_some_and(|q|(7000..7300).contains(&q))&&at(&o,"m2_nobody").is_some_and(|q|(8000..10_500).contains(&q)),"{o:?}");
    let o=run(0,true);assert!(at(&o,"m2_dealer_blackjack").is_some_and(|q|q>=9000),"{o:?}");
    let o=run(3,false);assert!(at(&o,"m2_even_money").is_some()&&at(&o,"m2_nobody").is_none(),"{o:?}");
 }
 /// A hand of blackjack from the wave to the next one: said once, one after the other, and only what lies open.
 #[test]fn a_hand_is_called(){
    let say=|dealer:&[u8],mine:&[u8],paid:u32|{let mut c=Caller::default();let mut out:Vec<(u32,String)>=vec![];let t0=50_000u32;
       for k in 0..1500u32{let t=t0+k*16;let ms=k*16;let state=if ms<2000{State::Betting}else if ms<9000{State::Playing}else if ms<15_000{State::Result{until:1<<40}}else{State::Betting};
          let sig=if ms<2000{(true,t0,false)}else if ms<15_000{(false,t0+2000,true)}else if ms<16_800{(true,t,true)}else{(true,t0+16_800,true)};
          let v=if ms<9000{table(state,&[dealer[0],0],&mine[..2],10,0)}else{table(state,dealer,mine,10,paid)};c.blackjack(&v,sig,t);c.due(t,|l|out.push((ms,l.into())));}out};
    let has=|o:&[(u32,String)],w:&str|o.iter().any(|q|q.1==w);
    let o=say(&[0x1A,0x17],&[0x2A,0x19],20);assert!(has(&o,"m2_bets")&&has(&o,"m2_dealer17")&&!has(&o,"m2_bust"),"{o:?}");
    let o=say(&[0x1A,0x16,0x2A],&[0x2A,0x19],20);assert!(has(&o,"m2_bust")&&!o.iter().any(|q|q.1.starts_with("m2_dealer")),"{o:?}");
    let o=say(&[0x1A,0x17],&[0x2A,0x16,0x3A],0);assert!(!o.iter().any(|q|q.1.contains("dealer")||q.1.contains("winner")),"{o:?}");
    let o=say(&[0x1A,0x17],&[0x2A,0x21],25);assert!(has(&o,"m2_blackjack")&&!has(&o,"m2_dealer17"),"{o:?}");
    let o=say(&[0x1A,0x17],&[0x2A,0x17],10);assert!(has(&o,"m2_push"),"{o:?}");
    for w in o.windows(2){let long=CALLS.iter().find(|c|c.0==w[0].1).unwrap().1;assert!(w[1].0>=w[0].0+long,"{o:?}")}
    // nothing of the dealer's hand before it lies open
    assert!(o.iter().filter(|q|q.1.contains("dealer")).all(|q|q.0>=9000));
 }
}

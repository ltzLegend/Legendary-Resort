// The tables play without him as well. The nearest table he walks past that has its dealer and a guest gets a whole game: the same
// rules, the same hands, real cards, chips and dice as when he sits there himself, with play money of its own and a guest who
// decides for himself. Nothing of it is painted on the screen or touches his wallet, and it ends the moment he wants to play.
/// How near a table has to be to begin, and how far he may go before it ends (metres).
const BEGINS:f32=8.5;const ENDS:f32=11.5;
/// The guest who plays there is nobody of the game's: a number of its own.
const NOBODY:Id=Id(0x4C65_6765_6E64,0x7461_626C_65);
/// What the guest at the table does with his hands, for guest_gestures.rs: which chair of which table, what, since when.
pub(super) type Act=(&'static [u8],u8,u8,u32);
pub struct Demo{trial:Trial,funds:economy::Session,at:Option<(usize,usize)>,/** the time of his next press */next:u32,looked:u32,/** no new table before this */rest:u32,dice:u64,
 /** the arrows over a wheel's felt, or the bets of the other tables by their place in the row */walk:Vec<Nav>,bets:Vec<usize>,laid:bool,was:Option<u8>,presses:u32,/** another table is nearer since */other:Option<(usize,u32)>,act:Option<Act>,pub rounds:u32,/** one of the tables around him: it plays this table and no other, for as long as it is told to */pin:Option<usize>,around:bool}
impl Default for Demo{fn default()->Self{Self{trial:Trial{quiet:true,..EMPTY},funds:economy::Session::default(),at:None,next:0,looked:0,rest:0,dice:0x9E37_79B9_7F4A_7C15,walk:Vec::new(),bets:Vec::new(),laid:false,was:None,presses:0,other:None,act:None,rounds:0,pin:None,around:false}}}
/// The fewest arrows that lead from one place of a wheel's layout to another.
fn arrows(from:usize,to:usize,spots:usize)->Option<Vec<Nav>>{
    let mut came:Vec<Option<(usize,Nav)>>=vec![None;spots+2];let mut next=std::collections::VecDeque::from([from]);
    while let Some(i)=next.pop_front(){if i==to{break}
       for n in [Nav::Left,Nav::Right,Nav::Up,Nav::Down]{let j=resort_games::table::neighbor(i,spots,n);if j!=i&&j!=from&&j<came.len()&&came[j].is_none(){came[j]=Some((i,n));next.push_back(j)}}}
    let mut way=vec![];let mut i=to;while i!=from{let (a,n)=came.get(i).copied().flatten()?;way.push(n);i=a}way.reverse();Some(way)
}
fn later(t:u32,ms:u32)->u32{t.wrapping_add(ms)}
fn passed(t:u32,when:u32)->bool{t.wrapping_sub(when) as i32>=0}
/// Where the guest of the scene stands or sits, as if he were the player there.
fn guest_at(k:usize)->Player{Player{who:NOBODY,p:PLACES[k].feet,can_talk:true,f:[1.,0.]}}
/// The tables that can play around him while another one plays for him (around.rs): blackjack and baccarat. The wheels tell their own plugin about
/// one table at a time, craps has two men at work, and at the poker tables every chair plays: those stay with the nearest table for now.
pub fn around(code:&[u8])->bool{matches!(code,b"05"|b"06"|b"09"|b"10"|b"11"|b"12"|b"T02"|b"T04"|b"T05"|b"01"|b"02"|b"03"|b"T03"|b"T06")}
/// How near a table has to be to play along, and how far he may go before it stops (metres).
pub const AROUND_BEGINS:f32=19.;pub const AROUND_ENDS:f32=24.;
/// Which table each of the stages around him plays. Those that play go on while their table is near and nobody else wants it; a free stage takes
/// the nearest table that waits, one at a time. `p`: where he is (none: nothing plays), `taken`: the tables that play for him already,
/// `now`: what each stage plays, `add`: a free stage may begin now, `ok`: this table's dealer and a guest are there.
pub fn seats_around<const N:usize>(p:Option<Player>,taken:&[&[u8]],now:[Option<usize>;N],add:bool,ok:&mut dyn FnMut(usize)->bool)->[Option<usize>;N]{
    let Some(p)=p else{return [None;N]};
    let level=|s:&Site|(s.at[2]-p.p[2]).abs()<0.8;let free=|i:usize|!taken.contains(&FLOOR[i].code);
    let mut out=now.map(|q|q.filter(|&i|free(i)&&level(&FLOOR[i])&&gap(FLOOR[i].at,p.p).sqrt()<AROUND_ENDS));
    if let Some(k)=out.iter().position(|q|q.is_none()).filter(|_|add){
       let mut near:Vec<(f32,usize)>=FLOOR.iter().enumerate().filter(|(i,s)|s.min!=0&&around(s.code)&&level(s)&&free(*i)&&!out.contains(&Some(*i))).map(|(i,s)|(gap(s.at,p.p).sqrt(),i)).filter(|a|a.0<AROUND_BEGINS).collect();
       near.sort_by(|a,b|a.0.total_cmp(&b.0));
       out[k]=near.into_iter().map(|a|a.1).find(|&i|ok(i));
    }
    out
}
/// The tables where everybody has cards: whoever is not there gets none.
fn poker(code:&[u8])->bool{matches!(code,b"13"|b"14"|b"15"|b"F1")}
type Ready<'a>=&'a mut dyn FnMut(&'static [u8])->bool;
type Who<'a>=&'a mut dyn FnMut(&'static [u8],u8,V)->bool;
impl Demo{
 fn roll(&mut self,n:u32)->u32{self.dice^=self.dice<<13;self.dice^=self.dice>>7;self.dice^=self.dice<<17;((self.dice>>24) as u32)%n.max(1)}
 /// The table that plays right now.
 pub fn id(&self)->Option<&'static [u8]>{self.at.filter(|_|self.trial.seated()).map(|a|FLOOR[a.0].code)}
 pub fn on(&self)->bool{self.at.is_some()}
 pub fn act(&self)->Option<Act>{self.act}
 pub fn outcome(&self)->Option<i64>{self.trial.outcome()}
 /// How far he is from it.
 pub fn away(&self,p:Player)->f32{self.at.map_or(99.,|a|gap(FLOOR[a.0].at,p.p).sqrt())}
 /// This table's code, and whether a guest sits there who could play (poker: three).
 pub fn code_of(site:usize)->&'static [u8]{FLOOR[site].code}
 pub fn waits(site:usize,who:Who)->bool{Self::place(site,who).is_some()}
 /// One of the stages around him: it plays the table it is told and keeps its voice down.
 pub fn beside()->Self{Self{around:true,..Self::default()}}
 pub fn pin(&mut self,site:Option<usize>){self.pin=site}
 pub fn pinned(&self)->Option<usize>{self.pin}
 /// The table it is at, also before the first card.
 pub fn table(&self)->Option<&'static [u8]>{self.at.map(|a|FLOOR[a.0].code)}
 /// Test runs: what its guest is at.
 pub fn told(&self,t:u32)->String{format!("{} kind {:?} presses {} next in {} ms rounds {}",self.table().map_or("-".into(),|c|String::from_utf8_lossy(c).into_owned()),self.was,self.presses,self.next.wrapping_sub(t) as i32,self.rounds)}
 pub fn stop(&mut self,t:u32){
    if self.at.take().is_none(){return}
    self.trial.reset();self.walk.clear();self.bets.clear();self.other=None;self.act=None;self.rest=later(t,900);
    #[cfg(not(test))]{crate::display::quiet(false);crate::display::hush();crate::display::reset_framing();crate::display::standing(None)}
 }
 /// The nearest table that could play. `ready`: its dealer is there; `who`: somebody is in this place.
 fn choose(&self,p:Player,ready:Ready,who:Who)->Option<(usize,usize)>{
    let mut near:Vec<(f32,usize)>=FLOOR.iter().enumerate().filter(|(_,s)|s.min!=0&&(s.at[2]-p.p[2]).abs()<0.8).filter_map(|(i,s)|{
       let d=gap(s.at,p.p).sqrt();if d>BEGINS{return None}
       // what lies behind him counts as further away
       // and what can play around him anyway leaves the nearest stage to a wheel, the dice or the poker tables
       let ahead=(s.at[0]-p.p[0])*p.f[0]+(s.at[1]-p.p[1])*p.f[1];Some((d+if ahead< -0.5{2.5}else{0.}+if around(s.code){4.5}else{0.},i))}).collect();
    near.sort_by(|a,b|a.0.total_cmp(&b.0));
    near.into_iter().filter(|a|ready(FLOOR[a.1].code)).find_map(|(_,i)|Self::place(i,who).map(|k|(i,k)))
 }
 fn place(site:usize,who:Who)->Option<usize>{
    let code=FLOOR[site].code;let mut there=(0..PLACES.len()).filter(|&k|PLACES[k].site==site&&who(code,PLACES[k].n,PLACES[k].feet));
    // a hand of poker wants at least three
    let first=there.next()?;if poker(code)&&there.count()<2{return None}Some(first)
 }
 fn begin(&mut self,site:usize,k:usize,t:u32)->bool{
    self.trial=Trial{quiet:true,live_controls:true,..EMPTY};self.funds=economy::Session::default();self.funds.attach(NOBODY);
    // his chips: as many as the dearest table asks for
    let bought=self.funds.view(NOBODY).ok().and_then(|v|{let more=900_000u64.saturating_sub(v.redeemable);if more==0{Some(())}else{self.funds.exchange(NOBODY,v,chips::Exchange::Buy(more)).ok().map(|_|())}});
    let g=guest_at(k);self.dice^=(t as u64).wrapping_mul(0x5851_F42D_4C95_7F2D)|1;self.at=Some((site,k));
    #[cfg(not(test))]{crate::display::hush();crate::display::reset_framing();crate::display::quiet(true);crate::display::standing(Some(PLACES[k].n))}
    self.trial.on_floor(&mut self.funds,g,t,Cmd::None,None,&[]);self.trial.on_floor(&mut self.funds,g,t.wrapping_add(1),Cmd::Talk,None,&[]);
    if bought.is_none()||!self.trial.seated(){self.stop(t);self.rest=later(t,8000);return false}
    if let Some(Game::G5(s))=self.trial.game.as_mut(){s.game.inner.alone=true}
    self.laid=false;self.was=None;self.presses=0;self.other=None;self.act=None;
    // The seat is confirmed before the first cursor movement. Identify
    // only the two end chairs at a wheel. Zero requests no hand action.
    if matches!(FLOOR[site].code,b"07"|b"08"|b"T01") && matches!(PLACES[k].n,1|4){self.does(0,t)}
    self.next=later(t,1200);true
 }
 /// One picture. `p`: the player, while he is free to look around; none, while he plays or talks himself.
 pub fn tick(&mut self,p:Option<Player>,t:u32,ready:Ready,who:Who){
    let Some(p)=p else{self.stop(t);return};
    if self.around&&self.pin.is_none(){self.stop(t);return}
    if let Some((site,k))=self.at{
       let s=&FLOOR[site];let far=if self.around{self.pin!=Some(site)}else{gap(s.at,p.p).sqrt()>ENDS||(s.at[2]-p.p[2]).abs()>1.2};
       if far||!self.trial.seated()||!ready(s.code){self.stop(t)}
       else if t.wrapping_sub(self.looked)>=400{
          self.looked=t;let between=self.between();
          // between two rounds: the guest may have left, and another table may be nearer by now
          if between&&!who(s.code,PLACES[k].n,PLACES[k].feet){self.stop(t)}
          else if self.around{}
          else{let best=self.choose(p,ready,who).filter(|b|b.0!=site&&gap(FLOOR[b.0].at,p.p).sqrt()+2.2<gap(s.at,p.p).sqrt());
             match (best,self.other){(Some(b),Some((o,since))) if b.0==o=>if t.wrapping_sub(since)>1300&&(between||gap(s.at,p.p).sqrt()>6.5){self.stop(t);self.rest=t}
                (Some(b),_)=>self.other=Some((b.0,t)),(None,_)=>self.other=None}
             if between&&self.at.is_some(){self.chairs(site,k,who)}}
       }
    }
    if self.at.is_none(){
       if !passed(t,self.rest)||t.wrapping_sub(self.looked)<400{return}self.looked=t;
       let pick=match self.pin{Some(q) if self.around=>if ready(FLOOR[q].code){Self::place(q,who).map(|k|(q,k))}else{None},_=>self.choose(p,ready,who)};
       let Some((site,k))=pick else{return};if !self.begin(site,k,t){return}
       self.chairs(site,k,who);
    }
    let Some((_,k))=self.at else{return};
    #[cfg(not(test))]{let d=self.away(p);crate::display::loudness(if self.around{(0.60-d/20.).clamp(0.,0.24)}else{(1.15-d/9.).clamp(0.10,0.62)})}
    let nav=self.press(t);self.trial.on_floor(&mut self.funds,guest_at(k),t,Cmd::None,nav,&[]);
 }
 /// At the poker tables: which of the six chairs are empty. The seats of the game go round from his.
 fn chairs(&mut self,site:usize,k:usize,who:Who){
    let code=FLOOR[site].code;if !poker(code){return}let mine=PLACES[k].n;let mut away=0u8;
    for q in PLACES.iter().filter(|q|q.site==site&&q.n!=mine){if !who(code,q.n,q.feet){away|=1<<((q.n+6-mine)%6)}}
    if let Some(Game::G5(s))=self.trial.game.as_mut(){s.game.inner.away=away}
 }
 fn between(&self)->bool{self.trial.game.as_ref().is_none_or(|g|matches!(g.look().0,State::Idle|State::Offered|State::Betting))}
 fn does(&mut self,what:u8,t:u32){if let Some((site,k))=self.at{self.act=Some((FLOOR[site].code,PLACES[k].n,what,t))}}
 /// What he presses next, if it is time.
 fn press(&mut self,t:u32)->Option<Nav>{
    if !passed(t,self.next){return None}
    #[cfg(not(test))]if crate::display::show_busy()||crate::display::in_deal(t){self.next=later(t,250);return None}
    let (state,cursor)=self.trial.game.as_ref()?.look();let kind=match state{State::Betting=>1u8,State::Playing=>2,State::Result{..}=>3,_=>4};
    if self.was!=Some(kind){
       if kind==1{self.laid=false;self.walk.clear();self.bets.clear();self.presses=0;self.rounds=self.rounds.wrapping_add(1)}
       self.was=Some(kind);self.next=later(t,match kind{1=>900+self.roll(900),2=>700+self.roll(900),_=>300});return None
    }
    match state{
       State::Betting=>{
          // a table that never starts is left alone for a while
          self.presses+=1;if self.presses>400{self.stop(t);self.rest=later(t,20_000);return None}
          if !self.laid{self.laid=true;self.slip()}
          if !self.walk.is_empty(){let n=self.walk.remove(0);let aside=matches!(self.trial.game,Some(Game::G0(_)));if n==Nav::Select||aside{self.does(2,t)}
             // one more chip on the same number comes at once; before he bets on another one his hand goes home. Until 30 December 2026 he laid a bet every half second, and his arm shot to and fro
             let on=self.walk.first()==Some(&Nav::Select);self.next=later(t,match n{_ if aside=>1150+self.roll(300),Nav::Select if on=>430+self.roll(200),Nav::Select=>2100+self.roll(1200),_=>60});return Some(n)}
          if let Some(&want)=self.bets.first(){
             if cursor!=want{self.next=later(t,30);return Some(if cursor<want{Nav::Down}else{Nav::Up})}
             self.bets.remove(0);self.does(2,t);let on=self.bets.first().is_none_or(|&n|n==want);self.next=later(t,if on{520+self.roll(420)}else{1500+self.roll(800)});return Some(Nav::Select)
          }
          self.next=later(t,1500+self.roll(1400));Some(Nav::Go)
       }
       State::Playing=>{
          let asked=self.trial.bj_action().is_some_and(|a|a.asked);let want=self.decide();let hit=want==0&&!asked;if cursor!=want{self.next=later(t,70);return Some(if cursor<want{Nav::Down}else{Nav::Up})}
          self.does(match self.at.map(|a|FLOOR[a.0].game){Some(4|5|6|7)=>if hit{12}else{2},_=>if hit{4}else if asked&&want>0{2}else{6}},t);
          self.next=later(t,1100+self.roll(1200));Some(Nav::Select)
       }
       _=>{self.next=later(t,200);None}
    }
 }
 /// His bets for this round. From the second round on they are often the same as before.
 fn slip(&mut self){
    let again=self.rounds>1&&self.roll(3)>0;let mut walk=Vec::new();let mut bets=Vec::new();
    match self.trial.game.as_ref(){
       // roulette: from number to number over the layout, some of them more than one chip
       Some(Game::G2(_)|Game::G9(_))=>if again{walk.push(Nav::Go)}
          else{walk=self.at_the_wheel()},
       // craps: the pass line, and now and then the next bet beside it
       Some(Game::G3(_))=>if again{walk.push(Nav::Go)}else{for _ in 0..1+self.roll(3){bets.push(0)}},
       // baccarat: Player or Banker, seldom the Tie, and now and then a Panda or a Dragon
       Some(Game::G1(_)|Game::G13(_))=>if again{walk.push(Nav::Go)}
          else{let side=if self.roll(9)==0{2}else{self.roll(2) as usize};for _ in 0..1+self.roll(3){bets.push(side)}if self.roll(3)==0{bets.push(3+self.roll(2) as usize)}},
       // blackjack downstairs: the sevens on the red sensor, the three card bonus, both or neither
       Some(Game::G0(s))=>{let had=s.extra();if !again{if (self.roll(5)<3)!=(had[0]>0){walk.push(Nav::Right)}if had[1]==0{if self.roll(2)==0{walk.push(Nav::Left)}}else if self.roll(2)==0{for _ in 0..if had[1]<10{3}else if had[1]<25{2}else{1}{walk.push(Nav::Left)}}}},
       Some(Game::G4(_))=>if again{walk.push(Nav::Go)}else{bets.push(0);if self.roll(3)==0{bets.push(1)}if self.roll(2)==0{bets.push(2)}},
       // Hold'em: he buys in when his chips are gone, and otherwise only asks for the next hand
       Some(Game::G5(s))=>if !resort_games::table::TableGame::can_start_empty(&s.game){bets.push(0)},
       _=>{}
    }
    self.walk=walk;self.bets=bets;
 }
 /// One or two places of the layout that he reaches from his chair, a chip or two on each. Until 31 December 2026 the arrows went where they liked: from the chair at the end of the table nearly
 /// every number was farther off than his arm is long, and it shot over the felt and back, stretched to its full length, with every chip (the owner: "his arm goes crazy when he's placing bets").
 fn at_the_wheel(&mut self)->Vec<Nav>{
    let Some((site,k))=self.at else{return vec![]};let Some((_,mut here))=self.trial.game.as_ref().map(|g|g.look()) else{return vec![]};
    let spots=if matches!(self.trial.game,Some(Game::G2(_))){resort_games::roulette::SPOT_COUNT}else{resort_games::single::SPOT_COUNT};
    let near=std::str::from_utf8(FLOOR[site].code).map_or(vec![],|c|crate::display::in_reach(c,PLACES[k].n,spots));if near.is_empty(){return vec![]}
    let mut walk=vec![];for _ in 0..1+self.roll(2){let to=near[self.roll(near.len() as u32) as usize];if let Some(way)=arrows(here,to,spots){walk.extend(way);for _ in 0..1+self.roll(2){walk.push(Nav::Select)}here=to}}walk
 }
 /// Which of the choices he takes: plain good play, now and then a little braver.
 fn decide(&mut self)->usize{
    let r=self.roll(100);
    let stands=|cards:&[u8],up:Option<u8>|{let c=resort_games::blackjack::count(cards);let u=up.map_or(10,resort_games::blackjack::value);
       if c.soft{c.total>=18}else if c.total>=17{true}else if c.total>=13{(2..=6).contains(&u)}else if c.total==12{(4..=6).contains(&u)}else{false}};
    macro_rules! bj{($s:ident)=>{{let g=&$s.game.inner;if g.asking(){return usize::from(r<18&&!g.even_money()||r<50&&g.even_money())}g.hands().get(g.active()).map_or(1,|h|usize::from(stands(h.cards.as_slice(),g.dealer().first().copied())))}}}
    match self.trial.game.as_ref(){
       Some(Game::G0(s))=>bj!(s),Some(Game::G10(s))=>bj!(s),Some(Game::G11(s))=>bj!(s),Some(Game::G12(s))=>bj!(s),
       // Ultimate: he plays like the others at the table (uth_table.rs): four times before the board, twice after three cards, once at the end, or he folds
       Some(Game::G4(s))=>{use resort_games::uth::Street;let g=&s.game.inner;let mut b=[0u8;5];let n=s.game.shown();b[..n].copy_from_slice(&g.board[..n]);let w=crate::display::moves_of(g.player,&b);
          match g.street{Street::Preflop=>if w==Some(0){2}else{0},Street::Flop=>usize::from(w==Some(1)),Street::River=>usize::from(w==Some(3)),_=>0}}
       _=>0
    }
 }
}
impl Game{
 /// In which part of the round it is, and which choice he is on.
 /// What the hand that is just over has brought, as long as the table says so.
 pub(crate) fn outcome(&self)->Option<i64>{macro_rules! s{($($v:ident),*)=>{match self{$(Self::$v(s)=>matches!(s.state,State::Result{..}).then(||resort_games::table::TableGame::net(&s.game))),*}}}s!(G0,G1,G2,G3,G4,G5,G6,G7,G8,G9,G10,G11,G12,G13)}
 fn look(&self)->(State,usize){macro_rules! s{($($v:ident),*)=>{match self{$(Self::$v(s)=>(s.state,s.picked())),*}}}s!(G0,G1,G2,G3,G4,G5,G6,G7,G8,G9,G10,G11,G12,G13)}
}
#[cfg(test)]
mod demo_tests{
 use super::*;
 fn site(c:&[u8])->usize{FLOOR.iter().position(|s|s.code==c).unwrap()}
 #[test]fn the_tables_around_him_play_one_after_another_and_none_twice(){
    let p=Player{who:Id(1,1),p:[78.,3.,7.03],can_talk:true,f:[1.,0.]};let mut now=[None;6];let mut asked=0;
    for _ in 0..6{let before=now;now=seats_around(Some(p),&[b"06"],now,true,&mut |_|{asked+=1;true});assert_eq!(now.iter().flatten().count(),before.iter().flatten().count()+1,"one more each time");}
    let codes:Vec<&[u8]>=now.iter().flatten().map(|&i|FLOOR[i].code).collect();let mut once=codes.clone();once.sort();once.dedup();assert_eq!(once.len(),6,"{codes:?}");
    assert!(!codes.contains(&b"06".as_slice()),"the table that plays for him is his");assert!(codes.iter().all(|c|around(c)),"{codes:?}");
    // the nearest first; a wheel, the dice and the poker tables never
    assert_eq!(FLOOR[now[0].unwrap()].code,b"10");for c in [b"07".as_slice(),b"08",b"04",b"13",b"16",b"F1",b"T01"]{assert!(!around(c))}
    // nothing changes while he stands there
    assert_eq!(seats_around(Some(p),&[b"06"],now,true,&mut |_|true),now);assert!(asked>=6);
    // the table he sits down at is given up at once, and upstairs is another room
    let k=now.iter().position(|q|q.map(|i|FLOOR[i].code)==Some(b"10")).unwrap();let after=seats_around(Some(p),&[b"10"],now,true,&mut |_|false);assert_eq!(after[k],None);assert_eq!(after.iter().flatten().count(),5);
    let up=Player{p:[80.,2.,12.03],..p};let above=seats_around(Some(up),&[],now,true,&mut |_|true);assert_eq!(above.iter().flatten().count(),1);assert!(matches!(FLOOR[above.iter().flatten().next().copied().unwrap()].code,b"T02"|b"T03"|b"T04"|b"T05"|b"T06"));
    assert_eq!(seats_around::<6>(None,&[],now,true,&mut |_|true),[None;6]);
    // between two looks nothing begins, and what plays goes on
    assert_eq!(seats_around::<6>(Some(p),&[],[None;6],false,&mut |_|true),[None;6]);assert_eq!(seats_around(Some(p),&[b"06"],now,false,&mut |_|true),now);
    // a table without its dealer or a guest waits, and the next one plays
    let first=seats_around::<6>(Some(p),&[],[None;6],true,&mut |i|i!=site(b"06"));assert_eq!(first[0],Some(site(b"10")));
 }
 #[test]fn a_stage_beside_him_plays_only_the_table_it_is_told(){
    let p=Player{who:Id(1,1),p:[71.4,5.,7.03],can_talk:true,f:[1.,0.]};let mut d=Demo::beside();
    d.tick(Some(p),1000,&mut |_|true,&mut |_,_,_|true);assert!(!d.on(),"nothing is told yet");
    d.pin(Some(site(b"09")));d.tick(Some(p),2000,&mut |_|true,&mut |_,_,_|true);assert_eq!(d.table(),Some(b"09".as_slice()));
    // far away it goes on, until it is told otherwise
    let far=Player{p:[120.,60.,7.03],..p};d.tick(Some(far),3000,&mut |_|true,&mut |_,_,_|true);assert_eq!(d.table(),Some(b"09".as_slice()));
    d.pin(Some(site(b"10")));d.tick(Some(far),4000,&mut |_|true,&mut |_,_,_|true);assert_ne!(d.table(),Some(b"09".as_slice()));
    d.tick(Some(far),6000,&mut |_|true,&mut |_,_,_|true);assert_eq!(d.table(),Some(b"10".as_slice()));
    d.pin(None);d.tick(Some(far),7000,&mut |_|true,&mut |_,_,_|true);assert!(!d.on());
 }
 #[test]fn wheel_observer_knows_both_end_seats_before_first_bet(){
    assert!(crate::display::Did::of(0).is_none());
    let mut checked=0;
    for (site,s) in FLOOR.iter().enumerate().filter(|(_,s)|matches!(s.code,b"07"|b"08"|b"T01")){
        for (k,seat) in PLACES.iter().enumerate().filter(|(_,v)|v.site==site){
            let mut d=Demo::default();let t=5000;
            assert!(d.begin(site,k,t));
            let expected=if matches!(seat.n,1|4){
                checked+=1;
                for phase in [0,400,900]{assert!(crate::actions03::guest(s.code,seat.n,0,phase).is_none())}
                Some((s.code,seat.n,0,t))
            }else{None};
            assert_eq!(d.id(),Some(s.code));assert_eq!(d.act(),expected);
            assert_eq!(d.next,t+1200);assert_eq!(d.presses,0);assert!(!d.laid);
            let prior=d.dice;
            assert!(d.press(t+1199).is_none());assert_eq!(prior,d.dice);
            assert_eq!(d.act(),expected);
            d.does(2,t+2300);assert_eq!(d.act(),Some((s.code,seat.n,2,t+2300)));
            d.stop(t+3300);assert!(d.act().is_none());assert!(d.id().is_none());
        }
    }
    assert_eq!(checked,6);
 }
 #[test]fn wheel_observer_never_seeds_other_demos(){
    let mut checked=0;
    for (site,s) in FLOOR.iter().enumerate().filter(|(_,s)|s.min!=0&&!matches!(s.code,b"07"|b"08"|b"T01"|b"F1")){
        let k=PLACES.iter().position(|v|v.site==site).unwrap();
        let mut d=Demo::default();assert!(d.begin(site,k,5000));assert!(d.act().is_none());
        assert_eq!(d.next,6200);checked+=1;
    }
    assert!(checked>0);
 }

 /// The plugin's turn has a small stack: a table and its guest must not weigh more than the table he plays at himself.
 #[test]fn it_fits_the_script_s_stack(){
    let (g,t,d,f)=(core::mem::size_of::<Game>(),core::mem::size_of::<Trial>(),core::mem::size_of::<Demo>(),core::mem::size_of::<economy::Session>());
    println!("game {g} trial {t} purse {f} demo {d}");assert!(d<=t+f+512&&d<24_000,"{d}");
 }
 /// He stands in front of a table; its dealer is there and one chair is taken: the table plays round after round by itself.
 #[test]fn every_table_plays_by_itself_and_stops_when_he_wants_to_play(){
    // The Final Table waits for him
    for (i,s) in FLOOR.iter().enumerate().filter(|(_,s)|s.min!=0&&s.code!=b"F1"){
       let mut d=Demo::default();let p=Player{who:Id(12,6),p:[s.at[0]+0.4,s.at[1]+0.3,s.at[2]],can_talk:true,f:[1.,0.]};let k=(0..PLACES.len()).find(|&k|PLACES[k].site==i).unwrap();let n=PLACES[k].n;
       let mut states=std::collections::HashSet::new();let mut t=5000u32;
       while t<5000+420_000{
          d.tick(Some(p),t,&mut |c|c==s.code,&mut |c,m,_|c==s.code&&(m==n||poker(c)&&m!=4));
          if let Some(Game::G5(g))=&d.trial.game{let e=((4+6-n)%6) as usize;assert!(g.game.inner.phase==resort_games::holdem::Phase::Idle||g.game.seats[e].folded&&g.game.seats[e].stack==0&&g.game.seats[e].won==0,"cards for an empty chair")}
          if let Some(g)=&d.trial.game{states.insert(match g.look().0{State::Betting=>1,State::Playing=>2,State::Revealing{..}=>3,State::Result{..}=>4,_=>0});}
          t+=20;
       }
       let name=String::from_utf8_lossy(s.code).into_owned();
       assert!(d.on()&&d.id()==Some(s.code),"{name} does not play");assert!(d.rounds>=6,"{name}: only {} rounds in seven minutes",d.rounds);assert!(states.contains(&1)&&states.contains(&4),"{name} {states:?}");
       println!("{name}: {} rounds, states {states:?}",d.rounds);
       d.tick(None,t,&mut |_|true,&mut |_,_,_|true);assert!(!d.on()&&d.id().is_none());
       // not at once again, and without a dealer or a guest not at all
       d.tick(Some(p),t+20,&mut |_|true,&mut |_,_,_|true);assert!(!d.on());
       for a in 0..200{d.tick(Some(p),t+2000+a*20,&mut |_|false,&mut |_,_,_|true);assert!(!d.on());}
       for a in 0..200{d.tick(Some(p),t+8000+a*20,&mut |_|true,&mut |_,_,_|false);assert!(!d.on());}
    }
 }
 /// Hold'em with the dealer's scene and everybody's own hands: each move is done once by the one who made it, chips and cards never
 /// leap, and what lies there adds up.
 #[test]fn everybody_plays_his_own_hand_of_poker(){
    use crate::display::{Did,Prop,Show,Thing,CLOCK_HELD as HELD};
    for code in [&b"13"[..],b"15"]{
       let (i,s)=FLOOR.iter().enumerate().find(|(_,s)|s.code==code).unwrap();
       let mut d=Demo::default();let p=Player{who:Id(12,6),p:[s.at[0]+0.4,s.at[1]+0.3,s.at[2]],can_talk:true,f:[1.,0.]};let k=(0..PLACES.len()).find(|&k|PLACES[k].site==i).unwrap();let n=PLACES[k].n;
       let mut show=Show::default();let mut t=5000u32;let mut count=std::collections::HashMap::<&str,usize>::new();let mut last=std::collections::HashMap::<u32,(Thing,[f32;3])>::new();let mut worst=(0f32,0u32,0u32);let mut sound=0;let mut streets=0;let mut row:Vec<(u32,u8)>=vec![];let mut close=vec![];
       while t<5000+300_000{
          HELD.with(|h|h.set(show.holds()));
          if show.busy(){d.next=later(t,250)}d.tick(Some(p),t,&mut |c|c==s.code,&mut |c,m,_|c==s.code&&(m==n||m!=4));
          if let Some(g)=&d.trial.game{
             let v=g.show_state(&FLOOR[d.trial.active.unwrap()],d.trial.level);let mut out:Vec<Prop>=vec![];let st=show.turn(&v,None,t as f64,n,&mut out);assert!(st.is_some());
             for (c,did,at) in show.deeds(){assert!((1..=6).contains(&c)&&c!=4,"chair {c}");assert!(at.0.hypot(at.1)<1.3);*count.entry(match did{Did::Bet=>"bet",Did::Knock=>"knock",Did::Fold=>"fold",Did::Peek=>"peek",Did::Shove=>"shove",Did::Draw=>"draw",_=>"other"}).or_default()+=1;row.push((t,c));
                // two gestures of one man must not cut each other short
                if let Some(o)=row.iter().rev().skip(1).find(|o|o.1==c){if t-o.0<700{close.push((t-o.0,c))}}}
             show.sounds(|_,_|sound+=1);
             let mut names=std::collections::HashSet::new();for q in &out{assert!(names.insert(q.key),"{:x} twice",q.key);assert!(q.at.iter().chain(&q.turn).all(|x|x.is_finite()));
                if let Some((th,o))=last.get(&q.key){let l=(0..3).map(|i|(o[i]-q.at[i]).powi(2)).sum::<f32>().sqrt();if *th==q.thing&&l>worst.0{worst=(l,q.key,t)}}}
             streets=streets.max(out.iter().filter(|q|matches!(q.thing,Thing::Card(c) if c!=0)).count());
             last=out.iter().map(|q|(q.key,(q.thing,q.at))).collect();
          }
          t+=16;
       }
       HELD.with(|h|h.set(false));
       println!("{}: {} rounds in five minutes, {count:?}, sounds {sound}, most cards face up {streets}, longest step {:.0} mm (thing {:x} at {}), quick after each other {close:?}",String::from_utf8_lossy(code),d.rounds,worst.0*1000.,worst.1,worst.2);
       assert!(d.rounds>=3);for w in ["bet","knock","fold","peek","draw"]{assert!(count.get(w).copied().unwrap_or(0)>=2,"{w}: {count:?}")}assert!(worst.0<0.12);assert!(close.len()<4);
    }
 }
 /// Ultimate, round after round with two others at the table: who checks taps, who plays has his cards under the chips, who folds tosses them up beside
 /// Trips; nothing leaps, and what lies there adds up.
 #[test]fn everybody_plays_his_own_hand_of_ultimate(){
    use crate::display::{Did,Prop,Show,Thing,Cloth,SITTING,CLOCK_HELD as HELD,moves51::{uth_seat,PRINTS}};
    let (i,s)=FLOOR.iter().enumerate().find(|(_,s)|s.code==b"16").unwrap();let film=std::env::var("UTH_FILM").ok();let mut lines=String::new();
    let mut d=Demo::default();d.dice^=std::env::var("UTH_SEED").ok().and_then(|x|x.parse().ok()).unwrap_or(0u64).wrapping_mul(0x5851_F42D);
    let p=Player{who:Id(12,6),p:[s.at[0]+0.4,s.at[1]+0.3,s.at[2]],can_talk:true,f:[1.,0.]};let k=(0..PLACES.len()).find(|&k|PLACES[k].site==i&&PLACES[k].n==3).unwrap();assert_eq!(PLACES[k].n,3);
    SITTING.store(0b100011,std::sync::atomic::Ordering::Relaxed);let c16=Cloth::of("16").unwrap();
    let mut show=Show::default();let mut t=5000u32;let mut count=std::collections::HashMap::<&str,usize>::new();let mut last=std::collections::HashMap::<u32,(Thing,[f32;3])>::new();let mut worst=(0f32,0u32,0u32);let mut sound=0;let mut row:Vec<(u32,u8,Did)>=vec![];let mut close=vec![];
    let mut played:Vec<(u32,u8)>=vec![];let mut thrown:Vec<(u32,u8)>=vec![];let (mut tucked,mut tossed)=(0,0);let mut wait=0u32;let mut waits=vec![];let mut was=0u8;let mut began=0;let mut rounds=vec![];
    while t<5000+420_000{
       HELD.with(|h|h.set(show.holds()));
       if show.busy(){d.next=later(t,250)}d.tick(Some(p),t,&mut |c|c==s.code,&mut |c,m,_|c==s.code&&m==3);
       if let Some(g)=&d.trial.game{
          let v=g.show_state(&FLOOR[d.trial.active.unwrap()],d.trial.level);let q=g.secret(&v);let mut out:Vec<Prop>=vec![];let st=show.turn(&v,q.as_ref(),t as f64,3,&mut out);assert!(st.is_some());
          let part=match v.state{State::Betting=>1u8,State::Playing=>2,State::Result{..}=>3,_=>4};if part==2&&was==1{began=t}if part==1&&was==3{rounds.push(t-began)}was=part;
          if part==2{if show.busy(){wait+=16}else if wait>0{waits.push(wait);wait=0}}
          let own=|q:&Prop|{let (x,y,z)=c16.own(q.at);[x,y,z]};
          for (c,did,at) in show.deeds(){assert!(matches!(c,1|2|3|6),"chair {c}");assert!(at.0.hypot(at.1)<1.3);*count.entry(match did{Did::Bet=>"bet",Did::Check=>"tap",Did::Play=>"play",Did::Toss=>"toss",Did::Peek=>"peek",Did::Fetch=>"fetch",Did::Draw=>"draw",_=>"other"}).or_default()+=1;
             if let Some(o)=row.iter().rev().find(|o|o.1==c){let need=match o.2{Did::Play=>2000,Did::Fetch=>1400,Did::Peek=>1500,Did::Check=>900,Did::Bet=>720,_=>900};if t-o.0<need{close.push((t-o.0,c,o.2,did))}}row.push((t,c,did));
             if did==Did::Play{played.push((t,c))}if did==Did::Toss{thrown.push((t,c))}}
          // a moment after he has played: two cards on their faces under his chips; after he has thrown them: beside Trips, toward the dealer
          played.retain(|&(at,c)|{if t<at+2200{return true}let ring=PRINTS[c as usize-1][3];let near=|q:&&Prop,r:f32|{let o=own(q);(o[0]-ring.0).hypot(o[1]-ring.1)<r};
             let cards:Vec<_>=out.iter().filter(|q|matches!(q.thing,Thing::Card(_))).filter(|q|near(q,0.05)).collect();let chips:Vec<_>=out.iter().filter(|q|matches!(q.thing,Thing::Chips(..))).filter(|q|near(q,0.02)).collect();
             assert_eq!(cards.len(),2,"chair {c}: his cards are not under his chips");assert!(!chips.is_empty(),"chair {c}: no chips on Play");let low=chips.iter().map(|q|own(q)[2]).fold(9f32,f32::min);assert!(cards.iter().all(|q|own(q)[2]<low),"the cards lie on the chips");tucked+=1;false});
          thrown.retain(|&(at,c)|{if t<at+1300{return true}let spot=uth_seat(c)[4];let trips=PRINTS[c as usize-1][2];let l:Vec<_>=out.iter().filter(|q|matches!(q.thing,Thing::Card(_))).map(own).filter(|o|(o[0]-spot.0).hypot(o[1]-spot.1)<0.05).collect();
             assert_eq!(l.len(),2,"chair {c}: his cards did not fly to the dealer");let his=uth_seat(c)[0];let far=|x:f32,y:f32|(x-his.0).hypot(y-his.1);assert!(l.iter().all(|o|far(o[0],o[1])>far(trips.0,trips.1)+0.02),"they lie behind Trips: {l:?}");tossed+=1;false});
          show.sounds(|_,_|sound+=1);
          let mut names=std::collections::HashSet::new();for q in &out{assert!(names.insert(q.key),"{:x} twice",q.key);assert!(q.at.iter().chain(&q.turn).all(|x|x.is_finite()));assert!(own(q)[2]>-0.002,"{:x} in the table {:?}",q.key,own(q));
             if let Some((th,o))=last.get(&q.key){let l=(0..3).map(|i|(o[i]-q.at[i]).powi(2)).sum::<f32>().sqrt();if *th==q.thing&&l>worst.0{worst=(l,q.key,t)}}}
          last=out.iter().map(|q|(q.key,(q.thing,q.at))).collect();
          if film.is_some()&&t%48<16{for q in &out{let o=own(q);let (a,b)=match q.thing{Thing::Card(c)=>(1,c as u32),Thing::Chips(v,p)=>(2,v as u32*16+p as u32),_=>(3,0)};lines+=&format!("{t} {} {a} {b} {:.4} {:.4} {:.4} {:.3} {:.3} {:.3}\n",q.key,o[0],o[1],o[2],q.turn[0],q.turn[1],q.turn[2]-c16.heading(0.,1.));}
             let st=st.unwrap();for h in st.hands{lines+=&format!("{t} 0 9 0 {:.4} {:.4} {:.4} 0 0 0\n",-h.at[0]*-1.,h.at[1],h.at[2]);}}
       }
       t+=16;
    }
    HELD.with(|h|h.set(false));SITTING.store(0,std::sync::atomic::Ordering::Relaxed);if let Some(f)=film{std::fs::write(f,lines).unwrap()}
    let mean=|l:&[u32]|l.iter().sum::<u32>() as f32/l.len().max(1) as f32/1000.;
    println!("{} rounds in seven minutes, {count:?}, under the chips {tucked}, tossed {tossed}, sounds {sound}, longest step {:.0} mm (thing {:x} at {}), he waits {:.1} s for his turn, a round takes {:.1} s, quick after each other {close:?}",d.rounds,worst.0*1000.,worst.1,worst.2,mean(&waits),mean(&rounds));
    assert!(d.rounds>=8);for w in ["bet","tap","play","toss","peek","fetch","draw"]{assert!(count.get(w).copied().unwrap_or(0)>=2,"{w}: {count:?}")}assert!(tucked>=8&&tossed>=2);assert!(worst.0<0.14,"{worst:?}");assert!(close.len()<4,"{close:?}");
 }
 #[test]fn it_follows_him_from_table_to_table_and_ends_behind_him(){
    let mut d=Demo::default();let a=FLOOR.iter().position(|s|s.code==b"05").unwrap();let b=FLOOR.iter().position(|s|s.code==b"08").unwrap();let mut t=1000;
    let at=|q:V|Player{who:Id(12,6),p:q,can_talk:true,f:[1.,0.]};let mut seen=Vec::new();let steps=900;
    for i in 0..=steps{let k=i as f32/steps as f32;let q=[FLOOR[a].at[0]+(FLOOR[b].at[0]-FLOOR[a].at[0])*k,FLOOR[a].at[1]+1.2,7.03];
       d.tick(Some(at(q)),t,&mut |_|true,&mut |_,_,_|true);if let Some(c)=d.id(){if seen.last()!=Some(&c){seen.push(c)}}t+=20}
    assert!(seen.len()>=2&&seen.len()<=6,"{seen:?}");
    for _ in 0..200{d.tick(Some(at([60.,14.,7.03])),t,&mut |_|true,&mut |_,_,_|true);t+=20}
    assert!(d.id().is_none_or(|c|{let s=FLOOR.iter().find(|s|s.code==c).unwrap();gap(s.at,[60.,14.,7.03]).sqrt()<ENDS}));
 }
}

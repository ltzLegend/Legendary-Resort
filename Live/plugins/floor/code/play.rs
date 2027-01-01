//! In-world routing for Scarsz sessions. One actor, one open seat and one balance at a time.
use super::*;
use resort_games::{core_lib::{Bank,LogLine},table::{Session,Seat,TableHost,Nav,Panel},
 slots::{classic::ClassicSlot,video::VideoSlot,themes},videopoker::VideoPoker,holdem};
#[cfg(test)]const BAR_PILOT:V=[49.96,-3.23,12.03];
#[cfg(test)]const JACK:V=[71.43,8.68,7.03];
struct Site {code:&'static [u8],at:V,game:u8,min:u32,title:Text}
include!("sites41.rs");
fn here(i:usize,p:Player,keep:bool)->bool{
    let at=FLOOR[i].at;
    p.can_talk && p.who.valid() && (p.p[2]-at[2]).abs()<0.58
       && gap(p.p,at)<square(if keep{2.25}else{1.08})
}
include!("table_access.rs");
#[cfg(test)] mod access_tests { include!("access_tests.rs"); }
struct Host<'a>{bank:economy::Purse<'a>,time:u32,key:Option<Nav>,table:bool,quiet:bool}
impl Bank for Host<'_>{
    fn balance(&mut self)->Option<i64>{self.bank.balance()}
    fn take(&mut self,n:u32)->bool{self.bank.take(n)}
    fn pay(&mut self,n:u32)->bool{self.bank.pay(n)}
}
impl TableHost for Host<'_>{
    fn now_ms(&mut self)->u32{self.time}
    fn log(&mut self,_:&LogLine){}
    fn notice(&mut self,_:&LogLine){}
    fn offer(&mut self,_:Option<&LogLine>){}
    fn offer_taken(&mut self)->bool{false}
    fn nav(&mut self)->Option<Nav>{self.key.take()}
    // Walking away is a real end-of-round event.
    fn seat_lock(&mut self){#[cfg(not(test))] if !self.quiet{crate::focus::capture()}}
    fn hold_saves(&mut self){economy::hold()}
    fn draw(&mut self,p:&Panel){
        #[cfg(not(test))]crate::display::capture(p);
        #[cfg(test)]assert!(p.n_rows<=p.rows.len() && self.balance().is_some());
    }
}
#[path="bj_reveal.rs"] mod bj_reveal;
#[path="uth_shown.rs"] mod uth_shown;
#[cfg(test)] mod uth_runtime_tests{include!("uth_runtime_tests.rs");}
enum Game{G0(Session<bj_reveal::Reveal<resort_games::blackjack::Blackjack>>),
G1(Session<resort_games::baccarat::Baccarat>),
G2(Session<resort_games::roulette::Roulette>),
G3(Session<resort_games::craps::Craps>),
G4(Session<uth_shown::Shown>),
G5(Session<paced::Paced>),
G6(Session<ClassicSlot>),
G7(Session<VideoSlot>),
G8(Session<VideoPoker>),
G9(Session<resort_games::single::Roulette>),
G10(Session<bj_reveal::Reveal<resort_games::bj100::Blackjack>>),
G11(Session<bj_reveal::Reveal<resort_games::bj500::Blackjack>>),
G12(Session<bj_reveal::Reveal<resort_games::bj1000::Blackjack>>),
G13(Session<resort_games::salon_bac::Baccarat>)}
impl Game{
 fn seat(&mut self)->&mut dyn Seat{match self{
Self::G0(s)=>s,
Self::G1(s)=>s,
Self::G2(s)=>s,
Self::G3(s)=>s,
Self::G4(s)=>s,
Self::G5(s)=>s,
Self::G6(s)=>s,
Self::G7(s)=>s,
Self::G8(s)=>s,
Self::G9(s)=>s,
Self::G10(s)=>s,
Self::G11(s)=>s,
Self::G12(s)=>s,
Self::G13(s)=>s,
}}
 fn make(k:u8,seed:u64)->Self{use resort_games::*;match k{
0=>Self::G0(Session::new(bj_reveal::Reveal::new(blackjack::Blackjack::new(seed)))),
1=>Self::G1(Session::new(baccarat::Baccarat::new(seed))),
2=>Self::G2(Session::new(roulette::Roulette::new(seed))),
3=>Self::G3(Session::new(craps::Craps::new(seed))),
4=>Self::G4(Session::new(uth_shown::Shown::new(uth::Uth::new(seed)))),
5=>Self::G5(Session::new(paced::Paced::new(holdem::Holdem::new(&holdem::LOW,seed),true))),
6=>Self::G5(Session::new(paced::Paced::new(holdem::Holdem::new(&holdem::MIDDLE,seed),true))),
7=>Self::G5(Session::new(paced::Paced::new(holdem::Holdem::new(&holdem::HIGH,seed),true))),
8=>Self::G6(Session::new(ClassicSlot::new(themes::CLASSIC_MAIN[0],seed))),
9=>Self::G6(Session::new(ClassicSlot::new(themes::CLASSIC_MAIN[1],seed))),
10=>Self::G6(Session::new(ClassicSlot::new(themes::CLASSIC_MAIN[2],seed))),
11=>Self::G6(Session::new(ClassicSlot::new(themes::CLASSIC_MAIN[3],seed))),
12=>Self::G7(Session::new(VideoSlot::new(themes::VIDEO_MAIN[0],seed))),
13=>Self::G7(Session::new(VideoSlot::new(themes::VIDEO_MAIN[1],seed))),
14=>Self::G7(Session::new(VideoSlot::new(themes::VIDEO_MAIN[2],seed))),
15=>Self::G7(Session::new(VideoSlot::new(themes::VIDEO_MAIN[3],seed))),
16=>Self::G8(Session::new(VideoPoker::new(&videopoker::JACKS_8_5_DOLLAR,seed))),
17=>Self::G8(Session::new(VideoPoker::new(&videopoker::DEUCES_WILD_DOLLAR,seed))),
18=>Self::G8(Session::new(VideoPoker::new(&videopoker::DOUBLE_DOUBLE_DOLLAR,seed))),
19=>Self::G6(Session::new(ClassicSlot::new(themes::CLASSIC_HIGH[0],seed))),
20=>Self::G6(Session::new(ClassicSlot::new(themes::CLASSIC_HIGH[1],seed))),
21=>Self::G6(Session::new(ClassicSlot::new(themes::CLASSIC_HIGH[2],seed))),
22=>Self::G6(Session::new(ClassicSlot::new(themes::CLASSIC_HIGH[3],seed))),
23=>Self::G7(Session::new(VideoSlot::new(themes::VIDEO_HIGH[0],seed))),
24=>Self::G7(Session::new(VideoSlot::new(themes::VIDEO_HIGH[1],seed))),
25=>Self::G7(Session::new(VideoSlot::new(themes::VIDEO_HIGH[2],seed))),
26=>Self::G7(Session::new(VideoSlot::new(themes::VIDEO_HIGH[3],seed))),
27=>Self::G8(Session::new(VideoPoker::new(&videopoker::JACKS_9_6_FIVE,seed))),
28=>Self::G9(Session::new(single::Roulette::new(seed))),
29=>Self::G10(Session::new(bj_reveal::Reveal::new(bj100::Blackjack::new(seed)))),
30=>Self::G11(Session::new(bj_reveal::Reveal::new(bj500::Blackjack::new(seed)))),
31=>Self::G12(Session::new(bj_reveal::Reveal::new(bj1000::Blackjack::new(seed)))),
32=>Self::G13(Session::new(salon_bac::Baccarat::new(seed))),
33=>Self::G5(Session::new(paced::Paced::new(crate::final41::open(seed),true))),
_=>unreachable!()}}
}
pub struct Trial{/** at The Final Table the hands follow by themselves once he has begun; since when the table waits; what the book was told last */onward:bool,wait:Option<u32>,told:u32,/** he gets up when this hand is over */leaving:bool,/** nobody sits here: a table that plays for the eye (demo.rs) */quiet:bool,/** how long the table's own clock stood still for the dealer, and when it was last looked at */lag:u32,seen:u32,level:u32,live_controls:bool,/** every chair of this table was taken when he asked, and since when he is told so */full:Option<(usize,u32)>,place:Option<usize>,at_place:bool,invited_place:Option<usize>,game:Option<Game>,invited:Option<usize>,owner:Id,active:Option<usize>}
pub const EMPTY:Trial=Trial{onward:false,wait:None,told:0,leaving:false,quiet:false,lag:0,seen:0,level:0,live_controls:!cfg!(test),full:None,place:None,at_place:false,invited_place:None,game:None,invited:None,owner:Id(0,0),active:None};
impl Trial{
    pub fn reset(&mut self){self.onward=false;self.wait=None;self.told=0;self.leaving=false;self.lag=0;self.level=0;self.game=None;self.invited=None;self.invited_place=None;self.active=None;self.place=None;self.at_place=false}
    pub fn handles(&self,p:Player)->bool{self.active.is_some()||target(p).is_some()}
    pub fn ready(&self,p:Player)->bool{
        self.owner==p.who && (self.active.is_some()||self.invited.is_some() && self.invited==target(p))
    }
    pub fn busy_seat(&self,p:Player,patrons:&players::Players)->bool{
        if self.active.is_some(){return false}
        let Some(location)=target(p) else{return false};
        patrons.busy(FLOOR[location].code)
    }
    pub fn clear_prompt(&mut self){self.invited=None;self.invited_place=None}
    pub fn seated(&self)->bool{self.active.is_some()}
    /// The number of his chair or place at the rail.
    pub fn place_no(&self)->Option<u8>{self.place.map(|i|PLACES[i].n)}
    /// What the hand that is just over has brought him, while the table shows it.
    pub fn outcome(&self)->Option<i64>{self.game.as_ref().and_then(|g|g.outcome())}
    #[cfg(test)] pub fn frame(&mut self,funds:&mut economy::Session,p:Player,t:u32,c:Cmd)->Option<Bar>{self.step(funds,p,t,c,None)}
    #[cfg(test)]
    pub fn step(&mut self,funds:&mut economy::Session,p:Player,t:u32,c:Cmd,nav:Option<Nav>)->Option<Bar>{
        self.on_floor(funds,p,t,c,nav,&[])
    }
    pub fn on_floor(&mut self,funds:&mut economy::Session,p:Player,t:u32,c:Cmd,nav:Option<Nav>,occupied:&[V])->Option<Bar>{
        if self.owner!=p.who{self.reset();self.owner=p.who}
        let Some(site)=self.active.or_else(||target(p)) else{self.clear_prompt();return None};
        let location=&FLOOR[site];let table=location.min!=0;
        // Ultimate always pairs an Ante with an equal Blind.
        let tourney=location.code==b"F1";let needed=if location.code==b"16"{location.min*2}else if tourney{crate::final41::costs()}else{location.min};
        let entering=self.active.is_none();
        if entering {
            let direct=if table{local_place(p,Some(site))}else{None};
            let open=self.invited==Some(site) && self.invited_place==direct && c==Cmd::Talk;
            self.invited_place=direct;
            self.invited=Some(site);
            let title=location.title;
            if table && funds.view(p.who).map_or(true,|v|v.redeemable<(needed as u64)*100){
                return Some(Bar{title,line:c"Visit the cashier for more chips",keys:c"Chip balance below minimum or unavailable",metres:None})
            }
            let held=self.held(site);let preferred=if table{pick(site,p,held,|_|false)}else{None};
            if table&&!open&&self.full.is_some_and(|(i,since)|i==site&&t.wrapping_sub(since)<2400){return Some(taken_up(title))}
            if !open{
                return Some(Bar{title,line:if table{preferred.map_or(c"Play with your chip balance",|i|PLACES[i].label)}else if cfg!(native_wallet){c"Play with wallet cash on the test save"}else{c"Play with your cash"},keys:c"D-pad Right or E   /   Join",metres:None})
            }
            if table{
                // somebody sits where he stands: the nearest free chair of this table is his, if it is only a few steps away. Until 31 December 2026 nothing happened then, and he stood there
                let there=|q:V|occupied.iter().any(|v|(v[2]-q[2]).abs()<0.70 && gap(*v,q)<square(0.50));
                let selected=pick(site,p,held,there).or_else(||free_near(site,p,held,there)).filter(|&k|gap(PLACES[k].feet,p.p)<square(STEPS));
                if selected.is_none(){
                    self.clear_prompt();self.full=Some((site,t));
                    return Some(taken_up(title))
                }
                self.place=selected;
                self.at_place=direct.is_some()&&direct==selected;
            }
            if table && funds.enter_for(needed,site as u32+1).is_err(){self.reset();return None}
            let seed=(t as u64)<<32 ^ p.who.0 ^ p.who.1.rotate_left(8) ^ (site as u64).rotate_left(24);
            self.game=Some(Game::make(location.game,seed));
            self.active=Some(site);
            self.invited=None;
        }
        let key=match c{Cmd::Talk=>Some(Nav::Select),Cmd::Next=>Some(Nav::Down),_=>None};
        let key=if entering{None}else{key.or(nav)};
        // a hand of poker waits for the dealer: his clock is the table's
        let dt=if entering{0}else{t.wrapping_sub(self.seen).min(250)};self.seen=t;
        if table&&!entering&&crate::display::show_holds(){self.lag=self.lag.wrapping_add(dt)}
        // he hurries the dealer while the others at his blackjack table play: its clock runs faster
        #[cfg(not(test))]if table&&!entering&&!self.quiet&&matches!(location.game,0|29..=31){if crate::display::hurried(){self.lag=self.lag.wrapping_sub(dt*6/10)}crate::display::lags(self.lag)}else{crate::display::lags(0)}
        let mut h=Host{bank:funds.purse(table),time:t.wrapping_sub(self.lag),key,table,quiet:self.quiet};
        let staying=self.keep_place(site,p);
        let game=self.game.as_mut()?;
        if tourney&&!entering&&h.key==Some(Nav::Back)&&matches!(game.seat().state(),State::Playing|State::Revealing{..}){h.key=None;self.leaving=!self.leaving}
        if self.live_controls && staying && !entering {
            if let Some(nav)=h.key.take(){game.press(&mut h,&mut self.level,nav)}
        }
        if tourney&&!entering&&staying{game.goes_on(&mut h,&mut self.onward,&mut self.wait,&mut self.leaving)}
        if !self.quiet{crate::final41::LEAVING.store(tourney&&self.leaving,std::sync::atomic::Ordering::Release)}
        let s=game.seat();
        if entering{s.sit(&mut h)}
        if table&&!entering{if let Some(ms)=crate::display::show_due(s.state()){s.due(ms)}}
        s.tick(&mut h,staying);
        let done=!s.seated() && s.owed()==0;
        if tourney&&!entering{if let Game::G5(s)=&*game{crate::final41::keep(&s.game.inner,&mut self.told)}}let s=game.seat();
        #[cfg(not(test))]
        if !done && s.seated(){crate::display::standing(if location.code==b"04"||self.quiet||self.place.is_some_and(stands_at){self.place.map(|i|PLACES[i].n)}else{None});game.company();game.present(location,t,self.level)}
        if done {
            if table && funds.exit().is_err(){
                return Some(Bar{title:c"CHIP BALANCE",line:c"Chips held for settlement",keys:c"Cashier paused",metres:None})
            }
            self.reset()
        }
        None
    }
}
#[cfg(all(test,paced))] mod company_tests{include!("company_tests.rs");}
#[cfg(test)]
mod checks{
    use super::*;
    fn at(q:V)->Player{Player{who:Id(123,6),p:q,can_talk:true,f:[1.,0.]}}
    #[test]fn two_pilots_reject_blind_joins_and_different_floors(){
        let mut trial=EMPTY;
        let mut funds=economy::Session::default();let mut p=at(JACK);funds.attach(p.who);
        trial.frame(&mut funds,p,400,Cmd::Talk);trial.frame(&mut funds,p,500,Cmd::Talk);
        assert!(trial.active.is_none());
        p.p[2]+=5.;assert!(!trial.handles(p));p.p=BAR_PILOT;
        assert!(!trial.ready(p));trial.frame(&mut funds,p,600,Cmd::Talk);
        assert!(trial.active.is_none());assert!(trial.ready(p))
    }
    #[test]fn real_rounds_use_the_right_bank_and_walkaway_settles_once(){
        for q in [JACK,BAR_PILOT]{
            let mut trial=EMPTY;let mut f=economy::Session::default();let mut p=at(q);
            f.attach(p.who);
            let initial=f.view(p.who).unwrap();
            f.exchange(p.who,initial,chips::Exchange::Buy(50000)).unwrap();
            let table=q==JACK;
            let start=if table{500}else{9500};
            let mut time=1000;
            // at the blackjack table past the rows of the two side bets
            let more=if table{2}else{0};for c in [Cmd::None,Cmd::Talk,Cmd::Talk].into_iter().chain(std::iter::repeat_n(Cmd::Next,2+more)).chain([Cmd::Talk]){
                trial.frame(&mut f,p,time,c);time+=200;
            }
            assert!(trial.active.is_some());
            assert!(f.purse(table).balance().unwrap()<start,"no stake placed, table={table}");
            p.p[0]+=4.;
            trial.frame(&mut f,p,time,Cmd::Talk);
            assert!(trial.active.is_none());
            let cash=f.purse(false).balance().unwrap();
            let chips=f.view(p.who).unwrap();
            if table{assert_eq!(cash,9500)}else{assert_eq!(chips.redeemable,50000)}
            trial.frame(&mut f,p,time+100,Cmd::Talk);
            assert_eq!(f.purse(false).balance().unwrap(),cash);
            assert_eq!(f.view(p.who).unwrap(),chips);
            if chips.redeemable!=0{
                f.exchange(p.who,chips,chips::Exchange::Redeem(chips.redeemable)).unwrap();
                assert_eq!(f.purse(false).balance(),Some(cash+(chips.redeemable/100)as i64));
            }
        }
    }
}

#[cfg(test)]
mod coverage{
 use super::*;
 #[test]fn walk_up_and_leave_every_station(){
  let mut seen=[false;34];
  for (i,s) in FLOOR.iter().enumerate(){
   let mut p=Player{who:Id(12,6),p:s.at,can_talk:true,f:[0.,1.]};let mut trial=EMPTY;
   let mut f=economy::Session::default();f.attach(p.who);
   assert!(f.refresh());
   let before=f.view(p.who).unwrap();
   f.exchange(p.who,before,chips::Exchange::Buy(500000)).unwrap();
   assert_eq!(target(p),Some(i));
   trial.frame(&mut f,p,1000,Cmd::None);trial.frame(&mut f,p,1100,Cmd::Talk);
   assert!(trial.seated(),"station {}",i);seen[s.game as usize]=true;
   trial.step(&mut f,p,1200,Cmd::None,Some(Nav::Up));
   p.p[0]+=5.;
   trial.frame(&mut f,p,1300,Cmd::None);assert!(!trial.seated(),"station {}",i);
   assert_eq!(f.purse(false).balance(),Some(5000));assert_eq!(f.view(p.who).unwrap().redeemable,500000);
  }
  assert_eq!(seen.iter().enumerate().filter(|(_,x)|**x).map(|(i,_)|i).collect::<Vec<_>>(),[0,1,2,3,4,5,6,7,27,28,29,30,31,32,33]);
 }
 #[test]fn single_zero_and_high_limits(){
  use resort_games::*;
  let mut ring=single::WHEEL;ring.sort_unstable();
  for (p,n) in ring.iter().enumerate(){assert_eq!(*n,p as u8);assert_eq!(single::mask(12+p as u8),1u64<<p)}
  assert_eq!(ring.len(),37);assert_eq!(single::SPOTS.len(),157);assert_eq!(roulette::SPOTS.len(),161);assert_eq!(roulette::WHEEL.len(),38);
  assert_eq!([bj100::MAX_BET,bj500::MAX_BET,bj1000::MAX_BET],[5000,25000,50000]);
  assert_eq!(salon_bac::LIMITS.min,100);
 }
}

#[cfg(test)]mod integration{
 use super::*;
 #[test]fn exchange_stake_leave_and_redeem_on_both_floors(){
  for code in ["09","T02","T04","T05","B02","B01","B08"]{
   let s=FLOOR.iter().find(|x|x.code==code.as_bytes()).unwrap();
   let table=s.min!=0;
   let mut p=Player{who:Id(313,33),p:s.at,can_talk:true,f:[0.,1.]};
   let mut f=economy::Session::default();let mut t=EMPTY;f.attach(p.who);
   f.exchange(p.who,f.view(p.who).unwrap(),chips::Exchange::Buy(500000)).unwrap();
   let more=if code=="09"{2}else{0};
   for (step,c) in [Cmd::None,Cmd::Talk,Cmd::Talk].into_iter().chain(std::iter::repeat_n(Cmd::Next,2+more)).chain([Cmd::Talk]).enumerate(){
    t.frame(&mut f,p,2000+200*step as u32,c);
    if step!=5+more{assert_eq!(f.purse(if step==0{false}else{table}).balance(),Some(5000),"early debit {code}")}
   }
   let debited=5000-f.purse(table).balance().unwrap();
   if table{assert_eq!(debited,s.min as i64,"{code}")}else{assert!(debited>0,"{code}")}
   p.p[0]+=3.;t.frame(&mut f,p,3900,Cmd::None);
   assert!(!t.seated());
   let v=f.view(p.who).unwrap();
   let cash=f.purse(false).balance().unwrap();
   if table{assert_eq!(cash,5000)}else{assert_eq!(v.redeemable,500000)}
   let op=chips::Exchange::Redeem(v.redeemable);
   f.exchange(p.who,v,op).unwrap();
   assert!(f.exchange(p.who,v,op).is_err());
   assert_eq!(f.purse(false).balance(),Some(cash+(v.redeemable/100)as i64));
  }
 }
 #[test]fn price_and_aisle_boundaries(){
  for (i,a) in FLOOR.iter().enumerate(){
   for b in FLOOR.iter().skip(i+1){
    assert!(a.code!=b.code);
    if (a.at[2]-b.at[2]).abs()<1.{assert!(gap(a.at,b.at)>square(0.58))}
   }
   let mut f=economy::Session::default();let id=Id(1,5);f.attach(id);
   if a.min>0{
    f.exchange(id,f.view(id).unwrap(),chips::Exchange::Buy(a.min as u64*100-100)).unwrap();
    assert!(f.enter_for(a.min,(i+1) as u32).is_err())
   }
  }
 }
}

#[cfg(test)]
#[test]
fn roulette_outside_min_visible_before_betting(){
 let mut f=economy::Session::default();
 let who=Id(3,4);f.attach(who);assert!(f.refresh());
 f.exchange(who,f.view(who).unwrap(),chips::Exchange::Buy(50000)).unwrap();
 f.enter_for(5,200).unwrap();
 let mut h=Host{bank:f.purse(true),time:200,key:None,table:true,quiet:false};
 let mut s=Session::new(resort_games::roulette::Roulette::new(1337));
 s.sit(&mut h);s.tick(&mut h,true);
 let panel=s.panel(&mut h,201);
 let min=b"min $10";
 assert!(panel.rows[..panel.n_rows].iter().any(|l|l.bytes().windows(min.len()).any(|w|w==min)));
 assert_eq!(h.balance(),Some(500));
}

// The shared session exposes a generic chip selector and table exit.
// Render the same cash stake and action using the machine's vocabulary.
pub(super) fn machine_label(table:bool,label:&[u8])->Option<LogLine>{
    if table { return None }
    let mut out=LogLine::new();
    if label==b"Leave table" {out.text(b"Leave machine");}
    else if let Some(suffix)=label.strip_prefix(b"Chip  < ") {
        out.text(b"Bet size  < ").text(suffix);
    } else {return None}
    Some(out)
}
#[cfg(test)]
#[test]
fn cash_machine_controls_keep_amounts_and_table_labels(){
    assert_eq!(machine_label(false,b"Chip  < $100 >").unwrap().bytes(),b"Bet size  < $100 >");
    assert_eq!(machine_label(false,b"Leave table").unwrap().bytes(),b"Leave machine");
    assert!(machine_label(true,b"Leave table").is_none());
    assert!(machine_label(true,b"Chip  < $5 >").is_none());
    assert!(machine_label(false,b"Spin $10").is_none());
}

pub(crate) fn closer_offer(p:Player,d:f32)->bool{
     target(p).is_some_and(|i| gap(FLOOR[i].at,p.p)<=d || FLOOR[i].min>0)
 }
 #[cfg(test)] pub(crate) fn offers()->Vec<(Vec<u8>,V)>{FLOOR.iter().map(|s|(s.code.to_vec(),s.at)).collect()}
 #[cfg(test)] mod continuous{include!("combined_session.rs");}

impl Trial{
 pub(crate) fn prompt(&self)->Option<crate::focus::At>{
    self.invited.map(|i|crate::focus::At::Floor(i,self.invited_place))
 }
 pub(crate) fn id(&self)->Option<&'static [u8]>{self.active.map(|i|FLOOR[i].code)}
 /// The Final Table: the chairs whose players are out (one bit for each printed number), once the pot is pushed.
 pub(crate) fn empty_chairs(&self)->u8{
    let Some(Game::G5(s))=self.game.as_ref() else{return crate::final41::away()};let Some(c)=s.game.inner.tour.as_ref() else{return crate::final41::away()};if !c.begun{return 0}
    let still=matches!(s.state,State::Result{..}|State::Playing)&&crate::display::show_busy();
    (1..6).filter(|&i|c.place[i]!=0&&!(still&&c.fell>>i&1!=0)&&!(c.over&&c.fell>>i&1!=0)).fold(0,|a,i|a|1<<paced::printed(i))
 }
 pub(crate) fn asked(&self)->Option<&'static [u8]>{self.invited.map(|i|FLOOR[i].code)}
 /// Betting at a roulette wheel: the one place where the cursor moves over a wide layout.
 pub(crate) fn on_felt(&self)->bool{match self.game.as_ref(){
    Some(Game::G2(s))=>s.state==resort_games::table::State::Betting,Some(Game::G9(s))=>s.state==resort_games::table::State::Betting,_=>false}}
}

include!("seat.rs");

include!("trace.rs");

#[cfg(test)] mod bj_open_tests{include!("bj_open_tests.rs");}

#[cfg(test)] mod bj_aisles {include!("bj_aisles.rs");}

mod paced {include!("hold_paced.rs");}
/// The number that stands on the felt before a seat of the rules.
pub(crate) fn printed(i:usize)->u8{paced::printed(i)}

#[cfg(test)]mod tables41f{include!("tables41f.rs");}
include!("demo.rs");

#[cfg(test)]mod final_play{
 use super::*;use resort_games::table::TableGame;
 fn sit(chips:u64)->(Trial,economy::Session,Player,usize){
    let i=FLOOR.iter().position(|s|s.code==b"F1").unwrap();let k=(0..PLACES.len()).find(|&k|PLACES[k].site==i).unwrap();
    let p=Player{who:Id(12,6),p:PLACES[k].feet,can_talk:true,f:[0.,-1.]};let mut f=economy::Session::default();f.attach(p.who);assert!(f.refresh());f.exchange(p.who,f.view(p.who).unwrap(),chips::Exchange::Buy(chips)).unwrap();(Trial{live_controls:true,..EMPTY},f,p,i)
 }
 #[test]fn a_tournament_from_the_chair(){
    use crate::display::{Prop,Show,CLOCK_HELD as HELD};
    let mut places=std::collections::BTreeMap::<u8,u32>::new();let (mut open,mut early)=(0,0);
    for game in 0..6u32{
       let (mut q,mut f,p,i)=sit(900_000);let mut t=5000+game*7919;assert_eq!(q.id(),None);
       q.step(&mut f,p,t,Cmd::None,None);t+=60;q.step(&mut f,p,t,Cmd::Talk,None);assert_eq!(q.id(),Some(&b"F1"[..]));assert_eq!(q.chair_no(),3);
       let mut show=Show::default();let mut voice=crate::final41::Voice::default();let mut told=vec![];let mut pressed=false;let mut begun=0;let mut dice=game as u64*77+5;let mut end=None;
       while t<5000+game*7919+3_600_000{
          t+=20;HELD.with(|h|h.set(show.holds()));let (state,go)=q.game.as_ref().map(|g|g.look()).map_or((State::Idle,false),|l|(l.0,true));let _=go;
          let mut nav=None;
          if state==State::Betting&&!pressed{nav=Some(Nav::Select);pressed=true;begun+=1}
          if state==State::Playing&&!show.busy(){dice=dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);let r=dice>>40;if r%40==0{nav=Some(Nav::Select)}else if r%40==1{nav=Some(Nav::Down)}}
          q.step(&mut f,p,t,Cmd::None,nav);
          let Some(g)=&q.game else{panic!("he was stood up")};let v=g.show_state(&FLOOR[i],0);let mut out:Vec<Prop>=vec![];assert!(show.turn(&v,None,t as f64,3,&mut out).is_some());let _=show.deeds();
          if let Some(l)=voice.seen(&v,show.open,show.mine,show.known(),show.turned(),show.busy(),t){told.push(l)}
          if let Game::G5(s)=g{let c=s.game.inner.tour.as_ref().unwrap();if c.over&&matches!(s.state,State::Result{..})&&end.is_none(){end=Some((c.place[0],c.prize,c.hand,t))}}
          // the rules know at once how it ended; the stage hears of it when the cards lie open
          if end.is_some()&&!show.busy(){break}
       }
       let (place,prize,hands,at)=end.expect("the tournament has no end");*places.entry(place).or_default()+=1;assert_eq!(begun,1);
       // the entry is paid once, the prize comes back
       p_leaves(&mut q,&mut f,p,at);assert_eq!(f.view(p.who).unwrap().redeemable,900_000-500_000+prize as u64*100,"place {place}");
       let deals=told.iter().filter(|l|l.contains("\"phase\":1")).count();assert!(deals>=hands as usize,"{deals} deals told, {hands} hands");assert!(told.iter().any(|l|l.contains("\"phase\":4")));
       assert!(told.iter().any(|l|l.contains("\"phase\":2")&&!l.contains("\"y0\":0")),"his cards are never told");
       // the champion's cards stay face down until they are turned up
       // (or everything is in the middle and nobody has a word left: then both hands lie open while the board grows)
       for l in told.iter().filter(|l|l.contains("\"phase\":2")){if !(l.contains("\"c0\":0")||l.contains("\"c0\":255")){assert!(l.contains("\"allin\":1"),"{l}");open+=1;if l.contains("\"b0\":0"){early+=1}}}
       // the end of a hand is told once: nobody hears of it and then sees the board grow
       let num=|l:&str,k:&str|->u32{l.split(k).nth(1).map_or(0,|r|r.chars().take_while(|c|c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))};let mut over=0;
       for l in &told{let (ph,h)=(num(l,"\"phase\":"),num(l,"\"hand\":"));if ph>=3{over=h}assert!(!(ph==2||ph==1)||h!=over||h==0,"hand {h} goes on after its end: {l}")}
       println!("game {game}: place {place}, {hands} hands in {:.1} minutes, {} pictures told",(at-5000-game*7919) as f32/60000.,told.len());
    }
    println!("{places:?}, hands open {open} times, {early} before the flop");assert!(open>0);
 }
 fn p_leaves(q:&mut Trial,f:&mut economy::Session,mut p:Player,t:u32){p.p[0]+=5.;for k in 1..5{q.step(f,p,t+20*k,Cmd::None,None);}assert!(!q.seated())}
}

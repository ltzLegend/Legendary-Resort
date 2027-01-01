// The dealer at the tables whose whole round is one written scene (moves51): baccarat, craps, Hold'em and Ultimate. One clock
// plays the scene and the table waits for it: what the guest reads on the panel is called when the dealer's hands have shown it.
/// The tables that have such a scene.
pub fn staged(id:&str)->bool{matches!(id,"01"|"02"|"03"|"T03"|"T06"|"04"|"13"|"14"|"15"|"F1"|"16")}
/// At these the guest decides in the middle of a hand. The scene then stops where the cards are out, and the table's own clock
/// stands still while the dealer works.
fn decides(id:&str)->bool{matches!(id,"13"|"14"|"15"|"F1"|"16")}
/// How much faster than written a scene runs, and how much faster again when the guest presses a button in the middle of it.
fn tempo(id:&str)->f64{match id{"04"=>1.25,"13"|"14"|"15"|"F1"=>1.35,"16"=>1.35,_=>1.1}}
const HURRY:f64=2.4;
/// The wave that opens the bets takes the first part of every scene. A round starts behind it.
const OPENED:f64=1100.;
/// The stick of the craps table.
pub(crate) const ROD:u32=0x7F00;
#[derive(Default)]
pub(crate) struct Show{/** Hold'em: how many cards of the board lie face up, and whether his own two are there */pub(crate) open:u8,pub(crate) mine:bool,table:&'static str,/** how far the calls are */told:f64,scene:Option<moves51::Script>,at:f64,real:f64,stop:f64,facts:u64,/** the last picture with open bets */slip:Option<Public>,round:bool,quick:bool,/** how far the sounds have been told */heard:f64,take:u32,/** the second man of a craps table: he is there; what he does */pub(crate) mated:bool,mate:Option<Stance>,
 /** a hand of Hold'em move by move */tale:Tale,/** what the players' own hands have to do: when, which chair, what, where on the cloth */deeds:Vec<(f64,u8,Did,Point)>,/** up to where the scene's own have been told */acted:f64,/** who has just thrown his cards away, and when */thrown:[Option<f64>;6],/** sounds of the players' hands, and when */rattle:Vec<(f64,&'static str,f32)>,/** the dealer button on its way to the next chair: from, to, since */button:Option<([f32;3],[f32;3],f64)>,
 /** Ultimate: which chairs play along, the how manieth round it is, the cards that are there for them, what lies on his ante, blind and trips, and the blind that his hand brings next */sitting:u8,/** baccarat: whose chips lie already, one bit a chair */down:u8,rounds:u32,spare:[[u8;2];5],put:[u32;4],/** when his hand is free for the next chips, and where the last went */free:f64,last:usize,/** what the players' hands have with them just now */along:Vec<(f64,moves51::Way)>}
fn told(v:&Public,chair:u8,bets:bool)->u64{
 let mut h=0xCBF2_9CE4_8422_2325u64;let mut add=|x:u64|{h^=x;h=h.wrapping_mul(0x100_0000_01B3)};
 add(chair as u64);add(match v.state{State::Idle|State::Offered|State::Betting=>1,State::Result{..}=>3,_=>2});
 if bets{for &b in &v.placed{add(b as u64+7)}}
 match &v.face{
    Face::Hands(rows)=>for r in rows{add(97);for &c in &r.cards{add(c as u64+11)}},
    Face::Dice(roll,point)=>{add(roll.map_or(0,|r|r.a as u64*16+r.b as u64));add(point.map_or(0,|p|p as u64+1))}
    _=>{}
 }
 for m in &v.mates{add(m.seat as u64+211);add(m.cards[0] as u64+7);add(m.cards[1] as u64+7);add(m.ante as u64+7);add(m.trips as u64+7)}
 if let Some(p)=&v.pot{for &k in &p.stacks{add(k as u64+7)}add(p.live as u64+3);add(p.total as u64+5);for o in &p.others{match o{None=>add(1),Some(o)=>{add(o.face[0] as u64+2);add(o.face[1] as u64+2);add(o.stake as u64+2)}}}}
 h
}
/// Where chair `k`'s own stack stands on such a table, from 0.
pub(crate) fn pile_of(id:&str,k:usize)->Point{if id=="16"{moves51::uth_pile(k)}else{moves51::pile_at(k)}}
/// Where chair `n` has his two cards before him, at the table where he moves them himself.
pub(crate) fn cards_of(id:&str,n:u8)->Option<Point>{(id=="16"&&n>0).then(||moves51::uth_cards(n as usize-1))}
/// The tables where everybody plays his own hand.
pub(crate) fn holdem(id:&str)->bool{matches!(id,"13"|"14"|"15"|"F1")}
/// Where the arms of everybody in a chair are worked: there, and at the Ultimate table.
pub(crate) fn by_hand(id:&str)->bool{holdem(id)||id=="16"}
impl Show{
 /// Hold'em: who has just done what, for the scene and for the hands of the one who did it.
 fn follow(&mut self,v:&Public,chair:u8,now:f64){
    let Some(p)=&v.pot else{return};let shown=match &v.face{Face::Hands(r)=>r.first().map_or(0,|r|r.cards.len()),_=>0};
    let small=v.placed.get(2).copied().unwrap_or(0) as usize%6;
    for (i,what,wait) in self.tale.hear(p,shown,matches!(v.state,State::Result{..}),small){
       let k=chair_index(chair,i);let at=now+wait as f64;
       let (spot,sound)=match what{Did::Bet|Did::Shove=>(moves51::put_at(k,self.tale.last_put(i)),Some((560.,if (k+self.tale.adds.len())%2==0{"chips_stack_1"}else{"chips_stack_2"},0.55))),Did::Fold=>(moves51::cards_at(k),Some((430.,"card_sweep_1",0.42))),Did::Knock=>(moves51::cards_at(k),None),_=>(moves51::cards_at(k),None)};
       if what==Did::Fold{self.thrown[i]=Some(at)}
       // a check can be heard
       if what==Did::Knock{self.rattle.push((at+320.,"felt_tap_1",0.55));self.rattle.push((at+480.,"felt_tap_2",0.45))}
       if let Some((late,name,loud))=sound{self.rattle.push((at+late,name,loud))}
       self.deeds.push((at,k as u8+1,what,spot));
    }
 }
 /// Ultimate: the picture with everybody who plays along. While the bets are open his own chips come by his hand: the ante, and then the blind that goes
 /// with it.
 fn company(&mut self,v:&Public,chair:u8,now:f64)->Public{
    let mut a=v.clone();let open=Self::open(v.state);let seats=SITTING.load(std::sync::atomic::Ordering::Relaxed)&!(1<<chair_index(chair,0));
    if open{
       self.sitting=seats;let [ante,_,trips]=std::array::from_fn(|i|v.placed.get(i).copied().unwrap_or(0));let want=[ante,ante,trips,v.prog[0]];let n=chair.clamp(1,6);
       let at=|i:usize|if i==3{moves51::uth_lens(chair)}else{moves51::uth_spots(chair)[i]};
       for i in 0..4{if want[i]<self.put[i]{self.put[i]=want[i]}}
       // one after the other; only more on the spot where his hand is just now goes down at once
       if let Some(i)=(0..4).find(|&i|want[i]>self.put[i]&&(now>=self.free||i==self.last)){
          self.put[i]=want[i];self.deeds.push((now,n,Did::Bet,at(i)));self.rattle.push((now+560.,if i%2==0{"chips_stack_1"}else{"chips_stack_2"},0.5));self.free=now+760.;self.last=i;
       }
       for i in 0..3{if let Some(b)=a.placed.get_mut(i){*b=self.put[i].min(want[i])}}a.prog[0]=self.put[3];
    }else{
       if v.spare.iter().flatten().any(|&c|c!=0){self.spare=v.spare}
       self.put=[0;4];self.free=0.;self.last=9;
    }
    a.mates=company16(self.sitting,chair,self.rounds,if open{[[0;2];5]}else{self.spare});a
 }
 /// Baccarat: the picture with what the others at the table have bet.
 fn punting(&mut self,v:&Public,chair:u8)->Public{
    if Self::open(v.state){self.sitting=beside_him()&!(1<<(chair.clamp(1,5)-1));self.down=punters(v.id,self.sitting,chair,self.rounds,0).iter().filter(|m|m.trips as f64<=self.at).fold(0,|a,m|a|1<<(m.seat-1))}
    let mut a=v.clone();a.mates=punters(v.id,self.sitting,chair,self.rounds,self.down);a
 }
 /// What the players' hands have to do now, each once.
 pub(crate) fn deeds(&mut self)->Vec<(u8,Did,Point)>{let now=self.real;let mut due=vec![];self.deeds.retain(|d|{let is=d.0<=now;if is{due.push((d.1,d.2,d.3))}!is});due}
 fn open(s:State)->bool{matches!(s,State::Idle|State::Offered|State::Betting)}
 /// One picture of the table. `secret`: what the round will turn out to be, where the session keeps it to itself until it pays.
 pub(crate) fn turn(&mut self,v:&Public,secret:Option<&Public>,now:f64,chair:u8,out:&mut Vec<Prop>)->Option<Stance>{
    let cloth=Cloth::of(v.id)?;
    if self.table!=v.id{let m=self.mated;*self=Self::default();self.mated=m;self.table=v.id;self.real=now}
    let dt=(now-self.real).clamp(0.,80.);self.real=now;
    let hands=holdem(v.id);let ultimate=v.id=="16";
    // a new round of bets: whoever is there plays along, and his chips go down one after the other
    if Self::open(v.state){
       if self.round{self.round=false;self.quick=false;self.at=0.;self.acted=0.;self.heard=0.;self.scene=None;self.tale=Tale::default();self.thrown=[None;6];self.deeds.clear();self.along.clear();self.rounds=self.rounds.wrapping_add(1);self.spare=[[0;2];5]}
    }
    let bank=baccarat(v.id);
    let mine;let v=if ultimate&&Self::open(v.state){mine=self.company(v,chair,now);&mine}else if bank{mine=self.punting(v,chair);&mine}else{v};
    let dealt;let w=secret.unwrap_or(v);let w=if ultimate&&!Self::open(v.state){dealt=self.company(w,chair,now);&dealt}else if bank&&secret.is_some(){dealt=self.punting(w,chair);&dealt}else{w};
    if Self::open(v.state){
       let facts=told(v,chair,true);
       if self.scene.is_none()||self.facts!=facts{self.scene=moves51::plan(v,None,chair);self.facts=facts;self.slip=Some(v.clone())}
    }else{
       if !self.round{self.round=true;self.quick=false;self.at=OPENED;self.heard=OPENED;self.acted=OPENED;self.scene=None;self.tale=Tale::default();self.thrown=[None;6];self.deeds.clear()}
       if hands{self.follow(v,chair,now)}
       let facts=told(w,chair,decides(v.id))^if hands{self.tale.mark()}else{0};
       if self.scene.is_none()||self.facts!=facts{
          let own;let w=if hands{let mut a=w.clone();if let Some(p)=a.pot.as_mut(){p.tale=self.tale.clone()}own=a;&own}else{w};
          self.scene=moves51::plan(w,self.slip.as_ref(),chair);self.facts=facts}
    }
    let s=self.scene.as_ref()?;
    self.stop=if !self.round{f64::MAX}else if decides(v.id)&&!matches!(w.state,State::Result{..}){s.reveal_ms.min(1e7) as f64}else{s.duration_ms as f64};
    if self.at<self.stop{self.at=(self.at+dt*self.rate()).min(self.stop)}else if self.round&&!decides(v.id){self.at=self.stop}
    let mut f=s.sample(self.at as f32);
    // what a player's hand has with it goes by his hand's clock
    for w in s.ways.iter().filter(|w|w.t as f64>self.acted&&w.t as f64<=self.at){self.along.retain(|a|a.1.key!=w.key);self.along.push((now,*w))}
    self.along.retain(|a|now-a.0<a.1.lasts() as f64);
    for (since,w) in &self.along{if let Some(p)=f.pieces.iter_mut().find(|p|p.key==w.key){let (at,rot)=w.at((now-since) as f32,p.at,p.rot);p.at=at;p.rot=rot}}
    f.props(cloth,out);
    if hands{let on=|k:u32|f.pieces.iter().find(|p|p.key==k);
       self.open=(0..5).filter(|&i|on(0x420+i).is_some_and(|p|{let a=p.rot[1].rem_euclid(360.);a<60.||a>300.})).count() as u8;
       self.mine=self.round&&[0x110,0x111].iter().all(|&k|on(k).is_some_and(|p|p.at[2]<0.02&&p.at[1]<0.05))}
    // what the scene has for the players' hands comes when its clock gets there
    for &(t,n,what,spot) in s.acts.iter().filter(|a|a.0 as f64>self.acted&&a.0 as f64<=self.at){self.deeds.push((now,n,what,spot));if what==Did::Draw{self.rattle.push((now+520.,"chips_take",0.5))}
       if bank&&what==Did::Bet{self.rattle.push((now+560.,["chips_stack_1","chips_stack_2"][n as usize%2],0.42))}
       if ultimate{let two=(n as usize+self.rounds as usize)%2;let mut hear=|late:f64,name:&'static str,loud:f32|self.rattle.push((now+late,name,loud));
          match what{Did::Check=>{hear(300.,"felt_tap_1",0.62);hear(470.,"felt_tap_2",0.50)}Did::Bet=>hear(560.,["chips_stack_1","chips_stack_2"][two],0.42),
             Did::Play=>{hear(560.,["chips_stack_2","chips_stack_1"][two],0.55);hear(1120.,"card_sweep_1",0.34)}Did::Toss=>{hear(400.,["card_shoe_1","card_shoe_3"][two],0.42);hear(730.,["card_lay_2","card_lay_3"][two],0.55)}
             Did::Fetch=>hear(430.,"card_sweep_2",0.26),_=>{}}}}
    self.acted=self.at;
    // the dealer button goes on by one chair over the felt, it does not leap
    if let Some(q)=out.iter_mut().find(|q|q.thing==Thing::Dealer){
       let d=|a:[f32;3],b:[f32;3]|(a[0]-b[0]).hypot(a[1]-b[1]);
       match self.button{Some((_,to,_)) if d(to,q.at)<0.02=>{},Some((_,to,_))=>self.button=Some((to,q.at,now)),None=>self.button=Some((q.at,q.at,now-9999.))}
       if let Some((from,to,since))=self.button{let k=((now-since)/1300.).clamp(0.,1.) as f32;let e=k*k*(3.-2.*k);q.at=std::array::from_fn(|i|from[i]+(to[i]-from[i])*e)}
    }
    // cards on their way to the dealer: pushed by the hand that had them, then they slide by themselves
    for i in 0..6{let Some(since)=self.thrown[i] else{continue};let k=(((now-since-420.)/680.).clamp(0.,1.)) as f32;if k>=1.{continue}
       for pass in 0..2{let key=moves51::MUCKED+(2*i+pass) as u32;let Some(q)=out.iter_mut().find(|q|q.key==key) else{continue};
          let (u,v_,z)=cloth.own(q.at);let (from,a)=moves51::card_at(chair_index(chair,i),pass);let e=1.-(1.-k).powi(3);let z=z.max(0.)*e+from[2]*(1.-e)+0.010*(std::f32::consts::PI*k).sin();
          let lies=moves51::mucked_angle(s,key);let turn=a+(lies-a)*e+if pass==0{34.}else{-26.}*(std::f32::consts::PI*k).sin();let ax=both(&about(2,turn),&about(1,180.));
          *q=cloth.prop(key,Thing::Card(0),[from[0]+(u-from[0])*e,from[1]+(v_-from[1])*e,z],&ax)}}
    // the packet in his hand: a few cards say it as well as fifty
    for p in f.pieces.iter().filter(|p|p.piece==moves51::Piece::Pack){let [x,y,z]=p.rot;let ax=both(&about(2,z),&both(&about(1,y),&about(0,x)));
       for i in 0..11{out.push(cloth.prop(0x7020+i,Thing::Card(0),add3(p.at,[0.,0.,0.00125*i as f32]),&ax))}}
    // the puck on the number: white side up when the point is on
    for p in &f.pieces{if let moves51::Piece::Puck(_)=p.piece{let [x,y,z]=p.rot;let ax=both(&about(2,z),&both(&about(1,y),&about(0,x)));let half=0.004;
       let up=ax[2];out.push(cloth.prop(p.key,Thing::Button,[p.at[0]-up[0]*half,p.at[1]-up[1]*half,p.at[2]+half-up[2]*half],&ax))}}
    // the stickman across from him has the stick in his right hand. From his own side of the table he works like any dealer
    self.mate=None;
    if let (Some(a),Some(k))=(f.stickman,f.stick){
       let o=[0.,-a.origin[1],0.];let mut m=a.stance;for h in m.hands.iter_mut().chain(&mut m.soon){h.at=add3(h.at,o)}m.look=add3(m.look,o);
       // his hands go where the stick will be from the first picture on; the stick itself comes when he is wholly at work
       if self.mated{
          let (grip,crook)=(k[1],k[3]);let s=norm3(sub3(grip,crook));let mut x=norm3([s[1],-s[0],0.]);if x[0]>0.{x=[-x[0],-x[1],0.]}
          let y=[s[1]*x[2]-s[2]*x[1],s[2]*x[0]-s[0]*x[2],s[0]*x[1]-s[1]*x[0]];
          out.push(cloth.prop(ROD,Thing::Stick,crook,&[x,y,s]));m.held=Some(Held{key:ROD,arm:1,firm:1.});
       }
       self.mate=Some(m);
    }
    let o=f.dealer.origin;let mut st=f.dealer.stance;
    for h in st.hands.iter_mut().chain(&mut st.soon){h.at=add3(h.at,o)}st.look=add3(st.look,o);
    // nothing to do: his eyes go round the table
    if !self.round&&self.at>1400.||self.round&&decides(v.id)&&self.at>=self.stop{let k=(now%9000.) as f32;let u= -0.55+1.1*(k/9000.);st.look=if k<3200.{[0.,0.,0.05]}else{[u,-0.32+0.25*u*u,0.10]};st.stoop=5.}
    Some(st)
 }
 /// What the second man does in the last picture, in his own table's metres (Cloth::turned).
 pub(crate) fn mate(&self)->Option<Stance>{self.mate}
 fn rate(&self)->f64{tempo(self.table)*if self.quick{HURRY}else{1.}}
 /// The sounds since the last picture, as files of sounds\tables. A take is never played twice in a row.
 /// What his hands have come to since the last picture, by the names of the scene (voice.rs).
 pub(crate) fn passed(&mut self,mut f:impl FnMut(&'static str)){
    let b=self.at;let a=if b<self.told{-1.}else{self.told};self.told=b;if b<=a||b-a>600.{return}
    if let Some(s)=self.scene.as_ref(){for c in &s.cues{if c.0 as f64>a&&c.0 as f64<=b{f(c.1)}}}
 }
 pub(crate) fn sounds(&mut self,mut play:impl FnMut(&'static str,f32)){
    use moves51::Noise::*;
    let now=self.real;self.rattle.retain(|r|{let due=r.0<=now;if due{play(r.1,r.2)}!due});
    let (from,to)=(self.heard,self.at);self.heard=self.at;
    if to<=from||to-from>600.{return}let Some(s)=self.scene.as_ref() else{return};let take=&mut self.take;let mut n=0;
    s.heard(from as f32,to as f32,|what,loud|{
       if n==3{return}n+=1;*take=take.wrapping_add(1);let k=*take as usize;let of=|a:[&'static str;3]|a[k%3];
       play(match what{Slide=>of(["card_shoe_1","card_shoe_2","card_shoe_3"]),Lay=>of(["card_lay_1","card_lay_2","card_lay_3"]),Turn=>of(["card_flip_1","card_flip_2","card_flip_3"]),
          Gather=>["card_sweep_1","card_sweep_2"][k%2],Square=>"deck_square_1",Rack=>["chip_tray_1","chip_tray_2"][k%2],Stack=>["chips_stack_1","chips_stack_2"][k%2],Cut=>["chips_cut_1","chips_cut_2"][k%2],
          Stick=>"dice_stick",Dice=>of(["dice_wall_1","dice_wall_2","dice_wall_3"])},loud)})
 }
 /// Hold'em: how the hand ends lies open on the felt, the hands are turned up or everybody else has given up.
 pub(crate) fn known(&self)->bool{
    let Some(s)=self.scene.as_ref() else{return true};
    // Ultimate: when the dealer's two cards lie open; who has given up knows it anyway
    if self.table=="16"{return s.cues.iter().find(|c|c.1=="Turn dealer").map_or(!self.round||self.at>=self.stop,|c|self.at>=c.0 as f64+520.)}let turned=s.last_turned() as f64;
    // cards are out and nothing is written yet of the end: the rules may know it since this moment, the felt does not
    let Some(read)=s.cues.iter().find(|c|c.1=="Read hands").map(|c|c.0 as f64) else{return !s.cues.iter().any(|c|c.1=="Pitch from small blind")};self.at>=read.max(turned)
 }
 /// Everything was in the middle and the hands lie open while the board still grows.
 pub(crate) fn turned(&self)->bool{
    let Some(s)=self.scene.as_ref() else{return false};if !s.cues.iter().any(|c|c.1=="Hands up"){return false}
    let t=s.last_turned() as f64;t>0.&&self.at>=t
 }
 /// The dealer is in the middle of something.
 pub(crate) fn busy(&self)->bool{self.round&&self.scene.is_some()&&self.at<self.stop-1.}
 pub(crate) fn hurry(&mut self){if self.busy(){self.quick=true}}
 /// How long until the result may be called, or, once it was, until the next bets. None: the table goes by its own time.
 pub(crate) fn due(&self,state:State)->Option<u64>{
    if !self.round||decides(self.table){return None}let s=self.scene.as_ref()?;
    let goal=match state{State::Revealing{..}=>called(s)?,State::Result{..}=>s.duration_ms as f64,_=>return None};
    Some(((goal-self.at).max(0.)/self.rate()) as u64)
 }
 /// The dice are in the air or have just come to rest: the guest's eyes go with them.
 pub(crate) fn dice(&self)->bool{self.round&&self.table=="04"&&(moves51::DICE_SEEN.0..moves51::DICE_SEEN.1).contains(&self.at)}
 /// The table's own clock stands still while he deals, turns, pays or clears a hand of poker.
 pub(crate) fn holds(&self)->bool{decides(self.table)&&self.busy()}
}
impl Show{
 /// The dealer's words for what his hands do right now. `w` has the whole round, `v` what the guest may know.
 pub(crate) fn words(&self,w:&Public,v:&Public)->Option<String>{
    if !self.busy()||self.table!=v.id{return None}let s=self.scene.as_ref()?;
    let cue=s.cues.iter().rev().find(|c|c.0 as f64<=self.at).map_or("",|c|c.1);let done=matches!(v.state,State::Result{..});
    let count=|i:usize|match &w.face{Face::Hands(r)=>r.get(i).map(|r|resort_games::baccarat::total(&r.cards[..r.cards.len().min(2)])),_=>None};
    Some(match cue{
       "No more bets"=>"No more bets".into(),"Burn"=>"Burn card".into(),"Deal"|"Pitch"|"Pitch from small blind"=>"Dealing".into(),
       "Player"=>count(0).map_or("Player".into(),|n|format!("Player shows {n}")),"Banker"=>count(1).map_or("Banker".into(),|n|format!("Banker shows {n}")),
       "Player draws"=>"Card for Player".into(),"Banker draws"=>"Card for Banker".into(),
       "Player wins"=>"Player wins".into(),"Banker wins"=>"Banker wins".into(),"Tie"=>"Tie".into(),"Panda 8"=>"Panda 8, Player wins".into(),"Dragon 7"=>"Dragon 7, Banker wins".into(),
       "Dice out"=>"Dice are out".into(),"Throw"=>"Dice in the air".into(),
       "Call dice"|"Retrieve"=>match (&w.face,done){(Face::Dice(Some(r),_),true)=>format!("{}",r.total()),_=>"Dice in the air".into()},
       "Collect loss"=>"Taking lost bets".into(),"Count from tray"|"Cut and prove"=>"Paying".into(),
       "Flop"=>"Flop".into(),"Turn"=>"Turn".into(),"River"=>"River".into(),"Read hand"=>"Your hand".into(),"Read hands"=>"Showdown".into(),"Hands up"=>"All in, hands up".into(),"Turn dealer"=>"Dealer's hand".into(),
       "Push pot"=>"Pushing the pot".into(),"Gather face down"=>"Clearing the cards".into(),"Square deck"|"Hands clear"|"Rest"=>"Next round".into(),
       _=>if done{"Next round".into()}else{"Dealing".into()}
    })
 }
}
/// When the dealer says what it is.
fn called(s:&moves51::Script)->Option<f64>{s.cues.iter().find(|c|matches!(c.1,"Player wins"|"Banker wins"|"Tie"|"Panda 8"|"Dragon 7"|"Call dice")).map(|c|c.0 as f64+120.)}

#[cfg(test)]
mod show_tests{
 use super::*;
 fn view(id:&'static str,state:State,face:Face,placed:Vec<u32>)->Public{Public{single:false,placed,face,title:"",id,state,age:0,limit:(10,500),bet:0,paid:0,stake:0,chip:25,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}}
 fn hands(p:&[u8],b:&[u8])->Face{Face::Hands(vec![CardRow::new("Player",p),CardRow::new("Banker",b)])}
 /// Plays one round through the driver, picture by picture, and says how long the two halves took and the longest step a thing made.
 fn round(id:&'static str,open:Public,hidden:Public,secret:Public,quick:bool)->(f64,f64,f32){
    let mut s=Show::default();s.mated=id=="04";let mut now=5000.;let mut last:std::collections::HashMap<u32,[f32;3]>=Default::default();let mut far=0f32;
    let mut go=|s:&mut Show,v:&Public,q:Option<&Public>,now:f64,far:&mut f32|{let mut out=vec![];let st=s.turn(v,q,now,3,&mut out).unwrap_or_else(||panic!("{id}: nobody works"));
       for h in &st.hands{assert!(h.at.iter().all(|x|x.is_finite())&&h.at[2]> -0.02&&h.at[2]<1.0,"{id} {:?}",h.at)}
       // the stickman: his hands are over the table before him, the stick runs through his right hand and ends just above the felt
       if id=="04"{let m=s.mate().expect("nobody has the stick");let c=Cloth::of(id).unwrap();let rod:Vec<_>=out.iter().filter(|p|p.key==ROD).collect();assert_eq!(rod.len(),1);
          for h in m.hands.iter().chain(&m.soon){assert!((0.60..1.0).contains(&h.at[1])&&h.at[0].abs()<0.60&&(0.40..0.80).contains(&h.at[2]),"{:?}",h.at)}
          let (u,v,_)=c.own(rod[0].at);let foot=[u,v,rod[0].at[2]-7.03-c.top()];let g=m.hands[1].at;let hand=[-g[0],-g[1],g[2]];let way=sub3(hand,foot);let l=len3(way);assert!((0.30..1.31).contains(&l),"{l}");
          let [pitch,roll,yaw]=rod[0].turn;let ax=both(&about(2,(yaw-c.heading(0.,1.)).to_degrees()),&both(&about(0,pitch.to_degrees()),&about(1,roll.to_degrees())));let dir=ax[2];let along=dot3(dir,way)/l;assert!(along>0.9995,"the stick misses his hand: {along} {dir:?} {way:?}");
          assert!(ax[0][2].abs()<1e-3&&ax[0][0]<0.,"the hook does not lie flat: {:?}",ax[0]);assert!((0.005..0.5).contains(&foot[2]),"{foot:?}")}
       let mut names=std::collections::HashSet::new();for p in &out{assert!(names.insert(p.key),"{id}: {:x} twice",p.key);assert!(p.at.iter().chain(&p.turn).all(|x|x.is_finite()));
          if let Some(o)=last.get(&p.key){*far=far.max((0..3).map(|i|(o[i]-p.at[i]).powi(2)).sum::<f32>().sqrt())}}
       last=out.iter().map(|p|(p.key,p.at)).collect();out.len()};
    for _ in 0..150{assert!(go(&mut s,&open,None,now,&mut far)>=1);now+=16.;assert!(!s.busy());assert_eq!(s.due(open.state),None)}
    far=0.;let a=now;let mut n=0;
    loop{go(&mut s,&hidden,Some(&secret),now,&mut far);if quick&&n==20{s.hurry()}now+=16.;n+=1;assert!(n<4000);if s.due(hidden.state).unwrap()==0{break}assert!(s.busy())}
    let b=now;let result=Public{state:State::Result{until:0},..secret.clone()};
    loop{go(&mut s,&result,None,now,&mut far);now+=16.;n+=1;assert!(n<6000);if s.due(result.state).unwrap()==0{break}}
    let c=now;for _ in 0..90{go(&mut s,&open,None,now,&mut far);now+=16.}
    (b-a,c-b,far)
 }
 /// The game only takes a second man over who has something to do: he is told so before he is there, and has the stick after.
 #[test]fn the_stickman_is_called_before_he_is_at_work(){
    let mut s=Show::default();let v=view("04",State::Betting,Face::Dice(None,None),vec![0;46]);
    for n in 0..40{s.mated=n>=20;let mut out=vec![];s.turn(&v,None,5000.+16.*n as f64,3,&mut out).unwrap();
       let m=s.mate().expect("nobody calls the stickman");assert_eq!(out.iter().any(|p|p.key==ROD),n>=20);assert_eq!(m.held.is_some(),n>=20)}
 }
 #[test]fn a_coup_and_a_roll_are_called_when_the_hands_have_shown_them(){
    for id in ["01","T03"]{for (p,b) in [(&[8u8,3][..],&[24u8,17][..]),(&[2,16,30],&[5,28,41]),(&[2,1,30],&[5,28])]{
       let mk=|s,f|view(id,s,f,vec![25,100,5]);
       let (call,rest,far)=round(id,mk(State::Betting,hands(&[],&[])),mk(State::Revealing{until:9},hands(&[0,0],&[0,0])),mk(State::Result{until:0},hands(p,b)),false);
       println!("{id} {} cards: called after {:.1} s, open again after {:.1} s, longest step {:.0} mm",p.len()+b.len(),call/1000.,rest/1000.,far*1000.);
       assert!((4000.0..14000.).contains(&call)&&(3000.0..16000.).contains(&rest)&&far<0.12);
    }}
    for (a,b,from,to) in [(3u8,4u8,None,None),(5,5,None,Some(10)),(3,4,Some(6),None),(4,2,Some(6),None),(1,2,Some(8),Some(8))]{
       let mut slip=vec![0u32;46];slip[0]=25;slip[12]=10;slip[8]=12;let mut after=slip.clone();after[12]=0;
       let mk=|s,r,p,b:&Vec<u32>|view("04",s,Face::Dice(r,p),b.clone());let roll=Some(Roll{a,b});
       let (call,rest,far)=round("04",mk(State::Betting,None,from,&slip),mk(State::Revealing{until:9},None,None,&slip),mk(State::Result{until:0},roll,to,&after),false);
       println!("04 {a}{b} from {from:?}: called after {:.1} s, open again after {:.1} s, longest step {:.0} mm",call/1000.,rest/1000.,far*1000.);
       assert!((2000.0..9000.).contains(&call)&&(1500.0..15000.).contains(&rest));
    }
    let mk=|s,f|view("01",s,f,vec![25,0,0]);
    let slow=round("01",mk(State::Betting,hands(&[],&[])),mk(State::Revealing{until:9},hands(&[0,0],&[0,0])),mk(State::Result{until:0},hands(&[8,3],&[24,17])),false);
    let quick=round("01",mk(State::Betting,hands(&[],&[])),mk(State::Revealing{until:9},hands(&[0,0],&[0,0])),mk(State::Result{until:0},hands(&[8,3],&[24,17])),true);
    assert!(quick.0+quick.1<0.5*(slow.0+slow.1),"{quick:?} {slow:?}");
 }
}

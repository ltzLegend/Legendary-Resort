// The Final Table (station F1): what is kept of it between two evenings, and what the stage around it is told. The rules are the
// tournament of the Hold'em rules (tour.rs); the big screen, the rings of light and the people belong to LegendaryFinal87.
use resort_games::holdem::{Holdem,tour::{self,Read}};
use crate::display::{Face,Public,Tourney};
use resort_games::table::State;
use std::sync::Mutex;

/// The book of the table: the house's one invitation, how often he has played and won, whose the bracelet is, what the champion has
/// seen of him, and the tournament that is still open.
#[derive(Clone,PartialEq,Debug)]
pub(crate) struct Book{pub ticket:bool,pub entries:u32,pub wins:u32,pub best:u32,pub bracelet:bool,pub read:Read,pub table:Option<[u32;32]>}
impl Book{
 pub fn new()->Self{Self{ticket:!cfg!(test),entries:0,wins:0,best:0,bracelet:false,read:Read::default(),table:None}}
 /// A line that cannot be read keeps what a new book says.
 pub fn read(s:&str)->Self{
    let mut b=Self::new();
    for l in s.lines(){
       let mut w=l.split_whitespace();let key=w.next().unwrap_or("");let n:Vec<u32>=w.map_while(|x|x.parse().ok()).collect();let one=n.first().copied();
       match (key,one){("ticket",Some(v))=>b.ticket=v==1,("entries",Some(v))=>b.entries=v,("wins",Some(v))=>b.wins=v,("best",Some(v)) if v<=6=>b.best=v,("bracelet",Some(v))=>b.bracelet=v==1,
          ("knows",_) if n.len()==4=>b.read=Read{acts:n[0],raises:n[1],faced:n[2],folds:n[3]},("table",_) if n.len()==32=>b.table=Some(std::array::from_fn(|i|n[i])),_=>{}}
    }
    b
 }
 pub fn text(&self)->String{
    let r=self.read;let mut s=format!("# The Final Table of the Legendary casino, kept by the casino floor: the invitation, entries, wins, best place, bracelet,\n# what the champion knows of the player, and the tournament that is still open\nticket {}\nentries {}\nwins {}\nbest {}\nbracelet {}\nknows {} {} {} {}\n",self.ticket as u8,self.entries,self.wins,self.best,self.bracelet as u8,r.acts,r.raises,r.faced,r.folds);
    if let Some(t)=&self.table{s+="table";for v in t{s+=&format!(" {v}")}s+="\n"}s
 }
 /// What has changed since the last look at the table.
 pub fn note(&mut self,h:&Holdem)->bool{
    let Some(t)=&h.tour else{return false};if h.phase==resort_games::holdem::Phase::Hand{return false}
    let was=self.clone();if !t.begun{return false}
    // counted when its first hand is over, and once when he is out or has won
    let open=was.table.is_some();
    if !open&&!t.over||t.over&&!open&&t.hand==1{self.entries+=1;self.ticket=false}
    self.read=t.read;
    if t.over{
       if open||t.hand==1{let place=t.place[0] as u32;if place==1{self.wins+=1;self.bracelet=true}else{self.bracelet=false}if self.best==0||place<self.best{self.best=place}}
       self.table=None
    }else{self.table=h.note()}
    *self!=was
 }
}
static BOOK:Mutex<Option<Book>>=Mutex::new(None);
/// Beside the wallet; a test run keeps nothing.
fn file()->Option<std::path::PathBuf>{#[cfg(test)]{None}#[cfg(not(test))]{if crate::adapter::testing(){return None}crate::tester_assets().ancestors().nth(3).map(|d|d.join("LegendaryFinal.txt"))}}
/// Only in a test run: a book lent to it, in the note that makes it one (a new file is not seen by a game that already runs). It is
/// read once and never written.
fn lent()->Option<std::path::PathBuf>{#[cfg(test)]{None}#[cfg(not(test))]{if !crate::adapter::testing(){return None}crate::tester_assets().parent().map(|d|d.join("LegendaryWatch.txt"))}}
fn with<R>(f:impl FnOnce(&mut Book)->R)->R{
 let mut b=BOOK.lock().unwrap_or_else(|e|e.into_inner());
 f(b.get_or_insert_with(||file().or_else(lent).and_then(|p|std::fs::read_to_string(p).ok()).map_or_else(Book::new,|s|Book::read(&s))))
}
/// The game for the table: the open tournament, or a new one.
pub(crate) fn open(seed:u64)->Holdem{with(|b|match &b.table{Some(n)=>Holdem::resumed(seed,n),None=>Holdem::tournament(seed,b.ticket,b.read)})}
/// After every hand. The finished tournament is told once: `Holdem` still shows it while the next one is being thought about.
pub(crate) fn keep(h:&Holdem,told:&mut u32){
 let Some(t)=&h.tour else{return};let now=t.hand<<1|t.over as u32;if h.phase==resort_games::holdem::Phase::Hand||*told==now||!t.begun{return}
 if *told==0&&with(|b|b.table.is_some()&&b.table==h.note()){*told=now;return}
 *told=now;
 let Some(text)=with(|b|b.note(h).then(||b.text())) else{return};
 if let Some(p)=file(){let part=p.with_extension("new");if std::fs::write(&part,&text).is_ok(){let _=std::fs::rename(&part,&p);}}
}
/// The chairs of those who are out of the tournament that is still open, one bit each, as their numbers stand on the table: they do not
/// come back while his own chair waits for him.
pub(crate) fn away()->u8{with(|b|b.table.map_or(0,|n|(1..6).filter(|&i|n[14+i]!=0).fold(0,|a,i|a|1<<crate::play::printed(i))))}
/// What he must have in chips to sit down: the entry, or next to nothing where the house invites him or his chair is kept.
pub(crate) fn costs()->u32{with(|b|if b.ticket||b.table.is_some(){1}else{tour::ENTRY})}
/// What the prompt at the stage says.
pub(crate) fn invitation()->String{with(|b|format!("The Final Table   {}",if b.table.is_some(){"your chair is waiting"}else if b.bracelet{"defend your title, $5,000"}else if b.ticket{"your first seat is on the house"}else{"$5,000 entry"}))}
/// Whose the bracelet is.
pub(crate) fn his()->bool{with(|b|b.bracelet)}
/// The big numbers with their commas.
pub(crate) fn big(n:u32)->String{let s=(n as u64*tour::UNIT as u64).to_string();let mut o=String::new();for (i,c) in s.chars().enumerate(){if i>0&&(s.len()-i)%3==0{o.push(',')}o.push(c)}o}

/// What the stage is told: the whole picture, whenever something in it has changed, and every second.
#[derive(Default)]
pub(crate) struct Voice{last:String,at:u32,on:bool,/** the hand was played to its end with everything in the middle */shoved:bool,/** since when he is the new champion */glory:Option<u32>}
impl Voice{
 /// `open`: how many cards of the board lie face up on the felt; `mine`: his two cards lie before him; `known`: the dealer has shown how
 /// the hand ends. The rules know that at once: until then the stage hears of a hand that is still on.
 pub(crate) fn seen(&mut self,v:&Public,open:u8,mine:bool,known:bool,turned:bool,busy:bool,t:u32)->Option<String>{
    let p=v.pot.as_ref()?;let c=p.tour.as_ref()?;let ended=matches!(v.state,State::Result{..});let (board,own):(&[u8],&[u8])=match &v.face{Face::Hands(r) if r.len()>1=>(&r[0].cards,&r[1].cards),_=>(&[],&[])};
    let result=ended&&known;let hand=matches!(v.state,State::Playing|State::Revealing{..})||ended&&!known;
    let phase=if c.over&&result{4}else if result{3}else if hand{if mine{2}else{1}}else{0};
    let card=|s:&[u8],i:usize,on:bool|if on{s.get(i).copied().unwrap_or(0)}else{0};let shown=(open as usize).min(board.len());
    // the champion's chair is the third to his left
    let champ=tour::CHAMP;let theirs=p.others[champ-1].as_ref().map_or([255,255],|o|o.face);let theirs=if phase==0||phase==1{[255,255]}else if ended&&!known&&!turned&&theirs!=[255,255]{[0,0]}else{theirs};
    let live=|i:usize|p.out>>i&1==0;let all=(0..6).filter(|&i|live(i)).count();
    let stack=|i:usize|if ended&&!known{p.stacks[i].saturating_sub(p.won[i])}else{p.stacks[i]};
    let shoved=all>1&&if ended{(0..6).any(|i|live(i)&&p.stacks[i].saturating_sub(p.won[i])==0)}else{
       // somebody has pushed everything in and somebody else went with him; as long as he only waits for an answer it is no show
       let most=(0..6).filter(|&i|live(i)).map(|i|p.ins[i]).max().unwrap_or(0);let with=(0..6).filter(|&i|live(i)&&p.ins[i]>0&&(p.ins[i]==most||p.stacks[i]==0)).count();
       hand&&with>1&&(0..6).any(|i|live(i)&&p.stacks[i]==0&&p.ins[i]>0)};
    if phase<2{self.shoved=false}else if shoved{self.shoved=true}let shoved=self.shoved&&phase==2;
    // his great moment has its own time: the rules are ready for the next tournament long before the hall has done with him
    if phase==4&&c.places[0]==1{if self.glory.is_none(){self.glory=Some(t);ENOUGH.store(false,std::sync::atomic::Ordering::Release)}}else if phase!=0{self.glory=None}
    let glory=self.glory.is_some_and(|g|t.wrapping_sub(g)<GLORY)&&!ENOUGH.load(std::sync::atomic::Ordering::Acquire);
    MOMENT.store(if glory{2}else if shoved{1}else{0},std::sync::atomic::Ordering::Release);
    let pot=if ended{p.won.iter().sum::<u32>()-c.returned}else{p.total};let won=(0..6).fold(0,|a,i|a|((p.won[i]>0) as u32)<<i);
    let u=tour::UNIT as u64;let n=|x:u32|x as u64*u;let mut s=format!("{{\"e\":\"table\",\"phase\":{phase},\"busy\":{},\"hand\":{},\"small\":{},\"big\":{},\"left\":{},\"pot\":{},\"allin\":{},\"turn\":{},\"won\":{won},\"fell\":{},\"back\":{},\"place\":{},\"prize\":{}",busy as u8,c.hand,n(c.blinds.0),n(c.blinds.1),c.places.iter().filter(|p|**p==0).count(),n(pot),shoved as u8,p.act,if hand{0}else{c.fell},c.back,if hand{0}else{c.places[0]},c.prize);
    for i in 0..6{s+=&format!(",\"s{i}\":{},\"p{i}\":{}",n(stack(i)),if known||!ended||c.fell>>i&1==0{c.places[i]}else{0})}
    for i in 0..2{s+=&format!(",\"y{i}\":{},\"c{i}\":{}",card(own,i,mine&&phase>0),theirs[i])}
    for i in 0..5{s+=&format!(",\"b{i}\":{}",card(board,i,i<shown))}
    s+="}";self.on=true;
    if s==self.last&&t.wrapping_sub(self.at)<1000{return None}self.at=t;self.last=s.clone();Some(s)
 }
 pub(crate) fn gone(&mut self)->Option<String>{MOMENT.store(0,std::sync::atomic::Ordering::Release);if !self.on{return None}*self=Self::default();Some("{\"e\":\"leave\"}".into())}
}
pub(crate) static VOICE:Mutex<Voice>=Mutex::new(Voice{last:String::new(),at:0,on:false,shoved:false,glory:None});
/// How often each hand wins from here when nobody can throw his away any more: his own and the champion's, in hundredths. The last
/// one or two cards are counted out, a whole board is tried by chance, a little in every picture.
#[derive(Default)]
pub(crate) struct Chances{key:[u8;10],won:f64,theirs:f64,tried:u32,next:u32,dice:u64}
impl Chances{
 /// `hands`: his first, then those who are still in. `of`: which of the others is asked for.
 pub(crate) fn step(&mut self,hands:&[[u8;2]],board:&[u8],of:usize)->Option<(u32,u32)>{
    if hands.len()<2||hands.len()>4||of==0||of>=hands.len()||hands.iter().flatten().chain(board).any(|c|*c==0||*c==255){return None}
    let mut key=[0u8;10];key[0]=hands.len() as u8;key[1..3].copy_from_slice(&hands[0]);key[3..5].copy_from_slice(&hands[of]);for (k,c) in key[5..].iter_mut().zip(board){*k=*c}
    if key!=self.key{*self=Self{key,dice:0x9E37_79B9_7F4A_7C15^u64::from_le_bytes(key[1..9].try_into().unwrap()),..Self::default()}}
    let used:Vec<u8>=hands.iter().flatten().chain(board).copied().collect();
    let mut deck=[0u8;52];let mut n=0;for s in 0..4{for r in 1..=13{let c=resort_games::cards::card(r,s);if !used.contains(&c){deck[n]=c;n+=1}}}
    let left=5-board.len();let all=match left{0=>1,1=>n as u32,2=>(n*(n-1)/2) as u32,_=>6000};let until=(self.tried+if left>2{150}else{250}).min(all);
    while self.tried<until{
       let mut b=[0u8;5];b[..board.len()].copy_from_slice(board);
       match left{0=>{}1=>b[4]=deck[self.tried as usize],
          2=>{let (mut i,mut k)=(0usize,self.tried as usize);while k>=n-1-i{k-=n-1-i;i+=1}b[3]=deck[i];b[4]=deck[i+1+k]}
          _=>for q in board.len()..5{self.dice=self.dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);let j=q-board.len();let k=j+(self.dice>>33) as usize%(n-j);deck.swap(j,k);b[q]=deck[j]}}
       self.tried+=1;let worth=|h:&[u8;2]|{let mut s=[0u8;7];s[..2].copy_from_slice(h);s[2..].copy_from_slice(&b);resort_games::poker::best(&s)};
       let v:Vec<_>=hands.iter().map(worth).collect();let top=*v.iter().max().unwrap();let ties=v.iter().filter(|x|**x==top).count() as f64;
       if v[0]==top{self.won+=1./ties}if v[of]==top{self.theirs+=1./ties}
    }
    if self.tried<all.min(600){return None}let of=|x:f64|(x*100./self.tried as f64).round() as u32;let (a,b)=(of(self.won),of(self.theirs));
    Some(if hands.len()==2{(a,100-a.min(100))}else{(a,b)})
 }
}
thread_local!{static CHANCES:std::cell::RefCell<Chances>=std::cell::RefCell::new(Chances::default())}
/// The line for the corner of the picture while the board is run out: `open` cards of it lie there.
pub(crate) fn chances(v:&Public,open:usize)->Option<String>{
    let p=v.pot.as_ref()?;let Face::Hands(r)=&v.face else{return None};if r.len()<2||r[1].cards.len()!=2||p.out&1!=0{return None}
    let mut hands=vec![[r[1].cards[0],r[1].cards[1]]];let mut champ=0;for (j,o) in p.others.iter().enumerate(){if let Some(o)=o{if p.out>>(j+1)&1==0&&o.face!=[255,255]{if j+1==tour::CHAMP{champ=hands.len()}hands.push(o.face)}}}
    let of=if champ>0{champ}else{1};let n=hands.len();let b:Vec<u8>=r[0].cards.iter().copied().take(open.min(5)).collect();if matches!(b.len(),1|2){return None}
    let (a,c)=CHANCES.with(|q|q.borrow_mut().step(&hands,&b,of))?;Some(if champ>0{format!("You   {a}%     ·     The Champ   {c}%")}else if n==2{format!("You   {a}%     ·     The other hand   {c}%")}else{format!("Your chance   {a}%")})
}
/// How long the new champion is shown, and whether he has seen enough (A).
pub(crate) const GLORY:u32=17_500;
static ENOUGH:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(crate) fn enough(){ENOUGH.store(true,std::sync::atomic::Ordering::Release);MOMENT.store(0,std::sync::atomic::Ordering::Release)}

/// What the picture has to show besides the game: 1 everything is in the middle, 2 there is a new champion.
static MOMENT:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
/// When he was last on his feet beside his chair as the new champion: until he sits again he has not left the table.
static UP:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
pub(crate) fn stands(t:u32){UP.store(t.max(1),std::sync::atomic::Ordering::Release)}
pub(crate) fn on_his_feet(t:u32)->bool{let u=UP.load(std::sync::atomic::Ordering::Acquire);u!=0&&t.wrapping_sub(u)<3500}
/// He has said in the middle of a hand that he wants to get up: he does when the hand is over.
pub(crate) static LEAVING:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(crate) fn leaving()->bool{LEAVING.load(std::sync::atomic::Ordering::Acquire)}
pub(crate) fn moment()->u8{MOMENT.load(std::sync::atomic::Ordering::Acquire)}
/// The record of a tournament as the panel and the stage need it.
pub(crate) fn tourney(h:&Holdem)->Option<Tourney>{
 let t=h.tour.as_ref()?;Some(Tourney{blinds:(h.small(),h.big()),hand:t.hand,places:t.place,fell:t.fell,back:t.back,over:t.over,prize:t.prize,open:t.begun&&!t.over,ticket:t.ticket,returned:h.returned})
}
#[cfg(test)]
mod final_tests{
 use super::*;use resort_games::{holdem::{Phase,PLAYER},holdem::bots::Move,table::TableGame,wager::BetSlip};
 fn enter(h:&mut Holdem){let mut s=BetSlip::default();let l=h.limits();s.add(&h.spots()[0],tour::ENTRY,l).unwrap();h.start(&s);}
 #[test]fn the_chances_are_right(){
    use resort_games::cards::card;let c=|r:u8,s:u8|card(r,s);let run=|h:&[[u8;2]],b:&[u8]|{let mut q=Chances::default();let mut n=0;loop{let r=q.step(h,b,1);n+=1;if n>60{return r.unwrap()}}};
    // aces against kings before the flop: 82 to 18; a pair against two higher cards: a coin
    let (a,k)=run(&[[c(1,0),c(1,1)],[c(13,2),c(13,3)]],&[]);assert!((80..=84).contains(&a)&&a+k==100,"{a} {k}");
    let (a,_)=run(&[[c(8,0),c(8,1)],[c(1,2),c(13,2)]],&[]);assert!((49..=56).contains(&a),"{a}");
    // a flush draw, three aces and four threes with one card to come: fifteen of forty-four
    let b=[c(2,0),c(9,0),c(13,1),c(4,2)];let (a,_)=run(&[[c(1,0),c(5,0)],[c(13,2),c(12,3)]],&b);assert_eq!(a,34);
    // the whole board lies there: one has won; and no answer for cards that are not known
    let b=[c(2,0),c(9,0),c(13,1),c(4,2),c(7,3)];assert_eq!(run(&[[c(1,0),c(5,0)],[c(13,2),c(12,3)]],&b),(0,100));assert_eq!(Chances::default().step(&[[0,0],[c(13,2),c(12,3)]],&b,1),None);
 }
 #[test]fn the_book_can_be_read_back_and_a_bad_one_is_a_new_one(){
    let mut b=Book::new();b.wins=2;b.entries=5;b.best=1;b.bracelet=true;b.read=Read{acts:9,raises:2,faced:4,folds:1};b.table=Some(std::array::from_fn(|i|i as u32));assert_eq!(Book::read(&b.text()),b);
    assert_eq!(Book::read("nonsense\nbest 99\nticket\ntable 1 2 3\n\u{0}"),Book::new());
 }
 #[test]fn a_tournament_is_counted_once_and_the_bracelet_goes_to_who_wins(){
    for win in [true,false]{
       let mut b=Book::new();b.ticket=true;b.bracelet=!win;let mut h=Holdem::tournament(7,true,Read::default());h.trials=6;enter(&mut h);assert!(!b.note(&h),"not in the middle of a hand");
       h.finish_now();assert!(b.note(&h));assert_eq!((b.entries,b.ticket,b.table.is_some()),(1,false,true));assert!(!b.note(&h));
       // it goes on another day
       let mut h=Holdem::resumed(9,b.table.as_ref().unwrap());h.trials=6;assert!(h.can_start_empty());
       { let t=h.tour.as_mut().unwrap();t.place=if win{[1,6,5,2,4,3]}else{[4,0,0,0,6,5]};t.over=true;t.prize=if win{20_000}else{0};}
       assert!(b.note(&h));assert_eq!((b.entries,b.wins,b.bracelet,b.best,b.table),(1,win as u32,win,if win{1}else{4},None));
    }
 }
 #[test]fn big_numbers(){assert_eq!([big(50),big(4000),big(24000),big(0)],["25,000","2,000,000","12,000,000","0"]);let _=(Phase::Idle,PLAYER,Move::Fold);}
}

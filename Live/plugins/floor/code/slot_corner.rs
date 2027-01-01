// What the guest sees of a machine's state while he plays it: small lines in the lower right corner of the game's screen (the owner,
// 22 Dec 2026: "I wanna see the actual machine, I don't want some screen to pop up of it" and "prompts in the bottom right hand
// corner that are small"). Credit, bet and win, and the buttons that do something now. Everything else is on the machine itself.
/// What the first button does now.
#[derive(Clone,Copy,Debug,PartialEq,Default)]
pub enum Act{#[default] Nothing,Spin,Cash,Skip}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Btn{A,B,UpDown,LeftRight,Left,Right,X,Y,Lb,Rb,Lt,/** all four arms of the cross */Cross}
#[derive(Clone,Debug,PartialEq)]
pub enum Bit{Text(String,u32),Key(Btn),/** in heights of the line */Gap(f32)}
/// One line, its height as a part of the screen's.
#[derive(Clone,Debug,PartialEq)]
pub struct Row{pub size:f32,pub bits:Vec<Bit>}
const PALE:u32=0xF7F3E8FF;const QUIET:u32=0xC3BDAFFF;const BRIGHT:u32=0xF3CC74FF;
const BUTTONS:f32=0.0195;const CHOICES:f32=0.0230;const MONEY:f32=0.0240;const NEWS:f32=0.0265;const FEAST:f32=0.0350;const LIST:f32=0.0195;
impl Row{
 fn new(size:f32)->Row{Row{size,bits:vec![]}}
 /// A line of its own, for the tables: what a hand came to, what a bet pays.
 pub fn word(s:&str,won:bool)->Row{Row::new(NEWS).text(s,if won{BRIGHT}else{PALE})}
 /// The lines of the tables: the buttons, the money, the choices.
 pub fn buttons()->Row{Row::new(BUTTONS)}
 pub fn money()->Row{Row::new(MONEY)}
 pub fn choices()->Row{Row::new(CHOICES)}
 pub fn news()->Row{Row::new(NEWS)}
 /// A button and what it does.
 pub fn does(self,k:Btn,s:&str)->Row{self.key(k,s)}
 /// Two buttons that do one thing.
 pub fn both(self,a:Btn,b:Btn,s:&str)->Row{let mut r=self.gap(1.1);r.bits.push(Bit::Key(a));r.bits.push(Bit::Gap(0.12));r.bits.push(Bit::Key(b));r.bits.push(Bit::Gap(0.35));r.text(s,PALE)}
 /// "Bet $15": what it is, quiet, and how much.
 pub fn pair(self,name:&str,value:&str)->Row{let r=self.gap(1.2);if value.is_empty(){return r.text(name,PALE)}r.text(name,QUIET).gap(0.4).text(value,PALE)}
 /// One of several words beside each other; the chosen one is bright.
 pub fn choice(self,s:&str,on:bool)->Row{self.gap(0.9).text(s,if on{BRIGHT}else{QUIET})}
 /// A quiet word behind the others.
 pub fn aside(self,s:&str)->Row{self.gap(0.9).text(s,QUIET)}
 pub fn said(self,s:&str,won:bool)->Row{self.gap(0.9).text(s,if won{BRIGHT}else{PALE})}
 pub fn is_empty(&self)->bool{self.bits.is_empty()}
 fn text(mut self,s:impl Into<String>,c:u32)->Row{let s=s.into();if !s.is_empty(){self.bits.push(Bit::Text(s,c))}self}
 fn gap(mut self,k:f32)->Row{if !self.bits.is_empty(){self.bits.push(Bit::Gap(k))}self}
 fn key(self,k:Btn,s:&str)->Row{let mut r=self.gap(1.1);r.bits.push(Bit::Key(k));r.bits.push(Bit::Gap(0.35));r.text(s,PALE)}
 #[cfg(any(test,debug_assertions))] pub fn words(&self)->String{self.bits.iter().map(|b|match b{Bit::Text(s,_)=>s.clone(),Bit::Gap(_)=>" ".into(),Bit::Key(k)=>format!("[{k:?}]")}).collect()}
}
fn whole(cents:i64)->String{let s=dollars(cents);let s=s.strip_suffix(".00").unwrap_or(&s).to_string();if s.starts_with('$'){s}else{format!("${s}")}}
fn money(cents:i64)->String{let s=dollars(cents);if s.starts_with('$'){s}else{format!("${s}")}}
/// The lines, the lowest first.
pub fn corner(s:&Scene)->Vec<Row>{
 let mut out=Vec::with_capacity(4);let mut keys=Row::new(BUTTONS);let mut news=Row::new(NEWS);
 match &s.overlay{
    Overlay::None=>{
       match s.act{
          Act::Nothing=>{}
          Act::Spin=>keys=keys.key(Btn::A,"Spin").key(Btn::B,"Cash out").key(Btn::UpDown,"Bet").key(Btn::Left,"Cash").key(Btn::Right,"Pays"),
          // the ticket in his pocket is the first thing to play with
          Act::Cash=>{keys=match s.ticket{Some(n)=>keys.key(Btn::A,&format!("Insert ticket {}",money(n))).key(Btn::Left,"Cash"),None=>keys.key(Btn::A,if s.credit>0{"Add cash"}else{"Insert cash"})}.key(Btn::B,if s.credit>0{"Cash out"}else{"Leave"}).key(Btn::UpDown,"Bet").key(Btn::Right,"Pays")}
          Act::Skip=>keys=keys.key(Btn::A,"Stop"),
       }
       if let Some((art,_,_))=s.banner{
          let title=match art{"b_encore"=>"Bonus","b_total"=>"Total win","b_jackpot"=>"Jackpot","b_bigwin"=>"Big win","b_megawin"=>"Mega win","b_legendary"=>"Legendary win",_=>"Feature"};
          news=Row::new(FEAST).text(title,BRIGHT);
          if let Some(l)=s.banner_line.as_ref().filter(|l|!l.is_empty()){news=news.gap(0.8).text(l.as_str(),PALE)}
          if let Some(n)=s.big_amount{news=news.gap(0.8).text(money(n),BRIGHT)}
       }else if let Some((_,_,label))=&s.wheel{news=Row::new(FEAST).text("Wheel",QUIET).gap(0.8).text(label.as_str(),BRIGHT)}
       else if let Some(m)=&s.message{news=news.text(m.as_str(),BRIGHT)}
       else if let Some(left)=s.respins{news=news.text(format!("{} held",s.held.len()),BRIGHT).gap(0.9).text(if left==1{"1 respin left".into()}else{format!("{left} respins left")},PALE)}
       else if let Some((n,left))=s.free_count{news=news.text(format!("Free spin {n}"),BRIGHT).gap(0.9).text(format!("{left} left"),PALE)}
    }
    Overlay::Bills{sel,wallet,tickets}=>{
       // his tickets, then the bills, all in one line; the bright one goes in
       let mut l=Row::choices().aside("Insert");
       for (i,n) in tickets.iter().enumerate().skip(sel.saturating_sub(2).min(tickets.len())).take(3){l=l.choice(&format!("Ticket {}",money(*n)),i==*sel)}
       for (i,&n) in crate::ledger::BILLS_CENTS.iter().enumerate(){l=l.choice(&whole(n),i+tickets.len()==*sel)}
       news=l.pair("Pocket",&whole(*wallet*100));
       keys=keys.key(Btn::A,"Insert").key(Btn::LeftRight,"Choose").key(Btn::B,"Back");
    }
    Overlay::Tickets{list,sel}=>{
       if let Some((id,cents,from))=list.get(*sel){news=news.text(format!("Ticket {id}"),QUIET).gap(0.6).text(money(*cents),BRIGHT).gap(0.8).text(format!("from {from}"),QUIET).gap(0.8).text(format!("{} of {}",sel+1,list.len()),PALE)}
       keys=keys.key(Btn::A,"Insert").key(Btn::LeftRight,"Choose").key(Btn::B,"Back");
    }
    Overlay::CashIn{cents,ticket,..}=>news=news.text(if *ticket{"Ticket in"}else{"Cash in"},QUIET).gap(0.6).text(money(*cents),BRIGHT),
    Overlay::Printing{cents,..}=>news=news.text("Printing ticket",QUIET).gap(0.6).text(money(*cents),BRIGHT),
    Overlay::TicketOut{cents,..}=>{news=news.text("Your ticket",QUIET).gap(0.6).text(money(*cents),BRIGHT);keys=keys.key(Btn::A,"Take it")}
    Overlay::Info{page}=>keys=keys.key(Btn::LeftRight,if *page==0{"How it plays"}else{"Pays"}).key(Btn::B,"Back"),
 }
 out.push(keys);
 let won=s.win>0;
 out.push(Row::new(MONEY).text("Credit",QUIET).gap(0.4).text(money(s.credit),PALE).gap(1.2).text("Bet",QUIET).gap(0.4).text(money(s.bet),PALE).gap(1.2).text("Win",QUIET).gap(0.4).text(money(s.win),if won{BRIGHT}else{PALE}));
 if !news.bits.is_empty(){out.push(news)}
 if let Overlay::Info{page}=s.overlay{
    let mut list:Vec<Row>=vec![Row::new(NEWS).text(s.game.title.as_str(),BRIGHT)];
    match edition(&s.game.id){
       Some(t) if page==0=>{list[0]=Row::new(NEWS).text(s.game.title.as_str(),BRIGHT).gap(1.).text(t.columns,QUIET);for (k,v) in t.pays{list.push(Row::new(LIST).text(*k,PALE).gap(1.).text(*v,BRIGHT))}}
       Some(t)=>{list.push(Row::new(LIST).text(t.mode,PALE));for l in t.tips{list.push(Row::new(LIST).text(l,PALE))}}
       None if page==0=>for (i,p) in s.game.pays.iter().enumerate(){if p.iter().any(|&n|n>0){list.push(Row::new(LIST).text(s.game.symbols.get(i).cloned().unwrap_or_default(),PALE).gap(1.).text(p.iter().map(|n|n.to_string()).collect::<Vec<_>>().join("  /  "),BRIGHT))}},
       None=>{list.push(Row::new(LIST).text("243 ways to win",PALE));list.push(Row::new(LIST).text("Three or more bring the free spins, and every win in them doubles",PALE))}
    }
    out.push(Row::new(BUTTONS*0.5));out.extend(list.into_iter().rev());
 }
 out
}
#[cfg(test)]
mod corner_tests{
 use super::*;
 fn scene(id:&str)->Scene{Scene::new(std::sync::Arc::new(crate::catalog::rules(id)))}
 fn words(s:&Scene)->Vec<String>{corner(s).iter().map(|r|r.words()).collect()}
 #[test]fn two_small_lines_and_nothing_else(){
    let mut s=scene("black-pearl");s.credit=25_000;s.bet=250;s.act=Act::Spin;
    let w=words(&s);assert_eq!(w.len(),2,"{w:?}");assert_eq!(w[0],"[A] Spin [B] Cash out [UpDown] Bet [Left] Cash [Right] Pays");assert_eq!(w[1],"Credit $250.00 Bet $2.50 Win $0.00");
    s.credit=0;s.act=Act::Cash;assert!(words(&s)[0].starts_with("[A] Insert cash [B] Leave"));
    s.act=Act::Skip;s.win=1250;let r=corner(&s);assert_eq!(r[0].words(),"[A] Stop");assert!(r[1].bits.contains(&Bit::Text("$12.50".into(),BRIGHT)));
    for r in corner(&s){assert!(r.size<=0.027)}
 }
 #[test]fn cash_and_tickets_go_through_the_same_lines(){
    let mut s=scene("standing-ovation");s.overlay=Overlay::Bills{sel:0,wallet:1234,tickets:vec![]};let w=words(&s);assert!(w[2].starts_with("Insert $20 $")&&w[2].contains("Pocket $1,234"),"{w:?}");assert!(w[0].contains("[LeftRight] Choose"));
    s.overlay=Overlay::Bills{sel:0,wallet:5,tickets:vec![4550,900]};let r=corner(&s);assert!(r[2].words().starts_with("Insert Ticket $45.50 Ticket $9.00 $20"),"{}",r[2].words());assert!(r[2].bits.contains(&Bit::Text("Ticket $45.50".into(),BRIGHT))&&r[2].bits.contains(&Bit::Text("$20".into(),QUIET)));
    s.overlay=Overlay::None;s.act=Act::Cash;s.credit=0;s.ticket=Some(4550);assert!(words(&s)[0].starts_with("[A] Insert ticket $45.50 [Left] Cash [B] Leave"));s.ticket=None;
    s.overlay=Overlay::Tickets{list:vec![(3,4550,"01S1".into()),(4,900,"02N1".into())],sel:1};assert_eq!(words(&s)[2],"Ticket 4 $9.00 from 02N1 2 of 2");
    s.overlay=Overlay::Tickets{list:vec![],sel:0};assert_eq!(words(&s).len(),2);
    s.overlay=Overlay::TicketOut{cents:4550,id:3};assert_eq!((words(&s)[2].as_str(),words(&s)[0].as_str()),("Your ticket $45.50","[A] Take it"));
 }
 #[test]fn features_and_the_pay_list(){
    let mut s=scene("the-vault");s.respins=Some(1);s.held=vec![(0,0,5),(1,1,2)];assert_eq!(words(&s)[2],"2 held 1 respin left");
    s.respins=None;s.banner=Some(("b_bigwin",1.,1.));s.big_amount=Some(12_500);assert_eq!(words(&s)[2],"Big win $125.00");
    s.banner=None;s.big_amount=None;s.free_count=Some((3,7));assert_eq!(words(&s)[2],"Free spin 3 7 left");
    for id in crate::catalog::titles(){let mut s=scene(id);for page in 0..2{s.overlay=Overlay::Info{page};let r=corner(&s);assert!(r.len()>5&&r.len()<22,"{id} {page}: {}",r.len());let high:f32=r.iter().map(|r|r.size*1.4).sum();assert!(high<0.62,"{id} {page} is {high} high");}}
 }
}

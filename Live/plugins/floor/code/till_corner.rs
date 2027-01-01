// The cashier, in the lower right corner like the machines and the DJ's list (the owner, 24 Dec 2026: "the same ugly ui that kills realism",
// "I really like how easy that menu system is"): the services under each other, the chosen one bright, what he has in his pockets under them,
// the buttons lowest. Nothing hides the teller. The lines, the lowest first.
pub fn till(w:&crate::cashier::Window,pocket:u64,chips:u64,line:&str)->Vec<Row>{
 use crate::cashier::{AMOUNTS,SERVICES};
 let m=|n:u64|whole(n.min(i64::MAX as u64) as i64);
 let purse=Row::money().pair("Cash",&m(pocket)).pair("Chips",&m(chips));let purse=match w.statement.vouchers{Some(t) if t>0=>purse.pair("Tickets",&m(t)),_=>purse};
 match w.phase{
  0=>vec![],
  1=>{
    let on=if w.buying{w.option}else{w.page};
    let mut r=vec![Row::buttons().does(Btn::UpDown,"Choose").does(Btn::A,"Select").does(Btn::B,if w.buying{"Back"}else{"Leave"}),purse];
    for i in (0..5).rev(){r.push(if w.buying{let q=Row::choices();let q=if AMOUNTS[i]>pocket{q.aside("not enough cash")}else{q};q.choice(&m(AMOUNTS[i]),on==i)}else{Row::choices().choice(SERVICES[i],on==i)})}
    r.push(Row::news().said(if w.buying{"Buy chips"}else{"Cashier"},false));r
  }
  2=>{
    let n=if w.option<5{AMOUNTS[w.option]}else{w.amount.unwrap_or(chips/100*100)};
    let (give,get)=match w.option{0..=4=>("cash","chips"),5=>("chips","cash"),6=>("chips","to checking"),_=>("tickets","cash")};
    vec![Row::buttons().does(Btn::A,"Confirm").does(Btn::B,"Back"),purse,Row::choices().pair("You get",&format!("{} {get}",m(n))),Row::choices().pair("You give",&format!("{} {give}",m(n)))]
  }
  _=>{
    let n=if w.paid{w.amount.or_else(||AMOUNTS.get(w.option).copied())}else{None};
    let mut r=vec![Row::buttons().does(Btn::A,"Done"),purse];if let Some(n)=n{r.push(Row::news().said(&m(n),true))}r.push(Row::news().said(line,false));r
  }
 }
}
#[cfg(test)] mod till_tests{
 use super::*;
 #[test] fn the_list_stands_in_the_corner(){
    let mut w=crate::cashier::Window::default();w.phase=1;w.cage=true;w.statement.vouchers=Some(3750);w.page=1;
    let r=till(&w,850000,150000,"");let s:Vec<String>=r.iter().map(|r|r.words()).collect();
    assert_eq!(s[0],"[UpDown] Choose [A] Select [B] Leave");assert_eq!(s[1],"Cash $8,500 Chips $1,500 Tickets $37.50");assert_eq!(s[2],"Leave cashier");assert_eq!(s[6],"Buy value chips");assert_eq!(s[7],"Cashier");
    assert!(r[5].bits.contains(&Bit::Text("Cash in chips".into(),BRIGHT)));
    w.buying=true;w.option=4;let r=till(&w,100000,0,"");assert_eq!(r[2].words(),"not enough cash $5,000");assert!(r[2].bits.contains(&Bit::Text("$5,000".into(),BRIGHT)));assert_eq!(r[6].words(),"$100");
    w.phase=2;w.option=1;let s:Vec<String>=till(&w,850000,0,"").iter().map(|r|r.words()).collect();assert_eq!(s[3],"You give $500 cash");assert_eq!(s[2],"You get $500 chips");
    w.phase=3;w.paid=true;let s:Vec<String>=till(&w,850000,0,"Value chips issued.").iter().map(|r|r.words()).collect();assert_eq!(s[3],"Value chips issued.");assert_eq!(s[2],"$500");
    for r in till(&w,1,1,"x"){assert!(r.size<=0.027)}
 }
}

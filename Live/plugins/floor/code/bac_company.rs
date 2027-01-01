// Baccarat in company: whoever else sits at the table bets on the Player or the Banker as well, now and then on the Tie, each with his own hand and in his own time, and he
// loses it or is paid when the player is. Until 31 December 2026 they sat there and watched him play alone ("Npc players should be playing", the owner).
// Nothing here touches the rules or anybody's money: it is only what lies on the felt.
/// The tables where it is dealt.
pub(crate) fn baccarat(id:&str)->bool{matches!(id,"01"|"02"|"03"|"T03"|"T06")}
/// A guest's chips on the felt: their key, and what he wins beside them 0x80 after it.
pub(crate) fn punter_key(chair:u8)->u32{0x7000+0x100*(chair.clamp(1,5) as u32-1)}
fn stir(a:u32,b:u32,c:u32)->u32{let mut x=a.wrapping_mul(0x9E37_79B9)^b.wrapping_mul(0x85EB_CA6B)^c.wrapping_mul(0xC2B2_AE35);x^=x>>15;x=x.wrapping_mul(0x2C1B_3C6D);x^=x>>12;x=x.wrapping_mul(0x297A_2D39);x^x>>15}
/// What the others at this table have in the round. `down`: whose chips lie already, one bit a chair. In a `Mate` it is his chair, where he bets (0 the Player, 1 the Banker, 2 the Tie) and
/// whether his chips lie, how much, and when he puts it down after the bets have been opened (ms of the scene).
pub(crate) fn punters(id:&str,chairs:u8,chair:u8,round:u32,down:u8)->Vec<Mate>{
 let table=id.bytes().fold(7u32,|a,b|a.wrapping_mul(31)^b as u32);
 // a table goes with the run: most of them are on the same side
 let side=(stir(table,round,1)%100<54) as u32;
 (1..=5u8).filter(|&n|n!=chair&&chairs>>(n-1)&1==1).filter_map(|n|{
    let who=table.wrapping_add(n as u32*97);let h=stir(who,round,5);
    // this one he lets go by
    if h%13==0{return None}
    let spot=if (h/13)%31==0{2}else if (h>>12)%4==0{1-side}else{side};
    // sums that are a few chips each, and that a Banker's win can be paid on
    let sums:&[u32]=if id.starts_with('T'){&[300,400,700,800,1500,2000,3000,4000]}else{&[60,80,80,120,160,200,300,400]};
    // everybody has a bet of his own, and now and then he goes a step up
    let k=(stir(who,0,11) as usize+((h>>20)%4==0) as usize)%sums.len();let sum=if spot==2{sums[0]/3}else{sums[k]};
    Some(Mate{seat:n,cards:[spot as u8,down>>(n-1)&1],ante:sum,trips:1350+stir(who,round,3)%3300,prog:0})
 }).collect()
}
/// Who sits there just now, one bit a chair.
fn beside_him()->u8{
 #[cfg(test)]{BESIDE.with(|b|b.get())}
 #[cfg(not(test))]{company().1}
}
#[cfg(test)]thread_local!{pub(crate) static BESIDE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};}
#[cfg(test)]mod bac_company_tests{
 use super::*;
 fn table(id:&'static str,state:State,p:&[u8],b:&[u8],own:u32)->Public{let mut v=puppet_tests::table(state,&[],&[],id);v.face=Face::Hands(vec![CardRow::new("Player",p),CardRow::new("Banker",b)]);v.placed=vec![0,own,0,0,0];v}
 /// The cards of round `n`, two for each: the Player wins, the Banker, nobody, the Player.
 fn cards(n:u32)->(Vec<u8>,Vec<u8>){match n%4{0=>(vec![0x18,0x1A],vec![0x25,0x2B]),1=>(vec![0x16,0x1A],vec![0x27,0x2C]),2=>(vec![0x17,0x1A],vec![0x27,0x2D]),_=>(vec![0x19,0x1D],vec![0x36,0x3B])}}
 #[test]fn whoever_sits_at_baccarat_bets_and_loses_or_is_paid(){
    let mut told=vec![];
    for (id,sit,own) in [("02",0b10010u8,3u8),("T03",0b00010,4),("01",0b01011,5)]{
       BESIDE.with(|b|b.set(sit));let mut show=Show::default();let mut t=50_000f64;let mut was:Vec<(u32,[f32;3])>=vec![];let mut fast=0f32;let (mut bets,mut draws,mut lost,mut ties)=(0,0,0,0);let mut longest=0f64;
       for round in 0..48u32{
          let open=table(id,State::Betting,&[],&[],50);let until=t+[600.,2500.,5200.,9000.][(round/4%4) as usize];let mut deeds=vec![];
          while t<until{let mut out=vec![];show.turn(&open,None,t,own,&mut out);deeds.extend(show.deeds());was=out.iter().filter(|q|matches!(q.thing,Thing::Chips(..))).map(|q|(q.key,q.at)).collect();t+=16.}
          let (p,b)=cards(round);let done=table(id,State::Result{until:9_000_000},&p,&b,50);let began=t;let mut said=false;let mut seen:Vec<(u32,Mate)>=vec![];
          loop{let mut out=vec![];show.turn(&done,None,t,own,&mut out);deeds.extend(show.deeds());
             let chips:Vec<(u32,[f32;3])>=out.iter().filter(|q|matches!(q.thing,Thing::Chips(..))).map(|q|(q.key,q.at)).collect();
             for (k,at) in &chips{if let Some((_,a))=was.iter().find(|w|w.0==*k){fast=fast.max(len3(sub3(*at,*a))/0.016)}}
             was=chips.clone();
             if !said&&t>began+1900.{said=true;let mates=punters(id,sit,own,show.rounds,0xFF);
                for m in &mates{let k=punter_key(m.seat);assert!(chips.iter().any(|c|c.0==k),"{id} round {round}: chair {} has no chips on the felt",m.seat);seen.push((k,*m))}
                assert!(!chips.iter().any(|c|c.0>=0x7000&&!mates.iter().any(|m|(punter_key(m.seat)..punter_key(m.seat)+0x20).contains(&c.0))),"{id} round {round}: somebody else's chips")}
             if !show.busy()&&t>began+3000.{
                let count=|c:&[u8]|resort_games::baccarat::total(c);let win=match count(&p).cmp(&count(&b)){std::cmp::Ordering::Greater=>0,std::cmp::Ordering::Less=>1,_=>2u8};
                for (k,m) in &seen{let there=chips.iter().any(|c|c.0==*k);let paid=chips.iter().any(|c|(k+0x80..k+0xA0).contains(&c.0));let n=|d:Did|deeds.iter().filter(|x|x.0==m.seat&&x.1==d).count();
                   assert_eq!(n(Did::Bet),1,"{id} round {round}: chair {} bets {} times",m.seat,n(Did::Bet));bets+=1;
                   if m.cards[0]==win{assert!(there&&paid,"{id} round {round}: chair {} won and is not paid",m.seat);assert_eq!(n(Did::Draw),1);draws+=1}
                   else if win==2{assert!(there&&!paid&&n(Did::Draw)==0,"{id} round {round}: chair {} pushes",m.seat);ties+=1}
                   else{assert!(!there&&!paid&&n(Did::Draw)==0,"{id} round {round}: chair {} lost and has chips",m.seat);lost+=1}}
                longest=longest.max(t-began);break}
             t+=16.;assert!(t<began+60_000.,"{id} round {round} does not end")}
          t+=400.;
       }
       told.push(format!("{id}: {bets} bets, {draws} drawn in, {lost} lost, {ties} pushed; a round takes up to {:.1} s, chips move at up to {fast:.1} m/s",longest/1000.));assert!(bets>40&&draws>10&&lost>10);
    }
    BESIDE.with(|b|b.set(0));println!("{}",told.join("\n"));
 }
}

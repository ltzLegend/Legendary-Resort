use crate::{catalog,host::Key::{self,*},machine::{Floor,Phase,StepKind},sim::SimHost,ledger::Op};
use std::{path::Path,collections::BTreeSet};
fn make()->(SimHost,Box<Floor>){
 let mut h=SimHost::new(10_000,18391).cues(include_str!("../data/all-cues.txt"));
 let f=catalog::load(&mut h,Path::new("../data")).unwrap();(h,f)
}
fn tick(f:&mut Floor,h:&mut SimHost,dt:u64,k:Option<Key>){
 if let Some(k)=k{h.keys.push_back(k)}
 h.now+=dt;f.tick(h);
 f.book.verify().unwrap();
 let unused=f.book.unused().iter().map(|v|v.amount).sum::<i64>();
 let held=100*(h.wallet+f.owed_dollars)+f.book.credit+unused+f.book.printer.as_ref().map_or(0,|t|t.amount);
 assert_eq!(held,1_000_000+f.book.won-f.book.paid);
 if let Some(s)=&f.session {assert!(s.shown.0<=f.book.credit,"{} > {} on {}",s.shown.0,f.book.credit,f.game.id)}
}
fn join(f:&mut Floor,h:&mut SimHost,i:usize){
 let s=f.stations[i].clone();let before=f.book.to_text();let cash=h.wallet;
 h.pos=Some(s.seat);tick(f,h,32,None);
 let name=f.title_for(i).to_owned();
 assert!(h.offer.as_ref().unwrap().contains(&name),"{:?} {}",h.offer,name);
 h.press_offer=true;tick(f,h,32,None);tick(f,h,720,None);
 assert_eq!(f.session.as_ref().unwrap().st,i);assert_eq!(f.game.id,s.game);
 assert_eq!(f.book.to_text(),before);assert_eq!(cash,h.wallet);
 assert_eq!(f.session.as_ref().unwrap().phase,Phase::Ready);
}
fn fund(f:&mut Floor,h:&mut SimHost){
 // tickets lie first in the line, the bills after them: the thousand is the last one
 tick(f,h,24,Some(Left));assert_eq!(f.session.as_ref().unwrap().phase,Phase::BillMenu{sel:0});
 for _ in 0..f.book.unused().len()+2{tick(f,h,24,Some(Right))}tick(f,h,24,Some(A));tick(f,h,1670,None);
 assert_eq!(f.book.credit,100_000);
}
fn leave(f:&mut Floor,h:&mut SimHost){
 tick(f,h,33,Some(B));
 if f.book.printer.is_some(){
    tick(f,h,2300,None);assert_eq!(f.session.as_ref().unwrap().phase,Phase::TicketOut);
    tick(f,h,33,Some(A));tick(f,h,33,Some(B));
 }
 tick(f,h,625,None);
 assert!(f.session.is_none());assert!(f.book.at.is_none());assert!(f.book.printer.is_none());
}
fn transfer(f:&mut Floor,h:&mut SimHost){
 let t=f.book.unused()[0].clone();let before=h.wallet;
 // his newest ticket goes in with one press
 tick(f,h,23,Some(A));tick(f,h,1700,None);
 assert_eq!(f.book.credit,t.amount);assert_eq!(h.wallet,before);assert!(f.book.unused().is_empty());
 assert!(f.book.apply(&f.stations[f.session.as_ref().unwrap().st].id,&Op::Insert{id:t.id}).is_err());
}
fn still(f:&Floor,kind:&str){
 let path=format!("../build/frames/{}-{}.bgra",f.game.id,kind);
 std::fs::create_dir_all("../build/frames").unwrap();
 let bytes=f.canvas.px.iter().flat_map(|u|u.to_le_bytes()).collect::<Vec<_>>();
 assert_eq!(bytes.len(),720*1280*4);
 std::fs::write(path,bytes).unwrap()
}
#[test]fn each_of_192_uses_a_single_physical_game_and_can_move_one_ticket(){
 let (mut h,mut f)=make();let mut seen=BTreeSet::new();let mut seen_room=BTreeSet::new();let mut counts=[0,0];
 let older=crate::play::offers();assert_eq!(older.len(),31);
 let mut report=String::from("station,level,game,start_cents,last_cents,before,after\n");
 for i in 0..f.stations.len(){
    let s=f.stations[i].clone();
    let m=crate::motions::mark(s.id.as_bytes(),0).unwrap();
    let spot=crate::world(m.foot);
    assert!(crate::gap(s.seat,spot)<0.0001 && (s.seat[2]-spot[2]).abs()<0.005,"{} {:?} {:?}",s.id,spot,s.seat);
    assert!(!older.iter().any(|(id,_)|id==s.id.as_bytes()));
    join(&mut f,&mut h,i);
    let high=s.seat[2]>10.;counts[high as usize]+=1;
    let first=f.bet_cents(0);
    let name=s.game.clone();
    let max=f.game.cost * *f.game.levels.last().unwrap() as u64 * *f.game.denom_cents.last().unwrap();
    if high{assert!(first>=2200)}
    if seen_room.insert((name.clone(),high)){
        let n=f.game.levels.len()*f.game.denom_cents.len();
        let mut prev=first;
        for _ in 1..n{
          tick(&mut f,&mut h,32,Some(Up));
          let bet=f.bet_cents(f.session.as_ref().unwrap().level_ix);
          assert!(bet>=prev,"{} {}",name,bet);prev=bet;
        }
        assert_eq!(f.bet_cents(f.session.as_ref().unwrap().level_ix),max as i64);
        for _ in 1..n{tick(&mut f,&mut h,32,Some(Down))}
        assert_eq!(f.bet_cents(f.session.as_ref().unwrap().level_ix),first);
        tick(&mut f,&mut h,32,Some(Right));tick(&mut f,&mut h,32,Some(Right));tick(&mut f,&mut h,32,Some(B));
        assert_eq!(f.book.credit,0);
    }
    if i==0{fund(&mut f,&mut h)}else{transfer(&mut f,&mut h)}
    let before=f.book.credit;
    if before<first{tick(&mut f,&mut h,25,Some(Left));tick(&mut f,&mut h,25,Some(Right));tick(&mut f,&mut h,25,Some(Right));tick(&mut f,&mut h,25,Some(A));tick(&mut f,&mut h,1750,None)}
    let paid=f.book.paid;let won=f.book.won;let rev=f.book.rev;
    let unique=seen.insert(name.clone());
    if unique{still(&f,"start")}
    tick(&mut f,&mut h,40,Some(A));
    assert_eq!(f.book.rev,rev+1);
    assert_eq!(f.book.paid-paid,first);
    let show=f.session.as_ref().unwrap().show.as_ref().unwrap();
    let duration=show.dur;
    assert_eq!(f.book.won-won,show.steps.iter().map(|s|s.pays).sum::<i64>());
    tick(&mut f,&mut h,410,None);
    if unique{still(&f,"spin")}
    tick(&mut f,&mut h,duration,None);
    let session=f.session.as_ref().unwrap();
    assert_eq!(session.shown,(f.book.credit,f.book.won-won));
    assert_eq!(f.book.rev,rev+1);
    if unique{still(&f,"stop")}
    report.push_str(&format!("{},{},{},{},{},{},{}\n",s.id,if high{"salon"}else{"main"},name,first,max,before,f.book.credit));
    leave(&mut f,&mut h);
    assert_eq!(f.book.unused().len(),1,"cent audit {}",s.id);
 }
 assert_eq!((seen.len(),seen_room.len(),counts),(22,27,[172,39]));
 let q=f.book.unused()[0].amount as u64;
 let who=crate::Id(114,5);let mut payer=crate::economy::Session::default();payer.attach(who);
 let quote=(f.book.rev,q);
 let paid=crate::bank::payout(&mut payer,who,b"C02",quote,&mut f.book).unwrap();
 assert_eq!(paid+f.book.unused().iter().map(|t|t.amount as u64).sum::<u64>(),q);
 assert!(crate::bank::payout(&mut payer,who,b"C01",quote,&mut f.book).is_err());
 std::fs::write("../build/cabinets-checked.csv",report).unwrap();
}
#[test]fn floor_join_no_spend_one_press_slot_then_back(){
 let (mut h,mut f)=make();let i=f.stations.iter().position(|s|s.id=="18S1").unwrap();
 join(&mut f,&mut h,i);assert_eq!(h.wallet,10_000);fund(&mut f,&mut h);
 let bet=f.bet_cents(0);tick(&mut f,&mut h,24,Some(A));assert_eq!(f.book.paid,bet);
 tick(&mut f,&mut h,24,Some(A));assert_eq!(f.book.paid,bet);
 tick(&mut f,&mut h,400_000,None);leave(&mut f,&mut h);assert_eq!(f.book.paid,bet);
}
#[test]fn play_each_bonus_with_exactly_one_charge_and_a_matching_replay(){
 let (mut h,mut f)=make();
 let mut counts=[0,0,0];
 for id in ["dealers-choice","top-billing","house-money","diamond-district","penthouse-key","the-vault","amethyst-crown","black-pearl","champagne-tower","velvet-rope","standing-ovation","lagoon-lights","sapphire-nights"] {
   let i=f.stations.iter().position(|s|s.game==id).unwrap();join(&mut f,&mut h,i);
   if f.book.unused().is_empty(){fund(&mut f,&mut h)}else{transfer(&mut f,&mut h)}
   let g=f.game.clone();
   let seed=(1..400_000).find(|k|{let s=g.spin(g.levels[0],&mut crate::engine::Rng::new(*k),true);
        s.feature.is_some()||s.hold.is_some()||s.wheel.is_some()}).expect(id);
   f.seed_replay(seed);
   let paid=f.book.paid;let won=f.book.won;
   tick(&mut f,&mut h,24,Some(A));
   let show=f.session.as_ref().unwrap().show.as_ref().unwrap();
   let mut sample=vec![];
   for st in &show.steps {
     match &st.kind {
        StepKind::Hold{..}=>{counts[0]+=1;sample.push((st.at+st.dur-1,"hold"))},
        StepKind::Wheel{..}=>{counts[1]+=1;sample.push((st.at+st.dur-1,"wheel"))},
        StepKind::Reels{free:Some(_),..}=>{counts[2]+=1;sample.push((st.at+st.dur-1,"free"))},
        _=>{}
     }
   }
   let duration=show.dur;let amount=show.steps.iter().map(|s|s.pays).sum::<i64>();
   assert_eq!(amount,f.book.won-won,"bad replay for {}",id);
   assert!(!sample.is_empty(),"no bonus {}",id);
   let mut elapsed=0;let mut captures=BTreeSet::new();
   for (at,style) in sample{
      tick(&mut f,&mut h,at-elapsed,None);elapsed=at;
      if captures.insert(style){still(&f,style)}
   }
   tick(&mut f,&mut h,duration-elapsed+1,None);
   assert_eq!(f.session.as_ref().unwrap().shown,(f.book.credit,amount));
   assert_eq!(f.book.paid-paid,f.bet_cents(0));leave(&mut f,&mut h)
 }
 assert!(counts.iter().all(|k|*k>0));
}
#[test]fn occupied_chair_cannot_charge_and_broken_art_cannot_reuse_last_title(){
 let (mut h,mut f)=make();let i=1;h.pos=Some(f.stations[i].seat);
 f.occupied[i]=true;h.press_offer=true;tick(&mut f,&mut h,40,None);
 assert!(f.session.is_none());f.occupied[i]=false;
 f.stations[i].game="missing-test-title".into();h.press_offer=true;tick(&mut f,&mut h,50,None);
 assert!(f.session.is_none());assert_eq!(f.book.rev,0);assert_eq!(h.wallet,10_000);
}
/// What the real reels are told, for every title and every feature. The list goes to the reel plugin's own checks too.
#[test]fn the_reels_hear_all_a_feature_does(){
 let (mut h,mut f)=make();let mut out=String::new();let mut again=0;
 for id in crate::catalog::titles(){
   let i=f.stations.iter().position(|s|s.game==id).unwrap();join(&mut f,&mut h,i);
   if f.book.unused().is_empty(){fund(&mut f,&mut h)}else{transfer(&mut f,&mut h)}
   let g=f.game.clone();let k0=h.events.len();
   let seed=(1..60_000).find(|k|{let s=g.spin(g.levels[0],&mut crate::engine::Rng::new(*k),true);s.feature.is_some()||s.hold.is_some()||s.wheel.is_some()}).unwrap_or(3);
   f.seed_replay(seed);tick(&mut f,&mut h,24,Some(A));
   let (d,holds)={let w=f.session.as_ref().unwrap().show.as_ref().unwrap();(w.dur,w.steps.iter().filter(|x|matches!(x.kind,StepKind::Hold{..})).count())};
   let mut t=0;while t<d+100{tick(&mut f,&mut h,20,None);t+=20}
   // once more, and the reels are stopped by hand
   if f.book.credit>=f.bet_cents(0){tick(&mut f,&mut h,24,Some(A));tick(&mut f,&mut h,330,None);tick(&mut f,&mut h,24,Some(A));tick(&mut f,&mut h,400_000,None);}
   leave(&mut f,&mut h);
   let l:Vec<&str>=h.events[k0..].iter().filter(|e|e.0=="legendary.slots").map(|e|e.1.as_str()).collect();
   let n=l.iter().filter(|e|e.contains("again")).count();assert_eq!(n,holds.saturating_sub(1),"{id}");again+=n;
   assert!(l.iter().filter(|e|e.contains("\"stop\"")).count()>=l.iter().filter(|e|e.contains("\"spin\"")).count(),"{id}");
   assert!(l.iter().any(|e|e.contains("\"at\":[0,")),"{id}: a stop by hand is at once {l:?}");
   for e in l{out.push_str(e);out.push('\n')}
 }
 assert!(again>20,"{again}");std::fs::write("../build/slot-events.txt",out).unwrap();
}

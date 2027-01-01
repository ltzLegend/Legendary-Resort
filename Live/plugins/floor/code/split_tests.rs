// A pair is split, and split again, up to four hands, at every chair of both kinds of tables: every card and every chip keeps its place or goes
// where a hand takes it, no hand of cards lies on its neighbour, and at the end one bet after the other is settled.
use super::*;
fn at(state:State,id:&'static str,hands:&[&[u8]],play:usize,bets:&[u32],placed:&[u32])->Public{
 let mut rows=vec![CardRow::new("Dealer",if matches!(state,State::Result{..}){&[0x16,0x0A,0x24]}else{&[0x16,0]})];
 for (k,h) in hands.iter().enumerate(){rows.push(CardRow::new(if hands.len()==1{"Your hand"}else if k==play&&state==State::Playing{"Playing"}else{["Hand 1","Hand 2","Hand 3","Hand 4"][k]},h).with_bet(bets[k]))}
 Public{single:true,placed:placed.to_vec(),face:Face::Hands(if state==State::Betting{vec![CardRow::new("Dealer",&[]),CardRow::new("Your hand",&[])]}else{rows}),title:"Blackjack",id,state,age:0,limit:(10,500),
    bet:if state==State::Betting{10}else{0},paid:0,stake:if state==State::Betting{0}else{bets.iter().sum()},chip:10,result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}
}
const P:State=State::Playing;const R:State=State::Result{until:1<<40};
/// 8 8, split three times (the second time the first hand, then the one in the middle), a double, and the end: lost, won, nobody, won.
fn story(id:&'static str)->Vec<(u32,Public)>{
 let ten=[10u32;4];let mut two=ten;two[1]=20;
 vec![(0,at(State::Betting,id,&[&[]],0,&[0],&[])),(1500,at(P,id,&[&[0x08,0x18]],0,&ten[..1],&[])),
  (6500,at(P,id,&[&[0x18,0x28],&[0x08]],0,&ten[..2],&[])),(10_500,at(P,id,&[&[0x28,0x05],&[0x18],&[0x08]],0,&ten[..3],&[])),(14_000,at(P,id,&[&[0x28,0x05,0x17],&[0x18],&[0x08]],0,&ten[..3],&[])),
  (17_500,at(P,id,&[&[0x28,0x05,0x17],&[0x18,0x38],&[0x08]],1,&ten[..3],&[])),(21_000,at(P,id,&[&[0x28,0x05,0x17],&[0x38,0x03],&[0x18],&[0x08]],1,&ten,&[])),
  (25_000,at(P,id,&[&[0x28,0x05,0x17],&[0x38,0x03,0x1A],&[0x18,0x09],&[0x08]],2,&two,&[])),(29_000,at(P,id,&[&[0x28,0x05,0x17],&[0x38,0x03,0x1A],&[0x18,0x09,0x02,0x01,0x11],&[0x08,0x02]],3,&two,&[])),
  (36_000,at(R,id,&[&[0x28,0x05,0x17],&[0x38,0x03,0x1A],&[0x18,0x09,0x02,0x01,0x11],&[0x08,0x02]],3,&two,&[20,40,10,0])),(48_000,at(State::Betting,id,&[&[]],0,&[0],&[]))]
}
#[test]fn up_to_four_hands_from_the_pair_to_the_end(){
 for id in ["09","T02"]{for chair in 1..=5u8{
    let cloth=Cloth::of(id).unwrap();let tale=story(id);let mut b=Board::new();b.real=true;b.half=true;let start=70_000u32;
    let mut was:std::collections::HashMap<u32,(Thing,[f32;3])>=Default::default();let mut hand:Option<[P3;2]>=None;let mut quick=[0f32;2];let mut jump=(0f32,0u32,0u32);let mut near=9f32;let mut taken:Vec<(u32,u32)>=vec![];let mut on=0f32;
    for step in 0..6800u32{let ms=step*8;let t=start+ms;let k=tale.iter().rposition(|q|q.0<=ms).unwrap();let v=&tale[k].1;let own=t as f64/STEP;
       if let Face::Hands(r)=&v.face{let r=r.clone();if v.state==State::Betting{b.deal=Deal::default()}else{b.deal.sync(v,&r,own as u32)}}b.station=id;let mut out=vec![];
       let s=b.play(v,own,t,chair,&mut out).unwrap();let p=[s.hands[0].at,s.hands[1].at];
       if let Some(q)=hand{for h in 0..2{let z=len3(sub3(p[h],q[h]))/0.008;if z>6.{eprintln!("{id} chair {chair} hand {h} at {ms}: {z:.1} m/s")}quick[h]=quick[h].max(z)}}hand=Some(p);
       let mut keys:Vec<u32>=out.iter().map(|q|q.key).collect();keys.sort_unstable();let all=keys.len();keys.dedup();assert_eq!(keys.len(),all,"{id} {chair} at {ms}: a name twice");
       let now:std::collections::HashMap<u32,(Thing,[f32;3])>=out.iter().map(|q|(q.key,(q.thing,q.at))).collect();
       for (key,(thing,to)) in &now{if *key==NEXT{continue}if let Some((o,from))=was.get(key){
          if matches!(thing,Thing::Card(_)){assert!(o==thing||*key==0x101||*key<0x200,"{id} {chair} at {ms}: card {key:x} is another one: {o:?} {thing:?}")}
          // the bet of the next round is a new one
          let d=len3(sub3(*to,*from));if d>jump.0&&ms!=tale.last().unwrap().0{jump=(d,*key,ms)}}}
       // the cards of different hands, where they lie: 63 by 89 millimetres, none on the other
       if v.state==P&&b.deal.pair_at.is_none()&&b.deal.rows.iter().flatten().all(|a|(own-a.when as f64)*STEP>1000.){
          let rows=&b.deal.rows;let of=|key:u32|(1..rows.len()).find(|&j|rows[j].iter().any(|a|0x200+a.id as u32==key));
          let lie:Vec<(usize,[f32;3],f32)>=out.iter().filter(|q|(0x200..0x300).contains(&q.key)).filter_map(|q|Some((of(q.key)?,q.at,q.turn[2]))).collect();
          assert_eq!(lie.len(),rows.iter().skip(1).map(|r|r.len()).sum::<usize>());
          let (h,w)=blackjack_anchors(id.starts_with('T'),chair);let up=unit((h.0-w.0,h.1-w.1));let half=|c:&(usize,[f32;3],f32)|if (c.2-lie[0].2).cos().abs()<0.5{(0.0445,0.0315)}else{(0.0315,0.0445)};
          for a in &lie{for c in &lie{if a.0<c.0{
             let (p,q)=(cloth.own(a.1),cloth.own(c.1));let (dx,dy)=(q.0-p.0,q.1-p.1);let (x,y)=((dx*up.1-dy*up.0).abs(),(dx*up.0+dy*up.1).abs());let (e,f)=(half(a),half(c));
             near=near.min((x-e.0-f.0).max(y-e.1-f.1));}}}
       }
       // his hand lies on the card he draws away
       let (_,m)=b.spread(own);if b.deal.pair_at.is_some()&&(APART.0..APART.1).contains(&m){let arm=(blackjack_anchors(id.starts_with('T'),chair).0.0>0.6) as usize^1;let top=b.deal.rows[b.deal.pair][0].id as u32;
          let q=cloth.own(now[&(0x200+top)].1);on=on.max((q.0-p[arm][0]).hypot(q.1-p[arm][1]))}
       for q in was.keys(){if v.state==R&&(0x1000..0x5000).contains(q)&&*q&0xF00==0&&*q&0xFFF<7&&!now.contains_key(q){taken.push((*q>>12,ms-36_000))}}
       was=now;
    }
    // a hit at the far seat of the wide tables is the longest way there is
    assert!(quick[0]<6.0&&quick[1]<6.0,"{id} {chair}: {quick:?}");
    assert!(jump.0<0.045,"{id} {chair}: {:x} goes {:.0} mm in one picture at {}",jump.1,jump.0*1000.,jump.2);
    assert!(near> -0.0005,"{id} {chair}: two hands lie {:.0} mm on each other",-near*1000.);
    assert!(on<0.035,"{id} {chair}: his hand is {:.0} mm from the card",on*1000.);
    assert!(was.keys().all(|k|*k==NEXT||*k>=0x1000&&*k<0x1010),"{id} {chair}: left on the felt: {:x?}",was.keys().collect::<Vec<_>>());
 }}
}
/// The bets of four hands lie between the two side bets, with room for what is won and for a doubled one.
#[test]fn the_bets_have_room(){
 for n in 1..=4usize{let row:Vec<f32>=(1..=n).map(|j|bet_lane(j,n)).collect();for w in row.windows(2){assert!((w[0]-w[1]-0.045).abs()<1e-5)}
    assert!(row.iter().all(|x|x.abs()+0.0195<ASIDE[0].0-0.0195+0.0005));assert!((row.iter().sum::<f32>()).abs()<1e-5);
    let lanes:Vec<f32>=(1..=n).map(|j|lane(j,n)).collect();assert!(lanes.windows(2).all(|w|w[0]>w[1]));assert!((lanes.iter().sum::<f32>()).abs()<1e-5);}
}

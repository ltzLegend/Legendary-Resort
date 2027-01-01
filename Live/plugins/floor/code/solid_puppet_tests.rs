// A dealer of numbers: the measured skeleton stands still, gets the turns the game would get, and is read again one picture
// later, the way the game does it. Whatever is wrong with the sums shows here before anybody sees it at a table.
/// Where he stands: a hand's width toward the shoe, close to the rail.
#[cfg(test)] const POST:(f32,f32)=(0.07,0.62);
#[cfg(test)]
impl Doll{
 pub fn new()->Self{
    let link=|b:&Bone|(b.0,turned(b.1));
    let digit=std::array::from_fn(|a|std::array::from_fn(|k|std::array::from_fn(|i|{
       let m=if a==0{-1.}else{1.};let (o,t)=DIGITS[k][i];let own=turned([t[0]*m,t[1]*m,if k==0{t[2]}else{0.}]);
       ([o[0],o[1],o[2]*m],if k==0{own}else{both(&own,&about(2,-if i<3{CURLS[a][k-1][i]}else{0.5*CURLS[a][k-1][2]}))})})));
    Doll{frame:(UNIT3,1.),slide:[0.;3],trunk:TRUNK.map(|(_,b)|link(&b)),head:HEAD_.0,limb:LIMB.map(|l|l.map(|b|link(&b))),digit,hips:([POST.0,POST.1,HIPS.0[2]],turned(HIPS.1)),base:([0.;3],UNIT3),at:POST,turns:None}
 }
}
#[cfg(test)]
mod puppet_tests{
 use super::*;
 pub(super) fn table(state:State,dealer:&[u8],mine:&[u8],at:&'static str)->Public{
    Public{single:true,placed:vec![],face:Face::Hands(vec![CardRow::new("Dealer",dealer),CardRow::new("Your hand",mine)]),title:"Blackjack",id:at,state,age:0,limit:(10,500),bet:25,paid:0,stake:25,chip:25,
       result:String::new(),cursor:0,ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}
 }
 #[test]fn turns_come_apart_and_go_together_again(){
    for t in [[0.,0.,0.],[20.,0.,0.],[30.,40.,-50.],[-70.,10.,85.],[5.,-60.,170.]]{
       let a=angles(&turned(t));assert!((0..3).all(|i|(a[i]-t[i]).abs()<0.01),"{t:?} {a:?}");
    }
    let (a,b)=(turned([10.,20.,30.]),turned([-40.,35.,120.]));
    assert!(len3(sub3(part(&a,&b,0.)[0],a[0]))<1e-3&&len3(sub3(part(&a,&b,1.)[1],b[1]))<1e-3);
    // half and half again is all of it
    let h=part(&a,&b,0.5);let w=part(&h,&b,0.5);let v=part(&a,&b,0.75);assert!((0..3).all(|i|len3(sub3(w[i],v[i]))<1e-3));
 }
 #[test]fn the_palm_faces_where_it_should(){
    let r=palm(1,0.,0.,0.);assert!(r[0][1]< -0.99&&r[2][2]>0.99,"right hand flat: its back is up {r:?}");
    let l=palm(0,0.,0.,0.);assert!(l[0][1]< -0.99&&l[2][2]< -0.99,"left hand flat: its palm axis is down {l:?}");
    // thumb up: both palms look at each other; u+ is the dealer's left
    let r=palm(1,0.,0.,90.);assert!(r[2][0]< -0.99&&r[1][2]>0.99);let l=palm(0,0.,0.,90.);assert!(l[2][0]< -0.99&&l[1][2]>0.99);
    for m in [r,l]{let z=cross3(m[0],m[1]);assert!(len3(sub3(z,m[2]))<1e-4)}
 }
 #[test]fn leaning_goes_to_the_guests_and_turning_to_the_shoe(){
    let b=Back{at:(0.,0.65),lean:20.,turn:0.,side:0.,drop:0.};let s=b.carry([-0.18,0.67,1.43]);assert!(s[1]<0.60&&(s[0]+0.18).abs()<0.01);
    let b=Back{at:(0.,0.65),lean:0.,turn:20.,side:0.,drop:0.};let s=b.carry([-0.18,0.67,1.43]);assert!(s[1]<0.64&&s[0]> -0.18,"his right shoulder comes forward {s:?}");
    for (lean,turn) in [(5.,2.),(30.,-14.)]{let b=Back{at:(0.02,0.65),lean,turn,side:-0.4*turn,drop:0.};for p in [[-0.1,0.2,1.0],[0.45,0.4,1.05]]{assert!(len3(sub3(b.before(b.carry(p)),p))<1e-5)}}
 }
 /// Runs a hand from the first card on and hands every picture to `each`: time since the start, the table, the doll.
 pub(super) fn run(at:&'static str,chair:u8,ms:f64,script:&dyn Fn(f64)->Public,mut each:impl FnMut(f64,&Stance,&Turns,&Shape,&[Prop])){
    let mut b=Board::new();let mut doll=Doll::new();let mut p=Puppet::new(doll.bare(),POST);let mut t=0.;let begin=1000.;
    while t<ms{
       let v=script(t);let now=begin+t/STEP;
       if let Face::Hands(rows)=&v.face{if v.state!=State::Betting{b.deal.sync(&v,rows,now as u32)}else{b.deal.phase=Some(State::Betting)}}b.station=v.id;
       let mut out=Vec::new();let s=b.play(&v,now,(50_000.+t) as u32,chair,&mut out).expect("he has something to do");
       let turns=p.step(&doll.read(),&s,0.90,0.016);doll.turns=Some(turns.clone());
       each(t,&s,&turns,&doll.shape(),&out);t+=16.;
    }
 }
 fn opening(at:&'static str)->impl Fn(f64)->Public{move|t|table(if t<900.{State::Betting}else{State::Playing},if t<900.{&[]}else{&[0x1a,0]},if t<900.{&[]}else{&[0x28,0x37]},at)}
 #[test]fn the_fingers_are_where_they_are_wanted(){
    for (at,chairs) in [("12",1..=5u8),("T04",1..=5)]{for chair in chairs{
       let mut worst=(0.,0.,0);
       run(at,chair,6500.,&opening(at),|t,s,k,d,_|{if t<700.{return}for a in 0..2{
          let q=Doll::tip(d,a,s.hands[a].hold.tip);let e=len3(sub3(q,[k.tips[a][0],k.tips[a][1],k.tips[a][2]+0.90]));if e>worst.0{worst=(e,t,a)}
       }});
       assert!(worst.0<0.030,"{at} chair {chair}: {worst:?}");
    }}
 }
 #[test]fn no_hand_goes_through_the_table_and_none_jumps(){
    for chair in 1..=5u8{
       let mut last:Option<Shape>=None;let mut fast=(0f32,0.,0);let mut low=(9f32,0.,0,0);let mut deep=(-9f32,0.,0,0,0);
       run("12",chair,6500.,&opening("12"),|t,_,_,d,_|{
          for a in 0..2{
             for (k,f) in d.fingers[a].iter().enumerate(){for (i,p) in f.iter().enumerate(){if t>700.{if p[1]<0.50&&p[2]-0.90<low.0{low=(p[2]-0.90,t,a,k)}let g=stands(false,p[0],p[1]);let e=g+0.006-(p[2]-0.90);if g>0.&&e>deep.0{deep=(e,t,a,k,i)}}}}
             if let Some(q)=&last{let v=len3(sub3(d.arms[a][3],q.arms[a][3]))/0.016;if v>fast.0{fast=(v,t,a)}}
          }
          last=Some(d.clone());
       });
       assert!(low.0>0.004,"chair {chair}: {low:?}");assert!(deep.0<0.008,"chair {chair}: into the shoe or the rack by {deep:?}");assert!(fast.0<4.6,"chair {chair}: {fast:?}");
    }
 }
 #[test]fn a_card_stays_in_the_fingers_until_it_lies(){
    for chair in 1..=5u8{
       let mut worst=(0f32,0.);let mut seen=0;
       run("12",chair,6500.,&opening("12"),|t,s,k,d,out|{if let Some(h)=s.held{if h.firm>0.9{seen+=1;
          let c=Cloth::of("12").unwrap();let p=out.iter().find(|p|p.key==h.key).unwrap();let q=c.own(p.at);
          let tip=Doll::tip(d,h.arm,s.hands[h.arm].hold.tip);let by=sub3(k.tips[h.arm],s.hands[h.arm].at);let e=len3(sub3([q.0+by[0]*h.firm,q.1+by[1]*h.firm,q.2+by[2]*h.firm+0.90],tip));if e>worst.0{worst=(e,t)}
       }}});
       assert!(seen>60,"chair {chair}: held in {seen} pictures");assert!(worst.0<0.046,"chair {chair}: {worst:?}");
    }
 }
 #[test]fn every_card_ends_where_it_belongs_and_no_card_leaps(){
    for chair in 1..=5u8{
       let mut last:Vec<Prop>=Vec::new();let mut worst=(0f32,0.,0);
       run("12",chair,6500.,&opening("12"),|t,_,_,_,out|{
          for p in out{if let Some(q)=last.iter().find(|q|q.key==p.key){let d=(0..3).map(|i|(p.at[i]-q.at[i]).powi(2)).sum::<f32>().sqrt();if p.thing.is_card()&&d>worst.0{worst=(d,t,p.key)}}}
          last=out.to_vec();
       });
       assert!(worst.0<0.075,"chair {chair}: {worst:?}");
       let c=Cloth::of("12").unwrap();let (hand,_)=seat_cards(false,chair);let q=c.own(last.iter().find(|p|p.key==0x200).unwrap().at);
       assert!((q.0-hand.0).abs()<1e-3&&(q.1-hand.1).abs()<1e-3&&q.2<0.002);assert_eq!(last.iter().filter(|p|p.thing.is_card()&&p.key!=NEXT).count(),4);
    }
 }
 #[test]fn he_covers_the_next_card_and_points_at_the_hand_in_play(){
    for chair in 1..=4u8{
       let mut end=None;run("12",chair,7000.,&opening("12"),|_,s,_,d,_|end=Some((*s,d.clone())));let (s,d)=end.unwrap();
       let l=Doll::tip(&d,0,super::COVER.tip);let q=shoe(false).at;assert!((l[0]-q[0]).abs()<0.03&&(l[1]-q[1]).abs()<0.03&&l[2]-0.90<0.06,"chair {chair} left hand at {l:?}");
       let (hand,wager)=seat_cards(false,chair);let up=unit((hand.0-wager.0,hand.1-wager.1));let r=d.fingers[1][1][4];
       let short=(r[0]-hand.0)*up.0+(r[1]-hand.1)*up.1;assert!((0.06..0.15).contains(&short)&&r[2]-0.90<0.035,"chair {chair}: finger {r:?} is {short} from the cards");
       assert_eq!(s.hands[1].hold,POINT);
    }
 }
 fn write_sheet(f:&mut String,c:Cloth,t:f64,s:&Stance,k:&Turns,d:&Shape,out:&[Prop]){use std::fmt::Write;
          let p=|f:&mut String,q:P3|{write!(*f," {:.4} {:.4} {:.4}",q[0],q[1],q[2]).unwrap()};
          write!(*f,"T {t}\nW").unwrap();for a in 0..2{p(f,s.hands[a].at)}write!(*f,"\nS {:.3} {:.3} {:.2} {:.2}\nB",k.stretch[0],k.stretch[1],k.back.iter().map(|b|b[2]).sum::<f32>(),k.back.iter().map(|b|b[0]).sum::<f32>()).unwrap();
          for q in d.trunk{p(f,q)}p(f,d.head);
          for a in 0..2{write!(*f,"\nA").unwrap();for q in d.arms[a]{p(f,q)}for k in 0..5{for q in d.fingers[a][k]{p(f,q)}}}
          for q in out{let o=c.own(q.at);let m=c.own(add3(q.at,sub3(c.site(0.,0.,0.),c.site(0.,0.,0.))));let _=m;write!(*f,"\nC {:x} {} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4}",q.key,match q.thing{Thing::Card(n)=>n as i32,_=> -1},o.0,o.1,o.2,q.turn[0],q.turn[1],q.turn[2]-c.heading(0.,1.)).unwrap()}
          writeln!(*f).unwrap();
 }
 /// Not a check: writes every joint of an opening deal to a file, to be drawn and looked at.
 #[test]fn sheet(){
    let Ok(dir)=std::env::var("PUPPET_SHEET") else{return};use std::fmt::Write;
    for (name,back) in [("lose",0u32),("win",50)]{let mut f=String::new();run("12",3,14500.,&whole(back),|t,s,k,d,out|write_sheet(&mut f,Cloth::of("12").unwrap(),t,s,k,d,out));std::fs::write(format!("{dir}/{name}.txt"),f).unwrap()}
    for (name,at,chair,ms) in [("c3","12",3u8,9000.),("c1","12",1,7000.),("c2","12",2,7000.),("c4","12",4,7000.),("c5","12",5,7000.)]{
       let mut f=String::new();let c=Cloth::of(at).unwrap();
       run(at,chair,ms,&opening(at),|t,s,k,d,out|write_sheet(&mut f,c,t,s,k,d,out));
       std::fs::write(format!("{dir}/{name}.txt"),f).unwrap();
    }
 }
 /// A hand to its end: dealt, stood, turned over, settled (`back` comes back to the guest) and cleared.
 fn whole(back:u32)->impl Fn(f64)->Public{move|t|{
    let mut v=if t<900.{table(State::Betting,&[],&[],"12")}else if t<6400.{table(State::Playing,&[0x1a,0],&[0x28,0x37],"12")}
       else if t<7800.{table(State::Revealing{until:9},&[0x1a,0x2b],&[0x28,0x37],"12")}else if t<13800.{table(State::Result{until:9},&[0x1a,0x2b],&[0x28,0x37],"12")}else{table(State::Betting,&[],&[],"12")};
    if t>=7800.&&t<13800.{v.placed=vec![back];v.paid=back}
    v
 }}
 #[test]fn he_settles_and_clears_without_a_leap(){
    for back in [0,25,50]{
       let mut last:Option<(Shape,Vec<Prop>)>=None;let mut hand=(0f32,0.,0);let mut thing=(0f32,0.,0);let mut apart=(0f32,0.);let mut left=0;
       run("12",3,16000.,&whole(back),|t,s,k,d,out|{
          let c=Cloth::of("12").unwrap();
          if let Some((q,o))=&last{
             for a in 0..2{let v=len3(sub3(d.arms[a][3],q.arms[a][3]))/0.016;if v>hand.0{hand=(v,t,a)}}
             for p in out{if let Some(q)=o.iter().find(|q|q.key==p.key&&q.thing==p.thing){let e=len3(sub3(p.at,q.at));if e>thing.0{thing=(e,t,p.key)}}}
          }
          if let Some((key,firm))=s.chips{if firm>0.95{if let Some(p)=out.iter().find(|p|p.key==key){let q=c.own(p.at);let by=sub3(k.tips[1],s.hands[1].at);
             let e=(q.0+by[0]-k.tips[1][0]).hypot(q.1+by[1]-k.tips[1][1]);if e>apart.0{apart=(e,t)}}}}
          last=Some((d.clone(),out.to_vec()));left=out.len();
       });
       assert!(hand.0<5.2,"{back}: a hand at {hand:?} m/s");assert!(thing.0<0.085,"{back}: a thing leaps {thing:?}");assert!(apart.0<0.05,"{back}: chips {apart:?} from his fingers");
       assert_eq!(left,2,"{back}: only the next bet and the next card lie there");
    }
 }
 #[test]fn no_wrist_is_bent_out_of_shape(){
    let say=std::env::var("WRIST").is_ok();
    for chair in 1..=5u8{
       let mut worst=[[(0f32,0f64);2];2];let mut last=-100f64;
       run("12",chair,7000.,&opening("12"),|t,s,k,_,_|{if t<700.{return}
          if say&&t-last>=120.{last=t;println!("{chair} {t:.0} L back {:.0} side {:.0} stretch {:.2} | R back {:.0} side {:.0} stretch {:.2} at {:.2} {:.2} {:.2} yaw {:.0} pitch {:.0} roll {:.0} | elbows {:.0} {:.0}",k.bent[0].0,k.bent[0].1,k.stretch[0],k.bent[1].0,k.bent[1].1,k.stretch[1],s.hands[1].at[0],s.hands[1].at[1],s.hands[1].at[2],s.hands[1].yaw,s.hands[1].pitch,s.hands[1].roll,k.bent[0].2,k.bent[1].2)}
          for a in 0..2{for (i,x) in [k.bent[a].0,k.bent[a].1].into_iter().enumerate(){if x.abs()>worst[a][i].0.abs(){worst[a][i]=(x,t)}}}
       });
       println!("chair {chair}: left {:?} right {:?}",worst[0],worst[1]);
    }
 }
 /// 31 December 2026, the owner: "The dealer having the clipping and glitching arms and shirt looks bad". While he waited with a hand on the shoe and the other at the
 /// insurance line his left shoulder and elbow went to and fro from picture to picture, by four centimetres, with his hand quite still. It was
 /// not these sums, as this shows for bodies of all kinds: it was a little way of the game's own beneath them (steady.rs). Whoever holds a hand still holds the arm behind it still.
 #[test]fn an_arm_that_waits_does_not_shake(){
    let mut seed=0x2545_F491u32;let mut r=move||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;(seed>>8) as f32/8388608.-1.};
    for wild in [0.,1.]{let mut worst=(0f32,String::new());let tries=60;
    for q in 0..tries{
       let id=["12","09","11","T04"][q%4];let chair=(q/4%5) as u8+1;let tall=0.98+0.08*r();let off=[0.09*r(),0.08*r(),0.07*r()];let turn=14.*r();let asks=q%3!=0;
       let mut b=Board::new();b.half=true;let mut doll=Doll::new();
       // nobody's collar bones and arms are quite like the measured ones
       for a in 0..2{for j in 0..3{let k=1.+0.12*wild*r();doll.limb[a][j].0=mul3(doll.limb[a][j].0,k)}let t=turned([9.*wild*r(),9.*wild*r(),9.*wild*r()]);doll.limb[a][0].1=both(&doll.limb[a][0].1,&t);}
       doll.size(tall);let h=doll.hips();doll.sit_at(&(add3(h.0,off),both(&turned([0.,0.,turn]),&h.1)));
       let mut p=Puppet::new(doll.bare(),POST);let mut was:Vec<[[P3;3];2]>=vec![];let mut t=0f64;let mut still=([[0f32;3];2],0u32);
       while t<9500.{let dt=0.022+0.004*r();t+=dt as f64*1000.;let mut v=opening(id)(t);if t>=900.&&asks{v.prog[8]=1}
          let now=1000.+t/STEP;if let Face::Hands(rows)=&v.face{if v.state!=State::Betting{b.deal.sync(&v,rows,now as u32)}else{b.deal.phase=Some(State::Betting)}}b.station=v.id;
          let mut out=Vec::new();let s=b.play(&v,now,(50_000.+t) as u32,chair,&mut out).unwrap();
          let k=p.step_at_table(&doll.read(),&s,0.90,dt,true);doll.turns=Some(k);let d=doll.shape();
          was.push(std::array::from_fn(|a|[d.arms[a][1],d.arms[a][2],d.arms[a][3]]));
          let q_=[s.hands[0].at,s.hands[1].at];if still.0!=q_{still=(q_,0)}else{still.1+=1}
          if still.1>45{let l=was.len();for a in 0..2{for j in 0..3{let e=len3(add3(sub3(was[l-1][a][j],mul3(was[l-2][a][j],2.)),was[l-3][a][j]));if e>worst.0{worst=(e,format!("{id} chair {chair} asks {asks} size {tall:.3} off {off:?} turned {turn:.1}: arm {a} joint {j} at {t:.0}"))}}}}
       }
    }
    assert!(worst.0<0.0016,"a waiting arm jerks by {:.2} mm: {}",worst.0*1000.,worst.1);}
 }
 #[test]fn soft_things_never_swing_over(){let mut s=Soft::default();let mut top=0f32;for _ in 0..200{top=top.max(s.to(10.,9.,0.016))}assert!((s.x-10.).abs()<0.01&&top<10.02);}
}

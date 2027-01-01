//! Poker uses measured hand positions relative to the dealer's right. The
//! dealer's base scenario, ownership and bone checks remain in Shift.
use super::{Pose,ease};
use crate::display::{DealerStroke,DealerStrokes};
use DealerStroke::*;
fn target(ultimate:bool,chair:u8)->f32{
    let offsets=if ultimate{[-0.6354,-0.4245,-0.1278,0.1951,0.4864,0.6754]}
                else{[-0.7054,-0.8256,-0.4150,0.4450,0.8357,0.6797]};
    offsets.get(chair.wrapping_sub(1) as usize).copied().unwrap_or(0.)
            /if ultimate{0.6754}else{0.8357}
}
fn sample(ultimate:bool,stroke:DealerStroke,age:u32,chair:Option<u8>)->Option<Pose>{
    let t=age as f32;
    let a=|x,y,z,w|ease(t-x,y)*(1.-ease(t-z,w));
    let mut p=[[0.;3];8];
    match stroke{
      Give(_)|Draw|Opening=>{
         let launch=if ultimate{180.}else{150.};
         if t>=launch+338.{return None}
         let ready=a(0.,114.,launch+135.,203.);
         let draw=a(0.,launch-67.,launch-54.,92.);
         let reach=a(launch-80.,100.,launch+48.,160.);
         let tip=a(launch-32.,66.,launch+52.,104.);
         let release=a(launch+10.,65.,launch+81.,109.);
         // Hold'em events identify the actual printed destination of each pitch.
         // UTH pitches to the active guest only. Draw is the short pitch onto
         // the dealer's half of the cloth or to the common row.
         let n=match stroke{Draw=>0,Give(slot) if !ultimate=>slot,_=>chair.unwrap_or(3)};
         let side=target(ultimate,n);
         let aim=side*reach;
         let push=reach*if n==0{0.46}else{1.-0.12*side.abs()};
         p[0]=[5.1*ready+1.4*push,0.,4.8*aim-1.5*draw];
         p[1]=[4.1*ready+2.2*push,0.,9.8*aim-2.8*draw];
         p[2]=[-9.8*ready-6.7*draw,2.1*draw,3.8*ready];
         p[3]=[1.3*draw,-7.4*ready-9.1*draw,3.8*draw];
         p[4]=[4.8*draw,1.8*tip,-4.2*draw];
         p[5]=[12.6*ready+15.3*push,2.8*push,-5.9*ready+10.7*aim];
         p[6]=[-3.9*push,16.2*ready-11.3*push,6.7*aim];
         p[7]=[-5.1*push+12.8*tip,3.2*release,6.5*aim-4.3*tip];
      }
      Turn=>{
         if age>=576{return None}
         let lean=a(0.,141.,356.,220.);
         let take=a(0.,112.,177.,152.);
         let flip=a(83.,125.,259.,160.);
         let spread=a(166.,156.,380.,164.);
         p[0]=[5.4*lean,0.,3.5*spread-1.9*take];
         p[1]=[6.7*lean,0.,5.6*spread-3.7*take];
         p[2]=[-9.*lean,1.2*take,2.7*lean];
         p[3]=[0.,-8.8*lean,2.5*take];
         p[4]=[2.3*lean,0.,0.];
         p[5]=[17.5*lean+5.1*take,2.1*lean,-8.3*lean+10.*spread];
         p[6]=[-4.*take,12.*lean+5.5*flip,6.*spread];
         p[7]=[-9.*take+10.*flip,-6.*take+21.*flip,-7.*flip+5.*spread];
      }
      Gather=>{
         if age>=952{return None}
         let lean=a(0.,245.,542.,410.);
         let sweep=lean*(1.-2.*ease(t-166.,415.));
         let draw=a(95.,210.,560.,247.);
         let aim=lean*target(ultimate,chair.unwrap_or(3));
         p[0]=[6.*lean,0.,2.1*aim+2.3*sweep];
         p[1]=[6.6*lean,0.,4.9*aim+3.*sweep];
         p[2]=[-12.*lean-4.2*draw,2.*draw,5.*lean];
         p[3]=[0.,-8.1*lean-5.3*draw,-4.2*sweep];
         p[4]=[3.3*draw,1.7*lean,-4.4*sweep];
         p[5]=[17.*lean+11.8*draw,3.2*lean,-6.*lean+8.*aim+10.8*sweep];
         p[6]=[-2.8*lean,17.*lean-10.8*draw,6.7*aim+4.2*sweep];
         p[7]=[-5.7*lean+10.*draw,5.4*sweep,4.1*aim-3.6*draw];
      }
    }
    Some(p)
}
pub(super) fn pose(ultimate:bool,timeline:DealerStrokes,chair:Option<u8>)->Option<Pose>{
    let (stroke,age)=timeline[0]?;
    let mut next=sample(ultimate,stroke,age,chair)?;
    if age<132{
       if let Some((prior,ms))=timeline[1]{
          if let Some(from)=sample(ultimate,prior,ms,chair){
              let mix=ease(age as f32,132.);
              for (to,x) in next.iter_mut().flatten().zip(from.into_iter().flatten()){
                  *to=x+(*to-x)*mix
              }
          }
       }
    }
    Some(next)
}

#[cfg(test)]mod poker_dealer_tests{
 use super::*;
 #[test]fn directs_each_flick_to_the_correct_printed_chair(){
    for u in [false,true]{
       let launch=if u{180}else{150};
       let aim=|k|sample(u,Give(if u{1}else{k}),launch+20,Some(if u{k}else{3})).unwrap()[1][2];
       for k in 1..=3{assert!(aim(k)<0.)}
       for k in 4..=6{assert!(aim(k)>0.)}
       let mut all=(1..=6).map(|k|aim(k).to_bits()).collect::<Vec<_>>();all.sort();all.dedup();
       assert_eq!(all.len(),6);
       assert!(sample(u,Draw,launch+20,Some(3)).unwrap()[1][2].abs()<0.7);
       assert!(sample(u,Turn,210,Some(3)).unwrap()[7][1]>14.);
       assert!(sample(u,Gather,480,Some(3)).unwrap()[5][0]>21.);
    }
 }
 #[test]fn overlapping_pitch_cadence_stays_continuous_and_returns_to_idle(){
    for u in [true,false]{
       let period=if u{200}else{245};
       let mut events:Vec<_>=if u{vec![Give(1),Draw,Give(1),Draw,Draw,Draw,Draw,Draw,Draw]}
          else{(0..12).map(|n|Give(1+n%6)).collect()};
       events.extend([Turn,Gather]);
       let mut clock=[None;2];
       let mut prev=[[0.;3];8];
       let end=period*(events.len()-1) as u32;
       for ms in 0..=end+1000{
          for (_,t) in clock.iter_mut().flatten(){*t+=1}
          if ms%period==0&&ms<=end{clock=[Some((events[(ms/period)as usize],0)),clock[0]]}
          let p=pose(u,clock,Some(3)).unwrap_or_default();
          for (a,b) in prev.iter().flatten().zip(p.iter().flatten()){
             assert!(b.is_finite()&&b.abs()<=31.&&(*a-*b).abs()<0.5,"u={u} at {ms} {a} {b}");
          }
          prev=p
       }
       assert_eq!(prev,[[0.;3];8]);
       assert!(pose(u,[None;2],Some(3)).is_none())
    }
 }
}

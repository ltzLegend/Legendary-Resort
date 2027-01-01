// Relative offsets in degrees for the existing eight verified tags. The idle
// scenario still owns the root, stance and base motion. No card values here.
use super::{ease,Pose};
use crate::display::{DealerStroke,DealerStrokes};
use DealerStroke::*;
const FLIGHT:f32=245.;
const PITCH:f32=180.;
const BETWEEN:f32=300.;
fn shape(t:f32,on:f32,rise:f32,down:f32,fall:f32)->f32{
    ease(t-on,rise)*(1.-ease(t-down,fall))
}
fn sample(stroke:DealerStroke,age:u32,chair:Option<u8>)->Option<Pose>{
    let t=age as f32;
    let target:f32=match chair {Some(1)=>1.,Some(2)=>0.56,Some(4)=>-0.56,Some(5)=>-1.,_=>0.};
    let mut pose=[[0.;3];8];
    match stroke{
      Opening|Give(_)|Draw=>{
        let n=match stroke{Opening=>4,Give(k)=>k.clamp(1,3),_=>1};
        let last=PITCH+BETWEEN*(n-1) as f32;
        let relax=if stroke==Draw{155.}else{218.};
        if t>=last+FLIGHT+relax{return None}
        let ready=shape(t,0.,162.,last+FLIGHT,relax);
        let (mut left,mut aim,mut push,mut flick,mut release)=(0.,0.,0.,0.,0.);
        for j in 0..n{
            let u=t-(PITCH+BETWEEN*j as f32);
            let home=stroke==Draw || (stroke==Opening&&j%2==1);
            let side=if home{0.}else if matches!(stroke,Give(2..=3)){
                (target+if j==0{0.17}else{-0.17}).clamp(-1.,1.)
            }else{target};
            let reach=shape(u,-79.,156.,91.,138.);
            let pick=shape(u,-169.,117.,-42.,93.);
            let wrist=shape(u,-22.,88.,73.,105.);
            let follow=shape(u,44.,92.,147.,90.);
            left+=pick;
            push+=reach*if home{0.49}else{1.};
            aim+=side*reach;
            flick+=wrist;
            release+=follow;
        }
        pose[0]=[6.4*ready+1.1*push,0.,4.6*aim-2.6*left];
        pose[1]=[4.7*ready+1.9*push,0.,9.4*aim-5.5*left];
        // Left arm manages the shoe. Right arm follows through at release.
        pose[2]=[-12.5*ready-9.*left,3.*left,4.8*ready];
        pose[3]=[1.2*left,-8.5*ready-13.5*left,5.*left];
        pose[4]=[4.6*left,1.4*flick,-5.8*left];
        pose[5]=[14.8*ready+16.5*push,3.*push,-6.*ready+10.5*aim];
        pose[6]=[-4.1*push,21.*ready-15.7*push,7.*aim];
        pose[7]=[-6.*push+14.7*flick,3.*release,7.*aim-5.*flick];
      }
      Turn=>{
        if age>=590{return None}
        // Fingers are not assumed available. Tip the wrist during the same
        // 180..425 ms flip used by the felt painter, then clear the next draw.
        let a=shape(t,0.,173.,399.,191.);
        let dip=shape(t,55.,144.,285.,150.);
        let turn=shape(t,178.,128.,321.,141.);
        let lift=shape(t,234.,102.,356.,138.);
        pose[0]=[6.2*a,0.,-1.4*dip];
        pose[1]=[7.1*a,0.,1.8*turn];
        pose[2]=[-10.*a,0.,2.1*a];
        pose[3]=[0.,-9.2*a,3.*a];
        pose[4]=[2.2*a,0.,0.];
        pose[5]=[16.8*a+5.5*dip,1.4*a,-5.5*a];
        pose[6]=[-4.3*dip,11.6*a+5.1*lift,-1.6*dip+8.4*turn];
        pose[7]=[-8.3*dip+9.*lift,-5.8*dip+23.5*turn,-9.*turn];
      }
      Gather=>{
        if age>=1000{return None}
        let reach=shape(t,0.,281.,607.,393.);
        let collect=shape(t,128.,231.,564.,274.);
        let cross=reach*(1.-2.*ease(t-225.,414.));
        pose[0]=[7.*reach,0.,3.3*target*reach+2.*cross];
        pose[1]=[6.5*reach,0.,5.*target*reach+3.*cross];
        pose[2]=[-11.*reach-3.*collect,1.6*collect,3.8*reach];
        pose[3]=[0.,-9.*reach-4.2*collect,2.7*cross];
        pose[4]=[3.*collect,2.4*reach,-3.6*cross];
        pose[5]=[18.*reach+10.*collect,3.*reach,-6.*reach+9.*target*reach+10.3*cross];
        pose[6]=[-3.*reach,18.*reach-10.*collect,6.4*target*reach+4.4*cross];
        pose[7]=[-6.*reach+10.*collect,5.*cross,3.9*target*reach-3.*collect];
      }
    }
    Some(pose)
}
pub(super) fn pose(timeline:DealerStrokes,chair:Option<u8>)->Option<Pose>{
    let (cue,age)=timeline[0]?;
    let mut next=sample(cue,age,chair)?;
    // A natural or double can turn immediately after the last card lands.
    // Blend the residual reach back into the new stroke to avoid a one-frame pop.
    if age<150{
        if let Some((prior,ms))=timeline[1]{
            if let Some(from)=sample(prior,ms,chair){
                let a=ease(age as f32,150.);
                for (v,prev) in next.iter_mut().flatten().zip(from.into_iter().flatten()){
                    *v=prev+(*v-prev)*a;
                }
            }
        }
    }
    Some(next)
}

#[cfg(test)]mod checks{
    use super::*;
    #[test]fn bj_dealer_curve_bounds_and_return(){
        for slot in 1..=5{
            for stroke in [Opening,Turn,Give(1),Give(2),Give(3),Draw,Gather]{
                let mut prev=[[0.;3];8];let mut moved=false;
                for age in (0..1700).step_by(10){
                    let x=sample(stroke,age,Some(slot)).unwrap_or_default();
                    for (v,w) in x.iter().flatten().zip(prev.iter().flatten()){
                        assert!(v.is_finite() && v.abs()<=32.5,"out of range {stroke:?} {slot} {age} {v}");
                        assert!((v-w).abs()<=4.5,"rough {stroke:?} {slot} {age}: {v} vs {w}");
                        moved|=v.abs()>8.;
                    }
                    prev=x;
                }
                assert!(moved);
                assert_eq!(prev,[[0.;3];8]);
            }
        }
    }
    #[test]fn bj_dealer_alternates_and_turns(){
        let q=|stroke,t,slot|sample(stroke,t,Some(slot)).unwrap();
        for t in [256,856]{
            let left=q(Opening,t,1);let right=q(Opening,t,5);
            assert!(left[1][2]>8. && right[1][2]< -8.);
            let home=q(Opening,t+300,1);
            assert!(home[5][0]+5.<left[5][0]);
            assert!(home[1][2].abs()<0.2)
        }
        assert!(q(Turn,302,3)[7][1]>16.);
        assert!(q(Gather,280,3)[5][2]>q(Gather,663,3)[5][2]+9.);
        assert!(sample(Turn,599,Some(1)).is_none() && sample(Draw,599,Some(1)).is_none());
        assert!(pose([None,None],Some(3)).is_none());
    }
    #[test]fn bj_dealer_no_snap_from_hand_into_flip(){
        for (stroke,end) in [(Opening,1325),(Give(1),425),(Give(2),725),(Give(3),1025)]{
            let mut prev=sample(stroke,end,Some(1)).unwrap();
            for t in (0..590).step_by(10){
                let q=pose([Some((Turn,t)),Some((stroke,end+t))],Some(1)).unwrap();
                for (v,w) in q.iter().flatten().zip(prev.iter().flatten()){
                    assert!((v-w).abs()<=4.5,"abrupt transition {stroke:?} {t} ms");
                }
                prev=q;
            }
        }
    }
}

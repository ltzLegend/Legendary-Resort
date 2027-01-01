//! Display only. No input, card values, outcomes, actor handles or money in the clip reader.
use crate::V;
use crate::display::{DealerStroke as Stroke, DealerStrokes};
type Pose<const N:usize> = [V;N];
struct Track<const N:usize>(&'static [(u32,[[i16;3];N])]);
include!("p3_data.rs");

fn mix<const N:usize>(a:Pose<N>, b:Pose<N>, u:f32)->Pose<N>{
    std::array::from_fn(|i|std::array::from_fn(|j| a[i][j]+(b[i][j]-a[i][j])*u))
}
impl<const N:usize> Track<N>{
    fn at(&self,ms:u32)->Option<Pose<N>>{
        let time=ms.checked_mul(1000)?;
        let next=self.0.partition_point(|(t,_)| *t<=time);
        // Never hold the last pose. The normal ownership code releases the joint mask.
        let &(b,y)=self.0.get(next)?;
        let (a,x)=self.0[next-1];
        let u=(time-a) as f32/(b-a) as f32;
        Some(std::array::from_fn(|i|std::array::from_fn(|j|{
            let left=x[i][j] as f32;
            (left+(y[i][j] as f32-left)*u)*0.01
        })))
    }
}
fn blackjack(id:&[u8])->Option<usize>{
    match id{
        b"05"|b"06"|b"09"|b"10"|b"11"|b"12"=>Some(0),
        b"T02"|b"T04"|b"T05"=>Some(1),
        _=>None
    }
}
fn by_chair<const N:usize>(bank:&[Track<N>],base:usize,n:u8,age:u32)->Option<Pose<N>>{
    // Anchors count from the dealer's left. In the game chair 1 is on the dealer's right.
    if !(1..=5).contains(&n){return None}
    let i=base+(n as usize-1)/2;
    let a=bank[i].at(age)?;
    if n%2==1 {Some(a)} else {Some(mix(a,bank[i+1].at(age)?,0.5))}
}
pub(crate) fn guest(id:&[u8],chair:u8,cue:u8,age:u32)->Option<Pose<5>>{
    if let Some(v)=cabinet(id){
        if cue==1{return SPIN[v].at(age)}
        // A slot win is not a blackjack chip collection. Preserve the ambient
        // reaction at the bank, with the unsupported spine movement removed.
        if !matches!(cue,5|10){return None}
        let mut reaction=crate::motions::pose(cue,age)?;
        reaction[0]=[0.;3];
        return Some(reaction)
    }
    let Some(table)=blackjack(id) else{return crate::motions::pose(cue,age)};
    if !(1..=5).contains(&chair){return None}
    let base=table*13;
    let index=match cue {
        2=>0,3=>return by_chair(&PLAYER,base+1,chair,age),
        4=>4,5=>5,6=>6,7=>7,8=>8,
        // display.rs places the second hand on the player's right.
        9=>return by_chair(&PLAYER,base+9,chair,age),10=>12,
        _=>return None
    };
    PLAYER[base+index].at(age)
}
fn cross(age:u32)->f32{
    let f=(age as f32/150.).min(1.);
    f*f*(3.-2.*f)
}
fn stroke(base:usize,n:u8,k:Stroke,t:u32)->Option<Pose<8>>{
    match k{
        Stroke::Opening=>by_chair(&HOUSE,base,n,t),
        Stroke::Give(count)=>{
            // One public release per additional card. Start a new pitch every 300 ms.
            let pitch=(t/300).min(count.clamp(1,3) as u32-1);
            let local=t-pitch*300;
            let take=|time|by_chair(&HOUSE,base+3,n,time);
            let new=take(local)?;
            if pitch>0 && local<150 {Some(mix(take(local+300)?,new,cross(local)))} else {Some(new)}
        },
        Stroke::Turn=>HOUSE[base+6].at(t),
        Stroke::Draw=>HOUSE[base+7].at(t),
        Stroke::Gather=>HOUSE[base+8].at(t)
    }
}
pub(crate) fn dealer(id:&[u8],n:Option<u8>,timeline:DealerStrokes)->Option<Pose<8>>{
    let base=blackjack(id)?*9;
    let chair=n.unwrap_or(3);
    if !(1..=5).contains(&chair){return None}
    let (k,t)=timeline[0]?;
    let new=stroke(base,chair,k,t)?;
    if t<150{
        if let Some((prev,ms))=timeline[1]{
            if let Some(old)=stroke(base,chair,prev,ms){
                return Some(mix(old,new,cross(t)))
            }
        }
    }
    Some(new)
}
#[cfg(test)]
mod tests{
    use super::*;
    fn inspect<const N:usize>(bank:&[Track<N>],guest:bool){
        for take in bank{
            let mut prior=[[0.;3];N];
            let mut peak=0.0f32;
            let last=take.0.last().unwrap().0/1000;
            assert_eq!(take.at(0),Some(prior));
            for ms in 0..=last{
                let q=take.at(ms).unwrap_or([[0.;3];N]);
                if guest{assert_eq!(q[0][0],0.);assert_eq!(q[0][2],0.)}
                for (&a,&b) in q.iter().flatten().zip(prior.iter().flatten()){
                    assert!(a.is_finite() && a.abs()<=22.01 && (a-b).abs()<=0.222);
                    peak=peak.max(a.abs());
                }
                prior=q;
            }
            assert!(peak>0.05);
            assert!(take.at(last).is_none() && take.at(u32::MAX).is_none());
        }
    }
    #[test]fn all_upper_tracks_are_bounded_and_return(){inspect(&SPIN,true);inspect(&PLAYER,true);inspect(&HOUSE,false)}
    #[test]fn all_stations_select_the_measured_family(){
        let mut totals=[0;4];
        for m in crate::motions::MARKS{
            if m.kind==crate::motions::Kind::Cabinet{
                let v=cabinet(m.id).unwrap();totals[v]+=1;
                assert_eq!(guest(m.id,m.n,1,145),SPIN[v].at(145));
                assert!(guest(m.id,m.n,1,402).is_none());
            }else if let Some(t)=blackjack(m.id){
                totals[t+2]+=1;
                for cue in 2..=10{assert!(guest(m.id,m.n,cue,120).is_some())}
                assert!(guest(m.id,m.n,0,120).is_none());
            }
        }
        assert_eq!(totals,[175,36,30,15]);
        assert_ne!(guest(b"01S1",0,1,145),guest(b"21S2",0,1,145));
        assert_ne!(guest(b"09",3,2,240),guest(b"T04",3,2,240));
        assert_eq!(guest(b"16",2,11,133),crate::motions::pose(11,133));
        assert_eq!(guest(b"B08",0,1,145),crate::motions::pose(1,145));
    }
    #[test]fn signed_seats_and_split_direction(){
        for (n,i) in [(1,0),(3,1),(5,2)]{
            assert_eq!(guest(b"09",n,9,210),PLAYER[9+i].at(210));
            assert_eq!(dealer(b"T04",Some(n),[Some((Stroke::Opening,180)),None]),HOUSE[9+i].at(180));
        }
        assert_eq!(guest(b"T04",2,3,211).unwrap(),mix(PLAYER[14].at(211).unwrap(),PLAYER[15].at(211).unwrap(),0.5));
        assert!(guest(b"09",0,3,100).is_none());
        assert!(dealer(b"07",Some(1),[Some((Stroke::Opening,100)),None]).is_none());
    }
    #[test]fn pitch_timing_and_switch_at_reveal(){
        for n in 1..=5{
            let play=|s,t|dealer(b"09",Some(n),[Some((s,t)),None]);
            assert!(play(Stroke::Opening,1543).is_none());
            for i in 0..=2 {
                assert_eq!(play(Stroke::Give(3),180+300*i),play(Stroke::Give(1),180));
            }
            for (old,end) in [(Stroke::Opening,1325),(Stroke::Give(1),425),(Stroke::Give(2),725),(Stroke::Give(3),1025)]{
                let mut prior=play(old,end).unwrap();
                for t in (0..590).step_by(10){
                    let q=dealer(b"09",Some(n),[Some((Stroke::Turn,t)),Some((old,end+t))]).unwrap();
                    for (a,b) in q.iter().flatten().zip(prior.iter().flatten()){assert!((a-b).abs()<4.5)}
                    prior=q;
                }
            }
        }
    }
}

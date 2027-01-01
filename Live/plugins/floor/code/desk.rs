// The desk where the hall asks for its guests: who is wanted, who is on his way, who waits unseen to be fetched. No call to the
// game here (maker.rs has those), so this part is tested on its own.
use crate::{Id,V};
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(crate) enum Step{Free,Asked,Making,Made,Refused,Drop}
#[derive(Clone,Copy)]
pub(crate) struct Order{pub step:Step,pub name:[u8;16],pub key:u64,pub at:V,pub yaw:f32,pub id:Id,pub since:u32,
    /// Nobody has asked for him yet, he is only made ready; and when he was mentioned last.
    pub soon:Option<u32>}
pub(crate) const NONE:Order=Order{step:Step::Free,name:[0;16],key:0,at:[0.;3],yaw:0.,id:Id(0,0),since:0,soon:None};
/// Several people can be asked for at once. With one order at a time the hall filled three times as slowly: whoever had asked was
/// often not the next to look, and his guest stood there unseen for three seconds and was sent away again.
pub(crate) const DESK:usize=15;
/// So long a guest waits for the one who asked for him.
pub(crate) const PATIENCE:u32=7000;
/// So long one who was only made ready stays after he was mentioned last. The player rides off in the lift, and ten people of the hall he left
/// must not hold every place at the desk while the next hall stays empty (seen on 29 December 2026).
pub(crate) const FORGOTTEN:u32=700;
/// Places at the desk that are kept for those who are really asked for.
const KEPT:usize=3;
/// One look at the desk for the place `n`: true as soon as his person is there; a new order where there is none and a place is free.
pub(crate) fn ask(d:&mut [Order;DESK],n:[u8;16],key:u64,at:V,yaw:f32,t:u32)->bool{
 if let Some(o)=d.iter_mut().find(|o|o.name==n&&o.key==key&&!matches!(o.step,Step::Free|Step::Drop)){o.soon=None;return o.step==Step::Made}
 let i=d.iter().position(|o|o.step==Step::Free).or_else(||d.iter().position(|o|o.step==Step::Asked&&o.soon.is_some()));
 if let Some(i)=i{d[i]=Order{step:Step::Asked,name:n,key,at,yaw,id:Id::default(),since:t,soon:None}}
 false
}
/// He will be asked for soon.
pub(crate) fn ready(d:&mut [Order;DESK],n:[u8;16],key:u64,at:V,yaw:f32,t:u32){
 if let Some(o)=d.iter_mut().find(|o|o.name==n&&o.key==key&&!matches!(o.step,Step::Free|Step::Drop)){if o.soon.is_some(){o.soon=Some(t)}return}
 if d.iter().filter(|o|o.step==Step::Free).count()<=KEPT{return}
 if let Some(o)=d.iter_mut().find(|o|o.step==Step::Free){*o=Order{step:Step::Asked,name:n,key,at,yaw,id:Id::default(),since:t,soon:Some(t)}}
}
/// Is there one whom nobody mentions any more?
pub(crate) fn forgotten(o:&Order,t:u32)->bool{matches!(o.step,Step::Asked|Step::Made)&&o.soon.is_some_and(|s|t.wrapping_sub(s)>FORGOTTEN&&t.wrapping_sub(s)<0x8000_0000)}
/// Those whom nobody fetched, and the orders the game had no room for (true).
pub(crate) fn tidy(d:&mut [Order;DESK],t:u32)->bool{
 let mut full=false;
 for o in d.iter_mut(){if forgotten(o,t){o.step=if o.step==Step::Made{Step::Drop}else{Step::Free};continue}match o.step{Step::Made if t.wrapping_sub(o.since)>PATIENCE=>o.step=Step::Drop,Step::Refused=>{o.step=Step::Free;full=true}_=>{}}}
 full
}
/// The next order: whoever is really asked for, the oldest first, then those to be made ready; people nobody wants any more are sent away.
#[cfg(test)] pub(crate) fn next(d:&mut [Order;DESK],t:u32,away:impl FnMut(Id))->Option<(usize,u64,V,f32)>{next_of(d,t,away,|_|true)}
/// The same for one of several makers: only somebody he may make himself.
pub(crate) fn next_of(d:&mut [Order;DESK],t:u32,mut away:impl FnMut(Id),may:impl Fn(&[u8;16])->bool)->Option<(usize,u64,V,f32)>{
 for o in d.iter_mut(){if o.step==Step::Drop{away(o.id);o.step=Step::Free}}
 let i=(0..DESK).filter(|&i|d[i].step==Step::Asked&&may(&d[i].name)).max_by_key(|&i|(d[i].soon.is_none(),t.wrapping_sub(d[i].since)))?;d[i].step=Step::Making;Some((i,d[i].key,d[i].at,d[i].yaw))
}

/// The Champ, the others at The Final Table and their dealer come even when the house is full (24 Dec 2026: his throne stayed empty for two
/// minutes, because every place was taken by guests at the other end of the hall).
pub(crate) fn honoured(n:&[u8;16])->bool{n.starts_with(b"PF1.")||n.starts_with(b"DF1\0")}
/// Guests who may go home for them: at the other tables, at the machines, in the hall and at the pools. Nobody who serves.
pub(crate) fn plain(n:&[u8;16])->bool{!honoured(n)&&(matches!(n[0],b'P'|b'G'|b'0'..=b'9')||n[0]==b'B'&&n[1].is_ascii_digit())}
/// Which of these goes: the one farthest from him whom he does not see; one he sees only from 45 metres on. (far, seen) for each, none = stays.
pub(crate) fn who_goes(all:&[Option<(f32,bool)>])->Option<usize>{all.iter().enumerate().filter_map(|(i,x)|x.filter(|&(d,seen)|d>if seen{45.}else{16.}).map(|(d,seen)|(i,d-if seen{1000.}else{0.}))).max_by(|a,b|a.1.total_cmp(&b.1)).map(|x|x.0)}

#[cfg(test)]
mod desk_tests{
 use super::*;
 fn who(k:u8)->[u8;16]{let mut n=[0;16];n[0]=k;n}
 #[test]fn whoever_is_only_made_ready_blocks_nobody(){
    let mut d=[NONE;DESK];for k in 0..DESK as u8+3{ready(&mut d,who(k),5,[k as f32,0.,0.],0.,100);}
    assert_eq!(d.iter().filter(|o|o.step==Step::Asked).count(),DESK-KEPT);
    // the one who is really asked for goes first, though he came last; a full desk gives way to him
    for k in 40..40+DESK as u8{assert!(!ask(&mut d,who(k),5,[k as f32,0.,0.],0.,200));}
    assert_eq!(d.iter().filter(|o|o.step==Step::Asked&&o.soon.is_none()).count(),DESK);assert!(d.iter().all(|o|o.name[0]>=40));
    // made ready and mentioned again and again he stays; asked for he is there at once; forgotten he goes, and nobody else
    let mut d=[NONE;DESK];ready(&mut d,who(1),5,[1.,0.,0.],0.,100);ready(&mut d,who(2),5,[2.,0.,0.],0.,100);
    for _ in 0..2{let (i,..)=next(&mut d,120,|_|panic!()).unwrap();d[i].step=Step::Made;d[i].id=Id(i as u64+1,1);d[i].since=150}
    for t in (200..9000).step_by(300){ready(&mut d,who(1),5,[1.,0.,0.],0.,t);if t<800{ready(&mut d,who(2),5,[2.,0.,0.],0.,t)}if t<7000{tidy(&mut d,t);}}
    let mut gone=vec![];next(&mut d,7000,|a|gone.push(a));assert_eq!(gone,[Id(2,1)]);assert!(ask(&mut d,who(1),5,[0.;3],0.,7000));
 }
 #[test]fn several_wait_at_once_and_each_gets_his_own(){
    let mut d=[NONE;DESK];for k in 0..DESK as u8+2{assert!(!ask(&mut d,who(k),5,[k as f32,0.,0.],0.,100+k as u32));}
    assert_eq!(d.iter().filter(|o|o.step==Step::Asked).count(),DESK);
    // the oldest order first, and none twice
    for k in 0..DESK{let (i,_,at,_)=next(&mut d,200,|_|panic!()).unwrap();assert_eq!(at[0],k as f32);d[i].step=Step::Made;d[i].id=Id(k as u64+1,1);d[i].since=300}
    assert!(next(&mut d,300,|_|panic!()).is_none());
    for k in 0..DESK as u8{assert!(ask(&mut d,who(k),5,[0.;3],0.,400));assert!(!ask(&mut d,who(k),6,[0.;3],0.,400))}
 }
 #[test]fn nobody_waits_for_ever_and_a_full_game_is_told(){
    let mut d=[NONE;DESK];ask(&mut d,who(1),5,[0.;3],0.,10);let (i,..)=next(&mut d,11,|_|()).unwrap();d[i].step=Step::Made;d[i].id=Id(7,1);d[i].since=20;
    assert!(!tidy(&mut d,20+PATIENCE));assert!(d[i].step==Step::Made);assert!(!tidy(&mut d,21+PATIENCE));assert!(d[i].step==Step::Drop);
    let mut gone=vec![];assert!(next(&mut d,30+PATIENCE,|a|gone.push(a)).is_none());assert_eq!(gone,[Id(7,1)]);assert!(d[i].step==Step::Free);
    ask(&mut d,who(2),5,[0.;3],0.,10);let (i,..)=next(&mut d,11,|_|()).unwrap();d[i].step=Step::Refused;assert!(tidy(&mut d,12));assert!(d[i].step==Step::Free);assert!(!tidy(&mut d,13));
 }
}

#[cfg(test)]
mod honour_tests{
 use super::*;
 fn n(s:&str)->[u8;16]{let mut n=[0;16];n[..s.len()].copy_from_slice(s.as_bytes());n}
 #[test]fn the_star_comes_and_the_staff_stays(){
    for s in ["PF1.1","PF1.6","DF1"]{assert!(honoured(&n(s))&&!plain(&n(s)),"{s}")}
    for s in ["D13","DF2","C01","R05","V11","HL04","BAR","F01"]{assert!(!honoured(&n(s))&&!plain(&n(s)),"{s}")}
    for s in ["P05.1","PT1.2","P13.4","G18","B31","02N1"]{assert!(plain(&n(s)),"{s}")}
 }
 #[test]fn the_farthest_he_does_not_see(){
    assert_eq!(who_goes(&[None,Some((20.,false)),Some((40.,true)),Some((31.,false)),Some((9.,false))]),Some(3));
    assert_eq!(who_goes(&[Some((40.,true)),Some((70.,true)),Some((10.,false)),Some((55.,true))]),Some(1));
    assert_eq!(who_goes(&[Some((44.,true)),Some((15.,false)),None]),None);assert_eq!(who_goes(&[]),None);
 }
}


/// Only the initial stock guest in the specific end chair where the
/// game's separate watch follows the old animation through the padded rail.
pub(crate) mod wrist {
    pub const SLOT:u32=0x7FE84E9E; // joaat("watches") in the clothing catalogue.
    const MODEL:u64=0x91D8F38C82134E06;
    pub type Pieces=Vec<(u32,u32)>;
    pub fn target(who:&[u8;16],model:u64)->bool{
        model==MODEL && &who[..5]==b"P07.1" && who[5..].iter().all(|&b|b==0)
    }
    pub fn plan(before:&[(u32,u32)])->Result<(u32,Pieces),&'static str>{
        if !(8..64).contains(&before.len()){return Err("incomplete")}
        let mut others=Vec::with_capacity(before.len());
        let mut picked=None;
        for &(key,slot) in before{
            if slot!=SLOT {others.push((key,slot));continue}
            if key==0||picked.is_some(){return Err("ambiguous")}
            picked=Some(key);
        }
        others.sort_unstable();
        Ok((picked.ok_or("natural-watch-free")?,others))
    }
    /// A successful check requires the exact same multiset of every other
    /// clothing entry. Restoration also requires a complete exact match.
    pub fn same(mut got:Pieces,sorted:&[(u32,u32)])->bool{
        got.sort_unstable();got==sorted
    }
    #[cfg(test)]
    mod tests{
        use super::*;
        fn sample()->Pieces{
            vec![(1,0x378AD10C),(2,0x1B3E549C),(3,0x864B03AE),(4,0x9925C067),
                 (5,0x3817131D),(6,0x44925BFD),(7,0xE42FA6F7),(8,0x3817131D),
                 (0xF56FAD41,0x7FE84E9E)]
        }
        #[test]fn only_07_first_chair_in_actual_floor_registry(){
            let mut found=0;
            for s in crate::players::furniture(){
                let mut name=[0;16];let tag=s.id.to_bytes();
                for (a,b) in name.iter_mut().zip(tag){*a=*b}
                assert!(!target(&name,0));
                if tag==b"P07.1" {
                    let donor=crate::players::furniture().iter().find(|p|p.id.to_bytes()==b"P11.1").unwrap();
                    assert_eq!(s.role,crate::Role::Ambient);
                    assert_eq!(s.models,[donor.models[0],0x91D8F38C82134E06]);
                    assert_ne!(s.models[0],s.models[1]);
                }
                for (slot,&model) in s.models.iter().enumerate(){
                    let selected=target(&name,model);
                    assert_eq!(selected,tag==b"P07.1"&&slot==1);
                    if selected{
                        let mut other=name;other[10]=1;
                        assert!(!target(&other,model));
                        found+=1;
                    }
                }
            }
            // the first stool at table 07 is gone (29 Dec 2026): nobody needs this any more
            assert_eq!(found,0)
        }
        #[test]fn only_the_single_verified_watch(){
            assert_eq!(crate::cheers::joaat("watches"),SLOT);
            let input=sample();let (picked,keep)=plan(&input).unwrap();
            assert_eq!(picked,0xF56FAD41);
            assert_eq!(keep.len(),input.len()-1);
            assert!(keep.contains(&(7,crate::cheers::joaat("bracelets"))));
            let mut after=input.clone();after.pop();after.reverse();
            assert!(same(after.clone(),&keep));
            assert!(!same(input,&keep));
            assert!(!same(vec![],&keep));
            let mut replaced=after.clone();replaced[0].0+=1;assert!(!same(replaced,&keep));
            after.pop();assert!(!same(after,&keep));
        }
        #[test]fn skip_unknown_unloaded_duplicate_and_natural(){
            let mut sample=sample();
            assert_eq!(plan(&sample[..7]),Err("incomplete"));
            assert_eq!(plan(&sample[..8]),Err("natural-watch-free"));
            sample.push((2,SLOT));assert_eq!(plan(&sample),Err("ambiguous"));
            sample.pop();sample.last_mut().unwrap().0=0;assert_eq!(plan(&sample),Err("ambiguous"));
            assert_eq!(plan(&[(1,2);64]),Err("incomplete"))
        }
    }
}


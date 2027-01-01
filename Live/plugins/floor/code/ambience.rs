//! Read-only scouting for resort music. Cue names are asset index labels,
//! not event hashes. Do not send a global event or change player audio.
use super::*;
#[derive(Clone,Copy,PartialEq,Debug)]
pub(super) enum Area { Away,Hotel,Pulse,Lobby,Pool }
#[derive(Clone,Copy,PartialEq,Debug)]
pub(super) enum Cue { None,YHotel,Latin,House,Vault }
pub(super) fn mix([x,d,z]:V,h:u32)->(Area,Cue,f32){
    if h>=24{return (Area::Away,Cue::None,0.)}
    // Reference is the other agent's surveyed treadmill B. Presence of a
    // music timer there cannot identify a particular station.
    if (z-9.771).abs()<1.2 && gap(world([x,d,z]),[1895.656,1605.419,9.771])<square(9.) {
        return (Area::Hotel,Cue::None,0.)
    }
    if (z-7.03).abs()<0.85{
        if (18.72..=30.88).contains(&x) && (20.38..=32.71).contains(&d){
            return (Area::Pulse,Cue::House,0.28)
        }
        if x.abs()<9.25 && (6.0..24.).contains(&d){
            return (Area::Lobby,Cue::YHotel,0.20)
        }
    }
    if (z-4.45).abs()<0.74 && (41.0..106.).contains(&d) && (-46.0..87.).contains(&x){
        let p=[x,d,z];
        let day=match h{7..=10=>(Cue::Latin,0.22),11..=17=>(Cue::House,0.42),
            18..=22=>(Cue::Vault,0.49),23|0=>(Cue::Latin,0.18),_=>(Cue::None,0.)};
        // One programme. Take the louder speaker, never add identical feeds.
        // The bar carries farther than the second deck. Fade before the lagoon.
        let a=(1.-gap(p,[4.,74.,z])/square(30.)).clamp(0.,1.);
        let b=(1.-gap(p,[42.,74.,z])/square(24.)).clamp(0.,1.)*0.64;
        let gain=day.1*a.max(b)*((97.-d)/12.).clamp(0.,1.);
        if gain>0.01{return (Area::Pool,day.0,gain)}
    }
    (Area::Away,Cue::None,0.)
}
#[derive(Default)]
pub(super) struct Scout {
    visit:Option<(Area,Cue)>, start:u32, last:Option<i32>, done:bool,
}
impl Scout{
    pub fn reset(&mut self){*self=Self::default()}
    pub fn watch(&mut self,p:V,h:u32,t:u32,mut probe:impl FnMut()->(Option<bool>,Option<i32>),mut log:impl FnMut(Text)){
        let (area,cue,_)=mix(p,h);
        if area==Area::Away{self.reset();return}
        if self.visit!=Some((area,cue)){
            self.visit=Some((area,cue));self.start=t;self.last=None;self.done=false;
            log(match area{
                Area::Hotel=>c"Music survey / reference hotel gym",
                Area::Pulse=>c"Music survey / Pulse",
                Area::Lobby=>c"Music survey / lobby",
                _=>c"Music survey / pool deck",
            });
            log(match cue{
                Cue::Latin=>c"Proposed only / muzak_latin_modern",
                Cue::Vault=>c"Proposed only / dj_mixes_the_vault",
                Cue::House=>c"Proposed only / disc_seasonal_house",
                Cue::YHotel=>c"Proposed only / hotel_y_lobby",
                Cue::None=>c"Music survey / reference only"
            });
        }else if self.done || t.wrapping_sub(self.start)<3500{return}
        else {self.done=true}
        let (playing,time)=probe();
        log(match playing{
            Some(true)=>c"Music survey / global music flag true",
            Some(false)=>c"Music survey / global music flag false",
            None=>c"Music survey / music flag unavailable"
        });
        if self.done{
            log(match (self.last,time){
                (Some(a),Some(b)) if b>a=>c"Music survey / playtime advanced",
                (Some(a),Some(b)) if b==a=>c"Music survey / playtime unchanged",
                (Some(_),Some(_))=>c"Music survey / playtime reset",
                _=>c"Music survey / playtime unavailable"
            })
        }
        self.last=time;
    }
}
#[cfg(test)]mod checks{
    use super::*;
    #[test]fn clock_and_distance(){
        let center=[4.,74.,4.45];
        for (h,key) in [(6,Cue::None),(7,Cue::Latin),(11,Cue::House),(18,Cue::Vault),(23,Cue::Latin),(0,Cue::Latin),(1,Cue::None),(24,Cue::None)]{
            assert_eq!(mix(center,h).1,key)
        }
        assert!(mix(center,20).2>mix([4.,84.,4.45],20).2);
        assert!(mix(center,20).2>mix([42.,74.,4.45],20).2);
        assert_eq!(mix([4.,98.,4.45],20).2,0.);
        assert_eq!(mix([4.,74.,7.03],20).2,0.);
    }
    #[test]fn rooms_and_hotel(){
        assert_eq!(mix(local([1895.656,1605.419,10.816]),17).0,Area::Hotel);
        assert_eq!(mix(local([-99.8956,3085.151,8.25]),17).0,Area::Pulse);
        assert_eq!(mix([0.,14.,7.03],17).1,Cue::YHotel);
        assert_eq!(mix([0.,14.,12.03],17).1,Cue::None)
    }
    #[test]fn probe_is_limited_and_handles_missing_game_readings(){
        let mut s=Scout::default();let mut calls=0u32;let mut messages=Vec::new();
        for i in 0..1200{
            s.watch([0.,14.,7.03],14,(u32::MAX-650).wrapping_add(i*16),||{calls+=1;(None,None)},|m|messages.push(m));
        }
        assert_eq!(calls,2);assert!(messages.contains(&c"Music survey / playtime unavailable"));
        s.watch([200.,300.,4.45],16,17000,||panic!(),|_|panic!());
        for t in [19000,23000]{
            s.watch([0.,14.,7.03],16,t,||{calls+=1;(Some(true),Some(t as i32))},|m|messages.push(m));
        }
        assert_eq!(calls,4);assert!(messages.contains(&c"Music survey / playtime advanced"))
    }
}


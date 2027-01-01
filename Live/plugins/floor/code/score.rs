//! Local score cue hints. Only an ID, level, brightness, stereo and duck request
//! cross the boundary. No player identifiers or coordinates. No audio writes.
use super::*;
#[derive(Debug,Clone,Copy,Default,PartialEq)]
pub(super) struct Mix{pub song:u8,pub gain:u8,pub air:u8,pub pan:u8}
fn percent(x:f32)->u8{(x.clamp(0.,1.)*100.+0.5) as u8}
fn bus(song:u8,g:f32,air:f32,pan:f32)->Mix{
    Mix{song,gain:percent(g),air:percent(air),pan:percent(0.5+0.5*pan)}
}
fn inside(x:f32,d:f32,l:f32,r:f32,t:f32,b:f32)->bool{
    (l..=r).contains(&x) && (t..=b).contains(&d)
}
// L/R are deliberately subtle. Heading is the actor's line of travel, not the free camera.
pub(super) fn listen([x,d,z]:V,forward:[f32;2],h:u32)->Mix{
    if h>23 || ![x,d,z].iter().all(|n|n.is_finite()){return Mix::default()}
    if (z-7.03).abs()<0.86{
        if inside(x,d,18.72,30.88,20.38,32.71){
            let depth=((d-20.38)/2.9).clamp(0.,1.);
            return bus(5,0.22+0.25*depth,0.42+0.53*depth,0.)
        }
        if inside(x,d,9.25,30.8,0.95,12.34){return bus(6,0.21,0.76,0.)}
        if inside(x,d,-9.3,9.3,5.6,23.8){
            return bus(1,0.31,0.90,0.)
        }
        if inside(x,d,8.2,46.4,12.35,15.68){
            let along=((x-10.)/33.).clamp(0.,1.);
            return if along<0.52{bus(1,0.25-0.25*along,0.65,0.)}
                else {bus(7,0.11+0.32*(along-0.52),0.57,0.)}
        }
        if inside(x,d,43.5,108.0,-5.9,25.9){
            return if inside(x,d,98.,108.,9.,20.) {bus(7,0.18,0.73,0.)}else{bus(7,0.38,0.94,0.)}
        }
    }
    if (z-12.03).abs()<0.87{
        if salon([x,d,z]) {return bus(8,0.28,0.92,0.)}
        if sky([x,d,z]){return bus(7,0.31,0.85,0.)}
    }
    if (z-4.45).abs()<0.74 && inside(x,d,-46.,87.,41.,106.){
        let (song,peak)=match h {7..=10=>(2,0.37),11..=17=>(3,0.53),18..=22=>(4,0.59),
            23|0=>(2,0.26),_=>return Mix::default()};
        let mut closest=0.;let mut side=0.;
        for (sx,sd,range,power) in [(4.,74.,32.,1.),(42.,74.,27.,0.66),(17.,55.,22.,0.38)]{
            let dx=sx-x;let dd=sd-d;
            let weight=(1.-(dx*dx+dd*dd)/square(range)).clamp(0.,1.)*power;
            if weight>closest{
                closest=weight;
                side=((-forward[1]*dx+forward[0]*dd)/range).clamp(-1.,1.)*0.32;
            }
        }
        // Attenuate on the lagoon side and at the top of the deck.
        let level=closest*((97.-d)/12.).clamp(0.,1.)*((d-41.)/7.).clamp(0.,1.);
        if level*peak>=0.015{return bus(song,level*peak,0.07+0.92*level,side)}
    }
    Mix::default()
}
#[derive(Default)]
pub(super) struct Desk{last:Option<u32>,on:bool,seq:u16}
impl Desk{
    pub fn stop(&mut self,emit:impl FnMut(&CStr)){
        if self.on{self.send(Mix::default(),0,emit)}
        self.on=false;self.last=None
    }
    fn send(&mut self,m:Mix,ratio:u8,mut emit:impl FnMut(&CStr)){
        // Fixed-width decimal fields. Zero-terminated, no allocation on the game thread.
        let mut line=*b"LGS1 00000 0 000 000 000 000\0";
        self.seq=self.seq.wrapping_add(1);
        for (end,n) in [(9,self.seq),(11,m.song as u16),(15,m.gain as u16),
                        (19,m.air as u16),(23,m.pan as u16),(27,ratio as u16)]{
            let mut v=n;let mut at=end;
            while v>0 {line[at]=b'0'+(v%10) as u8;at-=1;v/=10}
        }
        if let Ok(row)=CStr::from_bytes_with_nul(&line){emit(row)}
    }
    pub fn update(&mut self,t:u32,p:Player,h:u32,talk:bool,probe:impl FnOnce()->(bool,Option<bool>),emit:impl FnMut(&CStr)){
        if self.last.is_some_and(|at|t.wrapping_sub(at)<250){return}
        self.last=Some(t);
        let m=listen(p.p,p.f,h);
        if m.song==0{if self.on{self.stop(emit)}return}
        let (foot,other)=probe();
        if !foot{if self.on{self.stop(emit)}return}
        let factor=if other==Some(true){17}else if talk{34}else if other.is_none(){68}else{100};
        self.send(m,factor,emit);self.on=true;
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn at(p:V)->Player{Player{p,who:Id(1,78),f:[0.,1.],can_talk:true}}
    #[test]fn quiet_and_loud_rooms_are_separate(){
        for (p,song) in [
            ([0.,14.,7.03],1),([25.,14.,7.03],1),([20.33,10.055,7.03],6),
            ([25.,19.,7.03],0),([26.8,26.4,7.03],5),([21.53,27.45,7.03],5),
            ([69.,2.78,7.03],7),([53.25,-2.9,12.03],8),([80.25,-2.9,12.03],8),
            ([86.78,24.1,12.03],7),([63.,-5.8,9.53],0),([0.,14.,12.03],0),
            ([0.,14.,4.45],0),([4.,74.,7.03],0),([-10.,109.,4.45],0),([f32::NAN,14.,7.03],0),
            (local([1895.656,1605.419,10.816]),0)
        ]{assert_eq!(listen(p,[0.,1.],12).song,song,"{p:?}")}
        assert!(listen([105.,14.,7.03],[0.,1.],19).gain<listen([82.,14.,7.03],[0.,1.],19).gain);
    }
    #[test]fn deck_curve_has_no_sum_or_overnight_spill(){
        for (hour,song) in [(0,2),(1,0),(6,0),(7,2),(10,2),(11,3),(17,3),(18,4),(22,4),(23,2),(24,0)]{
            assert_eq!(listen([4.,74.,4.45],[1.,0.],hour).song,song)
        }
        for i in -50..90{
            for j in 39..110{
                let m=listen([i as f32,j as f32,4.45],[0.,1.],19);
                assert!(m.gain<=59 && m.air<=100);
                if j>=97 {assert_eq!(m.song,0)}
            }
        }
        let a=listen([9.,74.,4.45],[0.,1.],19);
        let b=listen([9.,74.,4.45],[0.,-1.],19);
        assert_eq!(a.gain,b.gain);assert_eq!(a.pan+b.pan,100);assert!(a.pan>b.pan);
        assert!(listen([4.,91.,4.45],[0.,1.],19).air<a.air)
    }
    #[test]fn quiet_on_transition_unknown_and_vehicle(){
        let mut d=Desk::default();let mut out=Vec::new();
        let mut f=|s:&CStr|out.push(s.to_str().unwrap().to_owned());
        let q=at([4.,74.,4.45]);
        d.update(30,q,18,false,||(true,Some(false)),&mut f);
        d.update(200,q,18,true,||panic!(),&mut f);
        d.update(300,q,18,true,||(true,Some(false)),&mut f);
        d.update(560,q,18,true,||(true,Some(true)),&mut f);
        d.update(840,q,18,false,||(true,None),&mut f);
        d.update(1110,q,18,false,||(false,None),&mut f);
        d.stop(&mut f);
        assert_eq!(out,["LGS1 00001 4 059 099 050 100","LGS1 00002 4 059 099 050 034",
            "LGS1 00003 4 059 099 050 017","LGS1 00004 4 059 099 050 068","LGS1 00005 0 000 000 000 000"]);
    }
    #[test]fn timer_rollover_and_repeated_pause(){
        let mut d=Desk{seq:65534,..Desk::default()};let mut out=Vec::new();let mut f=|s:&CStr|out.push(s.to_str().unwrap().to_owned());
        let q=at([4.,74.,4.45]);
        d.update(u32::MAX-180,q,12,false,||(true,None),&mut f);
        d.update(23,q,12,false,||panic!(),&mut f);
        d.update(93,q,12,false,||(true,None),&mut f);
        d.stop(&mut f);d.stop(&mut f);
        assert_eq!(out.len(),3);assert!(out[0].starts_with("LGS1 65535 "));assert!(out[1].starts_with("LGS1 00000 "));
    }
    #[test]fn trace_walk(){
        let mut d=Desk::default();let mut step=0u32;
        for (ticks,pos,hour) in [
            (8,[0.,14.,7.03],13),(12,[24.,14.,7.03],13),(20,[50.,14.,7.03],14),
            (14,[80.,1.,12.03],14),(12,[20.,10.,7.03],14),(16,[26.,26.,7.03],14),
            (6,[0.,39.,4.45],15),(16,[4.,72.,4.45],9),(16,[4.,72.,4.45],16),
            (24,[4.,74.,4.45],19),(12,[4.,91.,4.45],19),(12,[-20.,110.,4.45],19)]{
                for i in 0..ticks{
                    let talk=pos[0]==50. && (5..13).contains(&i);
                    d.update(step*250,at(pos),hour,talk,||(true,Some(false)),|s|println!("TRACE {step} {}",s.to_str().unwrap()));
                    step+=1;
                }
        }
    }
}


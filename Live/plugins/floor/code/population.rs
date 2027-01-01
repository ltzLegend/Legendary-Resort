//! Population distance and player interaction distance are deliberately separate.
use super::*;
use core::sync::atomic::{AtomicBool,Ordering};

// A full restart or a different character still requires a stable initial load.
// A brief camera handover for the same live player only needs to settle again.
#[derive(Default)]
pub(super) struct LoadGate {
    who: Id, seen: Option<u32>, stable: Option<u32>, warm: bool,
}
impl LoadGate {
    pub(super) fn interrupt(&mut self) { self.stable=None; }
    pub(super) fn ready(&mut self,id:Id,now:u32,loaded:bool)->bool {
        if id!=self.who || self.seen.is_none_or(|t|now.wrapping_sub(t)>20_000) {
            self.who=id; self.warm=false; self.stable=None;
        } else if self.seen.is_some_and(|t|now.wrapping_sub(t)>4000) {
            self.stable=None;
        }
        self.seen=Some(now);
        if !loaded || !id.valid() {
            self.stable=None;
            return false
        }
        let delay=if self.warm {400} else {CLEAR};
        if now.wrapping_sub(*self.stable.get_or_insert(now))<delay {return false}
        self.warm=true;
        true
    }
}

/// He is on his way in the lift, or came by it or by F7 a moment ago: nobody waits for a resident of the district then. In five long evenings,
/// more than a thousand times somebody took his post, none ever came by himself, and the front desk stood empty for eight seconds after a ride
/// (29 December 2026). While he walks about the waiting stays: it brings the dealers and the players at their tables before the rest.
pub(super) static QUICK:AtomicBool=AtomicBool::new(false);
/// He is on his way in from the lobby (Player::heading_in): the floor before him has only the seconds of his walk to fill.
pub(super) static COMING:AtomicBool=AtomicBool::new(false);
/// Who is on the gaming floor. It has 186 places, and the game lets all plugins of the house together own 120 people. Until 31 December 2026 whoever was near him got the places: while he walked
/// the floor people went behind him and others came out of nothing before his eyes (the owner: "Npc's are vanishing in when I walk the floor... is there a way to already have them loaded in").
/// Now the same people are there for the whole of his visit, made while he is still in the lobby: every dealer, two or three guests at every table, sixteen at the machines, and these.
const STANDING:[&[u8];27]=[b"B06",b"B07",b"B13",b"B14",b"B19",b"B20",b"B26",b"B27",b"G15",b"F01",b"F07",b"F08",b"PB1",b"PB2",b"V22",
    b"B55",b"B56",b"B57",b"B58",b"B59",b"V24",b"V26",b"Y01",b"Y02",b"Y04",b"Y05",b"Y06"];
const AT_MACHINES:[&[u8];16]=[b"02N1",b"14N4",b"14S2",b"03S1",b"02S4",b"10S3",b"04N2",b"05S3",b"06N2",b"18N2",b"09S3",b"08S2",b"12S2",b"07N3",b"05N3",b"15N1"];
/// The two chairs in the middle of a Hold'em table: one is his, and into the other a guest comes when he sits down (players.rs, `rival`).
const NOT_AT_TABLES:[&[u8];7]=[b"P13.3",b"P13.4",b"P14.3",b"P14.4",b"P15.3",b"P15.4",b"PF1.4"];
/// The older checks look at single places of the 186, so for them everybody can come; those of the cast switch it on.
#[cfg(not(test))] fn fixed()->bool{true}
#[cfg(test)] thread_local!{pub(super) static FIXED:core::cell::Cell<bool>=const{core::cell::Cell::new(false)};}
#[cfg(test)] fn fixed()->bool{FIXED.with(|f|f.get())}
/// This place is on the gaming floor downstairs.
pub(super) fn of_the_floor(s:&Spot)->bool{(46.0..=109.5).contains(&s.p[0])&&(-10.0..=27.5).contains(&s.p[1])&&(s.p[2]-7.03).abs()<0.3}
/// Whoever has this place on the gaming floor is one of those who are always there.
pub(super) fn in_cast(s:&Spot)->bool{let n=s.id.to_bytes();
    !fixed()||s.staff()||STANDING.contains(&n)||AT_MACHINES.contains(&n)||n.len()>=5&&n[0]==b'P'&&n.contains(&b'.')&&!NOT_AT_TABLES.contains(&n)}
/// Where he is going, from picture to picture (`tend`).
#[cfg(not(test))] pub(super) mod way{
    use core::sync::atomic::{AtomicBool,AtomicI32,Ordering::Relaxed};
    static CLIMB:AtomicI32=AtomicI32::new(0);static Z:AtomicI32=AtomicI32::new(0);static REACH:AtomicI32=AtomicI32::new(FAR as i32*100);static HOLD:AtomicBool=AtomicBool::new(false);static SINCE:AtomicI32=AtomicI32::new(0);static SHORT:AtomicBool=AtomicBool::new(false);
    pub const FAR:f32=200.;
    pub fn climb()->i32{CLIMB.load(Relaxed)} pub fn z()->f32{Z.load(Relaxed) as f32*0.001} pub fn reach()->f32{REACH.load(Relaxed) as f32*0.01} pub fn hold()->bool{HOLD.load(Relaxed)} pub fn since()->Option<u32>{SHORT.load(Relaxed).then(||SINCE.load(Relaxed) as u32)}
    pub fn put(climb:i32,z:f32,reach:f32,hold:bool,since:Option<u32>){CLIMB.store(climb,Relaxed);Z.store((z*1000.) as i32,Relaxed);REACH.store((reach*100.) as i32,Relaxed);HOLD.store(hold,Relaxed);SHORT.store(since.is_some(),Relaxed);SINCE.store(since.unwrap_or(0) as i32,Relaxed)}
}
#[cfg(test)] pub(super) mod way{
    use core::cell::Cell;pub const FAR:f32=200.;
    thread_local!{static W:Cell<(i32,f32,f32,bool,Option<u32>)>=const{Cell::new((0,0.,FAR,false,None))};}
    pub fn climb()->i32{W.with(|w|w.get().0)} pub fn z()->f32{W.with(|w|w.get().1)} pub fn reach()->f32{W.with(|w|w.get().2)} pub fn hold()->bool{W.with(|w|w.get().3)} pub fn since()->Option<u32>{W.with(|w|w.get().4)}
    pub fn put(climb:i32,z:f32,reach:f32,hold:bool,since:Option<u32>){W.with(|w|w.set((climb,z,reach,hold,since)))}
}
/// So long (ms) at most the gaming floor waits for the lobby's own people when he comes in.
const LOBBY_FIRST:u32=9000;
/// Before every round: does he go up or down the stairs to the high limit rooms (whoever is at their other end is made while he is on them), do the people of the lobby come first (he
/// has just come in, and they stand before him), and how far from him may those of the gaming floor be: all of it, until he is back in the lobby and its own people find no place. Then
/// the farthest go, one after the other, until the lobby is full; when he walks to the floor again, all of them come back.
pub(super) fn tend(r:&Room,p:Player,h:u32,t:u32,total:usize){
    let z=p.p[2];let (mut climb,mut level)=(way::climb(),way::z());
    if !p.stairs()||!(7.22..11.85).contains(&z){climb=0;level=z}else if (z-level).abs()>0.09{climb=if z>level{1}else{-1};level=z}
    let level_=p.on_the_level();let lobby=level_&&p.p[0]<30.&&!(p.p[0]>20.&&p.heading_in(false));
    let short=lobby&&r.lobby_short(p,h);let since=if short{Some(way::since().unwrap_or(t))}else{None};
    let hold=since.is_some_and(|a|t.wrapping_sub(a)<LOBBY_FIRST);
    let mut reach=way::reach();
    if !level_||p.p[0]>=40.||p.heading_in(false)&&p.p[0]>20.{reach=way::FAR}else if short&&total+3>=r.limit(){reach=(reach.min(112.-p.p[0])-0.5).max(30.)}
    way::put(climb,level,reach,hold,since);
}
/// Nobody new for the gaming floor just now: the lobby's people come first.
pub(super) fn waits()->bool{way::hold()}
/// He would come out of nothing before his eyes: he waits there unseen until he looks another way. (Set in the game while he walks about by himself; not in the first seconds after the lift.)
pub(super) static GENTLE:AtomicBool=AtomicBool::new(false);
pub(super) fn sudden(w:&impl World,id:Id,p:Player,s:&Spot)->bool{
    gentle()&&!s.staff()&&gap(p.p,s.p)<square(24.)&&(p.p[2]-s.p[2]).abs()<1.4&&w.in_view(id)
}
#[cfg(not(test))] pub(super) fn gentle()->bool{GENTLE.load(Ordering::Relaxed)}
#[cfg(test)] thread_local!{pub(super) static KIND:core::cell::Cell<bool>=const{core::cell::Cell::new(false)};}
#[cfg(test)] pub(super) fn gentle()->bool{KIND.with(|f|f.get())}
/// Nobody walks into a guest whom he cannot see yet: nearer than this (m) nobody waits unseen, and nobody new is asked for.
pub(super) const ELBOW:f32=4.;
pub(super) fn too_near(p:Player,s:&Spot)->bool{gentle()&&!s.staff()&&gap(p.p,s.p)<square(ELBOW)&&(p.p[2]-s.p[2]).abs()<1.4}
impl Spot {
    // Only the measured extra spectators have no district schedule to await.
    // Never skip the repeated occupancy checks or take over a resident's tasks.
    pub(super) fn grace(&self)->u32 {
        let usual=match self.id.to_bytes() {
            [b'G', b'0', b'6'..=b'9'] | [b'G', b'1', _] | [b'G', b'2', b'0'..=b'1'] |
            [b'H', b'0', b'1'..=b'9'] | [b'B', _, _] | [b'V', b'0'..=b'9', _] | [b'Y', b'0', _] | [b'X', _, _, _] => 900,
            [b'D',_,..] if self.dedicated && self.role==Role::Dealer => 280,
            _ if self.dedicated => 1200,
            _ => 4600,
        };
        // On foot the waiting was up to 4.6 seconds until the evening of 29 December 2026 ("NPCs are loading in slow"). The dealers and the players still come first.
        usual.min(if QUICK.load(Ordering::Relaxed) {400} else if COMING.load(Ordering::Relaxed) {600} else {1500})
    }
}
impl Player {
    /// On his way in: in the hall between the lobby and the casino floor, turned to the floor. From there the floor is made ready for him
    /// (30 Dec 2026: measured on a run from the lobby, the first of its people stood there when he reached its edge, and forty of the first
    /// sixty were made before his eyes; the owner, twice that night: "NPCs are loading in slow"). Who is there already stays while he
    /// does not plainly walk back.
    pub(super) fn heading_in(self,keep:bool)->bool {
        (13.0..62.0).contains(&self.p[0])&&(6.0..21.0).contains(&self.p[1])&&(self.p[2]-7.03).abs()<0.65&&self.f[0]>if keep{-0.3}else{0.5}
    }
    /// In the entrance hall, in the lobby above it, in the passage to the casino, on the gaming floor: the way in and the floor itself. (The gym and the shops beside the passage are not on it.)
    pub(super) fn on_the_level(self)->bool {
        let [x,d,z]=self.p;
        fixed()&&(entrance(self.p)&&x<18.||(z-7.03).abs()<0.65&&((13.0..46.0).contains(&x)&&(5.0..21.5).contains(&d)||(46.0..=112.0).contains(&x)&&(-11.0..=28.0).contains(&d)))
    }
    // Both flights meet at the switchback. Keep a small landing group on
    // both floors while crossing, without making a prompt travel through it.
    pub(super) fn stairs(self)->bool {
        let [x,d,z]=self.p;
        (62.2..=65.6).contains(&x) && (-6.3..=1.35).contains(&d)
            && (6.8..=12.26).contains(&z)
    }
    pub(super) fn outlook(self,s:&Spot)->bool {
        let [x,d,z]=self.p;
        let [sx,sd,sz]=s.p;
        let rail=|x:f32,d:f32,z:f32| (78.0..=107.75).contains(&x)
            && (18.25..=20.8).contains(&d) && (z-12.03).abs()<=0.65;
        let public=|x:f32,d:f32,z:f32| (60.0..=107.75).contains(&x)
            && (2.0..=17.95).contains(&d) && (z-7.03).abs()<=0.65;
        (rail(x,d,z) && public(sx,sd,sz)) || (rail(sx,sd,sz) && public(x,d,z))
    }
    /// The hall at the front doors (2.30) and the lobby above it (7.03) are one house: whoever comes in finds both with their people,
    /// and nobody vanishes behind him when he is up the stairs (24 Dec 2026: the lobby filled up before his eyes).
    pub(super) fn populate(self,s:&Spot,keep:bool)->bool {
        if s.id.to_bytes().first()==Some(&b'X') {
            return shore::arriving(self.p,s.p,keep)
        }
        // Once on the lower terrace, end offscreen lobby visits sooner.
        // Slot::farewell still requires camera clearance here.
        if (self.p[2]-4.45).abs()<0.9 && self.p[1]>39. && s.p[2]>6.6 && gap(self.p,s.p)>square(22.) {return false}
        let distance=gap(self.p,s.p);let coming=self.heading_in(keep);
        // The gaming floor has one cast, from the moment he is in the lobby above until he leaves it. Upstairs those below the high limit rooms and the stairs stay where they are.
        if fixed()&&of_the_floor(s) {
            if !in_cast(s) {
                // the last chair at the poker table he goes to
                return match s.id.to_bytes() {b"PF1.4"=>distance<square(if keep{33.}else{30.}),n if NOT_AT_TABLES.contains(&n)=>distance<square(if keep{14.}else{11.}),_=>false}
            }
            // The stage of The Final Table at the east end has an audience of its own: for them those at the far end of the floor go.
            if self.p[0]>84. && (self.p[2]-7.03).abs()<0.65 && !s.staff() && s.p[0]<self.p[0]-if keep{35.}else{31.} {return false}
            if self.on_the_level() {return distance<square(way::reach()+if keep{3.}else{0.})}
            if self.stairs()&&way::climb()!=0 {return way::climb()<0||keep&&distance<square(18.)}
            if keep && self.p[0]>44. && (7.2..14.5).contains(&self.p[2]) && distance<square(18.) {return true}
            return self.p[0]>44. && self.outlook(s) && distance<square(if keep {40.} else {36.}) || self.p[0]>44.&&self.landing(s,keep)
        }
        // On the stairs those of the high limit rooms come before he is up there, and go when he is on his way down.
        if fixed()&&self.stairs()&&way::climb()!=0&&(s.p[2]-12.03).abs()<0.3 {return if way::climb()>0{distance<square(if keep{42.}else{34.})}else{keep&&distance<square(12.)}}
        // On his way to the floor those of the lobby who are far behind him go first: the house has room for some eighty people, the
        // lobby alone holds fifty, and until they were gone nobody could be made for the floor before him.
        if self.heading_in(false)&&self.p[0]>20.&&entrance(s.p)&&self.p[0]-s.p[0]>if keep{24.}else{20.} {return false}
        // On the casino floor the people of the lobby behind him make room for those before him (they go only while nobody sees them).
        if self.p[0]>30.&&(self.p[2]-7.03).abs()<0.65&&entrance(s.p)&&distance>square(if keep{19.}else{15.}) {return false}
        if entrance(self.p)&&entrance(s.p)&&distance<square(if keep{46.}else{41.}) {return true}
        let casino=interior(s)&&self.p[0]>if coming{13.}else{26.}&&s.p[0]>=46.0&&(self.p[2]-s.p[2]).abs()<0.65;
        let ahead=(s.p[0]-self.p[0])*self.f[0]+(s.p[1]-self.p[1])*self.f[1];
        let radius=if casino&&coming{if keep{70.}else{66.}}else if casino&&keep{51.}else if casino&&ahead>17.{47.}else if keep{42.}else{34.};
        if distance>square(radius) || separated(self.p,s.p){return false}
        let height=(self.p[2]-s.p[2]).abs();
        if height<0.65 || (keep && height<=3.5) {return true}
        if self.stairs() && distance<square(19.) {return true}
        if self.landing(s,keep){return true}
        self.outlook(s) && distance<square(if keep {32.} else {27.})
    }
}

/// In the entrance hall, on its stairs, in the lobby above, or right before the front doors.
pub(super) fn entrance(q:V)->bool {
    (-26.0..=27.0).contains(&q[0])&&(-34.0..=25.0).contains(&q[1])&&(1.4..=7.9).contains(&q[2])
}
// Serve one ready destination in addition to normal round-robin maintenance.
// The controller can check several vacancies while models stream, but only
// one actual creation is allowed per SPAWN_MS, even across timer wrap.
/// He who comes now, and those who are made ready behind him: enough work for three makers.
const LINE:usize=10;
impl<T:core::ops::DerefMut<Target=Roster>> Floor<T> {
    /// In the lobby somebody is missing whom he would see there.
    pub(super) fn lobby_short(&self,p:Player,h:u32)->bool{
        SPOTS.iter().zip(self.slots.iter()).filter(|(s,k)|entrance(s.p)&&!k.id.valid()&&!k.failed&&on_duty(s,h)&&p.populate(s,false)&&gap(p.p,s.p)>square(1.8)&&!too_near(p,s)).count()>2
    }
    pub(super) fn fill(&mut self,w:&mut impl World,p:Player,h:u32,t:u32,occupied:usize,pressure:bool) {
        if occupied>=cap() || self.last_spawn.is_some_and(|a| t.wrapping_sub(a)<SPAWN_MS) {return}
        let limit=self.limit();
        // The one who comes now, and those after him. With one at a time every model was fetched only when the person before stood: three people in two
        // seconds, thirty in the lobby in twenty-three (29 December 2026). The next few are made ready meanwhile, unseen.
        let mut line=[(f32::MAX,0usize);LINE];
        for (i,s) in SPOTS.iter().enumerate() {
            let k=&self.slots[i];
            if k.failed || k.id.valid() || !on_duty(s,h) || !p.populate(s,false) {continue}
            let d=gap(p.p,s.p);
            if d<square(1.8) || too_near(p,s) || (!s.staff() && (occupied>=limit || pressure && d>square(23.))) {continue}
            if interior(s) && !s.staff() && occupied+4>=limit &&
              (d>square(13.) || (p.p[2]-s.p[2]).abs()>0.65) {continue}
            // Only consider primed vacancies. Probe new places in normal rotation.
            let Some(first)=k.vacant else {continue};
            if t.wrapping_sub(first)<s.grace() {continue}
            let toward=(s.p[0]-p.p[0])*p.f[0]+(s.p[1]-p.p[1])*p.f[1];
            let lead=if interior(s)&&p.p[0]>26.&&toward>5.{(toward*12.).min(200.)}else{0.};
            // Just arrived, he sees what is before him; whoever stands behind him comes after those.
            let behind=if toward< -4.&&QUICK.load(Ordering::Relaxed) {2500.}else{0.};
            let cost=if d<square(12.){d-380.}else{d-lead} + if s.staff(){0.}else{160.} + behind +
                if (p.p[2]-s.p[2]).abs()>0.65 {100.} else {0.};
            if let Some(at)=line.iter().position(|l|cost<l.0) {line.copy_within(at..LINE-1,at+1);line[at]=(cost,i)}
        }
        let choice=(line[0].0<f32::MAX).then_some(line[0].1);
        let spare=MAX.saturating_sub(occupied+2);
        for &(_,i) in line[1..].iter().filter(|l|l.0<f32::MAX).take(spare) {
            let s=&SPOTS[i];w.prepare(&Spot{models:if s.cast(h)!=s.models{s.cast(23)}else{s.models},..*s});
        }
        if let Some(i)=choice {
            let k=&mut self.slots[i];
            k.update(w,&SPOTS[i],p,h,t,true);
            if k.own || k.failed {self.last_spawn=Some(t)}
            if k.own && k.reveal>0 {self.settling=Some(i as u8)}
        }
    }
    pub(super) fn limit(&self)->usize {
        // Keep enough room to open all three windows when the floor is busy.
        let tellers=self.slots.iter().zip(SPOTS.iter())
            .filter(|(k,s)|k.own && s.role==Role::Cashier).count();
        MAX-1-3usize.saturating_sub(tellers)+headroom()
    }
}

// A paired spectator periodically turns away from the attraction to their
// actual companion. No target outside the room, interaction, speech or path
// is synthesized. The normal reply state restores the attraction heading.
impl<T:core::ops::DerefMut<Target=Roster>> Floor<T> {
    pub(super) fn mingle(&mut self,w:&mut impl World,p:Player,h:u32,t:u32,i:usize){
        let s=&SPOTS[i];
        let a=self.slots[i];
        if !a.own || !a.confirmed || a.replying || s.role!=Role::Ambient ||
            !on_duty(s,h) || !p.close(s) || gap(p.p,s.p)<square(2.2) {return}
        let Some(j)=companion(s.id) else{return};
        let delay=if a.greeted {28000+(i as u32*5279)%25000} else {5200+(i as u32*2237)%12000};
        if t.wrapping_sub(a.created)<delay {return}
        let b=self.slots[j];let mate=&SPOTS[j];
        if !b.own || !b.confirmed || b.replying || a.id==b.id || !on_duty(mate,h) ||
            !a.usable(w,s,p) || !b.usable(w,mate,p) {return}
        for (k,post) in [(a,s),(b,mate)]{
            if !w.visible(k.id) || !w.calm(k.id,p.who) || !w.animating(k.id,post)
                || !w.feet(k.id).is_some_and(|q|gap(q,post.p)<square(0.46) && (q[2]-post.p[2]).abs()<0.32)
                {return}
        }
        if let Some(point)=w.feet(b.id){
            w.turn_to(a.id,point);
            let k=&mut self.slots[i];
            k.replying=true;k.reply_at=t;k.greeted=true;k.confirmed=false;
            w.log(s,c"requested companion turn")
        }
    }
}


impl Player{
    fn landing(self,s:&Spot,keep:bool)->bool{
        // Both ends of the stair remain resident through the turn.
        if !interior(s) || !(6.85..12.6).contains(&self.p[2]){return false}
        let foot=[63.9,-2.4,0.];
        gap(self.p,foot)<square(if keep{12.}else{8.}) && gap(s.p,foot)<square(if keep{14.}else{11.5})
    }
}

//! 41Q. Only freshly created, masked, local swim models. Never borrow a beach
//! resident. Each basin needs BOTH the archived floor check and live water.
//! No teleporting, ground destinations, static poses, forced physics, or shared flags.
use super::*;
pub(crate) const CAP:usize=6;
const SURFACE:f32=4.30;
const ROOT:f32=1.045; // World::spawn adds this; World::feet removes it.
const ENTRY:f32=4.06-ROOT;
// Private 41Q readback: spawnPed raises a new root 0.996..1.000 m above
// what the normal bridge requests. Compensate ONLY that call. The canonical
// site stays untouched, including occupancy checks, depth and all steering.
const PED_LIFT:f32=1.0;
fn spawn_request(s:&Spot)->Spot {
    let mut lower=*s;
    lower.p[2]-=PED_LIFT;
    lower
}
const TIMEOUT:u32=3800;
const STUDY:u32=150;
pub(crate) trait Swim:World{
    fn swim_supported(&self)->bool;
    fn swim_spawn(&mut self,request:&Spot)->Option<Id>{self.spawn(request)}
    fn swim_report(&self,_s:&Spot,_id:Id,_q:V,_phase:Text){}
    fn swim_height(&self,p:V)->Option<f32>;
    fn swim_begin(&mut self,id:Id);
    fn swim_aim(&mut self,id:Id,point:V,yaw:f32)->bool;
    // Some(false) is reserved for a pending transition while hidden.
    fn swim_float(&self,id:Id)->Option<bool>;
    fn swim_hidden(&self,id:Id)->bool;
}
#[derive(Clone,Copy)]
struct Site { spot:Spot, basin:u8, radius:f32 }
const fn at(id:Text,basin:u8,x:f32,d:f32,radius:f32,yaw:f32,k:u64)->Site{
    let p=[x,d,ENTRY];
    Site{spot:Spot{id,role:Role::Ambient,p,at:p,yaw,hours:(0,24),action:0,models:[k;2],dedicated:false},basin,radius}
}
// These six are the swim archetypes in the existing X036/044/055/065/066/068 roster.
// Overlapping discs describe where an actual swimmer can move. Each one sits
// inside the intersection of mesh, wet collision and open 2.60 m basin floor.
// survey.py independently rechecks all discs against the installed 41F art.
const SITES:[Site;12]=[
    at(c"SW-A1",1,16.4,72.9,4.3,-1.73,0xAC4BAF73C30F4990),
    at(c"SW-A2",1,21.2,75.3,4.9, 0.61,0x6711F5ABD530E273),
    at(c"SW-A3",1,16.4,77.7,4.3,-0.14,0x838AC83CAF02AAB8),
    at(c"SW-B1",2,53.6,73.2,4.9,-1.92,0xAD10AAE9DA5F8EBE),
    at(c"SW-B2",2,59.2,72.4,4.8, 1.22,0xAC4BAF73C30F4990),
    at(c"SW-C1",3,-15.9,56.7,3.2, 0.32,0xA4A95D087FC214C7),
    at(c"SW-C2",3,-18.4,59.7,3.4, 2.70,0xAC4BAF73C30F4990),
    at(c"SW-E1",4,94.,77.,5.8, 2.34,0x838AC83CAF02AAB8),
    at(c"SW-E2",4,91.,95.,6.9, 2.51,0x993BEC8441505093),
    at(c"SW-E3",4,87.,106.,8.4, 0.08,0x6711F5ABD530E273),
    at(c"SW-W1",5,-22.,103.,2.9,0.86,0xAD10AAE9DA5F8EBE),
    at(c"SW-W2",5,-14.,125.,3.3,2.17,0xAC4BAF73C30F4990),
];
fn wet(w:&impl Swim,p:V)->bool {
    w.swim_height(p).is_some_and(|z|z.is_finite() && (z-SURFACE).abs()<=0.16)
}
fn deep(site:&Site,p:V)->bool{
    p.iter().all(|n|n.is_finite()) && (3.35..=4.68).contains(&(p[2]+ROOT))
        && SITES.iter().any(|a|a.basin==site.basin && gap(a.spot.p,p)<square(a.radius))
}
fn rejection(w:&impl Swim,a:&Site,q:V,last:V,limit:f32)->Option<Text>{
    if !q.iter().all(|x|x.is_finite()){return Some(c"swim position not finite")}
    if q[2]+ROOT<3.35{return Some(c"swim root too low")}
    if q[2]+ROOT>4.68{return Some(c"swim root too high")}
    if !deep(a,q){return Some(c"swim outside mapped floor")}
    if gap(q,last)>square(limit){return Some(c"swim position discontinuity")}
    if !wet(w,q){return Some(c"swim surface height refused")}
    None
}
fn local_deck(p:V)->bool {
    p.iter().all(|n|n.is_finite()) && (1.35..=8.4).contains(&p[2])
        && (-77.0..=114.).contains(&p[0]) && (25.0..=137.).contains(&p[1])
}
fn owns(w:&impl Swim,id:Id,s:&Spot)->bool{
    id.valid() && w.exists(id)==Some(true) && w.matches(id,s.models[0])
}
#[derive(Default)]
struct Visit {
    id:Id, p:V, start:V, born:u32, released:bool, tried_start:bool,
    first:Option<u32>, progress:Option<u32>, turn:Option<(u32,V)>, retry:Option<(u32,u32)>, ready:Option<u32>,
}
impl Visit {
    fn retire(&mut self,w:&mut impl Swim,s:&Spot,t:u32,why:Text){
        // Caller has just proved ownership. No other work or waits in between.
        w.remove(self.id);
        w.log(s,why);
        *self=Self{retry:Some((t,if self.released{4500}else{15_000})),..Self::default()};
    }
    // Let the engine pick the first stroke, then send an inward heading before
    // reaching a disc boundary. Both ends, and therefore the entire segment,
    // are inside one independently checked convex disc. Never flatten the
    // actor to deck height. If the task is ignored, the safety gate still wins.
    fn steer(&mut self,w:&mut impl Swim,a:&Site,t:u32){
        let q=self.p;
        let mut best=None;
        let mut room=0.;
        for b in SITES.iter().filter(|b|a.basin==b.basin){
            let left=b.radius-gap(q,b.spot.p).sqrt();
            if left>room{room=left;best=Some(b)}
        }
        let Some(b)=best else{return};
        let mut restart=false;
        if let Some((then,goal))=self.turn{
            let elapsed=t.wrapping_sub(then);
            if elapsed<1000{return}
            restart=gap(q,goal)<square(0.8) || elapsed>8500;
            if !restart && room>0.95{return}
        }
        if !restart && room>2.20{return}
        let [x,d,_]=b.spot.p;
        let (dx,dd)=(x-q[0],d-q[1]);
        let dist=(dx*dx+dd*dd).sqrt().max(0.1);
        let r=(b.radius-1.3).max(1.)/dist;
        // Small lateral variety avoids military straight lines.
        let side=if (self.id.0&1)==0{0.22}else{-0.22};
        let goal=[x+r*(dx-side*dd),d+r*(dd+side*dx),SURFACE];
        let (vx,vd)=(goal[0]-q[0],goal[1]-q[1]);
        let yaw=(-C*vx+S*vd).atan2(-S*vx-C*vd);
        if gap(goal,b.spot.p)<square(b.radius) && wet(w,goal) && w.swim_aim(self.id,goal,yaw){
            self.turn=Some((t,goal));
        }
    }
    fn maintain(&mut self,w:&mut impl Swim,a:&Site,p:Player,t:u32){
        let s=&a.spot;
        let id=self.id;
        if !id.valid(){return}
        if id==p.who || !owns(w,id,s){
            *self=Self{retry:Some((t,12_000)),..Self::default()};
            return
        }
        let Some(q)=w.feet(id) else {return self.retire(w,s,t,c"swim position unavailable")};
        if let Some(why)=rejection(w,a,q,self.p,3.0){
            w.swim_report(s,id,q,why);
            return self.retire(w,s,t,why)
        }
        self.p=q;
        if !local_deck(p.p) || gap(q,p.p)>square(65.) || (gap(q,p.p)>square(48.) && w.offscreen(id)){
            return self.retire(w,s,t,c"swim retired out of range")
        }
        let afloat=w.swim_float(id);
        if self.released {
            if afloat!=Some(true){
                w.swim_report(s,id,q,c"afloat lost");
                return self.retire(w,s,t,c"swim surface state lost")
            }
            if gap(q,self.start)>square(0.32){
                self.progress=Some(t);
                self.start=q;
            }else if self.progress.is_none_or(|at|t.wrapping_sub(at)>12_000){
                return self.retire(w,s,t,c"swim stopped making progress")
            }
            self.steer(w,a,t);
            return
        }
        if !w.swim_hidden(id) || afloat.is_none() || t.wrapping_sub(self.born)>TIMEOUT {
            let why=if !w.swim_hidden(id){c"swim mask lost"}
                else if afloat.is_none(){c"swim unsafe or unreadable"}
                else if afloat!=Some(true){c"swim no surface state"}
                else{c"swim no continuous motion"};
            w.swim_report(s,id,q,why);
            return self.retire(w,s,t,why)
        }
        if afloat!=Some(true){
            self.first=None;
            return
        }
        let since=*self.first.get_or_insert_with(||{self.start=q;t});
        // 41P had 12 masked B entries with genuine float state but zero
        // horizontal displacement. Try one short native direction within the
        // verified deep disc. No new actor, no warp and no extra time.
        if a.basin==2 && !self.tried_start && t.wrapping_sub(since)>=1300
            && gap(q,self.start)<square(0.055) && gap(q,s.p)<square(0.3) {
            self.tried_start=true;
            let sign=if s.id==c"SW-B1"{-1.}else{1.};
            let goal=[s.p[0]+0.40*sign,s.p[1]+2.05*sign,SURFACE];
            // Both ends inside this same convex disc. The two directions
            // diverge. Treat any player within four metres as a refusal.
            let (dx,dd)=(goal[0]-q[0],goal[1]-q[1]);
            let along=(((p.p[0]-q[0])*dx+(p.p[1]-q[1])*dd)/(dx*dx+dd*dd)).clamp(0.,1.);
            let nearest=[q[0]+along*dx,q[1]+along*dd,SURFACE];
            let yaw=(-C*dx+S*dd).atan2(-S*dx-C*dd);
            if gap(goal,s.p)<square(a.radius-1.5) && gap(p.p,nearest)>square(4.) &&
                wet(w,goal) && w.swim_aim(id,goal,yaw) {
                w.log(s,c"swim B directed start submitted, still hidden");
            } else {
                w.log(s,c"swim B directed start skipped");
            }
            return
        }
        // Only real, continuous surface motion counts. A submitted task, a
        // falling root, or mere contact with the surface cannot pass this.
        if t.wrapping_sub(since)>=STUDY && gap(q,self.start)>square(0.18){
            w.show(id);
            if !w.visible(id){return self.retire(w,s,t,c"swim reveal unavailable")}
            self.released=true;
            self.progress=Some(t);
            self.start=q;
            w.log(s,c"swim verified moving at surface")
        }
    }
}

#[derive(Default)]
pub(crate) struct Pool {
    guests:[Visit;SITES.len()],
    supported:Option<bool>,
    last:Option<u32>,
}
impl Pool{
    pub(crate) fn ids(&self)->Vec<Id>{self.guests.iter().map(|v|v.id).filter(|i|i.valid()).collect()}
    pub(crate) fn count(&self)->usize{self.guests.iter().filter(|v|v.id.valid()).count()}
    pub(crate) fn visible(&self)->usize{self.guests.iter().filter(|v|v.released).count()}
    pub(crate) fn clear(&mut self,w:&mut impl Swim){
        for (v,a) in self.guests.iter_mut().zip(SITES.iter()){
            if owns(w,v.id,&a.spot){w.remove(v.id)}
            *v=Visit::default();
        }
        self.last=None;
    }
    pub(crate) fn tick(&mut self,r:&mut Room,w:&mut impl Swim,p:Player,h:u32,t:u32,budget:usize)->bool{
        let near=local_deck(p.p)&&p.who.valid();
        if !near && self.count()==0{return false}
        if !*self.supported.get_or_insert_with(||{
            let ok=w.swim_supported();
            if !ok{w.log(&SITES[0].spot,c"swim off - missing water or swim natives")}
            ok
        }){return false}
        for (v,a) in self.guests.iter_mut().zip(SITES.iter()){
            v.maintain(w,a,p,t)
        }
        let cap=budget.min(CAP);
        while self.count()>cap{
            // Under global pressure give up hidden actors, then distant guests.
            let Some((i,_))=self.guests.iter().enumerate()
                .filter(|(_,v)|v.id.valid() && (!v.released || w.offscreen(v.id)))
                .max_by_key(|(_,v)|(!v.released,gap(v.p,p.p) as u32)) else{break};
            self.guests[i].retire(w,&SITES[i].spot,t,c"swim shared crowd limit");
        }
        if !near || h>=24 || self.count()>=cap.min(if (2..6).contains(&h){2}else{CAP})
            || r.last_spawn.is_some_and(|at|t.wrapping_sub(at)<crate::SPAWN_MS)
            || self.last.is_some_and(|at|t.wrapping_sub(at)<crate::SPAWN_MS){return false}
        self.last=Some(t);
        let mut choice=None;
        let mut best=f32::INFINITY;
        for (i,(v,a)) in self.guests.iter().zip(SITES.iter()).enumerate(){
            if v.id.valid() || v.retry.is_some_and(|(at,ms)|t.wrapping_sub(at)<ms){continue}
            let d=gap(a.spot.p,p.p);
            if d<square(4.) || d>square(41.) || self.guests.iter().any(|other|
                other.id.valid() && gap(other.p,a.spot.p)<square(3.45)){continue}
            let rank=d+if v.ready.is_some(){0.}else{0.2};
            if rank<best{best=rank;choice=Some(i)}
        }
        let Some(i)=choice else{return false};
        let v=&mut self.guests[i];
        let s=&SITES[i].spot;
        // Two spaced vacancy and height samples. Never attach to a native
        // resident or create an actor when any probe is ambiguous.
        if !wet(w,s.p) || w.occupant(s)!=Some(Id::default()){
            if v.retry.is_none(){w.log(s,c"swim entry wet/vacancy check refused")}
            v.retry=Some((t,3300));
            v.ready=None;
            return false
        }
        if v.ready.is_none_or(|at|t.wrapping_sub(at)>900) {
            v.ready=Some(t);return false
        }
        if w.crowded(t)||!w.bring(&spawn_request(s),false){return false}
        r.last_spawn=Some(t);
        *v=Visit{retry:Some((t,12_000)),..Visit::default()};
        // spawn can yield. Only initialize this fresh actor. Never touch
        // another actor using the old snapshot, even if the spawn failed.
        if let Some(id)=w.swim_spawn(&spawn_request(s)){
            if id==p.who || !owns(w,id,s){return true}
            // Never infer success from the offset. If the runtime's lift
            // changes, retire the masked actor before asking it to swim.
            let Some(q)=w.feet(id) else {
                w.remove(id);w.log(s,c"swim spawn unreadable");return true
            };
            w.swim_report(s,id,q,c"entry");
            if !w.swim_hidden(id) || !wet(w,s.p){
                w.remove(id);w.log(s,c"swim refused visible or dry spawn");return true
            }
            if let Some(why)=rejection(w,&SITES[i],q,s.p,0.70){
                w.remove(id);w.log(s,why);return true
            }
            *v=Visit{id,born:t,start:q,p:q,..Visit::default()};
            w.swim_begin(id);
            w.log(s,c"swim requested, still hidden")
        }else{w.log(s,c"swim model unavailable")}
        true
    }
}

// 30 December 2026: long shelves with steps in all pools (models/pool146). How far each of these places is from the outermost step,
// the wall, the seats of the bar in the main pool and the DJ's stage.
#[test]
fn swim_discs_clear_the_shelves_and_their_steps() {
    for (id, center, edge) in [(c"SW-A1",[16.4,72.9],5.04),(c"SW-A2",[21.2,75.3],6.00),(c"SW-A3",[16.4,77.7],5.04),(c"SW-B1",[53.6,73.2],5.77),
        (c"SW-B2",[59.2,72.4],5.78),(c"SW-C1",[-15.9,56.7],3.94),(c"SW-C2",[-18.4,59.7],4.16)] {
        let site=SITES.iter().find(|q| q.spot.id==id).unwrap();
        assert_eq!(site.spot.p[..2],center);
        assert!(site.radius>=2.5 && site.radius+0.70<edge);
    }
}

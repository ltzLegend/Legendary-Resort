//! Resort 38 private exercise of deck traffic. No player tasks or inputs.
//! Stationary guests use the existing slot controller. Promenade legs are
//! individually measured straight runs. Water, ramps and bridges stay excluded.
use super::*;

pub(super) struct Visit {
    pub spot:Spot,pub end:V,pub back:f32,pub timeout:u32
}
include!("shore_points.rs");
pub(super) type Roster=[Guest;PLAN.len()];
#[derive(Default,Clone,Copy)]
pub(super) struct Guest{
    pub slot:Slot,pub(super) depart:Option<u32>,pub(super) pause:Option<u32>,pub(super) reverse:bool,
    pub(super) failures:u8,pub(super) progress:bool,pub(super) start:V,
    pub(super) waypoint:Option<V>,pub(super) sampled:bool,pub(super) short_used:bool,
    pub(super) resting:bool,
}
pub(super) fn near([x,d,z]:V)->bool{
    ((-82.0..112.).contains(&x)&&(20.0..135.).contains(&d)&&(2.8..8.).contains(&z))
        || amenities::nearby([x,d,z])
}
pub(super) fn arriving(p:V,q:V,keep:bool)->bool{
    near(p) && !hall(p) && gap(p,q)<square(if keep{48.}else if p[2]>5.4{35.}else{38.}) &&
        ((p[2]-4.45).abs()<0.9 || ((21.0..45.0).contains(&p[1]) && p[2]>5. && p[2]<7.8))
}
pub(super) fn lateral(p:V,a:V,b:V)->f32{
    let dx=b[0]-a[0];let dd=b[1]-a[1];
    let along=(((p[0]-a[0])*dx+(p[1]-a[1])*dd)/gap(a,b).max(0.01)).clamp(0.,1.);
    gap(p,[a[0]+along*dx,a[1]+along*dd,0.])
}
fn short_limit(v:&Visit)->u32 { 3500+v.timeout/3 }
impl Guest{
    pub(super) fn maintain(&mut self,w:&mut impl World,p:Player,h:u32,t:u32,i:usize,pressure:bool){
        let v=&PLAN[i];let s=&v.spot;let id=self.slot.id;
        if !id.valid(){return}
        if w.exists(id)==Some(false){*self=Self::default();return}
        if !self.slot.own {self.slot=Slot::default();return} // no district tasks
        if !self.slot.usable(w,s,p){return}
        let Some(q)=w.feet(id) else{return};
        if !on_duty(s,h) || !arriving(p.p,q,true) || pressure && gap(q,p.p)>square(24.) {
            self.slot.farewell(w,s,p);
            if !self.slot.own{*self=Self::default()}
            return
        }
        if v.timeout==0{self.slot.update(w,s,p,h,t,false);return}
        if !w.visible(id){
            if self.slot.reveal>0 {self.slot.visit(w,s,p,h,t,false,false)}
            else {self.slot.farewell(w,s,p)}
            if !self.slot.own{*self=Self::default()}
            return
        }
        // Do not reassign a guest who has left their measured lane, fallen, or entered water.
        if (q[2]-s.p[2]).abs()>0.46 || lateral(q,s.p,v.end)>square(0.46) || !w.calm(id,p.who){
            if self.slot.reveal>0 && t.wrapping_sub(self.slot.created)<2400{return}
            if self.failures<2 {w.log(s,c"left lane or interrupted");self.failures=2}
            if t.wrapping_sub(self.slot.created)>3000{self.slot.farewell(w,s,p)}
            if !self.slot.own{*self=Self::default()}
            return
        }
        self.slot.reveal=0;
        if !self.slot.seen && w.in_view(id){self.slot.seen=true;w.log(s,c"walker in view")}
        let finish=if self.reverse{s.p}else{v.end};
        let origin=if self.reverse{v.end}else{s.p};
        let goal=self.waypoint.unwrap_or(finish);
        if let Some(at)=self.depart{
            // A command being accepted is not evidence of a step. Measure
            // displacement separately from progress towards this target.
            let elapsed=t.wrapping_sub(at);
            if !self.sampled && elapsed>=3200 {
                self.sampled=true;
                w.log(s, if gap(q,self.start)<square(0.20){c"deck sample under 20 cm"}
                    else if gap(q,goal)>=gap(self.start,goal){c"deck sample away from target"}
                    else if gap(q,self.start)<=square(1.35){c"deck sample partial step"}
                    else {c"deck sample advancing"});
            }
            if !self.progress && gap(q,self.start)>square(1.35) && gap(q,goal)<gap(self.start,goal){
                self.progress=true;w.log(s,c"observed forward movement")
            }
            if gap(q,goal)<square(0.55){
                if self.waypoint.take().is_some(){
                    self.depart=None;self.pause=Some(t);
                    w.log(s,c"observed short leg");return
                }
                self.short_used=false;
                self.reverse=!self.reverse;self.depart=None;self.failures=0;
                self.pause=Some(t);w.log(s,c"observed arrival");return
            }
            let limit=if self.waypoint.is_some(){short_limit(v)}else{v.timeout};
            if elapsed>limit+2500{
                let short=self.waypoint.take().is_some();
                self.depart=None;self.failures+=1;self.pause=Some(t);
                w.log(s,if short{c"short walk timeout"}else{c"walk timeout"});
                // Permit a quiet ambient activity only when both commands
                // expired at the original end. Never stop a moving actor.
                self.resting=self.failures==2 && !self.progress && gap(q,origin)<square(0.30);
            }
            return
        }
        if self.failures>=2{
            if self.resting && self.pause.is_some_and(|at|t.wrapping_sub(at)>4500)
                && gap(q,p.p)>square(2.1) && gap(q,origin)<square(0.30) {
                let rest=Spot{p:origin,at:origin,action:if i%3==1{0xA98783F1}else{0x240964F6},..*s};
                if let Some(other)=w.occupant(&rest){
                    if !other.valid() || other==id {
                        if !self.slot.idling {w.log(s,c"stationary fallback after two stalls")}
                        self.slot.update(w,&rest,p,h,t,false);
                        if !self.slot.own{*self=Self::default()}
                    }
                }
            }
            return
        }
        // Stagger first departures, then linger to take in the view. Never force
        // a path through the player or issue a command to an occupied endpoint.
        let ready=match self.pause{
            None=>t.wrapping_sub(self.slot.created)>=900+(i as u32*473)%2900,
            Some(at)=>t.wrapping_sub(at)>=4500+(i as u32*1531+at%2400)%8200,
        };
        // Once per leg, test a shorter target on the same verified line.
        // Keep the original endpoint and never count a waypoint as arrival.
        let probe=self.failures==1 && !self.short_used && !self.progress &&
            gap(q,origin)<square(0.30);
        let goal=if probe {
            [origin[0]+(finish[0]-origin[0])/3.,origin[1]+(finish[1]-origin[1])/3.,origin[2]]
        }else{finish};
        let limit=if probe{short_limit(v)}else{v.timeout};
        if !ready || !w.can_walk() || (p.p[2]-q[2]).abs()<1.8 && lateral(p.p,q,goal)<square(1.55){return}
        if w.occupant(&Spot{p:goal,..*s})!=Some(Id::default()){return}
        if w.walk(id,goal,if self.reverse{v.back}else{s.yaw},limit){
            self.depart=Some(t);self.progress=false;self.start=q;
            self.sampled=false;self.waypoint=probe.then_some(goal);self.short_used|=probe;
            w.log(s,if probe{c"requested short leg"}else{c"requested deck walk"})
        }else{self.failures=2;w.log(s,c"walk unavailable")}
    }
}
pub(super) struct Deck<'a>{
    pub guests:&'a mut Roster,cursor:usize,last:Option<u32>
}
impl<'a> Deck<'a>{
    pub fn new(guests:&'a mut Roster)->Self{Self{guests,cursor:0,last:None}}
    pub fn count(&self)->usize{self.guests.iter().filter(|g|g.slot.own).count()}
    #[cfg(test)]
    pub fn tick(&mut self,r:&mut Room,w:&mut impl World,p:Player,h:u32,t:u32){
        self.tick_reserved(r,w,p,h,t,0)
    }
    pub fn tick_reserved(&mut self,r:&mut Room,w:&mut impl World,p:Player,h:u32,t:u32,seats:usize){
        if self.last.is_some_and(|a|t.wrapping_sub(a)<STEP){return}
        self.last=Some(t);
        let occupied=self.count();
        // Room::advance can yield on spawn. Never act again on the stale snapshot.
        let before=r.last_spawn;
        r.advance(w,p,h,t,occupied+seats);
        if r.last_spawn!=before{return}
        let indoors=r.slots.iter().filter(|a|a.own).count();
        // Always reserve indoor service capacity. One pacing timer for both areas.
        let cap=r.limit().saturating_sub(indoors+seats).min(if (2..6).contains(&h){10}else{40});
        if occupied>0 {
            let pressure=occupied>=cap && (!near(p.p) || PLAN.iter().zip(self.guests.iter()).any(|(v,g)|
                !g.slot.id.valid() && !g.slot.failed && on_duty(&v.spot,h) &&
                arriving(p.p,v.spot.p,false) && gap(p.p,v.spot.p)<square(14.)));
            let mut checked=0;
            for _ in 0..PLAN.len(){
                let i=self.cursor;self.cursor=(i+1)%PLAN.len();
                if self.guests[i].slot.own{
                    let going=self.guests[i].depart.is_some();
                    self.guests[i].maintain(w,p,h,t,i,pressure);
                    // A pause sometimes includes looking over at a nearby group.
                    // No entity outside our own roster is ever addressed.
                    let g=self.guests[i];
                    if going && g.pause==Some(t) && g.failures==0 && g.slot.own &&
                        !(g.reverse && i%2==0) && !(!g.reverse && i%3==0){
                        let at=if g.reverse{PLAN[i].end}else{PLAN[i].spot.p};
                        if let Some((mate,guest))=PLAN.iter().zip(self.guests.iter())
                            .filter(|(v,b)|v.timeout==0 && b.slot.own && b.slot.confirmed &&
                                on_duty(&v.spot,h) && gap(at,v.spot.p)<square(5.8))
                            .min_by_key(|(v,_)|(gap(at,v.spot.p)*100.) as u32){
                            let k=guest.slot;
                            if k.id!=g.slot.id && k.usable(w,&mate.spot,p) && w.visible(k.id) && w.calm(k.id,p.who){
                                if let Some(q)=w.feet(k.id).filter(|q|gap(*q,mate.spot.p)<square(0.46) &&
                                    (q[2]-4.45).abs()<0.36) {
                                    w.turn_to(g.slot.id,q);
                                    w.log(&PLAN[i].spot,c"requested glance at group")
                                }
                            }
                        }
                    }
                    checked+=1;
                    if checked>=3{break}
                }
            }
        }
        let ready=occupied<cap && r.last_spawn.is_none_or(|a|t.wrapping_sub(a)>=SPAWN_MS);
        let mut prime=None;let mut serve=None;let mut a=f32::MAX;let mut b=f32::MAX;
        for (i,(g,v)) in self.guests.iter_mut().zip(PLAN.iter()).enumerate(){
            let k=&mut g.slot;
            if k.failed || k.own{continue}
            if k.id.valid(){*k=Slot::default()}
            let s=&v.spot;let d=gap(p.p,s.p);
            if !on_duty(s,h)||!arriving(p.p,s.p,false)||d<square(2.1){
                k.vacant=None;continue
            }
            if occupied>=cap || k.created!=0 && t.wrapping_sub(k.created)<2000{continue}
            // A modest bias keeps the walkways moving while the terraces fill.
            // Whoever has a post close by comes first of all: a bar without its barkeeper is the first thing one sees.
            let rank=d+if v.timeout!=0{0.}else if d<square(16.){-400.}else{540.};
            if let Some(since)=k.vacant{
                if ready && t.wrapping_sub(since)>=s.grace() && rank<b {b=rank;serve=Some(i)}
            }else if rank<a {a=rank;prime=Some(i)}
        }
        // A blocked or unknown location cannot starve the other candidates.
        if let Some(i)=prime {
            let g=&mut self.guests[i];let s=&PLAN[i].spot;
            if w.occupant(s)==Some(Id::default()){g.slot.vacant=Some(t);g.slot.created=0}
            else {g.slot.created=t.max(1)}
        }
        if let Some(i)=serve{
            let g=&mut self.guests[i];
            let since=g.slot.vacant;
            g.slot.visit(w,&PLAN[i].spot,p,h,t,true,true);
            if g.slot.own || g.slot.failed{r.last_spawn=Some(t)}
            // His person is being made out of sight, or somebody else's is: he keeps his turn. To give it up here threw nearly
            // every person away again before he was picked up (22 Dec 2026: four on the whole deck after a minute and a half).
            else if g.slot.vacant.is_some() && since.is_some_and(|a|t.wrapping_sub(a)<PLAN[i].spot.grace()+9000){}
            else {g.slot=Slot{created:t.max(1),..Slot::default()}}
        }
    }
}

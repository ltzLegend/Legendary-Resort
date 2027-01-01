//! 41Q. Anchored sunbathing only. No commands to local residents, players,
//! pedestrians on paths, or guests of another system. No walking fallback.
use super::*;

const BACK:u64=0xB8843E57;   // lying@ground@sunbathe@faceup
const FRONT:u64=0xE2BCA31D;  // lying@ground@sunbathe@facedown
const CURVED:u64=0x18171368; // lying@beachchair@sunbathe
pub(super) const LIMIT:usize=14;
const ARRIVE:f32=46.;
const HOLD:f32=60.;
const NO_POP:f32=4.5;
const PENDING:u32=6500;
const STABLE:u32=360;
const BETWEEN:u32=125;
const RETRY:u32=34_000;
const VACANCY:u32=180;

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(super) enum Kind{Land,Water,Ledge}
pub(super) struct Place{
    pub key:&'static str,
    pub kind:Kind,
    pub reference:V,    // amenities.rs bed centre or PE02 pelvis joint
    pub axis:[f32;2],    // head to feet in local x,d
    pub s:Spot,          // actual upholstery contact
}
const fn spot(id:Text,p:V,yaw:f32,hours:(u32,u32),action:u64,models:[u64;2])->Spot{
    Spot{id,role:Role::Ambient,p,at:p,yaw,hours,action,models,dedicated:false}
}
include!("leisure_places.rs");
// On this SDK spawnPed adds one metre before the first physics step.
// Compensate only for an exact mattress reservation. Never lower another
// activity, an absent chaise, or the scenario contact height itself.
pub(super) fn mattress(s:&Spot)->bool{
    s.role==Role::Ambient && !s.dedicated && s.p==s.at && matches!(s.action,BACK|FRONT) &&
    PLACES.iter().any(|r|r.kind!=Kind::Ledge && r.s.id==s.id &&
        r.s.p==s.p && r.s.action==s.action && r.s.models.contains(&s.models[0]))
}

// In 41M A and C remained upright with the first scenario flags.
pub(super) fn probe_chaise(s:&Spot)->bool{
    s.action==CURVED && !s.dedicated && s.role==Role::Ambient && s.p==s.at &&
    PLACES.iter().any(|p|p.kind==Kind::Ledge && p.s.id==s.id && p.s.p==s.p &&
        matches!(p.key,"TA-1"|"TA-2"|"TC-1"|"TC-2") &&
        p.s.yaw==s.yaw && p.s.models.contains(&s.models[0]))
}
#[test]fn flags_limited_to_verified_a_and_c_furniture(){
    let mut count=0;
    for r in PLACES.iter(){
        if probe_chaise(&r.s){
            count+=1;
            let mut moved=r.spot(false);
            moved.p[0]+=1.;
            assert!(!probe_chaise(&moved));
        }
    }
    assert_eq!(count,4)
}
/// Every second cabana stays free: he may want to lie down himself (30 Dec 2026, plugin `moves`).
fn kept(key:&str)->bool{!cfg!(test)&&(matches!(key,"W2"|"W4")||key.strip_prefix('C').and_then(|n|n.parse::<u8>().ok()).is_some_and(|n|n%2==0))}
impl Place{
    // Read the actual head bone on every confirming game sample. A standing
    // body, a reversed prone scenario or a pillow intersection stays masked.
    pub(super) fn accepts_head(&self,head:V)->bool{
        let [x,d,z]=self.s.p;
        let [u,v]=self.axis;
        let along=(head[0]-x)*u+(head[1]-d)*v;
        let across=(head[1]-d)*u-(head[0]-x)*v;
        if !(0.015..=0.44).contains(&(head[2]-z)) ||
            !(-0.82..=-0.29).contains(&along) || across.abs()>0.20{return false}
        match self.kind{
            Kind::Land=>across.abs()<=0.16,
            Kind::Water=>{
                // Transform back to bed-local metres. All four pillows
                // are beyond x=-0.273. Reserve 14 cm for hair and head.
                let bx=-0.78-0.5*along+0.8660254*across;
                let bd=0.14-0.8660254*along-0.5*across;
                bx<=-0.415 && bd.abs()<=0.765
            },
            Kind::Ledge=>false,
        }
    }
}
pub(super) trait Recline:World{
    // The native implementation measures the full head point. The older
    // test worlds only provide the existing synthetic height if configured.
    fn bed_head(&self,id:Id,place:&Place)->bool{
        self.guest_head(id).is_none_or(|z|(-0.18..=0.71).contains(&(z-place.s.p[2])))
    }
    fn ledges_installed(&self)->bool{false}
    // Test worlds provide no live scenario API. In the game these three
    // methods require an available positional task and loaded collision.
    fn supported(&self)->bool{true}
    fn loaded(&self,_id:Id)->bool{true}
    fn lie(&mut self,id:Id,s:&Spot)->bool{self.idle(id,s);true}
}
pub(super) fn near(p:V)->bool{
    !hall(p) && (1.8..8.1).contains(&p[2]) && p[1]>19. &&
        PLACES.iter().any(|r|gap(p,r.s.p)<=square(HOLD))
}
impl Place{
    // Query each end as well as the root. A standing adult and another
    // reclining guest can be at substantially different entity heights.
    fn clear(&self,w:&impl World,own:Id)->bool{
        for d in [0.,-0.67,0.74]{
            let mut s=self.s;
            s.p[0]+=d*self.axis[0];s.p[1]+=d*self.axis[1];
            for dz in [0.,-0.73]{
                s.p[2]=self.s.p[2]+dz;
                if w.occupant(&s).is_none_or(|q|q.valid()&&q!=own){return false}
            }
        }
        true
    }
    fn spot(&self,backup:bool)->Spot{
        let mut s=self.s;
        if backup{s.models.swap(0,1)}
        if s.action==FRONT{s.yaw-=core::f32::consts::PI.copysign(s.yaw)}
        s
    }
    fn fits(&self,q:V,posing:bool)->bool{
        // World::feet infers standing feet by subtracting 1.045 m from
        // the entity origin. In a prone scenario this can be below the pad.
        let dz=q[2]-self.s.p[2];
        let (lo,hi)=if posing{(-1.08,0.25)}else{(-0.82,0.27)};
        if !(lo..=hi).contains(&dz){return false}
        let [x,y]=[q[0]-self.s.p[0],q[1]-self.s.p[1]];
        let along=(x*self.axis[0]+y*self.axis[1]).abs();
        let across=(x*self.axis[1]-y*self.axis[0]).abs();
        let drift=if self.kind==Kind::Ledge{0.19}else{0.24};
        across<drift && along<0.39
    }
}
#[derive(Clone,Copy,Default)]
struct Guest{
    id:Id, start:u32, vacancy:Option<u32>, pause:Option<(u32,u32)>,
    second:bool, sent:bool, confirmed:Option<u32>, public:bool, expired:bool, seen:bool,
    lost:Option<u32>, backup:bool,
    // A distant B guest timed out before reaching the ledge. Only
    // approaching that ledge may prime a fresh vacancy before RETRY.
    retry_on_approach:bool,
}
impl Guest{
    fn defer(&mut self,t:u32,ms:u32){
        *self=Self{pause:Some((t,ms)),backup:self.backup,..Self::default()}
    }
    fn keep(&mut self,site:&Place,w:&mut impl Recline,p:Player,h:u32,t:u32,pressure:bool){
        let s=&site.spot(self.backup);let id=self.id;
        if !id.valid(){return}
        match w.exists(id){
            None=>return,
            Some(false)=>{self.defer(t,2200);return}
            Some(true)=>{}
        }
        // Never manipulate a recycled or unverifiable handle.
        if p.who==id || !w.matches(id,s.models[0]){return}
        let d=gap(s.p,p.p);
        let age=t.wrapping_sub(self.start);
        let far=!near(p.p)||d>square(HOLD);
        let retire=far||!on_duty(s,h)||pressure && d>square(28.);
        let calm=w.seated_calm(id,p.who);
        let q=w.feet(id);
        let fitted=q.is_some_and(|a|site.fits(a,self.sent));
        if self.public{
            if !self.seen&&w.in_view(id){self.seen=true;w.log(s,c"lounger in view")}
            if fitted&&calm&&w.visible(id)&&w.animating(id,s){
                self.lost=None
            }else if self.lost.is_none(){
                self.lost=Some(t);w.log(s,c"lounger interrupted")
            }
            // A guest who breaks out near a visitor is never snapped back
            // to the mattress, hidden on camera or forced through the player.
            let interrupted=self.lost.is_some_and(|ts|t.wrapping_sub(ts)>=1800);
            if (retire||interrupted) && (hall(p.p)||w.offscreen(id)) &&
                d>square(3.) && q.is_some_and(|a|gap(a,p.p)>square(3.)) && calm{
                w.remove(id);
                if w.exists(id)==Some(false){
                    w.log(s,c"lounger released off camera");
                    self.defer(t,if interrupted{RETRY}else{2200});
                }
            }
            return
        }
        // Adapter masks immediately after spawnPed. If it didn't take,
        // don't assign a visible actor an approach or a teleport.
        let timeout=age>if self.sent{18000}else{PENDING};
        let mut retry_on_approach=false;
        if timeout && !self.expired && !retire{
            // On B the first sample after a long frame can already be
            // aligned. Let that one sample try the ordinary hidden task.
            // An invalid sample or refusal still expires on this tick.
            if !self.sent && site.kind==Kind::Ledge && matches!(site.key,"TB-1"|"TB-2")
                && d>=square(2.4) && calm && !w.visible(id) && w.ledges_installed()
                && w.supported() && w.loaded(id){
                if !fitted && q.is_some() && d>square(20.){
                    retry_on_approach=true;
                    w.log(s,c"pool B placement missed, recheck on approach");
                }else if fitted && age<=12_000{
                    if !site.clear(w,id){
                        w.log(s,c"pool B late vacancy unconfirmed");
                    }else if w.lie(id,s){
                        self.sent=true;
                        self.start=t;
                        w.log(s,c"pool B aligned on deadline sample");
                        w.log(s,c"lounger requested");
                        return
                    }else{
                        w.log(s,c"pool B late task declined");
                    }
                }
            }
            w.stalled(id,s)
        }
        self.expired|=retire||timeout||w.visible(id)||d<square(2.4);
        if self.expired{
            if !w.visible(id) || (w.offscreen(id)&&d>square(3.)&&calm&&q.is_some_and(|a|gap(a,p.p)>square(3.))){
                w.remove(id);
                if w.exists(id)==Some(false){
                    w.log(s,if retire{c"lounger cancelled outside"}else if self.sent{
                        c"lounger did not hold pose"}else{c"lounger no safe start"});
                    self.defer(t,if retire{2200}else{RETRY});
                    self.retry_on_approach=retry_on_approach;
                }
            }
            return
        }
        if !calm||!fitted||!w.loaded(id){
            self.confirmed=None;return
        }
        if !self.sent{
            if !site.clear(w,id){self.expired=true;return}
            if site.kind!=Kind::Ledge && !w.settled(id,s){return}
            self.sent=w.lie(id,s);
            if self.sent{self.start=t;w.log(s,c"lounger requested")}
            return
        }
        // A submitted request, visible model, or single active frame is
        // never taken as proof. Sample again after settling, in the same pose.
        if !self.second && (11000..15500).contains(&age) && self.confirmed.is_none() && !w.animating(id,s){
            self.second=true;
            w.stalled(id,s);
            // Only an accepted, single retry earns a fresh window. A
            // silent or occupied task cannot keep an actor reserved forever.
            if site.clear(w,id) && w.recover_pose(id,s,p){
                self.start=t
            }
            return
        }
        if !w.animating(id,s) || !match site.kind{
            Kind::Ledge=>w.guest_head(id).is_none_or(|z|(-0.18..=1.04).contains(&(z-s.p[2]))),
            _=>w.bed_head(id,site),
        } {
            self.confirmed=None;return
        }
        let elapsed=t.wrapping_sub(*self.confirmed.get_or_insert(t));
        if elapsed<STABLE || d<square(3.) || (d<square(8.)&&!w.offscreen(id)){return}
        if !site.clear(w,id){self.expired=true;return}
        w.show(id);
        if w.visible(id){
            self.public=true;
            w.log(s,match s.action{
                CURVED=>c"chaise recline confirmed",
                FRONT=>c"sunbathe prone confirmed",
                _=>c"sunbathe supine confirmed",
            });
        }
    }
}
pub(super) struct Leisure{
    roster:[Guest;PLACES.len()],
    last:Option<u32>, spawned:Option<u32>, cursor:usize,
}
impl Default for Leisure{
    fn default()->Self{
        Self{roster:[Guest::default();PLACES.len()],last:None,spawned:None,cursor:0}
    }
}
impl Leisure{
    pub(super) fn ids(&self)->Vec<Id>{self.roster.iter().map(|k|k.id).filter(|i|i.valid()).collect()}
    pub(super) fn count(&self)->usize{self.roster.iter().filter(|k|k.id.valid()).count()}
    pub(super) fn visible(&self)->usize{self.roster.iter().filter(|k|k.public&&k.lost.is_none()).count()}
    pub(super) fn tick(&mut self,r:&mut Room,w:&mut impl Recline,p:Player,h:u32,t:u32,others:usize)->bool{
        if self.last.is_some_and(|at|t.wrapping_sub(at)<STEP){return false}
        self.last=Some(t);
        let near=near(p.p);let total=self.count();
        if !near && total==0{return false}
        let used=others.saturating_add(r.slots.iter().filter(|x|x.own).count());
        let pressure=used.saturating_add(total)>=r.limit();
        // Bound per-step native reads. Even with all posts in use each
        // pending actor is checked at least once per five scheduled steps.
        let mut checked=0;
        if total!=0{
            for _ in 0..PLACES.len(){
                let i=self.cursor;self.cursor=(self.cursor+1)%PLACES.len();
                let k=&mut self.roster[i];
                if k.id.valid(){
                    k.keep(&PLACES[i],w,p,h,t,used.saturating_add(total)>r.limit());
                    checked+=1;
                    if checked>=3{break}
                }
            }
        }
        let full=total>=LIMIT || pressure;
        if !near||!w.supported()||
            r.last_spawn.is_some_and(|at|t.wrapping_sub(at)<crate::SPAWN_MS)||
            self.spawned.is_some_and(|at|t.wrapping_sub(at)<BETWEEN){return false}
        // Prime two separate empty reads before requesting any actor. A
        // farther bed cannot block the first chaise on the path to the pool.
        let mut check=None;let mut vacant=None;
        let mut low=f32::MAX;let mut ready=f32::MAX;
        for (i,(s,k)) in PLACES.iter().zip(self.roster.iter_mut()).enumerate(){
            if k.id.valid(){continue}
            if let Some((ts,ms))=k.pause{
                let elapsed=t.wrapping_sub(ts);
                if elapsed<ms && !(k.retry_on_approach && elapsed>=2200 && gap(p.p,s.s.p)<=square(20.)){
                    k.vacancy=None;
                    continue
                }
            }
            if s.kind==Kind::Ledge && !w.ledges_installed(){k.vacancy=None;continue}
            let d=gap(p.p,s.s.p);
            if !on_duty(&s.s,h)||kept(s.key)||d<square(NO_POP)||d>square(if full{20.}else{ARRIVE}){k.vacancy=None;continue}
            let rank=d*match s.kind{Kind::Ledge=>0.66,Kind::Water=>0.78,Kind::Land=>1.};
            if let Some(ts)=k.vacancy{
                if t.wrapping_sub(ts)>=VACANCY && rank<ready{ready=rank;vacant=Some(i)}
            }else if rank<low {check=Some(i);low=rank}
        }
        if let Some(i)=check{
            if PLACES[i].clear(w,Id::default()){self.roster[i].vacancy=Some(t)}
            else{self.roster[i].defer(t,2100)}
        }
        let Some(i)=vacant else{return false};
        let site=&PLACES[i];
        let backup=self.roster[i].backup;
        let s=&site.spot(backup);
        if !site.clear(w,Id::default()){self.roster[i].defer(t,2100);return false}
        if full{
            // After walking between pools, retain guests still in view.
            // For a verified vacancy within 20 m, free just one distant,
            // offscreen lounger before spawning anything on the next tick.
            let mut pick=None;let mut far=square(32.);
            for (n,(prev,g)) in PLACES.iter().zip(self.roster.iter()).enumerate(){
                let d=gap(p.p,prev.s.p);
                if d>far && g.public && g.id.valid() && g.id!=p.who &&
                    w.matches(g.id,prev.spot(g.backup).models[0])&&w.offscreen(g.id){
                    pick=Some(n);far=d;
                }
            }
            if let Some(n)=pick{
                self.roster[n].keep(&PLACES[n],w,p,h,t,true);
            }else{
                self.roster[i].defer(t,1150);
            }
            return false
        }
        if w.crowded(t)||!w.bring(s,false){return false}
        r.last_spawn=Some(t);self.spawned=Some(t);
        // spawnPed may yield. Never act on a pre-yield player sample.
        if let Some(id)=w.spawn(s).filter(|q|q.valid() && *q!=p.who && w.matches(*q,s.models[0])){
            self.roster[i]=Guest{id,start:t,backup,..Guest::default()};
            w.log(s,c"lounger created");
        }else{
            // Retry with an established deck archetype only if the first
            // model was refused. Both paths require the same posture proof.
            self.roster[i].backup=true;
            self.roster[i].defer(t,if backup{RETRY}else{1750});
            w.log(s,c"lounger spawn rejected")
        }
        true
    }
}

#[cfg(test)]
pub(crate) fn hold41h<W:Recline>(i:usize,id:Id,p:Player,start:u32)
    ->impl FnMut(&mut W,u32)->(bool,bool,bool) {
    let mut k=Guest{id,start,..Guest::default()};
    move |w,t|{
        k.keep(&PLACES[i],w,p,14,t,false);
        (k.id==id,k.sent,k.public)
    }
}

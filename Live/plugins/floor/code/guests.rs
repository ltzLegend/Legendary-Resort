//! Local Resort 37 hospitality trial. Positions in site metres, standing feet.
#![allow(dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
mod json;mod engine;mod ledger;mod pack;mod host;mod screen;mod sound;mod machine;mod bank;mod focus;mod display;#[cfg(test)] mod display_tests;
#[cfg(test)]mod focus_tests;
#[cfg(not(test))] mod bridge;#[cfg(not(test))] mod ink;
#[cfg(test)] mod sim;
#[cfg(test)] mod machine_tests;
#[cfg(test)] mod bank_tests;
use core::ffi::CStr;
mod route;
#[cfg(not(test))]
pub(crate) fn tester_assets()->std::path::PathBuf {
    std::env::current_exe().ok().and_then(|p|p.parent().map(|s|s.join(r"mods\Standing41D")))
        .unwrap_or_else(||std::path::PathBuf::from(r"mods\Standing41D"))
}
mod population;
mod leisure;
mod visitors;
mod players;mod dealers;
mod economy;
mod home;
mod wording;
mod play;
mod amenities;
mod shore;
mod swimmers;
mod ambience;
mod score;
pub(crate) mod cheers;
mod cashier;
pub mod chips;
pub mod tray;
mod pad;
mod talk;
mod progressive;
pub(crate) mod quick{include!("quick.rs");}
pub(crate) mod figure{include!("figure.rs");}
#[path="news.rs"] pub(crate) mod news;
#[path="final41.rs"] pub(crate) mod final41;
pub(crate) mod regard{include!("regard.rs");}
pub(crate) mod meters{include!("meters.rs");}
mod desk;
#[cfg(not(test))] mod adapter;
#[cfg(test)] mod tests;
type V=[f32;3];
type Text=&'static CStr;
// Only owned actors count. The room reserves three cashier windows and
// a relief post even on the busiest route. No change to district population.
const MAX:usize=106;
/// Between the lobby and the casino floor the house may hold this many more, as long as so many of the lobby's people still stand:
/// the floor before him is made while they are behind him, and he never has both in his picture. The floor alone never gets more
/// than it had.
const ON_THE_WAY_IN:usize=2;
static HEADROOM:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn headroom()->usize{HEADROOM.load(std::sync::atomic::Ordering::Relaxed)}
fn cap()->usize{MAX+headroom()}
const SPAWN_MS:u32=42;
const CLEAR:u32=1800;
const STEP:u32=40;
#[repr(C,align(16))]
#[derive(Copy,Clone,PartialEq,Eq,Default,Debug)]
struct Id(u64,u64);
impl Id {fn valid(self)->bool{self!=Self::default()}}
#[derive(Copy,Clone,PartialEq,Eq,Debug)]
enum Role{Cashier,Desk,Bell,Concierge,Floor,SlotsBar,TablesBar,Host,Dealer,Sky,Visitor,Pit,Sports,Guest,Dance,Ambient,SlotsFan,TableFan,PokerFan,MatchFan,LoungeFan}
#[derive(Clone,Copy)]
struct Spot{id:Text,role:Role,p:V,at:V,yaw:f32,hours:(u32,u32),action:u64,models:[u64;2],dedicated:bool}
include!("spots.rs");
impl Spot {
    fn bar(&self)->bool{matches!(self.role,Role::TablesBar|Role::SlotsBar|Role::Sky)}
    // The map still describes the original glass scenario. Keep its identity
    // for scheduled residents. Only the resort's own bar staff get this shift.
    fn shift(&self,standby:bool)->Self {
        let action=match self.role{
            Role::TablesBar|Role::SlotsBar|Role::Sky if standby=>0xC6315488, // wait
            Role::TablesBar=>0x34609DAC, // notebook
            Role::SlotsBar=>0x671519D0,  // tablet
            Role::Sky=>0xBAE80858,       // clean bar
            _=>self.action,
        };
        Spot{action,..*self}
    }
    fn staff(&self)->bool{
        matches!(self.role,Role::Cashier|Role::Desk|Role::Bell|Role::Concierge|Role::Floor|Role::SlotsBar|
            Role::TablesBar|Role::Host|Role::Dealer|Role::Sky)
    }
    fn social(&self)->bool{
        matches!(self.role,Role::SlotsFan|Role::TableFan|Role::PokerFan|Role::MatchFan|Role::LoungeFan)
    }
    // The current group is picked when the place becomes vacant. Never change a
    // guest's appearance just because a new shift started while they're in view.
    fn cast(&self,h:u32)->[u64;2]{
        for &(id,hour,models) in &EVENING{
            if self.id==id && (h>=hour || self.hours.0>self.hours.1 && h<self.hours.1 || self.hours==(0,24) && h<5){return models}
        }
        self.models
    }
}
fn square(a:f32)->f32{a*a}
fn gap(p:V,q:V)->f32{square(p[0]-q[0])+square(p[1]-q[1])}
// Resort 37 interiors in site metres. The upper salons have a solid floor,
// staggered entrances and a full wall to the Sky Bar. The bar itself
// overlooks the casino. Never cull that open balcony by height alone.
fn salon([x,d,z]:V)->bool {
    (47.0..=87.5).contains(&x) && (-6.4..=6.1).contains(&d) && (z-12.03).abs()<=0.65
}
fn sky([x,d,z]:V)->bool {
    (79.0..=107.75).contains(&x) && (18.4..=25.8).contains(&d) && (z-12.03).abs()<=0.65
}
fn lower([x,d,z]:V,min_d:f32)->bool {
    (-8.0..=108.0).contains(&x) && (min_d..=24.).contains(&d) && (z-7.03).abs()<=0.65
}
fn separated(p:V,q:V)->bool {
    // Directly under the back of the mezzanine the entire sight line
    // crosses its slab (x 78..108, d 18..26). Leave the front rail alone.
    if (p[2]-7.03).abs()<=0.20 && (81.5..=104.5).contains(&p[0]) &&
        (18.9..=22.5).contains(&p[1]) && (q[2]-12.03).abs()<=0.20 &&
        (79.5..=106.5).contains(&q[0]) && (23.0..=24.75).contains(&q[1]){
        return true
    }
    if gap(p,q)<square(12.) {return false}
    // p is always the player. Keep the stair landing and lift out of this test.
    salon(q) && (sky(p) || lower(p,3.5)) ||
    salon(p) && (sky(q) || lower(q,2.6) && (p[0]<=59. || p[0]>=73. || p[1]>=3.5 ||
        // The wall at x=46 also shields reception from the host's side.
        p[1]>=2.5 && q[0]<8. && q[1]<=18.1))
}
const C:f32=0.939692621;
const S:f32=0.342020143;
fn local([x,y,z]:V)->V{let x=x+116.05;let y=y-3119.125;[C*x-S*y,-S*x-C*y,z-1.045]}
fn world([x,d,z]:V)->V{[-116.05+C*x-S*d,3119.125-S*x-C*d,z]}
/// The casino hall on both floors, stairs included. It has no window to the pool side.
fn hall([x,d,z]:V)->bool{(45.6..=109.2).contains(&x) && (-9.5..=26.4).contains(&d) && (6.6..=14.5).contains(&z)}
fn on_duty(s:&Spot,h:u32)->bool{
    let (a,b)=s.hours;
    h<24 && if a<b{a<=h&&h<b}else{h>=a||h<b}
}
#[derive(Clone,Copy,Debug)]
struct Player{who:Id,p:V,f:[f32;2],can_talk:bool}
impl Player{
    fn close(self,s:&Spot)->bool{
        (self.p[2]-s.p[2]).abs()<0.65 && gap(self.p,s.p)<square(24.) && !separated(self.p,s.p)
    }
    fn interested(self,s:&Spot,target:V)->bool{
        if s.role==Role::Cashier{
            // A window serves whoever stands in front of it, half turned as well. It is the window that counts: the teller
            // shifts on his feet, and with every step of his the cashier's page used to close (seen live on 21 Dec 2026).
            let r=gap(self.p,s.p).max(1e-4).sqrt();
            let ahead=self.f[0]*(s.p[0]-self.p[0])+self.f[1]*(s.p[1]-self.p[1]);
            return self.can_talk && gap(self.p,s.at)<=square(1.05) && self.p[0]<=104.30 && (self.p[1]-s.at[1]).abs()<=0.88
                && (self.p[2]-s.p[2]).abs()<=0.55 && gap(target,s.p)<=square(0.82) && ahead>0.25*r
        }
        let d=gap(self.p,target);
        if !self.can_talk || !(0.28..=square(if s.dedicated {4.15}else{3.05})).contains(&d)
            || (self.p[2]-target[2]).abs()>0.63 || (self.p[2]-s.p[2]).abs()>0.55
            || gap(target,s.p)>square(0.82) {return false}
        if (s.dedicated||s.role==Role::Desk)&&gap(self.p,s.at)>square(1.22){return false}
        let facing=self.f[0]*(target[0]-self.p[0])+self.f[1]*(target[1]-self.p[1]);
        facing>0. && square(facing)>0.56*d
    }
}
#[derive(Debug,Copy,Clone,PartialEq,Eq)]
enum Cmd{None,Talk,Next}
fn button(vk:u32,bits:u16,l:u8,r:u8)->Cmd {
    match vk{
        0x45|0x27=>Cmd::Talk,0x25=>Cmd::Next,
        0xce if bits==8 && l<=30 && r<=30=>Cmd::Talk,
        0xcd if bits==4 && l<=30 && r<=30=>Cmd::Next,
        _=>Cmd::None
    }
}
#[test]fn controller(){
    assert_eq!(button(0xce,8,0,0),Cmd::Talk);
    assert_eq!(button(0xcd,4,0,0),Cmd::Next);
    for b in [0,4,9,0x208,0x108,0x1008]{assert_eq!(button(0xce,b,0,0),Cmd::None)}
    assert_eq!(button(0xce,8,0,100),Cmd::None);
    assert_eq!(button(0x45,0,0,0),Cmd::Talk);
    assert_eq!(button(0x55,0,0,0),Cmd::None);
}
#[test]fn spot_world_roundtrip(){
    for s in SPOTS{
        let mut a=world(s.p);a[2]+=1.045;
        assert!(gap(local(a),s.p)<1e-6);
        assert!(s.models[0]>u32::MAX as u64);
        assert!(s.yaw.abs()<=3.142);
        assert!(s.action!=0);
        assert!(!s.id.to_bytes().is_empty())
    }
}
#[derive(Debug,Copy,Clone,PartialEq,Eq)]
struct Offer{who:Id,npc:Id,i:usize,mode:u8}
#[derive(Debug,Copy,Clone)]
struct Bar{title:Text,line:Text,keys:Text,metres:Option<u32>}
trait World{
    // No built-in funds. The live host stays unavailable until a persistent
    // player identity and a verified cash receipt provider are connected.
    // Presentation only. The exchange is already committed. A refused or
    // dropped animation cannot trigger a second payment.
    fn chip_handoff(&mut self,_npc:Id,_post:Text,_receipt:chips::View,_mix:tray::Pack){}
    fn statement(&self,_actor:Id)->economy::Statement{economy::Statement::default()}
    fn deposit(&mut self,_actor:Id,_v:chips::View,_before:u64)->Result<chips::View,chips::Error>{Err(chips::Error::Unavailable)}
    fn ticket_quote(&self,_who:Id)->Option<(u64,u64)>{None}
    fn ticket_pay(&mut self,_who:Id,_at:&[u8],_quote:(u64,u64))->Result<u64,chips::Error>{Err(chips::Error::Unavailable)}
    fn chip_view(&self,_actor:Id)->Result<chips::View,chips::Error>{Err(chips::Error::Unavailable)}
    fn chip_exchange(&mut self,_actor:Id,_view:chips::View,_op:chips::Exchange)->Result<chips::View,chips::Error>{Err(chips::Error::Unavailable)}
    // Some(null) is a verified vacancy. None means the query did not complete.
    fn occupant(&self,s:&Spot)->Option<Id>;
    /// One of the people the house made itself: two of ours may stand closer to each other than a stranger may stand to one of them.
    fn ours(&self,_id:Id)->bool{false}
    /// He gets up from his chair; then he is sent to a place (site metres), true once he is on his way.
    fn rise(&mut self,_id:Id){}
    fn leaves(&mut self,_id:Id,_to:V,_ms:u32)->bool{true}
    fn spawn(&mut self,s:&Spot)->Option<Id>;
    /// A standing post. The game adapter asks for the actor at its floor mark (post_spawn_z);
    /// a world without the SDK's one metre lift can keep its plain spawn.
    fn spawn_at_post(&mut self,s:&Spot)->Option<Id>{self.spawn(s)}
    /// The game just refused somebody: it has no room for more people for now. Asking on would hold up everything else for
    /// seven seconds each time (seen live on 21 Dec 2026: no table answered in between).
    fn crowded(&self,_t:u32)->bool{false}
    /// Asks for the person of this place; true when he can be had without waiting.
    fn bring(&mut self,_s:&Spot,_post:bool)->bool{true}
    /// He will be asked for soon: his model may be fetched, and he may be made, unseen.
    fn prepare(&mut self,_s:&Spot){}
    /// The same for one who will sit: he is made where the seated are made.
    fn prepare_seat(&mut self,_s:&Spot){}
    fn exists(&self,id:Id)->Option<bool>;
    fn matches(&self,id:Id,model:u64)->bool;
    fn feet(&self,id:Id)->Option<V>;
    fn calm(&self,id:Id,p:Id)->bool;
    fn seated_calm(&self,id:Id,p:Id)->bool{self.calm(id,p)}
    fn guest_head(&self,_id:Id)->Option<f32>{None}
    fn alternate_pose(&mut self,id:Id,s:&Spot)->bool;
    fn recover_pose(&mut self,id:Id,s:&Spot,p:Player)->bool{
        if !id.valid() || id==p.who || self.exists(id)!=Some(true) || !self.matches(id,s.models[0]) ||
            gap(p.p,s.p)<square(3.) || self.visible(id) || self.animating(id,s) ||
            !self.calm(id,p.who) || !self.occupant(s).is_some_and(|q|q==id||!q.valid()) {return false}
        let Some(q)=self.feet(id) else{return false};
        if gap(q,s.p)>square(0.24) || (s.p[2]-q[2]).abs()>0.27 || !self.settled(id,s){return false}
        if !self.alternate_pose(id,s){return false}
        self.log(s,c"alternate pose requested");
        true
    }
    fn stalled(&self,_id:Id,_s:&Spot){}
    fn visible(&self,id:Id)->bool;
    fn in_view(&self,id:Id)->bool{!self.offscreen(id)}
    fn looking(&self,_id:Id,_p:Player)->bool{false}
    fn offscreen(&self,id:Id)->bool;
    /// He is on his chair and still unseen: his own way of sitting is put on him. True once he may be shown.
    fn settles(&mut self,_id:Id,_s:&Spot,_t:u32)->bool{true}
    fn show(&mut self,id:Id);
    fn settled(&self,_:Id,_:&Spot)->bool{true}
    fn remove(&mut self,id:Id);
    /// Whether people can be sent anywhere yet (they are told their way from a thing that has to be there first).
    fn can_walk(&mut self)->bool{true}
    fn walk(&mut self,id:Id,point:V,yaw:f32,duration:u32)->bool;
    fn idle(&mut self,id:Id,s:&Spot);
    /// On: upright and still, a step closer to the rail. Off: back to the post and its own idle ways.
    fn stand(&mut self,_id:Id,_s:&Spot,_on:bool){}
    fn animating(&self,id:Id,s:&Spot)->bool;
    fn face(&mut self,id:Id,p:Player);
    fn turn_to(&mut self,id:Id,point:V);
    fn turn_back(&mut self,id:Id,s:&Spot);
    fn log(&mut self,s:&Spot,msg:Text);
}
#[derive(Clone,Copy,Default)]
struct Slot{
    id:Id, own:bool, vacant:Option<u32>,failed:bool,created:u32,
    night:bool,seen:bool,greeted:bool,reveal:u8,standby:bool,
    // Separate presence flags keep all 32 timer bits across a game clock wrap.
    idle_at:u32,reply_at:u32,idling:bool,replying:bool,confirmed:bool,retries:u8,observed_face:bool,
}
impl Slot{
    fn usable(self,w:&impl World,s:&Spot,p:Player)->bool{
        let models=if self.night{s.cast(23)}else{s.models};
        self.id.valid() && self.id!=p.who && w.exists(self.id)==Some(true)
            && (w.matches(self.id,models[0])||(!self.own && w.matches(self.id,models[1])))
    }
    fn farewell(&mut self,w:&mut impl World,s:&Spot,p:Player){
        if !self.own{*self=Self::default();return}
        // Never delete a borrowed actor, a recycled handle or the player.
        if !self.usable(w,s,p){return}
        let deck=s.id.to_bytes().first()==Some(&b'X');
        // From inside the casino nobody sees the pool, whatever the game says about who is in the picture. Until 23 Dec 2026 the
        // people out there kept their places as long as he looked their way, and the casino stayed half empty.
        let walled=deck && hall(p.p) && s.p[2]<6.4;
        if deck && ((!walled && !w.offscreen(self.id))||!w.calm(self.id,p.who)){return}
        // The game can report an actor in the camera frustum through solid
        // stone. Check both actual position and post before freeing that place.
        let concealed=!walled && !w.offscreen(self.id);
        if concealed {
            if !separated(p.p,s.p) || !w.calm(self.id,p.who) {return}
            let Some(q)=w.feet(self.id) else{return};
            if gap(q,s.p)>square(0.88) || (q[2]-s.p[2]).abs()>0.65 || !separated(p.p,q){return}
        }
        w.remove(self.id);
        if w.exists(self.id)==Some(false){
            *self=Self::default();
            if concealed{w.log(s,c"released behind wall")}
            w.log(s,c"departed");
        }
    }
    fn update(&mut self,w:&mut impl World,s:&Spot,p:Player,h:u32,t:u32,allow:bool){
        self.visit(w,s,p,h,t,allow,true)
    }
    fn visit(&mut self,w:&mut impl World,s:&Spot,p:Player,h:u32,t:u32,allow:bool,may_spawn:bool){
        self.visit_with_clearance(w,s,p,h,t,allow,may_spawn,1.80)
    }
    fn visit_with_clearance(&mut self,w:&mut impl World,s:&Spot,p:Player,h:u32,t:u32,allow:bool,may_spawn:bool,clearance:f32){
        if self.failed{return} // An indeterminate asynchronous spawn must not be repeated.
        if self.id.valid() && w.exists(self.id)==Some(false){w.log(s,c"actor absent");*self=Self::default();}
        let night=if self.id.valid(){self.night}else{s.cast(h)!=s.models};
        let current=Spot{models:if night{s.cast(23)}else{s.models},..*s};
        let s=&current;
        let active=on_duty(s,h);
        // An upstairs visit should never strand a floor's entire allocation downstairs.
        // Keep both stair flights covered. Suppress backfill behind solid walls.
        if !active || !p.populate(s,self.id.valid()) {
            self.vacant=None;
            if self.id.valid(){self.farewell(w,s,p)}
            return
        }
        if self.id.valid(){
            if !self.usable(w,s,p){return}
            let Some(q)=w.feet(self.id) else{return};
            if gap(q,s.p)>square(0.88)||(q[2]-s.p[2]).abs()>0.65{
                if self.own && self.reveal>0{self.reveal=4}
                if !self.own || t.wrapping_sub(self.created)>2200{self.farewell(w,s,p)}
                return
            }
            if self.own && self.reveal>0 {
                let age=t.wrapping_sub(self.created);
                if !w.settled(self.id,s) || !ready_to_reveal(s,q,true,false){
                    self.reveal=4;
                    if age>6600 && w.offscreen(self.id){self.farewell(w,s,p)}
                    return
                }
                if self.reveal==4 {self.reveal=3;return}
                if age<STEP{return}
            }
            let shown=w.visible(self.id);
            if shown && self.reveal>0{
                self.reveal=0;w.log(s,c"standing at post")
            }
            if !self.seen && shown && w.in_view(self.id){
                w.log(s,c"on screen at post"); self.seen=true;
            }
            if !self.own{return}
            if !shown{
                // A batch can take longer than the old 2.4 s deadline. The first
                // visit after spawn must still be able to display a settled actor.
                // Never take over visibility again once seen, or for borrowed IDs.
                if self.reveal>0 && t.wrapping_sub(self.created)<15_000 && p.populate(s,false) {
                    if population::sudden(w,self.id,p,s){
                        if population::too_near(p,s){w.remove(self.id);*self=Self::default();return}
                        self.created=t.wrapping_sub(STEP);return
                    }
                    self.reveal-=1;
                    w.show(self.id);
                    if w.visible(self.id){self.reveal=0;w.log(s,c"standing at post")}
                }
                else{self.farewell(w,s,p)}
                return
            }
            if !w.calm(self.id,p.who){return}
            // The district may populate a scheduled position after streaming catches up.
            if !s.dedicated {
                if let Some(other)=w.occupant(s){
                    if other.valid() && other!=self.id && other!=p.who && !w.ours(other){
                        self.farewell(w,s,p);return
                    }
                }
            }
            if self.replying{
                let elapsed=t.wrapping_sub(self.reply_at);
                if !self.observed_face && companion(s.id).is_none() && (400..3900).contains(&elapsed) && w.looking(self.id,p){
                    self.observed_face=true;w.log(s,c"observed facing guest")
                }
                if elapsed<4800{return}
                self.replying=false;self.idling=false;self.retries=0;
                self.created=t;
                // A teller never turned away from his window; turning him back would only take his hands off the counter.
                if s.role!=Role::Cashier{w.turn_back(self.id,s)}
                return
            }
            if t.wrapping_sub(self.created)<1200{return}
            // A single welcome on approach. Leave any district actor's own tasks intact.
            let passing=matches!(s.id.to_bytes(),b"B01"|b"B09"|b"B16"|b"B25"|b"B32"|b"B39");
            let welcome=passing || (s.id.to_bytes().first()==Some(&b'X') && s.action==0x240964F6) || matches!(s.role,Role::Bell|Role::Floor|Role::Host|Role::Dealer) || s.bar() || s.social();
            let distance=if s.dedicated {3.85}else if s.id.to_bytes().first()==Some(&b'X') {1.95}else if passing {1.85}else if s.social(){1.95}else{2.9};
            if !self.greeted && self.confirmed && welcome
               && (!s.social() || gap(p.p,s.at)<=square(0.95))
               && gap(q,p.p)<square(distance) && p.interested(s,q) && w.in_view(self.id){
                w.face(self.id,p);self.replying=true;self.reply_at=t;self.greeted=true;self.confirmed=false;
                self.observed_face=false;w.log(s,c"welcome on approach");return
            }
            let work=s.shift(false);
            let waiting=s.shift(true);
            let regular=w.animating(self.id,&work);
            let waiting_now=!regular && self.standby && w.animating(self.id,&waiting);
            if regular || waiting_now || (s.bar() && w.animating(self.id,s)){
                if !self.confirmed {
                    if s.bar(){
                        w.log(s,if waiting_now {c"observed standby"} else if !regular{c"observed glass"}
                           else{match s.role{Role::TablesBar=>c"observed notebook",Role::SlotsBar=>c"observed tablet",_=>c"observed bar cleaning"}});
                    }
                    w.log(s,c"observed activity");self.confirmed=true
                }
                self.standby=waiting_now;
                self.idling=true;self.idle_at=t;self.retries=0;return
            }
            if self.retries<2 && (!self.idling||t.wrapping_sub(self.idle_at)>14000){
                if s.bar() && self.retries==1{self.standby=true}
                w.idle(self.id,if self.standby{&waiting}else{&work});
                self.idle_at=t;self.idling=true;self.retries+=1;self.confirmed=false;
            }
            return
        }
        if !p.populate(s,false){self.vacant=None;return}
        let Some(other)=w.occupant(s) else{self.vacant=None;return};
        if other.valid(){
            self.vacant=None;
            if !s.dedicated && other!=p.who && s.models.iter().any(|&m|w.matches(other,m))
                && w.feet(other).is_some_and(|a|gap(a,s.p)<square(0.68)&&(s.p[2]-a[2]).abs()<0.53)
                && w.animating(other,s){
                self.id=other;self.night=night;w.log(s,c"observed scheduled resident");
            }
            return
        }
        if !allow || gap(p.p,s.p)<square(clearance){self.vacant=None;return}
        let first=*self.vacant.get_or_insert(t);
        if !may_spawn || w.crowded(t) || t.wrapping_sub(first)<s.grace(){return}
        if !w.bring(s,true){return}
        // Two independent vacancy reads.
        self.vacant=None;
        if w.occupant(s)!=Some(Id::default()){return}
        let Some(id)=w.spawn_at_post(s) else{self.failed=true;w.log(s,c"spawn declined, no retry");return};
        if !id.valid() || id==p.who || !w.matches(id,s.models[0]){
            self.failed=true;w.log(s,c"unverified identity, no retry");return
        }
        self.own=true;self.id=id;self.created=t;self.night=night;self.reveal=3;
        if !w.settled(id,s) || !w.feet(id).is_some_and(|q|ready_to_reveal(s,q,true,false)){
            self.reveal=4;
        }
        w.log(s,c"checking floor before display");
    }
}
type Roster=[Slot;SPOTS.len()];
#[cfg(test)] type Room=Floor<Box<Roster>>;
#[cfg(not(test))] type Room<'a>=Floor<&'a mut Roster>;
struct Floor<T>{
    window:Box<cashier::Window>,
    slots:T,cursor:usize,last:Option<u32>,owner:Id,offer:Option<Offer>,
    lines:talk::Lines,guide:route::Route,settling:Option<u8>,last_spawn:Option<u32>,
    /// He deals at the upstairs roulette right now: his post leaves him alone.
    lent:Option<Id>,
}
// Stored outside the script stack. Keep both storage and the settling index bounded.
const _:()=assert!(core::mem::size_of::<Roster>()<=8192 && SPOTS.len()<=u8::MAX as usize);
const _:()=assert!(core::mem::size_of::<Floor<&mut Roster>>()<=384);
#[cfg(test)]
impl Default for Room{
    #[inline(never)]
    fn default()->Self{Self::with_slots(Box::new([Slot::default();SPOTS.len()]))}
}
impl<T> Floor<T>{
    fn with_slots(slots:T)->Self{Self{window:Box::default(),slots,cursor:0,last:None,owner:Id::default(),
        offer:None,lines:talk::Lines::default(),guide:route::Route::default(),settling:None,last_spawn:None,lent:None}}
}
impl<T:core::ops::DerefMut<Target=Roster>> Floor<T>{
    /// The man at the upstairs roulette, when he is at his post and nobody is after him.
    fn croupier(&self,w:&impl World,p:Player)->Option<(Id,&'static Spot)>{
        let i=SPOTS.iter().position(|s|s.id==c"HL04")?;let (k,s)=(&self.slots[i],&SPOTS[i]);
        (k.own&&k.reveal==0&&k.usable(w,s,p)&&w.visible(k.id)&&w.calm(k.id,p.who)).then_some((k.id,s))
    }
    /// Somebody of the house's own guests stands here, at a table without chairs.
    fn stands(&self,at:V)->bool{
        SPOTS.iter().zip(self.slots.iter()).any(|(s,k)|k.own&&k.id.valid()&&k.reveal==0&&gap(s.p,at)<square(0.55)&&(s.p[2]-at[2]).abs()<0.5)
    }
    fn reset(&mut self){*self.window=cashier::Window::default();self.offer=None;self.lines=talk::Lines::default();self.guide.cancel()}
    fn person(&self,w:&impl World,p:Player,h:u32)->Option<(usize,Id)>{
        self.find_person(w,p,h,true)
    }
    fn find_person(&self,w:&impl World,p:Player,h:u32,check_view:bool)->Option<(usize,Id)>{
        let mut best=None;let mut nearest=20.;let mut staff=false;
        for (i,s) in SPOTS.iter().enumerate(){
            let k=self.slots[i];
            if s.role==Role::Ambient || !k.id.valid()||!on_duty(s,h)||gap(s.p,p.p)>25. ||!p.close(s)|| !k.usable(w,s,p){continue}
            let Some(q)=w.feet(k.id) else{continue};
            if !p.interested(s,q)||!w.visible(k.id)||(check_view&&s.role!=Role::Cashier&&!w.in_view(k.id))||!w.calm(k.id,p.who){continue}
            // Keep the new conversations on the tested public side of each bank.
            if s.social() && gap(p.p,s.at)>square(0.95){continue}
            if !k.own && !w.animating(k.id,s){continue}
            let d=gap(q,p.p);
            if s.staff()&&!staff || s.staff()==staff && d<nearest{
                staff=s.staff();nearest=d;best=Some((i,k.id))
            }
        }
        best
    }
    #[cfg(test)]
    fn next(&mut self,w:&mut impl World,p:Player,h:u32,t:u32){self.advance(w,p,h,t,0)}
    fn advance(&mut self,w:&mut impl World,p:Player,h:u32,t:u32,reserved:usize){
        if self.owner!=p.who{self.reset();self.owner=p.who}
        if self.last.is_some_and(|a|t.wrapping_sub(a)<STEP){return}
        self.last=Some(t);
        // Check the newest arrival before the next streaming call can yield.
        // This pass can only validate an existing actor. Regular rotation still
        // visits every position and still issues at most one spawn per step.
        if let Some(i)=self.settling.take().map(usize::from) {
            let a=&mut self.slots[i];
            if a.own && a.id.valid() && a.reveal>0 {
                a.update(w,&SPOTS[i],p,h,t,false);
            }
        }
        let behind=if (13.0..75.0).contains(&p.p[0])&&(p.p[2]-7.03).abs()<0.65{self.slots.iter().zip(SPOTS.iter()).filter(|(k,s)|k.own&&population::entrance(s.p)).count()}else{0};
        HEADROOM.store(behind.min(ON_THE_WAY_IN),std::sync::atomic::Ordering::Relaxed);population::COMING.store(p.heading_in(true),std::sync::atomic::Ordering::Relaxed);
        let occupied=reserved+self.slots.iter().filter(|a|a.own).count();
        let guest_limit=self.limit();
        // Keep the nearest floor from being crowded out by old offscreen posts.
        // Only recycle a distant, settled actor with a confirmed clear camera.
        let pressure=occupied>=guest_limit && self.slots.iter().zip(SPOTS.iter()).any(|(k,s)|
            !k.id.valid() && !k.failed && on_duty(s,h) && p.close(s) && p.populate(s,false)
            && gap(s.p,p.p)<square(13.) && gap(s.p,p.p)>square(1.8));
        let mut turns=0;
        for _ in 0..SPOTS.len(){
            let i=self.cursor;self.cursor=(i+1)%SPOTS.len();
            let s=&SPOTS[i];
            let a=&mut self.slots[i];
            if a.id.valid()&&self.lent==Some(a.id){continue}
            if !a.id.valid() && (!on_duty(s,h) || !p.populate(s,false)){a.vacant=None;continue}
            if pressure && a.own && !s.staff() && !a.replying && a.reveal==0 &&
                gap(s.p,p.p)>square(23.) && a.usable(w,s,p) && w.offscreen(a.id) && w.calm(a.id,p.who) {
                a.farewell(w,s,p);
            }else{
                // A scheduled resident can still be recognized when the local pool is full.
                let admit=occupied<cap() && (s.staff() || occupied<guest_limit) &&
                    (!pressure || s.staff() || gap(s.p,p.p)<=square(23.));
                a.visit(w,s,p,h,t,admit,false);
                self.mingle(w,p,h,t,i);
            }
            turns+=1;
            if turns>=3+usize::from(occupied+12<cap()) || occupied>=cap() {break}
        }
        let coming=p.heading_in(false);
        if p.p[0]>if coming{13.}else{26.} && (6.85..12.7).contains(&p.p[2]) && occupied<cap() {
            if let Some((i,s))=SPOTS.iter().enumerate().filter(|(i,s)|{
                let k=&self.slots[*i];
                !k.failed&&!k.id.valid()&&k.vacant.is_none()&&interior(s)&&(p.p[2]-s.p[2]).abs()<=0.65&&on_duty(s,h)&&p.populate(s,false)
                 && (s.staff()||occupied<guest_limit)&&gap(s.p,p.p)>square(3.2)&&gap(s.p,p.p)<square(if coming{66.}else{42.})
                 && ((s.p[0]-p.p[0])*p.f[0]+(s.p[1]-p.p[1])*p.f[1])>3.
            }).min_by(|(_,a),(_,b)|gap(a.p,p.p).total_cmp(&gap(b.p,p.p))){
                self.slots[i].visit(w,s,p,h,t,true,false)
            }
        }
        self.fill(w,p,h,t,occupied,pressure);
    }
    fn frame(&mut self,w:&mut impl World,p:Player,h:u32,t:u32,cmd:Cmd)->Option<Bar>{
        let prev=self.offer.take();
        if prev.is_none() || self.guide.active() || p.who!=self.owner || !p.can_talk {
            *self.window=cashier::Window::default();
        }
        if p.who!=self.owner||!p.can_talk{self.lines=talk::Lines::default();return None}
        if self.guide.active(){
            let offer=Offer{who:p.who,npc:Id::default(),i:SPOTS.len(),mode:3};
            if prev==Some(offer)&&cmd==Cmd::Talk{self.guide.cancel();return None}
            if let Some((line,m))=self.guide.guide(p.p,p.f){
                self.offer=Some(offer);
                return Some(Bar{title:c"LEGENDARY    /    GUEST DIRECTIONS",line,keys:c"D-pad right  /  E    End directions",metres:Some(m)})
            }
            return None
        }
        // An open cashier's page stays with its window until the guest walks away from it.
        let open=prev.filter(|o|o.mode==4&&o.i<SPOTS.len()&&SPOTS[o.i].role==Role::Cashier&&self.window.active()
            &&self.slots[o.i].own&&self.slots[o.i].id==o.npc&&w.exists(o.npc)==Some(true)&&w.visible(o.npc)&&gap(p.p,SPOTS[o.i].at)<square(1.55)
            &&(p.p[2]-SPOTS[o.i].p[2]).abs()<=0.55&&p.p[0]<=104.40
            &&p.f[0]*(SPOTS[o.i].p[0]-p.p[0])+p.f[1]*(SPOTS[o.i].p[1]-p.p[1])>-0.2).map(|o|(o.i,o.npc));
        let Some((i,id))=open.or_else(||self.person(w,p,h)) else{
            // Preserve the selected line across a camera dropout only while
            // still facing the same eligible person. No text or input here.
            // The first visible frame must also renew the offer before input.
            if self.lines.mode==0 || t.wrapping_sub(self.lines.since)>12000 ||
                self.find_person(w,p,h,false)!=Some((self.lines.index,self.lines.npc)){
                self.lines=talk::Lines::default()
            }
            return None
        };
        let s=&SPOTS[i];let k=&mut self.slots[i];
        if s.role==Role::Dealer && k.own {
            let buy=Offer{who:p.who,npc:id,i,mode:4};
            let choice=Offer{mode:1,..buy};
            let entering=prev==Some(choice) && cmd==Cmd::Talk && self.lines.buy_choice(i,id,t);
            let active=prev==Some(buy) && self.window.active();
            if entering || active {
                if gap(p.p,s.at)>square(0.78) {
                    self.reset();
                    return Some(Bar{title:c"HIGH LIMIT    /    BUY-IN",line:c"Stand at the player rail to buy in.",keys:c"Approach the dealer",metres:None})
                }
                if entering{*self.window=cashier::Window::default();}
                self.lines=talk::Lines::default();
                self.offer=Some(buy);
                return Some(self.window.visit(w,p,s,id,cmd,t))
            }
        }
        if s.role==Role::Cashier {
            // Bind every selection to the same visible owned teller, player
            // and counter. Reacquiring focus never counts as a confirmation.
            if !k.own {self.reset();return None}
            self.lines=talk::Lines::default();
            let offer=Offer{who:p.who,npc:id,i,mode:4};
            let input=if prev==Some(offer){cmd}else{
                *self.window=cashier::Window::default();w.log(s,c"cashier available");Cmd::None
            };
            self.offer=Some(offer);
            if input==Cmd::Talk{k.replying=true;k.observed_face=false;k.reply_at=t;k.greeted=true;}
            return Some(self.window.visit(w,p,s,id,input,t))
        }
        *self.window=cashier::Window::default();
        let mut offer=Offer{who:p.who,npc:id,i,mode:0};
        if self.lines.npc!=id || self.lines.index!=i || t.wrapping_sub(self.lines.since)>12000{
            self.lines=talk::Lines::default()
        }
        offer.mode=self.lines.mode;
        if prev.is_none_or(|k|k.npc!=id||k.i!=i){w.log(s,c"talk offered")}
        let c=if prev==Some(offer){cmd}else{Cmd::None};
        if c==Cmd::Talk && self.lines.mode==0{
            if k.own{
                if !k.replying||t.wrapping_sub(k.reply_at)>2200{w.face(id,p);k.reply_at=t;k.replying=true;k.confirmed=false;k.observed_face=false;w.log(s,c"requested face guest")}
                k.greeted=true
            }
            w.log(s,c"guest interaction");
        }
        if c==Cmd::Talk && self.lines.mode==1{w.log(s,c"selected conversation option")}
        let mut b=self.lines.draw(i,s,id,t,h,c,&mut self.guide,p,k.own);
        if self.lines.mode==0 && k.replying && k.observed_face && t.wrapping_sub(k.reply_at)<4700 {
            b.line=talk::greeting(s.role,h);
        }
        if c==Cmd::Next && self.lines.mode==1{w.log(s,c"cycled option")}
        if self.guide.active(){w.log(s,c"directions started");self.lines=talk::Lines::default();}
        else if c==Cmd::Talk && self.lines.mode==2{w.log(s,b.line)}
        offer.mode=self.lines.mode;self.offer=Some(offer);
        Some(b)
    }
}

fn interior(s:&Spot)->bool{
 (s.p[2]-7.03).abs()<0.28 || (s.p[2]-12.03).abs()<0.28
}
fn raised_seat(s:&Spot)->Option<V>{
 let m=motions::MARKS.iter().find(|m|m.foot==s.p && m.action()==s.action)?;
 if !(0.4..=0.8).contains(&m.cushion){return None}
 let mut v=world(m.foot);v[2]+=m.cushion;Some(v)
}
fn guest_spawn_z(s:&Spot)->f32{
    let standing_origin=s.p[2]+1.045;
    if raised_seat(s).is_some() || leisure::mattress(s){standing_origin-1.0}else{standing_origin}
}
// Fix 02 (21 Dec 2026). spawnPed puts a new actor's origin one metre above the height it is
// given: all 620 standing arrivals of the 41Q Drive session of 21 Dec logged "initial dz 1.00",
// the corrected beds 0.00. An actor that starts a metre up has to drop onto its post, and the
// game only lets it drop when the player is close. Until then it hung hidden in the air, was
// removed after 2.2 s and created again (470 of 595 departures that night were never shown),
// and it came down in front of the player when he walked up. A post actor is therefore asked
// for at its own floor mark, the same correction the chairs and beds already have.
const SDK_LIFT:f32=1.0;
fn post_spawn_z(s:&Spot)->f32{s.p[2]+1.045-SDK_LIFT}
/// Where the SDK puts the feet of an actor asked for at height z (site frame).
#[cfg(test)]
fn sdk_feet_z(z:f32)->f32{z+SDK_LIFT-1.045}
fn chair_wait(action:u64)->Option<u64>{
 match action{0x1A751DE6=>Some(0xE82C6C29),0x3E5C6B0D=>Some(0xA8D07DD7),_=>None}
}
fn on_cushion(s:&Spot,feet:V,head:Option<f32>)->bool{
 let Some(seat)=raised_seat(s) else{return false};
 let Some(height)=head else{return false};
 let root=feet[2]+1.045;
 (root-seat[2]).abs()<0.16 && (0.42..=0.92).contains(&(height-seat[2])) &&
 gap(s.p,feet)<square(0.37)
}
fn ready_to_reveal(s:&Spot,q:V,loaded:bool,falling:bool)->bool{
 loaded && !falling && gap(q,s.p)<square(0.60) && (q[2]-s.p[2]).abs()<0.255
}

#[test]
fn arrival_visibility_needs_collision_and_floor(){
 let s=SPOTS.iter().find(|a|a.id==c"C02").unwrap();
 let mut q=s.p;
 assert!(ready_to_reveal(s,q,true,false));
 assert!(!ready_to_reveal(s,q,false,false));
 assert!(!ready_to_reveal(s,q,true,true));
 q[2]+=0.42;assert!(!ready_to_reveal(s,q,true,false));
 q[2]+=0.63;assert!(!ready_to_reveal(s,q,true,false));
 let mut p=Player{p:[67.,14.,7.03],f:[1.,0.],who:Id(2,7),can_talk:true};
 assert!(p.populate(s,false)&&!p.close(s));
 p.f=[-1.,0.];assert!(p.populate(s,true)&&!p.close(s));
 p.p=[59.,-2.4,7.03];
 let above=Spot{p:[69.,-1.,12.03],..*s};
 assert!(p.populate(&above,false)&&!p.close(&above));
}

mod motions;mod sitdown;
mod actions03;

#[cfg(test)]mod player_harness;

mod catalog;
#[cfg(test)]mod collection_tests;

#[cfg(test)]
#[test]
fn station53_activate(){
    let path=std::env::var("SLOT_DATA").expect("Set SLOT_DATA to the folder with the 22 supplied .pix files");
    let mut h=sim::SimHost::new(500,77).cues(include_str!("../data/all-cues.txt"));
    let mut f=catalog::load(&mut h,std::path::Path::new(&path)).unwrap();
    let mut rng=engine::Rng::new(48934);
    for i in 0..211 {
        f.activate_title(i).unwrap();
        assert_eq!(f.stations[i].game,f.game.id);
        if f.stations[i].id=="00V1"{assert_eq!(f.game.denom_cents[0],2500);}
        if i>=192 || f.game.id=="champagne-tower" {
            assert_eq!(f.game.rows,3);
            for _ in 0..100 {assert!(f.game.spin(1,&mut rng,false).bet>0);}
        }
    }
}
#[cfg(test)]
#[test]
fn station53_load(){
    let a=bank::stations().unwrap();
    assert_eq!(a.len(),211);
    for s in &a[192..] {
        assert!(s.id.starts_with("00"));
        let floor=if s.id.starts_with("00P"){26.787}else{7.03};
        assert!(s.screen[2]-floor>0.97&&s.screen[2]-floor<1.97,"{} {:?}",s.id,s.screen);
        assert!((s.seat[2]-floor).abs()<0.01);
    }
}

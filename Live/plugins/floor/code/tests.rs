//! In-memory actor registry and real Room/Slot/Lines state machines.
//! None of these checks load ViceHook, delegate input or start the game.
use super::*;
use std::cell::Cell;
include!("hotel_tests.rs");
include!("players_tests.rs");
include!("shore_tests.rs");
include!("swim_tests.rs");
include!("leisure_tests.rs");
include!("night_tests.rs");
include!("arrival_tests.rs");
include!("ground41g.rs");
include!("visits41g.rs");
include!("salon_tests.rs");
include!("fix02_tests.rs");

#[test]
fn crossing_closed_rooms_allows_a_fresh_crowd_without_a_camera_turn(){
    let mut r=Room::default();
    let mut w=Mock::default();
    let mut t=0u32;
    let active=|r:&Room|r.slots.iter().filter(|a|a.own).count();
    for (p,required) in [([4.60,14.,7.03],c"R01"),(SPOTS[2].at,c"HL03"),
        // The poker landing is inside G15's personal space, leaving
        // the other poker spectator (G14) as the relevant arrival.
        ([88.62,22.26,12.03],c"U06"),([96.6425,18.919,7.03],c"G14")]{
        let visitor=Player{p,..approach(2)};
        for _ in 0..350 {
            r.next(&mut w,visitor,20,t);t+=100;
            assert!(active(&r)<=MAX)
        }
        let here:Vec<_>=SPOTS.iter().zip(r.slots.iter()).filter_map(|(s,k)|k.own.then_some(s.id)).collect();
        assert!(here.contains(&required),"{required:?} missing {here:?}");
        assert!(SPOTS.iter().zip(r.slots.iter()).all(|(s,k)| !k.own || !separated(p,s.p)));
    }
    let floor=SPOTS.iter().zip(r.slots.iter()).filter(|(s,k)|k.own && s.p[2]<8. && s.p[0]>70.).count();
    assert!(floor>=6,"only {floor} local guests");
    assert!(w.logs.contains(&c"released behind wall"))
}
#[test]
fn salon_cannot_take_sky_places_through_a_wall(){
    let i=SPOTS.iter().position(|s|s.id==c"H09").unwrap();
    let s=&SPOTS[i];
    let mut w=Mock::default();
    let sky=Player{p:[84.19,19.05,12.03],..approach(7)};
    assert!(gap(s.p,sky.p)<square(24.));
    assert!(!sky.close(s));
    assert!(separated(sky.p,s.p)&&separated(s.p,sky.p));
    let mut a=Slot::default();
    for tick in [0,6000,12000]{a.update(&mut w,s,sky,20,tick,true)}
    assert_eq!(w.attempts,0);
    let id=w.add(s,true);
    a.id=id;a.own=true;w.edit(id).visible=true;
    a.update(&mut w,s,sky,20,13000,true);
    assert_eq!(w.count("remove"),1);
    assert!(w.logs.contains(&c"released behind wall"));
    assert!(!a.id.valid())
}
#[test]
fn open_views_and_landings_are_preserved(){
    let sky=[86.78,24.1,12.03];
    let pit=[71.21,2.69,7.03];
    let poker=[96.64,18.92,7.03];
    let hall=[66.25,0.2,12.03];
    let table=[80.25,-2.9,12.03];
    for (a,b) in [(sky,pit),(sky,poker),(hall,pit),(hall,poker),(table,sky.map(|x|x+500.)),
        ([67.,-1.,7.03],table),([80.,7.,7.03],table)]{
        assert!(!separated(a,b))
    }
    assert!(separated(table,poker)&&separated(poker,table));
    assert!(separated(poker,SPOTS[2].p));
    assert!(separated(poker,sky));
    assert!(!separated(poker,[86.78,19.,12.03]));
    assert!(!separated([96.64,17.,7.03],sky));
    assert!(!separated([96.64,18.92,10.],sky));
}
#[test]
fn release_requires_the_actual_calm_matching_actor_in_the_case(){
    let (mut w,mut r,mut p,id)=staffed(1,true);
    p.p=[96.64,18.92,7.03];
    let a=&mut r.slots[1];let s=&SPOTS[1];
    w.edit(id).calm=false;a.farewell(&mut w,s,p);
    w.edit(id).calm=true;w.edit(id).p[1]+=1.;a.farewell(&mut w,s,p);
    w.edit(id).p=s.p;w.edit(id).alive=None;a.farewell(&mut w,s,p);
    w.edit(id).alive=Some(true);w.edit(id).model=1;a.farewell(&mut w,s,p);
    assert_eq!(w.count("remove"),0);
    w.edit(id).model=s.models[0];a.farewell(&mut w,s,p);
    assert_eq!(w.count("remove"),1);
    let (mut w,mut r,_,_)=staffed(R07,false);
    r.slots[R07].farewell(&mut w,&SPOTS[R07],approach(1));
    assert!(w.events.is_empty())
}
#[test]
fn camera_dropout_does_not_select_or_erase_the_pending_reply(){
    let (mut w,mut r,p,id)=staffed(2,true);
    r.frame(&mut w,p,20,100,Cmd::None).unwrap();
    r.frame(&mut w,p,20,200,Cmd::Talk).unwrap();
    w.edit(id).away=true;
    assert!(r.frame(&mut w,p,20,300,Cmd::Talk).is_none());
    assert!(r.offer.is_none()&&!r.guide.active());
    w.edit(id).away=false;
    r.frame(&mut w,p,20,400,Cmd::Talk).unwrap();
    assert_eq!(r.lines.mode,1);assert!(!r.guide.active());
    r.frame(&mut w,p,20,500,Cmd::Talk).unwrap();
    assert!(r.guide.active())
}
#[test]
fn losing_the_person_during_a_dropout_cancels_the_conversation(){
    for timeout in [false,true]{
        let (mut w,mut r,p,id)=staffed(2,true);
        r.frame(&mut w,p,20,100,Cmd::None).unwrap();
        r.frame(&mut w,p,20,200,Cmd::Talk).unwrap();
        w.edit(id).away=true;w.edit(id).calm=timeout;
        assert!(r.frame(&mut w,p,20,if timeout{12201}else{250},Cmd::Talk).is_none());
        assert_eq!(r.lines.mode,0);assert!(!r.guide.active())
    }
}

const ME: Id = Id(0x500, 0x426);
const R07: usize = 4;
const BAR: usize = 0;

struct Actor {
    id: Id,
    model: u64,
    p: V,
    alive: Option<bool>,
    visible: bool,
    away: bool,
    calm: bool,
    animation: Option<u64>,
    created_here: bool,
}

include!("cashier_tests.rs");
include!("wallet_tests.rs");
#[derive(Default)]
struct Mock {
    no_ledge_mesh:bool,
    upright:bool, recoverable:bool,
    swim:SimSwim,
    walks:Vec<(Id,V,f32,u32)>, decline:bool,
    teller:Option<economy::Session>,
    funds: Option<Demo> ,
    issues: Vec<(Id,Text,chips::View,tray::Pack)>,
    actors: Vec<Actor>,
    queries: Cell<u32>,
    unknown: bool,
    late: Option<(u32,Id)>,
    spawn_fails: bool,
    /// Fix 02: place new actors where the game's spawnPed would (one metre above the request).
    sdk: bool,
    attempts: usize,
    events: Vec<(Id, &'static str)>,
    logs: Vec<Text>,
}
impl Mock {
    fn add(&mut self, s:&Spot, created_here:bool) -> Id {
        let id=Id(60+self.actors.len() as u64,1024);
        self.actors.push(Actor {
            id,model:s.models[0],p:s.p,alive:Some(true),visible:!created_here,
            away:false,calm:true,animation:None,created_here,
        });
        id
    }
    fn actor(&self,id:Id)->&Actor {self.actors.iter().find(|a|a.id==id).unwrap()}
    fn edit(&mut self,id:Id)->&mut Actor {self.actors.iter_mut().find(|a|a.id==id).unwrap()}
    fn record(&mut self,id:Id,name:&'static str) {
        assert_ne!(id,ME);
        assert!(self.actor(id).created_here,"attempted {name} on a scheduled resident");
        assert_eq!(self.actor(id).alive,Some(true));
        self.events.push((id,name));
    }
    fn count(&self,name:&str)->usize {self.events.iter().filter(|(_,n)|*n==name).count()}
}

impl World for Mock {
    fn stand(&mut self,id:Id,_s:&Spot,on:bool){let _=on;self.events.push((id,"stand"))}
    fn alternate_pose(&mut self,id:Id,s:&Spot)->bool{
        if !self.recoverable||self.actor(id).animation.is_some(){return false}
        self.record(id,"recovery");self.edit(id).animation=Some(s.action);true
    }
    fn guest_head(&self,id:Id)->Option<f32>{self.upright.then(||self.actor(id).p[2]+1.74)}
    fn walk(&mut self,id:Id,dest:V,yaw:f32,ms:u32)->bool{
        if self.decline{return false}
        self.record(id,"walk");self.walks.push((id,dest,yaw,ms));true
    }
    fn chip_handoff(&mut self,npc:Id,post:Text,view:chips::View,mix:tray::Pack){
        self.issues.push((npc,post,view,mix))
    }
    fn statement(&self,actor:Id)->economy::Statement{self.teller.as_ref().map_or_else(Default::default,|s|s.statement(actor))}
    fn deposit(&mut self,actor:Id,v:chips::View,before:u64)->Result<chips::View,chips::Error>{self.teller.as_mut().unwrap().deposit(actor,v,before)}
    fn chip_view(&self,actor:Id)->Result<chips::View,chips::Error>{
        if let Some(s)=&self.teller{return s.view(actor)}
        let d=self.funds.as_ref().filter(|d|d.actor==actor).ok_or(chips::Error::Unavailable)?;
        chips::snapshot(&d.store,77)
    }
    fn chip_exchange(&mut self,actor:Id,view:chips::View,op:chips::Exchange)->Result<chips::View,chips::Error>{
        if let Some(s)=&mut self.teller{return s.exchange(actor,view,op)}
        let d=self.funds.as_mut().filter(|d|d.actor==actor).ok_or(chips::Error::Unavailable)?;
        chips::exchange(&mut d.store,&mut d.cash,view,op)
    }
    fn ours(&self,id:Id)->bool{self.actors.iter().any(|a|a.id==id&&a.created_here)}
    fn occupant(&self,s:&Spot)->Option<Id> {
        self.queries.set(self.queries.get()+1);
        if self.unknown {return None}
        if let Some((at,other))=self.late {
            if at==self.queries.get() {return Some(other)}
        }
        Some(self.actors.iter().rev().find(|a|a.alive==Some(true)
            && gap(a.p,s.p)<1. && (a.p[2]-s.p[2]).abs()<0.8).map_or(Id::default(),|a|a.id))
    }
    fn spawn(&mut self,s:&Spot)->Option<Id>{
        self.attempts+=1;
        if self.spawn_fails {return None}
        let id=self.add(s,true);
        if self.sdk {self.edit(id).p[2]=sdk_feet_z(guest_spawn_z(s))}
        Some(id)
    }
    fn spawn_at_post(&mut self,s:&Spot)->Option<Id>{
        let id=self.spawn(s)?;
        if self.sdk {self.edit(id).p[2]=sdk_feet_z(post_spawn_z(s))}
        Some(id)
    }
    fn exists(&self,id:Id)->Option<bool>{self.actor(id).alive}
    fn matches(&self,id:Id,model:u64)->bool {self.actor(id).model==model}
    fn feet(&self,id:Id)->Option<V>{Some(self.actor(id).p)}
    fn calm(&self,id:Id,_:Id)->bool {self.actor(id).calm}
    fn visible(&self,id:Id)->bool {self.actor(id).visible}
    fn offscreen(&self,id:Id)->bool {self.actor(id).away}
    fn looking(&self,id:Id,p:Player)->bool {p.who==ME && self.events.last()==Some(&(id,"face"))}
    fn show(&mut self,id:Id){self.record(id,"show");self.edit(id).visible=true}
    fn remove(&mut self,id:Id){self.record(id,"remove");self.edit(id).alive=Some(false)}
    fn idle(&mut self,id:Id,s:&Spot){
        assert_eq!(self.actor(id).model,s.models[0]);
        self.record(id,"idle");
        // A request is deliberately not evidence that a task started.
    }
    fn animating(&self,id:Id,s:&Spot)->bool {self.actor(id).animation==Some(s.action)}
    fn face(&mut self,id:Id,p:Player){assert_eq!(p.who,ME);self.record(id,"face")}
    fn turn_to(&mut self,id:Id,point:V){
        assert!(self.actors.iter().any(|a|a.id!=id && a.alive==Some(true) && a.p==point));
        self.record(id,"companion");
    }
    fn turn_back(&mut self,id:Id,_:&Spot){self.record(id,"back")}
    fn log(&mut self,_:&Spot,msg:Text){self.logs.push(msg)}
}

fn approach(i:usize)->Player {
    let s=SPOTS[i];
    let mut p=s.at;
    if s.p==s.at {p[1]+=2.65}
    let dx=s.p[0]-p[0];
    let dd=s.p[1]-p[1];
    let len=(dx*dx+dd*dd).sqrt();
    Player{who:ME,p,f:[dx/len,dd/len],can_talk:true}
}

fn staffed(i:usize,owned:bool)->(Mock,Room,Player,Id) {
    let p=approach(i);
    let s=&SPOTS[i];
    assert!(p.interested(s,s.p));
    let mut w=Mock::default();
    let mut r=Room{owner:p.who,..Room::default()};
    let id=w.add(s,owned);
    if owned {
        w.edit(id).visible=true;
        r.slots[i]=Slot{id,own:true,..Slot::default()};
    } else {
        w.edit(id).model=s.models[1];
        w.edit(id).animation=Some(s.action);
        r.slots[i].update(&mut w,s,p,18,100,false);
        assert_eq!(r.slots[i].id,id);
        assert!(!r.slots[i].own);
    }
    (w,r,p,id)
}

#[test]
fn conversion_preserves_foot_height_and_pool_axis() {
    for s in SPOTS {
        let mut v=world(s.p);
        v[2]+=1.045;
        let q=local(v);
        assert!(gap(q,s.p)<square(0.001) && (q[2]-s.p[2]).abs()<0.001);
        assert!(s.yaw.is_finite());
    }
    assert_eq!(SPOTS[R07].id,c"R07");
    assert_eq!(SPOTS[BAR].role,Role::SlotsBar);
}

#[test]
fn doors_respect_guest_side_of_either_bar_and_facing() {
    for i in 0..4 {
        let (w,r,p,id)=staffed(i,true);
        assert_eq!(r.person(&w,p,19),Some((i,id)));
        for visitor in [
            Player{f:[-p.f[0],-p.f[1]],..p},
            Player{p:[p.p[0]+1.3,p.p[1],p.p[2]],..p},
            Player{p:[p.p[0],p.p[1],7.03],..p},
            Player{can_talk:false,..p},
        ] {
            assert!(r.person(&w,visitor,19).is_none());
        }
    }
}

#[test]
fn shift_windows_include_opening_and_roll_over_midnight() {
    let desk=SPOTS.iter().find(|s|s.id==c"R01").unwrap();
    for hour in [5,23,0,1] {assert!(on_duty(desk,hour))}
    for hour in [2,4,24] {assert!(!on_duty(desk,hour))}
    assert!((0..24).all(|h|on_duty(&SPOTS[BAR],h)));
    assert!(!on_duty(&SPOTS[R07],22));
}

#[test]
fn delayed_backfill_needs_two_vacancy_reads_and_no_player_in_the_way() {
    let mut w=Mock::default();
    let s=&SPOTS[R07];
    let p=approach(R07);
    let mut k=Slot::default();
    k.update(&mut w,s,p,18,0,true);
    w.unknown=true;
    k.update(&mut w,s,p,18,5000,true);
    assert!(k.vacant.is_none());
    w.unknown=false;
    k.update(&mut w,s,Player{p:s.p,..p},18,6000,true);
    assert!(k.vacant.is_none());
    k.update(&mut w,s,p,18,7000,true);
    k.update(&mut w,s,p,18,8499,true);
    w.late=Some((w.queries.get()+2,ME));
    k.update(&mut w,s,p,18,8500,true);
    assert_eq!(w.attempts,0);
    k.update(&mut w,s,p,18,8600,true);
    k.update(&mut w,s,p,18,16300,true);
    assert!(k.own && k.id.valid());
    assert_eq!(w.attempts,1);
    assert!(w.events.is_empty());
    k.update(&mut w,s,p,18,16300+STEP,true);
    assert_eq!(w.events,vec![(k.id,"show")]);
}

// Three at the craps rail stand 0.85 m apart. Each was sent away as soon as the next one came (24 Dec 2026).
#[test]
fn a_neighbour_of_ours_sends_nobody_away_but_a_stranger_does() {
    let s=&SPOTS[R07];let p=approach(R07);
    for ours in [true,false]{
        let mut w=Mock::default();let mut k=Slot::default();
        for t in (0..14000).step_by(100){k.update(&mut w,s,p,18,t,true);}
        assert!(k.own&&k.id.valid());let first=k.id;
        let beside=Spot{p:[s.p[0]+0.85,s.p[1],s.p[2]],..*s};w.add(&beside,ours);
        w.actors.iter_mut().find(|a|a.id==first).unwrap().away=true;
        for t in (14000..16000).step_by(100){k.update(&mut w,s,p,18,t,true);}
        assert_eq!(k.id==first,ours);
    }
}

#[test]
fn failed_spawn_is_never_reissued_even_after_leaving_and_returning() {
    let mut w=Mock{spawn_fails:true,..Mock::default()};
    let mut k=Slot::default();
    let s=&SPOTS[BAR];
    let p=approach(BAR);
    for t in [0,1199,1200,3000,8000,90000] {
        let guest=if t==8000 {Player{p:[0.;3],..p}} else {p};
        k.update(&mut w,s,guest,16,t,true);
        if t<1200 {assert_eq!(w.attempts,0)}
    }
    assert!(k.failed && !k.id.valid());
    assert_eq!(w.attempts,1);
    assert!(w.events.is_empty());
}

#[test]
fn room_cap_applies_only_to_owned_actors_and_spawn_steps_are_throttled() {
    let mut w=Mock::default();
    let mut r=Room::default();
    let p=approach(BAR);
    let s=&SPOTS[BAR];
    for i in 1..=MAX {
        let id=w.add(&SPOTS[i],true);
        r.slots[i]=Slot{id,own:true,..Slot::default()};
    }
    r.slots[BAR].vacant=Some(1);
    r.next(&mut w,p,18,4000);
    assert_eq!(w.attempts,0);
    assert_eq!(r.cursor,1);
    r.next(&mut w,p,18,4000+STEP-1); // no rotation within a tick
    assert_eq!(r.cursor,1);
    r.slots[MAX].own=false;
    r.cursor=BAR;
    r.next(&mut w,p,18,4000+STEP);
    assert_eq!(w.attempts,0);
    r.cursor=BAR;
    r.next(&mut w,p,18,5200+STEP);
    assert_eq!(w.attempts,1);
    assert_eq!(r.slots.iter().filter(|k|k.own).count(),MAX);
    assert!(r.slots[BAR].usable(&w,s,p));
}

#[test]
fn residents_require_matching_position_model_and_observed_job() {
    let mut w=Mock::default();
    let mut k=Slot::default();
    let s=&SPOTS[R07];
    let p=approach(R07);
    let id=w.add(s,false);
    k.update(&mut w,s,p,16,10,true);
    assert!(!k.id.valid());
    w.edit(id).animation=Some(s.action);
    w.edit(id).model=5;
    k.update(&mut w,s,p,16,20,true);
    assert!(!k.id.valid());
    w.edit(id).model=s.models[1];
    w.edit(id).p[0]+=0.7;
    k.update(&mut w,s,p,16,30,true);
    assert!(!k.id.valid());
    w.edit(id).p=s.p;
    k.update(&mut w,s,p,16,40,true);
    assert_eq!(k.id,id);
    assert!(!k.own && w.events.is_empty());
    let bar=&SPOTS[BAR];
    let b=w.add(bar,false);
    w.edit(b).animation=Some(bar.action);
    let mut j=Slot::default();
    for t in [0,2000,5000] {j.update(&mut w,bar,approach(BAR),16,t,true)}
    assert!(!j.id.valid());
    assert_eq!(w.attempts,0);
}

#[test]
fn departure_never_touches_a_recycled_handle_or_current_player() {
    let (mut w,mut r,p,id)=staffed(BAR,true);
    let s=&SPOTS[BAR];
    let k=&mut r.slots[BAR];
    let far=Player{p:[0.;3],..p};
    k.update(&mut w,s,far,12,100,true);
    assert!(w.events.is_empty()); // still visible on camera
    w.edit(id).away=true;
    w.edit(id).alive=None;
    k.update(&mut w,s,far,12,200,true);
    w.edit(id).alive=Some(true);
    w.edit(id).model=s.models[1];
    k.update(&mut w,s,far,12,300,true);
    w.edit(id).model=s.models[0];
    k.update(&mut w,s,Player{who:id,..far},12,400,true);
    assert!(w.events.is_empty());
    k.update(&mut w,s,far,12,500,true);
    assert_eq!(w.events,vec![(id,"remove")]);
    assert!(!k.id.valid());
}

#[test]
fn backfill_yields_to_late_scheduled_guest_only_when_offscreen() {
    let (mut w,mut r,p,id)=staffed(R07,true);
    let s=&SPOTS[R07];
    let guest=w.add(s,false);
    w.edit(guest).animation=Some(s.action);
    let k=&mut r.slots[R07];
    k.update(&mut w,s,p,18,1900,true);
    assert!(w.events.is_empty());
    w.edit(id).away=true;
    k.update(&mut w,s,p,18,2200,true);
    assert_eq!(w.events,vec![(id,"remove")]);
    k.update(&mut w,s,p,18,2300,true);
    assert_eq!(k.id,guest);
    assert!(!k.own);
}

#[test]
fn idle_uses_task_observation_for_confirmation_and_bounds_retries() {
    let (mut w,mut r,p,id)=staffed(BAR,true);
    let k=&mut r.slots[BAR];
    // Already greeted. The first-approach interruption has its own scenario.
    k.greeted=true;
    let s=&SPOTS[BAR];
    k.created=u32::MAX-700;
    let tick=|k:&mut Slot,w:&mut Mock,dt| k.update(w,s,p,18,(u32::MAX-700).wrapping_add(dt),true);
    tick(k,&mut w,1199);
    assert!(w.events.is_empty());
    tick(k,&mut w,1200);
    tick(k,&mut w,15200);
    assert!(!k.confirmed);
    assert_eq!(w.count("idle"),1);
    tick(k,&mut w,15201);
    tick(k,&mut w,40000);
    assert_eq!(w.count("idle"),2);
    w.edit(id).animation=Some(s.action);
    tick(k,&mut w,40001);
    tick(k,&mut w,40100);
    assert!(k.confirmed);
    assert_eq!(k.retries,0);
    assert_eq!(w.logs.iter().filter(|&&msg|msg==c"observed activity").count(),1);
    w.edit(id).animation=None;
    w.edit(id).calm=false;
    tick(k,&mut w,60100);
    assert_eq!(w.count("idle"),2);
    w.edit(id).calm=true;
    tick(k,&mut w,60200);
    assert_eq!(w.count("idle"),3);
    assert!(!k.confirmed);
}

#[test]
fn doors_and_prompts_follow_the_actual_concierge_and_leave_residents_untouched() {
    let (mut w,mut r,p,id)=staffed(R07,false);
    let greet=r.frame(&mut w,p,18,1000,Cmd::Talk).unwrap();
    assert_eq!(greet.title,c"CONCIERGE");
    assert!(greet.keys.to_str().unwrap().contains("D-pad right"));
    assert_eq!(r.lines.mode,0); // no acceptance without the displayed offer
    let pick=r.frame(&mut w,p,18,1100,Cmd::Talk).unwrap();
    assert_eq!(pick.line,c"Maree Spa");
    let keys=pick.keys.to_str().unwrap();
    assert!(keys.contains("Left") && keys.contains("Right"));
    for (j,line) in [
        c"Main floor table games",c"Single-zero roulette",c"High-limit slots bar",
        c"High-limit tables bar",c"Cashier on the main aisle",c"Maree Spa",
    ].into_iter().enumerate() {
        assert_eq!(r.frame(&mut w,p,18,1200+j as u32*100,Cmd::Next).unwrap().line,line);
    }
    r.frame(&mut w,p,18,2000,Cmd::Talk).unwrap();
    assert!(r.guide.active());
    let directions=r.frame(&mut w,p,18,2100,Cmd::None).unwrap();
    assert!(directions.metres.is_some_and(|m|m>0));
    let door=Player{p:[25.1875,14.,7.03],f:[1.,0.],..p};
    let aisle=Player{p:[p.p[0],14.,7.03],..door};
    r.frame(&mut w,aisle,18,2200,Cmd::None).unwrap();
    let turn=r.frame(&mut w,door,18,2300,Cmd::None).unwrap();
    assert_eq!(turn.line,c"Turn left");
    assert_eq!(turn.metres,Some(4));
    assert!(r.frame(&mut w,door,18,2400,Cmd::Talk).is_none());
    assert!(!r.guide.active());
    r.slots[R07].update(&mut w,&SPOTS[R07],p,18,8000,true);
    w.edit(id).away=true;
    r.slots[R07].update(&mut w,&SPOTS[R07],p,22,9000,true);
    assert!(!r.slots[R07].id.valid());
    assert_eq!(w.exists(id),Some(true));
    assert!(w.events.is_empty());
}

#[test]
fn dealer_answers_second_choice_then_faces_back_without_reissuing_tasks() {
    let i=3;
    let (mut w,mut r,p,id)=staffed(i,true);
    r.frame(&mut w,p,18,0,Cmd::None).unwrap();
    let questions=r.frame(&mut w,p,18,100,Cmd::Talk).unwrap();
    let keys=questions.keys.to_str().unwrap();
    assert!(keys.contains("Left") && keys.contains("Right"));
    let second=r.frame(&mut w,p,18,200,Cmd::Next).unwrap();
    assert!(second.line.to_str().unwrap().contains("minimum"));
    let response=r.frame(&mut w,p,18,300,Cmd::Talk).unwrap();
    assert!(response.line.to_str().unwrap().contains("hundred"));
    assert!(!r.guide.active());
    r.slots[i].update(&mut w,&SPOTS[i],p,18,4899,true);
    assert_eq!(w.events,vec![(id,"face")]);
    r.slots[i].update(&mut w,&SPOTS[i],p,18,4900,true);
    assert_eq!(w.events,vec![(id,"face"),(id,"back")]);
    r.frame(&mut w,p,18,5800,Cmd::None).unwrap();
    assert_eq!(r.lines.mode,0);
    r.slots[i].update(&mut w,&SPOTS[i],p,18,6100,true);
    assert_eq!(w.count("idle"),1);
}

#[test]
fn changed_target_or_interrupted_offer_cannot_accept_a_stale_command() {
    let (mut w,mut r,p,id)=staffed(R07,false);
    r.frame(&mut w,p,18,100,Cmd::None).unwrap();
    w.edit(id).animation=None;
    assert!(r.frame(&mut w,p,18,200,Cmd::Talk).is_none());
    w.edit(id).animation=Some(SPOTS[R07].action);
    r.frame(&mut w,p,18,300,Cmd::Talk).unwrap();
    assert_eq!(r.lines.mode,0);
    r.frame(&mut w,p,18,400,Cmd::Talk).unwrap();
    assert_eq!(r.lines.mode,1);
    r.frame(&mut w,p,18,12401,Cmd::Talk).unwrap();
    assert_eq!(r.lines.mode,0);
    let new=Player{who:Id(888,999),..p};
    assert!(r.frame(&mut w,new,18,13000,Cmd::Talk).is_none());
    assert!(r.offer.is_none());
    assert!(w.events.is_empty());
}

#[test]
fn upstairs_host_and_floor_security_start_in_the_correct_aisles() {
    for (i,first) in [(2,c"Single-zero roulette"),(6,c"Main floor table games")] {
        let (mut w,mut r,p,_id)=staffed(i,true);
        r.frame(&mut w,p,18,100,Cmd::None).unwrap();
        assert_eq!(r.frame(&mut w,p,18,200,Cmd::Talk).unwrap().line,first);
        r.frame(&mut w,p,18,300,Cmd::Talk).unwrap();
        assert!(r.guide.active());
        let b=r.frame(&mut w,p,18,400,Cmd::None).unwrap();
        assert!(b.metres.is_some_and(|m|m>0));
    }
}

#[test]
fn swapping_players_clears_guide_and_menu() {
    let (mut w,mut r,p,_)=staffed(R07,true);
    for (i,cmd) in [Cmd::None,Cmd::Talk,Cmd::Talk].into_iter().enumerate(){
        r.frame(&mut w,p,18,i as u32*100,cmd).unwrap();
    }
    assert!(r.guide.active());
    r.next(&mut w,Player{who:Id(789,888),..p},18,500);
    assert!(!r.guide.active() && r.offer.is_none());
    assert_eq!(r.lines.mode,0);
}

#[test]
fn ending_guidance_beside_the_host_never_restarts_it(){
    let (mut w,mut r,p,_)=staffed(R07,true);
    for (j,c) in [Cmd::None,Cmd::Talk,Cmd::Talk,Cmd::None,Cmd::Talk,Cmd::None].into_iter().enumerate(){
        r.frame(&mut w,p,18,100*j as u32,c);
        assert_eq!(r.guide.active(),matches!(j,2|3));
    }
    assert_eq!(r.lines.mode,0);
    assert_eq!(w.count("face"),1)
}

#[test]
fn offscreen_and_wrong_floor_never_talk(){
    let (mut w,mut r,p,id)=staffed(3,true);
    r.frame(&mut w,p,18,0,Cmd::None);
    w.edit(id).away=true;
    assert!(r.frame(&mut w,p,18,90,Cmd::Talk).is_none());
    w.edit(id).away=false;
    let other=Player{p:[p.p[0],p.p[1],7.03],..p};
    assert!(r.frame(&mut w,other,18,180,Cmd::Talk).is_none());
    assert!(w.events.is_empty())
}

#[test]
fn walk_through_district_allocates_cast_and_releases_them_on_exit(){
    let mut w=Mock::default();
    let mut r=Room::default();
    let mut t=0;
    for i in [4,6,2,3,0,1,7]{
        let p=approach(i);
        for _ in 0..150{
            for a in &mut w.actors {a.away=gap(a.p,p.p)>square(14.)||(a.p[2]-p.p[2]).abs()>2.}
            r.next(&mut w,p,20,t);t+=100;
            assert!(r.slots.iter().filter(|s|s.own).count()<=MAX);
        }
        assert!(r.slots[i].own,"missing {}",i);
        let b=r.frame(&mut w,p,20,t,Cmd::None).unwrap();
        assert!(b.keys.to_str().unwrap().contains("Talk"));
    }
    let far=Player{p:[-100.,0.,0.],..approach(BAR)};
    for a in &mut w.actors {a.away=true}
    for _ in 0..40{r.next(&mut w,far,20,t);t+=100;}
    assert_eq!(w.count("remove"),w.attempts);
    assert!(!r.slots.iter().any(|s|s.own))
}

include!("counter_tests.rs");

include!("crowd_tests.rs");

include!("dealer_tests.rs");

#[cfg(test)]
mod delays41h {
    use super::*;
    // Use the production per-guest update functions, with one actor in
    // isolation so respawn/other nearby sites cannot hide a missed deadline.
    fn delayed(bed:Option<&str>,table:bool,start:u32,until:u32){
        let (index,s)=if let Some(key)=bed{
            let i=leisure::PLACES.iter().position(|a|a.key==key).unwrap();
            (i,leisure::PLACES[i].s)
        }else{
            let i=if table{players::chairs().len()}else{0};
            (i,players::furniture()[i])
        };
        let mut w=Mock{upright:true,..Mock::default()};
        let id=w.add(&s,true);
        w.edit(id).away=true;
        let p=Player{p:[s.p[0]-if bed.is_some(){10.}else{3.5},s.p[1],
            if bed.is_some(){4.45}else{s.p[2]}],f:[1.,0.],..approach(0)};
        let mut step:Box<dyn FnMut(&mut Mock,u32)->(bool,bool,bool)>=if bed.is_some(){
            Box::new(leisure::hold41h::<Mock>(index,id,p,start))
        }else{Box::new(players::hold41h::<Mock>(index,id,p,start))};
        let tick=|ms|start.wrapping_add(ms);
        // A slow initial settle still has to finish within its own deadline.
        // Delaying first submission distinguishes time since spawn from time
        // since the request. A single 15 s creation deadline fails this.
        w.edit(id).p[2]=s.p[2]+1.;
        for ms in (0..5600).step_by(100){
            assert_eq!(step(&mut w,tick(ms)),(true,false,false));
            assert!(!w.visible(id))
        }
        w.edit(id).p=s.p;
        let sent=(5600..6200).step_by(50).find(|&ms|step(&mut w,tick(ms)).1)
            .expect("grounded actor never requested a pose");
        assert_eq!(w.count("idle"),1);
        // START can be slow to report. Then the native can claim active while
        // the actor is still standing. Neither case may make the actor visible.
        for ms in (100..=until).step_by(100){
            if ms==8500 {w.edit(id).animation=Some(s.action)}
            assert_eq!(step(&mut w,tick(sent+ms)),(true,true,false),
                "premature expiry or reveal for {:?} after {} ms",s.id,ms);
            assert_eq!(w.actor(id).alive,Some(true));
            assert!(!w.visible(id));
        }
        assert_eq!(w.count("remove"),0);
        assert_eq!(w.count("show"),0);
        assert!(w.animating(id,&s));
        // Mock::guest_head measures standing height above the engine's
        // reported foot. Lower the engine origin to supply a measured, valid
        // head height instead of making that check disappear (None).
        let z=if bed.is_some(){0.68}else{
            let mark=motions::MARKS.iter().find(|m|m.foot==s.p).expect("seat has no cushion");
            (mark.cushion+0.64).min(1.50)
        };
        w.edit(id).p[2]=s.p[2]+z-1.74;
        assert!((w.guest_head(id).unwrap()-s.p[2]-z).abs()<0.0001);
        let first=sent+until+50;
        assert_eq!(step(&mut w,tick(first)),(true,true,false));
        assert_eq!(step(&mut w,tick(first+70)),(true,true,false));
        assert_eq!(step(&mut w,tick(first+410)),(true,true,true));
        assert!(w.visible(id));
        assert_eq!(w.count("show"),1);
        assert_eq!(w.count("remove"),0);
        assert!(!w.logs.contains(&c"seat not confirmed"));
        assert!(!w.logs.contains(&c"lounger did not hold pose"));
    }
    #[test]
    fn chair_delay41h_waits_from_submit_and_checks_stool_and_table_head_height(){
        delayed(None,false,500,12000);
        delayed(None,true,u32::MAX-7300,14400);
    }
    #[test]
    fn lounger_delay41h_waits_from_submit_and_checks_land_water_and_ledge_head_height(){
        delayed(Some("C01"),false,50,12000);
        delayed(Some("W4"),false,u32::MAX-8400,14400);
        delayed(Some("TA-1"),false,250,11000);
    }
    #[test]
    fn chair_and_lounger_delay41h_do_not_extend_unrequested_placement(){
        for outside in [false,true]{
            let mut w=Mock{upright:true,..Mock::default()};
            let s=if outside{leisure::PLACES[0].s}else{players::chairs()[0]};
            let id=w.add(&s,true);
            w.edit(id).away=true;
            w.edit(id).p[2]+=1.;
            let p=Player{p:[s.p[0]-5.,s.p[1],if outside{4.45}else{s.p[2]}],
                f:[1.,0.],..approach(0)};
            let mut step:Box<dyn FnMut(&mut Mock,u32)->(bool,bool,bool)>=if outside{
                Box::new(leisure::hold41h::<Mock>(0,id,p,0))
            }else{Box::new(players::hold41h::<Mock>(0,id,p,0))};
            let limit=if outside{6500}else{9500};
            assert_eq!(step(&mut w,limit-100),(true,false,false));
            assert_eq!(step(&mut w,limit+100),(false,false,false));
            assert_eq!(w.count("remove"),1);
            assert_eq!(w.count("idle"),0);
            assert_eq!(w.count("show"),0);
        }
    }
}

use core::sync::atomic::AtomicU64;
use core::sync::atomic::Ordering::{Acquire,Release,Relaxed};
#[repr(C,align(16))]
struct AlignedId(Id);
#[derive(Clone,Copy)]
struct Frame{player:Id,p:P,z:f32,cam:P,now:u32,watch:bool}
#[cfg(not(test))]
#[link(name="kernel32")]
extern "system"{fn GetTickCount64()->u64;}
static EVENT:AtomicU64=AtomicU64::new(0);
extern "C" fn winner(_topic:*const c_char,json:*const c_char,_ctx:*mut c_void){
 if json.is_null(){return}
 let mut body=[0u8;112];
 for i in 0..body.len(){
    let b=unsafe{*json.add(i)} as u8;
    if b==0{
        if let Some(p)=pod_from(&body[..i]){
            let time=unsafe{GetTickCount64()} as u32;
            EVENT.store(((time as u64)<<32)|(p as u64+1),Release);
        }
        return
    }
    body[i]=b
 }
}
fn dispatch(sc:&mut Scene,c:&Config,frame:Frame){
 let ev=EVENT.swap(0,Acquire);
 if ev==0||!frame.watch||c.cheers!=1||c.enabled==0||c.guests==0{return}
 let age=elapsed(unsafe{GetTickCount64()} as u32,(ev>>32) as u32);
 if age<1500{
   let pod=((ev as u32)-1)as usize;
   if let Some(i)=sc.hear(pod,frame.now){
      if c.diagnostics==1{note(b"pair turns to pod",i,pod as u32)}
   }
 }
}
// The unload callback is invoked by the host between script turns. It never
// dereferences a stack frame. The event callback only updates the win mailbox.
struct Record{first:AtomicU64,second:AtomicU64,key:AtomicU64,loading:AtomicU64}
static BOOK:[Record;N+2]=[const{Record{first:AtomicU64::new(0),second:AtomicU64::new(0),key:AtomicU64::new(0),loading:AtomicU64::new(0)}};N+2];
fn track(i:usize,id:Id,k:u64){
 BOOK[i].first.store(id.0,Relaxed);BOOK[i].second.store(id.1,Relaxed);BOOK[i].key.store(k,Release);
}
fn claim(i:usize,k:u64){BOOK[i].loading.store(k,Release);call(REQUEST,&[k,0]);}
fn release(i:usize){
 let k=BOOK[i].loading.swap(0,Acquire);
 if k!=0{call(RELEASE,&[k]);}
}
fn delete(id:Id,i:usize){
 if !id.valid(){return}
 visibility(id,false);
 let mut copy=AlignedId(id);
 call(if i>=N{DELETE_OBJ}else{DELETE},&[&mut copy.0 as *mut Id as u64]);
}
extern "C" fn unload(){
 EVENT.store(0,Release);
 let player=read::<Id>(PLAYER,&[]).unwrap_or(NONE);
 for i in (0..BOOK.len()).rev(){
   let rec=&BOOK[i];let k=rec.key.swap(0,Acquire);
   if k!=0{
      let id=Id(rec.first.load(Relaxed),rec.second.load(Relaxed));
      if ours(id,i,k,player)==Some(true){delete(id,i)}
   }
   release(i)
 }
}
fn observe()->Option<Frame>{
 let player=read::<Id>(PLAYER,&[])?;
 if !player.valid()||!yes(IS_PLAYER,&player.args()){return None}
 let xyz=position(player)?;
 let now=read::<u32>(TIMER,&[])?;
 let cam=read::<V>(CAMERA,&[])?;
 let watch=yes(PLAYING,&[])&&sane(cam)&&cam[1].abs()>1.;
 Some(Frame{player,p:P::site(xyz),z:xyz[2],cam:P::site(cam),now,watch})
}
fn safe(f:Frame,c:&Config,pt:P,i:usize,id:Id)->bool{
 let at=pt.w(ROOT);
 f.watch&&(pt-f.p).len2()>=sq(c.clear_m)&&(pt-f.p).len2()<=sq(c.near_m)&&
 (pt-f.cam).len2()>=sq(c.clear_m)&&offscreen(at,i)&&
 (!id.valid()||no(ON_SCREEN,&id.args()))&&vacant(at,i,id)
}
fn mask(id:Id,on:bool){visibility(id,on);call(ALPHA,&[id.0,id.1,if on{255}else{0},0]);}
fn linked(s:&Walker)->bool{yes(LINKED,&[s.tray.0,s.tray.1,s.id.0,s.id.1])}
fn attach(s:&Walker,c:&Config)->bool{
 let Id(a,b)=s.id;
 let Some(bone @ 0..)=read::<i32>(BONE,&[a,b,HAND]) else{return false};
 let off=[c.tray_x,c.tray_y,c.tray_z];let rot=[c.tray_pitch,c.tray_roll,c.tray_yaw];
 let Id(t,u)=s.tray;
 call(TOUCH,&[t,u,0,0,0]);
 call(ATTACH,&[t,u,a,b,bone as u64,xy(off),f(off[2]),xy(rot),f(rot[2]),0,0,0,1,2]);
 true
}
fn discard(i:usize,s:&mut Walker,now:u32){
 release(i);
 if i<2{release(i+N)}
 if !s.id.valid()&&!s.tray.valid(){s.free(now);return}
 if s.stage!=Step::Retiring{
   s.goal=None;
   s.change(Step::Retiring,now);
   s.pose_since=None;
 }
 // Keep both receipts until the host confirms they have gone.
 if s.pose_since.is_some_and(|t|elapsed(now,t)<560){return}
 if s.id.valid()&&elapsed(now,s.since)<960&&yes(VISIBLE,&s.id.args())&&!no(ON_SCREEN,&s.id.args()){
    let alpha=255*(960-elapsed(now,s.since))/960;
    for id in [s.id,s.tray]{if id.valid(){call(ALPHA,&[id.0,id.1,alpha as u64,0]);}}
    return
 }
 if s.tray.valid(){delete(s.tray,i+N)}
 delete(s.id,i);s.pose_since=Some(now)
}
fn stop(s:&mut Walker,now:u32){
 if s.goal.take().is_some()||elapsed(now,s.last_cmd)>600 {
    call(STOP,&[s.id.0,s.id.1,850]);s.last_cmd=now;
 }
}
fn respond(i:usize,s:&mut Walker,c:&Config,now:u32)->bool{
 let Some((pod,when))=s.watch else{return false};
 let age=elapsed(now,when);
 let Id(a,b)=s.id;
 let pause=385+(i as u32%2)*175;let duration=2110+(i as u32%2)*295;
 if c.cheers==0 || age>pause+duration||(!s.reacting&&age>1150){
    if s.reacting{call(CLEAR,&[a,b,1,0]);}
    s.watch=None;s.reacting=false;s.goal=None;s.moving_since=now;s.progress=s.pos;return false
 }
 if age<pause{
    if s.goal.is_some()||elapsed(now,s.last_cmd)>pause{
        let pt=PODS[pod].w(ROOT);
        call(TURN,&[a,b,xy(pt),f(pt[2]),pause as u64]);s.last_cmd=now;s.goal=None;
    }
 }else if !s.reacting{
    call(SCENARIO,&[a,b,CHEER,duration as u64,1,0,f(-1.),0]);s.reacting=true;
 }else if c.diagnostics!=0&&!s.heard&&yes(USING,&[a,b,CHEER])&&yes(SPEECH,&[a,b]){
    s.heard=true;note(b"ambient speech observed in cheer",i,pod as u32)
 }
 true
}
fn walk(sc:&Scene,i:usize,s:&mut Walker,c:&Config,fr:Frame){
 let now=fr.now;
 let Id(a,b)=s.id;
 let Some(v)=position(s.id)else{return};
 s.pos=P::site(v);
 if (v[2]-ROOT).abs()>0.46||!no(DEAD,&[a,b])||!no(RAGDOLL,&[a,b])||
    (i<2&&!linked(s))||(s.pos-fr.p).len2()>sq(if i>=4{110.}else{c.near_m+24.}){
   discard(i,s,now);return
 }
 if !fr.watch{return}
 if respond(i,s,c,now){return}
 let mut speed=if i<4{c.staff_pace}else{c.guest_pace};
 if i>=4{
    if i%2==0&&(s.pos-s.trail[0]).len2()>sq(0.27){
        s.trail.rotate_right(1);s.trail[0]=s.pos;
    }
    let mate=sc.cast[i^1];let gap=(s.pos-mate.pos).len();
    if !mate.visible()||gap>5.8{
        stop(s,now);
        if elapsed(now,*s.last_gap.get_or_insert(now))>3300 {discard(i,s,now)}
        return
    }
    s.last_gap=None;
    if i%2==0&&gap>2.40{stop(s,now);s.moving_since=now;return}
    if i%2!=0{
        // Follow a delayed point along the leader's real path instead of aiming through their body.
        // At the turnarounds, yield until the leader is in the opposite lane.
        let mut dst=None;
        for &pt in &mate.trail[2..]{
          if (pt-mate.pos).len2()>sq(0.91) && clear(s.pos,pt) {dst=Some(pt);break}
        }
        if dst.is_none()&&gap>1.23{dst=Some(mate.pos+(s.pos-mate.pos).unit()*1.03)}
        let Some(pt)=dst else {stop(s,now);s.moving_since=now;return};
        s.mark=mate.mark;
        let remain=(pt-s.pos).len();
        if remain<0.14||gap<0.90 {stop(s,now);s.moving_since=now;return}
        speed=(speed+((remain-0.37)*0.38).clamp(-0.08,0.31)).min(1.39);
        if let Some(goal)=s.goal{
            if (goal-s.pos).len2()>sq(0.24)&&elapsed(now,s.last_cmd)<780&&
               sc.passage(i,s.pos,goal,fr.p)&&vacant((s.pos+(goal-s.pos).unit()*0.97).w(ROOT),i,s.id){return}
        }
        if !sc.passage(i,s.pos,pt,fr.p)||!vacant((s.pos+(pt-s.pos).unit()*0.97).w(ROOT),i,s.id){
            stop(s,now);return
        }
        let [x,y,z]=pt.w(FLOOR);
        call(GO,&[a,b,f(x),f(y),f(z),f(speed),4100,4100,0,f((pt-s.pos).yaw()),f(0.05),0]);
        s.goal=Some(pt);s.last_cmd=now;return
    }
 }
 if let Some((when,duration))=s.pause{
    if elapsed(now,when)<duration{stop(s,now);s.moving_since=now;return}
    s.pause=None
 }
 if (s.pos-s.progress).len2()>sq(0.31){s.progress=s.pos;s.moving_since=now}
 if elapsed(now,s.moving_since)>7800&&no(ON_SCREEN,&[a,b])&&offscreen(v,i){
    if c.diagnostics==1{note(b"recover obstructed path off camera",i,s.mark as u32)}
    discard(i,s,now);return
 }
 let route=lane(i);
 let aim=route[s.mark];
 if (s.pos-aim).len2()<sq(0.34)&&clear(s.pos,route[next(i,s.mark)]){
   let reached=s.mark;
   s.mark=next(i,reached);s.goal=None;
   let linger=match i{
     0 if reached==8||reached==1=>1750,
     1 if reached==0||reached==12=>2180,
     2 if reached==4||reached==0=>3900,
     3 if reached==0||reached==4=>4700,
     4|6 if reached==13=>3450,
     4|6 if reached==0=>1700,
     _=>0
   };
   if linger>0{
     s.pause=Some((now,linger));s.last_cmd=now;
     call(STOP,&[a,b,linger as u64]);return
   }
 }
 let aim=route[s.mark];
 if let Some(dest)=s.goal{
    let dist=(dest-s.pos).len2();
    if dist>sq(0.59)&&elapsed(now,s.last_cmd)<1540&&sc.passage(i,s.pos,dest,fr.p)&&
       vacant((s.pos+(dest-s.pos).unit()*0.97).w(ROOT),i,s.id){return}
 }
 let chosen=sc.steer(i,s.pos,aim,fr.p,|p|vacant(p.w(ROOT),i,s.id));
 let Some(dest)=chosen else{stop(s,now);return};
 if s.goal.is_some_and(|p|(dest-p).len2()<sq(0.18))&&elapsed(now,s.last_cmd)<1250{return}
 let [x,y,z]=dest.w(FLOOR);
 let yaw=(dest-s.pos).yaw();
 call(GO,&[a,b,f(x),f(y),f(z),f(speed),4100,4100,0,f(yaw),f(0.05),0]);
 s.goal=Some(dest);s.last_cmd=now
}
fn create(sc:&Scene,i:usize,s:&mut Walker,c:&Config,fr:Frame)->bool{
 let prop=s.stage==Step::Settle;
 let slot=if prop{N+i}else{i};let key=if prop{s.traykey}else{CAST[i]};
 if !yes(MODEL_LOADED,&[key]){return false}
 if !safe(fr,c,s.pos,i,s.id)||!capacity(slot){discard(i,s,fr.now);return false}
 let mut out=AlignedId(NONE);
 let yaw=(lane(i)[s.mark]-s.pos).yaw();
 let ok=unsafe{
    if prop{spawnObject(key,s.pos.w(ROOT+0.12).into(),&mut out.0)}
    else{spawnPed(key,s.pos.w(ROOT-c.spawn_lift_m).into(),yaw,&mut out.0)}
 };
 let id=out.0;
 if ok!=0&&id.valid()&&id!=fr.player&&!sc.cast.iter().any(|other|other.id==id||other.tray==id){
    track(slot,id,key);
    if prop{s.tray=id;}else{s.id=id;s.change(Step::Settle,fr.now);}
    if ours(id,slot,key,fr.player)==Some(true){
      mask(id,false);
      if prop{
        if ours(s.id,i,CAST[i],fr.player)==Some(true){s.done_attach=attach(s,c)}
      }else{
        let at=s.pos.w(ROOT);let Id(a,b)=id;
        call(BLOCK,&[a,b,1]);call(FREEZE,&[a,b,1]);
        call(SET_POS,&[a,b,xy(at),f(at[2]),0,0,1,f(0.)]);
        call(HEADING,&[a,b,f(yaw)]);
      }
    }else{s.change(Step::Retiring,fr.now)}
 }else{
   if c.diagnostics==1 {note(b"host declined spawn",i,slot as u32)}
   discard(i,s,fr.now)
 }
 release(slot);
 true
}
fn visit(sc:&Scene,i:usize,s:&mut Walker,c:&Config,fr:Frame)->bool{
 let now=fr.now;
 for idx in [i,i+N]{
    let (id,key)=if idx<N{(s.id,CAST[i])}else{(s.tray,s.traykey)};
    if !id.valid(){continue}
    match ours(id,idx,key,fr.player){
        None=>return false,
        Some(false)=>{
            track(idx,NONE,0);
            if idx<N{s.id=NONE}else{s.tray=NONE}
            s.stage=Step::Retiring;
        }
        Some(true)=>()
    }
 }
 if !sc.wanted(i,c,fr.p,fr.z)||s.stage==Step::Retiring{
   if s.stage!=Step::Free{discard(i,s,now)}
   return false
 }
 match s.stage{
   Step::Free=>{
     if !fr.watch||elapsed(now,s.since)<s.retry{return false}
     if !sc.place(i,s,fr.p,c.clear_m,c.near_m,|pt|safe(fr,c,pt,i,NONE)){s.since=now;s.retry=255;return false}
     s.traykey=if i<2 {DRINKS[(c.tray_choice as usize-1+i)%4]}else{0};
     if !yes(IS_PED_MODEL,&[CAST[i]])||(i<2&&!yes(VALID,&[s.traykey])){
       if c.diagnostics!=0{note(b"missing stock key",i,0)}
       s.free(now);return false
     }
     claim(i,CAST[i]);if i<2{claim(i+N,s.traykey)}
     s.change(Step::Loading,now);
   }
   Step::Loading|Step::Settle=>{
     if !fr.watch||elapsed(now,s.since)>5800{
        if c.diagnostics!=0{note(b"preparation expired",i,s.mark as u32)}
        discard(i,s,now);return false
     }
     if !s.id.valid() || (i<2&&!s.tray.valid()){return create(sc,i,s,c,fr)}
     let id=s.id;let a=&id.args();
     let level=position(id).is_some_and(|v|(v[2]-ROOT).abs()<0.09&&(P::site(v)-s.pos).len2()<sq(0.12));
     if i<2&&(!s.done_attach||!linked(s)||!no(VISIBLE,&s.tray.args())||!no(ON_SCREEN,&s.tray.args())){
       return false
     }
     if !level||!no(VISIBLE,a)||!yes(COLLISION,a)||!no(FALLING,a)||!no(DEAD,a)||!no(RAGDOLL,a)
        ||!safe(fr,c,s.pos,i,id){s.pose_since=None;return false}
     if elapsed(now,*s.pose_since.get_or_insert(now))<225{return false}
     if i>=4{
        let mate=sc.cast[i^1];
        if !mate.visible()&&!(mate.stage==Step::Settle&&mate.pose_since.is_some()&&
           safe(fr,c,mate.pos,i^1,mate.id)){return false}
     }
     call(FREEZE,&[id.0,id.1,0]);
     mask(id,true);if i<2{mask(s.tray,true)}
     s.moving_since=now;s.change(Step::Walking,now);
     if c.diagnostics!=0{note(b"walking",i,s.mark as u32)}
   }
   Step::Walking=>walk(sc,i,s,c,fr),
   Step::Retiring=>()
 }
 false
}
#[inline(never)]
fn tick(sc:&mut Scene,c:&Config,fr:Frame)->bool{
 dispatch(sc,c,fr);
 let i=sc.cursor;sc.cursor=(i+1)%N;
 let mut s=sc.cast[i];
 let waited=visit(sc,i,&mut s,c,fr);
 sc.cast[i]=s;waited
}

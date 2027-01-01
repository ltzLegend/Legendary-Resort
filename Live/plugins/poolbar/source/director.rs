// Only the script fiber calls the SDK or touches the scene. One post per tick.
// Handles are never inferred from a model or an occupancy query.
#[repr(C,align(16))]
struct AlignedId(Id);
#[derive(Clone,Copy)]
struct Frame{player:Id,p:V,cam:V,now:u32,watch:bool}
fn request_pose(i:usize,s:Slot){
    let Id(a,b)=s.id;
    // The booth's activities belong to a place, like the stools' (in place they were never taken up, 22 Dec 2026).
    let dst=s.aim.point;
    if i==DJ && s.attempt%4==3{
        // The desk brings the DJ's place along with it: whoever is sent to the nearest place takes the decks.
        call(NEAREST,&[a,b,xy(CENTER),f(CENTER[2]+1.),f(2.4),u32::MAX as u64,0,0,0,0]);
    }else if i>=WET{
        call(AT_SEAT,&[a,b,s.aim.action,xy(dst),f(dst[2]),f(s.aim.yaw),u32::MAX as u64,0,1,0,f(-1.),0]);
    }else{
        // Without the way in: nobody sees them yet, and only the activity itself counts.
        call(SCENARIO,&[a,b,s.aim.action,u32::MAX as u64,0,0,f(-1.),0]);
    }
}
fn place(i:usize,s:&mut Slot,now:u32){
    let Id(a,b)=s.id;
    visibility(s.id,false);
    call(ALPHA,&[a,b,0,0]);
    let dst=if i==DESK{s.aim.point}else{s.aim.standing(i)};
    if i!=DESK{call(BLOCK,&[a,b,1]);}
    call(SET_POS,&[a,b,xy(dst),f(dst[2]),0,0,1,f(0.)]);
    call(HEADING,&[a,b,f(s.aim.yaw)]);
    // No physics drop as the collision streams or the seat is being checked.
    call(FREEZE,&[a,b,1]);
    s.set(if i==DESK{Phase::Hidden}else{Phase::Placing},now)
}
fn retire(s:&mut Slot,i:usize,sc:&mut Scene,now:u32,on_view:bool){
    let id=s.id;
    if i==HOST && sc.gestures!=0{clear_arm(id,&mut sc.gestures)}
    if s.phase==Phase::Visible{
        s.set(Phase::Leaving,now);
    }
    if s.phase==Phase::Leaving && on_view && elapsed(now,s.since)<1250{
        let alpha=255*(1250-elapsed(now,s.since))/1250;
        call(ALPHA,&[id.0,id.1,alpha as u64,0]);
        return
    }
    if s.phase==Phase::Deleting && elapsed(now,s.since)<750{return}
    visibility(id,false);
    // Retain the original until a later existence query confirms deletion.
    let mut copy=AlignedId(id);
    call(if i==DESK{DELETE_OBJ}else{DELETE},&[&mut copy.0 as *mut Id as u64]);
    s.set(Phase::Deleting,now);
}
fn failure(i:usize,s:&mut Slot,now:u32,c:&Config,msg:&[u8]){
    if c.diagnostics!=0||i<=HOST{note(msg,i,s.attempt as u32+1)}
    if s.phase==Phase::Loading{call(RELEASE,&[s.aim.model]);}
    s.failed(i,now);
}
fn choose(i:usize,s:&Slot,c:&Config,sc:&Scene)->Aim{
    if i==DESK{
        Aim{model:DESKS[(c.desk as usize-1+s.attempt)%3],point:CENTER,..Aim::default()}
    }else{
        person(i,c,sc.night,sc.visit,sc.depth,s.attempt)
    }
}
// True means the hook may have yielded while making the single entity.
#[inline(never)]
fn visit_post(sc:&mut Scene,s:&mut Slot,i:usize,c:&Config,frame:Frame)->bool{
    let Frame{player,p,cam,now,watch}=frame;
    let desired=sc.inside&&active(i,c,sc.night,sc.visit)&&(i!=DJ||sc.slots[DESK].visible());
    let aim=choose(i,s,c,sc);
    let current=if i==DESK {s.aim.model==aim.model &&
        s.aim.yaw==yaw(if c.reverse_desk==0{240.}else{60.}) && sc.depth>0.}
        else{s.aim==aim};
    if s.id.valid(){
        match ours(s.id,i,s.aim.model,player){
            None=>return false,
            Some(false)=>{
                if i==HOST{sc.gestures=0}
                if i==DESK{sc.depth=0.}
                s.release(now);
                return false
            }
            Some(true)=>()
        }
        let at=s.aim.center(i);
        let in_view=||!watch||!offscreen(at,i)||!no(ON_SCREEN,&s.id.args());
        if !desired||!current||matches!(s.phase,Phase::Leaving|Phase::Deleting){
            retire(s,i,sc,now,in_view());return false
        }
        if s.phase==Phase::Visible{
            // Never reposition a visible actor. Allow a brief activity transition.
            if pose(i,*s,true)&&yes(VISIBLE,&s.id.args()){s.stable=None}
            else if elapsed(now,*s.stable.get_or_insert(now))>=720{
                if c.diagnostics==1{note(b"lost pose",i,s.attempt as u32)}
                s.retry=3500;
                retire(s,i,sc,now,in_view())
            }
            return false
        }
        if s.phase==Phase::Created{place(i,s,now);return false}
        if s.phase==Phase::Placing{
            let a=&s.id.args();
            let ready=no(VISIBLE,a) && yes(COLLISION,a) && no(FALLING,a) &&
                position(s.id).is_some_and(|q|d2(q,s.aim.standing(i))<0.16*0.16);
            if ready && watch && permitted(at,i,s.id,p,cam){
                // The task may adjust the pelvis onto the cushion, while hidden.
                // (Whoever stands in the water is held at the height the picture needs: the floor lies deeper.)
                if !(GUEST..DANCE).contains(&i){call(FREEZE,&[s.id.0,s.id.1,0]);}
                request_pose(i,*s);
                s.set(Phase::Hidden,now);
            }else if elapsed(now,s.since)>6200 {
                if c.diagnostics==1&&!ready{note(b"hidden placement timeout",i,s.attempt as u32)}
                s.retry=1400;
                retire(s,i,sc,now,false);
            }
            return false
        }
        if s.phase!=Phase::Hidden{return false}
        let hidden=no(VISIBLE,&s.id.args());
        if !hidden{visibility(s.id,false)}
        let ok=hidden&&pose(i,*s,elapsed(now,s.since)>4500);
        // Anchor only after the correct scenario reaches its mark. Confirm
        // that it survives the freeze before making this person visible.
        if ok && !s.anchored{
            call(FREEZE,&[s.id.0,s.id.1,1]);
            s.anchored=true;
            s.stable=Some(now);
            return false
        }
        if s.settled(ok,now)&&watch&&permitted(at,i,s.id,p,cam){
            let Id(a,b)=s.id;
            call(ALPHA,&[a,b,if d2(at,cam)>FAR*FAR{0}else{255},0]);
            visibility(s.id,true);
            s.set(Phase::Visible,now);
            if c.diagnostics==1{note(b"live",i,if i==DESK{(c.desk as u32-1+s.attempt as u32)%3+1}else{s.aim.action as u32})}
        }else if (!ok&&elapsed(now,s.since)>if (DANCE..WET).contains(&i){11000}else{5800})||elapsed(now,s.since)>20000{
            // A camera turn is not a failed animation. Reuse the same action.
            if !ok {
                if c.diagnostics==1 {note(b"pose timeout",i,s.aim.action as u32);let w=why(i,*s);note(b"because",i,w)}
                s.attempt=(s.attempt+1)%60;
            }
            s.retry=if ok{700}else{2200};
            retire(s,i,sc,now,false)
        }
        return false
    }
    let at=aim.center(i);
    if !desired||!watch||!in_range(p,cam,at,i)||(s.phase==Phase::Loading&&aim.model!=s.aim.model){
        if s.phase==Phase::Loading{call(RELEASE,&[s.aim.model]);s.release(now)}
        return false
    }
    if s.phase==Phase::Free{
        if elapsed(now,s.since)<s.retry || (i!=DESK&&sc.count()>=MAX)
            || !permitted(at,i,NONE,p,cam){return false}
        let model=aim.model;
        if !yes(if i==DESK{VALID}else{IS_PED_MODEL},&[model]){
            failure(i,s,now,c,b"invalid model");return false
        }
        s.retry=0;
        s.aim=aim;
        call(REQUEST,&[model,0]);
        s.set(Phase::Loading,now);
        return false
    }
    let k=s.aim.model;
    if !yes(MODEL_LOADED,&[k]){
        if elapsed(now,s.since)>5500{failure(i,s,now,c,b"stream timeout")}
        return false
    }
    if i==DESK{
        let (lo,hi)=dimensions(k);
        let Some((prop,depth))=desk(c,(c.desk as usize-1+s.attempt)%3,lo,hi)else{
            failure(i,s,now,c,b"desk envelope rejected");return false
        };
        s.aim=prop;
        sc.depth=depth;
    }else{s.aim=aim}
    if !permitted(at,i,NONE,p,cam)||!capacity(i)||(i!=DESK&&sc.count()>=MAX){
        call(RELEASE,&[k]);s.retry=900;s.release(now);return false
    }
    let mut handle=AlignedId(NONE);
    let position=s.aim.spawn(i,c).into();
    let success=unsafe{
        if i==DESK{spawnObject(k,position,&mut handle.0)}
        else{spawnPed(k,position,s.aim.yaw,&mut handle.0)}
    };
    let id=handle.0;
    if success!=0&&id.valid()&&id!=player&&!sc.slots.iter().any(|slot|slot.id==id){
        s.id=id;
        s.set(Phase::Created,now);
        // spawnPed is allowed to yield and sets visibility itself. The spawn
        // coordinate already includes lift compensation. Hide before any wait,
        // then re-check the camera and occupied seat on a later settled frame.
        if ours(id,i,k,player)==Some(true){place(i,s,now)}
        call(RELEASE,&[k]);
    }else{failure(i,s,now,c,b"spawn refused")}
    true
}


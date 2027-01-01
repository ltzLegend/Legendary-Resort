// One leased camera, released on stand, loss of gameplay, actor swap and plugin reload.
// No collision, transform, controls or character tasks are changed here.
struct Shot {id:&'static [u8],eye:V,aim:V,focus:V,button:V,fov:f32,kind:u8}
include!("shots.rs");
include!("reels45.rs");
/// How a guest sees the machine he plays: the whole of it, straight on and from over his own head, so that he does not
/// stand in his own way (seen live, 22 Dec 2026). Metres out of the glass from the middle of the reels, then up along it for the eye and for
/// the point looked at, the width of view, and how much higher and further right the eye is.
const SEE:[f32;6]=[1.20,0.23,0.10,50.,0.42,0.];
/// Holding the left trigger: close to the reels.
const SEE_NEAR:[f32;6]=[0.74,0.09,0.02,42.,0.,0.];
fn reels(id:&[u8])->Option<&'static Reels>{REELS.iter().find(|r|r.id.as_bytes()==id)}
/// The middle of a machine's reels, the guest's right along them, and the way out to him: site metres.
pub(crate) fn before(id:&[u8])->Option<(V,V,V)>{let r=reels(id)?;let n=|a:[f32;3]|{let l=(a[0]*a[0]+a[1]*a[1]).sqrt().max(1e-6);[a[0]/l,a[1]/l,0.]};let x=n(r.across);
 let u=r.up;let o=[u[1]*x[2]-u[2]*x[1],u[2]*x[0]-u[0]*x[2],0.];Some((r.at,x,n(o)))}
fn seen_from(r:&Reels,q:[f32;6])->(V,V,f32){
 let n=|a:[f32;3]|{let l=(a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt().max(1e-6);[a[0]/l,a[1]/l,a[2]/l]};let (x,mut u)=(n(r.across),n(r.up));
 // the feature banks' glass stands upright: the guest still sees it from above his own head, so his view leans as if it lay back a little
 if u[2]>0.999{let (sn,cs)=(0.0698,0.9976);u=[x[1]*sn,-x[0]*sn,cs]}
 // out of the glass, toward the guest. Site metres are left-handed seen from above (d grows toward the guests' side), so the
 // way out is up x across
 let o=[u[1]*x[2]-u[2]*x[1],u[2]*x[0]-u[0]*x[2],u[0]*x[1]-u[1]*x[0]];
 // a low window (the old Heritage cabinets): from a little higher, or his own head stands in front of the reels
 // The one-armed machines stand low and the throne's stool high: there he looks from further up and nearer.
 let (lift,near)=if q[4]<=0.{(0.,0.)}else if r.id.starts_with("00H"){(0.30,0.15)}else if r.id.starts_with("00V"){(0.20,0.11)}else{(0.12+if r.at[2]<10.{(8.36-r.at[2]).clamp(0.,0.25)*0.6}else{0.},0.10)};let wide=if q[4]>0.&&r.id.starts_with("00H"){q[3]-6.}else{q[3]};
 (std::array::from_fn(|i|r.at[i]+o[i]*(q[0]-near)+u[i]*q[1]+x[i]*q[5]+if i==2{q[4]+lift}else{0.}),std::array::from_fn(|i|r.at[i]+u[i]*q[2]+x[i]*q[5]),wide)
}
/// The guest's own look at a teller: from beside his right ear, wherever he stands at the counter, so that he is not in his own way. The
/// teller stands in the left third of the picture; the page lies to the right of him.
fn at_cage(s:&Shot,g:V)->(V,V,f32){
 let (x,d)=((g[0]+0.12).clamp(102.95,104.05),(g[1]+0.44).clamp(s.focus[1]+0.12,s.focus[1]+0.66));
 let (a,b)=(s.focus[0]-x,s.focus[1]-d);let (r,yaw)=((a*a+b*b).sqrt(),b.atan2(a)+0.26);
 ([x,d,s.focus[2]+1.66],[x+r*yaw.cos(),d+r*yaw.sin(),s.focus[2]+1.36],s.fov)
}
/// From his chair at The Final Table: eye, aim (site metres), field of view; and with the left trigger held, down to the board and his cards.
/// When everything is in the middle the picture draws back until both hands and the board can be read on the big screen.
const STAGE_ALLIN:(V,V,f32)=([101.20,5.00,9.70],[100.30,-3.60,9.35],50.);
/// The new champion: the stage with its screen, the hall behind the picture; then he himself, with everybody on their feet behind him.
fn champion_view(ms:u32)->Option<(V,V,f32)>{
 let t=ms as f32/1000.;let mix=|a:V,b:V,k:f32|->V{std::array::from_fn(|i|a[i]+(b[i]-a[i])*k)};
 if t<7.6{let k=t/7.6;Some((mix([101.95,3.75,10.15],[101.45,2.55,9.95],k),mix([100.30,-3.80,9.45],[100.34,-3.80,9.55],k),60.))}
 else if t<17.5{let k=(t-7.6)/9.9;Some((mix([103.35,-3.55,9.42],[102.75,-2.75,9.16],k),mix([101.25,-0.70,8.72],[101.42,-0.80,8.72],k),48.-6.*k))}else{None}
}
const STAGE_VIEW:(V,V,f32)=([101.35,-0.60,9.86],[100.20,-3.00,8.68],66.);const STAGE_NEAR:(V,V,f32)=([101.02,-1.02,9.42],[100.46,-1.86,8.22],54.);
impl Director{
 /// Where the guest's eyes are while he talks to a teller through his own camera.
 pub(super) fn face_to_face(&self)->Option<V>{self.shot.filter(|s|s.kind==5&&caged()).map(|s|at_cage(s,self.guest).0)}
}
#[cfg(test)]pub(super) fn at_cage_for_tests(id:&[u8],g:V)->(V,V,f32){SHOTS.iter().find(|s|s.id==id).map(|s|at_cage(s,g)).unwrap()}
/// The guest is looking at a teller (the page then lies beside her).
pub(crate) fn caged()->bool{HANDLE.load(Ordering::Acquire)!=0&&SHOTS.get(ACTIVE.load(Ordering::Acquire) as usize).is_some_and(|s|s.kind==5)}
/// The four corners of one cell of the window on the screen: reel, row from the top.
pub(super) fn cell(id:&[u8],reel:usize,row:usize,k:f32)->Option<[[f32;2];4]>{
 let r=reels(id)?;if HANDLE.load(Ordering::Acquire)==0||reel>=r.count as usize||row>2{return None}
 let (a,b)=(reel as f32-(r.count as f32-1.)*0.5,1.-row as f32);let h=0.5*k;
 let at=|x:f32,y:f32|project(std::array::from_fn(|i|r.at[i]+r.across[i]*(a+x)+r.up[i]*(b+y)));
 Some([at(-h,h)?,at(h,h)?,at(h,-h)?,at(-h,-h)?])
}
/// A place on the machine's glass on the screen: across and up from the middle of the reel window, in parts of it.
pub(super) fn glass(id:&[u8],u:f32,v:f32)->Option<[f32;2]>{
 let r=reels(id)?;if HANDLE.load(Ordering::Acquire)==0{return None}
 project(std::array::from_fn(|i|r.at[i]+r.across[i]*r.count as f32*u+r.up[i]*3.*v))
}
/// The same through a plain lens, for pictures made without the game.
#[cfg(test)]pub(super) fn pinhole(id:&[u8],u:f32,v:f32,aspect:f32)->Option<[f32;2]>{
 let r=reels(id)?;let (e,a,fov)=seen_from(r,SEE);let (e,a)=(world(e),world(a));let p=world(std::array::from_fn(|i|r.at[i]+r.across[i]*r.count as f32*u+r.up[i]*3.*v));
 let sub=|a:V,b:V|[a[0]-b[0],a[1]-b[1],a[2]-b[2]];let dot=|a:V,b:V|a[0]*b[0]+a[1]*b[1]+a[2]*b[2];let unit=|a:V|{let l=dot(a,a).sqrt();[a[0]/l,a[1]/l,a[2]/l]};
 let f=unit(sub(a,e));let s=unit([f[1],-f[0],0.]);let u=[s[1]*f[2]-s[2]*f[1],s[2]*f[0]-s[0]*f[2],s[0]*f[1]-s[1]*f[0]];let d=sub(p,e);let z=dot(d,f);let t=(fov.to_radians()*0.5).tan();
 Some([0.5+dot(d,s)/z/(2.*t*aspect),0.5-dot(d,u)/z/(2.*t)])
}
const CREATE:u64=0xD81D29F467466460;
const POINT:u64=0xE3C5BF3D6B74C6CB;
const RENDER:u64=0x1B6BD1B0CCD7EE98;
const DESTROY:u64=0x2802AEBAB1981F49;
const EXISTS_CAM:u64=0x89B028FBEAC52BA8;
const OWNED:u64=0x3AC92C60BBEA0759;
const FREE:u64=0xB7CB1BED799F158E;
const PROJECT:u64=0x3374F13934AF2850;
const ASPECT:u64=0xF9F0FE6C20641BA6;
static HANDLE:AtomicU32=AtomicU32::new(0);
#[derive(Default)]
pub(super) struct Director{ shot:Option<&'static Shot>, start:u32, pending:bool,ready:bool,/** another camera had the picture when this one was wanted */taken:Option<u32>,/** The Final Table: what goes on there and since when; how far the picture has drawn back */scene:(u8,u32),tense:f32,drawn:u32,won:bool,
 /// Where the eye is and looks by itself (world), and how far the guest has turned it: right and up, in radians.
 eye:V,aim:V,turn:[f32;2],goal:[f32;2],seen:u32,moved:bool,
 /// How far he has bent down to the cards (0 to 1), how fast, and since when.
 near:f32,rush:f32,since:u32,fov:f32,bent:bool,set:bool,
 /// Where the guest stands (site metres), for the views that go by him.
 pub(super) guest:V }
/// The furthest the guest can turn: to either side, down, up.
const SIDE:f32=1.30;const DOWN:f32=0.35;const UP:f32=0.85;
pub(super) fn stick(v:i16)->f32{let a=(v as f32/32767.).clamp(-1.,1.);let b=((a.abs()-0.16)/0.84).max(0.);b*b.sqrt()*a.signum()}
/// The point looked at after turning by `t`, seen from `eye`.
pub(super) fn turned(eye:V,aim:V,t:[f32;2])->V{
 let (x,y,z)=(aim[0]-eye[0],aim[1]-eye[1],aim[2]-eye[2]);let r=(x*x+y*y+z*z).sqrt().max(1e-3);
 let yaw=y.atan2(x)-t[0];let pitch=(z.atan2((x*x+y*y).sqrt())+t[1]).clamp(-1.45,0.70);
 [eye[0]+r*pitch.cos()*yaw.cos(),eye[1]+r*pitch.cos()*yaw.sin(),eye[2]+r*pitch.sin()]
}
pub(super) fn release(ease:bool){
 ACTIVE.store(u32::MAX,Ordering::Release);
 let c=HANDLE.swap(0,Ordering::AcqRel) as u64;
 if c==0 || !yes(EXISTS_CAM,&[c]){return}
 if yes(OWNED,&[c]){call(RENDER,&[0,ease as u64,if ease{240}else{0},1,0,0]);}
 call(DESTROY,&[c,0]);
}
fn camera_name()->u64{
 let mut h=0u32;
 for &b in b"default_scripted_camera"{
    h=h.wrapping_add(b as u32); h=h.wrapping_add(h<<10);h^=h>>6;
 }
 h=h.wrapping_add(h<<3);h^=h>>11;h.wrapping_add(h<<15)as u64
}
#[repr(C,align(16))]
struct Output([f32;4]);
fn project(at:V)->Option<[f32;2]>{
 let (mut x,mut y)=(Output([f32::NAN;4]),Output([f32::NAN;4]));
 let v=world(at);
 if !yes(PROJECT,&[xy(v),f(v[2]),&mut x as *mut Output as u64,&mut y as *mut Output as u64]){return None}
 let uv=[x.0[0],y.0[0]];
 uv.iter().all(|z|(0.0..=1.0).contains(z)).then_some(uv)
}
impl Director{
 pub(super) fn clear(&mut self){
    if self.shot.is_some(){release(false);crate::display::reset_framing()}
    *self=Self::default()
 }
 pub(super) fn viewing(&self)->bool{
    let c=HANDLE.load(Ordering::Acquire)as u64;
    c!=0 && yes(EXISTS_CAM,&[c]) && (self.pending || yes(OWNED,&[c]))
 }
 pub(super) fn update(&mut self,id:Option<&[u8]>,now:u32){
    if self.shot.map(|s|s.id)==id{return}
    if self.shot.is_some(){release(true);crate::display::reset_framing();*self=Self{guest:self.guest,..Self::default()}}
    let Some(id)=id else{self.taken=None;return};
    if self.taken.is_some_and(|a|now.wrapping_sub(a)<400){return}
    let Some((index,s))=SHOTS.iter().enumerate().find(|(_,s)|s.id==id) else{return};
    self.shot=Some(s);self.start=now;crate::display::reset_framing();
    if [CREATE,POINT,RENDER,DESTROY,EXISTS_CAM,OWNED,FREE,PROJECT,ASPECT].iter().any(|&n|unsafe{nativeExists(n)}==0)
       || !yes(FREE,&[]){
       // the game's wandering camera, for instance: it is asked again until the view is free
       if self.taken.is_none(){message(c"41Q station view unavailable or another camera in use");}self.shot=None;self.taken=Some(now);return}
    self.taken=None;
    // Over the right shoulder at the chair actually chosen, including the
    // far side of a poker table. The asset basis used for projection stays fixed.
    let (mut origin,mut target)=(s.eye,s.aim);let mut wide=s.fov;
    if s.kind==1{if let Some(r)=reels(s.id){(origin,target,wide)=seen_from(r,SEE)}}
    // at a wheel he sees the dealer work, not only the cloth from above
    if s.kind==4{if let Some(q)=core::str::from_utf8(s.id).ok().and_then(|id|crate::display::wheel_view(id,false)){(origin,target,wide)=q}}
    if s.kind==5{(origin,target,wide)=at_cage(s,self.guest)}
    if s.kind==3{
       if let Some(chair)=performance::current().filter(|m|m.id==id){
          let (x,d)=(chair.foot[0]-s.focus[0],chair.foot[1]-s.focus[1]);
          let r=(x*x+d*d).sqrt().max(0.10);
          // Over the guest's right shoulder, high enough that his head never covers his own cards or bet: he leans 0.42 m in
          // front of his chair's mark, the top of his hair at 1.50 (measured live, 21 Dec 2026).
          // At baccarat his own bet lies right in front of him, so there the eye is further over the shoulder and a little ahead; at blackjack too since he can wear a hat (31 December
          // 2026: its brim lay over his bet and his cards).
          let (side,ahead)=if matches!(s.id,b"01"|b"02"|b"03"|b"T03"|b"T06"){(0.54,0.16)}else if matches!(s.id,b"13"|b"14"|b"15"|b"F1"|b"16"){(0.50,0.13)}else{(0.50,0.14)};
          origin=[chair.foot[0]+(d*side-x*ahead)/r,chair.foot[1]-(x*side+d*ahead)/r,chair.foot[2]+2.20];
          target=[s.focus[0],s.focus[1],chair.foot[2]+2.20-0.966*(r*r+0.1156).sqrt()];
       }
    }
    // The Final Table is played before a big screen: he sees it over the champion and the dealer, and the felt below
    if s.id==b"F1"{(origin,target,wide)=STAGE_VIEW}
    let eye=world(origin);let aim=world(target);self.eye=eye;self.aim=aim;self.seen=now;
    let fov=if s.id==b"F1"{wide}else if s.kind==3{62.}else{wide};self.fov=fov;
    let Some(cam)=read::<u32>(CREATE,&[camera_name(),xy(eye),f(eye[2]),0,0,f(fov),1,2]).filter(|&v|v!=0&&v!=u32::MAX)else{return};
    let c=cam as u64;
    if !yes(EXISTS_CAM,&[c]){return}
    HANDLE.store(cam,Ordering::Release);ACTIVE.store(index as u32,Ordering::Release);
    call(POINT,&[c,xy(aim),f(aim[2])]);
    call(RENDER,&[1,1,345,1,0,0]);
    self.pending=true;
    crate::display::start_framing();
    message(c"41Q station camera requested");
 }
 pub(super) fn at_machine(&self)->bool{self.shot.is_some_and(|s|s.kind==1)}
 /// The right stick turns the guest's head. Pressing it looks ahead again, and so does any key at a slot machine.
 pub(super) fn look(&mut self,stick_:Option<[i16;2]>,ahead:bool,t:u32){
    let dt=(t.wrapping_sub(self.seen)).min(60) as f32/1000.;self.seen=t;
    if self.shot.is_none()||self.pending{return}
    if ahead{self.goal=[0.;2]}
    if let Some([x,y])=stick_{
        self.goal[0]=(self.goal[0]+stick(x)*2.1*dt).clamp(-SIDE,SIDE);self.goal[1]=(self.goal[1]+stick(y)*1.5*dt).clamp(-DOWN,UP);
    }
    let k=1.-(-14.*dt).exp();
    for i in 0..2{let d=self.goal[i]-self.turn[i];if d.abs()>1e-5{self.turn[i]+=if d.abs()<2e-4{d}else{d*k};self.moved=true}}
 }
 /// The mouse turns his head at once, as far as it went.
 pub(super) fn glance(&mut self,by:[f32;2]){
    if self.shot.is_none()||self.pending{return}
    self.goal[0]=(self.goal[0]+by[0]*1.6).clamp(-SIDE,SIDE);self.goal[1]=(self.goal[1]-by[1]*1.1).clamp(-DOWN,UP);
 }
 /// While the left trigger is held the guest looks at the cards from close by.
 pub(super) fn lean_in(&mut self,held:bool,t:u32){
    let mut left=(t.wrapping_sub(self.since)).min(60) as f32/1000.;self.since=t;
    if self.shot.is_none()||self.pending{return}
    let goal=if held{1.}else{0.};if self.near==goal&&self.rush==0.{return}
    while left>1e-5{let h=left.min(0.008);self.rush+=(121.*(goal-self.near)-22.*self.rush)*h;self.near+=self.rush*h;left-=h}
    if (self.near-goal).abs()<0.0008&&self.rush.abs()<0.004{self.near=goal;self.rush=0.}
    self.moved=true;
 }
 fn view(&self,s:&Shot)->(V,V,f32){
    let mix=|a:V,b:V,k:f32|->V{std::array::from_fn(|i|a[i]+(b[i]-a[i])*k)};
    let (home,to,wide)=if self.tense>0.{let k=self.tense.min(1.);let k=k*k*(3.-2.*k);(mix(self.eye,world(STAGE_ALLIN.0),k),mix(self.aim,world(STAGE_ALLIN.1),k),self.fov+(STAGE_ALLIN.2-self.fov)*k)}else{(self.eye,self.aim,self.fov)};
    let k=self.near.clamp(0.,1.);if k==0.{return (home,to,wide)}
    let chair=performance::current().map_or(3,|m|m.n);
    let (eye,aim,fov)=match core::str::from_utf8(s.id).ok().filter(|id|s.kind==3&&crate::display::blackjack(id)).and_then(|id|crate::display::closer(id,chair)){
       Some((e,a,f))=>(world(e),world(a),f),
       None if s.kind==1&&reels(s.id).is_some()=>{let (e,a,f)=reels(s.id).map(|r|seen_from(r,SEE_NEAR)).unwrap_or((s.eye,s.aim,s.fov));(world(e),world(a),f)}
       None if s.kind==4&&core::str::from_utf8(s.id).is_ok_and(crate::display::wheel)=>{let (e,a,f)=core::str::from_utf8(s.id).ok().and_then(|id|crate::display::wheel_view(id,true)).unwrap_or((s.eye,s.aim,s.fov));(world(e),world(a),f)}
       None if s.id==b"16"=>{let (e,a,f)=crate::display::closer16(chair).unwrap_or((s.eye,s.aim,s.fov));(world(e),world(a),f)}
       None if s.id==b"F1"=>{let (e,a,f)=STAGE_NEAR;(world(e),world(a),f)}
       None if s.id==b"04"=>{let (e,a,f)=crate::display::moves51::dice_view(crate::display::place_of().unwrap_or(chair));let c=crate::display::Cloth::of("04");(world(c.map_or(s.eye,|c|c.site(e[0],e[1],e[2]))),world(c.map_or(s.aim,|c|c.site(a[0],a[1],a[2]))),f)}
       None=>{let k=if s.kind==3{0.42}else{0.26};(std::array::from_fn(|i|self.eye[i]+(self.aim[i]-self.eye[i])*k),self.aim,self.fov*if s.kind==3{0.78}else{0.80})}
    };
    (mix(home,eye,k),mix(to,aim,k),wide+(fov-wide)*k)
 }
 fn away(&self)->f32{self.turn[0].abs().max(self.turn[1].abs())}
 pub(super) fn tick(&mut self,t:u32){
    let Some(s)=self.shot else{return};
    let c=HANDLE.load(Ordering::Acquire)as u64;if c==0{return}
    let age=t.wrapping_sub(self.start);
    if !yes(EXISTS_CAM,&[c])||!yes(OWNED,&[c]){
        if age<580 && self.pending{return}
        release(false);crate::display::reset_framing();
        message(c"41Q station camera unavailable, returning to gameplay view");return
    }
    if age<305{return}
    self.pending=false;
    if s.kind==1&&testing()&&crate::display::poll_tune(t,tune_text){message(c"Floor49 slot view read")}
    let close=match (s.kind,reels(s.id),crate::display::tuned_see()){(1,Some(r),Some(q))=>Some(seen_from(r,q)),(1,..)=>None,_=>core::str::from_utf8(s.id).ok().and_then(crate::display::tuned_view)};if close.is_some()||self.set{self.moved=true;self.bent=true}self.set=close.is_some();
    let mut close=close;let mut own=false;
    if s.id==b"F1"{
        let kind=crate::final41::moment();if self.scene.0!=kind{self.scene=(kind,t)}
        let goal=if kind==1{1.}else{0.};let step=(t.wrapping_sub(self.drawn)).min(60) as f32/1000.;self.drawn=t;
        if self.tense!=goal{self.tense+=(goal-self.tense).clamp(-step/0.9,step/1.7);if (goal-self.tense).abs()<0.0005{self.tense=goal}self.moved=true;self.bent=true}
        if kind==2&&close.is_none(){if let Some(v)=champion_view(t.wrapping_sub(self.scene.1)){close=Some(v);self.moved=true;self.bent=true;own=true}}
        // and back to his own view of the table when it is over
        if self.won&&!own{self.moved=true;self.bent=true}
        self.won=own;
    }
    if self.moved{self.moved=false;
        let (eye,aim,fov)=close.map_or_else(||self.view(s),|(e,a,f)|(world(e),world(a),f));let k=1.-self.near.clamp(0.,1.);let q=turned(eye,aim,self.turn.map(|a|a*(0.35+0.65*k)));
        const PLACE:u64=0x611B6219061182BE;const WIDE:u64=0x77262BD6D89991A6;
        if self.rush!=0.||self.near>0.||self.bent{self.bent=self.near>0.;if unsafe{nativeExists(PLACE)!=0&&nativeExists(WIDE)!=0}{call(PLACE,&[c,xy(eye),f(eye[2]),0]);call(WIDE,&[c,f(fov)]);}}
        call(POINT,&[c,xy(q),f(q[2])]);}
    let aspect=read::<f32>(ASPECT,&[]).filter(|a|(1.1..4.0).contains(a)).unwrap_or(16./9.);
    let center=project(if s.kind>=3{s.aim}else{s.focus});
    if age>720 && center.is_none() && self.away()<0.02 && s.kind<3{
        release(false);crate::display::reset_framing();message(c"41Q lost focus on cabinet");return
    }
    let [x,y]=center.unwrap_or([0.5,0.415]);
    let mut h=0.445;
    let mut hit=None;
    if s.kind==1{
        let half=if s.focus[2]>10.{0.595}else{0.547};
        let mut high=s.focus;high[2]+=half;
        let mut low=s.focus;low[2]-=half;
        if let (Some(a),Some(b))=(project(high),project(low)){h=(b[1]-a[1]).clamp(0.36,0.69)}
        hit=project(s.button).filter(|v|v[1]>y+h*0.49);
    }
    // At a machine nothing is drawn over the glass, so nothing has to go while the guest looks elsewhere.
    crate::display::place(if s.kind==5{[0.715,0.5,0.53]}else{[if s.kind>=3{0.5}else{x.clamp(0.42,0.58)},y.clamp(h*0.5+0.012,0.94-h*0.5),h]},aspect,hit,age);
    if !self.ready&&age>415{
        self.ready=true;
        if let Ok(t)=std::ffi::CString::new(format!("41Q camera confirmed {}  at {:.3},{:.3}  height {:.3}  deck {:?}",String::from_utf8_lossy(s.id),x,y,h,hit)){
            unsafe{logLine(t.as_ptr())}
        }
    }
 }
}
impl Director{
 pub(super) fn transitioning(&self,time:u32)->bool{
    HANDLE.load(Ordering::Acquire)>0 && (self.pending||time.wrapping_sub(self.start)<430)
 }
}
pub(super) fn at(u:f32,v:f32,z:f32)->Option<[f32;2]>{
 let n=ACTIVE.load(Ordering::Acquire) as usize;
 let s=SHOTS.get(n)?;
 if s.kind<3||HANDLE.load(Ordering::Acquire)==0{return None}
 let [x,d,h]=s.focus;
 let a=s.eye[0]-x;let b=s.eye[1]-d;
 let r=(a*a+b*b).sqrt();
 if r<0.05{return None}
 project([x+(b*u-a*v)/r,d-(a*u+b*v)/r,h+z])
}
static ACTIVE:AtomicU32=AtomicU32::new(u32::MAX);

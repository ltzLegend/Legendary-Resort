// Test-only replacement for the import table. The actual driver and task argument packing run unchanged.
use std::sync::{Mutex,MutexGuard,LazyLock};
use std::time::Instant;
const PLAYER_ID:Id=Id(80,804);
#[derive(Copy,Clone,Default)]
struct Actor{
 id:Id,key:u64,shown:bool,fixed:bool,is_object:bool,
 anchor:Id,where_:V,walk_to:Option<P>,speed:f32,cheering:bool
}
struct Mock{
 ents:[Actor;12],serial:u64,player:P,now:u32,live:bool,screen:bool,nav:bool,permit:bool,
 calls:u32,creations:u32,trays:u32,cheers:u32,drops:u32,bad:u32,reveals:u32,requested:i32,
 out:[u64;2],occupied:Option<P>,broken_link:bool
}
impl Default for Mock{
 fn default()->Self{Self{ents:[Actor::default();12],serial:900,player:P(65.,18.),now:0,live:true,screen:false,nav:true,permit:true,calls:0,creations:0,trays:0,cheers:0,drops:0,bad:0,reveals:0,requested:0,out:[0;2],occupied:None,broken_link:false}}
}
static RUN:Mutex<()>=Mutex::new(());
static HOST:LazyLock<Mutex<Mock>>=LazyLock::new(||Mutex::new(Mock::default()));
fn host()->MutexGuard<'static,Mock>{HOST.lock().unwrap_or_else(|e|e.into_inner())}
fn reset()->MutexGuard<'static,()>{
 let g=RUN.lock().unwrap_or_else(|e|e.into_inner());
 for i in 0..BOOK.len(){track(i,NONE,0);BOOK[i].loading.store(0,Relaxed);}
 EVENT.store(0,Relaxed);
 *host()=Mock::default();g
}
fn unpack(v:u64)->f32{f32::from_bits(v as u32)}
fn unpack_w(v:u64,z:u64)->V{[unpack(v),unpack(v>>32),unpack(z)]}
unsafe fn GetTickCount64()->u64{host().now as u64}
unsafe fn logLine(_line:*const c_char){}
unsafe fn scriptSpawnCount(kind:i32,count:*mut i32,limit:*mut i32)->i32{
 let h=host();
 *count=h.ents.iter().filter(|a|a.id.valid()&&a.is_object==(kind==2)).count() as i32;
 *limit=if h.permit{if kind==2{2}else{8}}else{*count};h.permit as i32
}
unsafe fn spawn(key:u64,p:Xyz,id:*mut Id,obj:bool)->i32{
 let mut h=host();
 assert!(!h.screen&&h.permit);
 let Some(k)=h.ents.iter().position(|a|!a.id.valid())else{return 0};
 h.serial+=1;*id=Id(k as u64+1,h.serial);
 let z=p.2+if obj{0.}else{1.};
 if !obj{assert!((ROOT-z).abs()<0.16);h.creations+=1}else{h.trays+=1}
 h.ents[k]=Actor{id:*id,key,shown:true,is_object:obj,where_:[p.0,p.1,z],..Actor::default()};
 1
}
unsafe fn spawnPed(key:u64,p:Xyz,_yaw:f32,id:*mut Id)->i32{spawn(key,p,id,false)}
unsafe fn spawnObject(key:u64,p:Xyz,id:*mut Id)->i32{spawn(key,p,id,true)}
fn call(n:u64,a:&[u64])->*const u64{
 let mut h=host();h.calls+=1;
 let id=if a.len()>1{Id(a[0],a[1])}else{NONE};
 let slot=h.ents.iter().position(|e|id.valid()&&e.id==id);
 let who=slot.map(|s|h.ents[s]).unwrap_or_default();
 let mut out=[0u64;2];
 out[0]=match n{
  PLAYER=>{out[1]=PLAYER_ID.1;PLAYER_ID.0},
  TIMER=>h.now as u64,
  CAMERA=>{let v=h.player.w(ROOT+0.5);out[1]=f(v[2]);xy(v)},
  POSITION=>{let v=if id==PLAYER_ID{h.player.w(ROOT)}else{who.where_};out[1]=f(v[2]);xy(v)},
  PLAYING=>h.live as u64,IS_PLAYER=>(id==PLAYER_ID)as u64,IS_PED_MODEL|VALID|MODEL_LOADED=>1,
  EXISTS=>slot.is_some()as u64, MODEL=>who.key,

  SPHERE|ON_SCREEN|PROJECT=>h.screen as u64,
  CLOSEST=>{let p=P::site(unpack_w(a[0],a[1]));let hit=h.occupied.is_some_and(|q|(q-p).len()<unpack(a[2]));
     if hit{unsafe{*(a[5]as *mut Id)=Id(333,444)}}hit as u64},
  REQUEST=>{h.requested+=1;0},RELEASE=>{h.requested-=1;0},
  DELETE|DELETE_OBJ=>{let victim=unsafe{*(a[0]as *const Id)};
     let k=h.ents.iter().position(|e|e.id==victim).expect("only own, unreleased handles");
     let entity=h.ents[k];assert!(CAST.contains(&entity.key)||DRINKS.contains(&entity.key));
     assert_eq!(entity.is_object,n==DELETE_OBJ);
     h.ents[k]=Actor::default();h.drops+=1;0},
  _=>{
    let k=slot.expect("every mutating or identity query must target a live receipt");
    if !CAST.contains(&who.key)&&!DRINKS.contains(&who.key){h.bad+=1}
    match n{
      OBJECT=>who.is_object as u64,PED=>(!who.is_object)as u64,VISIBLE=>who.shown as u64,
      COLLISION=>h.nav as u64,FALLING|DEAD|RAGDOLL|SPEECH=>0,BONE=>{assert_eq!(a[2],HAND);54},
      DISPLAY=>{if a[2]==1{
        assert!(!h.screen&&h.nav);
        if !who.is_object{assert!((who.where_[2]-ROOT).abs()<0.02);assert!(!who.fixed)}
        else{assert!(who.anchor.valid())}
        h.reveals+=1
      }h.ents[k].shown=a[2]==1;0},
      HEADING|ALPHA|BLOCK|TOUCH=>0,
      FREEZE=>{h.ents[k].fixed=a[2]!=0;0},
      SET_POS=>{assert!(!who.shown);h.ents[k].where_=unpack_w(a[2],a[3]);0},
      ATTACH=>{assert_eq!(a[4],54);assert!(!who.shown);h.ents[k].anchor=Id(a[2],a[3]);0},
      LINKED=>(!h.broken_link&&who.anchor==Id(a[2],a[3]))as u64,
      STOP|CLEAR|TURN=>{h.ents[k].walk_to=None;h.ents[k].cheering=false;0},
      SCENARIO=>{assert_eq!(a[2],CHEER);assert!(CAST[4..].contains(&who.key));h.ents[k].cheering=true;
         h.ents[k].walk_to=None;h.cheers+=1;0},
      USING=>who.cheering as u64,
      GO=>{let v=[unpack(a[2]),unpack(a[3]),unpack(a[4])];assert_eq!(v[2],FLOOR);
         assert!(who.shown&&!who.fixed&&!who.is_object);let d=P::site(v);
         h.ents[k].walk_to=Some(d);h.ents[k].speed=unpack(a[5]);0},
      _=>panic!("unexpected call {n:x}"),
    }
  }
 };
 h.out=out;h.out.as_ptr()
}
fn advance(dt:u32){
 let mut h=host();h.now=h.now.wrapping_add(dt);
 for e in &mut h.ents{
   if let Some(p)=e.walk_to{
     let a=P::site(e.where_);
     let v=p-a;
     let d=e.speed*dt as f32/1000.;
     if v.len()<d{e.walk_to=None;e.where_=p.w(ROOT)}
     else{e.where_=(a+v.unit()*d).w(ROOT)}
   }
 }
}
fn play(scene:&mut Scene,c:&Config,n:usize){
 for _ in 0..n{advance(17);tick(scene,c,observe().unwrap());}
}
fn opts()->Config{let mut c=EMPTY;parse_config(DEFAULTS,&mut c).unwrap();c}


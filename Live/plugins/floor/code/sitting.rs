// The part of sitdown.rs that speaks with the game: on the script's own turn, once a picture. Whoever begins a way ends it: `quit` lets him go wherever he is.
use crate::sitdown::{self as down,Going,WAYS};
const ASK:u64=0xCDE06B4B579D5D52;const HAVE:u64=0xFF64BF35D8009017;const PLAY:u64=0xB818030E885E113A;const PLAYING:u64=0x593B6EB7211B62A3;const MOMENT:u64=0x61D7758C9D8ADFC7;const END:u64=0x2BF15FF56800C95E;
const WHERE:u64=0x6C660BB25792A0F9;const PLACE:u64=0x53E25C7ADC65CCAE;const FACING:u64=0xBA3B9AE430D463F9;const STILL:u64=0x294E68AB82610485;const SOLID:u64=0xF6BAC47309907DF6;
/// The game's helper for his feet: 2 as a player has it, 0 off. On, it lifts all of him by as much as the middle of him is lower than when he stands (measured 30 Dec 2026: 38 cm on the seat).
const FEET:u64=0x900601423C690A47;
/// Everything he is at ends in this very picture. (The gentle way let the game's own getting up go on beside ours: he was seen in two places by turns.)
const NOW:u64=0x834CDF67555CB075;
fn feet(who:Id,on:bool){if has(FEET){call(FEET,&[who.0,who.1,if on{2}else{0}]);}}
#[derive(Clone,Copy)]
struct Walk{g:Going,who:Id,since:u32,s:f32,/** when the movement was last asked for */asked:u32,/** he still walks up to it: how near he has come, and when */goes:Option<(f32,u32)>}
#[cfg(not(test))] fn post()->Option<(Id,V)>{crate::adapter::things::waypost()}
#[cfg(test)] fn post()->Option<(Id,V)>{None}
static GOING:std::sync::Mutex<Option<Walk>>=std::sync::Mutex::new(None);
/// The movement that still covers him after he has sat down: whose, which, since when, and since when the game has him on the seat.
static COVER:std::sync::Mutex<Option<(Id,usize,u32,Option<u32>)>>=std::sync::Mutex::new(None);
/// It is over since then; the helper for his feet comes back when nothing of it is left.
static BARE:std::sync::Mutex<Option<(Id,u32)>>=std::sync::Mutex::new(None);
static HURRY:core::sync::atomic::AtomicBool=core::sync::atomic::AtomicBool::new(false);static WISH:core::sync::atomic::AtomicBool=core::sync::atomic::AtomicBool::new(false);
/// He pushes the stick (or a key): once he is clear of the chair he may go.
pub(super) fn wish(on:bool){WISH.store(on,Ordering::Release)}
fn name(b:&[u8])->u64{crate::cheers::joaat(core::str::from_utf8(b).unwrap_or("")) as u64}
fn number(w:&down::Way)->usize{WAYS.iter().position(|x|std::ptr::eq(x,w)).unwrap_or(0)}
/// Both sets of movements are asked for while he is about, so that they are there when he sits down.
fn fetch(t:u32){static AT:core::sync::atomic::AtomicU32=core::sync::atomic::AtomicU32::new(0);if t.wrapping_sub(AT.load(Ordering::Relaxed))<700{return}AT.store(t,Ordering::Relaxed);if has(ASK){for k in [0,2,4,5]{call(ASK,&[name(WAYS[k].folder)]);}if let Some(id)=read::<Id>(PLAYER,&[]){fetch_plain(id)}}}
fn turned(f:[f32;2])->f32{let (x,y)=(0.9396926*f[0]-0.3420201*f[1],-0.3420201*f[0]-0.9396926*f[1]);(-x).atan2(y)}
fn nobody_there(p:Player,m:&m::Mark,k:usize)->bool{
 let [u,v]=down::beside(k);let foot=world(m.foot);let (s,c)=m.yaw.sin_cos();let at=[foot[0]+c*u-s*v,foot[1]+s*u+c*v,foot[2]+0.95];let mut q=Id::default();
 let ok=flag(CLOSEST,&[xy(at),f(at[2]),f(0.34),1,1,&mut q as *mut Id as u64,0,1,0,0]);(ok==Some(false)&&!q.valid())||(ok==Some(true)&&q==p.who)
}
/// Onto the chair, or (`out`) off it. False: there is no way for him, and the game does it as it always did.
fn begin(p:Player,m:&'static m::Mark,out:bool,t:u32)->bool{
 let ways=down::choice(m.kind,out);let Some(&first)=ways.first() else{return false};
 if [HAVE,PLAY,PLAYING,MOMENT,END,WHERE,PLACE,FACING,STILL,SOLID].iter().any(|&n|!has(n))||!yes(HAVE,&[name(WAYS[first].folder)]){return false}
 let a=&[p.who.0,p.who.1];let Some(at)=read::<V>(WHERE,&[a[0],a[1],0]).filter(|q|q.iter().all(|v|v.is_finite())) else{return false};let foot=world(m.foot);let yaw=turned(p.f);
 // the nearer side, the left one a little rather; never where somebody sits or stands beside the chair
 let mut best:Option<(f32,Going)>=None;for (n,&k) in ways.iter().enumerate(){if !down::room(m,k)||!nobody_there(p,m,k){continue}if let Some(g)=Going::start(&WAYS[k],m,foot,at,yaw){let far=g.far()+if n==1{0.12}else{0.};if best.as_ref().is_none_or(|b|far<b.0){best=Some((far,g))}}}
 let Some((_,g))=best else{return false};quit();HURRY.store(false,Ordering::Release);
 if !out&&g.far()>down::WALKS{if let Some((ball,q))=post(){
    const GO:u64=0x1FBF2ED19E1C9F48;if has(GO){let to=g.goal(foot);call(GO,&[a[0],a[1],ball.0,ball.1,xy([to[0]-q[0],to[1]-q[1],0.]),f(to[2]-q[2]),f(1.),2800,0]);
       if let Ok(mut w)=GOING.lock(){*w=Some(Walk{g,who:p.who,since:t,s:g.enter,asked:t,goes:Some((g.far(),t))})}told(&g,m,"walks up to");return true}
 }}
 if out{if has(NOW){call(NOW,&[a[0],a[1],1,1]);}else{call(FINISH,&[a[0],a[1],1,0]);}}
 let w=set_out(p.who,g,t);if let Ok(mut q)=GOING.lock(){*q=Some(w)}told(&g,m,if out{"gets off"}else{"gets onto"});true
}
fn told(g:&Going,m:&m::Mark,what:&str){if let Ok(l)=std::ffi::CString::new(format!("Floor147 {what} the chair of {} {}: {:.2} m off, {:.2} s",String::from_utf8_lossy(m.id),if down::beside(number(g.way))[0]<0.{"on its left"}else{"on its right"},g.far(),(g.way.till-g.enter)/g.pace)){unsafe{logLine(l.as_ptr())}}}
/// From here on he moves by the way alone.
fn set_out(who:Id,g:Going,t:u32)->Walk{if let Ok(mut b)=BARE.lock(){*b=None}feet(who,false);play(who,&g,g.enter,if g.way.arrives(){0.22}else{0.});call(STILL,&[who.0,who.1,1]);call(SOLID,&[who.0,who.1,0,1,0]);let w=Walk{g,who,since:t,s:g.enter,asked:t,goes:None};put(&w);w}
fn play(who:Id,g:&Going,from:f32,into:f32){
 #[repr(C,align(16))] struct Block([u8;0x100]);let mut b=Block([0;0x100]);let mut set=|at:usize,v:[u8;4]|b.0[at..at+4].copy_from_slice(&v);
 set(0x08,(name(g.way.folder) as u32).to_le_bytes());set(0x0C,(name(g.way.clip) as u32).to_le_bytes());set(0x10,(from/g.way.long).to_le_bytes());set(0x14,g.pace.to_le_bytes());set(0x18,1f32.to_le_bytes());
 set(0x20,into.to_le_bytes());set(0x24,0.25f32.to_le_bytes());set(0x28,(-1i32).to_le_bytes());set(0x38,2560u32.to_le_bytes());set(0x50,(-1f32).to_le_bytes());
 call(PLAY,&[who.0,who.1,b.0.as_ptr() as u64]);
}
fn put(w:&Walk){let q=w.g.stand(world(w.g.mark.foot),w.s);// the two ones: what he is doing goes on (with noughts there every one of his movements ended at once)
 call(PLACE,&[w.who.0,w.who.1,xy(q.at),f(q.at[2]),1,1,0,f(-1.)]);call(FACING,&[w.who.0,w.who.1,f(q.yaw)]);}
fn over(who:Id,k:usize,blend:f32){call(END,&[who.0,who.1,name(WAYS[k].folder),name(WAYS[k].clip),f(blend)]);}
/// One picture further. None: nothing is going. The moment it is at otherwise.
fn onward(p:Player,t:u32)->Option<f32>{
 let mut q=GOING.lock().ok()?;let w=q.as_mut()?;if w.who!=p.who{return None}
 let g=w.g;let by_clock=g.enter+t.wrapping_sub(w.since) as f32*0.001*g.pace;let a=[w.who.0,w.who.1,name(g.way.folder),name(g.way.clip)];
 // the movement's own moment, so that feet and floor stay together when a picture takes long
 let on=yes(PLAYING,&[a[0],a[1],a[2],a[3],3]);let own=if on{read::<f32>(MOMENT,&a).map(|k|k*g.way.long).filter(|s|s.is_finite()&&(s-by_clock).abs()<0.35)}else{None};
 w.s=own.unwrap_or(by_clock).max(w.s);if !on&&t.wrapping_sub(w.asked)>160{w.asked=t;play(w.who,&g,w.s,0.08)}put(w);Some(w.s)
}
/// He can be touched again and goes where he likes. The movement ends in `blend` seconds, unless it is to cover him a little longer.
fn free(w:&Walk){call(STILL,&[w.who.0,w.who.1,0]);call(SOLID,&[w.who.0,w.who.1,1,1,0]);}
/// Still walking up to it. Some(true): he sits down at once after all; None: he is on the way itself.
fn walks(p:Player,t:u32)->Option<bool>{
 let mut q=GOING.lock().ok()?;let w=q.as_mut()?;let (best,at)=w.goes?;let foot=world(w.g.mark.foot);let a=[w.who.0,w.who.1];
 let Some(here)=read::<V>(WHERE,&[a[0],a[1],0]).filter(|q|q.iter().all(|v|v.is_finite())) else{*q=None;return Some(true)};
 let to=w.g.goal(foot);let far=(here[0]-to[0]).hypot(here[1]-to[1]);if far+0.02<best{w.goes=Some((far,t))}
 let hurry=HURRY.load(Ordering::Acquire);if !hurry&&safe_body(p.who)&&far>0.20&&t.wrapping_sub(at)<450&&t.wrapping_sub(w.since)<2600{return Some(false)}
 call(FINISH,&[a[0],a[1],1,0]);
 match Going::start(w.g.way,w.g.mark,foot,here,turned(p.f)).filter(|g|!hurry&&g.far()<0.75&&safe_body(p.who)){Some(g)=>{let new=set_out(w.who,g,t);told(&g,g.mark,"gets onto");*q=Some(new);Some(false)}None=>{*q=None;Some(true)}}
}
/// On his way to the chair. True: he is there, and the game takes over.
fn come(p:Player,t:u32)->bool{
 if let Some(done)=walks(p,t){return done}
 let s=onward(p,t);let mut q=match GOING.lock(){Ok(q)=>q,_=>return true};let Some(w)=*q else{return true};
 if s.is_some_and(|s|s<w.g.way.till)&&!HURRY.load(Ordering::Acquire)&&safe_body(p.who)&&t.wrapping_sub(w.since)<6000{return false}
 *q=None;if arrives(&w,p,t){return true}free(&w);if let Ok(mut c)=COVER.lock(){*c=Some((w.who,number(w.g.way),t,None))}true
}
/// What still covers him goes as soon as the game has him sitting.
fn fade(t:u32,sits:bool){if let Ok(mut c)=COVER.lock(){if let Some((who,k,since,on))=c.as_mut(){if sits&&on.is_none(){*on=Some(t)}if on.is_some_and(|o|t.wrapping_sub(o)>=60)||t.wrapping_sub(*since)>1200{over(*who,*k,0.30);if let Ok(mut b)=BARE.lock(){*b=Some((*who,t))}*c=None}}}
 if let Ok(mut b)=BARE.lock(){if let Some((who,at))=*b{if t.wrapping_sub(at)>420{feet(who,true);*b=None}}}}
/// Getting up, until he is behind the chair or wants to go.
fn rise(p:Player,t:u32){
 fade(t,true);let Some(s)=onward(p,t) else{return};let Ok(mut q)=GOING.lock() else{return};let Some(w)=*q else{return};
 if s<w.g.way.till&&!(s>=w.g.way.free&&WISH.load(Ordering::Acquire))&&safe_body(p.who)&&t.wrapping_sub(w.since)<6000{return}
 *q=None;free(&w);feet(w.who,true);over(w.who,number(w.g.way),0.25)
}
/// Whatever he is at: at an end now, and if he was in the chair's way he stands beside it.
fn quit(){
 if let Ok(mut c)=COVER.lock(){if let Some((who,k,..))=c.take(){over(who,k,0.15);feet(who,true)}}if let Some((who,_))=BARE.lock().ok().and_then(|mut b|b.take()){feet(who,true)}
 let Some(w)=GOING.lock().ok().and_then(|mut q|q.take()) else{return};if w.goes.is_some(){call(FINISH,&[w.who.0,w.who.1,0,0]);return}feet(w.who,true);over(w.who,number(w.g.way),0.15);
 let way=w.g.way;if if way.arrives(){w.s>way.free}else{w.s<way.free}{let foot=world(w.g.mark.foot);let [u,v]=down::beside(number(way));let (s,c)=w.g.mark.yaw.sin_cos();call(PLACE,&[w.who.0,w.who.1,xy([foot[0]+c*u*1.1-s*v,foot[1]+s*u*1.1+c*v,0.]),f(foot[2]+down::TALL),0,0,0,f(-1.)]);}
 free(&w)
}

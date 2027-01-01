// At the craps rail, and at a roulette table: one step up to it, both hands on the padding while the game goes on, now and then a look round, and a step
// back when he leaves. The table would push him off, so he is held there without touching it.
use super::*;
const PLACE:u64=0x53E25C7ADC65CCAE;const FACE:u64=0xBA3B9AE430D463F9;const SOLID:u64=0xF6BAC47309907DF6;const HOLD:u64=0x294E68AB82610485;const CLEAR:u64=0xE9500D321E10C3ED;const PLAYING:u64=0x593B6EB7211B62A3;
/// How long the step takes, there and back (ms), and from where on he counts as gone (m).
const STEP:f32=480.;const FAR:f32=2.0;
/// The game's own way to lean on a railing, and what people do there from time to time.
/// Upright at the rail, both hands on its padding (30 Dec 2026; before that he hung over it on both forearms, which is how one leans on a railing and not how one plays).
const LEAN:(&str,&str)=("ambient@scenarios@stand@counter@shopkeeper@male_a@average@base","base");
/// Only in a test run: another way to stand there, from LegendaryTune.txt (`lean DICTIONARY CLIP`, or `lean none`), read twice a second.
fn lean(t:u32)->Option<(u32,u32)>{
 use std::sync::atomic::{AtomicU32,AtomicU64,Ordering::Relaxed};static AT:AtomicU32=AtomicU32::new(0);static IS:AtomicU64=AtomicU64::new(u64::MAX);
 if super::testing()&&t.wrapping_sub(AT.load(Relaxed))>500{AT.store(t,Relaxed);
    let text=super::tune_text();let l=text.lines().rev().map(str::trim).find(|l|l.starts_with("lean "));
    IS.store(match l.map(|l|l.split_whitespace().collect::<Vec<_>>()).as_deref(){Some([_,"none"])=>0,Some([_,d,c])=>{let h=hash((d,c));(h.0 as u64)<<32|h.1 as u64}_=>u64::MAX},Relaxed);
 }
 match IS.load(Relaxed){u64::MAX=>Some(hash(LEAN)),0=>None,v=>Some(((v>>32) as u32,v as u32))}
}
const IDLES:[(&str,&str);3]=[("ambient@scenarios@stand@counter@shopkeeper@male_a@average@idles@idle_lo","idle_a"),("ambient@scenarios@stand@counter@shopkeeper@male_a@average@idles@idle_lo","idle_b"),
 ("ambient@scenarios@stand@counter@shopkeeper@male_a@average@idles@idle_lo","idle_c")];
pub(super) fn hash(c:(&str,&str))->(u32,u32){(crate::cheers::joaat(c.0),crate::cheers::joaat(c.1))}
/// The shorter way from one heading to another.
fn turned(a:f32,b:f32)->f32{let t=std::f32::consts::TAU;(b-a+t*2.5).rem_euclid(t)-t*0.5}
struct Held{who:Id,from:V,high:f32,yaw:f32,foot:V,to:f32,since:u32,there:bool,leaving:Option<u32>,next:u32,idle:Option<(u32,u32)>,turn:usize,asked:u32,based:Option<(u32,u32)>}
#[derive(Default)] pub(super) struct Rail{at:Option<Held>}
unsafe fn plays(id:Id,c:(u32,u32))->bool{yes(PLAYING,&[id.0,id.1,c.0 as u64,c.1 as u64,3])}
unsafe fn put(h:&Held,k:f32,back:bool){
 let e=k*k*(3.-2.*k);let e=if back{1.-e}else{e};let q=world([h.from[0]+(h.foot[0]-h.from[0])*e,h.from[1]+(h.foot[1]-h.from[1])*e,h.foot[2]]);
 // placing him turns him as well: his heading is told right after it
 call(PLACE,&[h.who.0,h.who.1,xy(q),f(h.high),0,0,0,f(-1.)]);call(FACE,&[h.who.0,h.who.1,f(if back{h.to}else{h.yaw+turned(h.yaw,h.to)*e})]);
}
impl Rail{
 /// Once a frame. `m`: his place at the rail while he plays there. `busy`: his hands are at work.
 pub(super) unsafe fn tick(&mut self,p:Player,m:Option<&crate::motions::Mark>,busy:bool,t:u32){
    if let Some(m)=m{
       if self.at.as_ref().is_some_and(|h|h.who!=p.who||h.leaving.is_some()){self.let_go()}
       if self.at.is_none()&&gap(p.p,m.foot)<square(1.1){
          let Some(r)=read::<V>(POSITION,&[p.who.0,p.who.1,0]).filter(|q|q[2].is_finite()) else{return};
          call(SOLID,&[p.who.0,p.who.1,0,0,0]);call(HOLD,&[p.who.0,p.who.1,1]);
          self.at=Some(Held{who:p.who,from:p.p,high:r[2],yaw:(-p.f[0]).atan2(-p.f[1])-20f32.to_radians(),foot:m.foot,to:m.yaw,since:t,there:false,leaving:None,next:t.wrapping_add(16_000),idle:None,turn:t as usize%IDLES.len(),asked:0,based:None});
       }
       let Some(h)=self.at.as_mut() else{return};
       if !h.there{let k=(t.wrapping_sub(h.since) as f32/STEP).min(1.);put(h,k,false);h.there=k>=1.;}
       if t.wrapping_sub(h.since)<(STEP*0.55) as u32||t.wrapping_sub(h.asked)<120{return}h.asked=t;
       // at a wheel he stands as he likes, his hands free
       if m.id!=b"04"{return}
       // the base goes on for ever; a look round is played once over it, and the base takes over again
       let Some(base)=lean(t) else{if h.based.take().is_some(){call(CLEAR,&[h.who.0,h.who.1,1,0]);}return};let ready=super::gesture::fetch(base.0);
       if let Some(i)=h.idle{if !plays(h.who,i){h.idle=None}}
       if h.idle.is_none()&&ready&&!plays(h.who,base){super::gesture::whole(h.who,base,true,0.42);h.based=Some(base)}
       // the looks round belong to this way of standing there
       if base!=hash(LEAN){return}
       if t.wrapping_sub(h.next) as i32>=0{
          if busy{h.next=t.wrapping_add(4000)}
          else{let c=hash(IDLES[h.turn%IDLES.len()]);if super::gesture::fetch(c.0){super::gesture::whole(h.who,c,false,0.40);h.idle=Some(c);h.turn+=1;h.next=t.wrapping_add(15_000+(t%9)*1000)}}
       }
       return
    }
    let Some(h)=self.at.as_mut() else{return};
    // he has left, or was taken elsewhere
    if h.who!=p.who||gap(p.p,h.foot)>square(FAR){return self.let_go()}
    let since=match h.leaving{Some(s)=>s,None=>{call(CLEAR,&[h.who.0,h.who.1,1,0]);h.leaving=Some(t);t}};
    let k=(t.wrapping_sub(since) as f32/STEP).min(1.);if h.there||k<1.{put(h,k,true)}
    if k>=1.{self.let_go()}
 }
 /// The ground carries him again and he can touch things.
 pub(super) unsafe fn let_go(&mut self){if let Some(h)=self.at.take(){if h.who.valid(){call(SOLID,&[h.who.0,h.who.1,1,1,0]);call(HOLD,&[h.who.0,h.who.1,0]);}}}
}

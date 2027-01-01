// Puts the things of solid.rs on the real tables and the dealer's hands to them. Script fibre only: every call here is a
// native or an SDK call on the plugin's own turn. Nothing is saved, and nothing stays when the player leaves or the plugin goes.
use super::*;use super::f as f_;
use crate::display::{Prop,Pool,Shelf,Cloth,Stance,Puppet,Turns,Doll,Cast,Ids,Thing,Arms,Did,Toss,Hand,REST,stated,within,carry,both,len3,sub3,mul3,add3};
use std::{cell::RefCell,collections::HashMap};
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{fn spawnObject(model:u64,at:Xyz,out:*mut Id)->i32;}
const VALID:u64=0xF848F103C6D37271;const REQUEST:u64=0x9DB903CF05D701C5;const HAS:u64=0x622A2E49ED7C4747;
const PUT:u64=0x53E25C7ADC65CCAE;const TILT:u64=0x0121BBE16337CEB2;const FREEZE:u64=0x294E68AB82610485;const SOLID:u64=0xF6BAC47309907DF6;
const TOSS:u64=0x42E65B68B32C7387;const RANGE:u64=0x58378840A04BF80F;
const BONE:u64=0x3893EDB145357016;const BONE_AT:u64=0xCB97E35A7D305AF1;
/// FORCE_PED_AI_AND_ANIMATION_UPDATE (the person, not before the camera, without time going by a second time). From about seven metres on the game works out a sitting person's pose
/// only every few pictures, and what is laid on his arms is only seen then: at the Hold'em table from seven metres the hands of three of six guests stood still in two of three pictures
/// while they were led and then went up to 18 cm at once (31 December 2026; "his arm goes crazy when he's placing bets", the owner from across the floor). Whoever is led and is
/// further off than five metres is worked out in every picture; those beside him are, anyhow.
const KEPT_UP:u64=0xEDB7D5E5DDF7BC7F;
/// where the owner stands, as the game has it
static ME_AT:[std::sync::atomic::AtomicU32;3]=[const{std::sync::atomic::AtomicU32::new(0)};3];
#[cfg(not(test))]fn kept_up(id:Id){use std::sync::atomic::Ordering::Relaxed;
 if crate::figure::UP.load(Relaxed)==0||unsafe{nativeExists(KEPT_UP)}==0{return}
 let me:[f32;3]=std::array::from_fn(|i|f32::from_bits(ME_AT[i].load(Relaxed)));let Some(q)=read::<V>(POSITION,&[id.0,id.1,0]).filter(|q|q.iter().all(|n|n.is_finite())) else{return};
 if (q[0]-me[0]).hypot(q[1]-me[1])>5.{call(KEPT_UP,&[id.0,id.1,0,1]);}}
#[cfg(test)]fn kept_up(_:Id){}
const NEEDS:[u64;12]=[VALID,REQUEST,HAS,PUT,TILT,FREEZE,SOLID,TOSS,RANGE,TURN_OF,BONE,BONE_AT];
/// World to site metres, heights untouched.
fn site_of(q:V)->V{let mut p=local(q);p[2]=q[2];p}
const fn joaat(s:&[u8])->u32{let mut h=0u32;let mut i=0;while i<s.len(){let c=if s[i]>=65&&s[i]<=90{s[i]+32}else{s[i]};h=h.wrapping_add(c as u32);h=h.wrapping_add(h<<10);h^=h>>6;i+=1}h=h.wrapping_add(h<<3);h^=h>>11;h.wrapping_add(h<<15)}
const fn elf(s:&[u8])->i32{let mut h=0u32;let mut i=0;while i<s.len(){let c=if s[i]>=97&&s[i]<=122{s[i]-32}else{s[i]};h=(h<<4).wrapping_add(c as u32);let g=h&0xF000_0000;h^=g>>24;h&=!g;i+=1}((h%0xfe8f)+0x170) as i32}
#[repr(C)]#[derive(Clone,Copy)]struct Two(u64,u64);
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{fn pedBoneRotationSet(ped:Two,tag:i32,x:f32,y:f32,z:f32)->i32;fn pedBoneRotationClear(ped:Two,tag:i32);}
/// The game's own word for how a joint is turned in the world; the joints that are read and turned, his left side first.
const TURN_OF:u64=0x8D09B8C0C54C5889;
const LIMB:[[(&str,u32,i32);4];2]=[
 [joint("SKEL_L_Clavicle"),joint("SKEL_L_UpperArm"),joint("SKEL_L_Forearm"),joint("SKEL_L_Hand")],
 [joint("SKEL_R_Clavicle"),joint("SKEL_R_UpperArm"),joint("SKEL_R_Forearm"),joint("SKEL_R_Hand")]];
const fn joint(n:&'static str)->(&'static str,u32,i32){(n,joaat(n.as_bytes()),elf(n.as_bytes()))}
const SPINE:[i32;4]=[elf(b"SKEL_Spine0"),elf(b"SKEL_Spine1"),elf(b"SKEL_Spine2"),elf(b"SKEL_Spine3")];const HEAD:i32=elf(b"SKEL_Head");
const DIGIT:[[[(&str,u32,i32);4];5];2]=[
 [[joint("SKEL_L_Finger00"),joint("SKEL_L_Finger01"),joint("SKEL_L_Finger02"),joint("SKEL_L_Finger03")],[joint("SKEL_L_Finger10"),joint("SKEL_L_Finger11"),joint("SKEL_L_Finger12"),joint("SKEL_L_Finger13")],[joint("SKEL_L_Finger20"),joint("SKEL_L_Finger21"),joint("SKEL_L_Finger22"),joint("SKEL_L_Finger23")],[joint("SKEL_L_Finger30"),joint("SKEL_L_Finger31"),joint("SKEL_L_Finger32"),joint("SKEL_L_Finger33")],[joint("SKEL_L_Finger40"),joint("SKEL_L_Finger41"),joint("SKEL_L_Finger42"),joint("SKEL_L_Finger43")]],
 [[joint("SKEL_R_Finger00"),joint("SKEL_R_Finger01"),joint("SKEL_R_Finger02"),joint("SKEL_R_Finger03")],[joint("SKEL_R_Finger10"),joint("SKEL_R_Finger11"),joint("SKEL_R_Finger12"),joint("SKEL_R_Finger13")],[joint("SKEL_R_Finger20"),joint("SKEL_R_Finger21"),joint("SKEL_R_Finger22"),joint("SKEL_R_Finger23")],[joint("SKEL_R_Finger30"),joint("SKEL_R_Finger31"),joint("SKEL_R_Finger32"),joint("SKEL_R_Finger33")],[joint("SKEL_R_Finger40"),joint("SKEL_R_Finger41"),joint("SKEL_R_Finger42"),joint("SKEL_R_Finger43")]]];
struct Real<'a>{asked:&'a mut HashMap<u64,bool>,/** nobody waits for it yet */early:bool}
fn know(asked:&mut HashMap<u64,bool>,key:u64)->bool{
 if asked.get(&key)==Some(&true){return true}
 if !yes(VALID,&[key]){return false}
 if yes(HAS,&[key]){asked.insert(key,true);return true}
 if asked.insert(key,false).is_none(){call(REQUEST,&[key,0]);}
 false
}
impl Shelf for Real<'_>{
 fn ready(&mut self,key:u64)->bool{know(self.asked,key)}
 fn make(&mut self,key:u64,at:[f32;3])->Option<(u64,u64)>{
    from_stock(key,world(at),self.early).map(|id|(id.0,id.1))
 }
 fn alive(&mut self,id:(u64,u64))->bool{yes(EXISTS,&[id.0,id.1])}
 fn put(&mut self,id:(u64,u64),at:[f32;3],[pitch,roll,yaw]:[f32;3]){
    let q=world(at);call(PUT,&[id.0,id.1,xy(q),f(q[2]),0,0,0,f(-1.)]);
    call(TILT,&[id.0,id.1,f(pitch)|f(roll)<<32,f(yaw),2,1]);
 }
 fn show(&mut self,id:(u64,u64),on:bool){call(DISPLAY,&[id.0,id.1,on as u64]);}
 fn toss(&mut self,id:(u64,u64)){let mut q=Id(id.0,id.1);if yes(EXISTS,&[q.0,q.1]){call(TOSS,&[&mut q as *mut Id as u64]);}}
}
/// The thing people are told their way from: the game's own cue ball, unseen, without a body, under the middle of the pool deck, turned
/// as the world is. It is made once and never moved (whoever is on his way follows it).
const BALL:u64=0xF09E41F14FEB602C;const MIDDLE:V=[0.,60.,3.60];
static POST:crate::display::Kept<std::cell::Cell<(Id,u32)>>=crate::display::Kept::new(||std::cell::Cell::new((Id::default(),0)));
pub(super) fn waypost()->Option<(Id,V)>{POST.with(|p|{
    let (id,tries)=p.get();let at=world(MIDDLE);
    if id.valid(){if yes(EXISTS,&[id.0,id.1]){return Some((id,at))}p.set((Id::default(),tries));return None}
    if tries>40||!yes(VALID,&[BALL]){return None}
    if !yes(HAS,&[BALL]){call(REQUEST,&[BALL,0]);return None}
    let mut id=Id::default();p.set((id,tries+1));
    if unsafe{spawnObject(BALL,Xyz(at[0],at[1],at[2],0.),&mut id)}==0||!id.valid(){return None}
    call(SOLID,&[id.0,id.1,0,0,0]);call(FREEZE,&[id.0,id.1,1]);call(DISPLAY,&[id.0,id.1,0]);call(0xF7D1A79123E63D77,&[id.0,id.1,1,1]);
    call(PUT,&[id.0,id.1,xy(at),f(at[2]),0,0,0,f(-1.)]);call(TILT,&[id.0,id.1,0,f(0.),2,1]);p.set((id,tries+1));message(c"Floor41 people can be sent on their way");None
})}
fn forget_waypost(){POST.with(|p|{let (mut id,_)=p.replace((Id::default(),0));if id.valid()&&yes(EXISTS,&[id.0,id.1]){call(TOSS,&[&mut id as *mut Id as u64]);}})}
#[derive(Default)]
struct Stage{pool:Pool,/** which of the glass's models is asked for next */turn:usize,asked:HashMap<u64,bool>,table:&'static str,stance:Option<Stance>,at:Option<u32>,next:usize,ok:Option<bool>,told:u8,all:bool,body:Option<Body>,made:u32,/** the second man of the craps table, and what he does */mate:Option<Body>,also:Option<Stance>,deck:u8,cost:[f64;3],pictures:u32,tuned:u32,tune:String,mine:Mine,seen:Seen,/** where everybody plays his own hand (Hold'em): the people in the chairs, 1 to 6 */seats:[Mine;6],/** blackjack in company, one bit a chair: whose arms can be led, whose turn it is; and whether the player's own bets are settled */able:u8,whose:u8,settled:bool}
/// What lies on the felt in the last picture: chips, cards, dice, and the chips that came last.
#[derive(Default)]
struct Seen{chips:Vec<(u32,Thing,[f32;3])>,cards:Vec<[f32;3]>,dice:Vec<[f32;3]>,fresh:Option<(u32,Vec<(u32,[f32;3])>)>}
/// A guest's own body at the table he sits at (solid_guest.rs), and the chips he has to do with.
#[derive(Default)]
struct Mine{/** he sits at a card table: his hands lie on it for as long as he sits there */keep:bool,/** a guest of the house, not the player himself */guest:bool,/** a guest at a table where one hand does everything: the other one is only led if it lies on the table anyhow */other:bool,/** they lie there only for his turn: they come down as soon as the dealer turns to him */turn:bool,/** since when he sits there, and his hands had to be laid there: they go slowly */sat:Option<u32>,late:bool,/** how far to his left and right his hands rest at this chair, and whether nothing may lie under them */by:([f32;2],bool),body:Option<Body>,stance:Option<Stance>,own:Option<Arms>,/** Ultimate: where his two cards are while he has them before him, in the site */hand:Option<[f32;3]>,/** what he has just done, when, and where in the site if that is known: it waits until his body is ready and his chips are there */ask:Option<(Did,u32,Option<[f32;3]>)>,
 /** since when his arms are not taken because a hand of his is not where his animation has it */away:Option<u32>,/** the chips in his fingers now */with:Vec<u32>,told:u32,/** his hand at the dice of the craps table */toss:Toss,/** the rail he stands at */rail:f32,/** where his own stack stands, in the site */pile:Option<[f32;3]>,/** the padded edge before him */pad:Option<crate::display::Pad>,/** his chair: where his feet are, and how he looks */chair:Option<([f32;3],f32)>}
impl Mine{
 /// Whether his hands are to lie on the table for as long as he sits there; the time runs from when that began.
 fn lies(&mut self,keep:bool,now:u32){self.keep=keep;if keep{self.sat.get_or_insert(now);}else{self.sat=None}}
}
/// The chips of the other guests at a blackjack or baccarat table (bj_company.rs, bac_company.rs): the player's own hand leaves them alone.
fn others(key:u32)->bool{(0x7000..0x7500).contains(&key)}
/// Whose body is worked: the dealer's, the second man's, the guest's.
#[derive(Clone,Copy,PartialEq,Eq)]
enum Whose{First,Mate,Own}
impl Seen{
 fn see(&mut self,things:&[Prop],now:u32){
    let mut new=vec![];let mut chips=Vec::with_capacity(self.chips.len()+4);self.cards.clear();self.dice.clear();
    for p in things{match p.thing{
       Thing::Chips(..)=>{if !self.chips.iter().any(|q|q.0==p.key&&q.1==p.thing&&len3(sub3(q.2,p.at))<0.02){new.push((p.key,p.at))}chips.push((p.key,p.thing,p.at))}
       Thing::Card(_)=>self.cards.push(p.at),Thing::Die=>self.dice.push(p.at),_=>{}}}
    if !new.is_empty(){self.fresh=Some((now,new))}self.chips=chips;
 }
}
/// The dealer as he is moved right now: his joints in the game's numbering, the puppet that works out their turns, and what
/// the game was last told.
struct Body{id:Id,hold:Option<crate::figure::Hold>,work:Option<Work>,seen:u32,since:u32,note:Vec<String>,sheet:Vec<[f32;4]>,/** pictures since he was taken up (the tables around are worked every other one) */turn:u32}
/// What there is once his pose was read: the sums' figure of him, what the game holds, how much of it counts, and how long
/// nothing in him has moved (then his place on the floor is measured once).
struct Work{doll:Doll,cast:Cast,puppet:Puppet,ids:[i32;3],weight:f32,/** how long a guest's arms take to be the sums' (s; 0: the usual fifth of a second) */ramp:f32,calm:u32,placed:bool,/** his hips on their way to where they really are: from, to, since */settle:Option<(crate::display::Link,crate::display::Link,u32)>,was:Option<Turns>,hands:[[[f32;3];2];3],/** where his post is, how far he has walked, and how fast he goes */post:(f32,f32),way:f32,pace:f32,/** the same odd place read again: how often, where, how far turned */odd:(u32,[f32;3],f32),/** measured at work: how many pictures, their sum, since when the next one may begin */soon:(u32,[f32;3],u32),/** how he was in the picture before */past:Option<crate::display::Shape>,/** a guest: what his animation does beneath all that */under:Option<Under>,/** something of his is going on, from the moment it began until his arms are the animation's again */begun:bool,/** meanwhile his left arm is left as the animation has it: that hand lies in his lap or holds his chin, and nothing is asked of it */alone:bool,/** test runs: how far shoulders and elbows are from the sums, the worst jump of that, pictures */shake:([[f32;2];2],[f32;2],u32)}
/// A guest lives on in his animation while his arms do something else.
struct Under{own:Doll,live:Vec<crate::figure::Joint>,how:Vec<u8>,pad:Option<crate::display::Pad>,/** the last picture of it is there */here:bool,on:bool,deep:crate::display::Deep,
 /** while something of his is going on: his animation as it was when that began (see `over`) */kept:Option<Vec<crate::figure::Joint>>,/** a guest of the house, not the player himself */guest:bool,
 /** the last of it: how much of that is still shown, and his animation as it is now */fade:Option<f32>,fresh:Vec<crate::figure::Joint>,
 /** how he sits when nothing else is going on, and when that was last seen; if his arms are taken in the middle of a gesture or a habit: how he was then, how he sits when he is calm, and how far he has come from the one to the other */calm:Option<Vec<crate::figure::Joint>>,calmed:u32,from:Option<Vec<crate::figure::Joint>>,home:Option<Vec<crate::figure::Joint>>,ease:f32}
/// What his animation does just now: his back and his arms follow it. While nothing is asked of him his arms stay his animation's own: the game answers
/// to every change of a resting arm in the next picture (it turns the arm the other way), so whatever is laid on it here is seen as shaking.
fn beneath(w:&mut Work,hold:&crate::figure::Hold){
 let Work{doll,cast,under,begun,weight,..}=w;let Some(u)=under else{return};
 // while he is worked he stays as he was when it began: what the game says of joints that are held is not his animation any more (see `over`)
 if let Some(k)=&mut u.kept{
    if let (Some(f),Some(h))=(&u.from,&u.home){let e=crate::display::swing(*weight);if e>u.ease&&f.len()==k.len()&&h.len()==k.len(){u.ease=e;for j in 0..k.len(){k[j].turn=crate::figure::between(&f[j].turn,&h[j].turn,e)}}}
    u.live.clone_from(k);u.here=u.own.follow(cast,&u.live,true)&&doll.follow(cast,&u.live,false);return}
 u.here=hold.live(&mut u.live)&&u.own.follow(cast,&u.live,true)&&doll.follow(cast,&u.live,false);
 if u.here&&u.guest&&*begun&&*weight<=0.&&crate::figure::KEPT.load(std::sync::atomic::Ordering::Relaxed)!=0{u.kept=Some(u.live.clone())}
}
#[cfg(not(test))]fn calm(id:Id)->bool{super::performance::guest_calm(id)}
#[cfg(test)]fn calm(_:Id)->bool{false}
/// Nothing is asked of him: he is his animation's own.
fn still(u:&mut Under,h:&crate::figure::Hold){u.kept=None;u.fade=None;u.from=None;u.home=None;u.ease=0.;if std::mem::take(&mut u.on){h.show_over(0.,&[],&[],&[])}}
/// The last of it for a guest who was written whole: from how he was kept to his animation as it is by now, in a quarter of a second. Nearly always the two are the same and nothing is
/// seen; if a gesture went on beneath his arms meanwhile, he glides into it and does not jump. True while it lasts.
fn fades(u:&mut Under,h:&crate::figure::Hold,sheet:&mut Vec<[f32;4]>,dt:f32)->bool{
 let Some(k)=u.kept.as_ref() else{return false};let f=u.fade.get_or_insert(1.);*f-=dt/0.25;let f=*f;if f<=0.||!u.on{return false}
 if !h.live(&mut u.fresh)||u.fresh.len()<k.len()||u.how.len()<k.len(){return false}
 let sw=crate::display::swing(f);sheet.clear();for j in 0..k.len(){sheet.push(crate::figure::between(&u.fresh[j].turn,&k[j].turn,sw))}
 h.show_over(1.,sheet,&u.how,&[]);true
}
/// Something begins for him: it starts from how he is in this moment, and comes back there.
fn renew(w:&mut Work,top:f32,rail:f32,pile:Option<[f32;3]>)->Option<Arms>{
 let u=w.under.as_mut()?;if !u.here{return None}
 let was=u.own.shape().arms;w.ramp=0.;
 if u.guest&&crate::figure::KEPT.load(std::sync::atomic::Ordering::Relaxed)!=0{u.kept=Some(u.live.clone());u.from=None;u.home=None;u.ease=0.;
    // In the middle of a gesture or one of his habits (nearly every third time, counted on 31 December 2026): his arms start from how he is, and come home to how he sits when he is calm.
    // Until then they came home to where the gesture had them, up in the air, and sank from there.
    if let Some(c)=u.calm.as_ref().filter(|c|c.len()==u.live.len()){u.from=Some(u.live.clone());u.home=Some(c.clone());u.live.clone_from(c);if !u.own.follow(&w.cast,&u.live,true){u.from=None;u.home=None;u.live.clone_from(u.kept.as_ref().unwrap());let _=u.own.follow(&w.cast,&u.live,true);}}}
 w.cast.renew(&u.live);w.doll.like(&u.own);let pad=u.pad;let guest=u.guest;let (a,q)=arms_of(&mut w.doll,top,rail,pile,pad);w.puppet=q;w.weight=0.;w.begun=true;
 // the farther his hands are from where the sums begin, the longer they take to get there (they came down from a raised hand in a fifth of a second)
 if guest{let now=w.doll.shape().arms;let far=(0..2).map(|i|len3(sub3(was[i][3],now[i][3]))).fold(0f32,f32::max);w.ramp=(far/0.9).clamp(0.18,0.55)}
 Some(a)
}
/// His hands as he has them now, and the puppet that leads them.
fn arms_of(doll:&mut Doll,top:f32,rail:f32,pile:Option<[f32;3]>,pad:Option<crate::display::Pad>)->(Arms,Puppet){
 let drop=doll.sits();let s=doll.shape();let bare=doll.bare();let r=doll.read();let size=(r.arm.0+r.arm.1)/0.5583;
 let hand=|a:usize|{let mut p=s.arms[a][3];p[2]-=top;Hand::lying(a,&s.limb[a][3],p,crate::display::natural(a,&bare[a]),size)};
 let mut q=Puppet::new(bare,r.at).seated(drop);q.rail=rail;q.pad=pad;let sh=s.arms[1][1];
 (Arms::new([hand(0),hand(1)],[sh[0],sh[1],sh[2]-top],r.arm.0+r.arm.1).at_rail(rail).at_edge(pad).with_pile(pile),q)
}
/// Where he really is, once or twice at the beginning: what the sums think is put right.
fn put_right(w:&mut Work,id:Id,cloth:&Cloth,s:&crate::display::Shape){
 if w.odd.0>=3{return}w.odd.0+=1;let (top,yaw)=(cloth.top(),cloth.heading(0.,1.));let b=w.ids[2];
 let Some(p)=read::<V>(BONE_AT,&[id.0,id.1,b as u32 as u64]).filter(|q|q.iter().all(|n|n.is_finite())).map(|q|{let (a,b,c)=cloth.own(site_of(q));[a,b,c+top]}) else{return};
 let Some(m)=read::<V>(TURN_OF,&[id.0,id.1,b as u32 as u64,0,2]).filter(|q|q.iter().all(|n|n.is_finite())).map(|r|stated(r,yaw)) else{return};
 let to=w.doll.settled(p,&m,s);let by=len3(sub3(p,s.trunk[4]));if by<0.25&&by>0.002{w.doll.sit_at(&to);if let Some(u)=&mut w.under{u.own.sit_at(&to)}}
}
/// A guest's body is read: false while it is still coming in, None when nothing can be made of it.
fn guest(b:&mut Body,id:Id,cloth:&Cloth,at:(f32,f32),now:u32,told:&mut u32)->Option<bool>{
 let skeleton=crate::figure::skeleton(&(id.0,id.1));let hold=b.hold.as_ref()?;if skeleton==0||!hold.is(skeleton){return None}
 let Some(pose)=hold.pose() else{return if now.wrapping_sub(b.since)>4000{None}else{Some(false)}};
 let (pose,_)=filled(pose,skeleton);let (mut doll,cast,ids,n,tall,far)=body_of(&pose,skeleton,id,cloth,at)?;let read=doll.read();
 if !(0.2..0.4).contains(&read.arm.0)||!(0.18..0.36).contains(&read.arm.1)||far[0]>0.12||far[1]>0.12{return None}
 if !hold.parts(&cast.parts){return None}hold.body(crate::figure::body(&(id.0,id.1)));hold.guest();
 if *told<3{*told+=1;note(format!("Floor48 guest: {n} joints, {} held, drawn at {tall:.4}, arms {:.3} and {:.3}; hands {:.1} and {:.1} mm from the sums",cast.parts.len(),read.arm.0,read.arm.1,far[0]*1000.,far[1]*1000.))}
 let own=doll.clone();let (_,puppet)=arms_of(&mut doll,cloth.top(),0.,None,None);let post=doll.read().at;
 b.work=Some(Work{doll,cast,puppet,ids,weight:0.,ramp:0.,calm:0,placed:false,settle:None,was:None,hands:[[[0.;3];2];3],post,way:0.,pace:0.,odd:(0,[0.;3],0.),soon:(0,[0.;3],now),past:None,
    under:Some(Under{own,live:vec![],how:vec![],pad:None,here:false,on:false,deep:Default::default(),kept:None,guest:false,fade:None,fresh:vec![],calm:None,calmed:0,from:None,home:None,ease:0.}),begun:false,alone:false,shake:Default::default()});b.seen=now;Some(true)
}
/// What did not come in this pose is taken from the last whole one of a figure with the same skeleton (see `embody_`), and how many came.
fn filled(mut pose:Vec<Option<crate::figure::Joint>>,skeleton:usize)->(Vec<Option<crate::figure::Joint>>,usize){
 let whole=pose.iter().flatten().count();let kind=unsafe{((skeleton+0x1D0) as *const i32).read_unaligned()};
 if let Ok(kept)=WHOLE.lock(){if let Some((_,full))=kept.iter().find(|k|k.0==kind){for (j,f) in pose.iter_mut().zip(full){if j.is_none(){*j=*f}}}}
 (pose,whole)
}
/// The sums' figure of somebody from one whole pose of his: that, what is held, his hands and his chest in the game's numbers, how many joints, how large he is drawn, and how far
/// the game has his hands from where the sums have them (m).
fn body_of(pose:&[Option<crate::figure::Joint>],skeleton:usize,id:Id,cloth:&Cloth,at_:(f32,f32))->Option<(Doll,Cast,[i32;3],usize,f32,[f32;2])>{
 let (top,yaw)=(cloth.top(),cloth.heading(0.,1.));
 let index=|n:u32|read::<i32>(BONE,&[id.0,id.1,n as u64]).filter(|b|(0..4000).contains(b));
 let axes=|b:i32|read::<V>(TURN_OF,&[id.0,id.1,b as u32 as u64,0,2]).filter(|q|q.iter().all(|n|n.is_finite())).map(|r|stated(r,yaw));
 let place=|b:i32|read::<V>(BONE_AT,&[id.0,id.1,b as u32 as u64]).filter(|q|q.iter().all(|n|n.is_finite())).map(|q|{let (a,b,c)=cloth.own(site_of(q));[a,b,c+top]});
 let mut spine=[0;4];for i in 0..4{spine[i]=number(id,SPINE[i])?}
 let mut limb=[[0;4];2];let mut digit=[[[0;4];5];2];
 for a in 0..2{for i in 0..4{limb[a][i]=number(id,LIMB[a][i].2)?}for k in 0..5{for i in 0..joints(k){digit[a][k][i]=number(id,DIGIT[a][k][i].2)?}}}
 let ids=Ids{spine,head:number(id,HEAD)?,limb,digit};let family=unsafe{crate::figure::family(skeleton)};let (mut doll,cast,at)=crate::display::cast(pose,&family,&ids)?;
 let mut long=[0f32;2];for a in 0..2{let mut j=[([0f32;3],[0f32;3]);3];for i in 0..3{j[i]=(place(index(LIMB[a][i+1].1)?)?,at[limb[a][i+1]]?.0)}
    for i in 0..2{long[0]+=len3(sub3(j[i+1].0,j[i].0));long[1]+=len3(sub3(j[i+1].1,j[i].1))}}
 let tall=long[0]/long[1];if !(0.80..1.25).contains(&tall){return None}doll.size(tall);
 let chest=index(joaat(b"SKEL_Spine3"))?;let (p,m)=(place(chest)?,axes(chest)?);let (q,n)=at[spine[3]]?;
 let turn=both(&m,&[[n[0][0],n[1][0],n[2][0]],[n[0][1],n[1][1],n[2][1]],[n[0][2],n[1][2],n[2][2]]]);doll.stand(&(sub3(p,carry(&turn,mul3(q,tall))),turn),at_);
 let s=doll.shape();let hands=[index(LIMB[0][3].1)?,index(LIMB[1][3].1)?];let far=std::array::from_fn(|a|place(hands[a]).map_or(9.,|q|len3(sub3(s.arms[a][3],q))));
 Some((doll,cast,[hands[0],hands[1],chest],family.len(),tall,far))
}
/// Those who sit at the card tables near him and have nothing to do just now: their bodies stay here, so that they begin from how they are, without a wait.
static SITTERS:crate::display::Kept<RefCell<Vec<Body>>>=crate::display::Kept::new(||RefCell::new(Vec::new()));
/// How far a sitter's hands are from where his animation has them, in metres (the farther one).
fn sitter_away(id:Id,cloth:&Cloth)->Option<f32>{
 let own=SITTERS.with(|s|s.try_borrow_mut().ok().and_then(|mut s|s.iter_mut().find(|b|b.id==id).and_then(|b|{let Body{hold,work,..}=b;match (hold.as_ref(),work.as_mut()){
    (Some(h),Some(w))=>{beneath(w,h);w.under.as_ref().filter(|u|u.here).map(|u|u.own.shape().arms)},_=>None}})))?;
 let top=cloth.top();let mut far=0f32;
 for a in 0..2{let b=read::<i32>(BONE,&[id.0,id.1,LIMB[a][3].1 as u64]).filter(|b|(0..4000).contains(b))?;
    let q=read::<V>(BONE_AT,&[id.0,id.1,b as u32 as u64]).filter(|q|q.iter().all(|n|n.is_finite()))?;let (x,y,z)=cloth.own(site_of(q));far=far.max(len3(sub3([x,y,z+top],own[a][3])))}
 Some(far)
}
fn sitter_out(id:Id)->Option<Body>{SITTERS.with(|s|{let mut s=s.try_borrow_mut().ok()?;let i=s.iter().position(|b|b.id==id&&b.work.is_some())?;Some(s.swap_remove(i))})}
/// Both hands of a man in his chair lie on the table (his wrists so far over the felt, before him): from then on they can be kept there.
fn lie(d:&Doll,top:f32)->bool{lies(d,top).iter().all(|a|*a)}
fn lies(d:&Doll,top:f32)->[bool;2]{let s=d.shape();std::array::from_fn(|a|{let p=s.arms[a][3];(-0.03..0.15).contains(&(p[2]-top))&&p[0].abs()<0.42&&p[1]> -0.62})}
/// How far to his left and right his hands rest, and whether his own way of sitting has to be measured against it. At the ultimate table his two cards, the ring for Play and his chips lie right
/// before him: both hands go to the left and right of all that (31 December 2026: the right one lay on his cards, the left one on the ring).
fn beside(code:&str,m:&crate::motions::Mark)->([f32;2],bool){
 let Some(t)=Cloth::of(code).filter(|_|code=="16") else{return ([0.165;2],false)};let c=t.before(m.foot,m.yaw);(crate::display::aside16(m.n,&|p|c.own(t.site(p.0,p.1,0.)).0),true)
}
/// Where his hands rest while nothing is asked of him: where his own way of sitting has them, as long as that is on the table and beside his cards. A hand that is somewhere else just now is laid
/// there: until 31 December 2026 it stayed at his temple for as long as he sat there. True: one of them has to go there first.
///
/// The second answer: his left arm is left alone (`other`: a guest, whose right hand does everything). It rested in his lap, and until 31 December 2026 it was fetched up onto the table when his turn
/// came: stretched far out to his side at the height of his shoulder, and thrown about by it on the way there and back.
fn settled_hands(a:&mut Arms,own:Option<&Doll>,top:f32,pad:Option<&crate::display::Pad>,keep:bool,(by,strict):([f32;2],bool),other:bool)->(bool,bool){
 let mut there=own.map_or([true;2],|d|lies(d,top));let alone=other&&!there[0];let Some(pad)=pad else{return (false,alone)};
 if alone{a.rest[0]=crate::display::laid_at(0,pad,by[0]);there[0]=true}if !keep{return (false,alone)}
 if let Some(d)=own.filter(|_|strict){let d=d.shape();for i in alone as usize..2{there[i]&=d.fingers[i][2][4][0]*if i==0{1.}else{-1.}>by[i]-0.035}}
 let mut late=false;for i in 0..2{if !there[i]{a.rest[i]=crate::display::laid_at(i,pad,by[i]);late=true}}(late,alone)
}
/// If his hands do not lie there by themselves after so long, they are laid there (ms).
const LATE:u32=1300;
/// When it is his turn he sees to it sooner.
const TURNED:u32=160;
/// A guest is given back to his own way of sitting at this pace of the usual one: with his long hair and his sleeves a hand that goes to his chin takes its time.
const HOMEWARD:f32=0.55;
fn hands_lie(w:&mut Work,h:&crate::figure::Hold,top:f32)->bool{beneath(w,h);w.under.as_ref().is_some_and(|u|u.here&&lie(&u.own,top))}
/// The same for somebody who is only looked after.
fn sitter_lies(id:Id,top:f32)->bool{SITTERS.with(|s|s.try_borrow_mut().is_ok_and(|mut s|s.iter_mut().find(|b|b.id==id).is_some_and(|b|{let Body{hold,work,..}=b;match (hold.as_ref(),work.as_mut()){(Some(h),Some(w))=>hands_lie(w,h,top),_=>false}})))}
/// Once a picture, after the tables had their turn: who sits where, and how far from him.
pub(super) fn sitters(l:&[(Id,&'static crate::motions::Mark,f32)],me:Id,now:u32){
 if let Some(q)=read::<V>(POSITION,&[me.0,me.1,0]).filter(|q|q.iter().all(|n|n.is_finite())){for i in 0..3{ME_AT[i].store(q[i].to_bits(),std::sync::atomic::Ordering::Relaxed)}}
 SITTERS.with(|s|{let Ok(mut s)=s.try_borrow_mut() else{return};
 let mut i=0;while i<s.len(){if l.iter().any(|q|q.0==s[i].id){i+=1}else{let b=s.swap_remove(i);b.go(now)}}
 if !crate::figure::ready(){return}let mut new=0;
 for &(id,m,far) in l{
    let Ok(code)=std::str::from_utf8(m.id) else{continue};let (Some(pad),Some(table))=(crate::display::Pad::at(code,m),Cloth::of(code)) else{continue};let cloth=table.before(m.foot,m.yaw);
    let k=match s.iter().position(|b|b.id==id){Some(k)=>k,None=>{if new>1||!yes(EXISTS,&[id.0,id.1]){continue}let skeleton=crate::figure::skeleton(&(id.0,id.1));if skeleton==0{continue}
       // None: a table works his arms
       let Some(h)=crate::figure::Hold::take(skeleton,now as u64) else{continue};new+=1;s.push(Body{id,hold:Some(h),work:None,seen:now,since:now,note:Vec::new(),sheet:Vec::with_capacity(crate::figure::JOINTS),turn:0});continue}};
    // those further off every other picture, half of them in each
    let b=&mut s[k];b.turn=b.turn.wrapping_add(1);if far>4.5&&(b.turn+(id.0 as u32&1))%2==1{continue}
    let skeleton=crate::figure::skeleton(&(id.0,id.1));if skeleton==0||!b.hold.as_ref().is_some_and(|h|h.is(skeleton)){let b=s.swap_remove(k);b.go(now);break}
    if b.work.is_none(){
       let at=read::<V>(POSITION,&[id.0,id.1,0]).filter(|q|q.iter().all(|n|n.is_finite())).map(|q|{let (u,v,_)=cloth.own(site_of(q));(u,v)});let mut told=0;
       match at.filter(|q|q.0.abs()<0.45&&(0.0..1.2).contains(&q.1)).and_then(|q|guest(b,id,&cloth,q,now,&mut told)){Some(_)=>{if let Some(u)=b.work.as_mut().and_then(|w|w.under.as_mut()){u.pad=Some(pad);u.guest=id!=me}}
          // he cannot be read: he is left alone for a while
          None=>{if now.wrapping_sub(b.since)>4000{let b=s.swap_remove(k);b.go(now);break}}}
       continue}
    let Body{hold,work,seen,sheet,..}=b;let (Some(h),Some(w))=(hold.as_ref(),work.as_mut()) else{continue};let dt=now.wrapping_sub(*seen).clamp(1,80) as f32/1000.;*seen=now;
    if let Some(u)=&mut w.under{u.pad=Some(pad);u.guest=id!=me}beneath(w,h);
    if let Some(u)=w.under.as_mut().filter(|u|u.here&&u.guest&&u.kept.is_none()){if now.wrapping_sub(u.calmed)>400&&calm(id){u.calmed=now;u.calm=Some(u.live.clone())}}
    #[cfg(not(test))]if crate::adapter::testing(){if let Some(u)=w.under.as_mut().filter(|u|u.here){u.deep.note(&u.own.shape(),&pad,cloth.top());if let Some(t)=u.deep.told(400){note(format!("Floor149 deep {code}/{} {:X}: {t}",m.n,id.0))}}}
    if w.odd.0<3&&w.under.as_ref().is_some_and(|u|u.here&&!u.on){let q=w.under.as_ref().unwrap().own.shape();put_right(w,id,&cloth,&q)}
    if let Some(u)=&mut w.under{still(u,h)}
 }
})}
static STAGE:crate::display::Kept<RefCell<Stage>>=crate::display::Kept::new(||RefCell::new(Stage::default()));
/// The models are there and the game has everything this needs. Asked every frame at a table, so it answers from memory.
/// The game lets things be put up at all.
pub(crate) fn able()->bool{STAGE.with(|s|s.borrow().ok==Some(true))}
/// A few of these models a frame are asked for, until all are in memory.
pub(crate) fn fetch(keys:&'static [u64]){STAGE.with(|s|{let s=&mut *s.borrow_mut();if s.ok!=Some(true)||keys.is_empty(){return}for _ in 0..6{let k=keys[s.turn%keys.len()];know(&mut s.asked,k);s.turn=s.turn.wrapping_add(1)}})}
pub(crate) fn real(id:&str)->bool{STAGE.with(|s|{let s=s.borrow();s.all&&s.ok==Some(true)&&Cloth::of(id).is_some()})}
/// In the casino: a few models a frame are asked for until all are in memory.
pub(super) fn warm(){STAGE.with(|s|{
 let s=&mut *s.borrow_mut();
 let ok=*s.ok.get_or_insert_with(||NEEDS.iter().all(|&n|unsafe{nativeExists(n)}!=0)&&unsafe{crate::adapter::feature(c"spawnObject")});
 if !ok||s.all{return}
 let keys=crate::display::every_key();
 for _ in 0..4{let k=keys[s.next%keys.len()];know(&mut s.asked,k);s.next+=1}
 if s.next>=keys.len()&&keys.iter().all(|k|s.asked.get(k)==Some(&true)){s.all=true;message(c"Floor44 real cards and chips ready")}
 else if s.next==keys.len()*40&&s.told==0{s.told=1;
    let n=keys.iter().filter(|k|s.asked.get(k)==Some(&true)).count();let v=keys.iter().filter(|&&k|yes(VALID,&[k])).count();
    if let Ok(l)=std::ffi::CString::new(format!("Floor44 real cards: {n} of {} models in, {v} known",keys.len())){unsafe{logLine(l.as_ptr())}}
 }
})}
/// Near the tables: the whole deck is made, one card at a time, while nobody is dealing.
pub(super) fn deck(near:[f32;3],now:u32){STAGE.with(|s|{
 let s=&mut *s.borrow_mut();if !s.all||s.at.is_some_and(|t|now.wrapping_sub(t)<1500){return}
 if now.wrapping_sub(s.made)<90{return}s.made=now;
 for _ in 0..53{
    let c=s.deck;s.deck=(c+1)%53;let Stage{pool,asked,..}=s;
    if !pool.stock(&mut Real{asked,early:true},crate::display::Thing::Card(c),[near[0],near[1],near[2]-0.6],now){return}
 }
})}
/// What the second man at the table does in this picture; after `lay`.
pub(crate) fn second(stance:Option<Stance>){STAGE.with(|s|s.borrow_mut().also=stance)}
pub(crate) fn lay(table:&'static str,things:&[Prop],stance:Option<Stance>,now:u32){STAGE.with(|s|{
 let s=&mut *s.borrow_mut();let Stage{pool,asked,..}=s;pool.tick(&mut Real{asked,early:false},things,now);s.seen.see(things,now);s.table=table;s.stance=stance;s.at=Some(now);
})}
/// Every frame, after the tables had their turn: without a table everything goes out of sight, and later out of the world.
pub(super) fn idle(now:u32){STAGE.with(|s|{
 let s=&mut *s.borrow_mut();let Some(at)=s.at else{return};let quiet=now.wrapping_sub(at);if quiet<40{return}
 s.stance=None;s.also=None;let Stage{pool,asked,..}=s;
 if quiet<25_000{pool.rest(&mut Real{asked,early:false},now)}else{pool.clear(&mut Real{asked,early:false});s.at=None}
})}
pub(crate) fn release(){forget_waypost();drop_body();STAGE.with(|s|if let Ok(mut s)=s.try_borrow_mut(){let Stage{pool,asked,..}=&mut *s;pool.clear(&mut Real{asked,early:false});s.at=None})}
/// His own body again, but not in a jerk.
pub(super) fn relax(now:u32){STAGE.with(|s|if let Ok(mut s)=s.try_borrow_mut(){relax_(&mut s,now,1.)})}
pub(super) fn relax_mate(now:u32){STAGE.with(|s|if let Ok(mut s)=s.try_borrow_mut(){if s.mate.is_none(){return}let s=&mut *s;std::mem::swap(&mut s.body,&mut s.mate);relax_(s,now,1.);std::mem::swap(&mut s.body,&mut s.mate)})}
/// The guest at his table, once a frame while he sits. `cue`: what he has just done, in the numbers of motions.rs.
/// `guest`: somebody of the house, at a table that plays by itself.
pub(super) fn embody_own(id:Id,m:&crate::motions::Mark,cue:u8,open:bool,guest:bool,now:u32){STAGE.with(|s|{let s=&mut *s.borrow_mut();
 s.mine.pile=None;s.mine.other=guest;s.mine.guest=guest;
 if let Some(d)=Did::of(cue){s.mine.ask=Some((d,now,None))}
 // while bets are open every chip that comes or changes before him is his doing
 else if open&&s.seen.fresh.as_ref().is_some_and(|f|f.0==now)&&!s.mine.ask.is_some_and(|a|a.0==Did::Bet){if let Some(c)=Cloth::of(s.table){let c=c.before(m.foot,m.yaw);
    if s.seen.fresh.as_ref().is_some_and(|f|f.1.iter().any(|q|!others(q.0)&&{let (a,b,_)=c.own(q.1);a.hypot(b+0.10)<0.95})){s.mine.ask=Some((Did::Bet,now,None))}}}
 // the game's own way of sitting at a table puts a fist to his temple or throws an arm back every minute, and holds every other clip off while he sits so (tried in the game on 31 December 2026).
 // So his hands are led here all the time, not only while he does something: they lie on the table as they lay there when he had settled. A guest of the house sits by the game's recordings
 // (guest_life.rs) and has his arms for himself until he bets or taps: laid on the table like that one of them hung in the air beside him, at every table that played by itself (seen on the 31st)
 s.mine.lies(!guest&&m.n>0&&crate::display::Pad::at(s.table,m).is_some(),now);
 s.mine.rail=if m.id==b"04"{RAIL}else{0.};if cue==3&&m.id==b"04"{s.mine.toss.ask(now as f64)}
 own_(s,id,m,now);
})}
/// What the people at a table where everybody plays his own hand have just done (solid_show.rs): chair, what, where on the cloth.
pub(crate) fn wishes(table:&str,l:Vec<(u8,Did,(f32,f32))>,now:u32){if l.is_empty(){return}let Some(c)=Cloth::of(table) else{return};STAGE.with(|s|{let s=&mut *s.borrow_mut();
 for (n,did,at) in l{if let Some(m)=s.seats.get_mut((n as usize).wrapping_sub(1)){m.ask=Some((did,now,Some(c.site(at.0,at.1,0.))))}}
})}
/// Somebody in chair `n` of such a table, once a frame: his own arms do what he does. `his`: it is the player, whose hands lie on the table for as long as he sits there, as at the other card tables
/// (`embody_own`); until 31 December 2026 nobody said so here, and at the ultimate table his left hand lay on the ring for Play and the right one on his cards.
/// Blackjack in company: whose turn it is, and whether the player's own bets are settled (Board::turn21, Board::paid).
pub(crate) fn round21(table:&str,turn:u8,paid:bool){STAGE.with(|s|{let s=&mut *s.borrow_mut();let here=s.table==table;s.whose=if here{turn}else{0};s.settled=here&&paid})}
/// The guests at this table whose arms can be led, one bit a chair.
pub(crate) fn led(table:&str)->u8{STAGE.with(|s|s.try_borrow().map_or(0,|s|if s.table==table{s.able}else{0}))}
pub(super) fn leads(able:u8){STAGE.with(|s|if let Ok(mut s)=s.try_borrow_mut(){s.able=able})}
/// His body is known: whatever he is asked for he does in the same picture.
pub(super) fn knows(n:u8,id:Id)->bool{
 STAGE.with(|s|s.try_borrow().is_ok_and(|s|s.seats.get((n as usize).wrapping_sub(1)).is_some_and(|q|q.body.as_ref().is_some_and(|b|b.id==id&&b.work.is_some()))))
 ||SITTERS.with(|s|s.try_borrow().is_ok_and(|s|s.iter().any(|b|b.id==id&&b.work.is_some())))
}
pub(super) fn embody_seat(n:u8,id:Id,m:&crate::motions::Mark,his:bool,now:u32){STAGE.with(|s|{let s=&mut *s.borrow_mut();let k=n as usize;if !(1..=6).contains(&k){return}
 let mut one=std::mem::take(&mut s.seats[k-1]);one.rail=0.;let turn=!his&&crate::display::blackjack(s.table)&&s.whose>>(k-1)&1==1;one.turn=turn;one.other=!his&&!crate::display::by_hand(s.table);one.guest=!his;one.lies((his||turn)&&crate::display::Pad::at(s.table,m).is_some(),now);
 // only the poker tables have a stack of chips before every chair
 one.pile=Cloth::of(s.table).filter(|_|crate::display::by_hand(s.table)).map(|c|{let p=crate::display::pile_of(s.table,k-1);c.site(p.0,p.1,0.)});
 one.hand=Cloth::of(s.table).zip(crate::display::cards_of(s.table,n)).map(|(c,p)|c.site(p.0,p.1,0.));
 std::mem::swap(&mut s.mine,&mut one);own_(s,id,m,now);std::mem::swap(&mut s.mine,&mut one);s.seats[k-1]=one;
})}
/// The arms of whoever sits in chair `n` are worked just now, or will be in a moment.
pub(super) fn seat_busy(n:u8)->bool{STAGE.with(|s|s.try_borrow().is_ok_and(|s|s.seats.get((n as usize).wrapping_sub(1)).is_some_and(|q|q.body.is_some()||q.ask.is_some())))}
/// Nobody plays there any more, or somebody has left his chair: his body is his own again.
pub(super) fn relax_seats(keep:&[u8],now:u32){STAGE.with(|s|if let Ok(mut s)=s.try_borrow_mut(){let s=&mut *s;for k in 0..6{if keep.contains(&(k as u8+1)){continue}
 s.seats[k].lies(false,now);if s.seats[k].body.is_none(){s.seats[k].ask=None;continue}
 let mut one=std::mem::take(&mut s.seats[k]);one.ask=None;std::mem::swap(&mut s.mine,&mut one);ease_own(s,now,2.6);std::mem::swap(&mut s.mine,&mut one);s.seats[k]=one}})}
/// The common part: his body is taken when he has something to do, does it, and is given back.
fn own_(s:&mut Stage,id:Id,m:&crate::motions::Mark,now:u32){
 let Some(table)=Cloth::of(s.table).filter(|_|s.at==Some(now)&&s.table.as_bytes()==m.id&&s.ok==Some(true)) else{s.mine.ask=None;s.mine.toss=Toss::default();return ease_own(s,now,1.)};
 let cloth=table.before(m.foot,m.yaw);let t=now as f64;s.mine.chair=Some((m.foot,m.yaw));
 s.mine.pad=crate::display::Pad::at(s.table,m);s.mine.by=beside(s.table,m);if s.mine.body.as_ref().is_some_and(|b|b.id!=id){let b=s.mine.body.take().unwrap();b.go(now);s.mine.own=None}
 let asks=s.mine.ask.is_some()||s.mine.toss.busy();let late=s.mine.keep&&s.mine.sat.is_some_and(|t|now.wrapping_sub(t)>if s.mine.turn{TURNED}else{LATE});
 if !asks{s.mine.away=None}
 if s.mine.body.is_none(){s.mine.own=None;if !asks&&!(s.mine.keep&&(late||sitter_lies(id,cloth.top()))){return}
    // A guest's hand is not always where his animation has it: in the middle of some of his habits the game shows it elsewhere (two of 41 beginnings on 31 December 2026, 20 and
    // 35 cm off, and the hand was at the table a tenth of a second after he was taken). His habit is cut short as soon as something is asked of him, and the game brings the hand
    // back by itself: he is taken when it is there, at the latest after 0.7 s.
    if s.mine.guest&&asks&&!s.mine.toss.busy(){let since=*s.mine.away.get_or_insert(now);
       if now.wrapping_sub(since)<700{if let Some(d)=sitter_away(id,&cloth).filter(|d|*d>0.10){
          #[cfg(not(test))]if crate::adapter::testing(){note(format!("Floor159 waits {:X}: a hand of his is {:.0} cm from where his animation has it, {} ms",id.0,d*100.,now.wrapping_sub(since)))}
          let _=d;return}}}
    // he was looked after while he sat there: his body is known, and nothing has to be waited for
    s.mine.body=sitter_out(id)}
 {let (top,rail,pile)=(cloth.top(),s.mine.rail,s.mine.pile.map(|p|{let (a,b,c)=cloth.own(p);[a,b,c]}));let q=&mut s.mine;if let Some(Body{hold:Some(h),work:Some(w),..})=q.body.as_mut(){if !w.begun&&(asks||q.keep&&(late||hands_lie(w,h,top))){
    if w.under.as_ref().is_some_and(|u|!u.here){beneath(w,h)}match renew(w,top,rail,pile){None=>return,Some(mut a)=>{
       (q.late,w.alone)=settled_hands(&mut a,w.under.as_ref().map(|u|&u.own),top,q.pad.as_ref(),q.keep,q.by,q.other);q.own=Some(a)}}}}}
 // his body is his own: what he asked for can begin
 if let (Some((did,since,spot)),Some(_))=(s.mine.ask,&s.mine.own){
    let of=|p:[f32;3]|{let (a,b,c)=cloth.own(p);[a,b,c]};let far=|p:&[f32;3]|(p[0]).hypot(p[1]+0.10);
    let spot=spot.map(|p|of(p));let cards=if let Some(p)=spot{[p[0],p[1],0.]}else{s.seen.cards.iter().map(|&p|of(p)).filter(|p|far(p)<0.34).min_by(|a,b|far(a).total_cmp(&far(b))).map_or([0.,-0.20,0.],|p|[p[0],p[1],0.])};
    let from=|p:&[f32;3]|spot.map_or(far(p),|q|(p[0]-q[0]).hypot(p[1]-q[1]));
    let near=|l:&[(u32,[f32;3])]|l.iter().filter(|c|spot.is_some()||!others(c.0)).map(|c|of(c.1)).filter(|p|if spot.is_some(){from(p)<0.10}else{far(p)<0.95&&p[1]> -0.95}).min_by(|a,b|from(a).total_cmp(&from(b)));
    // where his own two cards are, when it is he who moves them
    let cards=if matches!(did,Did::Fetch|Did::Play|Did::Toss){s.mine.hand.map_or(cards,|p|{let p=of(p);[p[0],p[1],0.]})}else{cards};
    let waited=now.wrapping_sub(since);let mut go=None;let mut did=did;let mut gone=false;
    match did{
       // blackjack: the money comes with his hand, when the dealer has let go of all of it
       Did::Take if crate::display::blackjack(s.table)=>{
          if s.settled{let l:Vec<(u32,[f32;3])>=s.seen.chips.iter().filter(|c|(0x1000..0x5000).contains(&c.0)).map(|c|(c.0,of(c.2))).collect();
             if l.is_empty(){gone=true}else{let k=1./l.len() as f32;let to=l.iter().fold([0f32;3],|a,c|add3(a,mul3(c.1,k)));did=Did::Draw;s.mine.with=l.iter().map(|c|c.0).collect();go=Some([to[0],to[1],0.012])}}
          else if waited>14_000{gone=true}}
       Did::Bet|Did::Play|Did::Shove if did!=Did::Shove||spot.is_some()=>{
          // the chips he put down in this moment; without any his hand goes to where his bet belongs
          let new=s.seen.fresh.as_ref().filter(|f|since.wrapping_sub(f.0)<160||f.0.wrapping_sub(since)<160);
          if let Some((to,l))=new.and_then(|f|near(&f.1).map(|to|(to,&f.1))){let up=l.iter().map(|c|of(c.1)).filter(|p|(p[0]-to[0]).hypot(p[1]-to[1])<0.075).fold(0f32,|a,p|a.max(p[2]));
             s.mine.with=if s.mine.away.is_some_and(|a|now.wrapping_sub(a)>200){Vec::new()}else{l.iter().filter(|c|{let p=of(c.1);(p[0]-to[0]).hypot(p[1]-to[1])<0.075}).map(|c|c.0).collect()};go=Some([to[0],to[1],up+0.006])}
          else if waited>150{s.mine.with.clear();go=Some(spot.map_or([0.,-0.045,0.016],|p|[p[0],p[1],0.016]))}}
       Did::Take|Did::Draw=>{let l:Vec<(u32,[f32;3])>=s.seen.chips.iter().map(|c|(c.0,c.2)).collect();s.mine.with.clear();go=Some(near(&l).map_or([0.,-0.045,0.012],|p|[p[0],p[1],0.012]));
          // what the dealer has pushed to him comes with his hand
          if did==Did::Draw&&spot.is_some()&&s.mine.hand.is_some(){go=spot.map(|p|[p[0],p[1],0.012])}
          else if did==Did::Draw&&spot.is_some(){s.mine.with=l.iter().filter(|c|from(&of(c.1))<0.12).map(|c|c.0).collect();go=spot.map(|p|[p[0],p[1],0.012])}}
       Did::Fetch|Did::Check|Did::Toss=>{s.mine.with.clear();go=Some(spot.map_or(cards,|p|[p[0],p[1],0.]))}
       _=>{s.mine.with.clear();go=Some(cards)}
    }
    // a bet on the far side of the felt: his hand shows the way, the dealer's man puts it there
    if gone{s.mine.ask=None}
    if let (Some(to),Some(o))=(go,s.mine.own.as_mut()){let to=if let Some(q)=o.beyond(to){s.mine.with.clear();q}else{to};o.begin(did,to,cards,t);s.mine.ask=None;s.mine.away=None}
 }
 let waits=s.mine.ask.is_some()||s.mine.toss.busy();
 let dice=(!s.seen.dice.is_empty()).then(||{let n=s.seen.dice.len() as f32;let p=s.seen.dice.iter().fold([0f32;3],|a,p|add3(a,mul3(*p,1./n)));let (a,b,c)=cloth.own(p);[a,b,c]});
 let toss=s.mine.own.as_ref().map(|o|o.rest).and_then(|r|s.mine.toss.step(dice,r[1],t).map(|q|(r,q)));
 if let Some((r,(h,look)))=toss{s.mine.stance=Some(Stance{hands:[r[0],h],soon:[r[0],h],look,deep:crate::display::deep_at(s.mine.rail),..crate::display::at_rest()})}else{
 match s.mine.own.as_ref().map(|o|o.stance(t)){
    // known already, but he scratches his chin just now and nothing is asked of him: a little later
    None if !asks&&s.mine.body.as_ref().is_some_and(|b|b.work.is_some())=>return,
    None=>s.mine.stance=Some(crate::display::at_rest()),      // his body is being read
    Some(Some(q))=>s.mine.stance=Some(q),
    Some(None) if waits||s.mine.keep=>s.mine.stance=s.mine.own.as_ref().map(|o|Stance{hands:o.rest,soon:o.rest,..crate::display::at_rest()}),
    Some(None)=>return ease_own(s,now,HOMEWARD),
 }}
 swap_own(s);embody_(s,id,now,cloth,Whose::Own);swap_own(s);
 // the chips between his fingers
 let tip=s.mine.body.as_ref().and_then(|b|b.work.as_ref()).and_then(|w|w.doll.turns.as_ref()).map(|t|t.tips[1]);
 if let (Some(tip),Some(o))=(tip,s.mine.own.as_ref()){if let Some(by)=o.carries(t,tip).or_else(||o.draws(t,tip)){
    let by=sub3(cloth.site(by[0],by[1],by[2]),cloth.site(0.,0.,0.));let Stage{pool,asked,mine,..}=&mut *s;for &k in &mine.with{pool.nudge(&mut Real{asked,early:false},k,by)}
 }}
}
/// The craps rail over its felt.
const RAIL:f32=0.30;
fn swap_own(s:&mut Stage){std::mem::swap(&mut s.body,&mut s.mine.body);std::mem::swap(&mut s.stance,&mut s.mine.stance)}
fn ease_own(s:&mut Stage,now:u32,pace:f32){s.mine.stance=None;if s.mine.body.is_none(){return}swap_own(s);relax_(s,now,pace);swap_own(s);if s.mine.body.is_none(){s.mine.own=None}}
/// His hands are in the middle of something.
pub(super) fn own_busy()->bool{STAGE.with(|s|s.try_borrow().is_ok_and(|s|s.mine.body.is_some()||s.mine.ask.is_some()||s.mine.toss.busy()))}
/// He got up, or his table is not worked by hands.
pub(super) fn relax_own(now:u32){STAGE.with(|s|if let Ok(mut s)=s.try_borrow_mut(){s.mine.ask=None;s.mine.sat=None;s.mine.toss=Toss::default();ease_own(&mut s,now,2.6)})}
/// His arms are worked here at this table: nothing else turns his joints.
pub(crate) fn his_own(id:&[u8])->bool{STAGE.with(|s|s.try_borrow().is_ok_and(|s|s.ok==Some(true)&&s.all&&s.table.as_bytes()==id&&crate::figure::ready()))}
/// His turns on top of his animation, as far as they count now.
fn over(w:&mut Work,h:&crate::figure::Hold,sheet:&mut Vec<[f32;4]>){let Work{doll,cast,under,weight,alone,..}=w;let (Some(u),Some(t))=(under.as_mut(),doll.turns.as_ref()) else{return};
 cast.sheet_over(t,sheet,&mut u.how);if *alone{cast.leave(0,&mut u.how)}
 // A guest whose joints are held: what the game says of them the next time is not his animation any more. It answers to the hold (an arm that was led to the felt comes back turned some
 // other way, another one in every picture; measured on 31 December 2026 at the high limit table and at table 09: elbows between 7 and 176 degrees from one picture to the next while the
 // sums stood still). Whatever was laid on top of that (his back, his collar bones), or mixed with it while his arms were taken and given back, showed it: "both npcs arms are glitching like
 // crazy when they place bets. Then when they are done... they go back to normal" (the owner). So nothing of it is used while he is worked: every joint is written whole, from his animation
 // as it was when it began, and he is given back to it from there.
 if let Some(k)=u.kept.as_ref().filter(|k|k.len()>=sheet.len()){use crate::figure::{between,then,NONE,HELD,OVER,TURN};let sw=crate::display::swing(*weight);
    for (j,q) in sheet.iter_mut().enumerate(){match u.how[j]{OVER=>{*q=then(&k[j].turn,&between(&NONE,q,sw));u.how[j]=TURN}HELD=>*q=between(&k[j].turn,q,sw),_=>{}}}
    u.fade=None;h.show_over(1.,sheet,&u.how,&[]);u.on=true;return}
 h.show_over(crate::display::swing(*weight),sheet,&u.how,&[]);u.on=true}
fn relax_(s:&mut Stage,now:u32,pace:f32){
 // a guest goes back into his animation as it is by now, and from there to those who sit
 if s.body.as_ref().is_some_and(|b|b.work.as_ref().is_some_and(|w|w.under.is_some())){
    let top=Cloth::of(s.table).map_or(0.9,|c|c.top());let b=s.body.as_mut().unwrap();let dt=now.wrapping_sub(b.seen).clamp(1,80) as f32/1000.;b.seen=now;
    let there=yes(EXISTS,&[b.id.0,b.id.1]);let Body{hold,work,sheet,..}=b;let (Some(h),Some(w))=(hold.as_ref(),work.as_mut()) else{return};
    if there{kept_up(b.id);w.weight=(w.weight-dt*pace/0.42).max(0.);beneath(w,h);
       #[cfg(not(test))]if w.weight<=0.&&crate::adapter::testing(){if let Some((u,p))=w.under.as_mut().filter(|u|u.here).and_then(|u|u.pad.map(|p|(u,p))){u.deep.note(&u.own.shape(),&p,top);if let Some(t)=u.deep.told(400){note(format!("Floor149 deep {} body: {t}",s.table))}}}
       if w.weight>0.{over(w,h,sheet);
          #[cfg(not(test))]if crate::adapter::testing(){if let Some((c,m))=Cloth::of(s.table).zip(s.mine.chair){watched(b.id,w,h,None,&c.before(m.0,m.1),now)}}
          return}
       if w.under.as_mut().is_some_and(|u|fades(u,h,sheet,dt)){return}
       w.begun=false;w.doll.turns=None;let Some(u)=&mut w.under else{return};still(u,h)}
    let b=s.body.take().unwrap();if there&&b.work.as_ref().is_some_and(|w|w.under.as_ref().is_some_and(|u|u.pad.is_some())){if SITTERS.with(|q|q.try_borrow_mut().is_ok()){SITTERS.with(|q|q.borrow_mut().push(b))}else{b.go(now)}}else{b.go(now)}
    return
 }
 let Some(b)=s.body.as_mut() else{return};let dt=now.wrapping_sub(b.seen).clamp(1,80) as f32/1000.;b.seen=now;
 let gone=match (&mut b.work,&b.hold){
    (Some(w),Some(h)) if yes(EXISTS,&[b.id.0,b.id.1])=>{
       w.weight-=dt*pace/0.5;if let Some(t)=w.puppet.leave(dt*pace){w.doll.turns=Some(t)}
       if w.weight>0.{if let Some(t)=&w.doll.turns{w.cast.sheet(t,&mut b.sheet);h.show(crate::display::swing(w.weight),&b.sheet,w.doll.step())}false}else{true}}
    _=>true};
 if gone{let b=s.body.take().unwrap();b.go(now)}
}
impl Body{fn go(self,now:u32){#[cfg(not(test))]super::steady::end(self.id);if let Some(h)=self.hold{h.leave(now as u64)}}}
fn drop_body(){SITTERS.with(|s|if let Ok(mut s)=s.try_borrow_mut(){for b in s.drain(..){b.go(1)}});STAGE.with(|s|if let Ok(mut s)=s.try_borrow_mut(){if let Some(b)=s.body.take(){b.go(1)}if let Some(b)=s.mate.take(){b.go(1)}if let Some(b)=s.mine.body.take(){b.go(1)}s.mine.own=None;for m in &mut s.seats{if let Some(b)=m.body.take(){b.go(1)}m.own=None;m.ask=None}})}
/// The second man is there and wholly at work: only then the stick is in the game.
pub(crate) fn mated(id:&str)->bool{STAGE.with(|s|{let s=s.borrow();s.table==id&&s.mate.as_ref().and_then(|b|b.work.as_ref()).is_some_and(|w|w.weight>=0.6)})}
/// Test runs: where this stage stands, in a few words.
pub(crate) fn stage_said()->String{STAGE.with(|s|{let s=s.borrow();
 let body=|b:&Option<Body>|match b{None=>"none".to_string(),Some(b)=>match &b.work{None=>format!("learning {} passes",b.hold.as_ref().map_or(0,|h|h.passes())),Some(w)=>format!("works {:.2}",w.weight)}};
 format!("things {} all {} ok {:?} seen {} cards {} chips, dealer {}, guest {}",s.table,s.all,s.ok,s.seen.cards.len(),s.seen.chips.len(),body(&s.body),body(&s.mine.body))})}
/// The dealer of this table is there and wholly at work.
pub(crate) fn working(id:&str)->bool{STAGE.with(|s|{let s=s.borrow();s.table==id&&s.body.as_ref().and_then(|b|b.work.as_ref()).is_some_and(|w|w.weight>=0.95)})}
/// He is down on one knee: his head is less than half a metre over his middle (standing it is about 0.65).
pub(super) fn low(id:Id)->bool{
 let Some(b)=read::<i32>(BONE,&[id.0,id.1,joaat(b"SKEL_HEAD") as u64]).filter(|b|(0..4000).contains(b)) else{return false};
 let (Some(h),Some(m))=(read::<V>(BONE_AT,&[id.0,id.1,b as u32 as u64]),read::<V>(POSITION,&[id.0,id.1,0])) else{return false};
 (0.0..0.47).contains(&(h[2]-m[2]))
}
/// GET_PED_BONE_INDEX: a joint's number in his skeleton, the way his pose is built.
const NUMBER:u64=0x41A551CEC0BD72F7;
fn number(id:Id,tag:i32)->Option<usize>{read::<i32>(NUMBER,&[id.0,id.1,tag as i64 as u64]).and_then(|n|usize::try_from(n).ok()).filter(|n|*n<crate::figure::BONES)}
fn note(s:String){if let Ok(l)=std::ffi::CString::new(s){unsafe{logLine(l.as_ptr())}}}
/// The dealer of the table the player sits at, once a frame: back, head, both arms and every finger. A card that is in one of
/// his hands goes exactly where that hand is.
pub(super) fn embody(id:Id,now:u32){STAGE.with(|s|{let s=&mut *s.borrow_mut();if let Some(c)=Cloth::of(s.table){embody_(s,id,now,c,Whose::First)}})}
/// The stickman across from him: the same work from the other side of the table.
pub(super) fn embody_mate(id:Id,now:u32){STAGE.with(|s|{let s=&mut *s.borrow_mut();let Some(c)=Cloth::of(s.table) else{return};
 std::mem::swap(&mut s.body,&mut s.mate);std::mem::swap(&mut s.stance,&mut s.also);
 embody_(s,id,now,c.turned(),Whose::Mate);
 std::mem::swap(&mut s.body,&mut s.mate);std::mem::swap(&mut s.stance,&mut s.also);
})}
/// The last whole pose of each kind of skeleton (by its number of joints): see `embody_`.
static WHOLE:std::sync::Mutex<Vec<(i32,Vec<Option<crate::figure::Joint>>)>>=std::sync::Mutex::new(Vec::new());
fn embody_(s:&mut Stage,id:Id,now:u32,cloth:Cloth,whose:Whose){
 let first=whose==Whose::First;let mine=matches!(whose,Whose::Own);
 if s.at!=Some(now)||!id.valid(){return}
 let Some(want)=s.stance else{return};let top=cloth.top();let yaw=cloth.heading(0.,1.);
 if s.body.as_ref().is_some_and(|b|b.id!=id){let b=s.body.take().unwrap();b.go(now)}
 let Some(root)=read::<V>(POSITION,&[id.0,id.1,0]).filter(|q|q.iter().all(|n|n.is_finite())) else{return};
 let (u,v,_)=cloth.own(site_of(root));let wide=s.table=="04";if !mine&&(u.abs()>if wide{1.0}else{0.6}||!(0.4..if wide{1.4}else{1.2}).contains(&v)){return}
 if mine&&(u.abs()>0.45||!(0.0..1.2).contains(&v)){return}
 #[cfg(not(test))]if !mine{super::steady::keep(id,now)}
 let clock=std::time::Instant::now();
 if !crate::figure::ready(){
    static TOLD:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
    if TOLD.swap(true,std::sync::atomic::Ordering::Relaxed){return}
    // ViceHook leads the same fetch when anybody turns a joint through it: it goes first, ours is laid in front of it
    if let Some(l)=crate::quick::on(){message(l)}
    unsafe{let who=Two(id.0,id.1);pedBoneRotationSet(who,SPINE[0],0.,0.,0.);pedBoneRotationClear(who,0);}
    message(crate::figure::on());if !crate::figure::ready(){return}
    message(crate::figure::source());
 }
 let skeleton=crate::figure::skeleton(&(id.0,id.1));if skeleton==0{return}
 if s.body.as_ref().is_some_and(|b|!b.hold.as_ref().is_some_and(|h|h.is(skeleton))){let b=s.body.take().unwrap();b.go(now)}
 if s.body.is_none(){let Some(h)=crate::figure::Hold::take(skeleton,now as u64) else{return};
    s.body=Some(Body{id,hold:Some(h),work:None,seen:now,since:now,note:Vec::new(),sheet:Vec::with_capacity(crate::figure::JOINTS),turn:0})}
 if mine{
    let is_guest=s.mine.guest;let pad=s.mine.pad;let (rail,pile)=(s.mine.rail,s.mine.pile.map(|p|{let (a,b,c)=cloth.own(p);[a,b,c]}));let Stage{body,mine,..}=s;let b=body.as_mut().unwrap();
    if b.work.is_none(){
       match guest(b,id,&cloth,(u,v),now,&mut mine.told){None=>{let b=body.take().unwrap();b.go(now)},Some(false)=>{},Some(true)=>{let w=b.work.as_mut().unwrap();if let Some(q)=&mut w.under{q.pad=pad;q.guest=is_guest}
          // his hands start from where his own way of sitting has them, and come back there
          let (mut a,q)=arms_of(&mut w.doll,top,rail,pile,pad);w.puppet=q;w.begun=true;(mine.late,w.alone)=settled_hands(&mut a,w.under.as_ref().map(|u|&u.own),top,pad.as_ref(),mine.keep,mine.by,mine.other);mine.own=Some(a)}}
       return}
    if is_guest{kept_up(id)}
    b.turn=b.turn.wrapping_add(1);if crate::display::stage_no()!=0&&(b.turn+(id.0 as u32&1))%2==1{return}
    let Body{hold,work,seen,sheet,..}=b;let (Some(h),Some(w))=(hold.as_ref(),work.as_mut()) else{return};let dt=now.wrapping_sub(*seen).clamp(1,80) as f32/1000.;*seen=now;
    if let Some(q)=&mut w.under{q.pad=pad;q.guest=is_guest}beneath(w,h);w.puppet.pad=pad;
    let t=w.puppet.step_at_table(&w.doll.read(),&want,top,dt,false);w.weight=(w.weight+dt/if s.mine.late{0.75}else{w.ramp.max(0.18)}).min(1.);w.begun=true;w.doll.turns=Some(t);
    over(w,h,sheet);if w.weight>=1.&&w.odd.0<3{let q=w.doll.shape();put_right(w,id,&cloth,&q)}
    #[cfg(not(test))]if crate::adapter::testing(){watched(id,w,h,Some(&want),&cloth,now)}
    return
 }
 let index=|n:u32|read::<i32>(BONE,&[id.0,id.1,n as u64]).filter(|b|(0..4000).contains(b));
 let axes=|b:i32|read::<V>(TURN_OF,&[id.0,id.1,b as u32 as u64,0,2]).filter(|q|q.iter().all(|n|n.is_finite())).map(|r|stated(r,yaw));
 let place=|b:i32|read::<V>(BONE_AT,&[id.0,id.1,b as u32 as u64]).filter(|q|q.iter().all(|n|n.is_finite())).map(|q|{let (a,b,c)=cloth.own(site_of(q));[a,b,c+top]});
 let b=s.body.as_mut().unwrap();let hold=b.hold.as_ref().unwrap();
 if b.work.is_none(){
    // one whole pose of his animation is what everything is put on
    let Some(mut pose)=hold.pose() else{if now.wrapping_sub(b.since)>4000{let b=s.body.take().unwrap();note(format!("Floor48 dealer: no pose came in {} passes",b.hold.as_ref().map_or(0,|h|h.passes())));b.go(now)}return};
    // A figure far off or out of sight is built without its hands in some pictures (the women of the house, 30 Dec 2026: 250 of
    // 560 joints came, the fingers did not, and she stood still while her cards moved). What did not come is taken from the last
    // whole pose of a figure with the same skeleton: where a finger lies in its hand does not change.
    let whole=pose.iter().flatten().count();
    let kind=unsafe{((skeleton+0x1D0) as *const i32).read_unaligned()};
    if let Ok(kept)=WHOLE.lock(){if let Some((_,full))=kept.iter().find(|k|k.0==kind){for (j,f) in pose.iter_mut().zip(full){if j.is_none(){*j=*f}}}}
    let got=(||{
       let mut spine=[0;4];for i in 0..4{spine[i]=number(id,SPINE[i])?}
       let mut limb=[[0;4];2];let mut digit=[[[0;4];5];2];
       for a in 0..2{for i in 0..4{limb[a][i]=number(id,LIMB[a][i].2)?}for k in 0..5{for i in 0..joints(k){digit[a][k][i]=number(id,DIGIT[a][k][i].2)?}}}
       let ids=Ids{spine,head:number(id,HEAD)?,limb,digit};let family=unsafe{crate::figure::family(skeleton)};
       let (mut doll,cast,at)=crate::display::cast(&pose,&family,&ids)?;
       // how large he is drawn: the four long bones of his arms, whose lengths no pose changes, in the game and in the skeleton
       let mut long=[0f32;2];for a in 0..2{let mut j=[([0f32;3],[0f32;3]);3];for i in 0..3{j[i]=(place(index(LIMB[a][i+1].1)?)?,at[limb[a][i+1]]?.0)}
          for i in 0..2{long[0]+=len3(sub3(j[i+1].0,j[i].0));long[1]+=len3(sub3(j[i+1].1,j[i].1))}}
       let tall=long[0]/long[1];if !(0.80..1.25).contains(&tall){return None}doll.size(tall);
       // the figure's own frame and the table's: the same joint in both, the one his arms hang on
       let chest=index(joaat(b"SKEL_Spine3"))?;let (p,m)=(place(chest)?,axes(chest)?);let (q,n)=at[spine[3]]?;
       let turn=both(&m,&[[n[0][0],n[1][0],n[2][0]],[n[0][1],n[1][1],n[2][1]],[n[0][2],n[1][2],n[2][2]]]);
       doll.stand(&(sub3(p,carry(&turn,mul3(q,tall))),turn),(u,v));Some((doll,cast,[index(LIMB[0][3].1)?,index(LIMB[1][3].1)?,chest],family.len(),tall))
    })();
    let Some((doll,cast,ids,n,tall))=got else{
       static TOLD:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
       if TOLD.fetch_add(1,std::sync::atomic::Ordering::Relaxed)%200==0{
          let family=unsafe{crate::figure::family(skeleton)};let have=|i:usize|pose.get(i).is_some_and(|j|j.is_some());
          let own=unsafe{((skeleton+0x1D0) as *const i32).read_unaligned()};let mut l=format!("Floor48 dealer: his joints do not add up. {own} joints, {} known, {} came in {} passes;",family.len(),pose.iter().flatten().count(),hold.passes());
          for (n,tag) in (0..4).map(|i|("back",SPINE[i])).chain((0..2).flat_map(|a|(0..4).map(move |i|("arm",LIMB[a][i].2)))).chain((0..2).flat_map(|a|(0..5).flat_map(move |k|(0..joints(k)).map(move |i|("finger",DIGIT[a][k][i].2))))).chain([("head",HEAD)]){
             match number(id,tag){None=>l+=&format!(" {n} {tag:x} has no number,"),Some(i)=>{let mut q=i as i32;let mut far=0;while q>=0&&far<64{if !have(q as usize){l+=&format!(" {n} {tag:x} = {i}: joint {q} did not come,");break}
                let p=family.get(q as usize).copied().unwrap_or(-2) as i32;if p>=q{l+=&format!(" {n} {tag:x} = {i}: {q} hangs on {p},");break}q=p;far+=1}}}
          }
          let odd:Vec<usize>=pose.iter().enumerate().take(family.len()).filter(|(_,j)|j.is_some_and(|j|j.at[..3].iter().chain(&j.turn).any(|x|!x.is_finite()))).map(|(i,_)|i).collect();
          l+=&format!(" {} joints without numbers {:?};",odd.len(),&odd[..odd.len().min(6)]);
          l+=&format!(" chest {:?} hands {:?} {:?}",index(joaat(b"SKEL_Spine3")).map(|b|(place(b).is_some(),axes(b).is_some())),index(LIMB[0][3].1),index(LIMB[1][3].1));
          for part in l.as_bytes().chunks(230){note(String::from_utf8_lossy(part).into_owned())}
       }
       let b=s.body.take().unwrap();b.go(now);return};
    if let Ok(mut kept)=WHOLE.lock(){match kept.iter_mut().find(|k|k.0==kind){
       Some(k)=>if whole>=k.1.iter().flatten().count(){k.1=pose.clone()},
       None=>if kept.len()<8{kept.push((kind,pose.clone()))}}}
    let shape=doll.shape();let off=|k:usize,p:[f32;3]|place(ids[k]).map_or(9.,|q|len3(sub3(p,q)))*1000.;let read=doll.read();
    static BUILT:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
    let built=BUILT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    if built<12||built%400==0{note(format!("Floor48 {}: {n} joints, {} held, drawn at {tall:.4}, arms {:.3} and {:.3}; hands {:.1} and {:.1} mm from the sums","dealer",cast.parts.len(),read.arm.0,read.arm.1,off(0,shape.arms[0][3]),off(1,shape.arms[1][3])));}
    if !(0.2..0.4).contains(&read.arm.0)||!(0.18..0.36).contains(&read.arm.1)||off(0,shape.arms[0][3])>120.||off(1,shape.arms[1][3])>120.{let b=s.body.take().unwrap();b.go(now);return}
    let size=(read.arm.0+read.arm.1)/0.5583;for (k,l) in doll.last_bones().iter().enumerate().skip(1){crate::display::measured(k,l/size)}
    if !hold.parts(&cast.parts){return}
    hold.body(crate::figure::body(&(id.0,id.1)));
    let puppet=Puppet::new(doll.bare(),(u,v));let hips=doll.hips();let low=(sub3(hips.0,[0.,0.,sinks(tall)]),hips.1);
    b.work=Some(Work{doll,cast,puppet,ids,weight:0.,ramp:0.,calm:0,placed:false,settle:Some((hips,low,now)),was:None,hands:[[[0.;3];2];3],post:(u,v),way:0.,pace:0.,odd:(0,[0.;3],0.),soon:(0,[0.;3],now),past:None,under:None,begun:true,alone:false,shake:Default::default()});b.seen=now;
 }
 // The tables around him are worked every other picture, half of their people in each: a pose is held until the next one comes, and
 // nobody sees thirty poses a second from sixty at ten metres. Measured on 30 Dec 2026 with all ten card tables dealing: thirty
 // figures at 45 microseconds each, 1.36 ms of every picture where six had cost 0.65.
 kept_up(id);
 b.turn=b.turn.wrapping_add(1);if crate::display::stage_no()!=0&&(b.turn+(id.0 as u32&1))%2==1{return}
 let w=b.work.as_mut().unwrap();
 let dt=now.wrapping_sub(b.seen).clamp(1,80) as f32/1000.;b.seen=now;
 // he steps along the table: the whole figure is moved, a little up and down as people walk
 let was=w.doll.slide;let at=w.post;let to=want.stand.map_or([0.;3],|s|[s.0-at.0,s.1-at.1,0.]);let gone=(to[0]-was[0]).hypot(to[1]-was[1]);
 w.way+=gone;w.pace+=((gone/dt).min(1.4)-w.pace)*(dt*7.).min(1.);let bob=-0.013*(w.way*std::f32::consts::PI/0.34).sin().powi(2)*(w.pace/0.45).min(1.);
 w.doll.slide=[to[0],to[1],bob];let walks=gone>1e-4||bob.abs()>1e-4;
 let dealer=first&&crate::display::blackjack(s.table);
 let t=w.puppet.step_at_table(&w.doll.read(),&want,top,dt,dealer);w.weight=(w.weight+dt/0.45).min(1.);
 w.doll.turns=Some(t.clone());w.cast.sheet(&t,&mut b.sheet);hold.show(crate::display::swing(w.weight),&b.sheet,w.doll.step());
 let shape=w.doll.shape();w.hands=[w.hands[1],w.hands[2],[shape.arms[0][3],shape.arms[1][3]]];
 // once, when nothing moved for a while and he is wholly ours: where he really stands, to the millimetre
 let far=|a:&[f32;3],q:&[f32;3]|(0..3).all(|c|(q[c]-a[c]).abs()<0.03);
 let still=w.was.as_ref().is_some_and(|o|(0..4).all(|i|far(&o.back[i],&t.back[i]))&&(0..2).all(|a|(0..3).all(|j|far(&o.arms[a][j],&t.arms[a][j]))));w.was=Some(t.clone());
 w.calm=if still&&!walks&&w.weight>=1.{w.calm+1}else{0};
 // when nothing moved for a while: where he really stands and how he is turned, to the millimetre. He is not moved, only the
 // sums learn it, in half a second, so that no hand jumps.
 if let Some((from,to,since))=w.settle{let k=(now.wrapping_sub(since) as f32/450.).min(1.);w.doll.toward(&from,&to,crate::display::swing(k));w.calm=0;if k>=1.{w.settle=None}}
 // a dealer who has no rest is measured at work: eight pictures against the sums of the picture before each of them (what the game says of a
 // joint is one picture old). Good to a centimetre, which keeps his hands on the cloth; the exact measure comes when he rests.
 else if w.weight>=1.&&w.calm<6&&w.soon.0<SOON&&now.wrapping_sub(w.soon.2) as i32>=0{
    if let (Some(p),Some(m),Some(old))=(place(w.ids[2]),axes(w.ids[2]),w.past.as_ref()){
       w.soon.0+=1;w.soon.1=add3(w.soon.1,sub3(p,old.trunk[4]));
       if w.soon.0==SOON{
          let by=mul3(w.soon.1,1./SOON as f32);let turn=(0..3).map(|c|crate::display::dot3(m[c],old.chest[c]).clamp(-1.,1.).acos().to_degrees()).fold(0f32,f32::max);
          w.soon=(0,[0.;3],now.wrapping_add(AGAIN));let off=len3(by);
          if off<0.30&&turn<75.&&(off>0.012||turn>4.){
             let hips=w.doll.hips();let to=if turn>4.{w.doll.settled(p,&m,old)}else{(add3(hips.0,by),hips.1)};w.settle=Some((hips,to,now));
             note(format!("Floor48 dealer: at work {:.1} {:.1} {:.1} mm and {turn:.1} degrees from where he was thought to be",by[0]*1000.,by[1]*1000.,by[2]*1000.));
          }
       }
    }
 }
 else if w.calm>=6{w.calm=0;w.soon=(0,[0.;3],now.wrapping_add(AGAIN));if let (Some(p),Some(m))=(place(w.ids[2]),axes(w.ids[2])){
    let to=w.doll.settled(p,&m,&shape);let by=sub3(p,shape.trunk[4]);let turn=(0..3).map(|c|crate::display::dot3(m[c],shape.chest[c]).clamp(-1.,1.).acos().to_degrees()).fold(0f32,f32::max);
    // he may still have been turning to the table when his pose was taken: what is read three times the same is where he stands
    let again=len3(sub3(by,w.odd.1))<0.006&&(turn-w.odd.2).abs()<0.8;w.odd=(if again{w.odd.0+1}else{1},by,turn);
    if (!w.placed||len3(by)>0.010&&w.odd.0<=3){note(format!("Floor48 dealer: stands {:.1} {:.1} {:.1} mm and {turn:.1} degrees from where he was thought to be",by[0]*1000.,by[1]*1000.,by[2]*1000.))}
    let far=if w.placed{0.09}else{0.25};w.placed=true;let sure=w.odd.0==3&&len3(by)<0.5&&turn<75.;
    if (len3(by)<far&&turn<9.||sure)&&(len3(by)>0.0015||turn>0.15){w.odd.0=0;w.settle=Some((w.doll.hips(),to,now))}
 }}
 #[cfg(not(test))]let shape_then=w.past.clone().unwrap_or_else(||shape.clone());
 w.past=Some(shape);
 if first{s.cost[0]+=clock.elapsed().as_secs_f64();s.pictures+=1;
 if s.pictures>=600{note(format!("Floor48 dealer: {:.0} us a picture{}",s.cost[0]*1e6/600.,s.body.as_ref().and_then(|b|b.hold.as_ref()).map_or(String::new(),|h|format!("; changed at the source {} times in {} poses",h.feeds(),h.passes()))));s.cost=[0.;3];s.pictures=0}}
 // a little light on his face and hands, from over the guest's shoulder
 let l=world(cloth.site(0.22,-0.62,1.18));call(crate::adapter::GLOW,&[xy(l),f_(l[2]),255,232,200,f_(2.7),f_(0.55)]);
 if let Some((key,firm))=want.chips.filter(|c|c.1>0.){
    let by=mul3(sub3(t.tips[1],want.hands[1].at),firm);let (o,n)=(cloth.site(0.,0.,0.),cloth.site(by[0],by[1],by[2]));
    let Stage{pool,asked,..}=&mut *s;for k in 0..15{pool.nudge(&mut Real{asked,early:false},key+k,sub3(n,o))}
 }
 for h in want.held.into_iter().chain(want.also){
    let p=want.hands[h.arm].at;let q=t.tips[h.arm];let by=mul3(sub3(q,p),h.firm);
    let (o,n)=(cloth.site(0.,0.,0.),cloth.site(by[0],by[1],by[2]));let Stage{pool,asked,..}=&mut *s;pool.nudge(&mut Real{asked,early:false},h.key,sub3(n,o));
 }
 for (key,arm,firm) in want.follow.into_iter().flatten(){
    let arm=arm as usize&1;let by=mul3(sub3(t.tips[arm],want.hands[arm].at),firm);let (o,n)=(cloth.site(0.,0.,0.),cloth.site(by[0],by[1],0.));
    let Stage{pool,asked,..}=&mut *s;for k in 0..15{pool.nudge(&mut Real{asked,early:false},key+k,sub3(n,o))}
 }
 if first&&crate::adapter::testing(){
    if crate::display::poll_tune(now,crate::adapter::tune_text){message(c"Floor46 test poses read")}
    #[cfg(not(test))]if crate::display::stage_no()==0{tape(skeleton,id,now)}
 }
 // a test run says how much his shoulders and elbows jump in the game against the sums, picture against picture (mm, the worst of two seconds)
 #[cfg(not(test))]if crate::adapter::testing(){
    let real:[[f32;2];2]=std::array::from_fn(|a|std::array::from_fn(|j|index(LIMB[a][j+1].1).and_then(|b|place(b)).map_or(0.,|p|len3(sub3(p,shape_then.arms[a][j+1])))));
    let table=s.table;let w=s.body.as_mut().unwrap().work.as_mut().unwrap();let k=&mut w.shake;
    for a in 0..2{for j in 0..2{k.1[a]=k.1[a].max((real[a][j]-k.0[a][j]).abs())}}k.0=real;k.2+=1;
    if k.2>=90{let worst=k.1;*k=(real,[0.;2],0);if worst[0].max(worst[1])>0.004{note(format!("Floor152 {table} {:X}: his arms jump by {:.0} and {:.0} mm in the game",id.0,worst[0]*1000.,worst[1]*1000.))}}
 }
}
/// Only in a test run: "tape NAME GROUPS" in LegendaryTune.txt writes every joint of the first table's dealer into LegendaryTape_NAME.bin; "armik 0 N" and "armik 1 N" switch the game's own
/// correction of his arms.
#[cfg(not(test))]fn tape(skeleton:usize,id:Id,now:u32){
 thread_local!{static T:RefCell<(u32,String,String)>=const{RefCell::new((0,String::new(),String::new()))};}
 T.with(|t|{let t=&mut *t.borrow_mut();if now.wrapping_sub(t.0)<400{return}t.0=now;
    if !t.2.is_empty()&&!crate::figure::TAPE.busy(){let l=crate::figure::TAPE.take();let name=std::mem::take(&mut t.2);if l.is_empty(){return}if let Some(m)=crate::tester_assets().parent(){let ok=std::fs::write(m.join(format!("LegendaryTape_{name}.bin")),&l).is_ok();note(format!("Floor152 tape {name}: {} rows, written {ok}",l.len()/52))}}
    let text=crate::adapter::tune_text();let Some(l)=text.lines().map(str::trim).find(|l|l.starts_with("tape ")||l.starts_with("armik ")) else{return};if l==t.1{return}t.1=l.to_string();let w:Vec<&str>=l.split_whitespace().collect();
    if w[0]=="tape"&&w.len()>2{t.2=w[1].chars().filter(|c|c.is_ascii_alphanumeric()).collect();crate::figure::TAPE.begin(skeleton,w[2].parse().unwrap_or(60));note(format!("Floor152 tape {} begins",t.2))}
    else if w[0]=="armik"&&w.len()>1{call(0xEC4B37BE93C4B292,&[id.0,id.1,(w[1]=="1") as u64]);note(format!("Floor152 the game's correction of his arms: {}",w[1]))}
 })
}
/// Only in a test run: "arms NAME SECONDS" in LegendaryTune.txt writes where the player's arms are, in the sums and in the game, picture by picture (LegendaryArms_NAME.csv).
#[cfg(not(test))]fn watched(id:Id,w:&Work,h:&crate::figure::Hold,want:Option<&Stance>,cloth:&Cloth,now:u32){
 // (every stage runs on a thread of its own: one recording for all of them)
 use std::fmt::Write;static T:std::sync::Mutex<(u32,String,String,u32,String)>=std::sync::Mutex::new((0,String::new(),String::new(),0,String::new()));
 {let Ok(mut t)=T.lock() else{return};let t=&mut *t;
    if now.wrapping_sub(t.0)>=300{t.0=now;let text=crate::adapter::tune_text();if let Some(l)=text.lines().map(str::trim).find(|l|l.starts_with("arms ")){if l!=t.1{t.1=l.to_string();let q:Vec<&str>=l.split_whitespace().collect();if q.len()>2{
       t.2=q[1].chars().filter(|c|c.is_ascii_alphanumeric()).collect();t.3=now.wrapping_add(q[2].parse::<u32>().unwrap_or(10).min(40)*1000);t.4.clear();crate::figure::TRACE.begin();note(format!("Floor153 arms {} begins",t.2))}}}}
    if t.2.is_empty(){return}
    if now.wrapping_sub(t.3) as i32>=0{let name=std::mem::take(&mut t.2);let (rows,asks)=crate::figure::TRACE.end();if let Some(m)=crate::tester_assets().parent(){let ok=std::fs::write(m.join(format!("LegendaryArms_{name}.csv")),&t.4).is_ok();note(format!("Floor153 arms {name}: {} bytes, written {ok}",t.4.len()));
       let bytes=|v:&[u32]|v.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<u8>>();let a=std::fs::write(m.join(format!("LegendarySow_{name}.bin")),bytes(&rows)).is_ok();let b=std::fs::write(m.join(format!("LegendaryAsk_{name}.bin")),bytes(&asks)).is_ok();
       note(format!("Floor158 trace {name}: {} times worked out, {} times taken in hand, written {a} {b}",rows.len()/78,asks.len()/6))}t.4=String::new();return}
    if crate::display::stage_no()==0&&w.under.as_ref().is_some_and(|u|u.guest){crate::figure::TRACE.watch(h.who(),w.cast.traced())}
    let index=|n:u32|read::<i32>(BONE,&[id.0,id.1,n as u64]).filter(|b|(0..4000).contains(b));let top=cloth.top();
    let place=|n:u32|index(n).and_then(|b|read::<V>(BONE_AT,&[id.0,id.1,b as u32 as u64])).filter(|q|q.iter().all(|n|n.is_finite())).map_or([9.;3],|q|{let (a,b,c)=cloth.own(site_of(q));[a,b,c+top]});
    let s=w.doll.shape();let o=w.under.as_ref().map(|u|u.own.shape());let (mode,come)=h.state_();let o_=&mut t.4;
    let _=write!(o_,"{now},{:.2},{},{},{mode},{come:.3}",w.weight,h.feeds(),h.passes());let mut put=|p:[f32;3]|{let _=write!(o_,",{:.3},{:.3},{:.3}",p[0],p[1],p[2]);};
    for a in 0..2{for j in 1..4{put(s.arms[a][j])}}for a in 0..2{for j in 1..4{put(place(LIMB[a][j].1))}}for a in 0..2{put(o.as_ref().map_or([9.;3],|o|o.arms[a][3]))}
    put(s.trunk[4]);put(place(joaat(b"SKEL_Spine3")));for a in 0..2{put(want.map_or([9.;3],|q|[q.hands[a].at[0],q.hands[a].at[1],q.hands[a].at[2]+top]))}
    for a in 0..2{for j in 0..3{put(o.as_ref().map_or([9.;3],|o|o.arms[a][j]))}}for a in 0..2{put(s.arms[a][0])}
    let _=writeln!(t.4,",{},{},{:X}",w.under.as_ref().map_or(9,|u|u.kept.is_some() as u8),w.alone as u8,id.1);
 }
}
/// As soon as his joints are held here the game lets a standing man down a little, and the more the smaller it draws him (45 of 60 measured
/// starts of 29 Dec 2026: 45 mm at full size, 73 at 97 %, 115 at 92 %). Until that evening the sums learned it only when he had
/// stood still for six pictures: a woman at the high limit blackjack never did in four minutes, and her hands worked ten
/// centimetres deep in the felt.
fn sinks(tall:f32)->f32{(0.046+0.89*(1.-tall)).clamp(0.,0.16)}
/// So many pictures at work make one measure, and so long after it the next one may begin (ms).
const SOON:u32=8;const AGAIN:u32=2500;
/// The thumb has three joints, a finger four.
const fn joints(k:usize)->usize{if k==0{3}else{4}}

/// The one who serves the guest looks at him (regard.rs has the sums).
#[derive(Default)]
pub(super) struct Regard{id:Id,gaze:crate::regard::Gaze,last:Option<u32>}
impl Regard{
 /// `who` serves the guest just now; `eyes` is where the guest's own eyes are (site metres).
 pub(super) fn tick(&mut self,who:Option<Id>,eyes:V,t:u32){
    let dt=self.last.map_or(0.,|a|t.wrapping_sub(a).min(120) as f32/1000.);self.last=Some(t);
    if !self.id.valid(){match who.filter(|w|w.valid()){Some(w)=>{self.id=w;self.gaze=Default::default()}None=>return}}
    if !yes(EXISTS,&[self.id.0,self.id.1]){self.id=Id::default();return}
    let on=who==Some(self.id)&&self.see(eyes,dt);
    if !on&&self.gaze.part(dt){self.stop();return}
    if unsafe{pedBoneRotationSet(Two(self.id.0,self.id.1),HEAD,self.gaze.yaw,0.,self.gaze.down)}==0{self.id=Id::default()}
 }
 fn see(&mut self,eyes:V,dt:f32)->bool{
    let a=&[self.id.0,self.id.1];
    let Some(b)=read::<i32>(BONE,&[a[0],a[1],joaat(b"SKEL_HEAD") as u64]).filter(|b|(0..4000).contains(b)) else{return false};
    let (Some(r),Some(h))=(read::<V>(TURN_OF,&[a[0],a[1],b as u32 as u64,0,2]),read::<V>(BONE_AT,&[a[0],a[1],b as u32 as u64])) else{return false};
    if !r.iter().chain(&h).all(|n|n.is_finite()){return false}
    let q=world(eyes);self.gaze.meet(carry(&stated(r,0.),[0.,1.,0.]),[q[0]-h[0],q[1]-h[1],q[2]-h[2]],dt)
 }
 pub(super) fn stop(&mut self){if self.id.valid(){unsafe{pedBoneRotationClear(Two(self.id.0,self.id.1),HEAD)}}*self=Self::default()}
}

// A dealer's whole pose, handed to the game in one piece.
//
// Once a picture, on one of its animation threads, the game builds every figure's pose joint by joint: it fetches the joint's
// turn in its parent from the animation and adds it to the parent's. Until 22 Dec 2026 the plugin put turns on top of that
// through ViceHook, one joint at a time, and read the joints back to work out the next ones. That shook: what was read was one
// picture old and got corrected twice, and a pose could be built in the middle of fifty single changes. Now the fetch itself
// is led past here. For a dealer who works, the joints of back, arms and hands come from a sheet that is written whole and
// swapped in one step; nothing is read back. Every other figure in the world passes through untouched.
//
// Build 1794606036 only: every place is checked for the bytes it should have before anything is touched, and put back when the
// plugin goes. Nothing in the game's files is changed.
use core::cell::UnsafeCell;
use std::sync::atomic::{AtomicU8,AtomicU32,AtomicU64,AtomicUsize,Ordering::*};
/// The most joints a figure can have here. A dealer in the resort's own suit has more than 512 (seen on 22 Dec 2026).
pub(crate) const BONES:usize=1536;
pub(crate) const JOINTS:usize=96;
const MOST:usize=64;
/// So many pictures at most go into one whole pose.
const PICTURES:u8=8;
/// So many times the animation was worked out are remembered: what it said then, and what was made of it.
const PAST:usize=4;
pub(crate) const NONE:[f32;4]=[0.,0.,0.,1.];
const SHEETS:usize=4;
/// One joint as the game holds it: its turn in its parent (x, y, z, w), its place there, its size.
#[repr(C,align(16))]#[derive(Clone,Copy,Debug,PartialEq)]
pub(crate) struct Joint{pub turn:[f32;4],pub at:[f32;4],pub size:[f32;4]}
pub(crate) const REST:Joint=Joint{turn:[0.,0.,0.,1.],at:[0.;4],size:[1.;4]};
/// What is done with a joint: it is held as written, or turned on top of the animation.
#[derive(Clone,Copy,Debug,PartialEq)]
pub(crate) struct Part{pub bone:usize,pub at:[f32;4],pub on_top:bool}
#[derive(Clone,Copy)]
struct Sheet{weight:f32,/** how far the whole figure steps aside, in its own frame */by:[f32;3],turn:[[f32;4];JOINTS],
 /** what is done with each joint: as `parts` said, left to the animation, held as written, turned on top */how:[u8;JOINTS],/** (or TURN: its turn held, its place left) a turn that comes on top of the animation first, whatever the weight */first:Option<[[f32;4];JOINTS]>}
pub(crate) const LEFT:u8=1;pub(crate) const HELD:u8=2;pub(crate) const OVER:u8=3;
/// Held like HELD, but only its turn: where the joint lies in its parent stays the animation's.
pub(crate) const TURN:u8=4;
/// One time the animation was worked out: at which pose; for each held joint what it said (turn and place), whether it said anything, the turn that went on top of it, and
/// whether it was held instead; whether it said where the figure's first joint is, and how far that was moved.
struct Said{pass:u32,root:bool,by:[f32;3],raw:[[f32;4];JOINTS],at:[[f32;4];JOINTS],any:[bool;JOINTS],top:[[f32;4];JOINTS],held:[bool;JOINTS]}
const QUIET:Said=Said{pass:0,root:false,by:[0.;3],raw:[[0.;4];JOINTS],at:[[0.;4];JOINTS],any:[false;JOINTS],top:[[0.;4];JOINTS],held:[false;JOINTS]};
struct Figure{
 who:AtomicUsize,                       // the skeleton it is for; 0: nobody
 learn:AtomicU8,                        // 1: a whole pose is wanted, 2: it is coming in, 3: it is there
 fresh:AtomicU32,got:AtomicU32,high:AtomicU32,rounds:AtomicU8, // while it comes in: joints new in this picture, joints so far, the highest of them, pictures
 on:AtomicU8,now:AtomicU8,using:AtomicU8,last:AtomicU32,passes:AtomicU32,gone:AtomicU64,
 part:UnsafeCell<[u8;BONES]>,at:UnsafeCell<[[f32;4];JOINTS]>,top:UnsafeCell<[bool;JOINTS]>,sheet:[UnsafeCell<Sheet>;SHEETS],
 seen:UnsafeCell<[Joint;BONES]>,have:UnsafeCell<[bool;BONES]>,
 body:AtomicUsize,                      // what the animation is worked out for (see `feeding`)
 count:AtomicU32,bones:UnsafeCell<[u16;JOINTS]>, // the held joints, in the order of the sheets
 said:[UnsafeCell<Said>;PAST],              // what the animation said of each of them, the last few times it was worked out, and what went back into it
 latest:AtomicU8,sown:AtomicU8,busy:AtomicU8,feeds:AtomicU32,/** how many poses there were when it was last changed at the source */fedat:AtomicU32,
 asked:AtomicUsize,                         // from where in the game's own work on a figure it was last asked for
 guest:AtomicU8,                            // one whose animation goes on beneath what is laid on him
 mode:AtomicU8,share:AtomicU32,             // the pose that is being built: 1: it was changed at the source, 0: it was not; how far it has come from the last but one time to the last
 // the held joints as the animation alone has them, picture by picture: one is written, one is whole, one is read
 live:[UnsafeCell<[Joint;JOINTS]>;3],put:AtomicU8,whole:AtomicU8,read:AtomicU8,starts:AtomicU32,
}
// The script writes a place while nobody is entered in it, and a sheet while it is neither shown nor in use; the animation
// thread that builds this figure is the only other one here.
unsafe impl Sync for Figure{}
// all noughts: so the room is not carried along in the file
const EMPTY:Sheet=Sheet{weight:0.,by:[0.;3],turn:[[0.;4];JOINTS],how:[0;JOINTS],first:None};const NOUGHT:Joint=Joint{turn:[0.;4],at:[0.;4],size:[0.;4]};
static ROOM:[Figure;MOST]=[const{Figure{who:AtomicUsize::new(0),learn:AtomicU8::new(0),fresh:AtomicU32::new(0),got:AtomicU32::new(0),high:AtomicU32::new(0),rounds:AtomicU8::new(0),on:AtomicU8::new(0),now:AtomicU8::new(0),using:AtomicU8::new(0),last:AtomicU32::new(0),passes:AtomicU32::new(0),gone:AtomicU64::new(0),
 part:UnsafeCell::new([0;BONES]),at:UnsafeCell::new([[0.;4];JOINTS]),top:UnsafeCell::new([false;JOINTS]),sheet:[const{UnsafeCell::new(EMPTY)};SHEETS],seen:UnsafeCell::new([NOUGHT;BONES]),have:UnsafeCell::new([false;BONES]),
 body:AtomicUsize::new(0),count:AtomicU32::new(0),bones:UnsafeCell::new([0;JOINTS]),said:[const{UnsafeCell::new(QUIET)};PAST],latest:AtomicU8::new(0),sown:AtomicU8::new(0),busy:AtomicU8::new(0),feeds:AtomicU32::new(0),fedat:AtomicU32::new(0),asked:AtomicUsize::new(0),guest:AtomicU8::new(0),mode:AtomicU8::new(0),share:AtomicU32::new(0),
 live:[const{UnsafeCell::new([NOUGHT;JOINTS])};3],put:AtomicU8::new(0),whole:AtomicU8::new(0),read:AtomicU8::new(0),starts:AtomicU32::new(0)}};MOST];
static COUNT:AtomicUsize=AtomicUsize::new(0);
/// How many of the figures that are entered fall on each of 256 marks: every joint of everybody in the world asks here first,
/// and nearly all of them leave after this one look (ten tables at work enter more than twenty figures).
static MARK:[AtomicU8;256]=[const{AtomicU8::new(0)};256];
/// Who was entered there last: nearly always the one that is asked for.
static HINT:[AtomicU8;256]=[const{AtomicU8::new(0)};256];
fn place_of(skeleton:usize)->usize{((skeleton>>4)^(skeleton>>12)^(skeleton>>20))&255}
fn mark(skeleton:usize)->&'static AtomicU8{&MARK[place_of(skeleton)]}
/// a, then b inside it: the game's own order.
pub(crate) fn then(a:&[f32;4],b:&[f32;4])->[f32;4]{[
 a[3]*b[0]+a[0]*b[3]+a[1]*b[2]-a[2]*b[1],a[3]*b[1]-a[0]*b[2]+a[1]*b[3]+a[2]*b[0],
 a[3]*b[2]+a[0]*b[1]-a[1]*b[0]+a[2]*b[3],a[3]*b[3]-a[0]*b[0]-a[1]*b[1]-a[2]*b[2]]}
/// Part of the way from a to b, the short way round.
pub(crate) fn between(a:&[f32;4],b:&[f32;4],k:f32)->[f32;4]{
 let d=a[0]*b[0]+a[1]*b[1]+a[2]*b[2]+a[3]*b[3];let s=if d<0.{-k}else{k};
 let q:[f32;4]=std::array::from_fn(|i|a[i]*(1.-k)+b[i]*s);let n=(q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt().max(1e-6);q.map(|x|x/n)
}
impl Figure{
 /// A sheet that is neither shown nor read, at the source or where the pose is built.
 fn free_sheet(&self)->u8{let (now,using,sown)=(self.now.load(Acquire),self.using.load(Acquire),self.sown.load(Acquire));(0..SHEETS as u8).find(|&k|k!=now&&k!=using&&k!=sown).unwrap_or(0)}
 /// One joint of this figure is being fetched; in a test run with a tape on it, what the game said and what was made of it is written down.
 unsafe fn bone(&self,out:*mut Joint,i:usize){unsafe{
    if TAPE.who.load(Relaxed)==0||TAPE.who.load(Relaxed)!=self.who.load(Relaxed){return self.bone_(out,i)}
    let was=*out;self.bone_(out,i);TAPE.note(self.passes.load(Relaxed),i,&was,&*out);
 }}
 /// Parents come before their children, joint 0 first.
 unsafe fn bone_(&self,out:*mut Joint,i:usize){unsafe{
    if i>=BONES{return}
    if i==0||(i as u32)<=self.last.load(Relaxed){
       // a new picture
       self.using.store(self.now.load(Acquire),Release);let n=self.passes.fetch_add(1,Relaxed).wrapping_add(1);
       // is it changed at the source?
       let fed=self.feeds.load(Relaxed)>0&&n.wrapping_sub(self.fedat.load(Relaxed))<=400;self.mode.store(fed as u8,Relaxed);
       if fed{self.share.store(self.come(n).to_bits(),Relaxed)}else{self.turn_over()}
       match self.learn.load(Acquire){
          1=>{*self.have.get()=[false;BONES];for a in [&self.fresh,&self.got,&self.high]{a.store(0,Relaxed)}self.rounds.store(0,Relaxed);self.learn.store(2,Release)},
          // One picture is one whole pose when every joint up to the highest came. A figure far off or out of sight is built without
          // its hands and face in some pictures (the women of the house, 30 Dec 2026): then the pictures after it fill the gaps, until
          // one of them brings nothing new.
          2=>{let r=self.rounds.fetch_add(1,Relaxed)+1;let new=self.fresh.swap(0,Relaxed);
             if self.got.load(Relaxed)==self.high.load(Relaxed)+1||(r>=2&&new==0)||r>=PICTURES{self.learn.store(3,Release)}},
          _=>{}}
    }
    self.last.store(i as u32,Relaxed);
    if self.learn.load(Relaxed)==2{
       if !(*self.have.get())[i]{self.fresh.fetch_add(1,Relaxed);self.got.fetch_add(1,Relaxed);self.high.fetch_max(i as u32,Relaxed);}
       (*self.seen.get())[i]=*out;(*self.have.get())[i]=true}
    if self.on.load(Acquire)==0{return}
    let s=&*self.sheet[self.using.load(Relaxed) as usize%SHEETS].get();let fed=self.mode.load(Relaxed)!=0;
    let (now,was)=self.last_two();let b=&*self.said[now].get();
    if i==0{if !(fed&&b.root){aside(s,&mut (*out).at)}else{let a=&*self.said[was].get();let k=f32::from_bits(self.share.load(Relaxed));let a=if a.root{a.by}else{b.by};
       for c in 0..3{(*out).at[c]+=s.by[c]*s.weight.max(0.)-(a[c]+(b.by[c]-a[c])*k)}}}
    let j=(*self.part.get())[i] as usize;if j==0{return}let j=j-1;let k=f32::from_bits(self.share.load(Relaxed));
    if !fed{(*self.live[self.put.load(Relaxed) as usize%3].get())[j]=*out;self.change(s,j,&mut *out);return}
    // the animation says nothing of this one: it comes as it is at rest
    if !b.any[j]{self.change(s,j,&mut *out);return}
    let a=&*self.said[was].get();
    if a.held[j]||b.held[j]||s.weight>0.&&matches!(self.how(s,j),HELD|TURN){let mut q=self.said_of(j,now,was,k);self.change(s,j,&mut q);(*out).turn=q.turn;for c in 0..3{(*out).at[c]=q.at[c]}return}
    // It has the turn on top already, the one from when the animation was worked out. What the sheet says now takes its place; whatever else the game has done to the joint since stays.
    let old=if !a.any[j]||same(&a.top[j],&b.top[j]){b.top[j]}else{between(&a.top[j],&b.top[j],k)};let new=self.top_of(s,j);if same(&old,&new){return}
    (*out).turn=then(&then(&(*out).turn,&[-old[0],-old[1],-old[2],old[3]]),&new);
 }}
 fn last_two(&self)->(usize,usize){let now=self.latest.load(Acquire) as usize%PAST;(now,if self.feeds.load(Relaxed)>1{(now+PAST-1)%PAST}else{now})}
 /// How far pose `n` has come from the last but one time to the last. From afar the animation is worked out for every picture, and the picture shows it as it is; from near by only for
 /// every sixth or so, and the pictures after it go from the time before to this one, in as many steps as there were pictures between the two.
 fn come(&self,n:u32)->f32{let (now,was)=self.last_two();let (b,a)=unsafe{((*self.said[now].get()).pass,(*self.said[was].get()).pass)};let m=b.wrapping_sub(a);if m<=1||m>400{1.}else{(n.wrapping_sub(b).saturating_sub(1) as f32/m as f32).clamp(0.,1.)}}
 /// What the animation alone says of held joint `j` in this pose.
 unsafe fn said_of(&self,j:usize,now:usize,was:usize,k:f32)->Joint{unsafe{
    let (a,b)=(&*self.said[was].get(),&*self.said[now].get());if !b.any[j]{return (&*self.seen.get())[(&*self.bones.get())[j] as usize]}
    if !a.any[j]||k>=1.{return Joint{turn:b.raw[j],at:b.at[j],size:[1.;4]}}
    Joint{turn:between(&a.raw[j],&b.raw[j],k),at:std::array::from_fn(|c|a.at[j][c]+(b.at[j][c]-a.at[j][c])*k),size:[1.;4]}
 }}
 /// The whole turn a sheet lays on top of a joint it does not hold.
 unsafe fn top_of(&self,s:&Sheet,j:usize)->[f32;4]{unsafe{
    let over=if s.weight>0.&&self.how(s,j)==OVER{if s.weight>=0.999{Some(s.turn[j])}else{Some(between(&NONE,&s.turn[j],s.weight))}}else{None};
    match (&s.first,over){(Some(f),Some(q))=>then(&f[j],&q),(Some(f),None)=>f[j],(None,Some(q))=>q,_=>NONE}
 }}
 /// What a sheet does with held joint `j`.
 unsafe fn how(&self,s:&Sheet,j:usize)->u8{match s.how[j]{0=>if unsafe{(&*self.top.get())[j]}{OVER}else{HELD},h=>h}}
 /// The held joint `j` as this sheet wants it.
 unsafe fn change(&self,s:&Sheet,j:usize,out:&mut Joint){unsafe{
    if let Some(f)=&s.first{out.turn=then(&out.turn,&f[j])}
    let w=s.weight;let how=self.how(s,j);if w<=0.||how==LEFT{return}let q=&s.turn[j];
    if how==OVER{out.turn=if w>=0.999{then(&out.turn,q)}else{let t=then(&out.turn,q);between(&out.turn,&t,w)};return}
    let at=&(*self.at.get())[j];
    if w>=0.999{out.turn=*q;if how!=TURN{for c in 0..3{out.at[c]=at[c]}}}
    else{out.turn=between(&out.turn,q,w);if how!=TURN{for c in 0..3{out.at[c]+=(at[c]-out.at[c])*w}}}
 }}
 /// A new picture begins: what was written until now is whole.
 fn turn_over(&self){
    let put=self.put.load(Relaxed)%3;if self.on.load(Acquire)==0{return}if self.starts.fetch_add(1,AcqRel)>0{self.whole.store(put,Release)}
    let whole=self.whole.load(Acquire);let read=self.read.load(Acquire);let next=(0..3u8).find(|&k|k!=whole&&k!=read).unwrap_or(0);self.put.store(next,Release);
 }
 /// The same at the source: the animation's output of this figure, before anybody has read it. `map` says where in it the numbers of a joint
 /// lie (six words to a joint: place, turn, size). A joint the animation says nothing of is left; it is held when the pose is built.
 unsafe fn feed(&self,frame:*mut f32,map:*const u16,joints:usize){unsafe{
    let mut n=0u32;while self.busy.compare_exchange_weak(0,1,Acquire,Relaxed).is_err(){n+=1;if n%256==0{std::thread::yield_now()}else{core::hint::spin_loop()}}
    self.sow(frame,map,joints);self.busy.store(0,Release)
 }}
 unsafe fn sow(&self,frame:*mut f32,map:*const u16,joints:usize){unsafe{
    let n=(self.count.load(Acquire) as usize).min(JOINTS);let bones=&*self.bones.get();if n==0||bones[..n].iter().any(|&b|b as usize>=joints){return}let seen=&*self.seen.get();
    let slot=|b:usize,k:usize|frame.add((map.add(b*6+k).read_unaligned()&0x7fff) as usize) as *mut [f32;4];let empty=|q:*const [f32;4]|(*q).iter().all(|x|x.to_bits()==u32::MAX);
    if bones[..n].iter().all(|&b|empty(slot(b as usize,1))){return}
    let k=(self.latest.load(Relaxed) as usize+1)%PAST;let which=self.now.load(Acquire);self.sown.store(which,Release);let s=&*self.sheet[which as usize%SHEETS].get();let o=&mut *self.said[k].get();
    // (a test run may leave a guest's joints alone here: then the pose for the picture is the only place where they are changed)
    let dry=DRY.load(Relaxed)!=0&&self.guest.load(Relaxed)!=0;
    let root=slot(0,0);o.root=!dry&&!empty(root);o.by=s.by.map(|v|v*s.weight.max(0.));if o.root{aside(s,&mut *root)}
    for j in 0..n{let b=bones[j] as usize;let (p,t)=(slot(b,0),slot(b,1));o.any[j]=!empty(t);if !o.any[j]{continue}
       let mut q=Joint{turn:*t,at:if empty(p){seen[b].at}else{*p},size:[1.;4]};o.raw[j]=q.turn;o.at[j]=q.at;if dry{o.held[j]=false;o.top[j]=NONE;continue}
       o.held[j]=s.weight>0.&&matches!(self.how(s,j),HELD|TURN);o.top[j]=self.top_of(s,j);
       self.change(s,j,&mut q);*t=q.turn;if !empty(p){*p=q.at}}
    o.pass=self.passes.load(Relaxed);self.latest.store(k as u8,Release);self.fedat.store(o.pass,Relaxed);self.feeds.fetch_add(1,Release);
    if TRACE.on.load(Relaxed)!=0{let who=self.who.load(Relaxed);if let Some(i)=TRACE.slot(who){
       let mut r=[0u32;78];r[0]=who as u32;r[1]=o.pass;r[2]=self.feeds.load(Relaxed);r[3]=rva(self.asked.load(Relaxed));r[4]=s.weight.to_bits();r[5]=dry as u32;
       for (c,&j) in TRACE.parts(i).iter().enumerate(){let j=j as usize;if j>=n||!o.any[j]{continue}let at=6+9*c;r[at]=self.how(s,j) as u32;for x in 0..4{r[at+1+x]=o.raw[j][x].to_bits();r[at+5+x]=(*slot(bones[j] as usize,1))[x].to_bits()}}
       TRACE.row(&r)}}
 }}
}
/// Only for test runs: every joint of one figure, six pictures of every twenty-four, as the game fetched it and as it went back (52 bytes: picture, joint, turn, place, turn).
/// So it can be seen from outside which joints jump when somebody shakes.
pub(crate) struct Tape{who:AtomicUsize,until:AtomicU32,rows:UnsafeCell<Vec<u8>>}
unsafe impl Sync for Tape{}
pub(crate) static TAPE:Tape=Tape{who:AtomicUsize::new(0),until:AtomicU32::new(0),rows:UnsafeCell::new(Vec::new())};
impl Tape{
 unsafe fn note(&self,pass:u32,i:usize,was:&Joint,is:&Joint){unsafe{
    if self.until.load(Relaxed)==u32::MAX{self.until.store(pass.wrapping_add((*self.rows.get()).capacity() as u32/(52*700*6)*24),Relaxed)}
    if pass.wrapping_sub(self.until.load(Relaxed)) as i32>=0{self.who.store(0,Release);return}if pass%24>=6{return}
    let v=&mut *self.rows.get();if v.len()+52>v.capacity(){self.who.store(0,Release);return}
    v.extend(pass.to_le_bytes());v.extend((i as u32).to_le_bytes());for x in was.turn.iter().chain(&was.at[..3]).chain(&is.turn){v.extend(x.to_le_bytes())}
 }}
 /// Begins with this skeleton; `groups` of six pictures.
 pub(crate) fn begin(&self,skeleton:usize,groups:usize){if self.who.load(Acquire)!=0{return}unsafe{*self.rows.get()=Vec::with_capacity(groups.min(200)*6*700*52)}self.until.store(u32::MAX,Release);self.who.store(skeleton,Release)}
 pub(crate) fn busy(&self)->bool{self.who.load(Acquire)!=0}
 /// What came, once it is over.
 pub(crate) fn take(&self)->Vec<u8>{if self.busy(){return vec![]}unsafe{std::mem::take(&mut *self.rows.get())}}
}
/// Everything hangs on the first joint: it takes the step for the whole figure.
fn aside(s:&Sheet,at:&mut [f32;4]){for c in 0..3{at[c]+=s.by[c]*s.weight.max(0.)}}
fn same(a:&[f32;4],b:&[f32;4])->bool{a.iter().zip(b).all(|(x,y)|x.to_bits()==y.to_bits())}
/// Somebody is about to read the animation's output of `body`. Until 30 December 2026 the joints were held only where the pose for the picture is built;
/// what else is made from the same output, his hair above all, still followed the animation: a dealer who bent over the table left her hair behind her in the
/// air and was bald until she stood up again, and the hair on the player's arm stayed where his arm would have been.
///
/// `from`: who asks. The game's work on one figure takes the output in hand at three places, one after the other, and later once more at the last of them. Only at the first of
/// them it is what the animation says; after that it has what was changed here, and mostly something of the game's own on top. Until that evening every one of them got the
/// changes whenever the output did not look like the last one: a man at the roulette table and the baccarat dealers were turned twice in some pictures and once in others.
pub(crate) unsafe extern "win64" fn feeding(body:usize,frame:*mut f32,holder:*const usize,from:usize){
 let n=COUNT.load(Relaxed);if n==0||body==0||frame.is_null()||holder.is_null(){return}
 let Some(f)=ROOM[..n.min(MOST)].iter().find(|f|f.body.load(Acquire)==body) else{return};if f.on.load(Acquire)==0{return}
 let before=f.asked.swap(from,AcqRel);let first=|a:usize|a!=0&&(a==PLACES[0].load(Relaxed)||a==PLACES[1].load(Relaxed));let fed=first(from)||from==PLACES[2].load(Relaxed)&&!first(before);
 if TRACE.on.load(Relaxed)!=0{let who=f.who.load(Relaxed);if TRACE.slot(who).is_some(){TRACE.ask([who as u32,f.passes.load(Relaxed),rva(from),fed as u32,frame as usize as u32,(frame as usize>>32) as u32])}}
 if !fed{return}
 unsafe{let m=*holder;if m==0{return}let joints=*((m+0x18) as *const u32) as usize/12;f.feed(frame,(m+0x20) as *const u16,joints)}
}
/// Where the game goes on after it has asked: the first place (it has two forms), and the second.
pub(crate) static PLACES:[AtomicUsize;3]=[const{AtomicUsize::new(0)};3];
/// Where in the game that is (the first place is known).
fn rva(from:usize)->u32{let p=PLACES[0].load(Relaxed);if p==0||from==0{0}else{from.wrapping_sub(p).wrapping_add(0x48AACA9) as u32}}
/// Only for test runs: a guest's joints are left alone at the source.
pub(crate) static DRY:AtomicU8=AtomicU8::new(0);
/// A guest who is worked is written whole, from his animation as it was when it began (solid_stage.rs, `over`). A test run can switch that off to see what it was like before.
pub(crate) static KEPT:AtomicU8=AtomicU8::new(1);
/// Whoever is led and further off is worked out by the game in every picture (see `kept_up` in the stage); 0 in a test run: as the game does it by itself.
pub(crate) static UP:AtomicU8=AtomicU8::new(1);
/// Only for test runs: what the animation said of a few joints of up to four guests every time it was worked out, and what went back into it (78 words a row: who, pose, how often
/// worked out, from where it was asked, the sheet's weight, left alone or not; then for each of eight joints what is done with it, what it said, what went back). And every time the game
/// took one of these guests' output in hand (6 words: who, pose, from where, changed there or not, where the output lies).
pub(crate) struct Trace{on:AtomicU8,lock:AtomicU8,who:[AtomicUsize;4],joints:UnsafeCell<[[u8;8];4]>,rows:UnsafeCell<Vec<u32>>,asks:UnsafeCell<Vec<u32>>}
unsafe impl Sync for Trace{}
pub(crate) static TRACE:Trace=Trace{on:AtomicU8::new(0),lock:AtomicU8::new(0),who:[const{AtomicUsize::new(0)};4],joints:UnsafeCell::new([[255;8];4]),rows:UnsafeCell::new(Vec::new()),asks:UnsafeCell::new(Vec::new())};
impl Trace{
 fn take(&self){while self.lock.compare_exchange_weak(0,1,Acquire,Relaxed).is_err(){core::hint::spin_loop()}}
 fn give(&self){self.lock.store(0,Release)}
 fn slot(&self,skeleton:usize)->Option<usize>{if skeleton==0{return None}self.who.iter().position(|w|w.load(Relaxed)==skeleton)}
 fn parts(&self,i:usize)->[u8;8]{unsafe{(*self.joints.get())[i&3]}}
 fn row(&self,r:&[u32;78]){self.take();unsafe{let v=&mut *self.rows.get();if v.len()+78<=v.capacity(){v.extend_from_slice(r)}}self.give()}
 fn ask(&self,r:[u32;6]){self.take();unsafe{let v=&mut *self.asks.get();if v.len()+6<=v.capacity(){v.extend_from_slice(&r)}}self.give()}
 pub(crate) fn begin(&self){self.take();unsafe{*self.rows.get()=Vec::with_capacity(78*24_000);*self.asks.get()=Vec::with_capacity(6*160_000);}for w in &self.who{w.store(0,Release)}self.on.store(1,Release);self.give()}
 /// One more guest is watched, at most four: where his collar bones, his arms and his chest are among his held joints.
 pub(crate) fn watch(&self,skeleton:usize,parts:[u8;8]){if self.on.load(Relaxed)==0||skeleton==0||self.slot(skeleton).is_some(){return}self.take();if let Some(i)=self.who.iter().position(|w|w.load(Relaxed)==0){unsafe{(*self.joints.get())[i]=parts;}self.who[i].store(skeleton,Release)}self.give()}
 pub(crate) fn end(&self)->(Vec<u32>,Vec<u32>){self.take();self.on.store(0,Release);for w in &self.who{w.store(0,Release)}let r=unsafe{(std::mem::take(&mut *self.rows.get()),std::mem::take(&mut *self.asks.get()))};self.give();r}
}
/// Called for every joint of every figure in the world: mostly it only looks and goes.
pub(crate) unsafe extern "win64" fn fetched(out:*mut Joint,skeleton:usize,index:u32){
 if mark(skeleton).load(Relaxed)==0{return}
 if skeleton==0{return}let f=&ROOM[HINT[place_of(skeleton)].load(Relaxed) as usize%MOST];if f.who.load(Acquire)==skeleton{unsafe{f.bone(out,index as usize)}return}
 let n=COUNT.load(Relaxed);for f in &ROOM[..n.min(MOST)]{if f.who.load(Acquire)==skeleton&&skeleton!=0{unsafe{f.bone(out,index as usize)}return}}
}
/// A dealer's place in the room. The script holds it; dropping it gives him back to his animation at once.
#[derive(Debug)]
pub(crate) struct Hold(pub(crate) usize);
impl Hold{
 /// Enters a figure and asks for one whole pose of his. `now`: a clock in ms.
 pub(crate) fn take(skeleton:usize,now:u64)->Option<Hold>{
    if skeleton==0||ROOM.iter().any(|f|f.who.load(Acquire)==skeleton){return None}
    let i=ROOM.iter().position(|f|f.who.load(Acquire)==0&&(f.gone.load(Relaxed)==0||now.wrapping_sub(f.gone.load(Relaxed))>250))?;let f=&ROOM[i];
    f.on.store(0,Release);unsafe{*f.part.get()=[0;BONES];}
    for s in &f.sheet{unsafe{let s=&mut *s.get();s.weight=0.;s.by=[0.;3];s.how=[0;JOINTS];s.first=None}}f.starts.store(0,Release);f.whole.store(9,Release);f.read.store(9,Release);
    f.body.store(0,Release);f.mode.store(0,Relaxed);f.feeds.store(0,Relaxed);f.asked.store(0,Relaxed);f.guest.store(0,Relaxed);f.busy.store(0,Relaxed);f.last.store(u32::MAX,Relaxed);f.passes.store(0,Relaxed);f.learn.store(1,Release);f.who.store(skeleton,Release);HINT[place_of(skeleton)].store(i as u8,Release);mark(skeleton).fetch_add(1,AcqRel);
    COUNT.fetch_max(i+1,AcqRel);Some(Hold(i))
 }
 fn f(&self)->&'static Figure{&ROOM[self.0]}
 /// The game gave him another skeleton (another model): nothing of the old one fits.
 pub(crate) fn is(&self,skeleton:usize)->bool{self.f().who.load(Acquire)==skeleton}
 #[cfg(test)] pub(crate) fn state(&self)->(u8,u32){(self.f().learn.load(Acquire),self.f().last.load(Relaxed))}
 /// What his animation is worked out for: from now on it is changed at the source.
 pub(crate) fn body(&self,b:usize){self.f().body.store(b,Release)}
 pub(crate) fn feeds(&self)->u32{self.f().feeds.load(Relaxed)}
 /// His animation goes on beneath what is laid on him.
 pub(crate) fn guest(&self){self.f().guest.store(1,Release)}
 pub(crate) fn who(&self)->usize{self.f().who.load(Acquire)}
 /// Test runs: whether it is changed at the source, and how far the picture has come from one time the animation was worked out to the next.
 #[cfg(not(test))]pub(crate) fn state_(&self)->(u8,f32){let f=self.f();(f.mode.load(Relaxed),f.come(f.passes.load(Relaxed)))}
 /// How often his pose was built since he was entered.
 pub(crate) fn passes(&self)->u32{self.f().passes.load(Relaxed)}
 /// The whole pose that was asked for, once it is there. A joint that did not come is None.
 pub(crate) fn pose(&self)->Option<Vec<Option<Joint>>>{
    let f=self.f();if f.learn.load(Acquire)!=3{return None}
    unsafe{let (s,h)=(&*f.seen.get(),&*f.have.get());Some((0..BONES).map(|i|h[i].then_some(s[i])).collect())}
 }
 /// Which joints are held, and how. Once, before the first sheet.
 pub(crate) fn parts(&self,parts:&[Part])->bool{
    let f=self.f();if f.on.load(Acquire)!=0||parts.len()>JOINTS||parts.iter().any(|p|p.bone>=BONES){return false}
    unsafe{for (j,p) in parts.iter().enumerate(){(*f.at.get())[j]=p.at;(*f.top.get())[j]=p.on_top;(*f.part.get())[p.bone]=j as u8+1;(*f.bones.get())[j]=p.bone as u16;}}
    f.count.store(parts.len() as u32,Release);
    f.on.store(1,Release);true
 }
 /// The next sheet, whole: a turn for every part in the same order, how much of it counts (0 his animation, 1 the sheet), and
 /// how far he steps aside.
 pub(crate) fn show(&self,weight:f32,turns:&[[f32;4]],by:[f32;3]){
    let f=self.f();let next=f.free_sheet();
    unsafe{let s=&mut *f.sheet[next as usize].get();s.weight=weight;s.by=by;s.how=[0;JOINTS];s.first=None;for (a,b) in s.turn.iter_mut().zip(turns){*a=*b}}
    f.now.store(next,Release);
 }
 /// The same for one whose animation goes on beneath it: what is done with each joint, and a turn on top of the animation that does not ask for the weight (`first`, by the number of the part).
 pub(crate) fn show_over(&self,weight:f32,turns:&[[f32;4]],how:&[u8],first:&[(usize,[f32;4])]){
    let f=self.f();let next=f.free_sheet();
    unsafe{let s=&mut *f.sheet[next as usize].get();s.weight=weight;s.by=[0.;3];s.how=[LEFT;JOINTS];for (a,b) in s.how.iter_mut().zip(how){*a=*b}for (a,b) in s.turn.iter_mut().zip(turns){*a=*b}
       s.first=(!first.is_empty()).then(||{let mut l=[[0.,0.,0.,1.];JOINTS];for (j,q) in first{if *j<JOINTS{l[*j]=*q}}l});}
    f.now.store(next,Release);
 }
 /// The held joints as the animation alone had them in the last picture, in the order of the parts. False: there was no whole one yet.
 pub(crate) fn live(&self,out:&mut Vec<Joint>)->bool{
    let f=self.f();let n=(f.count.load(Acquire) as usize).min(JOINTS);
    if f.mode.load(Relaxed)!=0&&f.feeds.load(Acquire)>0{let (now,was)=f.last_two();let k=f.come(f.passes.load(Relaxed).wrapping_add(1));out.clear();for j in 0..n{out.push(unsafe{f.said_of(j,now,was,k)})}return true}
    for _ in 0..4{let k=f.whole.load(Acquire);if k>2{return false}f.read.store(k,Release);if f.whole.load(Acquire)!=k{continue}
       out.clear();unsafe{out.extend_from_slice(&(&*f.live[k as usize].get())[..n]);}return true}
    false
 }
 pub(crate) fn leave(self,now:u64){let f=self.f();let was=f.who.swap(0,AcqRel);if was!=0{let _=mark(was).fetch_update(AcqRel,Acquire,|n|n.checked_sub(1));}f.on.store(0,Release);f.body.store(0,Release);f.learn.store(0,Release);f.gone.store(now.max(1),Relaxed);}
}
/// Everyone at once: the plugin goes.
pub(crate) fn nobody(){for f in &ROOM{f.who.store(0,Release);f.on.store(0,Release);f.body.store(0,Release);f.learn.store(0,Release)}for m in &MARK{m.store(0,Release)}}

#[cfg(not(test))]
mod place{
 use core::ffi::c_void;use std::sync::atomic::{AtomicUsize,AtomicPtr,AtomicU64,Ordering::*};
 #[link(name="kernel32",kind="raw-dylib")]
 extern "system"{fn VirtualAlloc(at:*mut c_void,n:usize,how:u32,may:u32)->*mut c_void;fn VirtualProtect(at:*mut c_void,n:usize,to:u32,was:*mut u32)->i32;
    fn FlushInstructionCache(p:*mut c_void,at:*const c_void,n:usize)->i32;fn GetCurrentProcess()->*mut c_void;fn Sleep(ms:u32);}
 #[link(name="ViceHook",kind="raw-dylib")] extern "C"{fn getGameImage(size:*mut u64)->*const u8;}
 const PASS:usize=0x4DA5740;const CALL:usize=PASS+0x251;const FETCH:usize=0x4DA5A80;const REF:usize=0x526E340;const SKELETON:usize=0x4E258A0;
 // the instructions around the call (its own four address bytes left out), and how the three functions begin
 const BEFORE:[u8;22]=[0x4C,0x8D,0x8C,0x24,0x90,0,0,0,0x49,0x89,0xE8,0x4D,0x89,0xE9,0x41,0x89,0xC6,0xC5,0xF8,0x77,0xE8,0];
 static AT:AtomicUsize=AtomicUsize::new(0);static WAS:AtomicUsize=AtomicUsize::new(0);static MINE:AtomicUsize=AtomicUsize::new(0);static BASE:AtomicUsize=AtomicUsize::new(0);
 unsafe fn is(p:usize,b:&[u8])->bool{unsafe{b.iter().enumerate().all(|(i,&x)|((p+i) as *const u8).read_volatile()==x)}}
 /// Points the call somewhere else, in one step a running thread cannot see half of.
 unsafe fn point(call:usize,to:usize)->bool{unsafe{
    let rel=to as i64-(call as i64+5);if rel!=rel as i32 as i64{return false}
    let q=(call+1)&!7;let off=call+1-q;if off>4{return false}
    let mut was=0;if VirtualProtect(call as *mut c_void,8,0x40,&mut was)==0{return false}
    let cell=&*(q as *const std::sync::atomic::AtomicU64);let mut b=cell.load(Acquire).to_le_bytes();b[off..off+4].copy_from_slice(&(rel as i32).to_le_bytes());cell.store(u64::from_le_bytes(b),Release);
    let mut x=0;VirtualProtect(call as *mut c_void,8,was,&mut x);FlushInstructionCache(GetCurrentProcess(),call as *const c_void,8);true
 }}
 unsafe fn page(near:usize)->Option<usize>{unsafe{let mut a=(near&!0xffff)-0x10000;for _ in 0..0x7000{let p=VirtualAlloc(a as *mut c_void,0x1000,0x3000,0x40);if !p.is_null(){return Some(p as usize)}a-=0x10000}None}}
 pub(crate) fn on()->&'static core::ffi::CStr{unsafe{
    if AT.load(Acquire)!=0{return c""}
    let mut size=0u64;let base=getGameImage(&mut size) as usize;if base==0||(size as usize)<0x5400000{return c"Floor48 poses: no game image"}
    let call=base+CALL;let _=BEFORE;
    if !is(base+PASS+0x20f,&[0x48,0x63,0x83,0xD8,0x01,0,0,0x48,0x8B,0x33])||!is(base+PASS+0x24b,&[0x41,0x89,0xC6,0xC5,0xF8,0x77,0xE8])||!is(base+PASS+0x256,&[0x48,0x89,0xD9,0x44,0x89,0xE2,0xE8])
       ||!is(base+FETCH,&[0x41,0x0F,0xB7,0x40,0x02,0xC5,0xE1,0x76,0xDB])||!is(base+REF,&[0x56,0x48,0x83,0xEC,0x20,0xE8])||!is(base+SKELETON,&[0x56,0x48,0x83,0xEC,0x20,0x48,0x89,0xCE,0xE8,0x43,0,0,0]){return c"Floor48 poses: this is another build of the game"}
    let was=(call as i64+5+((call+1) as *const i32).read_unaligned() as i64) as usize;
    // either the game's own fetch, or ViceHook's twelve bytes that lead to its own
    if was!=base+FETCH&&!(is(was,&[0x48,0xB8])&&is(was+10,&[0xFF,0xE0])){return c"Floor48 poses: someone else leads the fetch"}
    let Some(p)=page(call) else{return c"Floor48 poses: no room near the game"};
    let mut c:Vec<u8>=vec![0x48,0x83,0xEC,0x28,0x48,0x89,0x4C,0x24,0x20,0x48,0xB8];c.extend((was as u64).to_le_bytes());c.extend([0xFF,0xD0]);
    c.extend([0x48,0x8B,0x05]);let next=c.len()+4;c.extend(((0x800-next) as i32).to_le_bytes());       // mov rax,[the word at +800h]
    c.extend([0x48,0x85,0xC0,0x74,0x0D,0x48,0x8B,0x4C,0x24,0x20,0x48,0x89,0xDA,0x45,0x89,0xE0,0xFF,0xD0,0x48,0x83,0xC4,0x28,0xC3]);
    core::ptr::copy_nonoverlapping(c.as_ptr(),p as *mut u8,c.len());(*((p+0x800) as *const AtomicPtr<c_void>)).store(super::fetched as *mut c_void,Release);
    FlushInstructionCache(GetCurrentProcess(),p as *const c_void,0x1000);
    WAS.store(was,Release);MINE.store(p,Release);BASE.store(base,Release);
    if !point(call,p){return c"Floor48 poses: the call could not be led here"}
    AT.store(call,Release);c"Floor48 poses: whole sheets"
 }}
 // The two functions that take the animation's output in hand (what they fill, the skeleton's data, the output, where its numbers lie); whoever calls them
 // for a figure keeps that figure in rsi. Both begin with push rsi and sub rsp,20h, five bytes.
 const TAKERS:[usize;2]=[0x516D800,0x4ECBB70];const ASK:[(usize,usize);3]=[(0x48AACA4,1),(0x48AAD28,1),(0x48AAE29,0)];const BODY_OF:usize=0x4E258F0;static OLD:[AtomicU64;2]=[const{AtomicU64::new(0)};2];
 unsafe fn entry(x:usize,b:u64){unsafe{let mut was=0;if VirtualProtect(x as *mut c_void,8,0x40,&mut was)==0{return}(*(x as *const AtomicU64)).store(b,Release);let mut y=0;VirtualProtect(x as *mut c_void,8,was,&mut y);FlushInstructionCache(GetCurrentProcess(),x as *const c_void,8);}}
 pub(crate) fn source()->&'static core::ffi::CStr{unsafe{
    let base=BASE.load(Acquire);if base==0||OLD[0].load(Acquire)!=0{return c""}
    for t in TAKERS{if !is(base+t,&[0x56,0x48,0x83,0xEC,0x20]){return c"Floor147 hair: this is another build of the game"}}
    if !is(base+BODY_OF,&[0x56,0x48,0x83,0xEC,0x20,0x0F,0xB6,0x41,0x30]){return c"Floor147 hair: this is another build of the game"}
    // the three places where it is asked for: each a call to one of the two
    for (k,&(at,to)) in ASK.iter().enumerate(){let rel=((TAKERS[to] as i64-(at as i64+5)) as i32).to_le_bytes();if !is(base+at,&[0xE8,rel[0],rel[1],rel[2],rel[3]]){return c"Floor147 hair: this is another build of the game"}super::PLACES[k].store(base+at+5,Release);}
    let Some(p)=page(base+TAKERS[0]) else{return c"Floor147 hair: no room near the game"};
    (*((p+0x800) as *const AtomicPtr<c_void>)).store(super::feeding as *mut c_void,Release);
    for (k,t) in TAKERS.iter().enumerate(){let x=base+t;let at=p+0x100*k;
       let mut c:Vec<u8>=vec![0x51,0x52,0x41,0x50,0x41,0x51,0x48,0x83,0xEC,0x28,0x48,0x89,0xF1,0x4C,0x89,0xC2,0x4D,0x89,0xC8,0x4C,0x8B,0x4C,0x24,0x48,0x48,0x8B,0x05];let next=c.len()+4;c.extend(((p+0x800) as i64-(at+next) as i64).to_le_bytes()[..4].iter());
       c.extend([0x48,0x85,0xC0,0x74,0x02,0xFF,0xD0,0x48,0x83,0xC4,0x28,0x41,0x59,0x41,0x58,0x5A,0x59,0x56,0x48,0x83,0xEC,0x20,0x48,0xB8]);c.extend((x as u64+5).to_le_bytes());c.extend([0xFF,0xE0]);
       core::ptr::copy_nonoverlapping(c.as_ptr(),at as *mut u8,c.len());}
    FlushInstructionCache(GetCurrentProcess(),p as *const c_void,0x1000);MORE.store(p,Release);
    for (k,t) in TAKERS.iter().enumerate(){let x=base+t;let rel=(p+0x100*k) as i64-(x as i64+5);if rel!=rel as i32 as i64{return c"Floor147 hair: too far from the game"}
       let old=(*(x as *const AtomicU64)).load(Acquire);let mut b=old.to_le_bytes();b[0]=0xE9;b[1..5].copy_from_slice(&(rel as i32).to_le_bytes());OLD[k].store(old,Release);entry(x,u64::from_le_bytes(b));}
    c"Floor147 hair: goes with him"
 }}
 static MORE:AtomicUsize=AtomicUsize::new(0);
 /// What the animation of a figure is worked out for: what the two functions above have in rsi.
 pub(crate) fn body(id:&(u64,u64))->usize{unsafe{
    let base=BASE.load(Acquire);if base==0||OLD[0].load(Acquire)==0{return 0}
    #[repr(C,align(16))]struct Who(u64,u64);let w=Who(id.0,id.1);let e=core::mem::transmute::<usize,extern "win64" fn(*const Who)->usize>(base+REF)(&w);if e==0{return 0}
    core::mem::transmute::<usize,extern "win64" fn(usize)->usize>(base+BODY_OF)(e)
 }}
 pub(crate) fn off(){unsafe{
    let (base,p)=(BASE.load(Acquire),MORE.load(Acquire));if p!=0{(*((p+0x800) as *const AtomicPtr<c_void>)).store(core::ptr::null_mut(),Release);for (k,t) in TAKERS.iter().enumerate(){let old=OLD[k].swap(0,AcqRel);if old!=0{entry(base+t,old)}}}
    let call=AT.swap(0,AcqRel);if call==0{return}super::nobody();let p=MINE.load(Acquire);
    (*((p+0x800) as *const AtomicPtr<c_void>)).store(core::ptr::null_mut(),Release);
    if (call as i64+5+((call+1) as *const i32).read_unaligned() as i64) as usize==p{point(call,WAS.load(Acquire));}
    Sleep(50);          // a thread that is still in here is long gone after two pictures; the page itself stays
 }}
 pub(crate) fn ready()->bool{AT.load(Acquire)!=0}
 /// The skeleton of a figure, by the game's own two questions.
 pub(crate) fn skeleton(id:&(u64,u64))->usize{unsafe{
    let base=BASE.load(Acquire);if base==0{return 0}
    #[repr(C,align(16))]struct Who(u64,u64);let w=Who(id.0,id.1);
    let e=core::mem::transmute::<usize,extern "win64" fn(*const Who)->usize>(base+REF)(&w);if e==0{return 0}
    core::mem::transmute::<usize,extern "win64" fn(usize)->usize>(base+SKELETON)(e)
 }}
}
#[cfg(not(test))] pub(crate) use place::{on,off,ready,skeleton,source,body};
#[cfg(test)] pub(crate) fn off(){nobody()}
/// How many joints the body itself has, and the parent of each (-1: none).
pub(crate) unsafe fn family(skeleton:usize)->Vec<i16>{unsafe{
 let word=|a:usize|(a as *const usize).read_unaligned();let n=((skeleton+0x1D0) as *const i32).read_unaligned();let part=word(skeleton+0x18);
 if !(1..=BONES as i32).contains(&n)||part==0{return vec![]}let list=word(part+0x40);if list==0{return vec![]}
 (0..n as usize).map(|i|((list+2*i) as *const i16).read_unaligned()).collect()
}}


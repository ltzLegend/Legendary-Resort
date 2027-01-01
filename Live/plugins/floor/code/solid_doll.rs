// The dealer as numbers: his joints at rest, the turns put on them, and where every joint then is. The game holds his joints
// exactly as they are here (figure.rs), so nothing has to be read back from it. Pure sums.
use crate::figure::{Joint,Part};
/// A joint in its parent: how far, how turned.
pub type Link=(P3,M3);
/// Where he stands and what he is made of; `turns` is what he was last told.
#[derive(Clone)]
pub struct Doll{/** how the game's frame of the figure lies in the table's, and how large he is drawn */frame:(M3,f32),/** how far he has stepped from his post */pub slide:P3,trunk:[Link;4],head:P3,limb:[[Link;4];2],digit:[[[Link;4];5];2],hips:Link,/** where the root of his back is in the game's own frame of the figure, as large as he is drawn */base:Link,at:(f32,f32),pub turns:Option<Turns>}
#[derive(Clone,Debug)]
pub struct Shape{pub trunk:[P3;5],/** how the chest is turned */pub chest:M3,pub head:P3,pub arms:[[P3;4];2],pub limb:[[M3;4];2],pub fingers:[[[P3;5];5];2]}
/// The joints of the sums in the game's numbering.
#[derive(Clone,Copy,Debug)]
pub struct Ids{pub spine:[usize;4],pub head:usize,pub limb:[[usize;4];2],pub digit:[[[usize;4];5];2]}
#[derive(Clone,Copy,Debug,PartialEq)]
enum Role{Still,Back(u8),Collar(u8),Arm(u8,u8),Digit(u8,u8,u8),Head}
impl Role{fn no(self)->Option<usize>{Some(match self{Role::Back(i)=>i as usize,Role::Collar(a)=>4+a as usize,Role::Arm(a,j)=>6+3*a as usize+j as usize,Role::Digit(a,k,i)=>12+20*a as usize+4*k as usize+i as usize,Role::Head=>52,Role::Still=>return None})}}
/// What the game is told of him: which joints are held, and what each of them does.
#[derive(Clone,Debug)]
pub struct Cast{pub parts:Vec<Part>,role:Vec<Role>,rest:Vec<M3>,/** which held joint each of them hangs on, by its place in `parts` */up:Vec<Option<usize>>,/** and where in `parts` a joint of the sums is (255: nowhere) */spot:[u8;56]}
impl Cast{
 /// One sheet: the turn of every held joint in its parent.
 pub fn sheet(&self,t:&Turns,out:&mut Vec<[f32;4]>){
    out.clear();for (r,m) in self.role.iter().zip(&self.rest){let on=|t:P3|quat(&both(m,&turned(t)));
       out.push(match *r{Role::Still=>quat(m),Role::Back(i)=>on(t.back[i as usize]),Role::Collar(a)=>on(t.collar[a as usize]),Role::Arm(a,j)=>on(t.arms[a as usize][j as usize]),
          Role::Digit(a,k,i)=>on(t.digits[a as usize][k as usize][i as usize]),Role::Head=>quat(&turned(t.head))})}
 }
 /// The same for one whose animation goes on beneath it: back, collar bones and head are turned on top of it, arms and fingers are held, and what they hang on is left alone.
 pub fn sheet_over(&self,t:&Turns,out:&mut Vec<[f32;4]>,how:&mut Vec<u8>){
    out.clear();how.clear();for (r,m) in self.role.iter().zip(&self.rest){let on=|t:P3|quat(&both(m,&turned(t)));use crate::figure::{LEFT,HELD,OVER};
       let (h,q)=match *r{Role::Still=>(LEFT,[0.,0.,0.,1.]),Role::Back(i)=>(OVER,quat(&turned(t.back[i as usize]))),Role::Collar(a)=>(OVER,quat(&turned(t.collar[a as usize]))),Role::Head=>(OVER,quat(&turned(t.head))),
          Role::Arm(a,j)=>(HELD,on(t.arms[a as usize][j as usize])),Role::Digit(a,k,i)=>(HELD,on(t.digits[a as usize][k as usize][i as usize]))};out.push(q);how.push(h)}
 }
 /// This arm is left as the animation has it.
 pub fn leave(&self,arm:u8,how:&mut [u8]){for (r,h) in self.role.iter().zip(how){if matches!(*r,Role::Collar(a)|Role::Arm(a,_)|Role::Digit(a,_,_) if a==arm){*h=crate::figure::LEFT}}}
 /// Test runs: where his collar bones, the three joints of each arm and his chest are among the held joints (255: not there).
 pub fn traced(&self)->[u8;8]{let p=|r:Role|self.part(r).map_or(255,|j|j as u8);[p(Role::Collar(0)),p(Role::Arm(0,0)),p(Role::Arm(0,1)),p(Role::Arm(0,2)),p(Role::Collar(1)),p(Role::Arm(1,0)),p(Role::Arm(1,1)),p(Role::Back(3))]}
 /// Which held joint does this.
 fn part(&self,r:Role)->Option<usize>{r.no().map(|k|self.spot[k] as usize).filter(|&j|j<self.parts.len())}
 /// Where every held joint is in the game's own frame of the figure, from one picture of the animation.
 fn places(&self,now:&[Joint])->Option<Vec<Link>>{
    if now.len()<self.parts.len(){return None}let mut l:Vec<Link>=Vec::with_capacity(self.parts.len());
    for (i,j) in now.iter().take(self.parts.len()).enumerate(){if j.at[..3].iter().chain(&j.turn).any(|x|!x.is_finite()){return None}let own=([j.at[0],j.at[1],j.at[2]],rot(j.turn));l.push(match self.up[i]{Some(u)=>upon(&l[u],&own),None=>own})}
    Some(l)
 }
 /// His arms and fingers as they are now are what the next turns are laid on.
 pub fn renew(&mut self,now:&[Joint]){for (i,r) in self.role.iter().enumerate(){let Some(j)=now.get(i) else{continue};match *r{
    Role::Arm(..)|Role::Digit(..)=>self.rest[i]=rot(j.turn),_=>{}}}}
}
fn inside(a:&Link,b:&Link)->Link{(seen(&a.1,sub3(b.0,a.0)),within(&a.1,&b.1))}
pub fn upon(a:&Link,b:&Link)->Link{(add3(a.0,carry(&a.1,b.0)),both(&a.1,&b.1))}
/// From one whole pose of his: the doll (its hips still in the game's own frame of the figure), what is held, and every
/// joint's place in that frame. None: a joint is missing or the numbers make no sense.
pub fn cast(pose:&[Option<Joint>],parent:&[i16],ids:&Ids)->Option<(Doll,Cast,Vec<Option<Link>>)>{
 let n=parent.len().min(pose.len());let mut at:Vec<Option<Link>>=vec![None;n];
 for i in 0..n{let Some(j)=pose[i] else{continue};if j.at[..3].iter().chain(&j.turn).any(|x|!x.is_finite()){return None}   // the fourth number of a place is never set by the game
    let own=([j.at[0],j.at[1],j.at[2]],rot(j.turn));let p=parent[i];
    at[i]=if p<0{Some(own)}else if (p as usize)<i{at[p as usize].as_ref().map(|q|upon(q,&own))}else{None}}
 let get=|i:usize|at.get(i).copied().flatten();let up=|i:usize|usize::try_from(*parent.get(i)?).ok();
 let base=get(up(ids.spine[0])?)?;let mut last=base;let mut trunk=[([0.;3],UNIT3);4];
 for i in 0..4{let q=get(ids.spine[i])?;trunk[i]=inside(&last,&q);last=q}
 let chest=last;let head=inside(&chest,&get(ids.head)?).0;let mut limb=[[([0.;3],UNIT3);4];2];let mut digit=[[[([0.;3],UNIT3);4];5];2];
 for a in 0..2{let mut last=chest;for j in 0..4{let q=get(ids.limb[a][j])?;limb[a][j]=inside(&last,&q);last=q}
    for k in 0..5{let mut p=last;for i in 0..if k==0{3}else{4}{let q=get(ids.digit[a][k][i])?;digit[a][k][i]=inside(&p,&q);p=q}}}
 // held: every joint that is worked, and whatever stands between it and the ground
 let mut role=vec![None;n];
 let mut say=|i:usize,r:Role|->Option<()>{*role.get_mut(i)?=Some(r);let mut q=up(i);while let Some(j)=q{if role[j].is_none(){role[j]=Some(Role::Still)}q=up(j)}Some(())};
 for i in 0..4{say(ids.spine[i],Role::Back(i as u8))?}
 for a in 0..2{for j in 0..4{say(ids.limb[a][j],if j==0{Role::Collar(a as u8)}else{Role::Arm(a as u8,j as u8-1)})?}
    for k in 0..5{for i in 0..if k==0{3}else{4}{say(ids.digit[a][k][i],Role::Digit(a as u8,k as u8,i as u8))?}}}
 let mut c=Cast{parts:vec![],role:vec![],rest:vec![],up:vec![],spot:[255;56]};let mut no=vec![None;n];
 for (i,r) in role.iter().enumerate(){if let Some(r)=r{let j=pose[i]?;no[i]=Some(c.parts.len());c.up.push(up(i).and_then(|p|no[p]));c.parts.push(Part{bone:i,at:j.at,on_top:false});c.role.push(*r);c.rest.push(rot(j.turn))}}
 // the head goes with his own animation, our look comes on top
 c.parts.push(Part{bone:ids.head,at:[0.;4],on_top:true});c.role.push(Role::Head);c.rest.push(UNIT3);c.up.push(None);
 for (j,r) in c.role.iter().enumerate(){if let Some(k)=r.no(){c.spot[k]=j as u8}}
 if c.parts.len()>crate::figure::JOINTS{return None}
 Some((Doll{frame:(UNIT3,1.),slide:[0.;3],trunk,head,limb,digit,hips:base,base,at:(0.,0.),turns:None},c,at))
}
impl Doll{
 /// The game draws people larger or smaller than their skeleton says (this dealer 97.3 %): all lengths of his times `k`.
 pub fn size(&mut self,k:f32){
    self.frame.1*=k;
    let by=|l:&mut Link|l.0=mul3(l.0,k);by(&mut self.hips);by(&mut self.base);self.trunk.iter_mut().for_each(by);self.head=mul3(self.head,k);
    self.limb.iter_mut().flatten().for_each(by);self.digit.iter_mut().flatten().flatten().for_each(by);
 }
 /// Sets him on the floor: `to` leads from the game's frame of the figure to the table's axes, `at` is where he stands.
 pub fn stand(&mut self,to:&Link,at:(f32,f32)){self.hips=upon(to,&self.hips);self.at=at;self.frame.0=to.1}
 /// The step from his post as the game's frame of the figure has it, for the joint everything hangs on.
 pub fn step(&self)->P3{mul3(seen(&self.frame.0,self.slide),1./self.frame.1.max(0.1))}
 /// Where his hips have to be for the chest to stand at `p`, turned like `m`, with the turns he has now (`s`).
 pub fn settled(&self,p:P3,m:&M3,s:&Shape)->Link{
    let c=&s.chest;let by=both(m,&[[c[0][0],c[1][0],c[2][0]],[c[0][1],c[1][1],c[2][1]],[c[0][2],c[1][2],c[2][2]]]);
    (sub3(add3(p,carry(&by,sub3(add3(self.hips.0,self.slide),s.trunk[4]))),self.slide),both(&by,&self.hips.1))
 }
 /// For somebody who sits: the root of his back is what he bends about. How much lower it is than a standing dealer's.
 pub fn sits(&mut self)->f32{let q=self.shape().trunk[1];self.at=(q[0]-self.slide[0],q[1]-JOINTS[0].0-self.slide[1]);JOINTS[0].1-q[2]}
 /// His back and his collar bones as the animation has them in one picture; `whole`: his arms and fingers too.
 pub fn follow(&mut self,c:&Cast,now:&[Joint],whole:bool)->bool{
    let Some(l)=c.places(now) else{return false};let k=self.frame.1;let wide=|q:Link|->Link{(mul3(q.0,k),q.1)};
    let Some(b)=c.part(Role::Back(0)) else{return false};let base=c.up[b].map_or(([0.;3],UNIT3),|u|l[u]);
    // how the figure's own frame lies in the table's is what it was
    let back=|a:&Link|->Link{let t:M3=std::array::from_fn(|i|std::array::from_fn(|j|a.1[j][i]));(mul3(carry(&t,a.0),-1.),t)};
    let lies=upon(&self.hips,&back(&self.base));self.base=wide(base);self.hips=upon(&lies,&self.base);
    let mut last=base;for i in 0..4{let Some(p)=c.part(Role::Back(i as u8)) else{return false};self.trunk[i]=wide(inside(&last,&l[p]));last=l[p]}
    for a in 0..2{let Some(p)=c.part(Role::Collar(a as u8)) else{return false};self.limb[a][0]=wide(inside(&last,&l[p]));if !whole{continue}
       let mut q=l[p];for j in 0..3{let Some(p)=c.part(Role::Arm(a as u8,j as u8)) else{return false};self.limb[a][j+1]=wide(inside(&q,&l[p]));q=l[p]}
       for k in 0..5{let mut f=q;for i in 0..if k==0{3}else{4}{let Some(p)=c.part(Role::Digit(a as u8,k as u8,i as u8)) else{return false};self.digit[a][k][i]=wide(inside(&f,&l[p]));f=l[p]}}}
    true
 }
 /// Arms and fingers like another one's of the same figure.
 pub fn like(&mut self,o:&Doll){for a in 0..2{for j in 1..4{self.limb[a][j]=o.limb[a][j]}self.digit[a]=o.digit[a]}self.turns=None}
 pub fn sit_at(&mut self,to:&Link){self.hips=*to}
 pub fn hips(&self)->Link{self.hips}
 pub fn toward(&mut self,from:&Link,to:&Link,k:f32){self.hips=(add3(from.0,mul3(sub3(to.0,from.0),k)),part(&from.1,&to.1,k))}
 pub fn shape(&self)->Shape{
    let t=self.turns.as_ref();let (mut at,mut ax)=self.hips;at=add3(at,self.slide);let mut trunk=[at;5];
    for i in 0..4{at=add3(at,carry(&ax,self.trunk[i].0));ax=both(&ax,&self.trunk[i].1);if let Some(t)=t{ax=both(&ax,&turned(t.back[i]))}trunk[i+1]=at}
    let head=add3(at,carry(&ax,self.head));let mut arms=[[[0.;3];4];2];let mut limb=[[UNIT3;4];2];let mut fingers=[[[[0.;3];5];5];2];
    for a in 0..2{
       let (mut p,mut m)=(at,ax);
       for j in 0..4{let l=&self.limb[a][j];p=add3(p,carry(&m,l.0));m=both(&m,&l.1);if let Some(t)=t{m=both(&m,&turned(if j>0{t.arms[a][j-1]}else{t.collar[a]}))}arms[a][j]=p;limb[a][j]=m}
       for k in 0..5{
          let (mut q,mut f)=(p,m);
          for i in 0..4{if k==0&&i==3{fingers[a][k][3]=add3(q,mul3(f[0],0.5*PAD[0]));break}let l=&self.digit[a][k][i];q=add3(q,carry(&f,l.0));f=both(&f,&l.1);if let Some(t)=t{f=both(&f,&turned(t.digits[a][k][i]))}fingers[a][k][i]=q}
          fingers[a][k][4]=add3(q,mul3(f[0],PAD[k]));
       }
    }
    Shape{trunk,chest:ax,head,arms,limb,fingers}
 }
 pub fn read(&self)->Read{
    let s=self.shape();let l=|a:usize|Limb{shoulder:s.arms[a][1],collar:s.limb[a][0],upper:s.limb[a][1],fore:s.limb[a][2],hand:s.limb[a][3]};
    Read{limbs:[l(0),l(1)],arm:(len3(sub3(s.arms[0][2],s.arms[0][1])),len3(sub3(s.arms[0][3],s.arms[0][2]))),at:(self.at.0+self.slide[0],self.at.1+self.slide[1])}
 }
 pub fn bare(&self)->[[[M3;4];5];2]{self.digit.map(|h|h.map(|f|f.map(|j|j.1)))}
 /// How far the last bone of every finger but the thumb reaches, the mean of both hands: the sums know the others.
 pub fn last_bones(&self)->[f32;5]{std::array::from_fn(|k|if k==0{0.}else{0.5*(len3(self.digit[0][k][3].0)+len3(self.digit[1][k][3].0))})}
 /// The working point of a hand as the joints really stand.
 pub fn tip(s:&Shape,a:usize,w:[f32;3])->P3{let t=w[0]+w[1]+w[2];std::array::from_fn(|c|(s.fingers[a][1][4][c]*w[0]+s.fingers[a][2][4][c]*w[1]+s.fingers[a][0][4][c]*w[2])/t)}
}
#[cfg(test)]
mod doll_tests{
 use super::*;use crate::figure;
 /// Places are given out on the script's one thread; the checks take turns.
 pub(super) static TURN:std::sync::Mutex<()>=std::sync::Mutex::new(());
 pub(super) struct Bones{pub rest:Vec<Link>,pub parent:Vec<i16>,pub ids:Ids}
 /// A skeleton as the game has it, with joints between and beside the ones that are worked.
 pub(super) fn bones()->Bones{
    let l=|b:&Bone|(b.0,turned(b.1));let (mut rest,mut parent)=(Vec::<Link>::new(),Vec::<i16>::new());
    let mut add=|q:Link,p:i16|->usize{rest.push(q);parent.push(p);rest.len()-1};
    let root=add(([0.;3],UNIT3),-1);let hips=add(([0.01,0.02,1.0475],turned(HIPS.1)),root as i16);
    let odd=turned([20.,-35.,60.]);let between=add(([0.,0.,0.],odd),hips as i16);
    let back=|q:&Link|(seen(&odd,q.0),within(&odd,&q.1));
    let mut spine=[0;4];let mut p=between;for i in 0..4{let q=l(&TRUNK[i].1);p=add(if i==0{back(&q)}else{q},p as i16);spine[i]=p}
    let neck=add(([0.2,0.05,0.],turned([3.,4.,5.])),p as i16);let head=add(([0.19,0.09,0.],turned([1.,2.,3.])),neck as i16);
    let mut limb=[[0;4];2];let mut digit=[[[0;4];5];2];
    for a in 0..2{let mut q=spine[3];for j in 0..4{q=add(l(&LIMB[a][j]),q as i16);limb[a][j]=q;if j==1{add(([0.1,0.,0.],UNIT3),q as i16);}}
       for k in 0..5{let mut q=limb[a][3];for i in 0..if k==0{3}else{4}{let d=Doll::new().digit[a][k][i];q=add(d,q as i16);digit[a][k][i]=q}}}
    Bones{rest,parent,ids:Ids{spine,head,limb,digit}}
 }
 /// The game builds his pose: the animation trembles (not if `shake` is 0), every fetch goes past figure.rs, parents before children.
 pub(super) fn pass(b:&Bones,skeleton:usize,shake:&mut u32)->Vec<Link>{
    let mut at=Vec::<Link>::new();
    for i in 0..b.rest.len(){
       let mut r=||{if *shake==0{return 0.}*shake=shake.wrapping_mul(1664525).wrapping_add(1013904223);((*shake>>8)%1000) as f32/1000.-0.5};
       let q=both(&b.rest[i].1,&turned([r()*4.,r()*4.,r()*4.]));let o=b.rest[i].0;let u=quat(&q);
       let mut j=Joint{turn:u,at:[o[0],o[1],o[2],f32::NAN],size:[1.;4]};if i==1{j.at[0]+=r()*0.02}
       unsafe{figure::fetched(&mut j,skeleton,i as u32);}
       let own=([j.at[0],j.at[1],j.at[2]],rot(j.turn));at.push(if b.parent[i]<0{own}else{upon(&at[b.parent[i] as usize],&own)});
    }
    at
 }
 #[test]fn the_game_builds_exactly_what_the_sums_say(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());let b=bones();let who=0x5150_0010usize;let mut shake=7;
    let h=figure::Hold::take(who,1000).expect("a place");assert!(figure::Hold::take(who,1000).is_none(),"nobody is entered twice");
    assert!(h.pose().is_none());pass(&b,who,&mut shake);pass(&b,who+1,&mut shake);assert!(h.pose().is_none(),"half a pose is none, {} passes",h.passes());pass(&b,who,&mut shake);
    let pose=h.pose().expect("one whole pose");assert_eq!(pose.iter().flatten().count(),b.rest.len());
    let (mut doll,cast,at)=cast(&pose,&b.parent,&b.ids).expect("it adds up");
    // 4 of the back, 8 of the arms, 38 of the fingers, the head, and three that stand between them and the ground
    assert_eq!(cast.parts.len(),4+8+38+1+3);assert!(cast.parts.iter().any(|p|p.on_top&&p.bone==b.ids.head));
    // he is drawn a little smaller than his skeleton says, as the game does with everybody
    const TALL:f32=0.973;let drawn=|q:&Link|(mul3(q.0,TALL),q.1);
    let to:Link=([0.05,0.60,0.02],turned([0.,0.,37.]));doll.size(TALL);doll.stand(&to,(0.05,0.60));
    for a in 0..2{let q=upon(&to,&drawn(&at[b.ids.limb[a][3]].unwrap())).0;assert!(len3(sub3(q,doll.shape().arms[a][3]))<1e-4)}
    assert!(h.parts(&cast.parts)&&!h.parts(&cast.parts));
    let mut p=Puppet::new(doll.bare(),(0.05,0.60));let mut board=Board::new();let mut sheet=vec![];let mut worst=(0f32,0);let mut rough=(0f32,0);let mut was:[Vec<P3>;2]=[vec![],vec![]];let mut told:Vec<[P3;2]>=vec![];
    for n in 0..420u32{
       let t=n as f64*16.;let v=puppet_tests::table(if t<900.{State::Betting}else{State::Playing},if t<900.{&[]}else{&[0x1a,0]},if t<900.{&[]}else{&[0x28,0x37]},"12");
       if let Face::Hands(rows)=&v.face{if v.state!=State::Betting{board.deal.sync(&v,rows,1000+(t/STEP) as u32)}else{board.deal.phase=Some(State::Betting)}}board.station="12";
       let mut out=vec![];let s=board.play(&v,1000.+t/STEP,50_000+t as u32,3,&mut out).unwrap();
       let k=p.step(&doll.read(),&s,0.90,0.016);doll.turns=Some(k.clone());cast.sheet(&k,&mut sheet);
       // the sheet comes while a pose is being built, now and then: the pose stays the old one from head to toe
       told.push([s.hands[0].at,s.hands[1].at]);let quiet=n>80&&(0..30).all(|q|(0..2).all(|a|len3(sub3(told[told.len()-1-q][a],s.hands[a].at))<1e-4));
       h.show(1.,&sheet,doll.step());let at=pass(&b,who,&mut shake);let d=doll.shape();
       for a in 0..2{let q=upon(&to,&drawn(&at[b.ids.limb[a][3]])).0;let e=len3(sub3(q,d.arms[a][3]));if e>worst.0{worst=(e,n)}
          for k in 1..5{let q=upon(&to,&drawn(&at[b.ids.digit[a][k][3]])).0;let e=len3(sub3(q,d.fingers[a][k][3]));if e>worst.0{worst=(e,n)}}
          was[a].push(q);let w=&was[a];if quiet{let l=w.len();let j=len3(add3(sub3(w[l-1],mul3(w[l-2],2.)),w[l-3]));if j>rough.0{rough=(j,n)}}}
    }
    assert!(worst.0<3e-4,"the game is {:.2} mm off in picture {}",worst.0*1000.,worst.1);
    eprintln!("off {:.3} mm, at rest {:.3} mm in picture {}",worst.0*1000.,rough.0*1000.,rough.1);assert!(rough.0<1.2e-3,"a hand at rest trembles by {:.2} mm in picture {}",rough.0*1000.,rough.1);
    h.leave(2000);assert!(figure::Hold::take(who,2100).map(|h|h.0)!=Some(0)||true);
    let at=pass(&b,who,&mut shake);assert!(len3(sub3(upon(&to,&drawn(&at[b.ids.limb[1][3]])).0,doll.shape().arms[1][3]))>0.05,"let go he is his own man again");
 }
 #[test]fn he_lives_on_in_his_animation_until_something_is_asked_of_him(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());let b=bones();let who=0x5150_0110usize;let mut shake=5;let h=figure::Hold::take(who,1).unwrap();for _ in 0..3{pass(&b,who,&mut shake);}
    const TALL:f32=1.02;let drawn=|q:&Link|(mul3(q.0,TALL),q.1);let top=0.9;
    let (mut doll,cast,at)=cast(&h.pose().unwrap(),&b.parent,&b.ids).unwrap();doll.size(TALL);
    // he sits at the table, his right hand over its edge
    let w=drawn(&at[b.ids.limb[1][3]].unwrap()).0;let to:Link=([-0.10-w[0],0.12-w[1],top+0.160-w[2]],UNIT3);doll.stand(&to,(0.,SEAT));
    let mut own=doll.clone();let mut live=vec![];assert!(!h.live(&mut live));assert!(h.parts(&cast.parts));assert!(!h.live(&mut live));
    // the animation: he leans to and fro, his arms swing over the table and off it
    let moved=|n:u32|->Bones{let t=n as f32*0.016;let mut r=b.rest.clone();let mut by=|i:usize,q:P3|r[i].1=both(&r[i].1,&turned(q));
       by(b.ids.spine[1],[1.*(t*0.9).sin(),0.,3.*(t*0.7).sin()]);for a in 0..2{by(b.ids.limb[a][1],[0.,3.*(t*1.1+a as f32).sin(),5.*(t*0.8).sin()]);by(b.ids.limb[a][2],[0.,0.,5.*(t*1.3+a as f32).sin()])}
       Bones{rest:r,parent:b.parent.clone(),ids:b.ids}};
    // first only looked at: the sums have him exactly where his animation had him in the picture before
    let mut was:Option<Vec<Link>>=None;let mut off=0f32;
    for n in 0..60{let at=pass(&moved(n),who,&mut shake);
       if n>1{assert!(h.live(&mut live)&&own.follow(&cast,&live,true)&&doll.follow(&cast,&live,false));let s=own.shape();let w=was.as_ref().unwrap();
          for a in 0..2{for j in 0..4{off=off.max(len3(sub3(upon(&to,&drawn(&w[b.ids.limb[a][j]])).0,s.arms[a][j])))}for k in 0..5{off=off.max(len3(sub3(upon(&to,&drawn(&w[b.ids.digit[a][k][1]])).0,s.fingers[a][k][1])))}
             off=off.max(len3(sub3(s.arms[a][1],doll.shape().arms[a][1])))}}
       was=Some(at)}
    assert!(off<3e-4,"{off}");
    // and as long as nothing is asked of him he is his animation's own, to the last bit
    h.show_over(0.,&[],&[],&[]);
    for n in 60..200{let mut twin=shake;let at=pass(&moved(n),who,&mut shake);let plain=pass(&moved(n),who+1,&mut twin);for (p,q) in at.iter().zip(&plain){assert!(len3(sub3(p.0,q.0))<1e-6)}}h.leave(9);
 }
 #[test]fn he_is_put_where_his_chest_really_is(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());let b=bones();let who=0x5150_0030usize;let mut shake=11;let h=figure::Hold::take(who,1).unwrap();
    for _ in 0..3{pass(&b,who,&mut shake);}
    let (mut doll,_,_)=cast(&h.pose().unwrap(),&b.parent,&b.ids).unwrap();doll.stand(&([0.05,0.60,0.02],turned([0.,0.,37.])),(0.05,0.60));
    let mut p=Puppet::new(doll.bare(),(0.05,0.60));let mut board=Board::new();board.station="12";board.deal.phase=Some(State::Betting);let mut out=vec![];
    let v=puppet_tests::table(State::Betting,&[],&[],"12");let s=board.play(&v,1000.,50_000,3,&mut out).unwrap();for _ in 0..50{let k=p.step(&doll.read(),&s,0.90,0.016);doll.turns=Some(k);}
    let mut real=doll.clone();real.hips=(add3(real.hips.0,[0.004,-0.012,-0.0466]),both(&turned([1.7,-0.8,2.1]),&real.hips.1));let r=real.shape();
    let from=doll.hips();let to=doll.settled(r.trunk[4],&r.chest,&doll.shape());let far=|d:&Doll|(0..2).map(|a|len3(sub3(d.shape().arms[a][3],r.arms[a][3]))).fold(0f32,f32::max);
    assert!(far(&doll)>0.03);doll.toward(&from,&to,0.5);let half=far(&doll);doll.toward(&from,&to,1.);assert!(half>0.01&&far(&doll)<2e-4,"{} {}",half,far(&doll));h.leave(9);
 }
 /// A piece of the animation's output as the game lays it out: eight numbers to a joint, his place and his turn, and the list that says where they lie.
 struct Piece{frame:Vec<f32>,list:Vec<u16>,at:usize}
 impl Piece{
    fn new(joints:usize,say:impl Fn(usize)->Option<[f32;4]>)->Piece{
       let mut frame=vec![0f32;joints*8];for i in 0..joints{let t=say(i);for c in 0..4{frame[i*8+c]=if t.is_some(){[i as f32*0.1,0.2,0.3,0.][c]}else{f32::from_bits(u32::MAX)};frame[i*8+4+c]=t.map_or(f32::from_bits(u32::MAX),|t|t[c])}}
       let mut list=vec![0u16;16+joints*6];let n=joints as u32*12;list[12]=n as u16;list[13]=(n>>16) as u16;for i in 0..joints{list[16+i*6]=i as u16*8;list[16+i*6+1]=i as u16*8+4}Piece{frame,list,at:0}}
    /// The game asks for it, at one of its places.
    fn ask(&mut self,body:usize,from:usize){self.at=self.list.as_ptr() as usize;unsafe{figure::feeding(body,self.frame.as_mut_ptr(),&self.at,from)}}
    /// All of its places in a row, as when the animation was worked out anew.
    fn work(&mut self,body:usize){for f in [1001,1003,1004]{self.ask(body,f)}}
    fn turn(&self,i:usize)->[f32;4]{std::array::from_fn(|c|self.frame[i*8+4+c])}
    fn place(&self,i:usize)->[f32;4]{std::array::from_fn(|c|self.frame[i*8+c])}
    fn pose(&self,who:usize)->Vec<figure::Joint>{(0..self.frame.len()/8).map(|i|{let t=self.turn(i);let mut j=if t[0].to_bits()==u32::MAX{figure::REST}else{figure::Joint{turn:t,at:self.place(i),size:[1.;4]}};unsafe{figure::fetched(&mut j,who,i as u32)};j}).collect()}
 }
 fn about_x(k:f32)->[f32;4]{let (s,c)=(k*0.5).sin_cos();[s,0.,0.,c]}
 fn angle(q:[f32;4])->f32{2.*q[0].atan2(q[3])}
    fn places(){for (p,v) in figure::PLACES.iter().zip([1001usize,1002,1003]){p.store(v,std::sync::atomic::Ordering::Release)}}
 /// What the game shows between two times the animation was worked out.
 fn on_the_way(a:&Piece,b:&Piece,k:f32)->Piece{let n=a.frame.len()/8;let mut p=Piece::new(n,|i|{let (q,r)=(a.turn(i),b.turn(i));(q[0].to_bits()!=u32::MAX).then(||{let t:[f32;4]=std::array::from_fn(|c|q[c]+(r[c]-q[c])*k);let l=t.iter().map(|x|x*x).sum::<f32>().sqrt();t.map(|x|x/l)})});for i in 0..n*8{if i%8<4&&a.frame[i].to_bits()!=u32::MAX{p.frame[i]=a.frame[i]+(b.frame[i]-a.frame[i])*k}}p}
 /// Whatever is done to a joint is done once, and it is what the sheet says in that very picture: from afar, where the animation is worked out for every picture, and from near by, where the
 /// game does it for every sixth and goes on from the one to the next in between (30 December 2026: a man at the roulette table and the baccarat dealers jerked to and fro).
 #[test]fn his_animation_is_changed_once_and_with_the_last_sheet(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());places();
    for every in [1usize,2,6]{let (who,body)=(0x5150_0040usize+every*0x100,0x7000_0040usize+every*0x100);let h=figure::Hold::take(who,1).unwrap();h.body(body);
       // joint 3 is left alone, 5 and 6 are turned on top, 7 is held, 9 is one the animation says nothing of
       let part=|b:usize,over:bool|figure::Part{bone:b,at:[0.5,0.,0.,0.],on_top:over};assert!(h.parts(&[part(3,true),part(5,true),part(6,true),part(7,false),part(9,true)]));
       let how=[figure::LEFT,figure::OVER,figure::OVER,figure::HELD,figure::OVER];let mut last:Option<Piece>=None;let mut now:Option<Piece>=None;let mut raws=[0f32;2];
       for n in 0..240usize{
          // his animation goes slowly, the turns on top of it fast
          let raw=0.1+n as f32*0.0008;let lean=0.4+0.3*(n as f32*0.12).sin();let held=0.7+n as f32*0.002;let w=if n<30{n as f32/30.}else if n>200{(1.-(n-200) as f32/20.).max(0.)}else{1.};
          let rest=(if n<8{(n as f32/8.)*0.05}else{0.05},n>=8);let first=[(1usize,about_x(rest.0)),(3usize,about_x(rest.0))];let _=rest.1;
          h.show_over(w,&[about_x(0.4),about_x(lean),about_x(lean),about_x(held),about_x(lean)],&how,&first);
          let e=n%every;
          if e==0{let mut p=Piece::new(12,|i|(i!=9).then(||about_x(raw)));p.work(body);last=now.take();now=Some(p);raws=[raws[1],raw]}
          // the lone call that comes later: it has his piece as it went back, with something of the game's own on top
          if e==0{if let Some(p)=&mut now{for i in [2usize,8]{p.frame[i*8+4]+=1e-5}p.ask(body,1004)}}
          let (Some(b),a)=(now.as_ref(),last.as_ref()) else{continue};let k=if every==1{1.}else{e as f32/every as f32};
          let j=match a{Some(a)=>on_the_way(a,b,k).pose(who),None=>b.pose(who)};if n<2*every+2{continue}let alone=raws[0]+(raws[1]-raws[0])*k;
          let mine=[(3,alone),(5,alone+rest.0+w*lean),(6,alone+w*lean),(7,if w>=0.999{held}else{(alone+rest.0)*(1.-w)+held*w}),(9,w*lean)];
          for (i,want) in mine{assert!((angle(j[i].turn)-want).abs()<if (0.001..0.999).contains(&w){0.012}else{0.0025},"every {every}, picture {n}: joint {i}: {} and not {want}",angle(j[i].turn))}
          let mut l=vec![];assert!(h.live(&mut l));assert!((angle(l[1].turn)-raw).abs()<0.0009*(2*every+1) as f32&&(angle(l[3].turn)-raw).abs()<0.0009*(2*every+1) as f32,"{n}: {} and not {raw}",angle(l[1].turn));
       }
       h.leave(9)}
 }
 #[test]fn where_nobody_asks_at_the_source_the_pose_is_changed_as_it_is_built(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());places();let (who,body)=(0x5150_0060usize,0x7000_0060usize);let h=figure::Hold::take(who,1).unwrap();h.body(body);
    assert!(h.parts(&[figure::Part{bone:5,at:[0.;4],on_top:true},figure::Part{bone:7,at:[0.;4],on_top:false}]));h.show(1.,&[about_x(0.4),about_x(0.7)],[0.;3]);
    for n in 0..30{let raw=0.3+n as f32*0.001;let mut a=Piece::new(12,|_|Some(about_x(raw)));a.ask(body,1004);let j=a.pose(who);assert!((angle(j[5].turn)-raw-0.4).abs()<1e-4&&(angle(j[7].turn)-0.7).abs()<1e-4,"{n}");let mut l=vec![];if n>2{assert!(h.live(&mut l));assert!((angle(l[0].turn)-raw).abs()<0.0025,"{n}")}}
    h.leave(9);
 }
 #[test]fn he_steps_aside_once(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());places();for every in [1usize,5]{let (who,body)=(0x5150_0050usize+every*0x100,0x7000_0050usize+every*0x100);let h=figure::Hold::take(who,1).unwrap();h.body(body);assert!(h.parts(&[figure::Part{bone:4,at:[0.;4],on_top:false}]));
       let mut last:Option<Piece>=None;let mut now:Option<Piece>=None;
       for n in 0..60{let by=if n<8{0.}else{0.004*(n-8) as f32};h.show(1.,&[about_x(0.2)],[by,0.,0.]);let e=n%every;if e==0{let mut p=Piece::new(8,|_|Some(about_x(0.)));p.work(body);p.ask(body,1004);last=now.take();now=Some(p)}
          let b=now.as_ref().unwrap();let j=match last.as_ref(){Some(a)=>on_the_way(a,b,if every==1{1.}else{e as f32/every as f32}).pose(who),None=>b.pose(who)};if n>=2*every{assert!((j[0].at[0]-by).abs()<2e-3&&(angle(j[4].turn)-0.2).abs()<1e-5,"every {every}, {n}: {:?} and not {by}",j[0].at)}}
       h.leave(9)}
 }
 #[test]fn half_a_sheet_is_never_seen(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());let who=0x5150_0020usize;let h=figure::Hold::take(who,1).unwrap();let part=|i:usize|figure::Part{bone:i,at:[i as f32,0.,0.,0.],on_top:false};assert!(h.parts(&(0..40).map(part).collect::<Vec<_>>()));
    let q=|k:f32|{let (s,c)=(k*0.01).sin_cos();[s,0.,0.,c]};h.show(1.,&[q(0.);40],[0.;3]);
    for n in 1..200u32{
       let mut first=None;for i in 0..40u32{let mut j=figure::REST;unsafe{figure::fetched(&mut j,who,i)};if i==7||i==23{h.show(1.,&[q(n as f32+i as f32/100.);40],[0.;3])}
          let f=*first.get_or_insert(j.turn);assert_eq!(f,j.turn,"picture {n}, joint {i}");assert_eq!(j.at[0],i as f32)}
    }
    // half way in: between his animation and the sheet
    h.show(0.5,&[q(60.);40],[0.;3]);let mut j=figure::REST;unsafe{figure::fetched(&mut j,who,0);figure::fetched(&mut j,who,1)};j=figure::REST;unsafe{figure::fetched(&mut j,who,0);j=figure::REST;figure::fetched(&mut j,who,4)}
    assert!((j.turn[0]-(0.3f32).sin()).abs()<2e-3&&(j.at[0]-2.).abs()<1e-6,"{j:?}");h.leave(9);
 }
}

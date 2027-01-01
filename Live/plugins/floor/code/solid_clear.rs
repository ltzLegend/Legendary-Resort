// The padded edge of a table, as he has it before him: his hands go over it when he plays, his chips stand behind it, and `Deep` measures how far his own animation goes into it.
// Whoever only sits there keeps the arms of his animation. The game looks where a hand is, and in the next picture its animation answers: an arm that was lifted off the leather came back turned
// the other way, and hands that lay clasped jumped apart and together eight times a second (30 December 2026, the owner: "NPCs are spazzing out"). Tried and given up: a lift laid on top in every
// picture, the game's own switch for correcting arms, and the arms taken over and held, which made them fly about. What helps is where he sits: a little further back, a little higher.
#[derive(Clone,Copy,Debug)]
pub struct Pad{/** how far out, at nine places from 40 cm on his right to 40 cm on his left */out:[f32;9],high:f32,wide:f32}
include!("solid_rails.rs");
/// So far before the edge the way up begins (m): a hand that comes in low is over the pad when it gets there.
const RAMP:f32=0.075;
/// Under this he is under the table, not on it: his lap, his knees (m, from the felt).
const UNDER:f32=-0.105;
impl Pad{
 pub fn of(table:&str,chair:u8)->Option<&'static Pad>{let l=PAD_OF.iter().find(|p|p.0==table)?.1;Some(&PADS[*l.get((chair as usize).wrapping_sub(1))? as usize])}
 /// The same for whoever has this mark. Who stands at a wheel has no chair: the rail is one straight line there, and his feet say how far off it is.
 pub fn at(table:&str,m:&crate::motions::Mark)->Option<Pad>{
    if m.n>0{return Pad::of(table,m.n).copied()}if !wheel(table){return None}
    let (p,q)=(Pad::of(table,2)?,crate::motions::mark(m.id,2)?);let (x,y)=(-m.yaw.sin(),m.yaw.cos());let (fx,fd)=(0.9396926*x-0.3420201*y,-0.3420201*x-0.9396926*y);
    let nearer=(m.foot[0]-q.foot[0])*fx+(m.foot[1]-q.foot[1])*fd;Some(Pad{out:p.out.map(|o|o+nearer),..*p})
 }
 /// The outer edge of the pad at `u`.
 pub fn edge(&self,u:f32)->f32{let x=((u+0.40)/0.10).clamp(-1.5,9.5);let i=(x.floor().max(0.) as usize).min(7);let k=x-i as f32;self.out[i]+(self.out[i+1]-self.out[i])*k}
 /// Where the felt begins behind it, and how high it stands.
 pub fn inside(&self,u:f32)->f32{self.edge(u)-self.wide}
 pub fn top(&self)->f32{self.high}
 /// How high something stands there, over the felt; far down where there is nothing.
 pub fn high(&self,u:f32,v:f32)->f32{
    let s=self.edge(u)-v;let soft=|k:f32|{let k=k.clamp(0.,1.);k*k*(3.-2.*k)};
    if s<=-RAMP{-9.}else if s<0.{UNDER+(self.high-UNDER)*soft(1.+s/RAMP)}else if s<self.wide{self.high}else{self.high*(1.-soft((s-self.wide)/0.022))}
 }
 /// How deep a point of him is in it, `thick` around it; 0: it is clear.
 fn low(&self,p:P3,thick:f32)->f32{if p[2]<UNDER{return 0.}(self.high(p[0],p[1])+thick-p[2]).max(0.)}
}
/// One arm of his in the table's axes with the felt as nought: elbow, wrist, and the joints of the fingers.
#[derive(Clone,Copy,Debug)]
pub struct Limb3{pub elbow:P3,pub wrist:P3,pub fingers:[[P3;5];5]}
impl Limb3{
 /// What of it can lie in a table, and how thick he is there. The forearm lies in the pad a little, and the pad gives a little: flesh and leather.
 fn points(&self)->[(P3,f32);30]{
    let mut o=[([0.;3],0.);30];o[0]=(self.wrist,0.026);
    for k in 0..5{for i in 0..5{o[1+5*k+i]=(self.fingers[k][i],match i{4=>0.0075,3=>0.0080,0=>0.017,_=>0.0100})}}
    for (n,(f,thick)) in [(0.02,0.022),(0.30,0.026),(0.55,0.024),(0.80,0.022)].into_iter().enumerate(){o[26+n]=(std::array::from_fn(|c|self.elbow[c]+(self.wrist[c]-self.elbow[c])*f),thick)}o
 }
 /// How deep it is in the edge or the felt.
 pub fn deep(&self,p:&Pad)->f32{self.points().iter().map(|q|p.low(q.0,q.1)).fold(0.,f32::max)}
}
/// Only in a watched test run: how deep his own animation goes into the edge of his table, as he sits and as it would be if he sat further back or higher.
#[derive(Clone,Debug,Default)]
pub struct Deep{n:u32,most:[[f32;7];6],over:[[u32;7];6],/** where the deepest point of him was: his left, toward him, over the felt */at:(f32,P3)}
impl Deep{
 pub const BACK:[f32;7]=[0.,0.015,0.03,0.045,0.06,0.075,0.09];
 pub const UP:[f32;6]=[0.,0.01,0.02,0.03,0.04,0.05];
 pub fn note(&mut self,s:&Shape,p:&Pad,top:f32){
    self.n+=1;
    for (i,&up) in Self::UP.iter().enumerate(){for (j,&back) in Self::BACK.iter().enumerate(){
       let put=|q:P3|[q[0],q[1]+back,q[2]-top+up];let mut most=0f32;
       for a in 0..2{
          let l=Limb3{elbow:put(s.arms[a][2]),wrist:put(s.arms[a][3]),fingers:std::array::from_fn(|k|std::array::from_fn(|i|put(s.fingers[a][k][i])))};
          for (q,thick) in l.points(){let d=p.low(q,thick);if d>most{most=d;if i==0&&j==0&&d>self.at.0{self.at=(d,q)}}}
       }
       self.most[i][j]=self.most[i][j].max(most);if most>0.012{self.over[i][j]+=1}
    }}
 }
 /// What was found, every `n` pictures; then it begins anew.
 pub fn told(&mut self,n:u32)->Option<String>{
    if self.n<n{return None}let mut o=format!("deepest {:.0} mm at {:.2} {:.2} {:.3};",self.at.0*1000.,self.at.1[0],self.at.1[1],self.at.1[2]);
    for i in 0..Self::UP.len(){o.push_str(&format!(" up{:.0}:",Self::UP[i]*1000.));for j in 0..Self::BACK.len(){o.push_str(&format!(" {:.0}/{:.0}%",self.most[i][j]*1000.,100.*self.over[i][j] as f32/self.n as f32))}}
    *self=Deep::default();Some(o)
 }
}
#[cfg(test)]
mod clear_tests{
 use super::*;
 #[test]fn every_chair_of_the_card_tables_has_its_pad(){
    for (t,l) in PAD_OF{for n in 1..=l.len() as u8{let p=Pad::of(t,n).unwrap();
       // the pad is a hand's length before him, no table comes nearer than his belly, and it is felt behind it
       assert!((0.10..0.32).contains(&p.edge(0.)),"{t} {n} {}",p.edge(0.));assert!((0.030..0.080).contains(&p.high)&&(0.07..0.15).contains(&p.wide),"{t} {n}");
       for u in [-0.35f32,-0.2,0.,0.2,0.35]{let e=p.edge(u);assert!(p.high(u,e-0.03)==p.high&&p.high(u,e-p.wide-0.05).abs()<1e-4&&p.high(u,e+0.10)< -1.,"{t} {n} {u}");
          // no step anywhere on the way in
          let mut was=p.high(u,e+RAMP-0.0001);for i in 1..200{let h=p.high(u,e+RAMP-0.0001-i as f32*0.001);assert!((h-was).abs()<0.0045,"{t} {n} {u} {i}: {was} {h}");was=h}}}}
    assert!(Pad::of("02",9).is_none()&&Pad::of("04",1).is_none());
 }
 #[test]fn it_is_told_how_deep_he_is_in_it_and_how_he_would_have_to_sit(){
    // a flat hand over the edge of T04, three centimetres too low: a little higher or a good way back, and it is clear
    let p=Pad::of("T04",3).unwrap();let e=p.edge(-0.10);let w=[-0.10,e-0.02,p.top()+0.026-0.030];
    let fingers:[[P3;5];5]=std::array::from_fn(|k|std::array::from_fn(|i|[w[0]+0.018*(k as f32-2.),w[1]-0.05-0.022*i as f32,w[2]+0.012]));let far=[0.30,0.60,-0.40];
    let up=|q:P3|[q[0],q[1],q[2]+0.9];let sh=Shape{trunk:[[0.;3];5],chest:UNIT3,head:[0.;3],arms:[[up(far);4],[up(far),up(far),up([-0.24,e+0.26,w[2]+0.06]),up(w)]],limb:[[UNIT3;4];2],fingers:[[[up(far);5];5],std::array::from_fn(|k|fingers[k].map(up))]};
    let mut d=Deep::default();for _ in 0..3{d.note(&sh,p,0.9)}assert!((d.at.0-0.030).abs()<0.004,"{:?}",d.at);
    assert!((d.most[0][0]-d.most[2][0]-0.020).abs()<0.002&&d.most[3][0]<0.004&&d.most[0][6]<0.006&&d.over[0][0]==3&&d.over[3][0]==0,"{:?}",d.most);
    assert!(d.told(4).is_none()&&d.told(3).is_some_and(|t|t.contains("up30:"))&&d.told(1).is_none());
 }
}

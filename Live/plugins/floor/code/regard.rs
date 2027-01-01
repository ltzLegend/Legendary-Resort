// Whoever serves the guest looks at him: the teller at an open window, the receptionist, the barman who offers a word. Only the
// head turns, on top of whatever he is doing, and slowly enough to be a person's look and not a machine's.
/// How far the head is turned on top of the animation: to his left, down (degrees), and whether he is meant to look at all.
#[derive(Clone,Copy,Default,Debug)]
pub(crate) struct Gaze{pub yaw:f32,pub down:f32}
impl Gaze{
 /// `ahead` is where the face points now (our own turn included), `to` the way from his head to the guest's. False when the guest
 /// is not to be looked at from there (behind him, or too close to make out).
 pub fn meet(&mut self,ahead:[f32;3],to:[f32;3],dt:f32)->bool{
    let (fl,tl)=(ahead[0].hypot(ahead[1]),to[0].hypot(to[1]));if !(fl>0.15&&tl>0.25){return false}
    let left=(ahead[0]*to[1]-ahead[1]*to[0]).atan2(ahead[0]*to[0]+ahead[1]*to[1]).to_degrees();
    let down=(ahead[2].atan2(fl)-to[2].atan2(tl)).to_degrees();
    if (self.yaw+left).abs()>78.{return false}
    let k=1.-(-dt/0.30).exp();
    self.yaw=(self.yaw+k*left).clamp(-44.,44.);self.down=(self.down+k*down).clamp(-16.,22.);true
 }
 /// He looks away again. True when nothing of the look is left.
 pub fn part(&mut self,dt:f32)->bool{let k=(-dt/0.38).exp();self.yaw*=k;self.down*=k;self.yaw.abs()<0.4&&self.down.abs()<0.4}
}
#[cfg(test)]
mod regard_tests{
 use super::Gaze;
 fn face(yaw:f32,down:f32)->[f32;3]{let (y,d)=(yaw.to_radians(),down.to_radians());[-y.sin()*d.cos(),y.cos()*d.cos(),-d.sin()]}
 /// A head in the game: his own animation, and our turn on top of it, seen two turns late.
 #[test]fn eyes_meet_and_part(){
    for fps in [30.,60.]{for place in [-50f32,-20.,0.,35.,60.]{
       let dt=1./fps;let mut g=Gaze::default();let mut late=[(0.,0.);3];let mut err=0f32;
       for n in 0..(3.*fps) as usize{let t=n as f32*dt;
          let own=(6.*(t*1.3).sin(),4.+3.*(t*0.9).cos());let seen=face(own.0+late[2].0,own.1+late[2].1);
          let was=g;assert!(g.meet(seen,face(place,2.),dt));late=[(g.yaw,g.down),late[0],late[1]];
          assert!((g.yaw-was.yaw).abs()<260.*dt&&(g.down-was.down).abs()<120.*dt,"a jerk of the head");
          if t>2.{err=err.max((own.0+g.yaw-place).abs())}
       }
       assert!(err<if place.abs()>40.{24.}else{4.},"{place} at {fps}: off by {err}");
       let mut n=0;while !g.part(dt){n+=1;assert!(n<(3.*fps) as usize)}
    }}
 }
 #[test]fn nobody_looks_over_his_shoulder(){
    let mut g=Gaze::default();assert!(!g.meet(face(0.,0.),face(130.,0.),0.02));assert_eq!((g.yaw,g.down),(0.,0.));
    assert!(!g.meet([0.,0.,1.],face(0.,0.),0.02));assert!(!g.meet(face(0.,0.),[0.,0.05,0.],0.02));
 }
}

// The dealer's joints, worked out here instead of by the game: its own arm solver aims a quarter of a metre beside the point
// it is given (measured in the game, 22 Dec 2026), stretches both arms and stops when nobody looks. The game tells where every
// joint is and how it is turned; turns put on top of its animation show in the very next picture. So the arms are solved
// here, to the millimetre. Pure sums, no game calls. All in the table's own axes: u to the dealer's left, v toward him, z up.
include!("solid_rig.rs");
pub type P3=[f32;3];
/// The three axes of a joint, as columns.
pub type M3=[P3;3];
pub const UNIT3:M3=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]];
pub fn add3(a:P3,b:P3)->P3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:P3,b:P3)->P3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn mul3(a:P3,k:f32)->P3{[a[0]*k,a[1]*k,a[2]*k]}
pub fn dot3(a:P3,b:P3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len3(a:P3)->f32{dot3(a,a).sqrt()}
pub fn cross3(a:P3,b:P3)->P3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm3(a:P3)->P3{mul3(a,1./len3(a).max(1e-6))}
/// The part of `a` that stands square on `on` (a unit vector), as a unit vector.
fn square(a:P3,on:P3)->P3{norm3(sub3(a,mul3(on,dot3(a,on))))}
pub fn carry(m:&M3,v:P3)->P3{std::array::from_fn(|r|m[0][r]*v[0]+m[1][r]*v[1]+m[2][r]*v[2])}
/// The other way round: a direction seen from the joint.
pub fn seen(m:&M3,v:P3)->P3{[dot3(m[0],v),dot3(m[1],v),dot3(m[2],v)]}
pub fn both(a:&M3,b:&M3)->M3{std::array::from_fn(|c|carry(a,b[c]))}
/// a turned back, then b: how b is turned inside a.
pub fn within(a:&M3,b:&M3)->M3{std::array::from_fn(|c|seen(a,b[c]))}
pub fn about(axis:usize,deg:f32)->M3{
 let (s,c)=deg.to_radians().sin_cos();
 match axis{0=>[[1.,0.,0.],[0.,c,s],[0.,-s,c]],1=>[[c,0.,-s],[0.,1.,0.],[s,0.,c]],_=>[[c,s,0.],[-s,c,0.],[0.,0.,1.]]}
}
/// The game's turns on top of an animation: about X, then the turned Y, then the turned Z.
pub fn turned(t:P3)->M3{both(&both(&about(0,t[0]),&about(1,t[1])),&about(2,t[2]))}
/// Those three angles for a given turn.
pub fn angles(m:&M3)->P3{
 let y=m[2][0].clamp(-1.,1.).asin();
 [(-m[2][1]).atan2(m[2][2]).to_degrees(),y.to_degrees(),(-m[1][0]).atan2(m[0][0]).to_degrees()]
}
/// How the game states a joint's direction in the world: radians, heading last, `yaw` is the table's own heading.
pub fn stated(r:P3,yaw:f32)->M3{both(&both(&about(2,(r[2]-yaw).to_degrees()),&about(0,r[0].to_degrees())),&about(1,r[1].to_degrees()))}
/// Part of the way from one turn to another, the short way round. `k` 0 to 1.
pub fn part(a:&M3,b:&M3,k:f32)->M3{
 let q=quat(&within(a,b));let w=q[3].clamp(-1.,1.);let h=w.abs().acos();
 if h<1e-4{return both(a,&rot([q[0]*k,q[1]*k,q[2]*k,1.]))}
 let s=(h*k).sin()/h.sin()*w.signum();both(a,&rot([q[0]*s,q[1]*s,q[2]*s,(h*k).cos()]))
}
fn quat(m:&M3)->[f32;4]{
 let (a,b,c)=(m[0][0],m[1][1],m[2][2]);
 let q=if a+b+c>0.{let s=(1.+a+b+c).sqrt()*2.;[(m[1][2]-m[2][1])/s,(m[2][0]-m[0][2])/s,(m[0][1]-m[1][0])/s,s/4.]}
  else if a>b&&a>c{let s=(1.+a-b-c).sqrt()*2.;[s/4.,(m[1][0]+m[0][1])/s,(m[2][0]+m[0][2])/s,(m[1][2]-m[2][1])/s]}
  else if b>c{let s=(1.+b-a-c).sqrt()*2.;[(m[1][0]+m[0][1])/s,s/4.,(m[2][1]+m[1][2])/s,(m[2][0]-m[0][2])/s]}
  else{let s=(1.+c-a-b).sqrt()*2.;[(m[2][0]+m[0][2])/s,(m[2][1]+m[1][2])/s,s/4.,(m[0][1]-m[1][0])/s]};
 let n=(q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt().max(1e-6);[q[0]/n,q[1]/n,q[2]/n,q[3]/n]
}
fn rot(q:[f32;4])->M3{
 let n=(q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt().max(1e-6);let [x,y,z,w]=[q[0]/n,q[1]/n,q[2]/n,q[3]/n];
 [[1.-2.*(y*y+z*z),2.*(x*y+z*w),2.*(x*z-y*w)],[2.*(x*y-z*w),1.-2.*(x*x+z*z),2.*(y*z+x*w)],[2.*(x*z+y*w),2.*(y*z-x*w),1.-2.*(x*x+y*y)]]
}
/// A hand's axes from where its fingers point and how it is rolled. Angles in degrees: `yaw` to the dealer's left of straight
/// ahead, `pitch` upward, `roll` 0 palm down, 90 thumb up, 180 palm up. arm 0 is his left.
pub fn palm(arm:usize,yaw:f32,pitch:f32,roll:f32)->M3{
 let (sy,cy)=yaw.to_radians().sin_cos();let (sp,cp)=pitch.to_radians().sin_cos();
 let f=[sy*cp,-cy*cp,sp];let down=square([0.,0.,-1.],f);
 let side=if arm==0{cross3(f,[0.,0.,1.])}else{cross3([0.,0.,1.],f)};let side=norm3(side);
 let (s,c)=roll.to_radians().sin_cos();let q=add3(mul3(down,c),mul3(side,s));
 // the palm is on the -Z side of the right hand and on the +Z side of the left one
 let z=if arm==0{q}else{mul3(q,-1.)};[f,cross3(z,f),z]
}
/// One arm as it was in the last picture.
#[derive(Clone,Copy,Debug)]
pub struct Limb{pub shoulder:P3,pub collar:M3,pub upper:M3,pub fore:M3,pub hand:M3}
/// How the animation alone turns upper arm, forearm and hand, each in its parent.
#[derive(Clone,Copy,Debug)]
pub struct Bare(pub [M3;3]);
impl Bare{
 /// `put`: the turns that were on top of it in that picture.
 pub fn of(l:&Limb,put:&[P3;3])->Self{
    let bare=|parent:&M3,child:&M3,t:P3|{let q=within(parent,child);let u=turned(t);std::array::from_fn(|c|carry(&q,[u[0][c],u[1][c],u[2][c]]))};
    Bare([bare(&l.collar,&l.upper,put[0]),bare(&l.upper,&l.fore,put[1]),bare(&l.fore,&l.hand,put[2])])
 }
}
/// What an arm does in the next picture.
#[derive(Clone,Copy,Debug)]
pub struct Bent{pub collar:P3,pub turns:[P3;3],pub elbow:P3,pub wrist:P3,pub hand:M3,pub stretch:f32}
/// How far a wrist is bent, in degrees: back (the back of the hand toward the forearm) and to the thumb's side.
pub fn wrist(arm:usize,fore:P3,hand:&M3)->(f32,f32){
 let q=seen(hand,fore);let back=if arm==0{q[2]}else{-q[2]};(back.atan2(q[0].max(1e-3)).to_degrees(),(-q[1]).atan2(q[0].max(1e-3)).to_degrees())
}
/// What a bent wrist costs: nothing as long as it is easy. People lift the hand further than they turn it sideways.
fn strain((back,side):(f32,f32))->f32{
 let over=|x:f32,lo:f32,hi:f32|if x>hi{x-hi}else if x<lo{lo-x}else{0.};
 (over(back,-10.,24.)/20.).powi(2)+(over(side,-12.,7.)/12.).powi(2)
}
/// Where the elbow hangs when the arm turns about the line from shoulder to wrist by `swing` degrees from its usual side: more
/// is further down and in to the body.
fn elbow_side(arm:usize,swing:f32)->P3{
 let m=if arm==0{1.}else{-1.};let a=(44.+swing).to_radians();[0.90*a.cos()*m,0.46,-0.90*a.sin()]
}
/// The elbow itself for such a turn.
pub fn elbow_of(arm:usize,shoulder:P3,(a,b):(f32,f32),at:P3,swing:f32)->P3{
 let d=sub3(at,shoulder);let full=len3(d);let r=full.clamp((a-b).abs()+0.02,(a+b)*0.985);let dir=mul3(d,1./full.max(1e-5));
 let along=(a*a-b*b+r*r)/(2.*r);let high=(a*a-along*along).max(0.).sqrt();
 add3(shoulder,add3(mul3(dir,along),mul3(square(elbow_side(arm,swing),dir),high)))
}
/// The turn of the elbow that leaves the wrist easiest, starting from the last one. `clear`: the lowest an elbow may hang.
pub fn easy_elbow(arm:usize,shoulder:P3,long:(f32,f32),at:P3,hand:&M3,clear:f32,last:f32)->f32{
 easy_elbow_near(arm,shoulder,long,at,hand,clear,last,0.,None,None)
}
/// Prefer a relaxed pole while keeping the same wrist, clearance and motion limits.
/// `over`: how deep the forearm between these two points would lie in what stands before him (the padded edge of the table, the rail);
/// to keep it out of there the elbow may come up as far as his shoulder's height. `soon`: where the wrist will be in a moment; the elbow is on its way up before the forearm gets there.
fn easy_elbow_near(arm:usize,shoulder:P3,long:(f32,f32),at:P3,hand:&M3,clear:f32,last:f32,rest:f32,over:Option<&dyn Fn(P3,P3)->f32>,soon:Option<P3>)->f32{
 const UP:f32= -20.;const HIGH:f32= -62.;let deep=|f:&dyn Fn(P3,P3)->f32,w:f32|f(elbow_of(arm,shoulder,long,at,w),at).max(soon.map_or(0.,|q|f(elbow_of(arm,shoulder,long,q,w),q)));
 let least=if over.is_some_and(|f|deep(f,UP)>0.){HIGH}else{UP};
 let cost=|w:f32|{
    let elbow=elbow_of(arm,shoulder,long,at,w);let low=((clear-elbow[2])/0.05).max(0.);
    strain(wrist(arm,norm3(sub3(at,elbow)),hand))+0.36*((w-rest)/22.).powi(2)+low*low+over.map_or(0.,|f|{let d=deep(f,w)/0.02;d*d})
 };
 let mut w=last;let mut best=cost(w);let mut step=8.;
 while step>0.4{let mut moved=false;for n in [(w+step).min(36.),(w-step).max(least.min(w))]{let c=cost(n);if c<best-1e-6{best=c;w=n;moved=true;break}}if !moved{step*=0.5}}
 w
}
/// A hand that asks too much of its wrist comes round toward the forearm: no further than an easy wrist goes, with a little give.
pub fn eased(arm:usize,fore:P3,hand:&M3)->M3{
 let give=|x:f32,lo:f32,hi:f32|{const SOFT:f32=9.;if x>hi{hi+SOFT*((x-hi)/SOFT).tanh()}else if x<lo{lo-SOFT*((lo-x)/SOFT).tanh()}else{x}};
 let (back,side)=wrist(arm,fore,hand);let (b,s)=(give(back,-14.,22.)-back,give(side,-14.,8.)-side);
 if b==0.&&s==0.{return *hand}
 // about the hand's own cross axis and the one through its palm
 let m=if arm==0{1.}else{-1.};both(hand,&both(&about(1,b*m),&about(2,s)))
}
/// Share of a hand's roll that the forearm takes; the wrist does the rest.
const ROLL:f32=0.55;
/// Upper arm and forearm so that the wrist comes to `wrist`, the elbow to the `pole` side, and the hand's axes are `hand`.
pub fn reach(shoulder:P3,collar:&M3,own:&Bare,(a,b):(f32,f32),wrist:P3,pole:P3,hand:&M3)->Bent{
 // a far reach takes the shoulder along, as it does with anybody
 let joint=sub3(shoulder,mul3(collar[0],0.297*(a+b)));let far=((len3(sub3(wrist,shoulder))/(a+b)-0.80)/0.22).clamp(0.,1.);let far=far*far*(3.-2.*far);
 let to=sub3(wrist,joint);let flat=norm3([to[0],to[1],0.]);let now=norm3([collar[0][0],collar[0][1],0.]);
 let side=(now[0]*flat[1]-now[1]*flat[0]).atan2(now[0]*flat[0]+now[1]*flat[1]).to_degrees();
 let give=about(2,side.clamp(-12.,12.)*far);let old=collar;let collar=&both(&give,collar);let gave=angles(&within(old,collar));
 let shoulder=add3(joint,mul3(collar[0],0.297*(a+b)));
 let d=sub3(wrist,shoulder);let full=len3(d);let r=full.clamp((a-b).abs()+0.02,(a+b)*0.985);let dir=mul3(d,1./full.max(1e-5));
 let along=(a*a-b*b+r*r)/(2.*r);let high=(a*a-along*along).max(0.).sqrt();let p=square(pole,dir);
 let elbow=add3(shoulder,add3(mul3(dir,along),mul3(p,high)));let wrist=add3(shoulder,mul3(dir,r));
 // the elbow bends about the upper arm's own Z, toward its Y
 let x=norm3(sub3(elbow,shoulder));let y=square(mul3(p,-1.),x);let upper=[x,y,cross3(x,y)];
 let fx=norm3(sub3(wrist,elbow));let fy=cross3(upper[2],fx);let bare=[fx,fy,upper[2]];
 let q=quat(&within(&bare,hand));let mut twist=2.*q[0].atan2(q[3]).to_degrees();if twist>180.{twist-=360.}if twist< -180.{twist+=360.}
 let fore=both(&bare,&about(0,twist*ROLL));
 let turns=[angles(&within(&both(collar,&own.0[0]),&upper)),angles(&within(&both(&upper,&own.0[1]),&fore)),angles(&within(&both(&fore,&own.0[2]),hand))];
 Bent{collar:gave,turns,elbow,wrist,hand:*hand,stretch:full/(a+b)}
}
/// His back: four joints from the hips to the chest. How far each leans forward and turns to his left, of the whole.
const JOINTS:[(f32,f32);4]=[(0.012,1.050),(0.007,1.109),(0.014,1.170),(0.027,1.237)];
pub const LEANS:[f32;4]=[0.36,0.24,0.20,0.20];
/// The same as the sums use it: another share only in a test run (`leans it 0.5 0.3 0.1 0.1` in LegendaryTune.txt).
static LEANT:[std::sync::atomic::AtomicU32;4]=[const{std::sync::atomic::AtomicU32::new(0)};4];
pub fn leans()->[f32;4]{let v:[f32;4]=std::array::from_fn(|i|f32::from_bits(LEANT[i].load(std::sync::atomic::Ordering::Relaxed)));if v[0]==0.{LEANS}else{v}}
pub fn lean_by(v:[f32;4]){for i in 0..4{LEANT[i].store(v[i].to_bits(),std::sync::atomic::Ordering::Relaxed)}}
pub const TURNS:[f32;4]=[0.16,0.24,0.30,0.30];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Back{pub at:(f32,f32),pub lean:f32,pub turn:f32,pub side:f32,/** how much lower his back is than a standing dealer's: the guest sits */pub drop:f32}
impl Back{
 fn joint(&self,i:usize)->P3{[self.at.0,self.at.1+JOINTS[i].0,JOINTS[i].1-self.drop]}
 /// About the upright axis to his left, then forward: turned points v- (the guests) toward u+.
 fn bend(&self,i:usize)->M3{
    let (l,t,s)=(self.lean*leans()[i],self.turn*TURNS[i],self.side*leans()[i]);
    // leaning forward takes "up" toward the guests, sideways toward the shoe; a turn to his left takes the guests' side there
    both(&both(&about(2,t),&about(1,s)),&about(0,l))
 }
 /// Where a point of his upper body goes when he leans and turns.
 pub fn carry(&self,mut p:P3)->P3{for i in (0..4).rev(){let j=self.joint(i);p=add3(j,carry(&self.bend(i),sub3(p,j)))}p}
 pub fn before(&self,mut p:P3)->P3{for i in 0..4{let j=self.joint(i);p=add3(j,seen(&self.bend(i),sub3(p,j)))}p}
 /// The turn of his chest as a whole.
 pub fn chest(&self)->M3{let mut m=UNIT3;for i in 0..4{m=both(&m,&self.bend(i))}m}
 /// The least lean (forward, turned, sideways) that brings both wrists into easy reach, where they are and where they will be in
 /// a moment: he bends down before his hands go out, and comes up again only when they are on their way back.
 /// `shoulders` as they are without any.
 pub fn wanted(at:(f32,f32),drop:f32,shoulders:[P3;2],wrists:[[P3;2];2],arm:f32,rest:P3,last:P3,deep:f32)->P3{
    let cost=|q:P3|{
       let b=Back{at,lean:q[0],turn:q[1],side:q[2],drop};let mut e=0.0075*(q[0]-rest[0]).powi(2)+0.0030*(q[1]-rest[1]).powi(2)+0.0060*(q[2]-rest[2]).powi(2);
       for a in 0..2{let s=b.carry(shoulders[a]);for w in &wrists{let r=len3(sub3(w[a],s))/arm;let far=((r-0.80)/0.22).clamp(0.,1.);let r=r-0.085*far*far*(3.-2.*far);let over=(r-0.925).max(0.);e+=over*over*2600.;if r>0.970{e+=(r-0.970)*260.}}}
       e
    };
    let mut q=last;let mut best=cost(q);let mut step=6.;
    while step>0.15{
       let mut moved=false;
       for d in [[1.,0.,0.],[-1.,0.,0.],[0.,1.,0.],[0.,-1.,0.],[0.,0.,1.],[0.,0.,-1.],[1.,1.,0.],[1.,-1.,0.],[-1.,1.,0.],[-1.,-1.,0.],[1.,0.,1.],[1.,0.,-1.],[-1.,0.,1.],[-1.,0.,-1.],[0.,1.,1.],[0.,1.,-1.],[0.,-1.,1.],[0.,-1.,-1.]]{
          let n=[(q[0]+d[0]*step).clamp(-2.,deep),(q[1]+d[1]*step).clamp(-38.,38.),(q[2]+d[2]*step).clamp(-17.,17.)];let c=cost(n);
          if c<best-1e-6{best=c;q=n;moved=true}
       }
       if !moved{step*=0.5}
    }
    q
 }
}
/// Curl of index, middle, ring and little finger (knuckle, middle and last joint, degrees from straight), the thumb's root
/// turns and its two joints, and which finger ends meet at the hand's working point (index, middle, thumb).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hold{pub curl:[[f32;3];4],pub thumb:[f32;5],pub tip:[f32;3]}
include!("solid_holds.rs");
/// From the last joint of a finger to the end of its pad.
const PAD:[f32;5]=[0.027,0.0220,0.0230,0.0235,0.0205];
/// The bones inside the palm: how they lie, and how much further ring and little finger's come round when the hand closes.
const PALM:[f32;4]=[2.4,3.0,8.2,3.6];const CUP:[f32;4]=[0.,1.,5.,9.];
/// From the middle to the last joint, as measured on the dealer at the table; 0: not measured yet.
/// Every table that plays has its own dealer, and each his own fingers (ten stages since 30 Dec 2026: one measure for all of them put
/// a woman's fingers on the men).
static LAST:[[std::sync::atomic::AtomicU32;5];MEASURES]=[const{[const{std::sync::atomic::AtomicU32::new(0)};5]};MEASURES];
#[cfg(not(test))]const MEASURES:usize=STAGES;
#[cfg(not(test))]fn measure_no()->usize{stage_no()}
#[cfg(test)]const MEASURES:usize=1;
#[cfg(test)]fn measure_no()->usize{0}
pub fn measured(k:usize,long:f32){if (0.012..0.045).contains(&long){LAST[measure_no()][k].store(long.to_bits(),std::sync::atomic::Ordering::Relaxed)}}
fn last_bone(k:usize)->f32{let q=f32::from_bits(LAST[measure_no()][k].load(std::sync::atomic::Ordering::Relaxed));if q>0.{q}else{DIGITS[k][3].0[0]}}
/// How each of a hand's joints is turned in its parent for a hold, thumb first. arm 0 is his left.
pub fn digits(arm:usize,h:&Hold)->[[M3;4];5]{
 let m=if arm==0{-1.}else{1.};
 std::array::from_fn(|k|std::array::from_fn(|i|{
    let t=DIGITS[k][i].1;let own=turned([t[0]*m,t[1]*m,if k==0{t[2]}else{0.}]);
    if k==0{match i{0=>both(&own,&turned([h.thumb[0]*m,h.thumb[1]*m,h.thumb[2]])),3=>UNIT3,_=>both(&own,&about(2,-h.thumb[2+i]))}}
    else{let c=&h.curl[k-1];both(&own,&about(2,-if i==0{PALM[k-1]+CUP[k-1]*((c[0]+c[1])/150.).clamp(0.,1.)}else{c[i-1]}))}
 }))
}
/// The joints and ends of a hand's fingers in its own axes; `size` 1 for the measured figure. The thumb's fourth point is the
/// middle of its last bone.
pub fn hand_points(arm:usize,d:&[[M3;4];5],size:f32)->[[P3;5];5]{
 let m=if arm==0{-1.}else{1.};
 std::array::from_fn(|k|{
    let mut at=[0.;3];let mut ax=UNIT3;let mut out=[[0.;3];5];
    for i in 0..4{
       if k==0&&i==3{out[3]=add3(at,mul3(ax[0],PAD[0]*0.5*size));break}
       let o=if i==3{[last_bone(k),0.,0.]}else{DIGITS[k][i].0};at=add3(at,carry(&ax,mul3([o[0],o[1],o[2]*m],size)));ax=both(&ax,&d[k][i]);out[i]=at
    }
    out[4]=add3(at,mul3(ax[0],PAD[k]*size));out
 })
}
/// The working point of a hold, seen from the wrist.
pub fn tip_of(p:&[[P3;5];5],w:[f32;3])->P3{
 let s=(w[0]+w[1]+w[2]).max(1e-3);std::array::from_fn(|c|(p[1][4][c]*w[0]+p[2][4][c]*w[1]+p[0][4][c]*w[2])/s)
}

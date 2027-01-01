const N:usize=8;
const FLOOR:f32=7.03;
const ROOT:f32=FLOOR+1.045;
const C:f32=0.93969262;
const S:f32=0.34202015;
const CHEER:u64=0x739EC644; // stock stand@cheer, both sexes
const HAND:u64=0x872E; // SKEL_L_HAND
const LABEL:[&[u8];N]=[b"west service",b"east service",b"manager",b"security",b"A1",b"A2",b"B1",b"B2"];
// Confirmed against the archived stock name index. No added models.
const CAST:[u64;N]=[
 0xac97adedd3e53f90, // s_f_x_aa_barstaffformal_00
 0x45670cea19fc6eff, // s_f_x_aa_barstaffevents_00
 0x37e46824de0001a9, // a_m_m_aa_corporate_formal_mixed_high_00
 0x338c29cb996d7d58, // s_m_x_aa_privatesecurityhighend_00
 0x2f494440329fbce4, // a_f_x_aa_localrefined_nightlife_mixed_high_00
 0x7059b405e39238c3, // a_m_m_aa_bigshot_nightlife_mixed_high_00
 0x99639db7e96597f0, // a_f_x_aa_daywearcountryclubelegant_mixed_mixed_high_00
 0xc0234446bb032630, // a_m_x_aa_daywearcountryclubelegant_mixed_mixed_high_00
];
// the house's own trays (STAFF-109: full, half full), then two of the game's
const DRINKS:[u64;4]=[0xcfe3dbcd80bdaf0b,0x2e3c46053446e348,0x708b43dce422e37f,0xf6e956866e7462ad];
type V=[f32;3];
fn sane(p:V)->bool{p.iter().all(|x|x.is_finite()&&x.abs()<50000.)}
fn elapsed(t:u32,then:u32)->u32{t.wrapping_sub(then)}
fn sq(f:f32)->f32{f*f}
#[derive(Debug,Copy,Clone,Default,PartialEq)]
struct P(f32,f32);
impl core::ops::Sub for P{type Output=P; fn sub(self,v:P)->Self{P(self.0-v.0,self.1-v.1)}}
impl core::ops::Add for P{type Output=P; fn add(self,v:P)->Self{P(self.0+v.0,self.1+v.1)}}
impl core::ops::Mul<f32> for P{type Output=P; fn mul(self,n:f32)->Self{P(self.0*n,self.1*n)}}
impl P{
 fn w(self,z:f32)->V{[-116.05+C*self.0-S*self.1,3119.125-S*self.0-C*self.1,z]}
 fn site(v:V)->P{let (x,y)=(v[0]+116.05,v[1]-3119.125);P(C*x-S*y,-S*x-C*y)}
 fn dot(self,v:P)->f32{self.0*v.0+self.1*v.1}
 fn len2(self)->f32{self.dot(self)}
 fn len(self)->f32{
    use core::arch::x86_64::{_mm_cvtss_f32,_mm_sqrt_ss,_mm_set_ss};
    unsafe{_mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(self.len2())))}
 }
 fn unit(self)->P{self*(1./self.len().max(0.0001))}
 fn perp(self)->P{P(-self.1,self.0)}
 fn yaw(self)->f32{
    // atan2(-worldDX,worldDY). Max error 0.004 radians for a nonzero vector.
    use core::f32::consts::{FRAC_PI_2,FRAC_PI_4,PI};
    let x=-S*self.0-C*self.1; let y=-C*self.0+S*self.1;
    let t=x.abs().min(y.abs())/x.abs().max(y.abs()).max(0.000001);
    let mut a=t*(FRAC_PI_4+0.273*(1.-t));
    if y.abs()>x.abs(){a=FRAC_PI_2-a}
    if x<0.{a=PI-a}
    if y<0.{-a}else{a}
 }
}
fn lane(i:usize)->&'static[P] { match i {0=>WEST,1=>EAST,2=>MANAGER,3=>GUARD,_=>STROLL} }
fn next(i:usize,j:usize)->usize{(j+1)%lane(i).len()}
fn segment2(a:P,b:P,q:P)->f32 {
 let d=b-a;let t=((q-a).dot(d)/d.len2().max(1e-6)).clamp(0.,1.);
 (q-(a+d*t)).len2()
}
fn inside(p:P)->bool{
 // Preserve gallery and return lanes in the connector. Don't cut the corner at the portal.
 (8.4..=105.).contains(&p.0)&&if p.0<46.5{(13.25..=14.75).contains(&p.1)}else{(9.1..=18.52).contains(&p.1)}
}
fn clear(a:P,b:P)->bool {
 if !inside(b){return false}
 if a.0.min(b.0)<46.5&&a.0.max(b.0)>=46.5{
    let d=a.1+(46.5-a.0)*(b.1-a.1)/(b.0-a.0);
    if !(13.25..=14.75).contains(&d){return false}
 }
 // Obstacles are sorted by X. Search only the strip that this segment traverses.
 let lo=a.0.min(b.0)-2.80;let hi=a.0.max(b.0)+2.80;
 for &(q,r) in &AVOID[AVOID.partition_point(|(p,_)|p.0<lo)..] {
    if q.0>hi{break}
    if segment2(a,b,q)<sq(r){return false}
 }
 true
}
fn crowd_free(a:P,b:P,x:P,r:f32)->bool{
 // Allow separating from a close neighbour. A heading into an existing overlap is never issued.
 let before=(a-x).len2();
 if before<sq(r){(x-a).dot(b-a)<0.}else{segment2(a,b,x)>=sq(r)}
}
#[derive(Clone,Copy,PartialEq,Debug,Default)]
enum Step{#[default] Free,Loading,Settle,Walking,Retiring}
#[derive(Clone,Copy,Default)]
struct Walker{
 id:Id,tray:Id,traykey:u64,stage:Step,since:u32,retry:u32,attempt:usize,
 pos:P,mark:usize,goal:Option<P>,trail:[P;10],last_cmd:u32,moving_since:u32,progress:P,
 pose_since:Option<u32>,watch:Option<(usize,u32)>,reacting:bool,heard:bool,
 pause:Option<(u32,u32)>,last_gap:Option<u32>,done_attach:bool,
}
impl Walker{
 fn visible(self)->bool{self.stage==Step::Walking}
 fn free(&mut self,now:u32){*self=Self{since:now,retry:1500,attempt:self.attempt.wrapping_add(1),..Self::default()}}
 fn change(&mut self,v:Step,t:u32){self.stage=v;self.since=t}
 fn set_pair(&mut self,j:usize,pos:P){self.pos=pos;self.progress=pos;self.mark=j;self.trail.fill(pos)}
}
#[derive(Clone,Copy,Default)]
struct Scene{cast:[Walker;N],cursor:usize,last_win:Option<u32>}
impl Scene{
 fn empty(&self)->bool{self.cast.iter().all(|w|w.stage==Step::Free)}
 fn wanted(&self,i:usize,c:&Config,p:P,z:f32)->bool{
    c.enabled==1&&(if i<4{c.staff}else{c.guests})==1&&
    p.0>=-5.&&p.0<=122.&&p.1>=-19.&&p.1<=39.&&(z-ROOT).abs()<2.35
 }
 fn place(&self,i:usize,s:&mut Walker,player:P,min:f32,max:f32,mut guard:impl FnMut(P)->bool)->bool{
    // Pairs start on the same segment and remain in sight of each other even in the narrow gallery.
    if i>=4 && i%2==1{
        let a=self.cast[i-1];
        if a.stage!=Step::Settle {return false}
        let point=a.pos-(lane(i)[a.mark]-a.pos).unit()*1.20;
        if (point-player).len2()>=sq(min)&&(point-player).len2()<=sq(max)&&clear(point,a.pos)&&guard(point){
            s.set_pair(a.mark,point);return true
        }
        return false
    }
    let route=lane(i);let seed= [1,9,5,7,2,0,21,0][i];
    // Rotate the sampled sectors between visits, testing one camera candidate per turn.
    let mut best=None;let mut bestscore=f32::INFINITY;
    for shift in 0..route.len(){
        let j=(seed+shift+s.attempt%route.len())%route.len();let a=route[j];
        let k=next(i,j);let v=route[k]-a;
        if i>=4 && v.len()<2.55{continue}
        let dist=(player-a).dot(v.unit()).clamp(if i>=4{1.4}else{0.},(v.len()-0.6).max(if i>=4{1.4}else{0.}));
        let projected=a+v.unit()*dist;
        let pt=if (projected-player).len2()<sq(min+1.)&&v.len()>20. {
            let dir=if (shift+s.attempt)%2==0{1.}else{-1.};
            a+v.unit()*(dist+dir*(min+2.)).clamp(1.4,v.len()-0.6)
        }else{projected};
        let range=(pt-player).len2();
        if range<sq(min)||range>sq(max)||self.cast.iter().any(|w|w.stage!=Step::Free&&(w.pos-pt).len2()<sq(2.9)){continue}
        let score=range+shift as f32*130.;
        if score<bestscore{bestscore=score;best=Some((k,pt))}
    }
    if let Some((k,a))=best{if guard(a){s.set_pair(k,a);return true}}
    s.attempt=s.attempt.wrapping_add(1);false
 }
 fn hear(&mut self,pod:usize,now:u32)->Option<usize>{
    let at=*PODS.get(pod)?;
    if self.last_win.is_some_and(|t|elapsed(now,t)<6200){return None}
    let mut winner=None;
    let mut nearest=sq(22.);
    for i in [4,6]{
        let (a,b)=(self.cast[i],self.cast[i+1]);
        if !a.visible()||!b.visible()||(a.pos-b.pos).len2()>sq(3.4)||a.pos.0.min(b.pos.0)<46.{continue}
        let d=(a.pos-at).len2().max((b.pos-at).len2());
        if d<nearest{winner=Some(i);nearest=d}
    }
    let i=winner?; self.last_win=Some(now);
    for j in [i,i+1]{self.cast[j].watch=Some((pod,now));self.cast[j].heard=false;}
    Some(i)
 }
 fn passage(&self,i:usize,a:P,b:P,player:P)->bool{
    if !clear(a,b)||!crowd_free(a,b,player,if i<2{1.06}else{0.88}){return false}
    self.cast.iter().enumerate().all(|(j,w)|{
        i==j||!w.visible()||crowd_free(a,b,w.pos,if i<2||j<2{0.94}else{0.76})
    })
 }
 fn steer(&self,i:usize,a:P,target:P,player:P,mut vacant:impl FnMut(P)->bool)->Option<P>{
    let delta=target-a;let v=delta.unit();let length=delta.len();
    // The two walking directions naturally choose opposite sides in a head-on meeting.
    // Probe only statically valid segments, up to two foreign occupancy queries per visit.
    let mut probes=0;
    for &(advance,offset) in &[(2.25,0.),(1.,0.96),(1.,-0.96),(0.21,1.),(0.21,-1.),(0.82,0.)]{
        let b=a+v*length.min(advance)+v.perp()*offset;
        if !self.passage(i,a,b,player){continue}
        // Check one current host pedestrian near the first metre. Recheck on the next turn.
        let probe=a+(b-a).unit()*0.97;
        if vacant(probe){return Some(b)}
        probes+=1;if probes==2{break}
    }
    None
 }
}
// Part B publishes a bounded compact payload. Match coordinates to the checked layout
// to reject accidental messages from another generation of the floor.
fn pod_from(data:&[u8])->Option<usize>{
 let mut text=data.strip_prefix(b"{\"pod\":")?.strip_suffix(b"}")?;
 let mut field=|key:&[u8]|{
    let i=text.windows(key.len()).position(|w|w==key)?;
    let x=decimal(&text[..i])?;
    text=&text[i+key.len()..];
    Some(x)
 };
 let n=field(b",\"x\":")?;let x=field(b",\"d\":")?;let d=decimal(text)?;
 let pod=n as usize;
 if pod as f32!=n || (P(x,d)-*PODS.get(pod)?).len2()>sq(0.15){None}else{Some(pod)}
}

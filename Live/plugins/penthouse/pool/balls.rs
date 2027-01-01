//! The balls on the table: how they slide, roll, spin, meet each other and the cushions, and fall. Metres, seconds, on the table's
//! own axes: u along its length, v to the left of it, z up; the middle of the cloth is 0,0. No clock and no game in here.
pub type V2=[f64;2];
pub const COUNT:usize=16;
/// Gravity, and what cloth, balls and cushions do. Cloth: worsted wool on a good table; balls: phenolic resin.
const G:f64=9.81;const SLIDE:f64=0.20;const ROLL:f64=0.0105;/** a turning ball loses so many radians a second, every second */const TWIST:f64=11.0;
const BOUNCE:f64=0.95;const BAND_GRIP:f64=0.14;
/// One small step. Meetings within it are found to the moment, not to the step.
pub const STEP:f64=1.0/480.0;
const STILL:f64=0.0025;

/// The table as it was measured. Everything else follows from these.
#[derive(Clone,Copy,Debug)]
pub struct Measure{/** middle to the noses of the short cushions */pub half_long:f64,/** middle to the noses of the long ones */pub half_wide:f64,pub ball:f64,
    /** open width of the corner and the side pockets between the noses */pub corner:f64,pub side:f64,
    /** the holes: how far behind the middle of the mouth, and how wide (radius) */pub corner_back:f64,pub corner_hole:f64,pub side_back:f64,pub side_hole:f64}
#[derive(Clone,Copy,Debug)]pub struct Band{pub a:V2,pub b:V2,/** into the table */pub n:V2,/** a pocket's cheek, not a cushion */pub cheek:bool}
#[derive(Clone,Copy,Debug)]pub struct Hole{pub at:V2,pub r:f64,/** the middle of its mouth */pub mouth:V2}
#[derive(Clone,Debug)]pub struct Table{pub m:Measure,pub bands:Vec<Band>,pub tips:Vec<V2>,pub holes:[Hole;6]}
pub fn sub(a:V2,b:V2)->V2{[a[0]-b[0],a[1]-b[1]]}
pub fn add(a:V2,b:V2)->V2{[a[0]+b[0],a[1]+b[1]]}
pub fn mul(a:V2,k:f64)->V2{[a[0]*k,a[1]*k]}
pub fn dot(a:V2,b:V2)->f64{a[0]*b[0]+a[1]*b[1]}
pub fn len(a:V2)->f64{a[0].hypot(a[1])}
pub fn unit(a:V2)->V2{let l=len(a).max(1e-12);mul(a,1.0/l)}
fn turn(a:V2,deg:f64)->V2{let (s,c)=deg.to_radians().sin_cos();[a[0]*c-a[1]*s,a[0]*s+a[1]*c]}
impl Table{
    pub fn new(m:Measure)->Table{
        let (l,w)=(m.half_long,m.half_wide);let e=m.corner/2f64.sqrt();let s=m.side/2.0;let mut bands=vec![];let mut tips=vec![];
        let mut band=|a:V2,b:V2,n:V2,cheek|{bands.push(Band{a,b,n,cheek})};
        // the six cushions
        for y in [-1.0,1.0]{for x in [-1.0,1.0]{band([x*s,y*w],[x*(l-e),y*w],[0.0,-y],false)}}
        for x in [-1.0,1.0]{band([x*l,-(w-e)],[x*l,w-e],[-x,0.0],false)}
        // the cheeks of the pockets: 142 degrees to the cushion at the corners, 104 at the sides
        let depth=0.075;
        for y in [-1.0f64,1.0]{for x in [-1.0f64,1.0]{
            for (from,along,q) in [([x*(l-e),y*w],[x,0.0],x*y),([x*l,y*(w-e)],[0.0,y],-x*y)]{let d=turn(along,38.0*q);let n=turn(d,-90.0*q);band(from,add(from,mul(d,depth)),n,true);tips.push(from)}
            let from=[x*s,y*w];let d=turn([-x,0.0],-76.0*x*y);let n=turn(d,90.0*x*y);band(from,add(from,mul(d,depth)),n,true);tips.push(from)}}
        let q=m.corner/(2.0*2f64.sqrt());let k=m.corner_back/2f64.sqrt();
        let hole=|i:usize|{let y=if i<3{-1.0}else{1.0};let x=[-1.0,0.0,1.0][i%3];if x==0.0{Hole{at:[0.0,y*(w+m.side_back)],r:m.side_hole,mouth:[0.0,y*w]}}else{Hole{at:[x*(l-q+k),y*(w-q+k)],r:m.corner_hole,mouth:[x*(l-q),y*(w-q)]}}};
        Table{m,bands,tips,holes:std::array::from_fn(hole)}
    }
    /// Is a ball's middle on the cloth, clear of all cushions?
    pub fn inside(&self,p:V2)->bool{p[0].abs()<self.m.half_long-self.m.ball&&p[1].abs()<self.m.half_wide-self.m.ball}
}
#[derive(Clone,Copy,PartialEq,Debug)]pub enum On{Table,/** falling into this hole since so many seconds */Falls(u8,f64),/** gone into this hole */Down(u8),/** not in play */Off}
#[derive(Clone,Copy,Debug)]pub struct Ball{pub p:V2,pub v:V2,/** turning about u, v and z */pub w:[f64;3],pub on:On,/** the ball's own attitude, for its picture */pub face:[[f64;3];3]}
impl Ball{pub fn at(p:V2)->Ball{Ball{p,v:[0.0;2],w:[0.0;3],on:On::Table,face:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}} pub fn off()->Ball{Ball{on:On::Off,..Ball::at([9.0,9.0])}}
    pub fn moves(&self)->bool{self.on==On::Table&&(self.v!=[0.0;2]||self.w!=[0.0;3])}}
/// What happened: for the rules and for the ears. `hard`: speed of the meeting in metres a second.
#[derive(Clone,Copy,PartialEq,Debug)]pub enum Event{Meet{a:u8,b:u8,hard:f64,at:V2},Band{ball:u8,hard:f64,at:V2,cheek:bool},Fell{ball:u8,hole:u8,hard:f64}}
#[derive(Clone,Debug)]pub struct Balls{pub b:[Ball;COUNT]}
impl Balls{
    pub fn still(&self)->bool{self.b.iter().all(|b|!b.moves()&&!matches!(b.on,On::Falls(..)))}
    /// The cue meets the cue ball. `dir`: unit; `speed`: the ball's; `side`, `high`: where the tip meets it, in radii (right and up are +).
    pub fn strike(&mut self,dir:V2,speed:f64,side:f64,high:f64,r:f64){
        let b=&mut self.b[0];b.v=mul(dir,speed);let k=2.5*speed/r;
        // rolling forward turns about the axis to the left of the way
        b.w=[-dir[1]*k*high,dir[0]*k*high,k*side];
    }
    /// One step of STEP seconds.
    pub fn step(&mut self,t:&Table,mut hear:impl FnMut(Event)){
        let r=t.m.ball;
        for b in self.b.iter_mut(){match b.on{
            On::Table=>if b.moves(){rub(b,r)},
            On::Falls(h,s)=>{let hole=&t.holes[h as usize];let s=s+STEP;b.p=add(b.p,mul(b.v,STEP));
                // it knocks against the hole's wall and stays within
                let d=sub(b.p,hole.at);let room=(hole.r-r*0.72).max(0.004);if len(d)>room{let n=unit(d);b.p=add(hole.at,mul(n,room));let vn=dot(b.v,n);if vn>0.0{b.v=mul(sub(b.v,mul(n,1.45*vn)),0.8)}}
                b.on=if s>0.34{b.v=[0.0;2];b.w=[0.0;3];On::Down(h)}else{On::Falls(h,s)};tumble(b)}
            _=>{}}}
        let mut left=STEP;
        for _ in 0..64{
            // the first meeting within what is left of the step
            let mut first=(left,0u8,0usize,0usize);
            for i in 0..COUNT{let a=&self.b[i];if a.on!=On::Table{continue}
                for j in i+1..COUNT{let b=&self.b[j];if b.on!=On::Table{continue}if a.v==[0.0;2]&&b.v==[0.0;2]{continue}
                    let d=sub(b.p,a.p);if d[0].abs()>0.10||d[1].abs()>0.10{continue}
                    let w=sub(b.v,a.v);let near=dot(d,w);if near>=0.0{continue}
                    let c=dot(d,d)-4.0*r*r;if c<=0.0{if first.0>0.0{first=(0.0,1,i,j)}continue}
                    let q=dot(w,w);let k=near*near-q*c;if k<0.0{continue}let s=(-near-k.sqrt())/q;if s<first.0{first=(s.max(0.0),1,i,j)}}
                if a.v==[0.0;2]{continue}
                if a.p[0].abs()<t.m.half_long-0.06&&a.p[1].abs()<t.m.half_wide-0.06{continue}
                for (k,e) in t.bands.iter().enumerate(){let vn=dot(a.v,e.n);if vn>=0.0{continue}let d=dot(sub(a.p,e.a),e.n)-r;if d< -r{continue}let s=if d<=0.0{0.0}else{d/-vn};if s>=first.0{continue}
                    let at=add(a.p,mul(a.v,s));let along=sub(e.b,e.a);let f=dot(sub(at,e.a),along)/dot(along,along);if (0.0..=1.0).contains(&f){first=(s,2,i,k)}}
                for (k,&q) in t.tips.iter().enumerate(){let d=sub(a.p,q);let near=dot(d,a.v);if near>=0.0{continue}let c=dot(d,d)-r*r;let s=if c<=0.0{0.0}else{let g=dot(a.v,a.v);let z=near*near-g*c;if z<0.0{continue}(-near-z.sqrt())/g};if s<first.0{first=(s,3,i,k)}}
            }
            let (s,what,i,j)=first;
            for b in self.b.iter_mut(){if b.on==On::Table{b.p=add(b.p,mul(b.v,s))}}
            left-=s;
            match what{0=>break,1=>self.meet(i,j,r,&mut hear),
                2=>{let e=t.bands[j];rebound(&mut self.b[i],e.n,r,i,e.cheek,&mut hear)}
                _=>{let n=unit(sub(self.b[i].p,t.tips[j]));rebound(&mut self.b[i],n,r,i,true,&mut hear)}}
            if left<=0.0{break}
        }
        // where several meet at once a hair of one may be left inside another: apart again
        for i in 0..COUNT{if self.b[i].on!=On::Table{continue}for j in i+1..COUNT{if self.b[j].on!=On::Table{continue}let d=sub(self.b[j].p,self.b[i].p);if d[0].abs()>0.06||d[1].abs()>0.06{continue}
            let gap=2.0*r-len(d);if gap>1e-7{let m=mul(unit(d),(gap+1e-7)*0.5);self.b[i].p=sub(self.b[i].p,m);self.b[j].p=add(self.b[j].p,m)}}}
        for i in 0..COUNT{let b=&mut self.b[i];if b.on!=On::Table{continue}
            if b.v!=[0.0;2]||b.w!=[0.0;3]{tumble(b)}
            for (h,hole) in t.holes.iter().enumerate(){let d=sub(b.p,hole.at);if dot(d,d)<hole.r*hole.r{let hard=len(b.v);b.on=On::Falls(h as u8,0.0);b.v=mul(b.v,if hard>1.4{1.4/hard}else{1.0});hear(Event::Fell{ball:i as u8,hole:h as u8,hard});break}}
            // nothing ever leaves the table by itself
            let b=&mut self.b[i];if b.p[0].abs()>t.m.half_long+0.2||b.p[1].abs()>t.m.half_wide+0.2||!b.p[0].is_finite()||!b.p[1].is_finite(){*b=Ball::at([0.0,0.0])}
        }
    }
    fn meet(&mut self,i:usize,j:usize,r:f64,hear:&mut impl FnMut(Event)){
        let (mut a,mut b)=(self.b[i],self.b[j]);let n=unit(sub(b.p,a.p));let vn=dot(sub(a.v,b.v),n);if vn<=0.0{return}
        let k=(1.0+BOUNCE)*0.5*vn;
        // the skins rub: across the line of centres in the plane, and up and down
        let t=[-n[1],n[0]];let slip_t=dot(sub(a.v,b.v),t)+r*(a.w[2]+b.w[2]);
        let up=|w:&[f64;3]|w[0]*n[1]-w[1]*n[0];let slip_z=r*(up(&a.w)+up(&b.w));
        let s=slip_t.hypot(slip_z);
        if s>1e-9{let grip=0.01+0.108*(-1.088*s).exp();let f=(grip*k).min(s/7.0);let (ft,fz)=(f*slip_t/s,f*slip_z/s);
            a.v=sub(a.v,mul(t,ft));b.v=add(b.v,mul(t,ft));let q=2.5/r;a.w[2]-=q*ft;b.w[2]-=q*ft;
            for w in [&mut a.w,&mut b.w]{w[0]-=q*fz*n[1];w[1]+=q*fz*n[0]}}
        a.v=sub(a.v,mul(n,k));b.v=add(b.v,mul(n,k));
        // a hair of air between them, so that they are not found again at once
        let gap=2.0*r-len(sub(b.p,a.p));if gap>-1e-9{let m=mul(n,(gap+1e-7)*0.5);a.p=sub(a.p,m);b.p=add(b.p,m)}
        hear(Event::Meet{a:i as u8,b:j as u8,hard:vn,at:mul(add(a.p,b.p),0.5)});self.b[i]=a;self.b[j]=b;
    }
}
/// Against a cushion (`n` points back into the table).
fn rebound(b:&mut Ball,n:V2,r:f64,i:usize,cheek:bool,hear:&mut impl FnMut(Event)){
    let vn=-dot(b.v,n);if vn<=0.0{return}
    let e=if cheek{0.60}else{(0.93-0.022*vn).max(0.66)};let k=(1.0+e)*vn;let t=[-n[1],n[0]];
    let slip=dot(b.v,t)-r*b.w[2];let f=slip.signum()*(BAND_GRIP*k).min(slip.abs()/3.5);
    b.v=add(b.v,mul(n,k));b.v=sub(b.v,mul(t,f));b.w[2]+=2.5*f/r;
    // the nose sits above the middle of the ball: most of its roll towards the cushion is turned round
    let roll=b.w[0]*t[0]+b.w[1]*t[1];b.w[0]-=1.34*roll*t[0];b.w[1]-=1.34*roll*t[1];
    b.p=add(b.p,mul(n,1e-7));
    hear(Event::Band{ball:i as u8,hard:vn,at:sub(b.p,mul(n,r)),cheek});
}
/// The cloth for one step.
fn rub(b:&mut Ball,r:f64){
    let c=[b.v[0]-r*b.w[1],b.v[1]+r*b.w[0]];let s=len(c);let most=3.5*SLIDE*G*STEP;
    if s>most{let d=mul(c,-SLIDE*G*STEP/s);b.v=add(b.v,d);b.w[0]+=2.5*d[1]/r;b.w[1]-=2.5*d[0]/r}
    else{
        // it takes hold: from now on it rolls
        if s>0.0{let d=mul(c,-1.0/3.5);b.v=add(b.v,d)}
        let v=len(b.v);let less=ROLL*G*STEP;if v<=less.max(STILL){b.v=[0.0;2]}else{b.v=mul(b.v,1.0-less/v)}
        b.w[0]=-b.v[1]/r;b.w[1]=b.v[0]/r;
    }
    let z=TWIST*STEP;b.w[2]=if b.w[2].abs()<=z{0.0}else{b.w[2]-z*b.w[2].signum()};
}
/// Turns its picture along.
fn tumble(b:&mut Ball){
    let a=(b.w[0]*b.w[0]+b.w[1]*b.w[1]+b.w[2]*b.w[2]).sqrt();if a<1e-6{return}
    let (s,c)=(a*STEP).sin_cos();let k=[b.w[0]/a,b.w[1]/a,b.w[2]/a];
    for col in b.face.iter_mut(){let p=*col;let d=k[0]*p[0]+k[1]*p[1]+k[2]*p[2];let x=[k[1]*p[2]-k[2]*p[1],k[2]*p[0]-k[0]*p[2],k[0]*p[1]-k[1]*p[0]];for i in 0..3{col[i]=p[i]*c+x[i]*s+k[i]*d*(1.0-c)}}
}
/// A small own chance, so that every break is a little different and a test can repeat it.
#[derive(Clone,Copy,Debug)]pub struct Chance(pub u64);
impl Chance{pub fn next(&mut self)->u64{self.0=self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);z=(z^(z>>27)).wrapping_mul(0x94D0_49BB_1331_11EB);z^(z>>31)}
    pub fn part(&mut self)->f64{(self.next()>>11) as f64/(1u64<<53) as f64} /** a value about 0 as chance has it, most within 1 */pub fn bell(&mut self)->f64{(0..6).map(|_|self.part()).sum::<f64>()*1.414-4.243}}
/// The fifteen in their triangle with the point on the foot spot (u<0 end is the head), the eight in the middle, one of each kind at the back
/// corners; the cue ball on the head string.
pub fn rack(t:&Table,c:&mut Chance)->Balls{
    let r=t.m.ball;let foot=t.m.half_long*0.5;let mut b=[Ball::off();COUNT];
    let mut rest:Vec<u8>=(1..=15).filter(|&n|n!=8&&n!=1).collect();for i in (1..rest.len()).rev(){let j=(c.next()%(i as u64+1)) as usize;rest.swap(i,j)}
    let mut place=[0u8;15];place[0]=1;place[4]=8;
    let solid=rest.iter().position(|&n|n<8).unwrap();let s=rest.remove(solid);let stripe=rest.iter().position(|&n|n>8).unwrap();let q=rest.remove(stripe);
    let (x,y)=if c.next()&1==0{(s,q)}else{(q,s)};place[10]=x;place[14]=y;
    for k in 1..15{if place[k]==0{place[k]=rest.pop().unwrap()}}
    let mut k=0;for row in 0..5{for i in 0..=row{let gap=2.0*r+0.00016;let mut stir=||0.0001*(c.part()-0.5);
        b[place[k] as usize]=Ball::at([foot+row as f64*gap*0.866_025_4+stir(),(i as f64-row as f64*0.5)*gap+stir()]);k+=1}}
    // every ball lies its own way
    for q in b.iter_mut().skip(1){for _ in 0..3{q.w=[c.bell()*3.0,c.bell()*3.0,c.bell()*3.0];for _ in 0..200{tumble(q)}}q.w=[0.0;3]}
    b[0]=Ball::at([-foot,0.0]);Balls{b}
}

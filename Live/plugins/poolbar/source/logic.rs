#[repr(C)]
#[derive(Default,Clone,Copy,Debug,PartialEq,Eq)]
struct Id(u64,u64);
impl Id {
    fn valid(self)->bool{self!=NONE}
    fn args(self)->[u64;2]{[self.0,self.1]}
}
const NONE:Id=Id(0,0);
#[derive(Clone,Copy,Default,PartialEq,Debug)]
enum Phase { #[default] Free, Loading, Created, Placing, Hidden, Visible, Leaving, Deleting }
#[derive(Clone,Copy,Default)]
struct Slot{
    id:Id, aim:Aim, phase:Phase, since:u32, stable:Option<u32>, retry:u32, attempt:usize, anchored:bool,
}
fn elapsed(now:u32,start:u32)->u32{now.wrapping_sub(start)}
impl Slot{
    fn set(&mut self,phase:Phase,now:u32){self.phase=phase;self.since=now;self.stable=None}
    fn release(&mut self,now:u32){
        *self=Slot{attempt:self.attempt,retry:self.retry,since:now,..Slot::default()};
    }
    fn failed(&mut self,i:usize,now:u32){
        self.attempt=(self.attempt+1)%60;
        self.retry=if i==DESK && self.attempt%3!=0{600}else{4000};
        self.release(now)
    }
    fn visible(&self)->bool{self.phase==Phase::Visible}
    fn settled(&mut self,ok:bool,now:u32)->bool{
        if !ok {self.stable=None;return false}
        elapsed(now,*self.stable.get_or_insert(now))>=260
    }
}
struct Scene{
    slots:[Slot;N],inside:bool,visit:u32,night:bool,depth:f32,cursor:usize,gestures:u8,refused:u32,
}
impl Scene{
    fn new()->Self{Self{slots:[Slot::default();N],inside:false,visit:u32::MAX,night:false,depth:0.,cursor:0,gestures:0,refused:0}}
    fn count(&self)->usize{self.slots[1..].iter().filter(|s|s.id.valid()).count()}
    fn shift(&mut self,distance2:f32,enabled:bool,night:bool){
        if !enabled||distance2>EXIT*EXIT{self.inside=false}
        else if !self.inside&&distance2<=ENTER*ENTER{
            self.inside=true;self.visit=self.visit.wrapping_add(1);self.night=night;
            for s in &mut self.slots{
                if s.phase==Phase::Free{*s=Slot::default()}
            }
        }
    }
}
/// 2: in the casino hall, 1: in the lobby, the rooms or the penthouse, 0: outside.
fn indoors(p:V)->u8{
    let (x,y)=(p[0]+116.05,p[1]-3119.125);
    let (u,d)=(0.9396926*x-0.3420201*y,-0.3420201*x-0.9396926*y);
    if u>=45.6&&u<=109.2&&d>= -9.5&&d<=26.4&&p[2]>6.6&&p[2]<14.5{return 2}
    // BACKSTAGE, the club in the hotel wing at the pool deck
    if u>= -67.&&u<= -56.4&&d>=90.2&&d<=110.4&&p[2]>4.6&&p[2]<10.9{return 2}
    // THE BOARD, the sportsbook in the same wing
    let (bx,bd)=(u+44.42,d-57.41);let (bs,bt)=(-0.4274*bx+0.9041*bd,-0.9041*bx-0.4274*bd);
    if bt>0.9&&bt<12.9&&bs> -0.4&&bs<12.4&&(bs>4.1||bt<7.3)&&p[2]>4.6&&p[2]<10.2{return 2}
    let hall=u>= -27.&&u<=112.&&d>= -27.&&d<=27.5&&p[2]>=6.5&&p[2]<=19.;
    let house=u>= -72.&&u<= -53.6&&d>=86.&&d<=112.&&p[2]>26.;
    (hall||house) as u8
}
fn in_range(player:V,camera:V,at:V,i:usize)->bool{
    let min=if i==DESK{3.8}else{2.4};
    let r=d2(player,at);
    sane(player)&&sane(camera)&&sane(at)&&r<=ENTER*ENTER&&d2(player,BAR)<=ENTER*ENTER
        && r>min*min && d2(camera,at)>min*min
}
fn slew(from:f32,to:f32,step:f32)->f32{
    if from<to{(from+step).min(to)}else{(from-step).max(to)}
}
const fn tag(name:&[u8])->i32{
    let mut h=0u32;let mut i=0;
    while i<name.len(){
        h=(h<<4).wrapping_add(name[i] as u32);
        let high=h&0xf0000000;
        h^=high>>24;h&=!high;i+=1;
    }
    (h%0xfe8f+0x170)as i32
}
const TAGS:[i32;5]=[tag(b"SKEL_SPINE2"),tag(b"SKEL_R_UPPERARM"),tag(b"SKEL_R_FOREARM"),tag(b"SKEL_R_HAND"),tag(b"SKEL_HEAD")];
fn ease(t:f32,a:f32,b:f32)->f32{let x=((t-a)/(b-a)).clamp(0.,1.);x*x*(3.-2.*x)}
// In degrees, additive to the barman's glass cleaning / counter idle.
fn service(ms:u32,gain:f32)->Option<[[f32;3];5]>{
    let t=(ms%11900)as f32/1000.;
    if t<6.5||t>=10.7||gain<=0.{return None}
    let arc=|a,b,c,d|gain*ease(t,a,b)*(1.-ease(t,c,d));
    let look=arc(6.5,7.1,9.65,10.7);
    let reach=arc(7.1,8.22,9.0,10.1);
    let lean=arc(6.9,8.0,9.25,10.25);
    let dip=arc(7.88,8.4,8.55,9.2);
    let sweep=arc(7.26,8.1,8.48,9.45);
    Some([[2.8*lean,0.,0.6*reach],[-6.8*reach,3.*sweep,11.4*reach],
          [1.8*dip,0.8*reach,-13.5*reach],[-9.2*dip,5.5*sweep,1.5*reach],
          [3.7*look,1.2*sweep,0.]])
}


//! An evening at the pool table: who is on, where the camera stands, what the cue does, what is written in the corner. No game in here either: the
//! host hands in the time and the controls and does what comes out.
use crate::balls::*;use crate::brain::*;use crate::rules::*;use crate::place::*;
pub type V3=[f32;3];
#[derive(Clone,Copy,Default,Debug)]pub struct Pad{pub lx:f32,pub ly:f32,pub rx:f32,pub ry:f32,pub lt:f32,pub a:bool,pub b:bool,pub x:bool,pub y:bool,pub up:bool,pub down:bool,pub left:bool,pub right:bool,/** the mouse, in parts of the picture's width */pub mouse:f32}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Button{A,B,X,Y,Stick,Look,Cross}
#[derive(Clone,Copy,PartialEq,Debug)]pub enum Noise{Cue(f32),Click(f32),Break,Band(f32),Pocket,Place,Win,Lose,Foul}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct View{pub eye:V3,pub aim:V3,pub fov:f32}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Cue{/** the leather's middle */pub tip:V3,/** where it points */pub dir:V3}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Line{pub a:V3,pub b:V3,pub wide:f32,pub color:u32}
/// What the host shows this frame.
#[derive(Clone,Debug,Default)]pub struct Show{pub view:Option<View>,pub cue:Option<Cue>,pub lines:Vec<Line>,pub rings:Vec<(V3,f32,u32)>,/** strength 0..1 while he draws back */pub power:Option<f32>,pub spin:Option<[f32;2]>,pub keys:Vec<(Button,&'static str)>,pub head:Option<String>,pub sub:Option<String>,pub noise:Vec<(Noise,V3)>,
    /** his own body: where it stands and looks (radians, 0 along u, left +), and whether it is seen */pub me:Option<([f32;2],f32,bool)>,pub him:Option<([f32;2],f32,bool)>,pub score:Option<Score>,/** who shoots is seen bent over his cue */pub bent:Option<Bent>,/** the picture jumps to another place: whoever has to stand elsewhere may be put there now */pub cut:bool}
/// The shooter in the game's own pose at a pool table: which of the two, how far he stands from the ball, how his right arm turns (forearm, upper arm up and down, upper arm sideways, in
/// degrees), and how much higher than the pose he stands so that the cue lies on his left hand.
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Bent{pub side:Side,pub far:f32,pub arm:[f32;3],pub up:f32}
#[derive(Clone,Debug,PartialEq)]pub struct Score{pub turn:Side,pub kind:[Option<Kind>;2],pub left:[Vec<u8>;2],pub open:bool}
#[derive(Clone,Copy,PartialEq,Debug)]pub enum Phase{Place,Aim,Draw(f32),Hit{t:f32,power:f32},Roll(f32),Think(f32),His{t:f32,plan:Plan,from:f64},Rest(f32),Over}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Mode{Alone,Versus}
/// Strength 0..1 to the cue ball's speed.
pub fn speed(p:f64)->f64{0.30+p.clamp(0.0,1.0).powf(1.7)*9.4}
pub struct Evening{pub t:Table,pub b:Balls,pub m:Match,pub mode:Mode,pub phase:Phase,pub aim:f64,pub high:f32,pub tip:[f32;2],pub skill:Skill,c:Chance,shot:Shot,before:Option<usize>,view:Option<View>,held:Pad,spare:f64,word:Option<(String,String,f32)>,top:bool,thought:Option<Plan>,side:f32,his:[u32;2],stroke:f64,pub done:bool,flown:f32,nudge:f32,/** the other man has got to his place: the host says so */pub here:bool,/** where he stood who shot last, where I stood last, where the other waits */stance:[f32;2],mine:[f32;2],spot:usize,/** after his shot the picture goes to the side he does not stand on */jump:bool,after_him:bool,moved:bool,/** where he stands bent over the shot, his heading, how far from the ball; from the first aiming until the picture leaves him */bow:Option<([f32;2],f32,f32)>,/** the ball lay here when it was struck */hit_at:V2,/** close behind the cue instead of behind the man */near:bool,/** the picture has to be at its place at once */snap:bool,/** after my own shot I am seen from across the table */across:Option<Side>}
const HOUR:f32=1.15;                       // the strength runs up and down again in twice this
fn v3(p:V2,z:f32)->V3{[p[0] as f32,p[1] as f32,z]}
fn mix(a:V3,b:V3,k:f32)->V3{std::array::from_fn(|i|a[i]+(b[i]-a[i])*k)}
fn soft(k:f32)->f32{let k=k.clamp(0.0,1.0);k*k*(3.0-2.0*k)}
/// The room round the table, for camera and people: u toward the lounge, v toward the street. The lamp hangs over the middle.
pub const ROOM:[f32;4]=[-2.50,3.4,-3.3,2.30];
impl Evening{
    pub fn new(mode:Mode,seed:u64,skill:Skill)->Evening{
        let t=Table::new(MEASURE);let mut c=Chance(seed);let b=rack(&t,&mut c);
        Evening{t,b,m:Match::new(Side::Me),mode,phase:Phase::Place,aim:0.0,high:0.30,tip:[0.0,0.0],skill,c,shot:Shot::default(),before:None,view:None,held:Pad{a:true,b:true,x:true,y:true,up:true,down:true,left:true,right:true,..Pad::default()},spare:0.0,word:Some(("EIGHT-BALL".into(),if mode==Mode::Versus{"Your break".into()}else{"Practice".into()},3.0)),top:false,thought:None,side:-1.0,his:[0;2],stroke:0.0,done:false,flown:0.0,nudge:0.0,here:true,stance:[-1.9,0.0],mine:[-1.9,0.0],spot:0,jump:false,after_him:false,moved:false,bow:None,hit_at:[0.0;2],near:false,snap:false,across:None}
    }
    fn say(&mut self,a:&str,b:&str){self.word=Some((a.into(),b.into(),2.8))}
    fn dir(&self)->V2{[self.aim.cos(),self.aim.sin()]}
    fn ball(&self)->V2{self.b.b[0].p}
    /// Needs the opponent's thought: the host works it out beside the game.
    pub fn wants_thought(&self)->bool{matches!(self.phase,Phase::Think(_))&&self.thought.is_none()}
    pub fn think_about(&self)->(Table,Balls,Match,Skill,u64){(self.t.clone(),self.b.clone(),self.m.clone(),self.skill,self.c.0^0x5DEE_CE66)}
    pub fn thought(&mut self,p:Plan){if matches!(self.phase,Phase::Think(_)){self.thought=Some(p)}}
    fn begin_turn(&mut self){
        if self.b.b[0].on!=On::Table||self.m.hand{let p=if self.m.turn==Side::Him&&self.mode==Mode::Versus{lay(&self.t,&self.b,&self.m,Side::Him,&mut self.c)}else{self.somewhere()};self.b.b[0]=Ball::at(p)}
        self.tip=[0.0;2];
        if self.mode==Mode::Versus&&self.m.turn==Side::Him{if !self.after_him{self.wait_aside()}self.after_him=true;self.thought=None;self.phase=Phase::Think(0.0);return}self.after_him=false;
        // looks at the nearest ball he may play
        let mine=if self.mode==Mode::Alone{(1..16u8).filter(|&i|self.b.b[i as usize].on==On::Table).collect()}else{self.m.mine(&self.b,Side::Me)};let c=self.ball();
        let best=pots(&self.t,&self.b,&mine).first().map(|p|p.0).or_else(||mine.iter().map(|&i|self.b.b[i as usize].p).min_by(|a,b|len(sub(*a,c)).partial_cmp(&len(sub(*b,c))).unwrap()).map(|p|sub(p,c))).unwrap_or([1.0,0.0]);
        let best=if !self.m.broke{sub(self.b.b[1].p,c)}else{best};self.aim=best[1].atan2(best[0]);
        self.phase=if self.m.hand{Phase::Place}else{Phase::Aim};self.bow=None;self.across=None;self.snap=true;
    }
    /// The first free place on the head spot's line.
    fn somewhere(&self)->V2{let u=-self.t.m.half_long*0.5;for i in 0..60{let v=0.018*((i+1)/2) as f64*if i&1==0{1.0}else{-1.0};if free(&self.t,&self.b,[u,v]){return [u,v]}}for i in 0..400{let p=[-1.0+0.05*(i%40) as f64,-0.5+0.1*(i/40) as f64];if free(&self.t,&self.b,p){return p}}[u,0.0]}
    pub fn re_rack(&mut self,first:Side){self.b=rack(&self.t,&mut self.c);self.m=Match::new(first);self.shot=Shot::default();self.begin_turn()}
    fn strike(&mut self,dir:V2,power_speed:f64,side:f64,high:f64,out:&mut Show){
        self.hit_at=self.ball();self.stance=self.bow.map_or_else(||stand(self.ball(),dir),|b|[b.0[0]-0.24*b.1.cos(),b.0[1]-0.24*b.1.sin()]);self.before=self.m.kind[self.m.turn.i()].map(|k|Match::left(&self.b,k));self.shot=Shot::default();self.b.strike(dir,power_speed,side,high,self.t.m.ball);self.spare=0.0;self.m.hand=false;
        out.noise.push((Noise::Cue((power_speed/9.7) as f32),v3(self.ball(),CLOTH)));self.phase=Phase::Roll(0.0);self.flown=0.0;
        // the camera steps to the side it is on already
        self.side=if self.view.map_or(-1.0,|v|v.eye[1])>0.0{1.0}else{-1.0};
        if self.mode==Mode::Versus&&self.m.turn==Side::Him{self.across(self.stance)}
        // who has just shot is seen from across the table, once the balls run
        else if self.bow.is_some()&&!self.top&&!self.near{self.side=if self.stance[1]>0.0{-1.0}else{1.0};self.jump=true;self.across=Some(Side::Me)}
    }
    /// His turn begins: I wait behind the picture, on its own side, until it jumps to the other.
    fn wait_aside(&mut self){let side=self.side;let c=self.ball();let far=|a:[f32;2]|(a[0]-c[0] as f32).hypot(a[1]-c[1] as f32);self.mine=*ASIDE.iter().max_by(|a,b|{let k=|p:[f32;2]|far(p)+if p[1]*side>0.0{9.0}else{0.0};k(**a).partial_cmp(&k(**b)).unwrap()}).unwrap();self.moved=true;}
    /// The picture will be taken from the side where he does not stand, and I stand where I am in nobody's way.
    fn across(&mut self,at:[f32;2]){
        if self.top{return}let side=if at[1]>0.0{-1.0}else{1.0};self.jump=self.jump||side!=self.side||!matches!(self.phase,Phase::Roll(_));self.side=side;let far=|a:[f32;2],b:[f32;2]|(a[0]-b[0]).hypot(a[1]-b[1]);
        self.mine=*ASIDE.iter().max_by(|a,b|{let k=|p:[f32;2]|far(p,at).min(2.2)+0.01*far(p,at)+if p[1]*side<0.0{1.0}else{0.0};k(**a).partial_cmp(&k(**b)).unwrap()}).unwrap();
    }
    /// One picture later. `dt` seconds.
    pub fn step(&mut self,pad:&Pad,dt:f32)->Show{
        let dt=dt.clamp(0.0,0.10);let mut o=Show::default();let was=self.held;self.held=*pad;
        let tap=|now:bool,old:bool|now&&!old;let (a,b,x,y)=(tap(pad.a,was.a),tap(pad.b,was.b),tap(pad.x,was.x),tap(pad.y,was.y));
        if let Some(w)=&mut self.word{w.2-=dt;if w.2<=0.0{self.word=None}}
        let aiming=matches!(self.phase,Phase::Place|Phase::Aim|Phase::Draw(_)|Phase::Hit{..});if y{if !aiming{self.top=!self.top}else if self.top{self.top=false;self.near=false;self.snap=true}else if self.near||self.bow.is_none(){self.top=true;self.snap=true}else{self.near=true;self.snap=true}}
        let mine=self.mode==Mode::Alone||self.m.turn==Side::Me;
        if b&&!matches!(self.phase,Phase::Draw(_)|Phase::Hit{..}){self.done=true;return o}
        match self.phase{
            Phase::Place=>{
                let r=0.62*dt as f64;let k=|v:f32|if v.abs()<0.16{0.0}else{(v as f64).powi(3)*0.8+v as f64*0.2};let cross=|p:bool,n:bool|p as i32 as f64-n as i32 as f64;
                // along the picture: the camera looks along his aim
                let (ax,ay)=(k(pad.lx)+0.35*cross(pad.right,pad.left),k(pad.ly)+0.35*cross(pad.up,pad.down));let d=self.dir();let m=add(mul(d,ay*r),mul([d[1],-d[0]],ax*r));let q=add(self.ball(),m);
                let ok=|p:V2|free(&self.t,&self.b,p)&&(self.m.broke||self.mode==Mode::Alone&&self.b.b.iter().skip(1).any(|b|b.on!=On::Table)||p[0]<= -self.t.m.half_long*0.5+1e-6);
                let c=self.ball();for p in [q,[q[0],c[1]],[c[0],q[1]]]{if ok(p){self.b.b[0].p=p;break}}
                self.turn(pad,dt);if a{self.phase=Phase::Aim;self.snap=true;self.m.hand=false;o.noise.push((Noise::Place,v3(self.ball(),CLOTH)));if !self.m.broke{let c=self.ball();let g=sub(self.b.b[1].p,c);self.aim=g[1].atan2(g[0])}}
                o.keys=vec![(Button::Stick,"Move the cue ball"),(Button::Look,"Look round"),(Button::A,"Put it here"),(Button::B,"Leave the table")];o.rings.push((v3(self.ball(),CLOTH+0.002),0.055,0xF4CE89D0));
            }
            Phase::Aim=>{
                self.turn(pad,dt);let s=0.55*dt;self.tip[0]=(self.tip[0]+s*(pad.right as i32-pad.left as i32) as f32).clamp(-0.5,0.5);self.tip[1]=(self.tip[1]+s*(pad.up as i32-pad.down as i32) as f32).clamp(-0.5,0.5);let l=self.tip[0].hypot(self.tip[1]);if l>0.5{self.tip=self.tip.map(|v|v*0.5/l)}
                if a{self.phase=Phase::Draw(0.0)}
                if x&&self.mode==Mode::Alone{self.re_rack(Side::Me);return self.step(&Pad{a:pad.a,b:pad.b,x:pad.x,y:pad.y,..Pad::default()},0.0)}
                self.guide(&mut o);o.keys=vec![(Button::Look,"Aim"),(Button::A,"Hold to draw back, let go to shoot"),(Button::Cross,"Spin"),(Button::Y,if self.top{"Behind the player"}else if self.near||self.bow.is_none(){"View from above"}else{"Along the cue"})];if self.mode==Mode::Alone{o.keys.push((Button::X,"Rack them again"))}o.keys.push((Button::B,"Leave the table"));o.spin=Some(self.tip);
            }
            Phase::Draw(t)=>{let t=t+dt;self.turn(&Pad{rx:pad.rx*0.35,ry:pad.ry,lt:pad.lt,mouse:pad.mouse*0.35,..Pad::default()},dt);let p=strength(t);o.power=Some(p);o.spin=Some(self.tip);self.guide(&mut o);
                self.phase=if b{Phase::Aim}else if !pad.a{if t<0.10{Phase::Aim}else{Phase::Hit{t:0.0,power:p}}}else{Phase::Draw(t)};o.keys=vec![(Button::A,"Let go to shoot"),(Button::B,"Not yet")];}
            Phase::Hit{t,power}=>{let t=t+dt;let long=0.070+0.05*(1.0-power);if t>=long{let (d,s)=(self.dir(),self.tip);self.strike(d,speed(power as f64),s[0] as f64,s[1] as f64,&mut o)}else{self.phase=Phase::Hit{t,power}}o.power=Some(power);}
            Phase::Roll(t)=>{
                self.spare+=dt as f64;let mut heard:Vec<Event>=vec![];while self.spare>=STEP{self.spare-=STEP;let (b,t,s)=(&mut self.b,&self.t,&mut self.shot);b.step(t,|e|{s.hear(&e);heard.push(e)})}
                self.listen(&heard,t,&mut o);let t=t+dt;self.phase=Phase::Roll(t);if self.b.still()&&t>0.45{self.judge(&mut o)}
                if self.mode==Mode::Alone||mine{o.keys.push((Button::Y,if self.top{"View from the side"}else{"View from above"}))}
            }
            Phase::Rest(t)=>{let t=t-dt;self.phase=Phase::Rest(t);if t<=0.0{self.begin_turn()}}
            Phase::Think(t)=>{let t=t+dt;self.phase=Phase::Think(t);if let (Some(p),true)=(self.thought,t>1.3&&self.here){let to=p.dir[1].atan2(p.dir[0]);self.aim=to-0.10;self.phase=Phase::His{t:0.0,plan:p,from:self.aim};self.stroke=0.0}}
            Phase::His{t,plan,from}=>{
                // he settles on his line, draws the cue to and fro twice, and shoots
                let t=t+dt;let to=plan.dir[1].atan2(plan.dir[0]);let k=soft(t/1.1) as f64;self.aim=from+(to-from)*k;let p=(((plan.speed-0.30)/9.4).max(0.0).powf(1.0/1.7)) as f32;
                self.stroke=his_stroke(t,p) as f64;self.phase=Phase::His{t,plan,from};if t>=HIS{self.aim=to;self.strike(plan.dir,plan.speed,plan.side,plan.high,&mut o)}
                if let Some((ball,_))=plan.target{if t<HIS-0.3{o.sub=Some(format!("He goes for the {}",name(ball)))}}
            }
            Phase::Over=>{if a{let first=self.m.over.map_or(Side::Me,|s|s.other());self.re_rack(first);self.say("EIGHT-BALL",if first==Side::Me{"Your break"}else{"His break"})}o.keys=vec![(Button::A,"Play again"),(Button::B,"Leave the table")];}
        }
        self.bend_down();self.cue(&mut o);self.camera(dt,&mut o);self.people(&mut o);if self.moved{self.moved=false;o.cut=true}
        if let Some((a,b,_))=&self.word{o.head=Some(a.clone());if !b.is_empty(){o.sub=Some(b.clone())}}
        if self.mode==Mode::Versus{let left=|s:Side|self.m.kind[s.i()].map_or(vec![],|k|{let v:Vec<u8>=(1..16).filter(|&i|k.has(i)&&self.b.b[i as usize].on==On::Table).collect();if v.is_empty(){vec![8]}else{v}});o.score=Some(Score{turn:self.m.turn,kind:self.m.kind,left:[left(Side::Me),left(Side::Him)],open:self.m.kind[0].is_none()})}
        o
    }
    fn turn(&mut self,pad:&Pad,dt:f32){
        let k=|v:f32|if v.abs()<0.14{0.0}else{let q=(v.abs()-0.14)/0.86;v.signum()*(0.12*q+0.88*q*q*q)};let fine=1.0-0.88*pad.lt;
        let x=k(pad.rx)+if pad.lx.abs()>pad.rx.abs()&&self.phase!=Phase::Place{k(pad.lx)}else{0.0};self.nudge=if x==0.0{0.0}else{(self.nudge+dt*1.6).min(1.0)};
        self.aim-=(x*fine*(0.5+1.5*self.nudge)*dt) as f64+(pad.mouse*1.5*fine) as f64;
        self.high=(self.high+k(pad.ry)*0.9*dt).clamp(0.0,1.0);if self.aim>std::f64::consts::PI{self.aim-=std::f64::consts::TAU}if self.aim< -std::f64::consts::PI{self.aim+=std::f64::consts::TAU}
    }
    /// What the cue ball meets first on this line: how far, and the ball or the cushion.
    pub fn first(&self,d:V2)->(f64,Option<u8>){
        let r=self.t.m.ball;let c=self.ball();let mut best=(9.0,None);
        for i in 1..COUNT{let q=&self.b.b[i];if q.on!=On::Table{continue}let w=sub(q.p,c);let s=dot(w,d);if s<=0.0{continue}let h=dot(w,w)-s*s;if h<4.0*r*r{let l=s-(4.0*r*r-h).sqrt();if l<best.0{best=(l.max(0.0),Some(i as u8))}}}
        for e in &self.t.bands{let vn=dot(d,e.n);if vn>=0.0{continue}let l=(dot(sub(c,e.a),e.n)-r)/-vn;if l<0.0||l>=best.0{continue}let p=add(c,mul(d,l));let along=sub(e.b,e.a);let f=dot(sub(p,e.a),along)/dot(along,along);if (0.0..=1.0).contains(&f){best=(l,None)}}
        if best.0>8.0{best.0=1.6}best
    }
    fn guide(&self,o:&mut Show){
        let r=self.t.m.ball;let d=self.dir();let c=self.ball();let (l,hit)=self.first(d);let z=CLOTH+0.0035;let g=add(c,mul(d,l));
        if l>r*1.3{o.lines.push(Line{a:v3(add(c,mul(d,r*1.25)),z),b:v3(sub(g,mul(d,if hit.is_some(){0.0}else{0.0})),z),wide:0.0016,color:0xFFFFFFC0})}
        o.rings.push((v3(g,z),r as f32,0xFFFFFFC8));
        if let Some(i)=hit{let n=unit(sub(self.b.b[i as usize].p,g));let cut=dot(d,n).max(0.0);let p=self.b.b[i as usize].p;let ok=self.mode==Mode::Alone||self.m.mine(&self.b,Side::Me).contains(&i);
            let long=0.10+0.42*cut*cut;o.lines.push(Line{a:v3(add(p,mul(n,r*1.05)),z),b:v3(add(p,mul(n,r*1.05+long)),z),wide:0.0016,color:if ok{0xF4CE89E0}else{0xE05848E0}});
            let t=sub(d,mul(n,cut));let s=len(t);if s>0.05{let u=mul(t,1.0/s);o.lines.push(Line{a:v3(g,z),b:v3(add(g,mul(u,0.06+0.26*s*s)),z),wide:0.0012,color:0xFFFFFF80})}}
    }
    /// Bent over the shot while he aims and shoots, and for a moment after it.
    fn bend_down(&mut self){match self.phase{Phase::Aim|Phase::Draw(_)|Phase::Hit{..}|Phase::His{..}=>{let d=match self.phase{Phase::His{plan,..}=>plan.dir,_=>self.dir()};self.bow=bend(self.ball(),d).filter(|b|{let r=self.t.m.ball;let h0=CLOTH as f64+r*(1.0+self.tip[1] as f64*0.9);self.leans(add(self.ball(),mul(d,-(r+0.030))),d,h0)<steep(b.2).atan() as f64+0.004})}Phase::Roll(t) if t<STAYS=>{}_=>self.bow=None}}
    /// So much the frame and the balls behind the cue ball ask of the shaft.
    fn leans(&self,from:V2,d:V2,h0:f64)->f64{
        let r=self.t.m.ball;let mut lean=0.0f64;let mut clear=|at:f64,h:f64|{if at>0.02{lean=lean.max(((h+0.016-h0)/at).atan())}};
        for (l,w) in [(self.t.m.half_long,0usize),(self.t.m.half_wide,1usize)]{let v= -d[w];if v.abs()>1e-3{let at=(l*v.signum()-from[w])/v;if at>0.0{clear(at.max(0.05),FRAME as f64)}}}
        for i in 1..COUNT{let q=&self.b.b[i];if q.on!=On::Table{continue}let w=sub(q.p,from);let at=-dot(w,d);let off=(dot(w,w)-at*at).max(0.0).sqrt();if at>0.0&&at<1.4&&off<r+0.012{clear((at-r*0.6).max(0.05),CLOTH as f64+2.0*r)}}
        lean
    }
    /// The man himself is seen while he shoots.
    fn shown(&self)->bool{self.bow.is_some()&&(self.top||!self.near||matches!(self.phase,Phase::His{..})||self.mode==Mode::Versus&&self.m.turn==Side::Him)}
    fn cue(&self,o:&mut Show){
        let (back,alpha)=match self.phase{Phase::Aim=>(0.030,true),Phase::Draw(t)=>(0.030+FULL as f64*strength(t) as f64,true),Phase::Hit{t,power}=>{let long=0.070+0.05*(1.0-power);let k=(t/long).clamp(0.0,1.0);((0.030+FULL as f64*power as f64)*(1.0-(k*k) as f64),true)}
            Phase::His{..}=>(0.030+self.stroke,true),Phase::Roll(t) if self.shown()=>(-0.09+0.09*soft((t-0.35)/0.40) as f64,true),Phase::Roll(t) if t<0.30=>(-0.05+0.40*soft((t-0.12)/0.18) as f64,true),_=>(0.0,false)};
        if !alpha{return}
        let r=self.t.m.ball;let d=self.dir();let mut c=self.ball();if let Phase::Roll(_)=self.phase{if self.shown(){c=self.hit_at}else{return}}
        let s=if matches!(self.phase,Phase::His{..}){[0.0,0.0]}else{self.tip};let right=[d[1],-d[0]];
        // the shaft leans as much as the frame and the balls behind the cue ball ask for
        let h0=CLOTH as f64+r*(1.0+s[1] as f64*0.9);let from=add(c,mul(d,-(r+back)));
        // in his hands it leans as they hold it
        let bow=self.bow.filter(|_|self.shown());let lean=self.leans(from,d,h0).max(bow.map_or(0.055,|b|flat(b.2).atan() as f64));
        if let Some(b)=bow{let t=(lean.min(0.62).tan()) as f32;let z=h0 as f32-t*r as f32;let up=(z+t*(b.2-BRIDGE)-ON_HAND).clamp(-0.025,0.070);let f=HELD-(back as f32-0.030);o.bent=Some(Bent{side:if self.mode==Mode::Alone{Side::Me}else{self.m.turn},far:b.2,arm:arm(f,z+t*(b.2-f)-up),up})}
        let lean=lean.min(0.62);let (sn,cs)=lean.sin_cos();let dir=[(d[0]*cs) as f32,(d[1]*cs) as f32,-sn as f32];
        let touch=[c[0]+right[0]*s[0] as f64*r-d[0]*r*(1.0-(s[0]*s[0]+s[1]*s[1]) as f64).max(0.0).sqrt(),c[1]+right[1]*s[0] as f64*r-d[1]*r*(1.0-(s[0]*s[0]+s[1]*s[1]) as f64).max(0.0).sqrt()];
        o.cue=Some(Cue{tip:[touch[0] as f32-dir[0]*back as f32,touch[1] as f32-dir[1]*back as f32,h0 as f32-dir[2]*back as f32],dir});
    }
    fn camera(&mut self,dt:f32,o:&mut Show){
        let c=v3(self.ball(),CLOTH);let d=self.dir();let d3=[d[0] as f32,d[1] as f32,0.0];let hold=|mut e:V3|{e[0]=e[0].clamp(ROOM[0],ROOM[1]);e[1]=e[1].clamp(ROOM[2],ROOM[3]);
            // below the lamp, or beside it
            if e[0].abs()<1.0&&e[1].abs()<0.42{e[2]=e[2].min(1.50)}e};
        let shooter=|h:f32|{let back=0.92+0.30*h;let up=0.26+1.00*h*h+0.22*h;let mut e:V3=std::array::from_fn(|i|c[i]-d3[i]*back);e[2]=c[2]+up;let f=hold(e);let short=((f[0]-c[0]).hypot(f[1]-c[1])/back).clamp(0.3,1.0);let e=[f[0],f[1],f[2]+(1.0-short)*0.75];View{eye:e,aim:std::array::from_fn(|i|c[i]+d3[i]*(0.55-0.25*h)+if i==2{0.02}else{0.0}),fov:50.0}};
        // over his left shoulder; and from across the table at the man who shoots
        let bow=self.bow.filter(|_|!self.near);
        let behind=|b:([f32;2],f32,f32),h:f32|{let left=[-d3[1],d3[0]];let mut e:V3=[b.0[0]-d3[0]*0.86+left[0]*0.56,b.0[1]-d3[1]*0.86+left[1]*0.56,1.60+0.55*h];e=hold(e);View{eye:e,aim:std::array::from_fn(|i|c[i]+d3[i]*(0.42-0.25*h)),fov:50.0}};
        let facing=|b:([f32;2],f32,f32),s:f32|View{eye:[(c[0]*0.55+b.0[0]*0.25).clamp(-1.5,1.5),1.98*s,1.72],aim:[c[0]*0.55+b.0[0]*0.45,c[1]*0.55+b.0[1]*0.45,0.93],fov:50.0};
        let above=|s:f32|View{eye:[0.0,1.16*s,2.52],aim:[0.0,0.02*s,CLOTH],fov:62.0};
        let beside=|s:f32,u:f32|View{eye:[u*0.55,2.02*s,1.98],aim:[u*0.72,-0.10*s,CLOTH],fov:54.0};
        let want=match self.phase{
            Phase::Place|Phase::Aim|Phase::Draw(_)|Phase::Hit{..}=>if self.top{above(self.side)}else if let Some(b)=bow{behind(b,self.high)}else{shooter(self.high)},
            Phase::His{..}=>if let Some(b)=self.bow{facing(b,self.side)}else{shooter(0.42)},
            Phase::Roll(t) if t<(if self.jump{STAYS}else{0.32})&&!self.top=>self.view.unwrap_or(shooter(self.high)),
            Phase::Roll(_)|Phase::Rest(_)|Phase::Think(_)|Phase::Over=>if self.top{above(self.side)}else{// follows what still moves
                let (mut u,mut n)=(0.0,0.0);for b in self.b.b.iter(){if b.on==On::Table&&len(b.v)>0.05{u+=b.p[0] as f32;n+=1.0}}self.flown+=((if n>0.0{u/n}else{self.flown*0.0})-self.flown)*(1.0-(-dt*1.2).exp());beside(self.side,self.flown.clamp(-0.8,0.8))}};
        let held=matches!(self.phase,Phase::Roll(t) if t<STAYS);let snap=std::mem::take(&mut self.snap);if snap&&(self.bow.is_some()||self.top){o.cut=true}let cut=snap&&(self.bow.is_some()||self.top)||self.jump&&!held&&matches!(self.phase,Phase::Roll(_)|Phase::Rest(_)|Phase::Think(_)|Phase::Over|Phase::His{..});if cut{self.jump=false;o.cut=true}if matches!(self.phase,Phase::Place|Phase::Aim){self.jump=false}
        // a flight over the table would go through the lamp: the picture jumps instead
        let leap=|w:&View|{let (a,b)=(w.eye,want.eye);a[1]*b[1]<0.0&&a[1].abs()>0.3&&b[1].abs()>0.3&&(a[0]-b[0]).hypot(a[1]-b[1])>1.5&&(a[0]+(b[0]-a[0])*a[1]/(a[1]-b[1])).abs()<1.35};
        let v=match self.view{None=>want,Some(_) if cut=>want,Some(w) if leap(&w)=>want,Some(w)=>{let quick=match self.phase{Phase::Aim|Phase::Draw(_)|Phase::Hit{..}|Phase::Place=>13.0,Phase::His{t,..}=>if t<0.8{4.5}else{13.0},_=>2.6};
            // turning about the ball keeps the distance instead of cutting the corner
            let k=1.0-(-dt*quick).exp();View{eye:mix(w.eye,want.eye,k),aim:mix(w.aim,want.aim,k),fov:w.fov+(want.fov-w.fov)*k}}};
        self.view=Some(v);o.view=Some(v);
    }
    /// Both men stand where a man would: he who plays behind the ball, the other out of the way. Whoever has shot stays where he shot from, and
    /// he who waits keeps his corner as long as nobody else needs it.
    fn people(&mut self,o:&mut Show){
        let mine=self.mode==Mode::Alone||self.m.turn==Side::Me;let watch=|p:[f32;2]|(-p[1]).atan2(-p[0]);let far=|a:[f32;2],b:[f32;2]|(a[0]-b[0]).hypot(a[1]-b[1]);
        let shown=self.shown();let shoots=matches!(self.phase,Phase::Aim|Phase::Draw(_)|Phase::Hit{..}|Phase::His{..})||matches!(self.phase,Phase::Roll(t) if t<STAYS);
        let hidden=matches!(self.phase,Phase::Place|Phase::Aim|Phase::Draw(_)|Phase::Hit{..}|Phase::His{..})&&!self.top||matches!(self.phase,Phase::Roll(t) if t<STAYS)||mine&&!self.top&&self.across.is_none()&&matches!(self.phase,Phase::Roll(_)|Phase::Rest(_)|Phase::Over);
        let on=matches!(self.phase,Phase::Place|Phase::Aim|Phase::Draw(_)|Phase::Hit{..}|Phase::His{..}|Phase::Think(_));
        let d=match (self.phase,self.thought){(Phase::Think(_),Some(p))=>p.dir,_=>self.dir()};let at=if on{bend(self.ball(),d).map_or_else(||stand(self.ball(),d),|b|b.0)}else{self.stance};
        // bent over his cue; or standing by, his eyes on the table; the one who is about to shoot looks along his line already
        let body=if let (true,true,Some(b))=(shown,shoots,self.bow){(b.0,b.1,true)}else{(at,if hidden||matches!(self.phase,Phase::Think(_)){(d[1].atan2(d[0])) as f32}else{watch(at)},!hidden)};
        if mine{self.mine=at;o.me=Some(body);if self.mode==Mode::Versus{
            if far(SPOTS[self.spot],at)<1.6{self.spot=(0..4).max_by(|&a,&b|far(SPOTS[a],at).partial_cmp(&far(SPOTS[b],at)).unwrap()).unwrap_or(0)}
            let w=SPOTS[self.spot];o.him=Some((w,watch(w),true))}}
        else{o.me=Some((self.mine,watch(self.mine),true));
            // where he has to go he knows when he has thought
            if !matches!(self.phase,Phase::Think(_))||self.thought.is_some(){o.him=Some(body)}}
    }
    fn listen(&self,h:&[Event],t:f32,o:&mut Show){
        // a break has a hundred meetings in one picture: the hardest few are heard
        let mut n=0;let mut v:Vec<(f64,Noise,V3)>=h.iter().filter_map(|e|match *e{Event::Meet{hard,at,..} if hard>0.05=>Some((hard,Noise::Click((hard/7.0).min(1.0) as f32),v3(at,CLOTH))),Event::Band{hard,at,..} if hard>0.12=>Some((hard*0.6,Noise::Band((hard/5.0).min(1.0) as f32),v3(at,CLOTH))),Event::Fell{hole,..}=>Some((9.0,Noise::Pocket,v3(self.t.holes[hole as usize].at,CLOTH))),_=>None}).collect();
        v.sort_by(|a,b|b.0.partial_cmp(&a.0).unwrap());
        if !self.m.broke&&t<1.0&&v.iter().filter(|q|matches!(q.1,Noise::Click(_))).count()>5{o.noise.push((Noise::Break,v[0].2));n+=2}
        for q in v{if n>=4{break}n+=1;o.noise.push((q.1,q.2))}
    }
    fn judge(&mut self,o:&mut Show){
        let me=self.m.turn;let at=v3([0.0,0.0],CLOTH);
        if self.mode==Mode::Alone{self.m.broke=true;self.m.hand=self.shot.cue;if self.shot.cue{self.say("CUE BALL DOWN","Put it back where you like")}if (1..16).all(|i|self.b.b[i].on!=On::Table){self.say("TABLE CLEARED","Racking them up again");o.noise.push((Noise::Win,at));self.b=rack(&self.t,&mut self.c);self.m=Match::new(Side::Me)}self.phase=Phase::Rest(0.25);return}
        let s=std::mem::take(&mut self.shot);let w=self.m.judge(&s,&self.b,self.before);let you=me==Side::Me;let mut rest=0.9;
        for q in &w{match *q{
            Word::Won(who)=>{self.his[who.i()]+=1;let g=format!("Games: you {}, him {}",self.his[0],self.his[1]);if who==Side::Me{self.word=Some(("YOU WIN".into(),g,9.0));o.noise.push((Noise::Win,at))}else{self.word=Some(("HE WINS".into(),g,9.0));o.noise.push((Noise::Lose,at))}self.phase=Phase::Over;return}
            Word::Foul(f)=>{let t=match f{Foul::Scratch=>"The cue ball went down",Foul::NoHit=>"No ball was hit",Foul::WrongBall=>"The wrong ball was hit first",Foul::NoRail=>"No ball reached a cushion"};self.say(if you{"FOUL"}else{"HIS FOUL"},&format!("{t}. {}",if you{"He has the cue ball in hand"}else{"You have the cue ball in hand"}));o.noise.push((Noise::Foul,at));rest=1.7}
            Word::Takes(k)=>{let k=if you{k}else{k.other()};self.say(if k==Kind::Solids{"YOU HAVE SOLIDS"}else{"YOU HAVE STRIPES"},if you{"Go on"}else{"He goes on"});rest=1.4}
            Word::Again=>if self.word.is_none(){self.say(if you{"GOOD SHOT"}else{"HE SINKS IT"},if you{"Go on"}else{"He goes on"})},
            Word::Next=>if self.word.is_none(){self.say(if you{"HIS TURN"}else{"YOUR TURN"},"")},
            Word::Rerack=>{self.say("WEAK BREAK","Racked again for the other player");self.b=rack(&self.t,&mut self.c);rest=1.4}}}
        // whoever has only the eight left is told once
        if self.m.over.is_none()&&self.m.mine(&self.b,self.m.turn)==[8]&&self.m.kind[0].is_some()&&w.contains(&Word::Again){self.say("ONLY THE EIGHT",if self.m.turn==Side::Me{"Sink it and you win"}else{"He needs one more"})}
        self.phase=Phase::Rest(rest);
    }
}
/// The game's own pose at a pool table ("There's in game code for actual playing pool already.. we can use that"), measured in the game on 28 Dec 2026. Told from the spot he
/// stands on: the fingers of the left hand lie so far before him, the right hand holds the cue so far behind him and so high over the floor.
const BRIDGE:f32=0.758;
/// The cue in the pose: so far to his right at his own place, so much less a metre ahead; and so high over his left hand.
const ASIDE_OF:[f32;2]=[0.0375,0.0556];const ON_HAND:f32=0.8346;
/// His right shoulder (ahead of his place, over the floor), the upper arm, the forearm down to the palm, and which way both point in the pose (degrees, from ahead over up).
const SHOULDER:[f32;2]=[0.021,1.264];const UPPER:f32=0.3024;const FORE:f32=0.3006;const POINTS:[f32;2]=[177.2,246.7];
/// Where his right hand holds the cue when the tip is at the ball, and how far it goes back for the hardest shot.
const HELD:f32=-0.25;pub const FULL:f32=0.20;
/// The slope of the cue in his hands, and the steepest that still lies on both.
fn flat(k:f32)->f32{0.150f32.min(0.118/(k-BRIDGE))}
fn steep(k:f32)->f32{0.32f32.min(0.118/(k-BRIDGE))}
/// How the right arm turns so that the palm is `f` ahead of his place (behind: negative) and `u` over his floor: two bones in one plane, and a little sideways to stay on the cue.
pub fn arm(f:f32,u:f32)->[f32;3]{
    let round=|a:f32|(a+180.0).rem_euclid(360.0)-180.0;let (x,y)=(f-SHOULDER[0],u-SHOULDER[1]);let l=x.hypot(y).clamp(0.10,UPPER+FORE-0.006);let g=y.atan2(x);
    let b=((UPPER*UPPER+l*l-FORE*FORE)/(2.0*UPPER*l)).clamp(-1.0,1.0).acos();let a=g-b;let c=(l*g.sin()-UPPER*a.sin()).atan2(l*g.cos()-UPPER*a.cos());
    let high=round(a.to_degrees()-POINTS[0]);let fore=round(c.to_degrees()-POINTS[1]-high);let over=0.060+0.00115*fore+0.00262*high-(ASIDE_OF[0]-ASIDE_OF[1]*f);[fore,high,(over*151.5).clamp(-18.0,18.0)]
}
/// His fingers lie this far behind the ball when he can stand so; and the farthest he stands from it, with an extension on the cue.
const SPAN:f32=0.20;const REACH:f32=1.62;
/// What of him is lower than the frame, before him and to his right: the knee, the hips.
const BODY:[[f32;2];4]=[[0.10,-0.20],[0.0,-0.36],[0.0,0.12],[0.0,0.0]];
/// Where he stands bent over the shot, his heading, and how far that is from the ball. Nothing when the ball lies too far in for him or a wall is in the way.
pub fn bend(b:V2,d:V2)->Option<([f32;2],f32,f32)>{
    // the cue does not run straight ahead of him: a little to his left
    let b=[b[0] as f32,b[1] as f32];let (sn,cs)=ASIDE_OF[1].atan().sin_cos();let d=[d[0] as f32*cs+d[1] as f32*sn,d[1] as f32*cs-d[0] as f32*sn];let right=[d[1],-d[0]];let at=|o:[f32;2],f:f32,r:f32|[o[0]+d[0]*f+right[0]*r,o[1]+d[1]*f+right[1]*r];let mut k=BRIDGE+SPAN;
    loop{let o=at(b,-k,-(ASIDE_OF[0]-ASIDE_OF[1]*k));if BODY.iter().all(|p|{let q=at(o,p[0],p[1]);q[0].abs()>OUT_LONG+0.01||q[1].abs()>OUT_WIDE+0.01}){let foot=at(o,-0.70,0.0);return ((ROOM[0]-0.25..=ROOM[1]+0.2).contains(&foot[0])&&(ROOM[2]-0.2..=ROOM[3]+0.2).contains(&foot[1])).then(||(o,d[1].atan2(d[0]),k))}k+=0.02;if k>REACH{return None}}
}
/// Where the other man may wait: the four corners round the table.
const SPOTS:[[f32;2];4]=[[2.05,-1.35],[2.05,1.35],[-2.05,1.35],[-2.05,-1.35]];
/// Where I wait while he plays: off the way round the table.
const ASIDE:[[f32;2];3]=[[-2.30,-2.10],[2.20,-2.40],[-2.35,1.85]];
/// Behind the ball, outside the frame.
fn stand(b:V2,d:V2)->[f32;2]{let mut k=0.62;loop{let p=[(b[0]-d[0]*k) as f32,(b[1]-d[1]*k) as f32];if p[0].abs()>OUT_LONG+0.34||p[1].abs()>OUT_WIDE+0.34||k>4.0{break [p[0].clamp(ROOM[0]+0.15,ROOM[1]),p[1].clamp(ROOM[2],ROOM[3]+0.0)]}k+=0.04}}
/// Up and down again while he holds the button.
pub fn strength(t:f32)->f32{let k=(t/HOUR)%2.0;let k=if k>1.0{2.0-k}else{k};k.clamp(0.0,1.0)}
const HIS:f32=3.45;
/// So long after the stroke the picture stays with him who shot.
const STAYS:f32=0.75;
/// How far his cue is drawn back `t` seconds after he went down on the shot, for a shot of strength p.
fn his_stroke(t:f32,p:f32)->f32{let w=0.05+0.05*p;if t<1.55{0.0}else if t<2.75{let k=(t-1.55)/0.60;w*0.5*(1.0-(k*std::f32::consts::TAU).cos())}else if t<HIS-0.09{FULL*p.max(0.18)*soft((t-2.75)/(HIS-0.09-2.75))}else{let k=((t-(HIS-0.09))/0.09).clamp(0.0,1.0);FULL*p.max(0.18)*(1.0-k*k)-0.030*k}}
pub fn name(b:u8)->String{match b{8=>"eight".into(),n=>format!("{n}")}}
#[cfg(test)]mod tests{
    use super::*;
    const F:f32=1.0/60.0;
    #[test]fn he_is_not_in_the_picture_s_way(){
        let (mut shots,mut before,mut jumps)=(0,0,0);
        for seed in 0..12u64{let mut e=Evening::new(Mode::Versus,seed,FRIEND);let mut old:Option<View>=None;let mut n=0;
            while e.phase!=Phase::Over&&n<60*60*9{n+=1;let mine=e.m.turn==Side::Me;let p=match e.phase{Phase::Place=>Pad{a:n%20==0,..Pad::default()},Phase::Aim=>Pad{a:n%30==0,..Pad::default()},Phase::Draw(t)=>Pad{a:t<0.45,..Pad::default()},_=>Pad::default()};
                let o=e.step(&p,F);if e.wants_thought(){let (t,b,m,k,s)=e.think_about();let mut c=Chance(s);e.thought(choose(&t,&b,&m,Side::Him,k,&mut c))}
                let v=o.view.unwrap();if let Some(w)=old{let d=(v.eye[0]-w.eye[0]).hypot(v.eye[1]-w.eye[1]);if d>0.8{jumps+=1}else{
                    // going on smoothly it keeps away from the shades
                    if v.eye[1].abs()<0.25&&w.eye[1].abs()>=0.25{assert!(v.eye[0].abs()>1.0||v.eye[2]<1.55||v.eye[2]>2.3,"{v:?}")}}}old=Some(v);
                if let Phase::Roll(t)=e.phase{if t>0.9&&!mine{if let Some((h,_,true))=o.him{shots+=1;let (dx,dy)=(h[0]-v.eye[0],h[1]-v.eye[1]);let (ax,ay)=(v.aim[0]-v.eye[0],v.aim[1]-v.eye[1]);let far=dx.hypot(dy);let cos=(dx*ax+dy*ay)/(far*ax.hypot(ay));if far<1.6&&cos>0.80{before+=1}
                    if let Some((m,_,true))=o.me{let (dx,dy)=(m[0]-v.eye[0],m[1]-v.eye[1]);let far=dx.hypot(dy);let cos=(dx*ax+dy*ay)/(far*ax.hypot(ay));assert!(!(far<1.2&&cos>0.80),"I stand before the picture: {m:?} {v:?}");assert!((m[0]-h[0]).hypot(m[1]-h[1])>0.7,"{m:?} {h:?}")}}}}}}
        println!("{shots} pictures of his shots, {before} with him before the camera, {jumps} jumps");assert!(shots>2000&&before*50<shots);
    }
    fn quiet(e:&mut Evening,p:&Pad,n:usize)->Show{let mut o=Show::default();for _ in 0..n{let q=e.step(p,F);let mut m=o.noise;m.extend(q.noise.clone());o=q;o.noise=m;if e.wants_thought(){let (t,b,m,k,s)=e.think_about();let mut c=Chance(s);e.thought(choose(&t,&b,&m,Side::Him,k,&mut c))}}o}
    fn press(e:&mut Evening,p:Pad)->Show{e.step(&Pad::default(),F);e.step(&p,F)}
    const A:Pad=Pad{a:true,lx:0.0,ly:0.0,rx:0.0,ry:0.0,lt:0.0,b:false,x:false,y:false,up:false,down:false,left:false,right:false,mouse:0.0};
    fn shoot(e:&mut Evening,sec:f32)->Show{e.step(&Pad::default(),F);let n=(sec/F) as usize;for _ in 0..n{e.step(&A,F);}quiet(e,&Pad::default(),12)}
    #[test]fn a_break_with_the_button(){
        let mut e=Evening::new(Mode::Versus,7,FRIEND);let o=quiet(&mut e,&Pad::default(),5);assert_eq!(e.phase,Phase::Place);assert!(o.keys.iter().any(|k|k.0==Button::A));press(&mut e,A);assert_eq!(e.phase,Phase::Aim);let o=quiet(&mut e,&Pad::default(),3);assert!(o.cue.is_some()&&!o.lines.is_empty()&&o.spin.is_some());
        let o=shoot(&mut e,HOUR);assert!(matches!(e.phase,Phase::Roll(_)),"{:?}",e.phase);assert!(o.noise.iter().any(|n|matches!(n.0,Noise::Cue(p) if p>0.8)));let o=quiet(&mut e,&Pad::default(),40);assert!(o.noise.iter().any(|n|n.0==Noise::Break),"{:?}",o.noise);
        let mut n=0;while matches!(e.phase,Phase::Roll(_)){quiet(&mut e,&Pad::default(),1);n+=1;assert!(n<60*20)}assert!(e.m.broke);
    }
    #[test]fn whole_games_against_a_lazy_player(){
        // he always takes what lies before him, at half strength
        let mut won=[0;2];for s in 0..6u64{let mut e=Evening::new(Mode::Versus,s,Skill{ideas:12,..FRIEND});let mut n=0u32;
            while e.phase!=Phase::Over{match e.phase{Phase::Place=>{press(&mut e,A);}Phase::Aim=>{if e.m.broke{let mine=e.m.mine(&e.b,Side::Me);if let Some(p)=pots(&e.t,&e.b,&mine).first(){e.aim=p.0[1].atan2(p.0[0])}}let long=if e.m.broke{0.55}else{HOUR};shoot(&mut e,long);}_=>{quiet(&mut e,&Pad::default(),1);}}
                n+=1;assert!(n<60*60*30,"{s} {:?}",e.phase);let h=e.held;let o=e.step(&h,0.0);if let Some(v)=o.view{assert!(v.eye.iter().all(|q|q.is_finite())&&v.eye[2]>0.9&&v.eye[2]<2.75&&v.eye[0]>=ROOM[0]-0.01&&v.eye[1]<=ROOM[3]+0.01,"{v:?} {:?}",e.phase)}
                if let Some((p,_,_))=o.me{let far=if o.bent.is_some(){0.0}else{0.12};assert!(p[0].abs()>OUT_LONG+far||p[1].abs()>OUT_WIDE+far,"{p:?} {:?}",e.phase)}}
            won[e.m.over.unwrap().i()]+=1}println!("lazy player against the friend: {won:?}")}
    #[test]fn he_shoots_when_he_has_got_there_and_nobody_stands_on_the_other(){
        // the other man walks: he is told where to go only when he has thought, and shoots when the host says he is there
        let far=|a:[f32;2],b:[f32;2]|(a[0]-b[0]).hypot(a[1]-b[1]);let mut e=Evening::new(Mode::Versus,12,FRIEND);e.re_rack(Side::Him);e.here=false;let (mut at,mut goal)=([2.05f32,-1.35f32],None);let (mut shots,mut n,mut waited)=(0,0,0.0f32);
        while shots<9{n+=1;assert!(n<60*400,"{:?}",e.phase);let was=e.phase;let hold=e.held;let o=e.step(&if matches!(e.phase,Phase::Aim|Phase::Draw(_))&&n%90<40{A}else if e.phase==Phase::Place&&n%30==0{A}else{Pad{..Pad::default()}},F);let _=hold;
            if e.wants_thought(){let (t,b,m,k,s)=e.think_about();let mut c=Chance(s);e.thought(choose(&t,&b,&m,Side::Him,k,&mut c));assert!(o.him.is_none(),"no place before he has thought")}
            if let Some((p,_,_))=o.him{goal=Some(p)}if let Some(g)=goal{let d=far(at,g);let s=1.3*F;at=if d<=s{g}else{std::array::from_fn(|i|at[i]+(g[i]-at[i])*s/d)};e.here=matches!(e.phase,Phase::Think(_))&&o.him.is_some()&&far(at,g)<0.05}
            if matches!(was,Phase::Think(_)){waited+=F}if matches!((was,e.phase),(Phase::Think(_),Phase::His{..})){assert!(far(at,goal.unwrap())<0.35,"he settles on his line within a step");assert!(waited>1.2);waited=0.0;shots+=1}
            if let (Some((m,_,_)),Some((h,_,_)),Side::Me)=(o.me,o.him,e.m.turn){assert!(far(m,h)>1.0,"{m:?} {h:?} {:?}",e.phase)}
            if e.phase==Phase::Over{e.re_rack(Side::Him)}}
    }
    #[test]fn bent_over_the_shot_he_stands_clear_of_the_table_and_the_cue_runs_through_his_hands(){
        let mut c=Chance(9);let (mut can,mut all)=(0,0);for _ in 0..4000{let b=[(2.0*c.part()-1.0)*1.19,(2.0*c.part()-1.0)*0.58];let a=c.part()*std::f64::consts::TAU;let d=[a.cos(),a.sin()];all+=1;
            let Some((o,h,k))=bend(b,d) else{continue};can+=1;assert!((BRIDGE+SPAN-1e-4..=REACH+0.01).contains(&k));assert!(((a as f32)-h).sin().abs()<0.06&&((a as f32)-h).sin()>0.05,"the cue points a little to his left");let to=[(b[0]-d[0]*k as f64) as f32,(b[1]-d[1]*k as f64) as f32];assert!((o[0]-to[0]).hypot(o[1]-to[1])<0.06);
            assert!(o[0].abs()>OUT_LONG||o[1].abs()>OUT_WIDE,"{o:?}");assert!(o[0]>ROOM[0]&&o[0]<ROOM[1]&&o[1]>ROOM[2]&&o[1]<ROOM[3],"{o:?}")}
        println!("{can} of {all} shots he can be seen at");assert!(can*2>all);
        let mut seen=0;for i in 0..300{let mut e=Evening::new(Mode::Alone,i,FRIEND);e.phase=Phase::Aim;e.b.b[0].p=[(2.0*c.part()-1.0)*1.15,(2.0*c.part()-1.0)*0.55];e.aim=c.part()*6.28;let o=e.step(&Pad::default(),F);let (Some(n),Some(q),Some((at,h,true)))=(o.bent,o.cue,o.me) else{assert!(o.bent.is_none()&&o.me.is_none_or(|m|!m.2));continue};seen+=1;
            // the cue lies on his left hand and runs through his right palm, where the arm's turns put it
            let f=HELD;let on=|f:f32|{let r=ASIDE_OF[0]-ASIDE_OF[1]*f;[at[0]+f*h.cos()+r*h.sin(),at[1]+f*h.sin()-r*h.cos()]};let run=|g:[f32;2]|{let t=((q.tip[0]-g[0])*q.dir[0]+(q.tip[1]-g[1])*q.dir[1])/(q.dir[0].powi(2)+q.dir[1].powi(2));let c=[q.tip[0]-q.dir[0]*t,q.tip[1]-q.dir[1]*t];((c[0]-g[0]).hypot(c[1]-g[1]),q.tip[2]-q.dir[2]*t)};
            let (off,z)=run(on(BRIDGE));assert!(off<0.012&&(z-ON_HAND-n.up).abs()<0.004,"{off} {z} {n:?}");let (off,z)=run(on(f));assert!(off<0.012);let p=palm(n.arm);assert!((p[0]-f).abs()<0.004&&(p[1]+n.up-z).abs()<0.004,"{p:?} {z} {n:?}");assert!(n.arm[0].abs()<75.0&&n.arm[1].abs()<35.0&&n.arm[2].abs()<16.0,"{n:?}");
            let v=o.view.unwrap();let ball=[e.b.b[0].p[0] as f32,e.b.b[0].p[1] as f32,CLOTH];let u:V3=std::array::from_fn(|i|ball[i]-v.eye[i]);let l=(u[0]*u[0]+u[1]*u[1]+u[2]*u[2]).sqrt();assert!(l>1.0&&l<3.2,"{l}");
            // his head is not between the eye and the cue ball
            let head=[at[0]+0.267*h.cos(),at[1]+0.267*h.sin(),1.165];let w:V3=std::array::from_fn(|i|head[i]-v.eye[i]);let s=(w[0]*u[0]+w[1]*u[1]+w[2]*u[2])/(l*l);let off=((w[0]-u[0]*s).powi(2)+(w[1]-u[1]*s).powi(2)+(w[2]-u[2]*s).powi(2)).sqrt();assert!(off>0.11||s<0.0||s>1.0,"{off} {v:?} {at:?}")}
        assert!(seen>120,"{seen}");
    }
    /// Where the palm is when the arm is turned so.
    fn palm(a:[f32;3])->[f32;2]{let (u,l)=((POINTS[0]+a[1]).to_radians(),(POINTS[1]+a[1]+a[0]).to_radians());[SHOULDER[0]+UPPER*u.cos()+FORE*l.cos(),SHOULDER[1]+UPPER*u.sin()+FORE*l.sin()]}
    #[test]fn the_arm_does_what_was_measured(){
        // in the pose itself nothing turns; the measured turns of the forearm come out again
        let a=arm(-0.400,1.003);assert!(a[0].abs()<1.5&&a[1].abs()<1.5&&a[2].abs()<2.0,"{a:?}");for (z,f,u) in [(20.0f32,-0.281f32-0.3006*(3.3f32).to_radians().sin(),1.279f32-0.3006*(3.3f32).to_radians().cos()),(-20.0,-0.281-0.3006*(43.3f32).to_radians().sin(),1.279-0.3006*(43.3f32).to_radians().cos())]{let a=arm(f,u);assert!((a[0]-z).abs()<1.5&&a[1].abs()<1.5,"{a:?} for {z}")}
        // a whole stroke runs smoothly and the hand stays on its way
        let mut was=arm(HELD+0.12,0.965);for i in 0..=80{let f=HELD+0.12-0.33*i as f32/80.0;let u=0.8346+0.150*(BRIDGE-f)+0.004;let a=arm(f,u);let p=palm(a);assert!((p[0]-f).abs()<0.003&&(p[1]-u).abs()<0.003,"{f} {u} {p:?}");if i>0{assert!((0..3).all(|k|(a[k]-was[k]).abs()<4.0),"{was:?} {a:?}")}was=a}
    }
    #[test]fn leaving_and_cancelling(){
        let mut e=Evening::new(Mode::Alone,3,FRIEND);press(&mut e,A);let mut o=e.step(&Pad::default(),F);for _ in 0..20{o=e.step(&A,F)}assert!(o.power.unwrap()>0.1);e.step(&Pad{b:true,..A},F);assert_eq!(e.phase,Phase::Aim);assert!(!e.done);quiet(&mut e,&Pad::default(),2);assert!(e.b.still());press(&mut e,Pad{b:true,..Pad::default()});assert!(e.done);
    }
    #[test]fn the_aim_turns_with_the_stick_and_finely_with_the_trigger(){
        let go=|lt:f32|{let mut e=Evening::new(Mode::Alone,3,FRIEND);press(&mut e,A);quiet(&mut e,&Pad::default(),2);let a=e.aim;for _ in 0..30{e.step(&Pad{rx:1.0,lt,..Pad::default()},F);}a-e.aim};let (x,y)=(go(0.0),go(1.0));println!("half a second of stick: {:.1} and finely {:.2} degrees",x.to_degrees(),y.to_degrees());assert!(x>0.3&&x<1.2&&y>0.02&&y<0.15);
    }
    #[test]fn the_cue_ball_in_hand_stays_free_and_behind_the_line_at_the_break(){
        let mut e=Evening::new(Mode::Versus,9,FRIEND);e.aim=0.0;for _ in 0..200{e.step(&Pad{ly:1.0,..Pad::default()},F);}assert!(e.b.b[0].p[0]<= -e.t.m.half_long*0.5+1e-6);for _ in 0..400{e.step(&Pad{ly:-1.0,lx:1.0,..Pad::default()},F);}let p=e.b.b[0].p;assert!(e.t.inside(p)&&p[0]< -1.0&&p[1]< -0.4,"{p:?}");
    }
    #[test]fn the_cue_never_goes_through_the_frame_or_a_ball(){
        let mut c=Chance(4);let t=Table::new(MEASURE);for i in 0..400{let mut e=Evening::new(Mode::Alone,i,FRIEND);e.phase=Phase::Aim;e.b.b[0].p=[(2.0*c.part()-1.0)*1.15,(2.0*c.part()-1.0)*0.55];e.aim=c.part()*6.28;let mut o=Show::default();e.cue(&mut o);let q=o.cue.unwrap();assert!((q.dir[0].hypot(q.dir[1]).hypot(q.dir[2])-1.0).abs()<1e-4);
            for k in 0..150{let s=k as f32*0.01;let p=[q.tip[0]-q.dir[0]*s,q.tip[1]-q.dir[1]*s,q.tip[2]-q.dir[2]*s];let over=p[0].abs()<t.m.half_long as f32&&p[1].abs()<t.m.half_wide as f32;if !over&&p[0].abs()<OUT_LONG&&p[1].abs()<OUT_WIDE{assert!(p[2]>FRAME+0.002,"{i} {s} {p:?}")}assert!(p[2]>CLOTH)}}
    }
}

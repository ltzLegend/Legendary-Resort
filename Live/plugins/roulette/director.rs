// A round can outlive a seat or a rendered object. Only game time advances it.
#[derive(Clone,Copy)]
struct Clock {prev:Option<u32>,now:u64}
impl Clock{
    const NEW:Self=Self{prev:None,now:0};
    fn update(&mut self,raw:u32)->u64{
        if let Some(last)=self.prev{
            let dt=raw.wrapping_sub(last);
            if dt<0x8000_0000{self.now+=dt as u64;}
        }else{self.now=raw as u64;}
        self.prev=Some(raw);
        self.now
    }
}
#[derive(Clone,Copy)]
struct Round{
    n:u8,due:u64,auto:bool,confirmed:bool,seen_in_sync:bool
}
#[derive(Clone,Copy)]
struct Table{
    t:usize,ball:motion::Ball,history:History,round:Option<Round>,dolly:Option<u8>,
    seated:bool,open:bool,/** in the dealer's hand */held:bool,rng:u32,next:u64,clear:u64,last_hit:Option<u8>,
}
impl Table{
    const fn new(t:usize)->Self{
        Self{t,ball:motion::Ball::new(0),history:History::EMPTY,round:None,dolly:None,seated:false,open:true,held:false,
            rng:[0x41b00707,0xc9e7836b,0x8a120105][t],next:0,clear:0,last_hit:None}
    }
    // Local, independent presentation RNG. No betting, wallet or outcomes for seated players.
    fn draw(&mut self,limit:u32)->u32{
        let mut x=self.rng;
        x^=x<<13;x^=x>>17;x^=x<<5;self.rng=x;
        ((x as u64*limit as u64)>>32) as u32
    }
    fn schedule(&mut self,at:u64,c:&Config){
        self.next=at+c.min_wait as u64+self.draw(c.max_wait-c.min_wait+1) as u64;
    }
    fn arm(&mut self,at:u64){
        self.rng=(self.rng^(at as u32).wrapping_mul(0x9e3779b9)).max(1);
        // Stagger the first spin. Subsequent start-to-start times are 40–60 seconds.
        self.next=at+1500+self.t as u64*3500+self.draw(2800) as u64;
        // others have played here before he came: the board is never empty
        if self.history.len==0{for _ in 0..20{let n=self.draw(if self.t==2{37}else{38}) as u8;self.history.push(n);}}
    }
    fn launch(&mut self,n:u8,ms:u32,at:u64,auto:bool,from:Option<u32>){
        self.ball.spin(self.t,n,at,ms,RPM,from.map(|a|a as f64/1000.));self.held=false;
        self.open=false;self.dolly=None;self.last_hit=None;self.clear=0;
        self.round=Some(Round{n,due:at+ms as u64,auto,confirmed:auto,seen_in_sync:false});
    }
    fn settle(&mut self,now:u64,c:&Config){
        if let Some(r)=self.round{
            if now>=r.due&&r.confirmed{
                if !r.seen_in_sync{self.history.push(r.n);}
                self.dolly=Some(r.n);
                self.last_hit=Some(r.n);
                self.round=None;
                self.clear=if r.auto||!self.seated{r.due+c.show as u64}else{0};
            }
        }
        if self.clear!=0&&now>=self.clear{
            self.dolly=None;self.clear=0;self.open=true;
        }
    }
    fn event(&mut self,e:Event,now:u64,c:&Config)->bool{
        self.settle(now,c);
        match e{
            Event::Open=>{
                // A prior ball can finish physically without publishing an abandoned result.
                self.seated=true;self.open=true;self.dolly=None;self.round=None;
                self.last_hit=None;self.clear=0;
            }
            Event::Take=>{if self.round.is_some()||now<self.ball.rests(){return false}self.held=true;}
            Event::Spin(n,ms,from)=>{self.seated=true;self.launch(n,ms,now,false,from);}
            Event::Result(n)=>{
                if let Some(r)=self.round.as_mut(){
                    if r.auto||r.n!=n{return false}
                    r.confirmed=true;
                }else{return self.last_hit==Some(n)}
            }
            Event::History(h)=>{
                // Authoritative newest-first replacement, including an empty reset.
                // A snapshot after landing and before result can already include the hit.
                if let Some(r)=self.round.as_mut(){
                    r.seen_in_sync=now>=r.due && h.front()==Some(r.n)
                }
                self.history=h;
            }
            Event::Leave=>{
                self.held=false;
                if self.seated{
                    self.seated=false;
                    if let Some(r)=self.round.as_mut(){r.confirmed=true;}
                    if self.dolly.is_some(){self.clear=now+c.show as u64;}
                    self.schedule(now,c);
                }
            }
        }
        self.settle(now,c);true
    }
    fn tick(&mut self,now:u64,visible:bool,c:&Config){
        self.settle(now,c);
        if self.seated{return}
        if !visible||!c.ambient{self.next=0;return}
        if self.next==0{self.arm(now);}
        // The table was open before he came in: the board has its twenty numbers from the first look on.
        if self.history.len==0{for _ in 0..20{let n=self.draw(if self.t==2{37}else{38}) as u8;self.history.push(n)}}
        if now>=self.next && self.round.is_none(){
            let n=self.draw(if self.t==2{37}else{38}) as u8;
            let start=if now-self.next>c.roll as u64{now}else{self.next};
            self.launch(n,c.roll,start,true,None);self.schedule(start,c);
        }
    }
}
fn on_floor(table:usize,pos:V,range:f32)->bool{
    let c=motion::CENTERS[table];
    let (dx,dy,dz)=(pos[0]-c[0],pos[1]-c[1],pos[2]-c[2]);
    dx*dx+dy*dy+dz*dz<=range*range
}
const PER:usize=5;
#[derive(Clone,Copy,Debug,PartialEq)]
struct Pose{key:u64,p:V,yaw:f32,visible:bool}
fn poses(s:&Table,c:&Config,now:u64)->[Option<Pose>;PER]{
    let t=s.t;let mut p=motion::CENTERS[t];let mut ball=s.ball.position(t,now,RPM);
    for j in 0..3{p[j]+=c.offsets[t][j];ball[j]+=c.offsets[t][j];}
    ball[2]+=c.ball;
    let mut v=[None;PER];
    v[0]=Some(Pose{key:KEYS[(t==2) as usize],p,yaw:motion::angle(t,now,RPM),visible:true});
    v[1]=Some(Pose{key:KEYS[2],p:ball,yaw:0.,visible:!s.held});
    let mut spot=motion::dolly(t,s.dolly.unwrap_or(0));
    spot[2]+=c.dolly;
    // at the player's table the dealer's own hand sets the marker (LegendaryFloor41 has it)
    v[2]=Some(Pose{key:KEYS[3],p:spot,yaw:motion::YAW[t],visible:s.dolly.is_some()&&!s.seated});
    if let Some(n)=s.history.front().filter(|_|c.sign){
        for side in 0..2{
            let (p,yaw)=sign::winner(t,side);
            v[3+side]=Some(Pose{key:KEYS[4+n as usize],p,yaw,visible:true});
        }
    }
    v
}

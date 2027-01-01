const ROW:f32=0.120;
const LEAD:u64=420;
const STAGGER:u64=225;
const BRAKE:u64=700;
const BOUNCE:u64=240;
const BLUR:i8=2;
fn d2(a:V,b:V)->f32{(a[0]-b[0])*(a[0]-b[0])+(a[1]-b[1])*(a[1]-b[1])+(a[2]-b[2])*(a[2]-b[2])}
fn wrap(x:f32)->f32{
    let a=x-((x/360.) as i32 as f32)*360.;
    if a<0.{a+360.}else{a}
}
fn signed(x:f32)->f32{wrap(x+180.)-180.}
fn seed(i:usize)->u32{
    let mut x=(i as u32).wrapping_mul(0x9e3779b9)^0x32ac1123;
    x=(x^(x>>16)).wrapping_mul(0x845ec33b);
    x^(x>>16)
}
fn face(id:usize,symbol:u8)->f32{
    360.*symbol as f32/TITLES[STATIONS[id].title].symbols.len() as f32
}
fn ambient_face(id:usize,col:usize,cycle:u64)->f32{
    let faces=TITLES[STATIONS[id].title].symbols.len();
    let n=seed((id*7+col).wrapping_add(1777usize.wrapping_mul(cycle as usize))) as usize;
    face(id,(n%faces) as u8)
}
impl Station{
    fn pos(&self,col:usize,row:i8,c:&Config)->V{
        let dx=col as f32-(self.cols-1)as f32*0.5;
        let y=TITLES[self.title].radius+c.inset;
        let z=if row==BLUR{0.}else{row as f32*ROW}+c.rise;
        core::array::from_fn(|i|self.center[i]+dx*self.across[i]+y*self.back[i]+z*self.up[i])
    }
    fn rot(&self,deg:f32,c:&Config)->V{
        let mut v=[self.pitch,0.,self.yaw];
        v[c.axis]+=c.zero+deg*c.sign;
        for x in &mut v{*x=signed(*x)*if c.radians{core::f32::consts::PI/180.}else{1.}}
        v
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
struct Pose{angle:f32,fast:bool,rows:bool}
impl Pose{
    fn idle(a:f32)->Self{Self{angle:a,fast:false,rows:false}}
}
fn run_angle(age:u64,start:f32,dir:f32)->f32{
    // A 150 ms ramp to 2.5 turns/s. Reduce full cycles before converting to f32.
    let elapsed=if age<150{(age*age) as f32/300.}else{((age-75)%400) as f32};
    wrap(start+dir*0.90*elapsed)
}
fn spin(start:f32,end:f32,age:u64,brake:u64,dir:f32)->Pose{slow(start,end,age,brake,BRAKE,dir)}
/// The same with a stop of `len` ms: a player who does not want to wait stops the reels at once.
fn slow(start:f32,end:f32,age:u64,brake:u64,len:u64,dir:f32)->Pose{
    if age<brake {
        return Pose{angle:run_angle(age,start,dir),fast:age>=140,rows:false}
    }
    let t=age-brake;
    if t<len{
        let a=run_angle(brake,start,dir);
        let least=270.*len as f32/BRAKE as f32;
        let delta=wrap((end-a)*dir-least)+least;
        let u=t as f32/len as f32;
        // Hermite curve matches the running speed at entry and comes to rest exactly on the face.
        let distance=delta*u*u*(3.-2.*u)+0.90*len as f32*u*(1.-u)*(1.-u);
        return Pose{angle:wrap(a+dir*distance),fast:t<195*len/BRAKE,rows:false}
    }
    let x=t-len;
    let bounce=match x{
        0..=56=>4.*x as f32/56.,
        57..=152=>4.-5.20*(x-56)as f32/96.,
        153..BOUNCE=>-1.20*(BOUNCE-x)as f32/88.,
        _=>0.
    };
    Pose{angle:wrap(end+dir*bounce),rows:true,fast:false}
}
#[derive(Clone,Copy)]
struct Focus{station:usize,since:u64,delay:u64,start:[f32;5],target:Option<Cells>,
    /// When each reel begins to slow down and for how long, in ms since the start, where the sender said when it rests.
    own:Option<[(u64,u64);5]>,
    /// Cells that turn by themselves: since when, for how long, which stay, and what they showed before.
    again:Option<(u64,u64,[[bool;5];3],Cells)>,
    /// The player stopped the reels by hand: when, and how each one stood.
    snap:Option<(u64,[f32;5])>,
    /// He has sat down and not played yet: the faces the reels come to rest on.
    seat:Option<[f32;5]>,
    /// He has stood up. The machine keeps showing what it stopped on until he is away or plays another one.
    left:bool}
const IDLE:Focus=Focus{station:NONE,since:0,delay:0,start:[0.;5],target:None,own:None,again:None,snap:None,seat:None,left:false};
/// The shortest stop of a reel.
const SNAP:u64=170;
impl Focus{
    /// When this reel begins to slow down, and for how long.
    fn stop(&self,col:usize)->(u64,u64){self.own.map_or((self.delay+STAGGER*col as u64,BRAKE),|o|o[col])}
    /// This reel was still moving when the player stopped them all: since when, and from which angle.
    fn snapped(&self,col:usize)->Option<(u64,f32)>{
        let (at,from)=self.snap?;let (brake,len)=self.stop(col);
        (self.since+brake+len>at).then_some((at,from[col]))
    }
    /// One cell of the window that turns by itself.
    fn cell(&self,id:usize,col:usize,row:i8,t:u64,c:&Config)->Pose{
        let Some(grid)=self.target else{return Pose::idle(0.)};
        let r=(1-row) as usize;let end=face(id,grid[r][col]);
        let Some((since,ms,stay,was))=self.again else{return Pose{angle:end,fast:false,rows:true}};
        if stay[r][col]{return Pose{angle:end,fast:false,rows:true}}
        let len=(ms*3/5).clamp(SNAP,BRAKE);
        Pose{fast:false,rows:true,..slow(face(id,was[r][col]),end,t.saturating_sub(since),ms.saturating_sub(len),len,c.dir)}
    }
    fn pose(&self,id:usize,col:usize,t:u64,c:&Config)->Pose{
        if self.station==id{
            let age=t.saturating_sub(self.since);
            return match self.target{
                Some(_) if self.again.is_some()=>self.cell(id,col,0,t,c),
                Some(grid) if self.snapped(col).is_some()=>{
                    let (at,from)=self.snapped(col).unwrap_or((0,0.));let end=face(id,grid[1][col]);
                    let t=self.since+age-at;
                    if t<SNAP{let u=1.-t as f32/SNAP as f32;Pose{angle:wrap(from+c.dir*wrap((end-from)*c.dir)*(1.-u*u*u)),fast:false,rows:false}}
                    else{slow(end,end,BRAKE+t-SNAP,0,BRAKE,c.dir)}
                }
                Some(grid)=>{let (brake,len)=self.stop(col);slow(self.start[col],face(id,grid[1][col]),age,brake,len,c.dir)}
                None if self.seat.is_some()=>{
                    let end=self.seat.unwrap_or([0.;5])[col];
                    // Once at rest the three rows stand flat in the window, as after a game: a drum alone shows the lower one squashed.
                    if self.start[col]==end{Pose{rows:true,..Pose::idle(end)}}else{slow(self.start[col],end,age,0,BRAKE,c.dir)}
                }
                None=>Pose{angle:run_angle(age,self.start[col],c.dir),fast:age>=140,rows:false}
            }
        }
        if !c.ambient{return Pose::idle(ambient_face(id,col,0))}
        // A deterministic phase per station, independent of script scheduling or LOD arrival.
        let (cycle,age,brake)=Self::phase(id,col,t);
        let end=ambient_face(id,col,cycle+1);
        if age>=brake+BRAKE+BOUNCE{return Pose::idle(end)}
        spin(ambient_face(id,col,cycle),end,age,brake,c.dir)
    }
    fn phase(id:usize,col:usize,t:u64)->(u64,u64,u64){
        let h=seed(id);
        let period=10800+(h%11730) as u64;
        let offset=t+(h as u64>>9)%period;
        (offset/period,offset%period,1620+(h%1345)as u64+STAGGER*col as u64)
    }
    /// The same machine from further away: its reels rest, and change when the turning ones would have stopped.
    fn rest(&self,id:usize,col:usize,t:u64,c:&Config)->f32{
        if !c.ambient{return ambient_face(id,col,0)}
        let (cycle,age,brake)=Self::phase(id,col,t);
        ambient_face(id,col,if age>=brake+BRAKE{cycle+1}else{cycle})
    }
    fn receive(&mut self,id:usize,msg:Action,now:u64,c:&Config){
        if msg==Action::Leave{if id==self.station{self.left=true}return}
        if msg==Action::Sit{
            if self.station==id{self.left=false;return}
            let (mut start,mut seat)=([0.;5],[0.;5]);
            for j in 0..STATIONS[id].cols{
                let (cycle,age,brake)=Self::phase(id,j,now);
                start[j]=self.pose(id,j,now,c).angle;seat[j]=start[j];
                if c.ambient&&age<brake+BRAKE+BOUNCE{seat[j]=ambient_face(id,j,cycle+1);if age>=brake+BRAKE{start[j]=seat[j]}}
            }
            *self=Focus{station:id,since:now,start,seat:Some(seat),..IDLE};
            return
        }
        if let Action::Stop(grid)=msg{
            if self.station==id && self.target.is_none() && self.seat.is_none(){
                self.delay=now.saturating_sub(self.since).max(LEAD);
                self.target=Some(grid);self.own=None;
                return
            }
            if self.station!=NONE&&self.station!=id&&!self.left{return}
            if self.target==Some(grid){return}
        }
        if let Action::Rest(grid,at)=msg{
            if self.station!=NONE&&self.station!=id&&!self.left{return}
            if self.station==id&&self.target==Some(grid)&&self.again.is_none(){
                // he does not want to wait: every reel that still turns goes to its place at once
                if self.snap.is_none()&&at.iter().all(|&a|a<SNAP as u16){
                    let mut from=[0.;5];
                    for j in 0..STATIONS[id].cols{from[j]=self.pose(id,j,now,c).angle}
                    self.snap=Some((now,from));
                }
                return
            }
            if self.station!=id||self.target.is_some()||self.seat.is_some(){
                // a stop without a spin: the reels start now
                let mut start=[0.;5];
                for j in 0..STATIONS[id].cols{start[j]=self.pose(id,j,now,c).angle}
                *self=Focus{station:id,since:now,start,..IDLE};
            }
            let age=now.saturating_sub(self.since);
            let mut own=[(0,0);5];
            for j in 0..STATIONS[id].cols{
                let len=(at[j] as u64).clamp(SNAP,BRAKE);
                own[j]=(age+(at[j] as u64).saturating_sub(len),len);
            }
            self.own=Some(own);self.target=Some(grid);self.delay=own[0].0;
            return
        }
        if let Action::Again(grid,stay,ms)=msg{
            if self.station!=NONE&&self.station!=id&&!self.left{return}
            // what the window shows now is what the cells turn away from
            let was=match (self.station==id,self.target){(true,Some(g))=>g,_=>grid};
            *self=Focus{station:id,since:now,start:self.start,target:Some(grid),again:Some((now,ms.max(SNAP as u16) as u64,stay,was)),..IDLE};
            return
        }
        let mut start=[0.;5];
        for j in 0..STATIONS[id].cols{start[j]=self.pose(id,j,now,c).angle}
        *self=Focus{station:id,since:now,delay:LEAD,start,target:if let Action::Stop(g)=msg{Some(g)}else{None},..IDLE};
    }
}
#[derive(Clone,Copy)]
struct Clock{last:u32,total:u64}
impl Clock{
    fn stamp(&mut self,now:u32)->u64{
        self.total+=now.wrapping_sub(self.last) as u64;
        self.last=now;
        self.total
    }
}


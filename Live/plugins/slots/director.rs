// Static storage only. Pending, visible, hidden and deleting handles all count toward MAX.
#[derive(Clone,Copy)]
struct Selection{ids:[usize;CABINETS],n:usize}
const NO_STATIONS:Selection=Selection{ids:[NONE;CABINETS],n:0};
impl Selection{
    fn insert(&mut self,id:usize,player:V){
        let d=d2(STATIONS[id].center,player);
        let mut i=0;
        while i<self.n{
            let prior=self.ids[i];
            let other=d2(STATIONS[prior].center,player);
            if other>d||(other==d&&prior>id){break}
            i+=1
        }
        if i==CABINETS{return}
        self.n=(self.n+1).min(CABINETS);
        for j in (i+1..self.n).rev(){self.ids[j]=self.ids[j-1]}
        self.ids[i]=id
    }
    fn near(&self,player:V)->Self{
        let mut picked=NO_STATIONS;
        for (id,s) in STATIONS.iter().enumerate(){
            let d=d2(s.center,player);
            if d<=COME||(d<=STAY&&self.ids[..self.n].contains(&id)){picked.insert(id,player)}
        }
        picked
    }
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
struct Place{station:usize,col:usize,row:i8}
const VOID:Place=Place{station:NONE,col:0,row:0};
impl Place{
    fn index(self)->usize{STATIONS[self.station].title*2+(self.row==BLUR) as usize}
}
#[derive(Clone,Copy)]
struct Want{place:Place,angle:f32,show:bool}
const NO_WANT:Want=Want{place:VOID,angle:0.,show:false};
/// Where a place's entry stands in a list, one more than its number; 0 = nowhere. Looking through three hundred entries for
/// each of three hundred reels, five times a picture, took longer than everything else here together.
struct Book([[[u16;4];5];STATIONS.len()]);
const EMPTY_BOOK:Book=Book([[[0;4];5];STATIONS.len()]);
impl Book{
    fn cell(&mut self,p:Place)->Option<&mut u16>{self.0.get_mut(p.station)?.get_mut(p.col)?.get_mut(row_of(p.row))}
    fn at(&self,p:Place)->Option<usize>{(*self.0.get(p.station)?.get(p.col)?.get(row_of(p.row))? as usize).checked_sub(1)}
}
fn row_of(r:i8)->usize{match r{0=>0,1=>1,-1=>2,_=>3}}
struct Plan{w:[Want;MAX],n:usize,book:Book}
impl Plan{
    fn add(&mut self,id:usize,col:usize,row:i8,angle:f32,show:bool){
        if self.n==MAX{return}
        let place=Place{station:id,col,row};let n=self.n as u16+1;
        if let Some(c)=self.book.cell(place){if *c==0{*c=n}}
        self.w[self.n]=Want{place,angle,show};
        self.n+=1;
    }
    fn get(&self,p:Place)->Option<Want>{
        self.book.at(p).map(|i|self.w[i])
    }
    fn wipe(&mut self){
        for i in 0..self.n{let p=self.w[i].place;if let Some(c)=self.book.cell(p){*c=0}}
        self.n=0;
    }
    fn prepare(&mut self,sel:Selection,f:&Focus,t:u64,c:&Config){
        self.wipe();
        let id=f.station;
        // Prioritise the seated player. Keep a full sharp set even when showing blur.
        if sel.ids[..sel.n].contains(&id){
            let n=STATIONS[id].cols;
            for j in 0..n{self.add(id,j,0,f.pose(id,j,t,c).angle,true)}
            if c.blur{
                for j in 0..n{
                    let p=f.pose(id,j,t,c);
                    let (brake,len)=f.stop(j);
                    if f.again.is_none()&&f.snap.is_none()&&(f.target.is_none()||t.saturating_sub(f.since)<brake+195*len/BRAKE){
                        self.add(id,j,BLUR,p.angle,p.fast)
                    }
                }
            }
            // Pre-stage both result rows during the spin. Show a matched pair
            // together at that column's stop, even if the model loader is slow.
            for j in 0..n{
                let p=f.pose(id,j,t,c);
                for row in [1,-1]{
                    if f.again.is_some(){let q=f.cell(id,j,row,t,c);self.add(id,j,row,q.angle,true);continue}
                    let angle=if let Some(grid)=f.target{
                        face(id,grid[(1-row) as usize][j])+signed(p.angle-face(id,grid[1][j]))
                    }else if f.seat.is_some(){
                        // what the drum itself has above and below: the next face stands over the one in the middle
                        wrap(p.angle+row as f32*360./TITLES[STATIONS[id].title].symbols.len() as f32)
                    }else{0.};
                    self.add(id,j,row,angle,p.rows)
                }
            }
        }
        for (k,&s) in sel.ids[..sel.n].iter().enumerate(){
            if s==id{continue}
            for j in 0..STATIONS[s].cols{self.add(s,j,0,if k<MOVING{f.pose(s,j,t,c).angle}else{f.rest(s,j,t,c)},true)}
        }
        // Spare capacity goes to whole ambient blur sets, closest first.
        if !c.blur||!c.ambient{return}
        for &s in &sel.ids[..sel.n.min(MOVING)]{
            if s==id{continue}
            let n=STATIONS[s].cols;
            if self.n+n>MAX{continue}
            // They stay, unseen between two spins. Made anew for every spin they cost the game up to 31 ms in one picture, three
            // times a second in the middle of the floor (23 Dec 2026).
            for j in 0..n{
                let p=f.pose(s,j,t,c);
                self.add(s,j,BLUR,p.angle,p.fast)
            }
        }
    }
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
#[repr(C,align(16))]
struct Id(u64,u64);
const NULL:Id=Id(0,0);
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
enum Stage{Free,Pending,New,Ready,Retiring}
#[derive(Clone,Copy)]
struct Slot{place:Place,stage:Stage,key:u64,id:Id,visible:bool,rot:V,point:V,order:u64}
const FREE:Slot=Slot{place:VOID,stage:Stage::Free,key:0,id:NULL,visible:false,rot:[999.;3],point:[9999.;3],order:99};
#[derive(Clone,Copy)]
struct Request{key:u64,retry:u64}
const EMPTY_REQ:Request=Request{key:0,retry:0};
struct Runtime{
    /// Which slot stands at a place (one that is pending or on its way out counts too), and whether every wish has one.
    stands:Book,complete:bool,
    config:Config,clock:Clock,focus:Focus,selection:Selection,plan:Plan,slots:[Slot;MAX],
    valid:[bool;MAX],requests:[Request;44],issued:u32,frame:u32,turn:usize,
}
const INITIAL:Runtime=Runtime{
    stands:EMPTY_BOOK,complete:false,
    config:DEFAULT,clock:Clock{last:0,total:0},focus:IDLE,selection:NO_STATIONS,
    plan:Plan{w:[NO_WANT;MAX],n:0,book:EMPTY_BOOK},slots:[FREE;MAX],valid:[false;MAX],requests:[EMPTY_REQ;44],issued:0,frame:0,turn:0
};
// A missing or recycled handle is distinct from an inconclusive SDK read.
trait Host{
    fn ours(&mut self,id:Id,key:u64)->Option<bool>;
    fn hide(&mut self,id:Id,hide:bool);
    fn setup(&mut self,id:Id,p:V);
    fn rotate(&mut self,id:Id,rot:V,order:u64);
    fn destroy(&mut self,id:Id);
    fn request(&mut self,k:u64)->bool;
    fn loaded(&mut self,k:u64)->bool;
    fn release(&mut self,k:u64);
}
#[derive(Clone,Copy)]
struct Job{slot:usize,key:u64,at:V}
impl Runtime{
    fn event(&mut self,raw:&[u8],at:u32)->bool{
        let Some((id,msg))=parse_event(raw)else{return false};
        let t=self.clock.stamp(at);
        self.focus.receive(id,msg,t,&self.config);true
    }
    fn begin(&mut self,h:&mut impl Host,frame:u32)->Option<Job>{
        if self.frame!=frame{self.frame=frame;self.issued=0}
        if self.issued>=PACE||self.complete{return None}
        let i=self.slots.iter().position(|s|s.stage==Stage::Free)?;
        for v in &self.plan.w[..self.plan.n]{
            let p=v.place;
            if self.stands.at(p).is_some(){continue}
            let k=self.config.keys[p.index()];
            let req=self.requests[p.index()];
            if req.key!=k||req.retry>self.clock.total||!h.loaded(k){continue}
            self.slots[i]=Slot{place:p,stage:Stage::Pending,key:k,..FREE};
            if let Some(c)=self.stands.cell(p){*c=i as u16+1}
            self.issued+=1;
            return Some(Job{slot:i,key:k,at:STATIONS[p.station].pos(p.col,p.row,&self.config)})
        }
        None
    }
    fn finish(&mut self,job:Job,id:Id){
        let n=job.slot;
        if id==NULL||self.slots.iter().any(|s|s.id==id){
            self.requests[self.slots[n].place.index()].retry=self.clock.total+900;
            if let Some(c)=self.stands.cell(self.slots[n].place){*c=0}
            self.slots[n]=FREE;
        }else{
            self.slots[n].id=id;
            self.slots[n].stage=Stage::New;
        }
    }
    fn tick(&mut self,h:&mut impl Host,pos:Option<V>,now:u32){
        let t=self.clock.stamp(now);
        self.turn=self.turn.wrapping_add(1);
        let c=&self.config;
        self.selection=match pos{
            Some(p) if c.enabled&&p.iter().all(|x|x.is_finite()&&x.abs()<100000.)=>self.selection.near(p),
            _=>NO_STATIONS
        };
        if !c.enabled||pos.is_none(){self.focus=IDLE}
        if self.focus.left&&!self.selection.ids[..self.selection.n].contains(&self.focus.station){self.focus=IDLE}
        self.plan.prepare(self.selection,&self.focus,t,c);
        let mut demand=[false;44];
        for w in &self.plan.w[..self.plan.n]{demand[w.place.index()]=true}
        for (i,q) in self.requests.iter_mut().enumerate(){
            if q.key!=0&&(!demand[i]||q.key!=c.keys[i]){
                if self.slots.iter().any(|s|s.stage==Stage::Pending&&s.key==q.key){continue}
                h.release(q.key);*q=EMPTY_REQ;
            }
            if q.key==0&&demand[i]&&t>=q.retry{
                let k=c.keys[i];
                if h.request(k){q.key=k}else{q.retry=t+1600}
            }
        }
        for (i,s) in self.slots.iter_mut().enumerate(){
            self.valid[i]=false;
            if matches!(s.stage,Stage::Free|Stage::Pending){continue}
            // three questions to the game: at once for a new reel, now and then for one that rests
            if s.stage==Stage::Ready&&(i+self.turn)%LOOK!=0&&c.keys[s.place.index()]==s.key&&self.plan.get(s.place).is_some()&&s.point==STATIONS[s.place.station].pos(s.place.col,s.place.row,c){self.valid[i]=true;continue}
            match h.ours(s.id,s.key){
                None=>continue, Some(false)=>{if let Some(c)=self.stands.cell(s.place){*c=0}*s=FREE;continue}, Some(true)=>()
            }
            let p=s.place;
            if s.stage==Stage::Retiring||c.keys[p.index()]!=s.key||self.plan.get(p).is_none(){
                h.hide(s.id,true);h.destroy(s.id);s.visible=false;s.stage=Stage::Retiring;continue
            }
            let at=STATIONS[p.station].pos(p.col,p.row,c);
            if s.stage==Stage::New||s.point!=at{
                h.hide(s.id,true);h.setup(s.id,at);
                s.visible=false;s.point=at;s.rot=[999.;3];s.stage=Stage::Ready
            }
            self.valid[i]=true;
        }
        self.complete=self.plan.w[..self.plan.n].iter().all(|w|self.stands.at(w.place).is_some());
        for i in 0..MAX{
            if !self.valid[i]{continue}
            let p=self.slots[i].place;
            let Some(w)=self.plan.get(p)else{continue};
            let ready=|row|self.stands.at(Place{row,..p}).is_some_and(|j|self.valid[j]);
            let visible=w.show&&match p.row{
                0=>!(self.plan.get(Place{row:BLUR,..p}).is_some_and(|bl|bl.show)&&ready(BLUR)),
                BLUR=>true,
                _=>ready(-p.row)&&ready(0)
            };
            let s=&mut self.slots[i];
            if visible{
                let rot=STATIONS[p.station].rot(w.angle,c);
                if rot!=s.rot||s.order!=c.order{
                    h.rotate(s.id,rot,c.order);s.rot=rot;s.order=c.order;
                }
            }
            if visible!=s.visible{h.hide(s.id,!visible);s.visible=visible}
        }
    }
    fn cleanup(&mut self,h:&mut impl Host){
        for s in &mut self.slots{
            if s.id!=NULL&&h.ours(s.id,s.key)==Some(true){
                h.hide(s.id,true);h.destroy(s.id);
            }
            if let Some(c)=self.stands.cell(s.place){*c=0}
            *s=FREE
        }
        for r in &mut self.requests{
            if r.key!=0{h.release(r.key)}
            *r=EMPTY_REQ
        }
        self.plan.wipe();self.complete=false;self.selection=NO_STATIONS;self.focus=IDLE;
    }
}


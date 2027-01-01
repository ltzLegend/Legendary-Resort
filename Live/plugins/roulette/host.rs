// One permanent address per role. A pending spawn occupies its slot until the
// SDK returns, even if the table streamed out or its winner changed meanwhile.
const WORKERS:usize=2;
const N:usize=3*PER;
#[derive(Clone,Copy,PartialEq,Eq)]
#[repr(C,align(16))]
struct Id(u64,u64);
const NULL:Id=Id(0,0);
#[derive(Clone,Copy)]
struct Slot{
    want:Option<Pose>,applied:Option<Pose>,key:u64,id:Id,
    requested:bool,pending:bool,ready_by:u64,retry:u64,audit:u64
}
const FREE:Slot=Slot{want:None,applied:None,key:0,id:NULL,requested:false,pending:false,ready_by:0,retry:0,audit:0};
impl Slot{
    fn release(&mut self){
        if self.requested{Game.release(self.key);self.requested=false;}
    }
    fn retire(&mut self){
        if self.id!=NULL && Game.ours(self.id,self.key)==Some(true){
            Game.hide(self.id,true);Game.destroy(self.id);
        }
        self.release();*self=FREE;
    }
    fn sync(&mut self,want:Option<Pose>,now:u64){
        if self.pending{self.want=want;return}
        if self.key!=0 && want.map(|x|x.key)!=Some(self.key){self.retire();}
        self.want=want;
        let Some(p)=want else{return};
        if self.id==NULL || (self.applied==want && now<self.audit){return}
        match Game.ours(self.id,self.key){
            Some(true)=>{},
            Some(false)=>{self.release();*self=FREE;return}
            None=>return
        }
        // Verify every move. Audit stationary props only twice a second.
        self.audit=now+500;
        let before=self.applied;
        if !p.visible && before.is_some_and(|q|q.visible){Game.hide(self.id,true);}
        if before.is_none(){Game.setup(self.id,p.p);}
        else if before.is_some_and(|q|q.p!=p.p){Game.move_exact(self.id,p.p);}
        if before.map(|q|q.yaw)!=Some(p.yaw){Game.rotate(self.id,[0.,0.,p.yaw],2);}
        if p.visible && !before.is_some_and(|q|q.visible){Game.hide(self.id,false);}
        self.applied=want;
    }
}
struct Runtime{
    tables:[Table;3],slots:[Slot;N],clock:Clock,config:Config,active:[bool;3],refresh_ticks:i64,
    /// what the number boards were told last, and when
    told:[(History,bool,u64);3],
}
impl Runtime{
    fn update(&mut self,t:u32,position:Option<V>,start:i64){
        let now=self.clock.update(t);
        for i in 0..3{
            // A short pre-roll gives spawnObject time to finish on approach.
            let active=self.config.enabled && position.is_some_and(|p|on_floor(i,p,if self.active[i]{50.}else{48.}));
            self.active[i]=active;
            let s=&mut self.tables[i];
            s.tick(now,active,&self.config);
            let targets=if active{poses(s,&self.config,now)}else{[None;PER]};
            for (j,p) in targets.into_iter().enumerate(){self.slots[i*PER+j].sync(p,now);}
        }
        // The number boards stand on the tables as real things since 24 Dec 2026 (LegendaryVenues114): they are told what fell, at every
        // change and again now and then for whoever starts later. Nothing is drawn over the picture (sign 0).
        for i in 0..3{
            if !self.active[i]{continue}
            let s=&self.tables[i];
            if self.told[i].0==s.history&&self.told[i].1==s.open&&now<self.told[i].2{continue}
            self.told[i]=(s.history,s.open,now+2500);
            let mut m=Text::new();m.s(b"{\"t\":");m.u(i as u64);m.s(b",\"open\":");m.u(s.open as u64);m.s(b",\"n\":[");
            for k in 0..s.history.len.min(20){if k>0{m.s(b",")}m.u(s.history.nums[k] as u64);}
            m.s(b"]}");
            unsafe{eventEmit(c"legendary.wheelboard".as_ptr(),m.b.as_ptr().cast());}
        }
        for i in 0..3{let s=&self.tables[i];sign::seated(i,&s.history,s.open,self.active[i]&&self.config.sign&&s.seated,t)}
        // Do the physical simulation first. After 135 us, later signs keep
        // their current texture or defer expensive changes to their next turn.
        // Rotate priority in game time so even a distant face gets refreshed.
        for k in 0..3{
            let i=(k+(t/53) as usize)%3;
            if self.active[i]&&self.config.sign&&!self.tables[i].seated{
                let s=&self.tables[i];
                sign::draw(i,&s.history,s.open,t,k==0||qpc()-start<self.refresh_ticks);
            }else{sign::hide(i);}
        }
    }
    fn acquire(&mut self)->Option<usize>{
        let now=self.clock.now;
        // All tables get wheels and balls before more expensive sign changes.
        for j in 0..PER{
            for i in 0..3{
                let k=i*PER+j;
                let s=&mut self.slots[k];
                if s.pending||s.id!=NULL||s.retry>now{continue}
                let Some(p)=s.want else{continue};
                if !s.requested{
                    if !Game.request(p.key){s.retry=now+2000;continue}
                    s.key=p.key;s.requested=true;s.ready_by=now+900;
                }
                // The 41Q host sometimes reports loaded=false for a valid loose prop.
                // The SDK can finish that streaming request on a separate script fiber.
                if now<s.ready_by&&!Game.loaded(s.key){continue}
                let (mut count,mut limit)=(-1,-1);
                if unsafe{scriptSpawnCount(2,&mut count,&mut limit)}==0||count<0||limit<0||(limit>0&&count>=limit){
                    return None
                }
                s.pending=true;return Some(k)
            }
        }
        None
    }
}
#[link(name="kernel32")]
extern "system"{
    fn QueryPerformanceCounter(t:*mut i64)->i32;
    fn QueryPerformanceFrequency(hz:*mut i64)->i32;
}
fn qpc()->i64{let mut t=0;unsafe{QueryPerformanceCounter(&mut t);}t}
/// A short line for another plugin, always closed by a zero.
struct Text{b:[u8;176],n:usize}
impl Text{
    fn new()->Self{Self{b:[0;176],n:0}}
    fn s(&mut self,t:&[u8]){for &c in t{if self.n<175{self.b[self.n]=c;self.n+=1;}}}
    fn u(&mut self,mut v:u64){
        let mut d=[0u8;20];let mut l=0;
        loop{d[l]=b'0'+(v%10) as u8;l+=1;v/=10;if v==0||l==20{break}}
        while l>0{l-=1;self.s(&[d[l]]);}
    }
}
struct Shared<T>(UnsafeCell<T>);
// Only the serial ViceHook script dispatcher handles state, subscriptions and unload.
// No borrows across yielding functions. The I/O worker uses its own atomic mailbox.
unsafe impl<T> Sync for Shared<T>{}
static STATE:Shared<Runtime>=Shared(UnsafeCell::new(Runtime{
    tables:[Table::new(0),Table::new(1),Table::new(2)],slots:[FREE;N],
    clock:Clock::NEW,config:DEFAULT,active:[false;3],refresh_ticks:0,told:[(History::EMPTY,false,0);3]
}));
static PENDING:[Shared<Id>;WORKERS]=[const{Shared(UnsafeCell::new(NULL))};WORKERS];
static JOBS:[Shared<usize>;WORKERS]=[const{Shared(UnsafeCell::new(N))};WORKERS];
static SUB:Shared<i32>=Shared(UnsafeCell::new(0));
static MODULE:AtomicPtr<c_void>=AtomicPtr::new(null_mut());
extern "C" fn receive(_: *const c_char,j:*const c_char,_:Module){
    if j.is_null(){return}
    let mut n=0;
    while n<=1024&&unsafe{j.add(n).read()}!=0{n+=1}
    if n>1024{return}
    let Some((i,e))=parse(unsafe{core::slice::from_raw_parts(j.cast::<u8>(),n)}) else{
        note(c"[Roulette47] invalid table, event or pocket");return
    };
    if let Some(t)=read::<u32>(TIMER,&[]){
        let r=unsafe{&mut *STATE.0.get()};
        let now=r.clock.update(t);
        if !r.tables[i].event(e,now,&r.config){note(c"[Roulette47] stale or mismatched result");}
        // a guest sits down: where the ball is, so that the dealer can take it
        if e==Event::Open{
            let b=&r.tables[i].ball;let mut m=Text::new();
            m.s(b"{\"id\":\"");m.s([&b"07"[..],b"08",b"T01"][i]);m.s(b"\",\"n\":");m.u(b.number() as u64);m.s(b",\"ms\":");m.u(b.rests().saturating_sub(now));m.s(b"}");
            unsafe{eventEmit(c"legendary.wheel".as_ptr(),m.b.as_ptr().cast());}
        }
    }
}
extern "C" fn unload(){unsafe{
    let sub=SUB.0.get().replace(0);
    if sub>0{eventUnsubscribe(sub);}
    let r=&mut *STATE.0.get();
    for w in 0..WORKERS{
        let k=JOBS[w].0.get().replace(N);
        let id=PENDING[w].0.get().replace(NULL);
        if k<N&&id!=NULL{r.slots[k].id=id;}
    }
    for slot in &mut r.slots{slot.retire();}
    sign::unload();
}}
extern "C" fn worker<const I:usize>(){unsafe{
    loop{
        if SUB.0.get().read()>0{
            let claim={
                let r=&mut *STATE.0.get();
                r.acquire().map(|k|(k,r.slots[k].key,r.slots[k].want.unwrap().p))
            };
            if let Some((k,key,[x,y,_]))=claim{
                JOBS[I].0.get().write(k);
                let out=PENDING[I].0.get();
                let ok=spawnObject(key,Xyz(x,y,-8.,0.),out);
                let id=out.replace(NULL);
                JOBS[I].0.get().write(N);
                let r=&mut *STATE.0.get();
                let slot=&mut r.slots[k];
                slot.release();slot.pending=false;
                if id!=NULL{
                    slot.id=id;
                    if Game.ours(id,key)==Some(true){Game.hide(id,true);}
                }
                if ok==0||id==NULL||slot.want.map(|p|p.key)!=Some(key){
                    slot.retire();slot.retry=r.clock.now+500;
                }
            }
        }
        scriptWait(0);
    }
}}
extern "C" fn main(){unsafe{
    if getGameVersion()!=1794606036||getHookVersion()<0x001700||IDS.iter().any(|&n|nativeExists(n)==0){
        note(c"[Roulette47] needs 41Q, ViceHook 0.23 and the object natives");
        loop{scriptWait(10000)}
    }
    if parse_config(CONFIG_BYTES,&mut (*STATE.0.get()).config).is_err(){
        note(c"[Roulette47] invalid built-in config");loop{scriptWait(10000)}
    }
    let id=eventSubscribe(MODULE.load(Ordering::Acquire),c"legendary.roulette".as_ptr(),receive,null_mut());
    if id<=0{note(c"[Roulette47] event subscription unavailable");loop{scriptWait(10000)}}
    let mut hz=0;
    QueryPerformanceFrequency(&mut hz);
    (*STATE.0.get()).refresh_ticks=hz*135/1_000_000;
    SUB.0.get().write(id);
    note(c"[Roulette47] subscribed legendary.roulette");
    loop{
        let start=qpc();
        let idle={
            let r=&mut *STATE.0.get();
            match reload::poll(&mut r.config){
                Some(Ok(()))=>note(c"[Roulette47] settings applied"),
                Some(Err(_))=>note(c"[Roulette47] settings rejected, keeping last valid values"),
                _=>{}
            }
            if let Some(t)=read::<u32>(TIMER,&[]){r.update(t,player(),start);}
            !r.active.contains(&true)
        };
        scriptWait(if idle{80}else{0});
    }
}}
#[no_mangle]
pub extern "system" fn DllMain(m:Module,reason:u32,_:Module)->i32{
    unsafe{match reason{
        1=>{
            MODULE.store(m,Ordering::Release);
            unloadHandlerRegister(m,unload);
            scriptRegister(m,main);
            for s in [worker::<0> as Fiber,worker::<1>]{scriptRegisterAdditionalThread(m,s);}
        }
        0=>{reload::detach();scriptUnregister(m)}
        _=>()
    }}
    1
}
#[panic_handler]
fn panic(_:&core::panic::PanicInfo)->!{loop{unsafe{scriptWait(60000)}}}
#[no_mangle]pub static _fltused:i32=0;

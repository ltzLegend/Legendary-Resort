//! 41Q. Ambient guests only. No wager, rules session, item or account writes.
use super::*;
const STOOL:u64=0x1A751DE6; // sit@barstool
const TABLE:u64=0x3E5C6B0D; // sit@chair@attable
/// When the Champ (chair 6 of the Final Table) was last asked to do something, on the game's clock: until a while after he does not lean on his hand.
pub(crate) static CHAMP_ASKED:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
/// The chairs at the Ultimate table that have a guest of the house, one bit each.
pub(crate) static HOUSE16:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
include!("chairs.rs");
#[cfg(test)]pub fn chairs()->&'static [Spot]{&SEATS[..BANKS]}
#[cfg(test)]pub fn furniture()->&'static [Spot]{&SEATS}
pub const N:usize=SEATS.len();
pub const LIMIT:usize=if MAX>=100{56}else if MAX>=80{36}else if MAX>=60{26}else if MAX>=44{18}else{12};
/// So many of them at the machines.
const BANKS_MOST:usize=if LIMIT>=36{16}else if LIMIT>=26{14}else{LIMIT*3/5};
const WARM_MS:u32=160;
/// So many chairs beside the next one are looked at and made ready at the same time.
const AHEAD:usize=5;
const GRACE_MS:u32=3200;
const _:()=assert!(N<255 && BANKS+TABLES.len()==N);

#[derive(Clone,Copy,Default)]
struct Guest{
    id:Id,empty:Option<u32>,retry:Option<u32>,start:u32,requested:bool,seen:bool,
    sample:u8,second:bool,grounded:bool,lost:Option<u32>,active:Option<u32>,verified:Option<u32>,away:Option<u32>,failed:bool,/** knocked out of the tournament: since when, and how far on his way */out:Option<u32>,leg:u8,
    ticket:u32,turn:u32,cycle:u32,won:bool,unsupported:bool,
}
const VACANT:Guest=Guest{id:Id(0,0),empty:None,retry:None,start:0,requested:false,seen:false,
    sample:0,second:false,grounded:false,lost:None,active:None,verified:None,away:None,failed:false,out:None,leg:0,ticket:0,turn:0,cycle:0,won:false,unsupported:false};
pub struct Players{
    rise:Option<bool>,last_z:Option<f32>,guests:[Guest;N],last:Option<u32>,spawned:Option<u32>,cursor:usize,warm:usize,
    focus:Option<&'static [u8]>,working:u32,arms:[Arm;ARMS],frame:Option<u32>,/** what the guest of the table that plays by itself does (demo.rs) */act:Option<crate::play::Act>,/** his arms are worked by the table itself (solid_guest.rs) */worked:Vec<Id>,/** chairs of The Final Table that stay empty, one bit each */pub(super) barred:u8,
}
pub const EMPTY:Players=Players{rise:None,last_z:None,guests:[VACANT;N],last:None,spawned:None,cursor:0,warm:0,
    focus:None,working:0,arms:[REST;ARMS],frame:None,act:None,worked:Vec::new(),barred:0};

fn table(i:usize)->Option<&'static [u8]>{
    i.checked_sub(BANKS).and_then(|j|TABLES.get(j)).map(|a|a.0)
}
fn inside(p:Player,s:&Spot,keep:bool,upper:Option<bool>)->bool{
    if s.action==TABLE && population::in_cast(s) && (13.0..46.0).contains(&p.p[0]) && (8.0..19.0).contains(&p.p[1])
        && (p.p[2]-7.03).abs()<0.65 && (s.p[2]-7.03).abs()<0.3 && (keep || p.f[0]>0.50)
        && gap(s.p,p.p)<square(if keep{76.0}else{72.0}) {return true}
    if population::of_the_floor(s)&&p.on_the_level() {return p.populate(s,keep)}
    if p.stairs()&&population::way::climb()!=0 {return (s.p[2]<10.)==(population::way::climb()<0)&&p.populate(s,keep) || keep&&gap(s.p,p.p)<square(12.)}
    // Only in the stairwell. Each end begins loading the other level as
    // the player leaves the landing. Preserve off-camera and density limits.
    let stair=(62.2..=65.6).contains(&p.p[0]) && (-6.3..=1.35).contains(&p.p[1])
        && (7.22..11.85).contains(&p.p[2]) && gap(s.p,p.p)<square(18.5)
        && ((s.p[2]-7.03).abs()<0.30 || (s.p[2]-12.03).abs()<0.30);
    if stair && (s.p[2]-p.p[2]).abs()>=0.65 {
        return upper.is_some_and(|u|u==(s.p[2]>10.0)) && p.populate(s,keep)
    }
    (s.p[2]-p.p[2]).abs()<0.65 && p.populate(s,keep)
}
fn held(focus:Option<&[u8]>,i:usize)->bool{
    focus.is_some() && table(i)==focus
}
/// The two chairs in the middle of the long side of a Hold'em table. They face the aisle, so he takes one of them; a guest comes
/// to them only as an opponent.
fn kept(i:usize)->bool{
    i.checked_sub(BANKS).and_then(|j|TABLES.get(j)).is_some_and(|&(c,n)|matches!(c,b"13"|b"14"|b"15"|b"F1")&&matches!(n,3|4))
}
fn poker(c:&[u8])->bool{matches!(c,b"13"|b"14"|b"15"|b"16"|b"F1")}
/// The two tables of the pit nearest to him: their chairs come first, also when the floor is full, so that somebody is in the game when he sits down. (Everybody at a blackjack table
/// plays since 31 December 2026; but twenty-two guests share fifty-seven chairs, and the table he took had nobody now and then.)
fn pit_near(p:Player)->[Option<&'static [u8]>;2]{
    let mut l:[(f32,Option<&'static [u8]>);2]=[(square(8.),None);2];
    for (x,s) in TABLES.iter().zip(&SEATS[BANKS..]){if poker(x.0)||(s.p[2]-p.p[2]).abs()>1.2{continue}let d=gap(s.p,p.p);
        if l[0].1==Some(x.0){l[0].0=l[0].0.min(d)}else if d<l[0].0{l[1]=l[0];l[0]=(d,Some(x.0))}else if l[1].1==Some(x.0){l[1].0=l[1].0.min(d)}else if d<l[1].0{l[1]=(d,Some(x.0))}}
    [l[0].1,l[1].1]
}
/// One of the five who play against him: a chair of the Hold'em table he sits at, or of the one he walks up to. The chair he has,
/// or would take, stays free.
fn rival(focus:Option<&[u8]>,p:Player,i:usize)->bool{
    let Some(&(code,n))=i.checked_sub(BANKS).and_then(|j|TABLES.get(j)) else{return false};
    if !matches!(code,b"13"|b"14"|b"15"|b"16"|b"F1")||(SEATS[i].p[2]-p.p[2]).abs()>1.2{return false}
    let d=gap(SEATS[i].p,p.p);
    // of the two in the middle the nearer one is left for him
    let his=|n:u8|TABLES.iter().position(|&(c,m)|c==code&&m==n).map_or(f32::MAX,|j|gap(SEATS[BANKS+j].p,p.p));
    match focus{
        Some(f)=>f==code&&d>square(0.75),
        // the five of The Final Table sit there whenever somebody can see the stage
        None if code==b"F1"=>d<square(30.)&&d>square(1.0),
        None=>d<square(11.)&&d>square(1.0)&&!(matches!(n,3|4)&&d<=his(7-n)),
    }
}
// Resolve only outcomes, never stakes. No player-facing game or bank is passed here.
fn ambient_round(index:usize,turn:u32,t:u32)->bool{
    use resort_games::{core_lib::Rng,slots::{classic::ClassicSlot,themes}};
    let seed=((t as u64)<<32)|turn as u64;
    let catalog=if SEATS[index].p[2]>10.{themes::CLASSIC_HIGH}else{themes::CLASSIC_MAIN};
    let mut game=ClassicSlot::new(catalog[index%4],seed);
    game.line_bet=1;
    let mut rng=Rng::new(seed,index as u64+1);
    let stops=[0,1,2].map(|n|game.strips()[n].spin(&mut rng));
    game.stop_at(stops)>5
}


/// A chair of The Final Table whose player has gone home.
fn shut(barred:u8,i:usize)->bool{barred!=0&&i.checked_sub(BANKS).and_then(|j|TABLES.get(j)).is_some_and(|&(c,n)|c==b"F1"&&barred>>n&1!=0)}
/// The way off the stage: to the gap in the ropes, down between the two blocks of chairs, away into the hall.
const OFF:[V;3]=[[100.35,1.45,7.03],[100.45,6.10,7.03],[97.6,10.4,7.03]];
impl Guest{
    /// Knocked out: he gets up, walks off the stage and is gone in the hall.
    fn depart(&mut self,i:usize,w:&mut impl World,p:Player,t:u32){
        let id=self.id;if w.exists(id)==Some(false){*self=VACANT;return}
        let Some(since)=self.out else{self.out=Some(t);self.leg=0;self.unconfirmed();if self.seen{w.rise(id);w.log(&SEATS[i],c"leaves the table")}return};
        let ms=t.wrapping_sub(since);let q=w.feet(id);let far=q.is_some_and(|q|gap(q,p.p)>square(9.));
        if !self.seen||ms>26000||ms>9000&&far||self.leg==4{w.remove(id);if w.exists(id)==Some(false){*self=VACANT}return}
        if ms<1300{return}
        if self.leg==0{if w.leaves(id,OFF[0],9000){self.leg=1}return}
        if let Some(q)=q{let k=self.leg as usize;if gap(q,OFF[k-1])<square(0.75){if k==3{self.leg=4}else if w.leaves(id,OFF[k],14000){self.leg+=1}}}
    }
    fn begin(&mut self,i:usize,t:u32){
        self.turn=t;
        let salt=(i as u32*1789).wrapping_add(self.ticket.wrapping_mul(937));
        self.cycle=if i<BANKS{3820+salt%2960}else{5290+salt%3470};
        self.won=i<BANKS && ambient_round(i,self.ticket,t);
    }
    fn unconfirmed(&mut self){self.active=None;self.verified=None}
    fn watch(&mut self,i:usize,w:&mut impl World,p:Player,t:u32,retire:bool,upper:Option<bool>){
        let s=&SEATS[i];
        let id=self.id;
        if id==p.who || w.exists(id)==Some(false){*self=VACANT;return}
        if w.exists(id)!=Some(true)||!w.matches(id,s.models[0]){self.unconfirmed();return}
        let Some(q)=w.feet(id) else{self.unconfirmed();return};
        let fits=gap(q,s.p)<square(0.46)&&(q[2]-s.p[2]).abs()<0.76;
        let running=self.requested && fits && w.animating(id,s)
            && (self.seen || w.guest_head(id).is_none_or(|z|{
                motions::MARKS.iter().find(|m|m.foot==s.p).is_some_and(|m|
                    (m.cushion+0.40..=(m.cushion+0.935).min(1.605)).contains(&(z-s.p[2])))
            }));
        if self.requested && !self.seen && self.sample<3 &&
            t.wrapping_sub(self.start)>=[1200,3400,6800][self.sample as usize]{
            self.sample+=1;
            w.stalled(id,s);
        }
        let calm=if self.requested{w.seated_calm(id,p.who)}else{w.calm(id,p.who)};
        if !running || !calm {self.unconfirmed()}
        // A live task flag can briefly go unavailable during a camera handoff.
        // Do not mark a previously confirmed, visible guest stale on one miss.
        if running{self.lost=None}
        let timed_out=if self.seen{
            !running && t.wrapping_sub(*self.lost.get_or_insert(t))>=GRACE_MS
        }else{!running && t.wrapping_sub(self.start)>if self.requested{18000}else{9500}};
        if timed_out && !self.failed{w.stalled(id,s);w.log(s,c"seat not confirmed");self.failed=true}
        // A door threshold, camera cut or a visit to the adjoining salon must
        // not evict a whole group. Never delete a patron in the player's view.
        if self.failed || !inside(p,s,true,upper) || retire{
            if !self.failed && running && calm && self.seen && w.visible(id){self.verified=Some(t)}
            else{self.unconfirmed()}
            let elapsed=t.wrapping_sub(*self.away.get_or_insert(t));
            if (self.failed||elapsed>=GRACE_MS) && calm && (w.offscreen(id)||separated(p.p,q)) &&
                gap(q,p.p)>square(2.2) && w.matches(id,s.models[0]) {
                w.remove(id);
                if w.exists(id)==Some(false){
                    w.log(s,c"seat cleared");
                    *self=Guest{retry:self.failed.then_some(t),..VACANT}
                }
            }
            return
        }
        self.away=None;
        if !fits || !calm{self.grounded=false;return}
        if !self.requested{
            // Never expose the raw standing pose while collision streams.
            if !ready_to_reveal(s,q,w.settled(id,s),false){self.grounded=false;return}
            if !self.grounded{self.grounded=true;return}
            self.requested=true; self.start=t;
            w.idle(id,s);
            w.log(s,c"seat requested");
            return
        }
        if !running{
            if !self.seen && !self.second && (11000..15500).contains(&t.wrapping_sub(self.start)){
                self.second=true;
                w.stalled(id,s);
                if w.recover_pose(id,s,p){self.start=t;}
            }
            return
        }
        if t.wrapping_sub(*self.active.get_or_insert(t))<110{return}
        if !self.seen {
            // The seat can become unavailable after the creation native yields.
            if !inside(p,s,false,upper)||gap(p.p,s.p)<square(if rival(None,p,i)||matches!(table(i),Some(b"13"|b"14"|b"15"|b"16"|b"F1")){0.75}else{1.50}){return}
            if !w.occupant(s).is_some_and(|q|q==id||!q.valid()){return}
            if !w.settles(id,s,t){return}
            if !w.visible(id){
                if !(rival(None,p,i)&&gap(p.p,s.p)<square(3.2))&&population::sudden(w,id,p,s){if population::too_near(p,s){w.remove(id);*self=VACANT}return}
                w.show(id)
            }
            if !w.visible(id){return}
            self.seen=true;
            self.begin(i,t);
            w.log(s,if i<BANKS{c"seat action confirmed"}else{c"table chair confirmed"});
        }
        if !w.visible(id){self.unconfirmed();return}
        self.verified=Some(t);
        if t.wrapping_sub(self.turn)>=self.cycle{
            self.ticket=self.ticket.wrapping_add(1);
            self.begin(i,t);
            if self.ticket==1 && i<BANKS{w.log(s,c"first ambient reel cycle")}
        }
    }
}
include!("guest_gestures.rs");
impl Players{
    /// Cabinet and table identifiers overlap numerically. Never block a
    /// whole gaming table just because one of its chairs has a guest.
    pub fn busy(&self,code:&[u8])->bool{
        SEATS[..BANKS].iter().zip(&self.guests).any(|(s,k)|k.id.valid()&&s.id.to_bytes()==code)
    }
    // Read a post once, not once per chair. This is preference, not authority
    // to reserve the chair on top of a player or a world resident.
    pub fn staffed(&mut self,mut occupied:impl FnMut(&[u8])->bool){
        self.working=0;let mut last=None;
        for &(code,_) in &TABLES{
            if last==Some(code){continue}
            if occupied(code){self.working|=1<<site_index(code)}
            last=Some(code)
        }
    }
    pub fn protect(&mut self,code:Option<&'static [u8]>){self.focus=code}
    pub fn acts(&mut self,act:Option<crate::play::Act>){
        // the Champ puts his hand down from his cheek when he has something to do
        if let Some(a)=act.filter(|a|a.0==b"F1"&&a.1==6){CHAMP_ASKED.store(a.3|1,std::sync::atomic::Ordering::Relaxed)}
        self.act=act
    }
    /// Who sits in this chair, sure and seen a moment ago: his arms can be worked.
    pub fn sitter(&self,code:&[u8],n:u8,t:u32)->Option<Id>{
        TABLES.iter().position(|&(c,m)|c==code&&m==n).and_then(|j|{let k=&self.guests[BANKS+j];(k.id.valid()&&k.seen&&!k.failed&&k.away.is_none()&&k.verified.is_some_and(|a|t.wrapping_sub(a)<1800)).then_some(k.id)})
    }
    pub fn work(&mut self,ids:impl Iterator<Item=Id>){self.worked.clear();self.worked.extend(ids)}
    /// Those at the tables around him as well.
    pub fn also(&mut self,ids:impl Iterator<Item=Id>){self.worked.extend(ids)}
    /// Are the arms of whoever sits in this chair being worked just now?
    pub fn works(&self,code:&[u8],n:u8)->bool{TABLES.iter().position(|&(c,m)|c==code&&m==n).is_some_and(|j|{let id=self.guests[BANKS+j].id;id.valid()&&self.worked.contains(&id)})}
    /// Somebody sits in this chair of this table, at ease and in sight.
    pub fn sits(&self,code:&[u8],n:u8)->bool{
        TABLES.iter().position(|&(c,m)|c==code&&m==n).is_some_and(|j|{let k=&self.guests[BANKS+j];k.id.valid()&&k.seen&&!k.failed&&k.away.is_none()})
    }
    /// The chairs of this table with a guest of the house, also one who is only just coming.
    pub fn chairs_taken(&self,code:&[u8])->u8{TABLES.iter().enumerate().filter(|(j,x)|x.0==code&&self.guests[BANKS+j].id.valid()).fold(0,|a,(_,x)|a|1<<(x.1-1))}
    /// The company at this table, seen and at ease: the person and the model.
    pub fn company(&self,code:&[u8])->Vec<(Id,u64)>{
        TABLES.iter().enumerate().filter(|(_,x)|x.0==code).filter_map(|(j,_)|self.at_ease(BANKS+j)).collect()
    }
    /// Those in chairs near him, at machines and tables, but not at the table where a hand is on.
    pub fn nearby_company(&self,p:Player,r:f32,not:Option<&[u8]>)->Vec<(Id,u64)>{
        (0..SEATS.len()).filter(|&i|gap(SEATS[i].p,p.p)<square(r)&&(SEATS[i].p[2]-p.p[2]).abs()<1.5&&(i<BANKS||not.is_none_or(|c|TABLES[i-BANKS].0!=c))).filter_map(|i|self.at_ease(i)).collect()
    }
    fn at_ease(&self,i:usize)->Option<(Id,u64)>{let k=&self.guests[i];(k.id.valid()&&k.seen&&!k.failed&&k.away.is_none()&&!self.worked.contains(&k.id)&&!self.arms.iter().any(|a|a.id==k.id)).then_some((k.id,SEATS[i].models[0]))}
    pub fn is_at_ease(&self,id:Id)->bool{self.guests.iter().position(|g|g.id==id).is_some_and(|i|self.at_ease(i).is_some())}
    pub fn occupied(&self,out:&mut [V])->usize{
        let mut n=0;
        for (s,k) in SEATS[BANKS..].iter().zip(&self.guests[BANKS..]){
            if n==out.len(){break}
            if k.id.valid(){out[n]=s.p;n+=1}
        }
        n
    }
    pub fn count(&self)->usize{self.guests.iter().filter(|g|g.id.valid()).count()}
    pub fn reserved(&self,p:Player)->usize{
        let mut near=[0usize;2];
        for (i,s) in SEATS.iter().enumerate(){
            if inside(p,s,false,self.rise)&&gap(s.p,p.p)<square(33.){near[usize::from(i>=BANKS)]+=1}
        }
        let banks=BANKS_MOST;
        self.count().max(banks.min(near[0])+(LIMIT-banks).min(near[1]))
    }
    pub fn tick(&mut self,r:&mut Room,w:&mut impl World,p:Player,t:u32,deck:usize)->bool{
        if self.last.is_some_and(|a|t.wrapping_sub(a)<STEP){return false}
        self.last=Some(t);
        // Only begin retiring the origin's distant section after actual
        // travel in the stairwell. Direction survives the flat switchback.
        let [x,y,z]=p.p;
        if !(62.2..=65.6).contains(&x) || !(-6.3..=1.35).contains(&y) ||
            !(7.22..11.85).contains(&z) {
            self.rise=None;self.last_z=None;
        }else if let Some(prev)=self.last_z{
            if (z-prev).abs()>0.09{self.rise=Some(z>prev);self.last_z=Some(z)}
        }else{
            self.last_z=Some(z);
        }
        let total=self.count();
        let indoors=r.slots.iter().filter(|k|k.own).count();
        let room_full=total+deck+indoors>=r.limit();
        let pressure=total>=LIMIT || room_full;
        // Do not recycle a distant row merely because the room is full.
        // Wait for an actual closer vacancy in the same area of play. Keep
        // the old guest during a quick look back through the door.
        let banks=BANKS_MOST;
        let mut counts=[0usize;2];
        let mut per_table=[0u8;32];
        let mut closer=[false;2];let mut rotating=[0;2];
        let pit=if self.focus.is_none(){pit_near(p)}else{[None;2]};let wanted=|i:usize|table(i).is_some()&&pit.contains(&table(i));let mut poor=false;
        for (i,k) in self.guests.iter().enumerate(){
            let group=usize::from(i>=BANKS);
            if k.id.valid(){
                counts[group]+=1;
                if k.away.is_some(){rotating[group]+=1}
                if let Some(c)=table(i){per_table[site_index(c)]+=1}
            }else if k.empty.is_some() && !held(self.focus,i) && inside(p,&SEATS[i],false,self.rise){
                let d=gap(p.p,SEATS[i].p);
                if d>=square(2.4)&&d<square(12.){closer[group]=true;poor|=wanted(i)}
            }
        }
        // Pending arrivals have a separate queue. A masked actor should not
        // wait for a full pass over the occupied chairs before it can sit.
        for phase in 0..2 {
            let cursor=if phase==0{&mut self.warm}else{&mut self.cursor};
            let mut budget=if phase==0{4}else{2};
            for _ in 0..N{
                let i=*cursor;*cursor=(i+1)%N;
                let k=&mut self.guests[i];
                if !k.id.valid() || k.seen!=(phase==1){continue}
                if shut(self.barred,i)||k.out.is_some(){k.depart(i,w,p,t);budget-=1;if budget==0{break}continue}
                let group=usize::from(i>=BANKS);
                let quota=if group==0{banks}else{LIMIT-banks};
                let far=(counts[group]>=quota||room_full) && closer[group] && !held(self.focus,i)
                    && (k.away.is_some() || rotating[group]<[2,4][group])
                    && gap(p.p,SEATS[i].p)>square(if poor&&group==1{12.}else{17.}) && w.offscreen(k.id);
                if far && k.away.is_none(){rotating[group]+=1}
                k.watch(i,w,p,t,far,self.rise);
                budget-=1;if budget==0{break}
            }
        }
        let ready=!pressure && r.last_spawn.is_none_or(|at|t.wrapping_sub(at)>=crate::SPAWN_MS) &&
            self.spawned.is_none_or(|at|t.wrapping_sub(at)>=crate::SPAWN_MS+STEP);
        // the five at his poker table come even when the floor is full, as long as the room itself has a place
        let room_free=total<LIMIT+5&&!room_full&&r.last_spawn.is_none_or(|at|t.wrapping_sub(at)>=crate::SPAWN_MS);
        let room_two=total<LIMIT+3&&!room_full&&r.last_spawn.is_none_or(|at|t.wrapping_sub(at)>=crate::SPAWN_MS);
        if population::waits(){return false}
        let mut best=f32::MAX;
        let mut first=None;
        // the chairs that could get their guest now, best first, and whether each has been looked at long enough
        let mut line:Vec<(f32,usize,bool)>=Vec::with_capacity(16);
        // Of the two chairs in the middle of a poker table one always stays free for him. Which one that is went by where he stood: coming from table 14 he passed the one and then the other
        // was the nearer, both got their guest, and at a full table he pressed and nothing happened (31 December 2026).
        let middle:Vec<&[u8]>=self.guests.iter().enumerate().filter(|(_,k)|k.id.valid()).filter_map(|(i,_)|i.checked_sub(BANKS).and_then(|j|TABLES.get(j))).filter(|x|matches!(x.1,3|4)&&poker(x.0)).map(|x|x.0).collect();
        for (i,(s,k)) in SEATS.iter().zip(self.guests.iter_mut()).enumerate(){
            if k.id.valid(){continue}
            if shut(self.barred,i)||i.checked_sub(BANKS).and_then(|j|TABLES.get(j)).is_some_and(|x|matches!(x.1,3|4)&&middle.contains(&x.0)){k.empty=None;continue}
            let d=gap(p.p,s.p);let rival=rival(self.focus,p,i);
            if (held(self.focus,i)||kept(i))&&!rival|| !inside(p,s,false,self.rise)||(d<square(2.4)||population::too_near(p,s))&&!rival || d>square(if p.on_the_level(){130.}else if p.heading_in(false){72.}else{46.}) || (pressure&&d>square(31.)){
                k.empty=None;continue
            }
            if k.retry.is_some_and(|a|t.wrapping_sub(a)<1900){continue}
            let warm=k.empty.is_some_and(|a|t.wrapping_sub(a)>=WARM_MS);
            if !warm && k.empty.is_some(){continue}
            let wanted=wanted(i);if !(ready||rival&&room_free||wanted&&room_two) && warm{continue}
            let group=usize::from(i>=BANKS);
            let quota=if group==0{banks}else{LIMIT-banks};
            if counts[group]>=quota && !rival && !wanted && (warm || d>=square(12.)) {continue}
            // Prefer nearby groups and sightlines, spread table guests across
            // different games, and fill a tested vacancy before starting more.
            let ahead=(s.p[0]-p.p[0])*p.f[0]+(s.p[1]-p.p[1])*p.f[1];
            let grouped=table(i).map_or(0.,|c|{
                let row=site_index(c);
                per_table[row] as f32*44. + if self.working!=0&&self.working&(1<<row)==0{108.}else{0.}
            });
            let approach=(13.0..60.0).contains(&p.p[0]) && (p.p[2]-7.03).abs()<0.65;
            let missing=if counts[0]>counts[1]+1{1}else{0};
            let first_group=if approach && group==missing && counts[group]<5 {4300.}else{0.};
            let rank=if rival{-9000.+d}else if wanted{-5000.+d}else{d - ahead.clamp(0.,24.)*3. + grouped - first_group} + if warm{0.}else{1600.};
            line.push((rank,i,warm));
            if rank<best{best=rank;first=Some(i)}
        }
        // The next few are looked at and made ready while the first is made. One at a time meant one guest in seven tenths of a
        // second: the last slot players of a hall sat down half a minute after he came in (30 Dec 2026, the owner: "Npcs loading
        // was a problem").
        line.sort_by(|a,b|a.0.total_cmp(&b.0));
        for &(_,i,warm) in line.iter().filter(|l|Some(l.1)!=first).take(AHEAD){
            let s=&SEATS[i];let k=&mut self.guests[i];
            if warm{w.prepare_seat(s)}
        }
        let Some(i)=first else{return false};
        let k=&mut self.guests[i];let s=&SEATS[i];
        if w.occupant(s)!=Some(Id::default()){k.empty=None;k.retry=Some(t);return false}
        if t.wrapping_sub(*k.empty.get_or_insert(t))<WARM_MS{return false}
        k.empty=None;
        if !(ready||room_free&&rival(self.focus,p,i)||room_two&&wanted(i)) || w.occupant(s)!=Some(Id::default()){k.retry=Some(t);return false}
        if w.crowded(t){return false}
        if !w.bring(s,false){k.empty=Some(t.wrapping_sub(WARM_MS));return false}
        r.last_spawn=Some(t);self.spawned=Some(t);
        if let Some(id)=w.spawn(s).filter(|&id|id.valid()&&id!=p.who&&w.matches(id,s.models[0])){
            *k=Guest{id,start:t,..VACANT};
            w.log(s,if i<BANKS{c"seat actor created"}else{c"table patron created"});
        }else{k.retry=Some(t);w.log(s,c"seat creation declined")}
        true
    }
        // Only three recent, confirmed activities can illuminate a cabinet. No overlay through walls.
    pub fn nearby(&self,p:Player,t:u32,mut lamp:impl FnMut(Id,&Spot,[u8;3],f32)){
        let mut nearest=[(f32::MAX,0usize);3];
        for (i,(s,k)) in SEATS[..BANKS].iter().zip(self.guests.iter()).enumerate(){
            if !k.id.valid()||k.id==p.who||k.verified.is_none_or(|a|t.wrapping_sub(a)>1800)||
               (s.p[2]-p.p[2]).abs()>0.69{continue}
            let d=gap(s.p,p.p);
            if d>=square(11.){continue}
            let mut entry=(d,i);
            for x in &mut nearest{if entry.0<x.0{core::mem::swap(x,&mut entry)}}
        }
        for (d,i) in nearest{
            if d==f32::MAX{break}
            let k=&self.guests[i];let s=&SEATS[i];let dt=t.wrapping_sub(k.turn);
            let win=k.won;
            let (rgb,gain)=if dt<1700{
                let wave=1.-((dt%680)as f32/340.-1.).abs();
                ([87,199,255],0.32+wave*0.6)
            }else if win&&dt<3300{
                ([255,174,65],1.15*(3300-dt)as f32/1600.)
            }else{continue};
            lamp(k.id,s,rgb,gain*(1.-d/121.))
        }
    }
}


fn site_index(code:&[u8])->usize {
    match *code {
        [b'T',b'0',n]=>16+usize::from(n-b'0'),
        [b'F',_]=>23,
        [i,j]=>usize::from(i-b'0')*10+usize::from(j-b'0'),
        _=>0,
    }
}

impl Players{
    // "Observed" excludes requests without a recent task confirmation.
    pub(super) fn observed(&self,t:u32)->[usize;2]{
        let mut n=[0;2];
        for (i,k) in self.guests.iter().enumerate(){
            if k.id.valid() && k.seen && k.verified.is_some_and(|a|t.wrapping_sub(a)<=3200){
                n[usize::from(i>=BANKS)]+=1
            }
        }
        n
    }
}

#[cfg(test)]
pub(crate) fn hold41h<W:World>(i:usize,id:Id,p:Player,start:u32)
    ->impl FnMut(&mut W,u32)->(bool,bool,bool) {
    let mut k=Guest{id,start,..VACANT};
    move |w,t|{
        k.watch(i,w,p,t,false,None);
        (k.id==id,k.requested,k.seen)
    }
}

// Advance an ambient body toward its cabinet without changing which
// furniture the admission and withdrawal checks reserve.
pub(super) fn cushion(s:&Spot)->Option<V>{
    let mut at=crate::raised_seat(s)?;
    if s.action==STOOL {
        let (sn,cs)=s.yaw.sin_cos();
        at[0]-=0.060*sn;
        at[1]+=0.060*cs;
    }
    Some(at)
}
#[cfg(test)]
mod approach_41n {
    use super::*;
    #[test]fn both_flights_load_nearby_destination_chairs(){
        for (pt,dest) in [([64.62,-1.45,11.3],7.03),([63.14,-3.,8.40],12.03)]{
            let p=Player{who:Id(41,1),p:pt,f:[0.,-1.],can_talk:false};
            let seats:Vec<_>=SEATS.iter().filter(|s|(s.p[2]-dest).abs()<0.30 && inside(p,s,false,Some(dest>10.))).collect();
            assert!(!seats.is_empty());
            for s in seats{
                assert!(gap(s.p,p.p)<square(18.5));
                assert!(inside(p,s,true,Some(dest>10.)));
                assert!(!inside(p,s,true,Some(dest<10.)));
                assert!(!inside(Player{p:[59.,pt[1],pt[2]],..p},s,false,Some(dest>10.)));
            }
        }
    }
    #[test]fn only_slot_bodies_move_and_always_toward_console(){
        for s in SEATS.iter(){
            let old=crate::raised_seat(s).unwrap();
            let q=cushion(s).unwrap();
            if s.action==STOOL {
                let (sn,cs)=s.yaw.sin_cos();
                assert_eq!(q[2],old[2]);
                assert!((-sn*(q[0]-old[0])+cs*(q[1]-old[1])-0.06).abs()<0.00020);
                assert!((cs*(q[0]-old[0])+sn*(q[1]-old[1])).abs()<0.00020);
            }else{assert_eq!(q,old)}
        }
    }
}

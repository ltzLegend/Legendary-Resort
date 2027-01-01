//! Shift for measured casino posts. Slot still handles identity, two vacancy
//! observations, floor streaming, and idle tasks. Never borrow a district ped.
use super::*;
include!("dealer_posts.rs");
pub(super) const FORMAL:u64=0xF1A4A15A3C5F920C; // U06 option 1, s_m_x_aa_barstaffformal_00
/// The house's women at the tables, in white shirt, long black tie and skirt (the owner: "sprinkled in on the floor"); see worn.rs, tie.
pub(super) const LADY:u64=0xAC97ADEDD3E53F90;
pub(super) const TARGET:usize=18; // every table of the gaming floor (and the stickman at craps), plus pre-existing HL04
/// So much nearer (m) a table without a dealer has to be than the one whose dealer goes for it.
const NEARER:f32=8.;
const HARD_LIMIT:usize=20; // includes relief at a focused table, plus HL04
/// The tables that play around him beside the first: as many as the display has stages for them (checked where the two meet, in adapter.rs).
pub(super) const MORE:usize=9;
struct Post { code:&'static [u8], card:bool, blackjack:bool, spot:Spot }

pub(super) struct Shift {
    slots:Box<[Slot]>,
    cursor:usize,
    last:Option<u32>,
    target:usize,
    check_back:[Option<u32>;N],
    pub(super) motion:Motion,
    /// The dealer whose hands the table's stage moves: post, and when he was last told to stand.
    held:Option<(usize,Id,u32)>,
    /// The stickman of the craps table, in the same way.
    second:Option<(usize,Id,u32)>,
    /// The dealers of the tables that play around him (around.rs), each held like the first.
    more:[Option<(usize,Id,u32)>;MORE],
    /// Since when each of them (the first, the stickman, the others) has had no table: a table that drops out for a moment keeps its man.
    idle:[Option<u32>;2+MORE],
    /// The man at the upstairs roulette belongs to the room, where he sells chips as well. While somebody plays there he deals.
    lent:Option<(Id,u32)>,
    /// The other dealers he can see: who works at the moment, in small.
    pit:[Motion;PIT],pit_at:Option<u32>,
    /// When the last dealer was made.
    made:Option<u32>,
}
impl Default for Shift {
    fn default()->Self {
        Self{slots:vec![Slot::default();N].into_boxed_slice(),
            cursor:0,last:None,target:0,check_back:[None;N],motion:Motion::default(),held:None,second:None,more:[None;MORE],idle:[None;2+MORE],lent:None,pit:[Motion::default();PIT],pit_at:None,made:None}
    }
}
#[cfg(test)] #[path="bj_motion.rs"] mod bj_motion; // 41N comparison tests only
#[path="poker_pitch.rs"] mod poker_pitch;
impl Shift {
    pub(super) fn count(&self)->usize{self.slots.iter().filter(|a|a.own).count()}
    pub(super) fn working(&self,code:&[u8])->bool{
        self.slots.iter().zip(POSTS.iter()).any(|(s,post)|post.code==code && s.own && s.id.valid() && s.reveal==0)
    }
    pub(super) fn reserved(&self)->usize{self.count().max(self.target)}
    pub(super) fn owned(&self)->[Id;N]{
        core::array::from_fn(|i|if self.slots[i].own{self.slots[i].id}else{Id::default()})
    }
    pub(super) fn donor(&self,p:Player,room:&Room)->Id{
        // One already dressed dealer, never a guest, a player or a cashier.
        self.slots.iter().zip(POSTS.iter().map(|r|&r.spot))
            .chain(room.slots.iter().zip(SPOTS.iter().map(|s|s)))
            .find(|(k,s)|s.role==Role::Dealer && k.own && k.reveal==0 && k.id!=p.who && k.id.valid())
            .map_or(Id::default(),|(k,_)|k.id)
    }
    fn nearby(p:Player,s:&Spot,keep:bool)->bool{
        if population::of_the_floor(s)&&p.on_the_level() {return p.populate(s,keep)}
        if p.stairs()&&population::way::climb()!=0 {return (s.p[2]<10.)==(population::way::climb()<0)&&p.populate(s,keep) || keep&&gap(s.p,p.p)<square(12.)}
        // on the way in the dealers stand at their tables as early as their guests sit there; from the hall before the floor they come
        // a little later than the people right behind its doors, whom he sees first (the reach grows from 47 m to 60 on his first 13 m)
        let ahead=(s.p[0]-p.p[0])*p.f[0]+(s.p[1]-p.p[1])*p.f[1];let far=p.p[0]>26. && (p.p[2]-s.p[2]).abs()<0.65;
        p.populate(s,keep) && gap(p.p,s.p)<square(if p.heading_in(keep) {(if keep {51.} else {47.})+(p.p[0]-13.).clamp(0.,13.)} else if far&&keep {51.} else if far&&ahead>17. {47.} else if keep {43.} else {36.})
            && ((p.p[2]-s.p[2]).abs()<0.65 || (gap(p.p,[63.9,-2.4,0.])<square(12.) && gap(p.p,s.p)<square(15.)))
    }
    fn clearance(p:Player,post:&Post,active:Option<&[u8]>)->f32{
        if active!=Some(post.code) || !p.can_talk || !post.card{return 1.80}
        let s=&post.spot;
        let side=((p.p[0]-s.p[0])*(s.at[0]-s.p[0])+(p.p[1]-s.p[1])*(s.at[1]-s.p[1]))/
                 gap(s.p,s.at).sqrt();
        // Keep the 0.94 m closest-ped check and 12 cm more. No shorter
        // distance behind the dealer or on a non-player side of the rail.
        if side>0.78 {1.06}else{1.80}
    }
    /// Returns true when a script-fibre call might have yielded. In that case
    /// the adapter immediately ends the frame with no stale input or spawns.
    pub(super) fn tick(&mut self,r:&mut Room,w:&mut impl World,p:Player,h:u32,t:u32,
                       other:usize,active:Option<&[u8]>)->bool{
        if self.last.is_some_and(|a|t.wrapping_sub(a)<STEP){return false}
        self.last=Some(t);
        let mut open=0;
        let mut waiting=None;
        let mut wait_cost=f32::INFINITY;
        let mut first=None;
        let mut best=f32::INFINITY;
        // every post that could be staffed now, nearest first: the ones after the first are made ready meanwhile
        let mut line:Vec<(f32,usize)>=Vec::with_capacity(8);
        for (i,temp) in POSTS.iter().enumerate(){
            let k=&mut self.slots[i];let s=&temp.spot;
            if k.failed || !on_duty(s,h) || !Self::nearby(p,s,false){
                k.vacant=None;continue
            }
            open+=1;
            if k.id.valid() || self.check_back[i].is_some_and(|seen|t.wrapping_sub(seen)<1100){continue}
            let d=gap(p.p,s.p);
            if d<square(Self::clearance(p,temp,active)){continue}
            if active==Some(temp.code) && k.vacant.is_some_and(|since|t.wrapping_sub(since)>1500){k.vacant=None}
            let toward=(s.p[0]-p.p[0])*p.f[0]+(s.p[1]-p.p[1])*p.f[1];
            // the stage of The Final Table is never without its dealer when somebody can see it
            let rank=if active==Some(temp.code){-1.}else if active.is_none()&&temp.code==b"F1"&&d<square(30.){-0.5}
                else{d+if d>square(7.) && toward<0. {80.} else {0.}};
            // A nearby focused post still wins. Other posts can prime their
            // empty checks while earlier arrivals wait for a second read.
            if rank>=0. && k.vacant.is_none_or(|since|t.wrapping_sub(since)<s.grace()){
                if k.vacant.is_none() && rank<wait_cost{waiting=Some(i);wait_cost=rank}
                continue
            }
            line.push((rank,i));
            if rank<best{first=Some(i);best=rank}
        }
        // Keep a relief place available if a player moves between busy pits.
        // A focus change never evicts a visible worker to make room.
        self.target=open.min(HARD_LIMIT).min(self.count().max(TARGET)+1);
        // One already checked-out post per maintenance step. Absent handles are
        // forgotten, while unknown or recycled ones cannot receive a task.
        // A table that has none goes before one that is much farther off. Until 31 December 2026 only a table within 12 m counted: he stood in the poker room, and the ultimate table
        // 13.6 m from him had no dealer for as long as he was there, while the four at baccarat, 32 m away behind the slots, had theirs.
        let missing=best.min(wait_cost).max(0.);let (over,full)=(self.count()>TARGET,self.count()>=TARGET);
        let pressure=|away:f32|over||full&&(missing<square(12.)||away.sqrt()>missing.sqrt()+NEARER);
        for _ in 0..N{
            let i=self.cursor;self.cursor=(i+1)%N;
            let k=&mut self.slots[i];if !k.id.valid(){continue}
            if (self.held.is_some_and(|h|h.0==i&&h.1==k.id)||self.second.is_some_and(|h|h.0==i&&h.1==k.id)||self.more.iter().flatten().any(|h|h.0==i&&h.1==k.id))&&w.exists(k.id)!=Some(false){continue} // his table is being played
            let a=&POSTS[i];let s=&a.spot;
            if w.exists(k.id)==Some(false){*k=Slot::default();break}
            // The stage of The Final Table asks for its dealer before every other post (the rank above), so he is never the one too many
            // while it does: sent away, he was back three seconds later. With the tables around him held he was the only one the house
            // could send, 98 times in five minutes, and the table that needed a dealer never got one (30 Dec 2026).
            let stage=a.code==b"F1" && active.is_none() && gap(p.p,s.p)<square(30.);
            let spare=pressure(gap(p.p,s.p)) && !stage && active!=Some(a.code) && k.reveal==0
                      && gap(p.p,s.p)>square(18.) && w.offscreen(k.id) && k.usable(w,s,p)
                      && w.calm(k.id,p.who);
            if spare || !Self::nearby(p,s,true){k.farewell(w,s,p)}
            else{k.visit(w,s,p,h,t,false,false)}
            break
        }
        let n=self.count();
        let used=other+r.slots.iter().filter(|a|a.own).count()+n;
        if n>=HARD_LIMIT || (n>=TARGET && best>=0.) || used>=r.limit()+usize::from(best< -0.9) || r.last_spawn.is_some_and(|a|t.wrapping_sub(a)<SPAWN_MS){return false}
        // On his way in from the lobby the dealers of the far tables leave every other turn to the people right behind the doors, whom
        // he sees first: with a maker that is slow that day ten dealers stood at their tables and nobody sat at a slot machine.
        if p.heading_in(false)&&best>square(36.)&&self.made.is_some_and(|a|r.last_spawn==Some(a)&&t.wrapping_sub(a)<900){return false}
        if population::waits(){return false}
        if let Some(i)=waiting.filter(|_|active.is_none()){
            let k=&mut self.slots[i];
            k.visit(w,&POSTS[i].spot,p,h,t,true,false);
            if k.vacant.is_none(){self.check_back[i]=Some(t)}
        }
        // Six makers work side by side, and a dealer takes the longest of all (the game dresses him by chance, and he is made again
        // until he wears the waistcoat). With one at a time a hall had its fourteen dealers after ten seconds (30 Dec 2026).
        if active.is_none(){
            line.sort_by(|a,b|a.0.total_cmp(&b.0));
            for &(_,i) in line.iter().filter(|l|Some(l.1)!=first).take(TARGET.saturating_sub(n+1).min(4)){
                let s=&POSTS[i].spot;w.prepare(&Spot{models:if s.cast(h)!=s.models{s.cast(23)}else{s.models},..*s});
            }
        }
        let Some(i)=first else{return false};
        let k=&mut self.slots[i];
        let post=&POSTS[i];
        // Seated play must not stall while loading a different table's model.
        if active.is_some() && active!=Some(post.code){return false}
        k.visit_with_clearance(w,&post.spot,p,h,t,true,true,Self::clearance(p,post,active));
        // A bystander on one post cannot starve its neighbours. Recheck
        // later, keeping the full two-read vacancy period.
        if !k.own && k.vacant.is_none(){self.check_back[i]=Some(t)}
        if k.own || k.failed{
            r.last_spawn=Some(t);self.made=Some(t);
            // Keep attention on the felt. No generic guest greeting or wandering turn.
            k.greeted=true;
            return true
        }
        false
    }

    pub(super) fn held(&self)->Option<Id>{self.held.map(|h|h.1).or(self.lent.map(|l|l.0))}
    pub(super) fn lent(&self)->Option<Id>{self.lent.map(|l|l.0)}
    /// The room's own man stands up straight at the wheel, in the same way as `hold`, and goes back to his ways afterwards.
    pub(super) fn borrow(&mut self,w:&mut impl World,man:Option<(Id,&Spot)>,t:u32){
        if let Some((id,at))=self.lent{
            if let Some((_,s))=man.filter(|m|m.0==id){if t.wrapping_sub(at)>4000{w.stand(id,s,true);self.lent=Some((id,t))}return}
            self.lent=None;if w.exists(id)==Some(true){if let Some(s)=SPOTS.iter().find(|s|s.id==c"HL04"){w.stand(id,s,false)}}
        }
        if let Some((id,s))=man{w.stand(id,s,true);self.lent=Some((id,t))}
    }
    /// The dealer of this table is at his post and could begin.
    pub(super) fn ready(&self,w:&mut impl World,code:&[u8],p:Player)->bool{
        POSTS.iter().position(|a|a.code==code).is_some_and(|i|Self::fit(&self.slots[i],i,w,p))
    }
    pub(super) fn mate(&self)->Option<Id>{self.second.map(|h|h.1)}
    /// The dealer of the table the player sits at stands up straight at the rail, so his hands can deal. Afterwards he goes
    /// back to his own idle ways. At craps the stickman does the same.
    pub(super) fn hold(&mut self,w:&mut impl World,table:Option<&[u8]>,p:Player,t:u32){
        let fit=|i:usize,w:&mut _|Self::fit(&self.slots[i],i,w,p);
        let want=table.and_then(|code|POSTS.iter().position(|a|(a.card||matches!(a.code,b"04"|b"07"|b"08"))&&a.code==code)).filter(|&i|fit(i,w));
        let mate=table.filter(|c|*c==b"04").and_then(|_|POSTS.iter().position(|a|a.code==b"04S")).filter(|&i|fit(i,w));
        self.held=Self::keep(&self.slots,self.held,want,w,t,&mut self.idle[0]);
        self.second=Self::keep(&self.slots,self.second,mate,w,t,&mut self.idle[1]);
    }
    /// The same for the k-th table that plays around him. A dealer whom the first table has taken over meanwhile is its man: he stays as he stands.
    pub(super) fn hold_more(&mut self,k:usize,w:&mut impl World,table:Option<&[u8]>,p:Player,t:u32){
        if let Some((i,id,_))=self.more[k]{if self.held.is_some_and(|h|h.0==i&&h.1==id){self.more[k]=None;self.idle[2+k]=None}}
        let want=table.and_then(|code|POSTS.iter().position(|a|a.card&&a.code==code)).filter(|&i|self.held.is_none_or(|h|h.0!=i)&&Self::fit(&self.slots[i],i,w,p));
        self.more[k]=Self::keep(&self.slots,self.more[k],want,w,t,&mut self.idle[2+k]);
    }
    pub(super) fn held_more(&self,k:usize)->Option<Id>{self.more[k].map(|h|h.1)}
    fn fit(k:&Slot,i:usize,w:&mut impl World,p:Player)->bool{
        let s=&POSTS[i].spot;k.own&&k.reveal==0&&k.usable(w,s,p)&&w.visible(k.id)&&w.calm(k.id,p.who)
    }
    /// How long a dealer goes on standing ready after his table stopped asking for him (ms). A round that ends, a page that
    /// turns or a model that is fetched again takes the table away for a picture or two: he was sent back to his own ways and
    /// called again a tenth of a second later, and jerked (seen at the dice on 30 Dec 2026).
    const GRACE:u32=1300;
    fn keep(slots:&[Slot],held:Option<(usize,Id,u32)>,want:Option<usize>,w:&mut impl World,t:u32,idle:&mut Option<u32>)->Option<(usize,Id,u32)>{
        if let Some((i,id,at))=held{
            if want==Some(i)&&slots[i].id==id{
                *idle=None;
                if t.wrapping_sub(at)>4000{w.stand(id,&POSTS[i].spot,true);return Some((i,id,t))}
                return held
            }
            if want.is_none()&&slots[i].id==id&&w.exists(id)==Some(true)&&t.wrapping_sub(*idle.get_or_insert(t))<Self::GRACE{return held}
            if w.exists(id)==Some(true)&&slots[i].id==id{w.stand(id,&POSTS[i].spot,false)}
        }
        *idle=None;
        want.map(|i|{let id=slots[i].id;w.stand(id,&POSTS[i].spot,true);(i,id,t)})
    }

    /// A dealer alone at his table does not stand like a statue: the ones he can see open, deal, turn and gather, each in his own
    /// time. The one whose table plays is left to it.
    pub(super) fn pit(&mut self,w:&mut impl World,rig:&mut impl Rig,p:Player,t:u32){
        let mut taken=vec![self.held.map(|h|h.1),self.second.map(|h|h.1),Some(self.motion.id).filter(|i|i.valid())];taken.extend(self.more.iter().map(|h|h.map(|h|h.1)));
        for m in &mut self.pit{if m.id.valid()&&taken.contains(&Some(m.id)){m.stop(w,rig)}}
        if self.pit_at.is_some_and(|a|t.wrapping_sub(a)<30){return}self.pit_at=Some(t);
        let mut chosen=[None;PIT];let mut nearest=[f32::MAX;PIT];
        for (i,(k,post)) in self.slots.iter().zip(POSTS.iter()).enumerate(){
            let s=&post.spot;if !k.own||k.reveal!=0||taken.contains(&Some(k.id))||(s.p[2]-p.p[2]).abs()>0.8{continue}
            let d=gap(p.p,s.p);if !(square(2.2)..square(20.)).contains(&d){continue}
            // somebody in the middle of a stroke finishes it
            let moves=self.pit.iter().any(|m|m.id==k.id);let mut rank=if moves{d-60.}else{d};
            if rank>=nearest[PIT-1]{continue}
            // and nobody begins in the middle of one
            let Some((pose,age))=chore(i,t).filter(|c|moves||c.1<130) else{continue};let _=age;
            if !k.usable(w,s,p)||!w.visible(k.id)||!w.in_view(k.id)||!w.calm(k.id,p.who)||!w.settled(k.id,s)||!rig.compatible(k.id,s.action){continue}
            let mut pick=Some((i,k.id,pose));
            for j in 0..PIT{if rank<nearest[j]{core::mem::swap(&mut chosen[j],&mut pick);core::mem::swap(&mut nearest[j],&mut rank)}}
        }
        for m in &mut self.pit{if m.id.valid()&&!chosen.iter().flatten().any(|c|c.1==m.id){m.stop(w,rig)}}
        for (i,id,pose) in chosen.into_iter().flatten(){
            if let Some(n)=self.pit.iter().position(|m|m.id==id).or_else(||self.pit.iter().position(|m|!m.id.valid())){self.pit[n].apply(w,rig,id,&POSTS[i].spot,pose)}
        }
    }
    pub(super) fn rest(&mut self,w:&impl World,rig:&mut impl Rig){self.motion.stop(w,rig);for m in &mut self.pit{m.stop(w,rig)}}
    #[cfg(test)]
    pub(super) fn perform(&mut self,w:&mut impl World,rig:&mut impl Rig,p:Player,
                          table:Option<&[u8]>,seat:Option<u8>,beat:Option<(u8,u32)>){
        self.perform_stage(w,rig,p,table,seat,beat,None)
    }
    pub(super) fn perform_stage(&mut self,w:&mut impl World,rig:&mut impl Rig,p:Player,
                            table:Option<&[u8]>,seat:Option<u8>,beat:Option<(u8,u32)>,
                            strokes:Option<crate::display::DealerStrokes>){
        let Some((index,post))=POSTS.iter().enumerate()
            .find(|(_,a)|a.card && Some(a.code)==table && p.can_talk) else{
                self.motion.stop(w,rig);return
            };
        let gesture=match (post.blackjack,strokes){
            (true,Some(clock))=>crate::actions03::dealer(post.code,seat,clock),
            (false,Some(clock)) if matches!(post.code,b"13"|b"14"|b"15"|b"F1"|b"16")=>
                poker_pitch::pose(post.code==b"16",clock,seat),
            _=>beat.and_then(|(cue,ms)|track(cue,ms,post.blackjack,seat))
        };
        let Some(frame)=gesture else{self.motion.stop(w,rig);return};
        let k=self.slots[index];let s=&post.spot;
        if !k.own || k.reveal!=0 || !k.usable(w,s,p) || !p.close(s) ||
           gap(p.p,s.p)>square(4.25) || !w.visible(k.id) || !w.calm(k.id,p.who) ||
           !w.settled(k.id,s) || !w.feet(k.id).is_some_and(|q|gap(q,s.p)<square(0.36)) ||
           !rig.compatible(k.id,s.action) {
            self.motion.stop(w,rig);return
        }
        self.motion.apply(w,rig,k.id,s,frame);
    }
}

// The SDK defines rotations as XYZ degrees relative to the ped's own animation.
// Add a small lean, gaze, lift, card push and return. Do not overwrite the
// scenario, directly control the root, or claim hand-to-card IK.
// Bone tag algorithm and two independent examples from ViceHook 0.23.0 main.h.
const fn tag(s:&[u8])->i32{
    let mut hash=0u32;let mut i=0;
    while i<s.len(){
        hash=(hash<<4)+s[i] as u32;
        let high=hash&0xf0000000;
        hash^=high>>24;hash &= !high;i+=1;
    }
    ((hash%0xfe8f)+0x170) as i32
}
const _:()=assert!(tag(b"SKEL_HEAD")==0x5226 && tag(b"SKEL_R_FOREARM")==0xd3ab);
const TAGS:[i32;8]=[tag(b"SKEL_SPINE2"),tag(b"SKEL_HEAD"),
    tag(b"SKEL_L_UPPERARM"),tag(b"SKEL_L_FOREARM"),tag(b"SKEL_L_HAND"),
    tag(b"SKEL_R_UPPERARM"),tag(b"SKEL_R_FOREARM"),tag(b"SKEL_R_HAND")];
type Pose=[V;TAGS.len()];
/// How many of them move at once.
const PIT:usize=3;
/// What the dealer of this post does by himself at this moment: a round of his own game in about a quarter of a minute, to another
/// chair each time, with a rest behind it. None: he stands in his own idle way.
/// Also how long ago that stroke began.
fn chore(i:usize,t:u32)->Option<(Pose,u32)>{
    use crate::display::DealerStroke::*;let post=&POSTS[i];
    let long=13_600+(i as u32*1_733)%3_900;let at=t.wrapping_add(i as u32*4_211);let (turn,u)=(at/long,at%long);
    let seat=(1+(turn.wrapping_mul(7).wrapping_add(i as u32*3))%5) as u8;let other=(1+(turn.wrapping_mul(3).wrapping_add(i as u32*2+1))%5) as u8;
    if post.blackjack{
        for (from,stroke,n) in [(10_800,Gather,seat),(9_000,Turn,seat),(7_300,Give(1),other),(5_900,Give(2),other),(4_500,Give(1),seat),(3_300,Give(1),seat),(0,Opening,seat)]{
            if u>=from{return crate::actions03::dealer(post.code,Some(n),[Some((stroke,u-from)),None]).map(|q|(q,u-from))}
        }
        return None
    }
    if matches!(post.code,b"13"|b"14"|b"15"|b"F1"|b"16"){
        let six=|n:u8|1+(n+turn as u8)%6;
        for (from,stroke,n) in [(12_300,Gather,six(seat)),(10_300,Give(1),six(3)),(8_600,Give(1),six(3)),(6_000,Give(3),six(3)),(4_000,Give(1),six(5)),(3_200,Give(1),six(4)),(2_400,Give(1),six(3)),(1_600,Give(1),six(2)),(800,Give(1),six(1)),(0,Give(1),six(0))]{
            if u>=from{return poker_pitch::pose(post.code==b"16",[Some((stroke,u-from)),None],Some(n)).map(|q|(q,u-from))}
        }
        return None
    }
    // baccarat, craps and the wheels: a hand of cards or a round of chips pushed out, one more, and the sweep
    let side=Some([2u8,4,5,6,8][seat as usize-1]);
    for (from,cue) in [(11_400,2),(9_300,5),(6_700,3),(5_000,4),(3_600,2),(2_200,4),(0,3)]{if u>=from{return track(cue,u-from,false,side).map(|q|(q,u-from))}}
    None
}
fn ease(elapsed:f32,ms:f32)->f32{
    let u=(elapsed/ms).clamp(0.,1.);
    u*u*(3.-2.*u)
}
fn track(cue:u8,ms:u32,blackjack:bool,chair:Option<u8>)->Option<Pose>{
    // A ref on the guest's left is on the dealer's right. The two station
    // schemas count in opposite directions. Poker end chairs 3 and 7 are scenery.
    let side=if blackjack {
        [1.,0.56,0.,-0.56,-1.].get(chair.unwrap_or(3).saturating_sub(1) as usize).copied().unwrap_or(0.)
    }else{
        match chair{Some(2|4)=>-0.76,Some(6|8)=>0.76,_=>0.}
    };
    let t=ms as f32;
    let (lean,gaze,draw,push,release,sweep)=match cue{
        3|4=>{
            // Pick up, player, dealer up, player, hole. The two dealer cards
            // stay closer. The felt view launches cards on this same clock.
            let cards=if cue==4{1}else{4};
            let end=180.+(cards-1) as f32*300.+245.;
            if t>=end+220.{return None}
            let lift=ease(t,180.)*(1.-ease(t-end,220.));
            let mut draw=0.;let mut push=0.;let mut flick=0.;let mut aim=0.;
            for n in 0..cards{
                let u=t-180.-300.*n as f32;
                let player=n%2==0;
                let reach=if player{1.}else{0.51};
                draw+=ease(u+164.,124.)*(1.-ease(u+40.,106.));
                let forward=ease(u+78.,157.)*(1.-ease(u-97.,139.));
                push+=reach*forward;
                flick+=ease(u+7.,72.)*(1.-ease(u-71.,107.));
                aim+=(if player{side}else{0.})*forward;
            }
            (lift,aim,draw,push,flick,0.)
        },
        5=>{
            // Gather across the rail and return to idle.
            if ms>=930{return None}
            let k=ease(t,300.)*(1.-ease(t-590.,340.));
            (k,side*k,0.,0.7*k,0.,k*(1.-2.*ease(t-200.,450.)))
        },
        2|6=>{
            if ms>=490{return None}
            let k=ease(t,185.)*(1.-ease(t-185.,305.));
            (0.38*k,side*k,0.,0.,0.,0.)
        },
        _=>return None,
    };
    Some([
        [7.*lean,0.,5.*gaze-3.*draw],
        [5.*lean+1.8*push,0.,9.*gaze-7.*draw],
        [-13.*lean-9.*draw,3.*draw,5.*lean],
        [1.*draw,-9.*lean-15.*draw,5.*draw],
        [4.*draw,0.,-6.*draw],
        [15.*lean+17.*push,3.*push,-7.*lean+11.*gaze+11.*sweep],
        [-4.*push,22.*lean-16.*push,7.*gaze+4.*sweep],
        [-5.*push+14.*release,3.*sweep,7.*gaze-5.*release],
    ])
}
#[cfg(test)]
pub(super) fn station_for_test(code:&[u8])->Spot{
    POSTS.iter().find(|post|post.code==code).unwrap().spot
}
#[cfg(test)]
#[test]
fn dealer_motion_sheet(){
    let formal=SPOTS.iter().find(|s|s.id==c"HL04").unwrap();
    assert_eq!(formal.models,[FORMAL;2]);
    assert_eq!(N,23);
    for (i,a) in POSTS.iter().enumerate(){
        assert!(a.spot.models==[FORMAL;2]||a.spot.models==[LADY;2]);
        assert_eq!(a.spot.role,Role::Dealer);
        assert!(a.spot.dedicated && a.code!=b"T01");
        assert!(POSTS[i+1..].iter().all(|b|a.code!=b.code && (gap(a.spot.p,b.spot.p)>1. || a.spot.p[2]!=b.spot.p[2])));
        let [x,y,z]=world(a.spot.p);let q=world(a.spot.at);
        let heading=(-a.spot.yaw.sin()*(q[0]-x)+a.spot.yaw.cos()*(q[1]-y))/gap([x,y,z],q).sqrt();
        assert!(heading>0.95,"{} faces away",a.spot.id.to_string_lossy())
    }
    assert_eq!(POSTS.iter().filter(|q|q.blackjack).count(),9);
    assert_eq!(POSTS.iter().filter(|q|q.card).count(),19);
    assert_eq!(TAGS.iter().collect::<std::collections::HashSet<_>>().len(),8);
    for q in [2,3,4,5,6]{
        for seat in 1..=8{
            let mut last=[0.;24];
            for ms in (0..1610).step_by(10){
                let frame=track(q,ms,true,Some(seat)).unwrap_or_default();
                for (i,&a) in frame.iter().flatten().enumerate(){
                    assert!(a.is_finite() && a.abs()<=32.5);
                    assert!((last[i]-a).abs()<4.5,"non-smooth gesture {ms} {q} axis {i}");
                    last[i]=a;
                }
            }
            assert_eq!(last,[0.;24]);
        }
    }
    let l=track(3,270,true,Some(1)).unwrap();let r=track(3,270,true,Some(5)).unwrap();
    assert!(l[1][2]>8.&&r[1][2]< -8.);
    let d=track(3,570,true,Some(1)).unwrap();
    assert!(d[5][0]<l[5][0] && d[1][2].abs()<0.1);
    assert!(track(3,1544,true,None).is_some() && track(3,1545,true,None).is_none());
    assert!(track(4,645,false,None).is_none() && track(1,0,true,None).is_none());
}

pub(super) trait Rig{
    fn compatible(&self,id:Id,idle:u64)->bool;
    fn set(&mut self,id:Id,tag:i32,degrees:V)->bool;
    fn clear(&mut self,id:Id,tag:i32);
}
#[derive(Clone,Copy,Default)]
pub(super) struct Motion{pub(super) id:Id,mask:u16,rejected:Id,model:u64}
impl Motion{
    pub(super) fn stop(&mut self,w:&impl World,rig:&mut impl Rig){
        if self.id.valid() && w.exists(self.id).is_none(){return}
        if self.id.valid() && w.exists(self.id)==Some(true) && w.matches(self.id,self.model){
            for (i,&tag) in TAGS.iter().enumerate(){
                if self.mask&(1<<i)!=0{rig.clear(self.id,tag)}
            }
        }
        self.id=Id::default();self.mask=0;self.model=0;
    }
    pub(super) fn apply(&mut self,w:&mut impl World,rig:&mut impl Rig,id:Id,s:&Spot,pose:Pose){
        if self.id!=id || self.model!=s.models[0]{self.stop(w,rig)}
        if self.rejected==id || (self.id.valid() && self.id!=id){return}
        // Clear only the same dealer model whose tags we claimed, including female posts.
        self.id=id;self.model=s.models[0];
        let first=self.mask==0;
        for (i,&tag) in TAGS.iter().enumerate(){
            if !rig.set(id,tag,pose[i]){
                // An unsupported tag or full SDK pool must not leave half a pose.
                self.stop(w,rig);self.rejected=id;
                w.log(s,c"dealer gesture declined, restored idle");return
            }
            self.mask|=1<<i;
        }
        if first{w.log(s,c"dealer gesture submitted")}
    }
}
/// The man at the upstairs wheel stands in the same place of his table as the two downstairs, within reach of the wheel and the bets,
/// and looks the way they look.
#[cfg(test)]
#[test]
fn all_three_wheels_have_their_man_in_the_same_place(){
    let own=|code:&str,s:&Spot|{let c=crate::display::Cloth::of(code).unwrap();let (u,v,_)=c.own([s.p[0],s.p[1],s.p[2]]);(u,v,c.heading(0.,1.))};
    let a=own("07",&station_for_test(b"07"));let b=own("08",&station_for_test(b"08"));let c=own("T01",SPOTS.iter().find(|s|s.id==c"HL04").unwrap());
    println!("07 {a:?} 08 {b:?} T01 {c:?}");
    for o in [b,c]{assert!((o.0-a.0).abs()<0.03&&(o.1-a.1).abs()<0.03,"{o:?} {a:?}")}
    assert!(c.0.abs()<0.6&&(0.4..1.2).contains(&c.1));
}
/// The dealers who work by themselves start and end every stroke at rest, never jerk, and are busy for a good part of the time.
#[cfg(test)]
#[test]
fn dealers_alone_at_their_tables_keep_moving_without_a_jerk(){
    for i in 0..N{
        let mut was=[[0f32;3];TAGS.len()];let mut busy=0;let mut worst=0f32;let mut at=(0,0,0.,0.);let steps=8_000;
        for k in 0..steps{
            let pose=chore(i,1_000_000+k*16);busy+=pose.is_some() as u32;let q=pose.map(|c|c.0).unwrap_or_default();if k==0{was=q}
            for (j,(a,b)) in q.iter().flatten().zip(was.iter().flatten()).enumerate(){assert!(a.is_finite()&&a.abs()<60.);if (a-b).abs()>worst{worst=(a-b).abs();at=(k,j,*b,*a)}}
            was=q;
        }
        let share=busy as f32/steps as f32;
        assert!(worst<5.,"{} jerks by {worst} {at:?}",POSTS[i].spot.id.to_string_lossy());
        assert!((0.25..0.95).contains(&share),"{} is busy {share}",POSTS[i].spot.id.to_string_lossy());
    }
}

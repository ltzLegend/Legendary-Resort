// Additive gestures use only the same five bone tags as the local player's
// existing action. They add expression to a verified native seated scenario.
// A handful of people at once. Never transfer a pose to a recycled handle.
pub(super) const ARMS:usize=4;
#[derive(Clone,Copy)]
struct Arm { id:Id, model:u64, mask:u8, /** what each joint was last told */ told:[V;5] }
const REST:Arm=Arm{id:Id(0,0),model:0,mask:0,told:[[0.;3];5]};
impl Arm {
    fn release(&mut self,w:&impl World,rig:&mut impl dealers::Rig){
        if !self.id.valid(){return}
        match w.exists(self.id){
            None=>return, // Defer until identity can be checked.
            Some(true) if w.matches(self.id,self.model)=>{
                for (j,name) in motions::TAG_NAMES.iter().enumerate(){
                    if self.mask&(1<<j)!=0{rig.clear(self.id,motions::tag(name))}
                }
            }
            _=>{}
        }
        *self=REST;
    }
    fn set(&mut self,w:&impl World,rig:&mut impl dealers::Rig,k:&mut Guest,s:&Spot,pose:[V;5]){
        if self.id.valid()&&self.id!=k.id{return}
        self.id=k.id;self.model=s.models[0];
        for (j,name) in motions::TAG_NAMES.iter().enumerate(){
            // A joint stays turned until it is told otherwise: a third of a degree is not worth the question.
            if self.mask&(1<<j)!=0&&(0..3).all(|c|(pose[j][c]-self.told[j][c]).abs()<0.33){continue}
            if !rig.set(k.id,motions::tag(name),pose[j]){
                self.release(w,rig);k.unsupported=true;
                return
            }
            self.mask|=1<<j;self.told[j]=pose[j];
        }
    }
}
/// Only who sits at a machine. At the tables everybody's arms are led by the table itself (solid_guest.rs), and between his moves he has his own little habits (guest_life.rs). Until
/// 31 December 2026 these gestures were still laid on top of that, nine tenths of a second at a time, on whoever sat near him: with every bet the arm that was led to the felt was turned
/// away again in every other picture (the owner: "his arm goes crazy when he's placing bets", "both npcs arms are glitching like crazy when they place bets").
fn action(i:usize,k:&Guest,t:u32)->Option<[V;5]>{
    if i>=BANKS||k.unsupported||!k.seen||k.verified.is_none_or(|a|t.wrapping_sub(a)>1800){return None}
    let ms=t.wrapping_sub(k.turn);
    let variant=(k.ticket.wrapping_add(i as u32)%3) as usize;
    let (cue,phase)=if ms<1650 {(1,ms)} else if k.won {(5,ms-1650)} else {(10,ms-1650)};
    if phase>900{return None}
    let mut pose=crate::actions03::guest(SEATS[i].id.to_bytes(),0,cue,phase)?;
    let strength=if cue==10{0.9}else{[0.71,0.84,0.78][variant]};
    for v in &mut pose{for f in v{*f*=strength}}
    Some(pose)
}
impl Players{
    pub fn stop(&mut self,w:&impl World,rig:&mut impl dealers::Rig){
        for a in &mut self.arms{a.release(w,rig)}
        self.frame=None
    }
    pub fn perform(&mut self,w:&impl World,rig:&mut impl dealers::Rig,p:Player,t:u32){
        if self.frame.is_some_and(|a|t.wrapping_sub(a)<32){return}
        self.frame=Some(t);
        let mut chosen=[None;ARMS];
        let mut nearest=[f32::MAX;ARMS];
        for (i,(s,k)) in SEATS.iter().zip(&self.guests).enumerate(){
            if !k.id.valid()||k.id==p.who||!inside(p,s,true,None){continue}
            let d=gap(p.p,s.p);
            if d>square(10.5){continue}
            let Some(pose)=action(i,k,t) else{continue};
            // Continue an existing stroke in preference to switching mid-clip.
            let mut rank=if self.arms.iter().any(|a|a.id==k.id){-1.}else{d};
            if rank>=nearest[ARMS-1] || !w.matches(k.id,s.models[0]) || !w.visible(k.id) || !w.in_view(k.id) ||
                !w.seated_calm(k.id,p.who)||!w.animating(k.id,s)||
                !w.feet(k.id).is_some_and(|q|gap(q,s.p)<square(0.46)&&(q[2]-s.p[2]).abs()<0.76)||
                !rig.compatible(k.id,s.action){continue}
            let mut pick=Some((i,k.id,pose));
            for j in 0..ARMS{
                if rank<nearest[j]{core::mem::swap(&mut chosen[j],&mut pick);core::mem::swap(&mut nearest[j],&mut rank)}
            }
        }
        for arm in &mut self.arms{
            if !chosen.iter().flatten().any(|a|a.1==arm.id){arm.release(w,rig)}
        }
        for (i,id,pose) in chosen.into_iter().flatten(){
            let target=self.arms.iter().position(|a|a.id==id).or_else(||self.arms.iter().position(|a|!a.id.valid()));
            if let Some(n)=target{self.arms[n].set(w,rig,&mut self.guests[i],&SEATS[i],pose)}
        }
    }
}

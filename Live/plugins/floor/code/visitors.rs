//! One update for the resort cast. The live controller and route simulation
//! use the same order and shared reservations. Never let a yielding call pass
//! an old player snapshot to the next section of the floor.
use super::*;

#[derive(Default)]
pub(super) struct Outside{
    pub pool:swimmers::Pool,
    pub loungers:leisure::Leisure,
}

pub(super) fn stage(r:&Room,shift:&dealers::Shift,patrons:&mut players::Players,active:Option<&'static [u8]>) {
    let high=SPOTS.iter().zip(r.slots.iter()).any(|(s,a)|
        s.id==c"HL04" && a.own && a.id.valid() && a.reveal==0);
    patrons.staffed(|c|if c==b"T01"{high}else{shift.working(c)});
    patrons.protect(active);
}
impl Outside{
    pub(super) fn tick(&mut self,r:&mut Room,w:&mut (impl swimmers::Swim+leisure::Recline),
        p:Player,h:u32,t:u32,deck:&mut shore::Deck,shift:&mut dealers::Shift,
        patrons:&mut players::Players,seats:bool,deal_at:Option<&[u8]>)->bool {
        population::tend(r,p,h,t,r.slots.iter().filter(|a|a.own).count()+shift.count()+patrons.count()+deck.count()+self.loungers.count()+self.pool.count());
        let held=if seats{patrons.reserved(p)}else{patrons.count()};
        let inside=shift.reserved()+held;
        let space=r.limit().saturating_sub(
            r.slots.iter().filter(|a|a.own).count()+inside+deck.count()+self.loungers.count());
        if self.pool.tick(r,w,p,h,t,space.min(swimmers::CAP).max(self.pool.visible())){return true}
        if self.loungers.tick(r,w,p,h,t,deck.count()+inside+self.pool.count()){return true}
        let water=self.loungers.count()+self.pool.count();
        if shift.tick(r,w,p,h,t,deck.count()+water+patrons.count(),deal_at){return true}
        if seats && patrons.tick(r,w,p,t,deck.count()+water+shift.reserved()){return true}
        // Retain space for the next wave coming down the steps. Reserve dry
        // seats before observers and never subtract an actor just for being hidden.
        let beds=if leisure::near(p.p) && p.p[1]>26. && (7..23).contains(&h) {
            self.loungers.count().max(7)
        }else{self.loungers.count()};
        let pool=if shore::near(p.p) && (6..23).contains(&h){
            self.pool.count().max(4)
        }else{self.pool.count()};
        let before=r.last_spawn;
        deck.tick_reserved(r,w,p,h,t,shift.reserved()+beds+pool+
            if seats{patrons.reserved(p)}else{patrons.count()});
        before!=r.last_spawn
    }
}

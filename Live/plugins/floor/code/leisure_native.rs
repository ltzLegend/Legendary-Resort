// Uses the existing positional scenario binding. Game::spawn has already
// masked the owned actor. No extra native IDs or animation dictionary calls.
impl crate::leisure::Recline for Game{
    // The loungers in the pools are the pool deck's now (plugin pooldeck, shelves.in, 30 December 2026): this pose of the game's own
    // stood upright in most evenings, and nobody lay there.
    fn ledges_installed(&self)->bool{false}
    fn supported(&self)->bool{unsafe{nativeExists(AT_SEAT)!=0}}
    fn bed_head(&self,id:Id,place:&crate::leisure::Place)->bool{
        performance::guest_head_point(id).is_some_and(|q|place.accepts_head(q))
    }
    fn loaded(&self,id:Id)->bool{yes(LOADED,&[id.0,id.1])}
    fn lie(&mut self,id:Id,s:&Spot)->bool{
        if !self.supported() || !no(ANY_SCENARIO,&[id.0,id.1,0]){return false}
        let at=world(s.p);
        call(AT_SEAT,&[id.0,id.1,s.action,xy(at),f(at[2]),f(s.yaw),u32::MAX as u64,0,crate::leisure::probe_chaise(s) as u64,0,f(-1.),0]);
        true
    }
}

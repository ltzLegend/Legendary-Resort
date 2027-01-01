// Optional 0.23.0 SDK layer on the script fibre only. No native money, game
// inventory, player outfits, prop registration or DLL detach callbacks here.
use super::*;
use crate::dealers::{self,FORMAL};
use std::sync::Mutex;
#[repr(C)]
#[derive(Clone,Copy)]
struct Ped64(u64,u64);
impl From<Id> for Ped64{fn from(i:Id)->Self{Self(i.0,i.1)}}
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{
    fn getHookFeature(name:*const c_char)->i32;
    fn pedBoneRotationSet(ped:Ped64,tag:i32,x:f32,y:f32,z:f32)->i32;
    fn pedBoneRotationClear(ped:Ped64,tag:i32);
    fn outfitSave(ped:Ped64)->u32;
    fn outfitApply(ped:Ped64,outfit:u32)->i32;
    fn outfitRelease(outfit:u32);
}
pub(super) struct Rig(bool);
impl Rig{
    pub(super) fn new()->Self{
        let ok=unsafe{getHookFeature(c"pedBoneRotationSet".as_ptr())==1
            && getHookFeature(c"pedBoneRotationClear".as_ptr())==1};
        message(if ok{c"41D dealer layer supported"}else{c"41D dealer layer unavailable; use native idle"});
        // the quick way for turned joints from the first guest on, not only once somebody sits at a table
        if ok{if let Some(l)=crate::quick::on(){message(l)}}
        Self(ok)
    }
}
impl dealers::Rig for Rig{
    fn compatible(&self,id:Id,idle:u64)->bool{
        self.0 && (no(ANY_SCENARIO,&[id.0,id.1,0]) || yes(USING,&[id.0,id.1,idle]))
    }
    fn set(&mut self,id:Id,tag:i32,[x,y,z]:V)->bool{
        unsafe{pedBoneRotationSet(id.into(),tag,x,y,z)!=0}
    }
    fn clear(&mut self,id:Id,tag:i32){unsafe{pedBoneRotationClear(id.into(),tag)}}
}
// The reload hook is synchronous on the script thread, possibly while an outfit
// is streaming. Store values only, never a live reference into a suspended frame.
#[derive(Clone,Copy,Default)]
struct Snapshot{
    roster:[Id;dealers::N], pending:Id, copy:u32,
}
static LIVE:Mutex<Snapshot>=Mutex::new(Snapshot{roster:[Id(0,0);dealers::N],pending:Id(0,0),copy:0});
pub(super) fn sync(shift:&dealers::Shift){
    if let Ok(mut book)=LIVE.try_lock(){book.roster=shift.owned()}
}
pub(super) fn dress(w:&mut Game,id:Id,s:&Spot){
    if s.role!=Role::Dealer || s.models[0]!=FORMAL{return}
    // dressed as the house wants him already (maker.rs)
    if super::worn::waistcoat(id)==Some(true){return}
    let donor=w.uniform;
    // Capture only another already verified dealer. A failed transfer keeps
    // the stock formal look. Never clone money, traits, tasks or a player.
    if !donor.valid() || donor==id || !w.matches(donor,FORMAL) || !w.visible(donor) || !w.matches(id,FORMAL){return}
    unsafe{
        if getHookFeature(c"outfitApply".as_ptr())!=1{return}
        let copy=outfitSave(donor.into());
        if copy==0{return}
        if let Ok(mut book)=LIVE.try_lock(){
            book.copy=copy;book.pending=id;
        }else{outfitRelease(copy);return}
        let applied=outfitApply(id.into(),copy)!=0;
        outfitRelease(copy);
        if let Ok(mut book)=LIVE.try_lock(){book.copy=0;book.pending=Id::default()}
        if w.matches(id,FORMAL){call(DISPLAY,&[id.0,id.1,0]);}
        w.log(s,if applied{c"matched dealer outfit"}else{c"retained base formal outfit"});
    }
}
// ViceHook itself clears additive rotations at reload. Remove the mod's own
// checked-out table staff only, with no waits and no model-only sweep.
pub(super) fn unload(){
    let Ok(mut live)=LIVE.try_lock() else{return};
    let snapshot=core::mem::take(&mut *live);
    drop(live);
    if snapshot.copy!=0{unsafe{outfitRelease(snapshot.copy)}}
    for mut id in snapshot.roster.into_iter().chain([snapshot.pending]) {
        let a=&[id.0,id.1];
        if id.valid() && yes(EXISTS,a) && yes(PED,a) && no(IS_PLAYER,a) &&
           matches!(read::<u64>(MODEL,a),Some(m) if m==FORMAL||m==dealers::LADY) {
            call(DELETE,&[&mut id as *mut Id as u64]);
        }
    }
}

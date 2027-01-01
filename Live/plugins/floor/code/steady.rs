// What runs beneath a dealer while the table works his hands. A man who is told to stand still has little ways of his own all the same: he scratches his nose, pulls at a cuff, one arm at
// a time, for one to five seconds, and the game holds that hand to his face by itself. Beneath our pose that was seen as a sleeve, a shoulder and an elbow that jumped to and fro by
// centimetres in every picture while the hand lay quite still (31 December 2026, the owner: "The dealer having the clipping and glitching arms and shirt looks bad"). So a plain clip in
// which he only stands and breathes runs beneath, the whole of him, for ever; it ends when his hands are his own again.
use super::*;
const PLAYING:u64=0x593B6EB7211B62A3;const END:u64=0x2BF15FF56800C95E;
const PLAIN:[(&str,&str);2]=[("ambient@scenarios@stand@generic@male_a@average@base","base"),("ambient@scenarios@stand@generic@female_a@average@base","base")];
fn plain(id:Id)->(u32,u32){let lady=read::<u64>(MODEL,&[id.0,id.1]).is_some_and(|m|m==crate::dealers::LADY);let c=PLAIN[lady as usize];(crate::cheers::joaat(c.0),crate::cheers::joaat(c.1))}
/// Who stands so, and when it was last looked after.
static STANDS:std::sync::Mutex<Vec<(Id,u32)>>=std::sync::Mutex::new(Vec::new());
/// Once a picture for everybody whose hands a table works.
pub(super) fn keep(id:Id,t:u32){
 let Ok(mut l)=STANDS.lock() else{return};let k=match l.iter().position(|q|q.0==id){Some(k)=>k,None=>{l.push((id,t.wrapping_sub(5000)));l.len()-1}};
 if t.wrapping_sub(l[k].1)<450{return}l[k].1=t;drop(l);unsafe{if nativeExists(PLAYING)==0{return}}
 let c=plain(id);if !super::gesture::fetch(c.0){if let Ok(mut l)=STANDS.lock(){if let Some(q)=l.iter_mut().find(|q|q.0==id){q.1=t.wrapping_sub(400)}}return}
 if !yes(PLAYING,&[id.0,id.1,c.0 as u64,c.1 as u64,3]){super::gesture::whole(id,c,true,0.35);}
}
/// His hands are his own again.
pub(super) fn end(id:Id){
 let Ok(mut l)=STANDS.lock() else{return};let Some(k)=l.iter().position(|q|q.0==id) else{return};l.swap_remove(k);drop(l);
 let c=plain(id);if unsafe{nativeExists(END)}!=0&&yes(EXISTS,&[id.0,id.1]){call(END,&[id.0,id.1,c.0 as u64,c.1 as u64,f(0.40)]);}
}
/// The plugin goes: everybody as he was.
pub(super) fn off(){let l=STANDS.lock().map(|l|l.clone()).unwrap_or_default();for (id,_) in l{end(id)}}

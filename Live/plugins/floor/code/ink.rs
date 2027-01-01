//! What this plugin draws over the picture is only written down here; a small script of its own (`painter`) draws the list of the last whole turn in every
//! picture. The overlay shows what was drawn in this very picture and nothing else, and the house's turn does not always fit into one: some of the hook's calls wait
//! for the game in its middle, and the picture in which such a turn ended had no lines in it. The lines in the corner of a table and the reels of the machine he
//! played at blinked, in one picture of eight on a quiet floor and one of four on a busy one (found 30 Dec 2026 by taking forty pictures of one corner).
#![allow(non_snake_case,clippy::too_many_arguments)]
use std::{ffi::{c_char,CStr,CString},sync::Mutex};
mod hook{
 use std::ffi::c_char;
 #[link(name="ViceHook",kind="raw-dylib")] extern "C"{
  pub fn scriptWait(ms:u32);
  pub fn drawRect(x:f32,y:f32,w:f32,h:f32,c:u32);
  pub fn drawLine(x:f32,y:f32,u:f32,v:f32,width:f32,c:u32);
  pub fn drawPoly(p:*const f32,n:i32,c:u32);
  pub fn drawText(s:*const c_char,x:f32,y:f32,size:f32,c:u32,align:i32);
  pub fn drawTextFont(s:*const c_char,x:f32,y:f32,size:f32,c:u32,align:i32,font:i32);
  pub fn drawImage(texture:i32,x:f32,y:f32,w:f32,h:f32,o:f32);
  pub fn drawImagePart(texture:i32,sx:f32,sy:f32,sw:f32,sh:f32,x:f32,y:f32,w:f32,h:f32,o:f32);
 }
}
enum Op{Rect([f32;4],u32),Line([f32;5],u32),Poly(Box<[f32]>,u32),Say(CString,[f32;3],u32,i32,Option<i32>),Image(i32,[f32;5]),Part(i32,[f32;9])}
static WRITTEN:Mutex<Vec<Op>>=Mutex::new(Vec::new());
static SHOWN:Mutex<(Vec<Op>,Option<std::time::Instant>)>=Mutex::new((Vec::new(),None));
fn keep(o:Op){if let Ok(mut k)=WRITTEN.lock(){if k.len()<4096{k.push(o)}}}
/// A new turn begins: what the last one has written down is whole now and is shown until the next one is.
pub(crate) fn turn(){if let (Ok(mut w),Ok(mut s))=(WRITTEN.lock(),SHOWN.lock()){std::mem::swap(&mut *w,&mut s.0);w.clear();s.1=Some(std::time::Instant::now())}}
/// The house rests: nothing of it stays in the picture.
pub(crate) fn rest(){if let (Ok(mut w),Ok(mut s))=(WRITTEN.lock(),SHOWN.lock()){w.clear();s.0.clear();s.1=None}}
/// In every picture. A turn that never ends (a second and a half) takes its lines with it.
pub(crate) extern "C" fn painter(){loop{if let Ok(s)=SHOWN.lock(){if s.1.is_some_and(|t|t.elapsed().as_millis()<1500){for o in s.0.iter(){draw(o)}}}unsafe{hook::scriptWait(0)}}}
fn draw(o:&Op){unsafe{match o{
 Op::Rect(r,c)=>hook::drawRect(r[0],r[1],r[2],r[3],*c),
 Op::Line(l,c)=>hook::drawLine(l[0],l[1],l[2],l[3],l[4],*c),
 Op::Poly(p,c)=>hook::drawPoly(p.as_ptr(),(p.len()/2) as i32,*c),
 Op::Say(s,p,c,a,Some(f))=>hook::drawTextFont(s.as_ptr(),p[0],p[1],p[2],*c,*a,*f),
 Op::Say(s,p,c,a,None)=>hook::drawText(s.as_ptr(),p[0],p[1],p[2],*c,*a),
 Op::Image(t,q)=>hook::drawImage(*t,q[0],q[1],q[2],q[3],q[4]),
 Op::Part(t,q)=>hook::drawImagePart(*t,q[0],q[1],q[2],q[3],q[4],q[5],q[6],q[7],q[8]),
}}}
pub(crate) unsafe fn drawRect(x:f32,y:f32,w:f32,h:f32,c:u32){keep(Op::Rect([x,y,w,h],c))}
pub(crate) unsafe fn drawLine(x:f32,y:f32,u:f32,v:f32,width:f32,c:u32){keep(Op::Line([x,y,u,v,width],c))}
pub(crate) unsafe fn drawPoly(p:*const f32,n:i32,c:u32){if p.is_null()||!(1..=4096).contains(&n){return}keep(Op::Poly(std::slice::from_raw_parts(p,2*n as usize).into(),c))}
pub(crate) unsafe fn drawText(s:*const c_char,x:f32,y:f32,size:f32,c:u32,align:i32){if s.is_null(){return}keep(Op::Say(CStr::from_ptr(s).to_owned(),[x,y,size],c,align,None))}
pub(crate) unsafe fn drawTextFont(s:*const c_char,x:f32,y:f32,size:f32,c:u32,align:i32,font:i32){if s.is_null(){return}keep(Op::Say(CStr::from_ptr(s).to_owned(),[x,y,size],c,align,Some(font)))}
pub(crate) unsafe fn drawImage(t:i32,x:f32,y:f32,w:f32,h:f32,o:f32){keep(Op::Image(t,[x,y,w,h,o]))}
pub(crate) unsafe fn drawImagePart(t:i32,sx:f32,sy:f32,sw:f32,sh:f32,x:f32,y:f32,w:f32,h:f32,o:f32){keep(Op::Part(t,[sx,sy,sw,sh,x,y,w,h,o]))}

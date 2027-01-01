// The house's own hood: white, aqua at the wrists, poker chips down the sleeves, LEGENDARY POKER on the chest. The game has a white hood
// (F327EF58) whose print lies over the whole piece, both sleeves, front and back. It keeps its prints in one table, sorted by their
// numbers: each names the picture that is laid on, how it is placed, and how fine the finished cloth is. Here the picture of that one
// print is exchanged for one of the resort's own sheets (merch96.py), before anybody is dressed. Nothing of the game's files is changed,
// and nothing at all when the table does not look as it was found (build 1794606036, 23 Dec 2026).
use super::*;
#[link(name="ViceHook",kind="raw-dylib")] extern "C"{fn getGameImage(size:*mut u64)->*const u8;}
#[link(name="kernel32",kind="raw-dylib")] extern "system"{fn GetCurrentProcess()->*mut c_void;fn ReadProcessMemory(p:*mut c_void,at:*const c_void,to:*mut c_void,n:usize,got:*mut usize)->i32;fn WriteProcessMemory(p:*mut c_void,at:*mut c_void,from:*const c_void,n:usize,put:*mut usize)->i32;}
fn look<const N:usize>(at:usize)->Option<[u8;N]>{let mut b=[0u8;N];let mut n=0;(at>=0x10000&&unsafe{ReadProcessMemory(GetCurrentProcess(),at as *const c_void,b.as_mut_ptr().cast(),N,&mut n)}!=0&&n==N).then_some(b)}
fn p8(at:usize)->Option<u64>{look::<8>(at).map(u64::from_le_bytes)}
fn p4(at:usize)->Option<u32>{look::<4>(at).map(u32::from_le_bytes)}
fn put(at:usize,b:&[u8])->Option<()>{let mut n=0;(unsafe{WriteProcessMemory(GetCurrentProcess(),at as *mut c_void,b.as_ptr().cast(),b.len(),&mut n)}!=0&&n==b.len()).then_some(())}
const OWNER:usize=0x8F02DD8;const KIND:u64=0x6202AD0;const ROW:usize=224;const HOODS:u32=0x70D4BE6A;
/// The print of the white hood, its picture, and ours.
const PRINT:u32=0x2E447493;const THEIRS:u64=0xF5624A62732C07B7;const OURS:u64=0xFFFF7D499AF8F19D;
pub(super) const HOOD:u32=0xF327EF58;
/// Lays our picture on. True when it lies there.
pub(super) fn ours()->bool{(||{
 let mut n=0u64;let g=unsafe{getGameImage(&mut n)} as usize;if g==0||n<OWNER as u64+8{return None}
 let o=p8(g+OWNER)? as usize;if p8(o)?!=g as u64+KIND{return None}
 let count=p4(o+8)? as usize;let list=p8(o+0x10)? as usize;if !(1000..60000).contains(&count){return None}
 let (mut a,mut b)=(0,count);while a<b{let m=(a+b)/2;if p4(list+m*ROW+4)?<PRINT{a=m+1}else{b=m}}
 let r=list+a*ROW;if a>=count||p4(r+4)?!=PRINT||p4(r+0x6C)?!=HOODS||p8(r+0xA0)?!=0x1_0000_0001{return None}
 let l=p8(r+0xA8)? as usize;match p8(l+8)?{OURS=>return Some(()),THEIRS=>{}_=>return None}
 // the whole piece, edge to edge, and finer than the game's
 for (at,v) in [(0x20,1f32),(0x24,0.),(0x30,0.),(0x34,1.),(0x40,0.),(0x44,0.)]{put(r+at,&v.to_le_bytes())?}
 put(r+0x98,&[0,8,0,8,0,8,0,8])?;put(l+8,&OURS.to_le_bytes())
})().is_some()}

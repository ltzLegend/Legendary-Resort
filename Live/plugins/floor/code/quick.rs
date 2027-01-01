// Turning a joint: before every use ViceHook asks Windows whether the figure's skeleton may be read, twice for each joint, and
// again every frame for every joint that is turned. Windows walks through the whole block of memory for the answer (0.1 to 0.2 ms
// a time in this game), so that fifty joints cost 17 ms of every frame (measured 22 Dec 2026). The answer does not change from
// one joint to the next: it is remembered for a quarter of a second. The game hands its scripts to whichever of its workers is
// free, so the memory belongs to all threads, one at a time; who finds it taken asks Windows (until 23 Dec 2026 only the first
// thread was served, and nearly every question went the long way again). Only ViceHook's own way of asking is led here, and it is
// put back when the plugin goes.
use core::ffi::c_void;use std::sync::atomic::{AtomicUsize,AtomicPtr,Ordering::*};
/// What Windows says about a piece of memory: where it begins, who made it, how big it is, what may be done with it.
#[repr(C)]#[derive(Clone,Copy)]
pub(crate) struct About{base:usize,made:usize,first:u32,part:u16,_a:u16,size:usize,state:u32,may:u32,kind:u32,_b:u32}
type Ask=unsafe extern "system" fn(*const c_void,*mut About,usize)->usize;
#[cfg(not(test))]
#[link(name="kernel32",kind="raw-dylib")]
extern "system"{fn GetModuleHandleW(name:*const u16)->*mut u8;fn GetProcAddress(m:*mut u8,name:*const u8)->*const c_void;fn VirtualProtect(at:*mut c_void,n:usize,to:u32,was:*mut u32)->i32;fn GetTickCount64()->u64;fn FlushInstructionCache(p:*mut c_void,at:*const c_void,n:usize)->i32;fn GetCurrentProcess()->*mut c_void;}
/// Where a loaded module keeps the address of a Windows call: its place from the module's start.
pub(crate) unsafe fn keeps(m:*const u8,dll:&[u8],call:&[u8])->Option<usize>{unsafe{
 let u16_=|o:usize|m.add(o).cast::<u16>().read_unaligned() as usize;let u32_=|o:usize|m.add(o).cast::<u32>().read_unaligned() as usize;
 let same=|o:usize,n:&[u8]|{for (i,&c) in n.iter().enumerate(){if m.add(o+i).read().to_ascii_lowercase()!=c.to_ascii_lowercase(){return false}}m.add(o+n.len()).read()==0};
 if u16_(0)!=0x5A4D{return None}let pe=u32_(0x3c);if u32_(pe)!=0x4550||u16_(pe+24)!=0x20b{return None}
 let mut d=u32_(pe+24+112+8);if d==0{return None}
 for _ in 0..200{
    let (names,name,table)=(u32_(d),u32_(d+12),u32_(d+16));if name==0{return None}d+=20;
    if !same(name,dll){continue}
    let list=if names!=0{names}else{table};
    for i in 0..4000{let e=m.add(list+8*i).cast::<u64>().read_unaligned();if e==0{break}if e>>63==0&&same((e&0x7fff_ffff) as usize+2,call){return Some(table+8*i)}}
 }
 None
}}
static PLACE:AtomicUsize=AtomicUsize::new(0);static REAL:AtomicPtr<c_void>=AtomicPtr::new(core::ptr::null_mut());static TAKEN:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
/// The answers. Windows says up to where the memory goes on in the same way: until there it is the same answer for every page, only
/// its beginning and what is left of the way differ. (Until 23 Dec 2026 one page was remembered at a time, and whoever reads a
/// long stretch asks for each page of it.)
const N:usize=48;
#[derive(Clone,Copy)]struct Known{from:usize,to:usize,at:u64,about:About}
impl Known{
 /// How long an answer counts, in milliseconds. The longer the stretch the slower Windows is with it (1 ms and more for the game's
 /// big heaps) and the less it changes; ViceHook reads with a net under it in any case.
 fn life(&self)->u64{if self.to-self.from>=8<<20{2000}else{250}}
}
struct Memo{list:[Known;N],last:usize}
impl Memo{
 const fn new()->Self{Memo{list:[Known{from:0,to:0,at:0,about:About{base:0,made:0,first:0,part:0,_a:0,size:0,state:0,may:0,kind:0,_b:0}};N],last:0}}
 fn find(&mut self,page:usize,now:u64)->Option<About>{
    let here=|k:&Known|k.from<=page&&page<k.to&&now.wrapping_sub(k.at)<k.life();
    if !here(&self.list[self.last]){self.last=self.list.iter().position(here)?}
    let k=&self.list[self.last];Some(About{base:page,size:k.to-page,..k.about})
 }
 fn keep(&mut self,page:usize,about:About,now:u64){
    let Some(to)=page.checked_add(about.size)else{return};if about.base!=page||to<=page{return}
    // what lies inside the new stretch is said again, better; otherwise the oldest one makes room
    let i=self.list.iter().position(|k|k.to!=0&&page<=k.from&&k.to<=to).unwrap_or_else(||(0..N).max_by_key(|&i|if self.list[i].to==0{u64::MAX}else{now.wrapping_sub(self.list[i].at)}).unwrap_or(0));
    self.list[i]=Known{from:page,to,at:now,about};self.last=i;
 }
}
struct Memory(core::cell::UnsafeCell<Memo>);
// only ever touched by the one who has set TAKEN
unsafe impl Sync for Memory{}
static MEMORY:Memory=Memory(core::cell::UnsafeCell::new(Memo::new()));
/// For the test help: questions, those that Windows had to answer, and the microseconds it took for them; searches for a kind of thing.
static ASKED:AtomicUsize=AtomicUsize::new(0);static WINDOWS:AtomicUsize=AtomicUsize::new(0);static MICROS:AtomicUsize=AtomicUsize::new(0);static KINDS:AtomicUsize=AtomicUsize::new(0);static SEARCHES:AtomicUsize=AtomicUsize::new(0);
pub(crate) fn told()->String{format!("Quick: {} questions about memory, {} went to Windows, {:.1} ms; {} times a kind, {} searches",ASKED.swap(0,Relaxed),WINDOWS.swap(0,Relaxed),MICROS.swap(0,Relaxed) as f64/1e3,KINDS.swap(0,Relaxed),SEARCHES.swap(0,Relaxed))}
#[cfg(not(test))]
unsafe extern "system" fn quick(at:*const c_void,out:*mut About,n:usize)->usize{unsafe{
 let real:Ask=core::mem::transmute(REAL.load(Acquire));ASKED.fetch_add(1,Relaxed);
 let slow=||{let a=std::time::Instant::now();let r=real(at,out,n);WINDOWS.fetch_add(1,Relaxed);MICROS.fetch_add(a.elapsed().as_micros() as usize,Relaxed);r};
 if n<core::mem::size_of::<About>()||out.is_null(){return slow()}
 let page=at as usize&!0xfff;let now=GetTickCount64();
 if TAKEN.compare_exchange(false,true,Acquire,Relaxed).is_err(){return slow()}
 let k=(*MEMORY.0.get()).find(page,now);TAKEN.store(false,Release);
 if let Some(a)=k{out.write(a);return core::mem::size_of::<About>()}
 let r=slow();
 if r==core::mem::size_of::<About>()&&(*out).state==0x1000&&TAKEN.compare_exchange(false,true,Acquire,Relaxed).is_ok(){(*MEMORY.0.get()).keep(page,*out,now);TAKEN.store(false,Release)}
 r
}}
// Making a thing, a person or a car: the game wants the number of that kind of task, and ViceHook looks it up in the list of all
// types of the running program, some hundred thousand of them (35 to 40 ms on 23 Dec 2026). It remembers one kind only: while
// people, cars and things are made in turn, as after every arrival, each of them searched again, and the picture stood still for
// it. Here all kinds are remembered. Only for the one ViceHook this was read from; its first bytes are put back when the plugin goes.
mod kinds{
 use super::*;use std::sync::atomic::{AtomicU32,AtomicU64};
 pub(super) const STAMP:u32=0x6B26FE96;pub(super) const SIZE:u32=0x2F2000;pub(super) const HERE:usize=0x84AF0;const PROGRAM:usize=0x84F70;const READ:usize=0x838B0;
 pub(super) const FIRST:[u8;16]=[0x40,0x56,0x41,0x55,0x48,0x83,0xEC,0x68,0x48,0x8B,0xF1,0xE8,0x70,0x04,0x00,0x00];
 static BASE:AtomicUsize=AtomicUsize::new(0);
 struct Kind{program:AtomicU64,kind:AtomicU64,number:AtomicU32}
 static KNOWN:[Kind;12]=[const{Kind{program:AtomicU64::new(0),kind:AtomicU64::new(0),number:AtomicU32::new(0)}};12];
 /// The number of a kind in the list of a program. `read` is ViceHook's own careful way of reading: false when it may not.
 /// Program: +0x144 how many stretches, +0x148 where they are; a stretch: module, ?, first number, end; module +0x30 its types,
 /// 136 bytes each, the kind at +0x10.
 pub(super) fn search(program:u64,kind:u64,read:&mut dyn FnMut(u64,&mut [u8])->bool)->u32{
    let mut b=[0u8;24];let mut long=|at:u64,read:&mut dyn FnMut(u64,&mut [u8])->bool|{let mut b=[0u8;8];read(at,&mut b).then(||u64::from_le_bytes(b))};
    let Some(table)=long(program+0x148,read)else{return 0};let Some(many)=long(program+0x144,read)else{return 0};
    let mut buf=vec![0u8;136*2048];
    for i in 0..(many as u32).min(64) as u64{
        if !read(table+24*i,&mut b){continue}let w=|o:usize|u32::from_le_bytes(b[o..o+4].try_into().unwrap());
        let (first,end)=(w(16),w(20));let Some(types)=long(u64::from_le_bytes(b[..8].try_into().unwrap())+0x30,read)else{continue};
        let mut at=first;
        while at<end{let n=(end-at).min(2048) as usize;if !read(types+(at-first) as u64*136,&mut buf[..n*136]){break}
            if let Some(k)=(0..n).find(|k|buf[k*136+16..k*136+24]==kind.to_le_bytes()){return at+k as u32}at+=n as u32}
    }
    0
 }
 #[cfg(not(test))]
 unsafe extern "system" fn number(kind:u64)->u32{unsafe{
    KINDS.fetch_add(1,Relaxed);let base=BASE.load(Acquire);
    let program:unsafe extern "system" fn()->u64=core::mem::transmute(base+PROGRAM);let read:unsafe extern "system" fn(u64,*mut u8,usize)->u8=core::mem::transmute(base+READ);
    let p=program();if p==0{return 0}
    for k in &KNOWN{if k.kind.load(Acquire)==kind&&k.program.load(Acquire)==p{return k.number.load(Acquire)}}
    SEARCHES.fetch_add(1,Relaxed);
    let n=search(p,kind,&mut |at,to|read(at,to.as_mut_ptr(),to.len())!=0);if n==0{return 0}
    // a free place, or one of a program that is gone
    let k=KNOWN.iter().find(|k|k.program.load(Acquire)==0).or_else(||KNOWN.iter().find(|k|k.program.load(Acquire)!=p));
    if let Some(k)=k{k.kind.store(0,Release);k.number.store(n,Release);k.program.store(p,Release);k.kind.store(kind,Release)}
    n
 }}
 #[cfg(not(test))]
 unsafe fn write(at:*mut u8,b:&[u8;16])->bool{unsafe{let mut was=0;if VirtualProtect(at.cast(),16,0x40,&mut was)==0{return false}core::ptr::copy_nonoverlapping(b.as_ptr(),at,16);let mut x=0;VirtualProtect(at.cast(),16,was,&mut x);FlushInstructionCache(GetCurrentProcess(),at.cast(),16);true}}
 fn jump(to:u64)->[u8;16]{let mut b=[0xCCu8;16];b[..6].copy_from_slice(&[0xFF,0x25,0,0,0,0]);b[6..14].copy_from_slice(&to.to_le_bytes());b}
 #[cfg(not(test))]
 pub(super) unsafe fn on(m:*mut u8)->bool{unsafe{
    let r=|o:usize|m.add(o).cast::<u32>().read_unaligned();let pe=r(0x3c) as usize;if r(pe+8)!=STAMP||r(pe+24+56)!=SIZE{return false}
    let at=m.add(HERE);if core::slice::from_raw_parts(at,16)!=FIRST{return false}
    BASE.store(m as usize,Release);if write(at,&jump(number as *const () as u64)){true}else{BASE.store(0,Release);false}
 }}
 #[cfg(not(test))]
 pub(super) unsafe fn off(){unsafe{let base=BASE.swap(0,AcqRel);if base==0{return}let at=(base+HERE) as *mut u8;if core::slice::from_raw_parts(at,16)==jump(number as *const () as u64){write(at,&FIRST);}}}
 #[cfg(test)]mod kinds_tests{use super::*;
  #[test]fn a_kind_is_found_in_any_stretch(){
    // a small program: two stretches of 3000 and 5000 types
    let mut m=std::collections::BTreeMap::new();m.insert(0x1144u64,2u32.to_le_bytes().to_vec());m.insert(0x1148,0x2000u64.to_le_bytes().to_vec());
    let e=|m:u64,a:u32,b:u32|[&m.to_le_bytes()[..],&[0;8],&a.to_le_bytes(),&b.to_le_bytes()].concat();m.insert(0x2000,e(0x3000,100,3100));m.insert(0x2018,e(0x4000,3100,8100));
    m.insert(0x3030,0x10_0000u64.to_le_bytes().to_vec());m.insert(0x4030,0x20_0000u64.to_le_bytes().to_vec());
    let types=|n:usize,seed:u64|{let mut v=vec![0u8;136*n];for i in 0..n{v[i*136+16..i*136+24].copy_from_slice(&(seed+i as u64).to_le_bytes())}v};m.insert(0x10_0000,types(3000,1_000_000));m.insert(0x20_0000,types(5000,2_000_000));
    // the two numbers of the head lie side by side
    let mut asked=0;let mut read=|at:u64,to:&mut [u8]|{asked+=1;if at==0x1144{to.copy_from_slice(&[&2u32.to_le_bytes()[..],&[0;4]].concat()[..to.len()]);return true}let Some((s,b))=m.range(..=at).next_back()else{return false};let o=(at-s) as usize;if o+to.len()>b.len(){return false}to.copy_from_slice(&b[o..o+to.len()]);true};
    assert_eq!(search(0x1000,1_000_000,&mut read),100);assert_eq!(search(0x1000,1_002_999,&mut read),3099);assert_eq!(search(0x1000,2_000_000,&mut read),3100);assert_eq!(search(0x1000,2_004_999,&mut read),8099);assert_eq!(search(0x1000,77,&mut read),0);assert!(asked>10);
    assert_eq!(search(0x9000,1,&mut |_,_|false),0);
  }
  #[test]fn the_jump_says_where_to(){let b=jump(0x1122_3344_5566_7788);assert_eq!(b[..6],[0xFF,0x25,0,0,0,0]);assert_eq!(u64::from_le_bytes(b[6..14].try_into().unwrap()),0x1122_3344_5566_7788)}
 }
}
/// Leads ViceHook's question here. Called on the script's thread; says what it did, once.
#[cfg(not(test))]
pub(crate) fn on()->Option<&'static std::ffi::CStr>{unsafe{
 if PLACE.load(Acquire)!=0{return None}
 static TRIED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);if TRIED.swap(true,AcqRel){return None}
 let wide=|s:&str|s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
 let m=GetModuleHandleW(wide("ViceHook.dll").as_ptr());let k=GetModuleHandleW(wide("kernel32.dll").as_ptr());if m.is_null()||k.is_null(){return Some(c"Floor47 joints: the slow way (no module)")}
 let real=GetProcAddress(k,c"VirtualQuery".as_ptr().cast());let Some(p)=keeps(m,b"KERNEL32.dll",b"VirtualQuery") else{return Some(c"Floor47 joints: the slow way (no such call)")};
 let at=m.add(p).cast::<*const c_void>();if real.is_null()||at.read_volatile()!=real{return Some(c"Floor47 joints: the slow way (someone else is there)")}
 let mut was=0;if VirtualProtect(at.cast(),8,4,&mut was)==0{return Some(c"Floor47 joints: the slow way (not allowed)")}
 REAL.store(real.cast_mut(),Release);PLACE.store(at as usize,Release);
 (*at.cast::<AtomicPtr<c_void>>()).store(quick as *mut c_void,Release);let mut x=0;VirtualProtect(at.cast(),8,was,&mut x);
 Some(if kinds::on(m){c"Floor47 joints: the quick way, all kinds of things remembered"}else{c"Floor47 joints: the quick way, one kind of thing remembered"})
}}
#[cfg(not(test))]
pub(crate) fn off(){unsafe{
 kinds::off();
 let p=PLACE.swap(0,AcqRel);if p==0{return}let at=p as *mut *const c_void;
 if at.read_volatile()!=quick as *const c_void{return}
 let mut was=0;if VirtualProtect(at.cast(),8,4,&mut was)!=0{(*at.cast::<AtomicPtr<c_void>>()).store(REAL.load(Acquire),Release);let mut x=0;VirtualProtect(at.cast(),8,was,&mut x);}
}}
/// Another plugin is loaded beside this one.
#[cfg(not(test))]
pub(crate) fn loaded(name:&str)->bool{unsafe{!GetModuleHandleW(name.encode_utf16().chain(Some(0)).collect::<Vec<u16>>().as_ptr()).is_null()}}
#[cfg(test)] pub(crate) fn loaded(_:&str)->bool{false}
#[cfg(test)] pub(crate) fn on()->Option<&'static std::ffi::CStr>{None}
#[cfg(test)] pub(crate) fn off(){}
#[cfg(test)]
mod quick_tests{
 use super::*;
 /// The real loader file, laid out as Windows lays it out. Its call sits at 0x13c0b8 in ViceHook 0.23.0.
 #[test]fn one_answer_serves_the_whole_stretch(){
    let mut m=Memo::new();let a=|base:usize,size:usize|About{base,made:0x10000,first:4,part:0,_a:0,size,state:0x1000,may:4,kind:0x20000,_b:0};
    assert!(m.find(0x5000,10).is_none());m.keep(0x5000,a(0x5000,0x10000),1000);
    let q=m.find(0x9000,1100).unwrap();assert_eq!((q.base,q.size,q.may),(0x9000,0xC000,4));assert!(m.find(0x15000,1100).is_none()&&m.find(0x4000,1100).is_none());
    assert_eq!(m.find(0x14000,1249).unwrap().size,0x1000);assert!(m.find(0x9000,1250).is_none());
    // a long stretch counts longer
    m.keep(0x100_0000,a(0x100_0000,0x100_0000),1000);assert!(m.find(0x1ff_f000,2999).is_some()&&m.find(0x1ff_f000,3000).is_none());let mut m=Memo::new();m.keep(0x5000,a(0x5000,0x10000),1000);
    // an earlier beginning of the same stretch takes the place of the later one
    m.keep(0x3000,a(0x3000,0x12000),1300);assert_eq!(m.list.iter().filter(|k|k.to!=0).count(),1);assert_eq!(m.find(0x5000,1310).unwrap().size,0x10000);
    // more stretches than places: the oldest goes
    for i in 0..N{m.keep(0x100000+i*0x4000,a(0x100000+i*0x4000,0x1000),1400+i as u64)}assert!(m.find(0x5000,1410).is_none());assert!(m.find(0x100000,1449).is_some());
    // an answer about another place, or an empty one, is not kept
    let mut m=Memo::new();m.keep(0x5000,a(0x6000,0x1000),1);m.keep(0x5000,a(0x5000,0),1);m.keep(0x5000,a(0x5000,usize::MAX),1);assert!(m.list.iter().all(|k|k.to==0));
 }
 #[test]fn the_search_stands_where_it_was_read(){
    let Ok(b)=std::fs::read(std::env::var_os("LEGENDARY_TEST_VICEHOOK").unwrap_or_default()) else{return};
    let r=|o:usize|u32::from_le_bytes(b[o..o+4].try_into().unwrap());let pe=r(0x3c) as usize;assert_eq!((r(pe+8),r(pe+24+56)),(kinds::STAMP,kinds::SIZE));
    let n=u16::from_le_bytes(b[pe+6..pe+8].try_into().unwrap()) as usize;let s=pe+24+u16::from_le_bytes(b[pe+20..pe+22].try_into().unwrap()) as usize;
    let at=(0..n).find_map(|i|{let q=s+40*i;let (v,rs,p)=(r(q+12) as usize,r(q+16) as usize,r(q+20) as usize);(v<=kinds::HERE&&kinds::HERE<v+rs).then(||kinds::HERE-v+p)}).unwrap();
    assert_eq!(b[at..at+16],kinds::FIRST);
 }
 #[test]fn the_call_is_found_where_it_is(){
    let Ok(b)=std::fs::read(std::env::var_os("LEGENDARY_TEST_VICEHOOK").unwrap_or_default()) else{return};
    let r=|o:usize|u32::from_le_bytes(b[o..o+4].try_into().unwrap()) as usize;let pe=r(0x3c);let n=u16::from_le_bytes(b[pe+6..pe+8].try_into().unwrap()) as usize;let s=pe+24+u16::from_le_bytes(b[pe+20..pe+22].try_into().unwrap()) as usize;
    let mut m=vec![0u8;0x300000];m[..0x1000].copy_from_slice(&b[..0x1000]);
    for i in 0..n{let q=s+40*i;let (v,rs,p)=(r(q+12),r(q+16),r(q+20));m[v..v+rs].copy_from_slice(&b[p..p+rs])}
    unsafe{assert_eq!(keeps(m.as_ptr(),b"KERNEL32.dll",b"VirtualQuery"),Some(0x13c0b8));assert_eq!(keeps(m.as_ptr(),b"KERNEL32.dll",b"NoSuchCall"),None);assert_eq!(keeps(m.as_ptr(),b"nobody.dll",b"VirtualQuery"),None)}
    assert_eq!(core::mem::size_of::<About>(),48);
 }
}

// What a person wears, piece by piece, the way the game keeps it: his look hangs on the number at +0x9C of his record; it counts its
// pieces at +0x160 and keeps them from +0x168 in blocks of three, 0x28 bytes each, whose first word leads to what the piece is
// (+0x50 its name, +0x54 where it is worn). Read as ViceHook 0.31 does it; ours is 0.23 and cannot. Only in the build it was found in.
use super::*;
#[link(name="ViceHook",kind="raw-dylib")] extern "C"{fn getGameImage(size:*mut u64)->*const u8;}
#[link(name="kernel32",kind="raw-dylib")] extern "system"{fn GetCurrentProcess()->*mut c_void;fn ReadProcessMemory(p:*mut c_void,at:*const c_void,to:*mut c_void,n:usize,got:*mut usize)->i32;}
fn look<const N:usize>(at:usize)->Option<[u8;N]>{let mut b=[0u8;N];let mut n=0;(at>=0x10000&&unsafe{ReadProcessMemory(GetCurrentProcess(),at as *const c_void,b.as_mut_ptr().cast(),N,&mut n)}!=0&&n==N).then_some(b)}
fn p8(at:usize)->Option<usize>{look::<8>(at).map(|b|u64::from_le_bytes(b) as usize)}
fn p4(at:usize)->Option<u32>{look::<4>(at).map(u32::from_le_bytes)}
fn place(rva:usize,head:&[u8;12])->Option<usize>{let mut n=0;let g=unsafe{getGameImage(&mut n)} as usize;(g!=0&&(rva as u64)<n&&look::<12>(g+rva)?==*head).then_some(g+rva)}
/// (name, where it is worn) of every piece; nothing when it cannot be told.
pub(super) fn worn(id:Id)->Vec<(u32,u32)>{(||{
 let find=place(0x350170,&[0x56,0x48,0x83,0xEC,0x20,0xE8,0x56,0x71,0x0E,0x00,0x48,0x85])?;let look_of=place(0xFE83B0,&[0x89,0xC8,0x25,0x00,0x00,0x3E,0x00,0x3D,0x00,0x00,0x06,0x00])?;
 let mut who=id;let find:extern "win64" fn(*mut Id)->usize=unsafe{core::mem::transmute(find)};let look_of:extern "win64" fn(u32)->usize=unsafe{core::mem::transmute(look_of)};
 let e=find(&mut who);if e==0{return None}let n=p4(e+0x9C)?;if n==0{return None}let l=look_of(n);if l==0{return None}
 let count=p4(l+0x160)?.min(64) as usize;let mut out=vec![];
 for i in 0..count{let block=p8(l+0x168+i/3*8)?;let what=p8(block+i%3*0x28)?;out.push((p4(what+0x50)?,p4(what+0x54)?))}
 Some(out)
})().unwrap_or_default()}
/// For the log: what each of them wears, once.
pub(super) fn tell(who:impl Iterator<Item=Id>){
 static TOLD:std::sync::Mutex<Vec<(u64,u64)>>=std::sync::Mutex::new(Vec::new());let Ok(mut told)=TOLD.try_lock() else{return};
 for id in who.filter(|i|i.valid()){if told.len()>40||told.contains(&(id.0,id.1)){continue}let w=worn(id);if w.is_empty(){continue}told.push((id.0,id.1));
    let s:Vec<String>=w.iter().map(|(a,b)|format!("{b:08X}:{a:08X}")).collect();if let Ok(l)=std::ffi::CString::new(format!("Floor82 clothes {:X}: {}",id.0,s.join(" "))){unsafe{logLine(l.as_ptr())}}}
}
const VEST:u32=0x485EE834;pub(super) const JACKET:u32=0xB82D0DBA;
/// He wears the waistcoat, with a jacket over it.
pub(super) fn under_jacket(id:Id)->bool{let w=worn(id);w.iter().any(|p|p.1==VEST)&&w.iter().any(|p|p.1==JACKET)}
/// Whether he wears the waistcoat and no jacket over it; nothing while the game has not dressed him yet.
pub(super) fn waistcoat(id:Id)->Option<bool>{let w=worn(id);if w.len()<8{return None}Some(w.iter().any(|p|p.1==VEST)&&!w.iter().any(|p|p.1==JACKET))}
/// Whether she wears the long black tie; nothing while the game has not dressed her yet. The house's women deal in white shirt and tie: the game has no
/// waistcoat for them (the men's was tried on 30 December 2026: the shirt comes through its front), and it gives the tie to a good four in ten.
pub(super) fn tie(id:Id)->Option<bool>{let w=worn(id);if w.len()<8{return None}Some(w.contains(&(0xDAAE682D,0x5FC29285)))}
/// Whether this one wears that piece; nothing while the game has not dressed him yet.
pub(super) fn has(id:Id,piece:(u32,u32))->Option<bool>{let w=worn(id);if w.len()<8{return None}Some(w.contains(&piece))}
// ---- one piece put on a person: it has a key of twelve bytes, its files are asked for, then the game's own command puts it on
const EQUIP:u64=0x33E80177B03DA5B6;
#[repr(C,align(16))]struct Key([u8;16]);
fn object(id:Id)->Option<usize>{let find=place(0x350170,&[0x56,0x48,0x83,0xEC,0x20,0xE8,0x56,0x71,0x0E,0x00,0x48,0x85])?;let mut who=id;let find:extern "win64" fn(*mut Id)->usize=unsafe{core::mem::transmute(find)};let e=find(&mut who);(e!=0).then_some(e)}
fn key(id:Id,item:u32)->Option<Key>{key_of(id,item,0)}
fn key_of(id:Id,item:u32,pack:u32)->Option<Key>{
 let e=object(id)?;let g=p4(p8(e+0x20)?+0x264)?;let gender=(g!=0&&g!=0xF6A70676) as u32;let mut k=Key([0;16]);
 let make:extern "win64" fn(*mut Key,u32,u32,u32)=unsafe{core::mem::transmute(place(0x1A67930,&[0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x28,0x44,0x89,0xC0,0x44])?)};
 let good=|k:&Key|k.0[..4]==item.to_le_bytes()&&k.0[11]==0xFF;make(&mut k,item,gender,pack);
 if !good(&k){let plain:extern "win64" fn(*mut Key,u32,u32)=unsafe{core::mem::transmute(place(0x1A678A0,&[0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x28,0x44,0x89,0xC5,0x89])?)};k=Key([0;16]);plain(&mut k,item,gender)}
 k.0[10]=0x0F;good(&k).then_some(k)
}
fn ready(k:&Key)->bool{let Some(f)=place(0x19E4DD0,&[0x56,0x57,0x48,0x83,0xEC,0x28,0x48,0x89,0xCE,0x48,0x8D,0x7C]) else{return false};let f:extern "win64" fn(*const Key)->u8=unsafe{core::mem::transmute(f)};f(k)!=0}
fn want(k:&Key)->bool{
 #[repr(C,align(16))]struct Four([f32;4]);#[repr(C,align(16))]struct None8([u64;8]);let Some(f)=place(0x7A0E80,&[0x56,0x57,0x48,0x83,0xEC,0x78,0x4C,0x89,0xC8,0x4C,0x8B,0x8C]) else{return false};
 let f:extern "win64" fn(*mut Key,*const Key,u32,*const Four,*const None8,*const u64)->usize=unsafe{core::mem::transmute(f)};let (mut out,at,no)=(Key([0;16]),Four([0.;4]),None8([0;8]));f(&mut out,k,0,&at,&no,unsafe{no.0.as_ptr().add(4)});out.0[..12]==k.0[..12]
}
/// The game has the files of all these pieces, or is asked for them now. What it does not know for this body is no reason to wait.
pub(super) fn at_hand(id:Id,items:&[u32])->bool{let mut all=true;for &i in items{if let Some(k)=key(id,i){if !ready(&k){want(&k);all=false}}}all}
/// Whether the game knows this piece for this body yet: a family of pieces may come in only after one of it was worn.
pub(super) fn known(id:Id,item:u32)->bool{key(id,item).is_some()}
/// The key of a piece the game does not know yet, made by hand: all pieces of a man's wardrobe have the same middle (seen 24 Dec 2026). Some of them come in when they are asked for so.
fn by_hand(item:u32)->Key{let mut k=Key([0;16]);k.0[..4].copy_from_slice(&item.to_le_bytes());k.0[4..8].copy_from_slice(&0x44E21C90u32.to_le_bytes());k.0[8..12].copy_from_slice(&[1,4,0x0F,0xFF]);k}
/// Whether he can wear this piece now; one the game does not know is asked for meanwhile.
pub(super) fn can(id:Id,item:u32)->bool{if key(id,item).is_some(){return true}let k=by_hand(item);if ready(&k){return true}want(&k);false}
/// What somebody wears, for the log of a test run: piece and kind.
pub(super) fn text(id:Id)->String{worn(id).iter().map(|p|format!("{:08X}:{:08X}",p.0,p.1)).collect::<Vec<_>>().join(" ")}
/// Puts it on and waits until it is there.
pub(super) fn wear(id:Id,item:u32)->bool{wear_pack(id,item,0)}
/// The same out of a pack: one piece in several ways to be worn (a hood up or down).
pub(super) fn wear_pack(id:Id,item:u32,pack:u32)->bool{
 let Some(k)=key_of(id,item,pack).or_else(||(pack==0).then(||by_hand(item)).filter(ready)) else{return false};
 if !ready(&k){if !want(&k){return false}for _ in 0..240{unsafe{scriptWait(0)}if ready(&k){break}}if !ready(&k){return false}}
 let (lo,hi)=(u64::from_le_bytes(k.0[..8].try_into().unwrap()),u32::from_le_bytes(k.0[8..12].try_into().unwrap()) as u64);call(EQUIP,&[id.0,id.1,lo,hi,1]);
 for _ in 0..60{if worn(id).iter().any(|p|p.0==item){return true}unsafe{scriptWait(0)}}false
}
/// The same without waiting, for somebody who has lamps to keep alight: asks for the files, and gives the order once they are here. True when it was given.
#[allow(dead_code)] pub(super) fn wear_soon(id:Id,item:u32)->bool{
 let Some(k)=key_of(id,item,0).or_else(||Some(by_hand(item)).filter(ready)) else{want(&by_hand(item));return false};if !ready(&k){want(&k);return false}
 let (lo,hi)=(u64::from_le_bytes(k.0[..8].try_into().unwrap()),u32::from_le_bytes(k.0[8..12].try_into().unwrap()) as u64);call(EQUIP,&[id.0,id.1,lo,hi,1]);true
}
/// Takes these kinds off without waiting for it.
#[allow(dead_code)] pub(super) fn strip_soon(id:Id,kinds:&[u32]){
 #[repr(C)]struct Slice(*const u32,u32,u32);if !worn(id).iter().any(|p|kinds.contains(&p.1)){return}
 if let (Some(e),Some(f))=(object(id),place(0x27AB720,&[0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x30,0x48,0x85])){let f:extern "win64" fn(usize,*const Slice,usize,u8)=unsafe{core::mem::transmute(f)};f(e,&Slice(kinds.as_ptr(),kinds.len() as u32,0),0,0x1D);}
}
/// Takes off everything of these kinds.
pub(super) fn strip(id:Id,kinds:&[u32])->bool{
 #[repr(C)]struct Slice(*const u32,u32,u32);let on=|w:&[(u32,u32)]|w.iter().any(|p|kinds.contains(&p.1));if !on(&worn(id)){return true}
 let (Some(e),Some(f))=(object(id),place(0x27AB720,&[0x41,0x56,0x56,0x57,0x55,0x53,0x48,0x83,0xEC,0x30,0x48,0x85])) else{return false};
 let f:extern "win64" fn(usize,*const Slice,usize,u8)=unsafe{core::mem::transmute(f)};f(e,&Slice(kinds.as_ptr(),kinds.len() as u32,0),0,0x1D);
 for _ in 0..60{if !on(&worn(id)){return true}unsafe{scriptWait(0)}}false
}
// ---- the build of a person: named numbers in a store of the game (entries of twelve bytes: name, kind, two bytes, then the place of the
// value). The way there is the one ViceHook 0.31 goes for its body controls, read again in this build.
fn p1(at:usize)->Option<u8>{look::<1>(at).map(|b|b[0])}
fn store(id:Id)->Option<usize>{
 let mut n=0;let g=unsafe{getGameImage(&mut n)} as usize;let word=|rva:usize|look::<12>(g+rva);let (a,b)=(word(0x4D9FA40)?,word(0x4DB7870)?);
 if a[..5]!=[0x48,0x83,0xEC,0x28,0xE8]||a[9..12]!=[0x48,0x85,0xC0]||b[..3]!=[0x0F,0xB6,0x05]||b[7]!=0xBA{return None}
 let entity:extern "win64" fn(u32)->usize=unsafe{core::mem::transmute(g+0x4D9FA40)};let by_kind:extern "win64" fn(usize)->usize=unsafe{core::mem::transmute(g+0x4DB7870)};
 let e=object(id)?;let k=p4(e+0x9C)?;if k==0{return None}let ent=entity(k);if ent<0x10000{return None}let t=p1(g+0xABC3B18)? as usize;let mut part=0;
 for i in 0..6{let slot=p1(ent+0x18+t*6+i)?;if slot!=0x1E{part=p8(ent+0xA0+slot as usize*8)?;break}}if part==0{return None}
 let inner=p8(part+8)?;if inner==0{return None}let table=by_kind(inner);if table<0x10000{return None}let i=p1(table+0xC0+p1(g+0xA95DF30)? as usize)?;if i==0xFF{return None}p8(table+0x10+i as usize*8).filter(|s|*s>=0x10000)
}
/// Gives these numbers to him; how many of them he has.
pub(super) fn build(id:Id,numbers:&[(u32,f32)])->usize{
 let Some(s)=store(id) else{return 0};let Some(f)=place(0x4F95310,&[0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x55,0x53]) else{return 0};let f:extern "win64" fn(usize,u32,f32)=unsafe{core::mem::transmute(f)};
 let (Some(list),Some(n))=(p8(s+0x20),p4(s+0x50).map(|n|n as usize).filter(|n|(1..5000).contains(n))) else{return 0};let mut k=0;
 for i in 0..n{let Some(e)=look::<8>(list+i*12) else{break};let name=u32::from_le_bytes([e[0],e[1],e[2],e[3]]);if let Some(q)=numbers.iter().find(|q|q.0==name){f(s,q.0,q.1);k+=1}}k
}
/// For the log of a test run: these numbers of his, as they are now. Where the values lie is told by trying: `at` is the word of the store that leads to them.
pub(super) fn numbers(id:Id,of:&[(u32,f32)],at:usize)->String{
 let Some(s)=store(id) else{return "no store".into()};let (Some(list),Some(n),Some(v))=(p8(s+0x20),p4(s+0x50).map(|n|n as usize).filter(|n|(1..5000).contains(n)),p8(s+at)) else{return "no list".into()};
 let mut t=format!("{n}:");for i in 0..n{let Some(e)=look::<12>(list+i*12) else{break};let name=u32::from_le_bytes([e[0],e[1],e[2],e[3]]);if of.iter().any(|b|b.0==name){let k=u16::from_le_bytes([e[10],e[11]]) as usize;t+=&format!(" {name:08X} {:.3}",p4(v+k*4).map(f32::from_bits).unwrap_or(-9.));}}t
}

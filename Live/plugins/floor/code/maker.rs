// A new person takes the game a few pictures, and three hundred when it has no room for one. The tables must not stand still
// for that (on 22 Dec 2026 a hand froze for ten seconds and the player was stood up), so people are made in a script of their
// own, out of sight, and wait there until whoever asked for them picks them up. The same script keeps the game's own cars out
// of the house: the casino stands where the game has a yard, and its trucks came back to park between the tables.
use std::sync::Mutex;
use crate::desk::{ask,forgotten,honoured,next_of,plain,ready,tidy,who_goes,Order,Step,DESK,NONE,PATIENCE};
static DESKS:Mutex<[Order;DESK]>=Mutex::new([NONE;DESK]);
fn name(s:&Spot)->[u8;16]{let mut n=[0;16];for (a,b) in n.iter_mut().zip(s.id.to_bytes()){*a=*b}n}
fn clock()->u32{read::<u32>(TIMER,&[]).unwrap_or(0)}
/// Asks for the person of this place; true as soon as he is there.
pub(super) fn bring(s:&Spot,z:f32)->bool{
 let t=clock();let Ok(mut d)=DESKS.try_lock() else{return false};
 if tidy(&mut d,t){TURNED_AWAY.store(t|1,Ordering::Release);return false}
 let [x,y,_]=world(s.p);ask(&mut d,name(s),s.models[0],[x,y,z],s.yaw,t)
}
/// He will be asked for soon: his model is fetched, and he is made when nobody else waits.
pub(super) fn prepare(s:&Spot,z:f32){
 let t=clock();let Ok(mut d)=DESKS.try_lock() else{return};let [x,y,_]=world(s.p);ready(&mut d,name(s),s.models[0],[x,y,z],s.yaw,t)
}
/// Hands him over.
pub(super) fn take(s:&Spot)->Option<Id>{
 let mut d=DESKS.try_lock().ok()?;let n=name(s);let o=d.iter_mut().find(|o|o.step==Step::Made&&o.name==n&&o.key==s.models[0])?;
 o.step=Step::Free;Some(o.id).filter(|i|i.valid())
}
/// Does he stand there unseen, belonging to nobody yet?
pub(super) fn waits(id:Id)->bool{id.valid()&&DESKS.try_lock().is_ok_and(|d|d.iter().any(|o|matches!(o.step,Step::Made|Step::Drop)&&o.id==id))}
/// Everybody made here who is still about, for the eyes of the other scripts.
static OURS:Mutex<Vec<(Id,[u8;16])>>=Mutex::new(Vec::new());
/// One more of them, or one less; the other places of the house read the number before they ask for somebody.
fn enter(id:Id,who:[u8;16]){if let Ok(mut o)=OURS.lock(){o.push((id,who));super::room::mine(super::room::FLOOR,o.len())}}
fn known_to_us(id:Id)->bool{OURS.lock().is_ok_and(|o|o.iter().any(|x|x.0==id))}
/// Is he one of the people the house made itself?
pub(super) fn ours(id:Id)->bool{id.valid()&&OURS.try_lock().is_ok_and(|o|o.iter().any(|x|x.0==id))}
fn toss(mut id:Id,n:u64){if id.valid()&&yes(EXISTS,&[id.0,id.1]){call(n,&[&mut id as *mut Id as u64]);}}
/// The plugin goes: nobody is left standing about.
pub(crate) fn release(){if OWN_LOOK.load(Ordering::Acquire)!=0{if let Some(me)=read::<Id>(PLAYER,&[]).filter(|i|i.valid()){dress_again(me)}}wrist_release();champ_release();pins_release();if let Ok(mut d)=DESKS.try_lock(){for o in d.iter_mut(){if matches!(o.step,Step::Made|Step::Drop){toss(o.id,DELETE);o.step=Step::Free}}}
 // and those who have their places already: a new start of the plugin makes them anew, and two would sit in one chair (seen in the test runs of 31 December 2026)
 let l=OURS.try_lock().map(|mut o|std::mem::take(&mut *o)).unwrap_or_default();for (id,_) in l{toss(id,DELETE)}}
/// Only in a test run: "crowd no" in LegendaryTune.txt makes everybody unseen, to measure what people cost the card; "crowd yes" shows them again.
pub(crate) fn crowd(t:u32){
 const SEEN:u64=0x37B27ED0E86B4B03;static NEXT:AtomicU32=AtomicU32::new(0);static OFF:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
 if t.wrapping_sub(NEXT.load(Ordering::Relaxed))<250{return}NEXT.store(t,Ordering::Relaxed);
 let want=crate::adapter::tune_text().lines().map(str::trim).find_map(|l|l.strip_prefix("crowd ")).map(|w|w.starts_with("no"));let was=OFF.load(Ordering::Relaxed);let off=want.unwrap_or(was);
 if off||was{let l:Vec<Id>=OURS.try_lock().map(|o|o.iter().map(|x|x.0).collect()).unwrap_or_default();for id in l{call(SEEN,&[id.0,id.1,(!off) as u64]);}}OFF.store(off,Ordering::Relaxed)}
// ---- the Champ
include!("champ.rs");
include!("undress.rs");
// ---- the name on the waistcoats
include!("pins.rs");
/// Is he in the lobby or the casino? Elsewhere the places where he is come first.
fn at_home()->bool{super::bound::bound().or_else(||read::<Id>(PLAYER,&[]).filter(|i|i.valid()).and_then(|m|read::<V>(POSITION,&[m.0,m.1,0]))).filter(|q|q.iter().all(|n|n.is_finite())).map(local).is_some_and(|h|(-24.0..114.0).contains(&h[0])&&(-24.0..38.0).contains(&h[1]))}
/// Sends that one home; false when nobody can be spared.
fn make_place()->bool{
 let Ok(mut own)=OURS.lock() else{return false};
 let at=|i:&Id|read::<V>(POSITION,&[i.0,i.1,0]).filter(|q|q.iter().all(|n|n.is_finite()));let Some(me)=super::bound::bound().or_else(||read::<Id>(PLAYER,&[]).filter(|i|i.valid()).and_then(|m|at(&m))) else{return false};
 let all:Vec<Option<(f32,bool)>>=own.iter().map(|(i,n)|if !plain(n){None}else{at(i).map(|q|((q[0]-me[0]).hypot(q[1]-me[1])+3.*(q[2]-me[2]).abs(),yes(ON_SCREEN,&[i.0,i.1])))}).collect();
 let Some(k)=who_goes(&all) else{return false};let (id,n)=own.swap_remove(k);toss(id,DELETE);super::room::mine(super::room::FLOOR,own.len());
 if let Ok(m)=std::ffi::CString::new(format!("Floor94 {} went home, {:.0} m away: his place is wanted at The Final Table",String::from_utf8_lossy(&n).trim_end_matches('\0'),all[k].map_or(0.,|x|x.0))){unsafe{logLine(m.as_ptr())}}
 true
}
/// What lies on the makers' desk, for the log.
pub(super) fn desk()->String{DESKS.lock().map(|d|{let n=|f:fn(&Step)->bool|d.iter().filter(|o|f(&o.step)).count();format!("asked {}, making {}, made {}, refused {}",n(|s|matches!(s,Step::Asked)),n(|s|matches!(s,Step::Making)),n(|s|matches!(s,Step::Made)),n(|s|matches!(s,Step::Refused)))}).unwrap_or_default()}
/// When the game had no room last.
static FULL:AtomicU32=AtomicU32::new(0);
/// Three of them work side by side (29 December 2026; the owner: "NPCs are loading in slow"): a person takes the game some ten pictures, nearly half a second,
/// in which it has nothing else to do, so one maker alone filled a hall with two people a second. The first has the odd jobs as well: the Champ, the caps, the
/// cars, the names on the waistcoats, and the count of who is still about.
pub(super) extern "C" fn work(){make(true,false)}
pub(super) extern "C" fn second(){make(false,true)}
pub(super) extern "C" fn third(){make(false,true)}
/// Six since 30 December 2026 (the owner again that night: "Npcs loading was a problem.. don't forget please"): with three, a hall he
/// jumped into had its dealers after five to ten seconds and its last slot players after half a minute.
/// The dealers are made by three of the six (the second, third and fourth), the others never take one: a dealer is made again until the
/// game has dressed him in the waistcoat, seconds at a time, and with all six at it nobody else came for five seconds of his run onto
/// the floor (measured 30 Dec 2026: fourteen dealers ordered at once, then twelve of them in one burst and the first guest after them).
pub(super) extern "C" fn fourth(){make(false,true)}
pub(super) extern "C" fn fifth(){make(false,false)}
pub(super) extern "C" fn sixth(){make(false,false)}
/// People for whom the first maker has more to do than to call them.
fn particular(n:&[u8;16])->bool{honoured(n)||Champ::is(n)||n[..3]==*b"V01"||n[..5]==*b"P07.1"}
fn make(first:bool,staff:bool){
 while clock()==0||unsafe{nativeExists(DELETE)}==0{unsafe{scriptWait(1000)}}
 let mut yard=Yard::default();let mut champ=Champ::default();let mut pins=Pins::default();if first{quiet_lists()}else{unsafe{scriptWait(1500)}}let mut told=0u32;
 // The models of everybody who is asked for are fetched side by side; one after the other each waited for his own (29 December 2026).
 const FETCH:u64=0x9DB903CF05D701C5;const LET_GO:u64=0xD742B065B5269106;let mut fetched:Vec<(u64,u32)>=Vec::new();
 loop{
    if first{let t=clock();if let Ok(d)=DESKS.lock(){for o in d.iter().filter(|o|matches!(o.step,Step::Asked|Step::Making)){match fetched.iter_mut().find(|f|f.0==o.key){Some(f)=>f.1=t,None=>{call(FETCH,&[o.key,0]);fetched.push((o.key,t))}}}}
     if let Some(k)=fetched.iter().position(|f|t.wrapping_sub(f.1)>25_000){call(LET_GO,&[fetched.swap_remove(k).0]);}}
    // everybody made here who is still about: the other places of the house read the number before they ask for somebody
    if first&&clock().wrapping_sub(told)>1100{told=clock();if let Ok(mut o)=OURS.lock(){o.retain(|(i,_)|yes(EXISTS,&[i.0,i.1]));super::room::mine(super::room::FLOOR,o.len())}}
    let job={match DESKS.lock(){Ok(mut d)=>{let t=clock();if d.iter().any(|o|forgotten(o,t)||o.step==Step::Made&&t.wrapping_sub(o.since)>PATIENCE*2){tidy(&mut d,t);}next_of(&mut d,t,|id|toss(id,DELETE),|n|(first||!particular(n))&&(staff||n[0]!=b'D'||particular(n))).map(|j|(j.0,j.1,j.2,j.3,d[j.0].name))}_=>None}};
    if let Some((i,key,at,yaw,who))=job{
       let mut id=Id::default();let mut ok;let mut left=if key==crate::dealers::FORMAL||key==crate::dealers::LADY{9}else{1};let mut may=super::room::room(if at_home(){0}else{24});
       if !may&&honoured(&who)&&make_place(){may=super::room::room(0)}
       loop{
          if !may{ok=false;break}
          id=Id::default();ok=unsafe{spawnPed(key,Xyz(at[0],at[1],at[2],0.),yaw,&mut id)}!=0&&id.valid();left-=1;
          // spawnPed shows him: he is hidden again at once, until his place wants him
          if ok{call(DISPLAY,&[id.0,id.1,0]);}
          if !ok||left<=0{break}
          // The game dresses this one by chance, in waistcoat or jacket. The house wants the waistcoat: another one is asked in his
          // place. That way every dealer keeps a face of his own (copying a look copied the head with it).
          let lady=key==crate::dealers::LADY;
          let mut suits=None;for _ in 0..12{suits=if lady{super::worn::tie(id)}else{super::worn::waistcoat(id)};if suits.is_some(){break}unsafe{scriptWait(0)}}
          // waistcoat under a jacket: the jacket comes off, and he is the one (nobody is made again for that)
          if !lady&&suits==Some(false)&&super::worn::under_jacket(id)&&super::worn::strip(id,&[super::worn::JACKET])&&super::worn::waistcoat(id)==Some(true){suits=Some(true)}
          if suits!=Some(false){break}
          toss(id,DELETE);unsafe{scriptWait(0)}
       }
       if ok&&crate::desk::wrist::target(&who,key)&&!known_to_us(id){
          let status=wrist_style(id,key);
          tell(format!("FloorWrist P07.1 {status}"));
       }
       if ok && &who[..3]==b"V01"&&!known_to_us(id){
          if let Some(post)=valet_cap(&who,key){
             let status=single_style(id,key,true);
             tell(format!("FloorGroom {post} model={key:016X} {status}"));
          }
       }
       if ok&&key==crate::dealers::FORMAL{dress(id);}
       if ok&&Champ::is(&who){for _ in 0..40{if super::worn::has(id,FACE).is_some(){break}unsafe{scriptWait(0)}}champ.made(id)}
       if let Ok(mut d)=DESKS.lock(){let o=&mut d[i];o.id=id;o.since=clock();o.step=if ok{Step::Made}else{Step::Refused}}
       if ok{enter(id,who)}else{FULL.store(clock()|1,Ordering::Relaxed);if may{super::room::refused("LegendaryFloor41")}}
       if !ok{NO_ROOM.store(may,Ordering::Release)}
    }else if first{champ.idle(clock())}
    if first{champ.cap(clock());champ.lean(clock());let own=OURS.lock().map(|o|o.clone()).unwrap_or_default();pins.look(clock(),&own);yard.look(clock());}
    unsafe{scriptWait(if job.is_some(){0}else{40})}
 }
}
// ---- the long lists
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{fn worldGetAll(kind:i32,out:*mut Id,cap:i32)->i32;fn getGameImage(size:*mut u64)->*const u8;}
#[link(name="kernel32",kind="raw-dylib")]
extern "system"{fn VirtualProtect(at:*mut core::ffi::c_void,n:usize,to:u32,was:*mut u32)->i32;fn FlushInstructionCache(p:*mut c_void,at:*const c_void,n:usize)->i32;fn GetCurrentProcess()->*mut c_void;
 fn ReadProcessMemory(p:*mut c_void,at:*const c_void,to:*mut c_void,n:usize,got:*mut usize)->i32;}
/// For the list of all people, cars or things ViceHook reads the game's whole store in one piece, eight milliseconds a time, also before
/// it makes a person or a thing for anybody. Under this VODKA the store cannot be read in one piece, so nothing ever comes of it but a
/// jerk in the picture. Where that is so the question is answered at once: no list (`or eax,-1; ret`).
fn quiet_lists(){
 let mut n=0;for kind in 0..3{if unsafe{worldGetAll(kind,core::ptr::null_mut(),0)}<0{n+=1}}
 if n<3{return}let at=worldGetAll as usize;
 // the import may be a jump to the function itself
 let mut to=at;let mut b=[0u8;6];if peek(at,&mut b)&&b[0]==0xFF&&b[1]==0x25{let cell=(at as i64+6+i32::from_le_bytes([b[2],b[3],b[4],b[5]]) as i64) as usize;let mut w=[0u8;8];if peek(cell,&mut w){to=u64::from_le_bytes(w) as usize}}
 if to%4!=0{return}
 unsafe{let mut was=0;if VirtualProtect(to as *mut c_void,4,0x40,&mut was)==0{return}
    (*(to as *const std::sync::atomic::AtomicU32)).store(u32::from_le_bytes([0x83,0xC8,0xFF,0xC3]),Ordering::Release);
    let mut x=0;VirtualProtect(to as *mut c_void,4,was,&mut x);FlushInstructionCache(GetCurrentProcess(),to as *const c_void,4);}
 message(c"Floor82 the long lists cannot be read here: nobody waits for them any more");
}
/// Bytes of the game's memory, or false where there are none.
fn peek(at:usize,to:&mut [u8])->bool{let mut got=0;unsafe{ReadProcessMemory(GetCurrentProcess(),at as *const c_void,to.as_mut_ptr() as *mut c_void,to.len(),&mut got)!=0&&got==to.len()}}
/// The cars there are, from the game's own list: only the slots in use are looked at, a few microseconds each.
fn cars()->Vec<Id>{
 const LIST:usize=0xABBE8C8;const NAME:usize=0x2A6520;const HEAD:[u8;19]=[0x41,0x56,0x56,0x57,0x53,0x48,0x83,0xEC,0x38,0xC5,0xF8,0x57,0xC0,0x48,0x89,0xD6,0x48,0x89,0xCF];
 let mut size=0u64;let base=unsafe{getGameImage(&mut size)} as usize;let mut code=[0u8;19];if base==0||(size as usize)<LIST+8||!peek(base+NAME,&mut code)||code!=HEAD{return vec![]}
 let word=|at:usize|{let mut b=[0u8;8];peek(at,&mut b).then(||u64::from_le_bytes(b) as usize)};
 let Some(head)=word(base+LIST).filter(|&h|h>=0x10000) else{return vec![]};let mut h=[0u8;0x38];if !peek(head,&mut h){return vec![]}
 let n4=|k:usize|u32::from_le_bytes(h[k..k+4].try_into().unwrap()) as usize;let n8=|k:usize|u64::from_le_bytes(h[k..k+8].try_into().unwrap()) as usize;
 let (store,stride,most,slots,mask)=(n8(0),n4(8),n4(0xC),n8(0x28),n4(0x30) as u32);
 if store<0x10000||slots<0x10000||!(0x40..=0x4000).contains(&stride)||most==0||most>4096||mask==0{return vec![]}
 let mut flags=vec![0u8;most*4];if !peek(slots,&mut flags){return vec![]}
 let name:extern "win64" fn(usize,*mut [u64;2],i32)=unsafe{core::mem::transmute(base+NAME)};let mut out=vec![];
 for i in 0..most{if u32::from_le_bytes(flags[4*i..4*i+4].try_into().unwrap())&mask!=mask{continue}
    let e=store+i*stride;let mut some=[0u8;0x100];if !peek(e,&mut some){continue}
    #[repr(C,align(16))]struct Two([u64;2]);let mut w=Two([0;2]);name(e,&mut w.0,0);
    if w.0.iter().all(|&c|c!=0&&c!=u64::MAX&&c as u32!=u32::MAX&&c>>32!=0xFFFF_FFFF){out.push(Id(w.0[0],w.0[1]))}
 }
 out
}
// ---- no cars in the house
const TAKEN:u64=0xBC7CEFEA7DA35C12;const GENERATORS:u64=0x62AF3F33444ECB04;const LAST_CAR:u64=0xF4F4E615D069188D;const DRIVER:u64=0x8F49AC9944BF22DD;const KEEP:u64=0xF7D1A79123E63D77;const MISSION:u64=0xB24B442EEC7E6F09;const DELETE_ANY:u64=0x42E65B68B32C7387;
/// The house and the pool deck, in the site's own metres. The street and the drive in front of the doors stay the game's, and
/// boats lie lower than the deck.
/// The car one can win stands on its table in the avenue (LegendaryVenues114): it is the only one that may be in the house.
fn on_podium(p:V)->bool{(p[0]-77.30).hypot(p[1]-14.95)<3.4&&(6.9..9.5).contains(&p[2])}
fn indoors(p:V)->bool{(-22.0..128.0).contains(&p[0])&&(-21.0..96.0).contains(&p[1])&&p[2]>if p[1]<47.{3.6}else{5.0}&&p[2]<19.8}
/// The motor court by the street with its show cars and the guests' bays along the east drive (ARRIVAL-131): the game parks cars there where its old car park was, across our kerbs.
fn on_court(p:V)->bool{((-49.0..10.0).contains(&p[0])&&(-66.5..-56.8).contains(&p[1])||(30.0..108.0).contains(&p[0])&&(-45.5..-37.5).contains(&p[1]))&&(1.5..5.5).contains(&p[2])}
#[derive(Default)]
struct Yard{next:u32,shut:u32,/** when he came to the resort */came:u32,/** when the court was last swept */swept:u32,said:u32,/** which place in the house is asked about */at:usize,seen:bool}
/// Balls that fill the rooms, seven metres round each: is there a car in one of them? (site metres)
const ROOMS:[V;22]=[[52.,-2.,9.],[64.,-2.,9.],[76.,-2.,9.],[88.,-2.,9.],[100.,-2.,9.],[52.,9.,9.],[64.,9.,9.],[76.,9.,9.],[88.,9.,9.],[100.,9.,9.],[52.,20.,9.],[64.,20.,9.],[76.,20.,9.],[88.,20.,9.],[100.,20.,9.],
 [36.,14.,8.5],[22.,14.,8.5],[0.,14.,8.5],[0.,4.,6.],[-9.,-9.,5.],[9.,-9.,5.],[25.,27.,8.5]];
impl Yard{
 fn look(&mut self,t:u32){
    if t.wrapping_sub(self.next)>0x8000_0000{return}self.next=t.wrapping_add(240);
    let Some(me)=read::<Id>(PLAYER,&[]).filter(|i|i.valid()) else{return};
    let Some(q)=read::<V>(POSITION,&[me.0,me.1,0]).filter(|q|q.iter().all(|n|n.is_finite())) else{return};let at=local(q);
    if !(-420.0..530.0).contains(&at[0])||!(-420.0..500.0).contains(&at[1]){self.shut=0;return}
    // the places where the game parks cars by itself are shut, a patch at a time
    if self.shut==0{self.came=t}
    if unsafe{nativeExists(GENERATORS)}!=0&&(self.shut==0||t.wrapping_sub(self.shut)>60_000){self.shut=t.max(1);
       for i in 0..6{for k in 0..5{
          let [x,y,_]=world([-9.5+25.*i as f32,-9.5+23.*k as f32,0.]);let r=15.6;
          call(GENERATORS,&[xy([x-r,y-r,0.]),f(0.),xy([x+r,y+r,0.]),f(40.),0,0]);
       }}
       // and the strip along the street where the court with the fountain and its marked bays is now
       for i in 0..7{let [x,y,_]=world([-46.+9.*i as f32,-63.5,0.]);let r=6.4;call(GENERATORS,&[xy([x-r,y-r,0.]),f(0.),xy([x+r,y+r,0.]),f(40.),0,0]);}
       for i in 0..9{let [x,y,_]=world([35.+9.*i as f32,-41.5,0.]);let r=6.4;call(GENERATORS,&[xy([x-r,y-r,0.]),f(0.),xy([x+r,y+r,0.]),f(40.),0,0]);}      // the guests' bays along the east drive
    }
    // cars the game parked on the court before its places were shut: empty ones that belong to nobody go, out of his sight or while he has only just come
    if t.wrapping_sub(self.swept)>5_000&&at[1]>-330.&&at[1]<220.{self.swept=t;let his=read::<Id>(LAST_CAR,&[]).unwrap_or_default();let mut out=0;
       for id in cars().into_iter().filter(|i|i.valid()&&*i!=his){
          let Some(q)=read::<V>(POSITION,&[id.0,id.1,0]).filter(|q|q.iter().all(|n|n.is_finite())) else{continue};let mut p=local(q);p[2]=q[2];
          if !on_court(p)||out>=4||yes(MISSION,&[id.0,id.1])||read::<Id>(DRIVER,&[id.0,id.1,u64::MAX]).is_some_and(|d|d.valid()){continue}
          if (p[0]-at[0]).hypot(p[1]-at[1])<30.&&t.wrapping_sub(self.came)>25_000{continue}
          call(KEEP,&[id.0,id.1,1,1]);toss(id,DELETE_ANY);out+=1;
          if self.said<40{self.said+=1;if let Ok(l)=std::ffi::CString::new(format!("Floor47 a parked car of the game stood on the court at {:.0},{:.0}: gone {}",p[0],p[1],!yes(EXISTS,&[id.0,id.1]))){unsafe{logLine(l.as_ptr())}}}
       }}
    // one room after the other, a question the game answers at once; only when a car stands there all of them are looked at
    let k=self.at;self.at=(k+1)%ROOMS.len();let q=world(ROOMS[k]);
    if !yes(TAKEN,&[xy(q),f(q[2]),f(7.),0,1,0,0,0,0,0,0]){return}
    let all=cars();if all.is_empty(){return}
    let his=read::<Id>(LAST_CAR,&[]).unwrap_or_default();let mut out=0;
    for id in all.into_iter().filter(|i|i.valid()&&*i!=his){
       let Some(q)=read::<V>(POSITION,&[id.0,id.1,0]).filter(|q|q.iter().all(|n|n.is_finite())) else{continue};
       let mut p=local(q);p[2]=q[2];if !indoors(p)||out>=3||on_podium(p){continue}
       if read::<Id>(DRIVER,&[id.0,id.1,u64::MAX]).is_some_and(|d|d==me){continue}
       call(KEEP,&[id.0,id.1,1,1]);toss(id,DELETE_ANY);out+=1;
       if self.said<40{self.said+=1;if let Ok(l)=std::ffi::CString::new(format!("Floor47 a vehicle of the game stood in the house at {:.0},{:.0}: gone {}",p[0],p[1],!yes(EXISTS,&[id.0,id.1]))){unsafe{logLine(l.as_ptr())}}}
    }
 }
}




// Disposable NPC only. No change to an actor once in the room. Use the
// same stock wardrobe helper as the staff, before handing this guest over.
static WRIST_BACKUP:AtomicU32=AtomicU32::new(0);
fn wrist_release(){
    let saved=WRIST_BACKUP.swap(0,Ordering::AcqRel);
    if saved!=0{unsafe{outfitRelease(saved)}}
}
fn wrist_hidden(id:Id,key:u64)->bool{
    let a=&[id.0,id.1];
    id.valid()&&yes(EXISTS,a)&&yes(PED,a)&&no(IS_PLAYER,a)
        &&read::<Id>(PLAYER,&[]).is_some_and(|p|p.valid()&&p!=id)
        &&read::<u64>(MODEL,a)==Some(key)&&no(VISIBLE,a)&&yes(LOADED,a)
}
// The guest is not yet visible or available to the seating script.
// Require a stable list and the exact same hidden handle on every turn.
fn wrist_style(id:Id,key:u64)->String{
    single_style(id,key,false)
}
fn single_style(id:Id,key:u64,groom:bool)->String{
    use crate::desk::wrist::{plan,same,SLOT};
    let slot=if groom{HAIR}else{SLOT};
    let mut before=vec![];let mut stable=false;
    for _ in 0..12{
        if wrist_hidden(id,key){
            let mut w=super::worn::worn(id);
            w.sort_unstable();
            if w.len()>=8 && before==w{stable=true;break}
            before=w;
        }else{before.clear()}
        unsafe{scriptWait(0)}
    }
    if !stable{return "skip-unconfirmed".into()}
    let (item,other)=match if groom{valet_plan(&before)}else{plan(&before)}{Ok(p)=>p,Err(msg)=>return format!("{msg} pieces={}",before.len())};
    if !unsafe{super::feature(c"outfitApply")}||!wrist_hidden(id,key){return "skip-no-backup".into()}
    let saved=unsafe{outfitSave(Who64(id.0,id.1))};
    if saved==0{return "skip-no-snapshot".into()}
    if WRIST_BACKUP.compare_exchange(0,saved,Ordering::AcqRel,Ordering::Acquire).is_err(){
        unsafe{outfitRelease(saved)}return "skip-busy".into()
    }
    let run=||{
        let safe=||WRIST_BACKUP.load(Ordering::Acquire)==saved&&wrist_hidden(id,key);
        if !safe()||!same(super::worn::worn(id),&before){return "skip-changing"}
        super::worn::strip_soon(id,&[slot]);
        let matches=|desired:&[(u32,u32)]|{
            let mut stable=0;
            for _ in 0..12{
                unsafe{scriptWait(0)}
                if !safe(){return false}
                if same(super::worn::worn(id),desired){
                    stable+=1;if stable==2{return true}
                }else{stable=0}
            }
            false
        };
        if matches(&other){return if groom{"verified-hair-only"}else{"verified-watch-only"}}
        if !safe(){return "unconfirmed-identity"}
        if same(super::worn::worn(id),&before){return "unchanged"}
        if unsafe{outfitApply(Who64(id.0,id.1),saved)}!=0&&matches(&before){"restored"}else{"restore-unconfirmed"}
    };
    let result=run();
    wrist_release();
    format!("{result} slot={slot:08X} item={item:08X} before={} expected_other={}",before.len(),other.len())
}


// Only a new, hidden house valet at an entrance post with this cap.
// Keep V02 and V03 on the original Fit path regardless of their outfits.
fn valet_cap(who:&[u8;16],key:u64)->Option<&'static str>{
    if who[3..].iter().any(|&c|c!=0){return None}
    let post=match (&who[..3],key){
        (b"V01",0xD40928DE07ABF561|0x4D681C71C666950C)=>"V01",
        _=>return None,
    };
    let cap=3;
    if SEWN[cap].1!="VALETCAP"||SEWN[cap].0!=0xC481DF89068CA727||!ON_HEAD.contains(&cap){return None}
    let pieces=WEARS.iter().find(|item|item.0==key)?.1;
    if !pieces.contains(&cap)||!yes(KNOWN,&[SEWN[cap].0]){return None}
    Some(post)
}
fn valet_plan(before:&[(u32,u32)])->Result<(u32,crate::desk::wrist::Pieces),&'static str>{
    if !(8..64).contains(&before.len()){return Err("incomplete")}
    let mut hair=before.iter().filter(|p|p.1==HAIR);
    let Some(&(item,_))=hair.next() else{return Err("natural-no-extra-hair")};
    if item==0||hair.next().is_some(){return Err("ambiguous")}
    let mut keep=before.iter().copied().filter(|p|p.1!=HAIR).collect::<Vec<_>>();
    keep.sort_unstable();Ok((item,keep))
}


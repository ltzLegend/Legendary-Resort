// Under the shower and in the tub he is not dressed for the street ("he/she showered with their clothes on", 28 Dec 2026). The plugins of the penthouse and of
// the seats say when he goes in and when he comes out ("legendary.wash", {"on":1|0}), both in the dark, and {"on":2} when he stands before it. What he wore is
// kept as a whole look and put on again afterwards. Nobody is ever left with nothing on: first trunks go on him and a bikini on her, and only what these cover
// comes off. Without them his trousers stay, and her top does too.
static WASH:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);static OWN_LOOK:AtomicU32=AtomicU32::new(0);
/// The game's own names of the kinds, as joaat: undies, bras, swimsuits.
const UNDIES:u32=0x768BC00A;const BRAS:u32=0xA997270C;const SWIMSUITS:u32=0x01290B85;
/// Shoes, boots, socks, hats, caps, shades, glasses, masks, gloves, ties, bow ties, neckwear, scarves, wraps, helmets, goggles, headphones: always off.
const REST:[u32;18]=[0xD7C6BADD,0x777EC6EF,0x7B420F92,0x9925C067,0xF9CAE184,0xD49A5421,0x05CB9F45,0x7505EF42,0xEABE0032,0x1A5C8A82,0x919BAB84,0x5FC29285,0x2A22B906,0xBF718B3A,0x119F1244,0x7A4CDFC3,0xBCC9A791,0xA6D134C6];
/// Everything over the hips.
const WET:[u32;20]=[0xB7174333,0x3F50F104,0x1B3E549C,0x70D4BE6A,0xB82D0DBA,0x485EE834,0x1F46FAEE,0x690FFEE0,0xB68DDE9E,0x0697144C,0x7CE04142,0xE06D30CE,0x62C1E251,0x4D10595E,0x4427F990,0xBA830EC6,0xCD19A9A3,0xAC641C9A,0x34596CE1,0x735CE5B4];
/// From the belt down, and what covers both: trousers, shorts, skirts, dresses, the whole body, tights, belts with what hangs on them, braces, aprons.
const LOW:[u32;13]=[0x1D4C528A,0x917311A8,0xA0E3AB7F,0xA2926F9B,0x3A1FF094,0xBDD4D918,0xAC82AD6B,0x4E347DC1,0xCB9390D3,0x2BBA24D3,0x926E2995,0x877A2CF7,0x76F0E272];
/// What goes on underneath (kind, piece): swim briefs for him, a bikini for her, both as the guests at the pools wear them.
const UNDER:[&[(u32,u32)];2]=[&[(UNDIES,0xC1736F92)],&[(UNDIES,0x8CED937D),(BRAS,0xDB52E18A)]];
const MALE:u64=0x8B7745B99260A055;
#[derive(Default)]struct Wash{on:bool,since:u32,told:u32,step:[bool;3],/** for a test: other pieces than the ones above */other:Vec<(u32,u32)>,line:String,asked:u32}
static WASHING:std::sync::Mutex<Wash>=std::sync::Mutex::new(Wash{on:false,since:0,told:0,step:[false;3],other:Vec::new(),line:String::new(),asked:0});
pub(crate) extern "C" fn wash_said(_:*const std::ffi::c_char,json:*const std::ffi::c_char,_:*mut std::ffi::c_void){
 if json.is_null(){return}let b=unsafe{std::ffi::CStr::from_ptr(json)}.to_bytes();let is=|n:&[u8]|b.windows(n.len()).any(|w|w==n);
 WASH.store(if is(b"\":1}"){1}else if is(b"\":2}"){3}else{2},Ordering::Release);
}
/// He gets his own look again.
fn dress_again(me:Id){let l=OWN_LOOK.swap(0,Ordering::AcqRel);if l!=0{let k=unsafe{outfitApply(Who64(me.0,me.1),l)};unsafe{outfitRelease(l)}tell(format!("Floor137 dressed again {k}"))}}
/// Which lists may come off now, from what is on: (his or her top, what is below). `her`: a woman.
fn may(her:bool,on:&[(u32,u32)])->(bool,bool){let has=|k:u32|on.iter().any(|p|p.1==k);let whole=has(SWIMSUITS);let chest=!her||has(BRAS)||whole;(chest,chest&&(has(UNDIES)||whole))}
pub(super) fn undress_step(me:Id){
 let said=WASH.swap(0,Ordering::AcqRel);let Ok(mut w)=WASHING.try_lock() else{if said!=0{WASH.store(said,Ordering::Release)}return};
 if said==0&&!w.on&&!crate::adapter::testing(){return}
 let t=clock();let her=read::<u32>(MALE,&[me.0,me.1]).is_some_and(|m|m&0xFF==0);
 if crate::adapter::testing(){clothes_test(me,t,&mut w)}
 let under:Vec<(u32,u32)>=if w.other.is_empty(){UNDER[her as usize].to_vec()}else{w.other.clone()};
 match said{
  1=>if OWN_LOOK.load(Ordering::Acquire)==0{let l=unsafe{outfitSave(Who64(me.0,me.1))};if l!=0{OWN_LOOK.store(l,Ordering::Release);w.on=true;w.since=t;w.told=0;w.step=[false;3];tell(format!("Floor137 he is ready for the shower, wears {}",super::worn::text(me)))}},
  2=>{w.on=false;dress_again(me)}
  3=>{let p:Vec<u32>=under.iter().map(|u|u.1).collect();super::worn::at_hand(me,&p);}
  _=>{}}
 if !w.on{return}
 // for some seconds: what is missing goes on, then what may comes off, looked at again and again until it is so
 let age=t.wrapping_sub(w.since);if age>4000{w.on=false;tell(format!("Floor137 for the water he wears {}",super::worn::text(me)));return}
 if w.told!=0&&t.wrapping_sub(w.told)<120{return}w.told=t.max(1);
 let on=super::worn::worn(me);if on.is_empty(){return}
 for &(kind,piece) in &under{if !on.iter().any(|p|p.1==kind){super::worn::wear_soon(me,piece);}}
 let (top,low)=may(her,&on);super::worn::strip_soon(me,&REST);if top{super::worn::strip_soon(me,&WET)}if low{super::worn::strip_soon(me,&LOW)}
}
/// Everybody of the house's own guests, outside too, for the test below.
static ALL:std::sync::Mutex<Vec<Id>>=std::sync::Mutex::new(Vec::new());
pub(super) fn note_all(v:Vec<Id>){if let Ok(mut a)=ALL.lock(){*a=v}}
/// Only in a test run, from LegendaryTune.txt: `clothes 60` (who within so many metres wears swimwear, and which pieces), `under 768BC00A:12345678 ...` (what goes on underneath).
fn clothes_test(me:Id,t:u32,w:&mut Wash){
 if t.wrapping_sub(w.asked)<500{return}w.asked=t;let s=crate::adapter::tune_text();
 let l=|k:&str|s.lines().map(str::trim).find(|l|l.starts_with(k)).unwrap_or("").to_string();let (a,b)=(l("clothes "),l("under "));let all=format!("{a}|{b}");if all==w.line{return}w.line=all;
 w.other=b.split_whitespace().skip(1).filter_map(|p|{let (k,i)=p.split_once(':')?;Some((u32::from_str_radix(k,16).ok()?,u32::from_str_radix(i,16).ok()?))}).collect();
 let Some(far)=a.split_whitespace().nth(1).and_then(|n|n.parse::<f32>().ok()) else{return};
 let place=|i:&Id|read::<V>(POSITION,&[i.0,i.1,0]).filter(|q|q.iter().all(|n|n.is_finite()));let Some(p)=place(&me) else{return};
 let v=ALL.lock().map(|v|v.clone()).unwrap_or_default();let n=v.len();let mut told=0;
 for id in v.into_iter().filter(|i|i.valid()&&yes(EXISTS,&[i.0,i.1])){
    let Some(q)=place(&id) else{continue};let d=(q[0]-p[0]).hypot(q[1]-p[1]);if d>far||told>90{continue}
    let on=super::worn::worn(id);if !on.iter().any(|x|[UNDIES,BRAS,SWIMSUITS,0x4E61E7CE].contains(&x.1)){continue}told+=1;
    let man=read::<u32>(MALE,&[id.0,id.1]).is_some_and(|m|m&0xFF!=0);let model=read::<u64>(MODEL,&[id.0,id.1]).unwrap_or(0);
    let mine:Vec<String>=on.iter().filter(|x|[UNDIES,BRAS,SWIMSUITS,0x4E61E7CE,0x917311A8].contains(&x.1)).map(|x|format!("{:08X}:{:08X}",x.1,x.0)).collect();
    tell(format!("Floor137 {} {model:016X} at {d:.0} m: {}",if man{"man"}else{"woman"},mine.join(" ")));
 }
 tell(format!("Floor137 {told} of {n} people in swimwear"));
}
#[cfg(test)]mod undress_tests{use super::*;
 #[test]fn nobody_is_left_with_nothing_on(){
  let shirt=(1,0x1B3E549C);let shorts=(2,0x917311A8);let under=(3,UNDIES);let bra=(4,BRAS);let suit=(5,SWIMSUITS);
  assert_eq!(may(false,&[shirt,shorts]),(true,false));assert_eq!(may(false,&[shirt,shorts,under]),(true,true));
  assert_eq!(may(true,&[shirt,shorts]),(false,false));assert_eq!(may(true,&[shirt,shorts,under]),(false,false));assert_eq!(may(true,&[shirt,shorts,bra]),(true,false));
  assert_eq!(may(true,&[shirt,under,bra]),(true,true));assert_eq!(may(true,&[shirt,suit]),(true,true));
 }
 #[test]fn no_kind_stands_in_two_lists_and_none_takes_the_swimwear(){
  let mut all:Vec<u32>=REST.iter().chain(&WET).chain(&LOW).copied().collect();let n=all.len();all.sort();all.dedup();assert_eq!(all.len(),n);assert!(![UNDIES,BRAS,SWIMSUITS].iter().any(|k|all.contains(k)));
 }}

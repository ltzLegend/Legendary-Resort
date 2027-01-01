// The guests of the house at the card tables sit by the game's recordings, as the player does (settled.rs), and not by its own way of sitting. That one leads a guest's arms to where it
// wants them by itself, after everything else; beneath our hands, whenever he bet, tapped or drew in his winnings, it was seen as an arm that flew to and fro in every picture and tore
// long hair along (31 December 2026, filmed at table 09; the owner on the 30th: "Npcs are spazzing out"). So the game sets him on his chair, unseen, and in the same place its own
// recordings take over: one in which he sits and breathes, and now and then one of his little habits. Every guest has a way of his own, so that no two beside each other are the same.
const AT:&str="ambient@scenarios@sit@chair@attable@";
/// Ways of sitting at a table, men and women: with the forearms on it; with the chin on the hand; leaning back with the hands in the lap; bent low over it.
const KINDS:[[&str;4];2]=[["male_a@average","male_b@average","wait@male_a@average","stressed@male_a@average"],["female_a@average","female_b@average","wait@female_a@average","stressed@female_a@average"]];
/// Which of them this guest has. Looked at one after the other on 31 December 2026 ("sit K" below). His right hand does everything at the table, so it does not rest in his lap. Where he has
/// his own cards and chips before him his hands are there; and a woman's do not hold her chin: with her long hair over the wrists it was torn over her face whenever she reached for a card.
/// Since 31 December 2026 no man's does either: from the chin to the felt and back the forearm turns right over, and the sums for it took a different way round in some pictures (the hand
/// twenty centimetres to the side and back within a tenth of a second, measured at the high limit table).
/// And nobody sits bent low with his head in his hands: from up there his hands came down to the felt in a fifth of a second whenever he was asked for something (the same evening).
fn way(woman:bool,_by_hand:bool,seed:u32)->usize{if woman{[0,2][seed as usize%2]}else{0}}
const QUIET:[&str;3]=["idle_a","idle_b","idle_c"];const LIVELY:[&str;3]=["idle_d","idle_e","idle_f"];
/// The game's own correction of a sitter's arms. In some of these recordings it holds a hand where it was filmed (the other hand's fingers, the chin, the edge of the table), a picture late and
/// harder every time it finds it elsewhere. As soon as a guest leant over to bet, it pulled one way and the table's hands the other: measured at the high limit table on 31 December 2026,
/// the left hand of the woman beside him was thrown up to 30 cm to and fro, 40 times in a second, until her chip lay there. It has nothing to do for people who sit still.
const CORRECT:u64=0xEC4B37BE93C4B292;
/// More of the game's own life that a guest at a card table does without while he sits by our recordings: the little movements it lays over him when it likes (a hand to the hair, a look at
/// his nails: one that began as a woman reached for her chips went on beneath her arms for three seconds), the gestures it makes him talk with, and, while his arms are worked, its turning
/// of his head and shoulders to whatever he looks at.
const AMBIENT:[u64;2]=[0x66DA58F19C8C2ECB,0xEADAB8BFF14FA7A2];const GESTURES:u64=0xCDFA7FDB450DF3AB;const LOOKS:u64=0xD3AACF233EE3E7F6;const LOOK_AWAY:u64=0x4E646976F07FB0E2;
/// Test runs: "try armik 1 ambient 1 gesture 1 look 1 dry 0 kept 0" in LegendaryTune.txt says what is tried (each 0 or 1; what is not named is as the house has it).
static TRIED:[core::sync::atomic::AtomicU8;4]=[const{core::sync::atomic::AtomicU8::new(2)};4];
/// What of the four he may have just now: the correction of his arms, the little movements, the gestures, the looking.
fn allowed(busy:bool)->[bool;4]{let d=[false,false,false,!busy];std::array::from_fn(|i|match TRIED[i].load(Ordering::Relaxed){0=>false,1=>true,_=>d[i]})}
fn allow(who:Id,now:[bool;4],was:Option<[bool;4]>){
 let new=|i:usize|was.is_none_or(|w|w[i]!=now[i]);
 if new(0)&&has(CORRECT){call(CORRECT,&[who.0,who.1,now[0] as u64]);}
 if new(1){for n in AMBIENT{if has(n){call(n,&[who.0,who.1,now[1] as u64]);}}}
 if new(2)&&has(GESTURES){call(GESTURES,&[who.0,who.1,now[2] as u64,0]);}
 if new(3){if has(LOOKS){call(LOOKS,&[who.0,who.1,now[3] as u64]);}if !now[3]&&has(LOOK_AWAY){call(LOOK_AWAY,&[who.0,who.1]);}}
}
/// Only in a test run: the line "try ..." of LegendaryTune.txt (see TRIED); it also switches the two things figure.rs keeps for guests.
#[cfg(not(test))]fn tries(t:u32){
 // (the plugin's turn comes on whichever of the game's threads is free: nothing here may be a thread's own)
 static ORDER:std::sync::Mutex<(u32,String)>=std::sync::Mutex::new((0,String::new()));
 if !crate::adapter::testing(){return}
 {let Ok(mut o)=ORDER.lock() else{return};let o=&mut *o;if t.wrapping_sub(o.0)<300{return}o.0=t;
    let text=crate::adapter::tune_text();let line=text.lines().map(str::trim).find(|l|l.starts_with("try ")).unwrap_or("").to_string();if line==o.1{return}o.1=line.clone();
    let w:Vec<&str>=line.split_whitespace().skip(1).collect();let get=|n:&str|w.chunks(2).find(|c|c.len()==2&&c[0]==n).and_then(|c|c[1].parse::<u8>().ok()).filter(|v|*v<2);
    for (i,n) in ["armik","ambient","gesture","look"].iter().enumerate(){TRIED[i].store(get(n).unwrap_or(2),Ordering::Relaxed)}
    crate::figure::DRY.store(get("dry").unwrap_or(0),Ordering::Relaxed);crate::figure::KEPT.store(get("kept").unwrap_or(1),Ordering::Relaxed);crate::figure::UP.store(get("up").unwrap_or(1),Ordering::Relaxed);
    life_said(format!("Floor158 tried: {}",if line.is_empty(){"as the house has it"}else{&line}));
 }
}
#[cfg(not(test))]fn life_said(s:String){if let Ok(l)=std::ffi::CString::new(s){unsafe{logLine(l.as_ptr())}}}
/// Test runs: what somebody who was worked lately does beneath it.
#[cfg(not(test))]fn life_told(l:&Life,t:u32,what:&str){if crate::adapter::testing()&&t.wrapping_sub(l.busy)<20_000{life_said(format!("Floor158 life {:X} at {t}: {what}",l.who.1))}}
#[cfg(test)]fn life_told(_:&Life,_:u32,_:&str){}
/// A folder that has not come after this long is not waited for any longer: he sits as the game has him (ms).
const PATIENCE:u32=5000;
/// How long the movement has been going when he may be shown.
const SHOWN:u32=170;
/// A gesture laid over him (cheers.rs) may last this long; meanwhile nothing new is begun beneath it.
const GESTURE:u32=5200;
#[derive(Clone,Copy)]
struct Life{who:Id,woman:bool,/** the folders: sitting, quiet habits, livelier ones */dicts:[u32;3],clip:(u32,u32),/** one of his habits, once */once:bool,since:u32,till:u32,seen:u32,dice:u32,gesture:u32,/** what of the game's own life he may have, as it was last told, and when */may:Option<[bool;4]>,set:u32,/** his arms were worked at the table last */busy:u32}
/// Who sits so; and whose folders are on their way, since when.
static LIVES:std::sync::Mutex<(Vec<Life>,Vec<(Id,u32)>)>=std::sync::Mutex::new((Vec::new(),Vec::new()));
/// Where this way of sitting is kept: the movement he sits in, his quiet habits, the livelier ones.
fn folders(woman:bool,kind:usize)->[u32;3]{["@base","@idles@idle_lo","@idles@idle_med"].map(|s|crate::cheers::joaat(&format!("{AT}{}{s}",KINDS[woman as usize][kind%4])))}
/// Only in a test run: "sit K" in LegendaryTune.txt, and everybody sits like that, without habits, to be looked at; "sit no" gives them their own ways back when they come anew.
#[cfg(not(test))]fn all_sit(l:&mut [Life],t:u32){
 thread_local!{static ORDER:std::cell::Cell<(u32,Option<usize>)>=const{std::cell::Cell::new((0,None))};}
 if !crate::adapter::testing(){return}let (at,was)=ORDER.get();if t.wrapping_sub(at)<300{return}
 let k=crate::adapter::tune_text().lines().map(str::trim).find_map(|l|l.strip_prefix("sit ")).map(|w|w.parse::<usize>().ok());let k=match k{Some(k)=>k,None=>was};ORDER.set((t,k));
 let Some(k)=k else{return};for l in l{let d=folders(l.woman,k);for x in d{call(ASK,&[x as u64]);}if l.dicts!=d&&yes(HAVE,&[d[0] as u64]){l.dicts=d;l.sits(t,0.4)}l.till=t.wrapping_add(5000)}
}
fn throw(dice:&mut u32,n:u32)->u32{*dice^=*dice<<13;*dice^=*dice>>17;*dice^=*dice<<5;(*dice>>7)%n.max(1)}
/// The whole of him, once or for ever, from this moment of it on.
fn body(who:Id,c:(u32,u32),once:bool,from:f32,into:f32){
 #[repr(C,align(16))] struct Block([u8;0x100]);let mut b=Block([0;0x100]);let mut set=|at:usize,v:[u8;4]|b.0[at..at+4].copy_from_slice(&v);
 set(0x08,c.0.to_le_bytes());set(0x0C,c.1.to_le_bytes());set(0x10,from.to_le_bytes());set(0x14,1f32.to_le_bytes());set(0x18,1f32.to_le_bytes());set(0x20,into.to_le_bytes());set(0x24,0.4f32.to_le_bytes());set(0x28,(-1i32).to_le_bytes());
 // 1: again and again; 2: he stays as he is at its end, until the next one begins
 set(0x38,if once{2u32}else{1}.to_le_bytes());set(0x50,(-1f32).to_le_bytes());
 call(PLAY,&[who.0,who.1,b.0.as_ptr() as u64]);
}
impl Life{
 fn on(&self)->bool{yes(PLAYING,&[self.who.0,self.who.1,self.clip.0 as u64,self.clip.1 as u64,3])}
 fn sits(&mut self,t:u32,into:f32){self.clip=(self.dicts[0],crate::cheers::joaat("base"));self.once=false;self.since=t;self.till=t.wrapping_add(2200+throw(&mut self.dice,6500));let from=if into==0.{throw(&mut self.dice,90) as f32/100.}else{0.};body(self.who,self.clip,false,from,into)}
}
/// Whether he sits by our recordings, and one of them runs. None: he does not.
pub(super) fn guest_plays(id:Id)->Option<bool>{
 // (a movement that was asked for in this moment counts as well)
 let l=LIVES.lock().ok()?.0.iter().find(|l|l.who==id).copied()?;Some(CLOCK.load(Ordering::Relaxed).wrapping_sub(l.since)<900||l.on())
}
static CLOCK:core::sync::atomic::AtomicU32=core::sync::atomic::AtomicU32::new(0);
/// He is on his chair, unseen: the recordings take over. True as soon as he can be shown.
pub(super) fn guest_settles(id:Id,yaw:f32,seed:u32,by_hand:bool,t:u32)->bool{
 CLOCK.store(t,Ordering::Relaxed);
 if let Some(since)=LIVES.lock().ok().and_then(|q|q.0.iter().find(|l|l.who==id).map(|l|l.since)){return t.wrapping_sub(since)>=SHOWN}
 if [ASK,HAVE,PLAY,PLAYING,MOMENT,WHERE,PLACE,FACING,STILL,NOW,MALE].iter().any(|&n|!has(n)){return true}
 let mut dice=(seed^id.0 as u32).wrapping_mul(0x9E37_79B9)|1;let woman=no(MALE,&[id.0,id.1]);let dicts=folders(woman,way(woman,by_hand,seed));for d in dicts{call(ASK,&[d as u64]);}
 if !yes(HAVE,&[dicts[0] as u64]){let Ok(mut q)=LIVES.lock() else{return false};q.1.retain(|w|t.wrapping_sub(w.1)<30_000);
    return match q.1.iter().find(|w|w.0==id){Some(w)=>t.wrapping_sub(w.1)>PATIENCE,None=>{q.1.push((id,t));false}}}
 let Some(at)=read::<V>(WHERE,&[id.0,id.1,0]).filter(|q|q.iter().all(|v|v.is_finite())) else{return false};
 feet(id,false);allow(id,allowed(false),None);call(NOW,&[id.0,id.1,1,1]);call(STILL,&[id.0,id.1,1]);call(PLACE,&[id.0,id.1,xy(at),f(at[2]),0,0,0,f(-1.)]);call(FACING,&[id.0,id.1,f(yaw)]);
 let _=throw(&mut dice,9);let mut l=Life{who:id,woman,dicts,clip:(0,0),once:false,since:t,till:t,seen:t,dice,gesture:t.wrapping_sub(GESTURE),may:Some(allowed(false)),set:t,busy:t.wrapping_sub(CALM)};l.sits(t,0.);
 let Ok(mut q)=LIVES.lock() else{return false};q.1.retain(|w|w.0!=id);q.0.push(l);false
}
/// He is doing something at the table (he bets, it is his turn): meanwhile, and for a moment afterwards, he has no other habits, so that his hands come back to where they went from.
const CALM:u32=900;
pub(super) fn guest_busy(id:Id,t:u32){if let Ok(mut q)=LIVES.lock(){if let Some(l)=q.0.iter_mut().find(|l|l.who==id){
 if t.wrapping_sub(l.busy)>=CALM&&t.wrapping_sub(l.busy)<60_000{let (g,o)=(t.wrapping_sub(l.gesture)<GESTURE,l.once);l.busy=t;life_told(l,t,if g{"his arms are taken while a gesture goes on"}else if o{"his arms are taken while a habit goes on"}else{"his arms are taken"})}
 l.busy=t}}}
/// He sits in his own way just now and nothing else is going on: none of his habits, no gesture, and his arms are his own. How he is then is what he comes home to when his arms were worked.
pub(super) fn guest_calm(id:Id)->bool{let t=CLOCK.load(Ordering::Relaxed);LIVES.lock().ok().is_some_and(|q|q.0.iter().find(|l|l.who==id).is_some_and(|l|!l.once&&t.wrapping_sub(l.since)>700&&t.wrapping_sub(l.gesture)>=GESTURE&&t.wrapping_sub(l.busy)>=CALM+700))}
/// One of the game's gestures is laid over him now.
pub(super) fn guest_gestures(id:Id,t:u32){if let Ok(mut q)=LIVES.lock(){if let Some(l)=q.0.iter_mut().find(|l|l.who==id){l.gesture=t;life_told(l,t,"a gesture is laid over him")}}}
/// Once a picture: whoever has sat long enough does one of his little habits, and sits on afterwards.
pub(super) fn guests_live(t:u32){
 CLOCK.store(t,Ordering::Relaxed);#[cfg(not(test))]tries(t);let Ok(mut q)=LIVES.lock() else{return};let mut i=0;#[cfg(not(test))]all_sit(&mut q.0,t);
 while i<q.0.len(){
    let l=&mut q.0[i];if t.wrapping_sub(l.seen)<130{i+=1;continue}l.seen=t;
    if !yes(EXISTS,&[l.who.0,l.who.1]){q.0.swap_remove(i);continue}
    let covered=t.wrapping_sub(l.gesture)<GESTURE;let busy=t.wrapping_sub(l.busy)<CALM;
    // (told again now and then while he is worked, whatever else the game has done with him since)
    let may=allowed(busy);if l.may!=Some(may)||busy&&t.wrapping_sub(l.set)>700{allow(l.who,may,l.may.filter(|m|*m!=may));l.may=Some(may);l.set=t}
    if !l.on(){if t.wrapping_sub(l.since)>700&&!covered{l.sits(t,0.30)}}
    else if l.once{if busy||read::<f32>(MOMENT,&[l.who.0,l.who.1,l.clip.0 as u64,l.clip.1 as u64]).is_none_or(|k|k>0.93){life_told(l,t,if busy{"his habit is cut short"}else{"his habit is over"});l.sits(t,0.50)}}
    else if !covered&&!busy&&(t.wrapping_sub(l.till) as i32)>=0{
       let lively=throw(&mut l.dice,10)<3;let d=l.dicts[1+lively as usize];call(ASK,&[d as u64]);
       if yes(HAVE,&[d as u64]){let c=[QUIET,LIVELY][lively as usize][throw(&mut l.dice,3) as usize];l.clip=(d,crate::cheers::joaat(c));l.once=true;l.since=t;life_told(l,t,c);body(l.who,l.clip,true,0.,0.50)}else{l.till=t.wrapping_add(900)}
    }
    i+=1;
 }
}
/// The game has him back (he is to get up, or the plugin goes).
pub(super) fn guest_goes(id:Id){if let Ok(mut q)=LIVES.lock(){if let Some(k)=q.0.iter().position(|l|l.who==id){q.0.swap_remove(k);if yes(EXISTS,&[id.0,id.1]){call(STILL,&[id.0,id.1,0]);feet(id,true);allow(id,[true;4],None)}}}}

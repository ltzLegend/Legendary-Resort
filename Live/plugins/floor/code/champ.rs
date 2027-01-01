// The Champ. He is one man and always looks the same, as a friend of the owner wished: a round, fair, weathered face with a short beard
// salted with grey, hair cut to the skin, the house's white poker hood, a black watch, and on his head the house's own aqua cap with the
// raised L. While nobody waits for him he leans his cheek on his fist, the other arm on the table. The face belongs to one of the looks
// the game gives to people of his kind (it cannot be put on anybody by its name), so somebody of his kind is asked for out of sight, one
// after another and with pauses, until one comes with it. He gets the hood and the beard from the game's own list of pieces, one at a
// time; then the whole look is kept and put on the Champ, at once when he is made later on, or while nobody sees it when he sits there
// already. Last his build: the game keeps it as named numbers, and these are made smaller. The cap is a thing of the house, tied to his
// head: it is made, shown, hidden and gone with him.
#[repr(C)]#[derive(Clone,Copy)]struct Who64(u64,u64);
#[link(name="ViceHook",kind="raw-dylib")] extern "C"{fn outfitSave(p:Who64)->u32;fn outfitApply(p:Who64,look:u32)->i32;fn outfitRelease(look:u32);fn spawnObject(model:u64,at:Xyz,out:*mut Id)->i32;}
static LOOK:AtomicU32=AtomicU32::new(0);
/// His model in chairs.rs.
const CHAMP:u64=0xAA79F347A9714369;
/// The face that has to come with the man, and where it is worn.
const FACE:(u32,u32)=(0x71BDCD48,HEADS);const HEADS:u32=0x378AD10C;
/// The skins he may wear on that face, best first: fair and weathered, fair, the look's own. (The game does not know the first one, "no
/// such piece", for whole minutes, until somebody wore a piece of its family; the second is known at once: seen on 23 Dec 2026.)
const SKINS:[u32;3]=[0xEEFCE2DC,0x86BC17AD,FACE.0];const BEARDS:u32=0x44D2709F;const HAIR:u32=0x864B03AE;
/// What he takes off first (shirt, glasses, hats, masks; and the hair, which came through the cap: under it the skin has its own), then what
/// he puts on: the hood, the beard.
const OFF:[u32;6]=[0x1B3E549C,0xD49A5421,0x9925C067,0x7505EF42,0xBF718B3A,HAIR];
const ON:[u32;2]=[0xEF2F4655,0x88024CF2];
/// His build: what the look has, made slimmer (5 feet 8, 165 pounds).
const BUILD:[(u32,f32);28]=[(0x083E8443,0.240),(0x0978BF99,0.180),(0x2267FEEB,0.360),(0x334633C1,0.180),(0x33C4E1EA,0.360),(0x37657A6B,0.240),(0x3F088CD7,0.360),(0x4C92B04A,0.180),(0x525A6395,0.180),(0x6D8264CA,0.120),(0x722B3991,0.180),(0x798AA11F,0.360),(0x7E5F130B,0.180),(0x860A629A,0.360),(0x97D111CF,0.360),(0x9E37DC2E,0.360),(0xA64A2B22,0.240),(0xA981E727,0.120),(0xAB82DA7B,0.240),(0xB0C81E7F,0.180),(0xB3E7142F,0.120),(0xB65F7951,0.180),(0xC0FD5915,0.120),(0xC8A41369,0.180),(0xEFC858C0,0.120),(0xF8CA1901,0.360),(0xFBC18785,0.060),(0xFC1AAED3,0.360)];
const TIE:u64=0x54F86920946442C7;const SOLID:u64=0xF6BAC47309907DF6;const WANT:u64=0x9DB903CF05D701C5;const HERE:u64=0x622A2E49ED7C4747;const HOLD:u64=0x9268240B607556B2;
fn tell(s:String){if let Ok(l)=std::ffi::CString::new(s){unsafe{logLine(l.as_ptr())}}}
#[derive(Default)]struct Champ{id:Id,due:u32,tries:u32,worn:bool,stop:bool,/** the skin that was to be had */skin:u32,/** which way he leans on his hand (0 not), and since when he may */lean:u8,lean_due:u32,/** the man who is being dressed, and how far; all he wore in the end */model:Id,step:usize,lost:u32,men:u32,pieces:Vec<u32>,/** his cap and the two cuffs, whose they are, whether they are seen */things:[Id;3],on_whom:[Id;3],shown:[bool;3],cap_due:[u32;3],built:u32}
impl Champ{
 fn is(n:&[u8;16])->bool{&n[..6]==b"PF1.6\0"}
 /// He was made just now, unseen.
 fn made(&mut self,id:Id){self.id=id;self.worn=false;let l=LOOK.load(Ordering::Acquire);
    if l!=0{for _ in 0..150{if super::worn::at_hand(id,&self.pieces){break}unsafe{scriptWait(0)}}self.put_on(id,l);call(DISPLAY,&[id.0,id.1,0]);}
 }
 /// The whole look at once. The game shows a face only when its files are there and it is asked for by itself (seen on 23 Dec 2026: a
 /// Champ with teeth and a beard and nothing round them), so the head is taken off and put on once more. Then his build.
 fn put_on(&mut self,id:Id,l:u32){
    self.worn=unsafe{outfitApply(Who64(id.0,id.1),l)}!=0;if !self.worn{return}
    let own=if self.skin==0{FACE.0}else{self.skin};for _ in 0..30{if super::worn::has(id,(own,HEADS))==Some(true){break}unsafe{scriptWait(0)}}
    super::worn::strip(id,&[HEADS]);let face=super::worn::wear(id,own)||SKINS.iter().any(|&k|k!=own&&super::worn::wear(id,k));
    // with the head the beard goes from sight (seen the same evening), so it is put on after it once more
    super::worn::strip(id,&[BEARDS]);let beard=super::worn::wear(id,ON[1]);let n=super::worn::build(id,&BUILD);self.built=0;
    tell(format!("Floor94 the Champ has his look: face {face} {own:08X}, beard {beard}, {} pieces, {n} numbers of his build",super::worn::worn(id).len()));
 }
 fn there(&self)->bool{self.id.valid()&&yes(EXISTS,&[self.id.0,self.id.1])}
 /// Nobody is waiting to be made: a try, a piece, or the look is put on him.
 fn idle(&mut self,t:u32){
    if self.stop||t.wrapping_sub(self.due)>0x8000_0000{return}self.due=t.wrapping_add(600);
    let l=LOOK.load(Ordering::Acquire);
    if l!=0{if !self.worn&&self.there()&&super::worn::at_hand(self.id,&self.pieces)&&no(ON_SCREEN,&[self.id.0,self.id.1]){let id=self.id;self.put_on(id,l);self.stop=!self.worn}return}
    if self.model.valid(){self.due=t.wrapping_add(30);self.dress();return}
    // looked for as soon as somebody walks about in the house, so that it is found long before he stands at the stage
    let Some(me)=read::<Id>(PLAYER,&[]).filter(|i|i.valid()) else{return};
    let Some(q)=read::<V>(POSITION,&[me.0,me.1,0]).filter(|q|q.iter().all(|n|n.is_finite())) else{return};let here=local(q);
    if !((-24.0..112.0).contains(&here[0])&&(-22.0..36.0).contains(&here[1])&&(6.4..13.4).contains(&q[2])){return}
    // the game was full a moment ago: a try would only take the room of a guest
    if t.wrapping_sub(FULL.load(Ordering::Relaxed))<30_000{return}
    if self.tries>=170{self.stop=true;message(c"Floor94 nobody came with the Champ's face");return}
    self.tries+=1;let mut id=Id::default();
    // below the floor, where nobody looks
    if unsafe{spawnPed(CHAMP,Xyz(q[0],q[1],q[2]-5.,0.),0.,&mut id)}==0||!id.valid(){FULL.store(t|1,Ordering::Relaxed);return}
    call(DISPLAY,&[id.0,id.1,0]);let mut face=None;for _ in 0..40{face=super::worn::has(id,FACE);if face.is_some(){break}unsafe{scriptWait(0)}}
    if face!=Some(true){toss(id,DELETE);return}
    call(HOLD,&[id.0,id.1,1]);self.model=id;self.step=0;self.lost=0;self.men+=1;self.due=t;
 }
 /// One piece, or the end of it.
 fn dress(&mut self){
    let id=self.model;if !yes(EXISTS,&[id.0,id.1]){self.model=Id::default();return}
    match self.step{
       0=>{if !super::worn::strip(id,&OFF){self.lost+=1}}
       // the house's own hood with our print; the plain one when the game's table of prints is not as it was
       1=>{let ours=super::merch::ours();let has=ours&&super::worn::wear(id,super::merch::HOOD);OUR_HOOD.store(has,Ordering::Relaxed);if !has&&!super::worn::wear(id,ON[0]){self.lost+=1}tell(format!("Floor94 our own print on the hood: {ours}"))}
       2=>{if super::worn::wear(id,SKINS[1]){self.skin=SKINS[1]}else{self.skin=FACE.0;self.lost+=1}
          for _ in 0..120{if super::worn::known(id,SKINS[0]){break}unsafe{scriptWait(0)}}if super::worn::wear(id,SKINS[0]){self.skin=SKINS[0]}}
       3=>{super::worn::strip(id,&[BEARDS]);if !super::worn::wear(id,ON[1]){self.lost+=1}}
       _=>{}
    }
    if self.step<4{self.step+=1;return}
    let w=super::worn::worn(id);self.model=Id::default();self.pieces=w.iter().map(|p|p.0).collect();
    let l=unsafe{outfitSave(Who64(id.0,id.1))};if l!=0{LOOK.store(l,Ordering::Release)}else{self.stop=self.men>=3}
    tell(format!("Floor94 the Champ is dressed after {} others: {} pieces, {} not on, look kept {}",self.tries,w.len(),self.lost,l!=0));toss(id,DELETE);
 }
 /// As long as nobody expects anything of him he leans his cheek on his fist, the other arm on the table: two of the game's recordings of a
 /// man at a table, from the hips up, each played slowly where the hand rests at the face, one after the other. When it is his turn to
 /// show or to bet he puts the hand down first.
 fn lean(&mut self,t:u32){
    if t.wrapping_sub(self.lean_due)>0x8000_0000{return}self.lean_due=t.wrapping_add(160);let a=self.id;let (d,ways)=(jo(LEANS),[jo("idle_f"),jo("idle_e")]);
    let at_ease=self.worn&&self.there()&&yes(VISIBLE,&[a.0,a.1])&&(yes(SITTING,&[a.0,a.1,TABLE])||crate::chair_wait(TABLE).is_some_and(|w|yes(SITTING,&[a.0,a.1,w])))&&t.wrapping_sub(crate::players::CHAMP_ASKED.load(Ordering::Relaxed))>2600;
    if !at_ease{if self.lean>0{if self.there(){for c in ways{call(CLIP_END,&[a.0,a.1,d,c,0.30f32.to_bits() as u64]);}}self.lean=0;}self.lean_due=t.wrapping_add(if self.there(){260}else{1500});return}
    call(CLIP_ASK,&[d]);if !yes(CLIP_HERE,&[d]){return}
    let here=|c:u64|yes(CLIP_ON,&[a.0,a.1,d,c,3]).then(||read::<f32>(CLIP_AT,&[a.0,a.1,d,c]).unwrap_or(0.));
    let (c,from,pace,into)=match self.lean{
       1=>match here(ways[0]){Some(k)if k<0.585=>return,_=>(1,0.505,0.55,0.9)},
       2=>match here(ways[1]){Some(k)if k<0.755=>return,_=>(0,0.215,0.50,0.9)},
       _=>(0,0.105,1.0,0.35)};
    clip_upper(a,d,ways[c],from,pace,into);self.lean=c as u8+1;self.lean_due=t.wrapping_add(400);
 }
 /// The cap goes with him, and over our own hood the two aqua cuffs, each tied to a forearm a hand's breadth before the wrist.
 fn cap(&mut self,t:u32){
    let on=self.worn&&self.there()&&yes(VISIBLE,&[self.id.0,self.id.1]);let id=self.id;
    for n in 0..THINGS.len(){let (key,bone,p,r)=THINGS[n];let mut h=self.things[n];
       if h.valid(){
          if self.on_whom[n]!=id||!self.there(){toss(h,DELETE_ANY);h=Id::default();self.things[n]=h}
          else if on!=self.shown[n]{self.shown[n]=on;call(DISPLAY,&[h.0,h.1,on as u64]);}
          HELD[n].0.store(h.0,Ordering::Release);HELD[n].1.store(h.1,Ordering::Release);continue}
       if !on||n>0&&!OUR_HOOD.load(Ordering::Relaxed)||t.wrapping_sub(self.cap_due[n])>0x8000_0000{continue}self.cap_due[n]=t.wrapping_add(1500);
       call(WANT,&[key,0]);if !yes(HERE,&[key]){self.cap_due[n]=t.wrapping_add(100);continue}
       let Some(q)=read::<V>(POSITION,&[id.0,id.1,0]).filter(|q|q.iter().all(|n|n.is_finite())) else{continue};
       let number=|s:&str|read::<i32>(BONE_BY_NAME,&[id.0,id.1,jo(s)]).filter(|&b|b>=0);let at=|b:i32|read::<V>(BONE_PLACE,&[id.0,id.1,b as u32 as u64]).filter(|q|q.iter().all(|n|n.is_finite()));
       let Some(b)=number(bone) else{continue};let mut p=p;
       if n>0{let Some(l)=number(["","SKEL_R_Hand","SKEL_L_Hand"][n]).and_then(|w|{let (a,c)=(at(b)?,at(w)?);Some((0..3).map(|k|(a[k]-c[k])*(a[k]-c[k])).sum::<f32>().sqrt())}).filter(|l|(0.15..0.40).contains(l)) else{continue};p[0]+=l}
       let mut o=Id::default();if unsafe{spawnObject(key,Xyz(q[0],q[1],q[2]+1.,0.),&mut o)}==0||!o.valid(){continue}
       call(SOLID,&[o.0,o.1,0,0,0]);let f=|v:f32|v.to_bits() as u64;let xy=|a:f32,b:f32|f(a)|f(b)<<32;
       call(TIE,&[o.0,o.1,id.0,id.1,b as u32 as u64,xy(p[0],p[1]),f(p[2]),xy(r[0],r[1]),f(r[2]),0,0,0,0,2,1]);
       if n>0{tell(format!("Floor94 a cuff on {bone}, {:.3} m along it",p[0]))}
       self.things[n]=o;self.on_whom[n]=id;self.shown[n]=true;HELD[n].0.store(o.0,Ordering::Release);HELD[n].1.store(o.1,Ordering::Release);
    }
 }
}
/// The cap (legendary_94_cap_c), how it sits on the bone of the head: up, ahead, aside, and its turn (measured on him from the side and in
/// front); the cuffs (legendary_champ_cuff), their middle this far before the wrist.
const THINGS:[(u64,&str,[f32;3],[f32;3]);3]=[(0xD3FEEF8D1FA5B340,"SKEL_Head",[0.077,-0.005,0.0],[0.0,1.5708,0.0]),(CUFF,"SKEL_R_Forearm",[-0.036,0.0,0.0],[0.0;3]),(CUFF,"SKEL_L_Forearm",[-0.036,0.0,0.0],[0.0;3])];
const CUFF:u64=0xDC3B633339BD7A44;const BONE_BY_NAME:u64=0x3893EDB145357016;const BONE_PLACE:u64=0xCB97E35A7D305AF1;
use core::sync::atomic::AtomicU64;static HELD:[(AtomicU64,AtomicU64);3]=[(AtomicU64::new(0),AtomicU64::new(0)),(AtomicU64::new(0),AtomicU64::new(0)),(AtomicU64::new(0),AtomicU64::new(0))];
/// He wears the hood with our print.
static OUR_HOOD:core::sync::atomic::AtomicBool=core::sync::atomic::AtomicBool::new(false);
/// The plugin goes: his look and his things with it.
fn champ_release(){let l=LOOK.swap(0,Ordering::AcqRel);if l!=0{unsafe{outfitRelease(l)}}for h in &HELD{toss(Id(h.0.swap(0,Ordering::AcqRel),h.1.swap(0,Ordering::AcqRel)),DELETE_ANY)}}
// ---- the recordings: played the way the game's scripts do it (a block with folder, recording, start, pace, weight, the blends, how long, flags)
const LEANS:&str="ambient@scenarios@sit@chair@attable@bored@male_a@average@idles@idle_med";const TABLE:u64=0x3E5C6B0D;const SITTING:u64=0xA837DD93CB2953EE;
const CLIP_ASK:u64=0xCDE06B4B579D5D52;const CLIP_HERE:u64=0xFF64BF35D8009017;const CLIP_PLAY:u64=0xB818030E885E113A;const CLIP_ON:u64=0x593B6EB7211B62A3;const CLIP_AT:u64=0x61D7758C9D8ADFC7;const CLIP_END:u64=0x2BF15FF56800C95E;
fn jo(s:&str)->u64{crate::cheers::joaat(s) as u64}
/// Only from the hips up, over what the legs do; it holds its last picture until the next one comes.
fn clip_upper(id:Id,folder:u64,clip:u64,from:f32,pace:f32,into:f32){
 #[repr(C,align(16))]struct Block([u8;0x100]);let mut b=Block([0;0x100]);let mut put=|at:usize,v:&[u8]|b.0[8+at..8+at+v.len()].copy_from_slice(v);
 put(0,&(folder as u32).to_le_bytes());put(4,&(clip as u32).to_le_bytes());put(8,&from.to_le_bytes());put(12,&pace.to_le_bytes());put(16,&1f32.to_le_bytes());put(24,&into.to_le_bytes());put(28,&0.4f32.to_le_bytes());put(32,&(-1i32).to_le_bytes());
 put(48,&2u64.to_le_bytes());put(56,&1u64.to_le_bytes());put(64,&0x8000u64.to_le_bytes());put(72,&(-1f32).to_le_bytes());call(CLIP_PLAY,&[id.0,id.1,b.0.as_ptr() as u64]);
}

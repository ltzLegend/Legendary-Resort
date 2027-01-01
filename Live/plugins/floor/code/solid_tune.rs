// Only in Claude's own test starts: poses and a close camera out of a small file beside the plugin, read while the game runs, so
// that a hand can be set right by looking at it. In every other start the file is never looked for.
static TUNED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
#[derive(Default)]
struct Tune{holds:Vec<(Hold,Hold)>,hands:Vec<(String,[f32;6])>,cam:Option<[f32;7]>,see:Option<[f32;6]>,wear:Vec<(bool,u32,u32)>,build:Option<f32>}
static TUNE:std::sync::Mutex<Tune>=std::sync::Mutex::new(Tune{holds:Vec::new(),hands:Vec::new(),cam:None,see:None,wear:Vec::new(),build:None});
/// `cam u v h  u v h  fov`, `see out up aim fov raise side` (a slot machine), `hold NAME 12 curls 5 thumb 3 tip`, `hand NAME u v h yaw pitch roll`.
pub(crate) fn tune(text:&str){
 let mut t=Tune::default();
 for l in text.lines(){
    let mut w=l.split_whitespace();let Some(kind)=w.next() else{continue};
    let name=if kind=="cam"||kind=="see"{""}else{w.next().unwrap_or("")};let n:Vec<f32>=w.filter_map(|x|x.parse().ok()).collect();
    match kind{
       "cam" if n.len()==7=>t.cam=Some(std::array::from_fn(|i|n[i])),
       "see" if n.len()==6=>t.see=Some(std::array::from_fn(|i|n[i])),
       "hold" if n.len()==20=>{if let Some(old)=[("REST",REST),("FLAT",FLAT),("COVER",COVER),("PINCH",PINCH),("OPEN",OPEN),("POINT",POINT)].iter().find(|h|h.0==name){
          t.holds.push((old.1,Hold{curl:std::array::from_fn(|k|std::array::from_fn(|i|n[3*k+i])),thumb:std::array::from_fn(|i|n[12+i]),tip:std::array::from_fn(|i|n[17+i])}))}}
       // what the dealer beside him puts on (`wear 1E5F0A2B` or `wear 1E5F0A2B/9ED83011`) or takes off (`bare 864B03AE`: a kind)
       "wear"|"bare"=>{let (a,b)=name.split_once('/').unwrap_or((name,"0"));if let (Ok(a),Ok(b))=(u32::from_str_radix(a,16),u32::from_str_radix(b,16)){t.wear.push((kind=="wear",a,b))}}
       // the build of the dealer beside him: so much of the Champ's numbers (`build it 0`)
       "build" if n.len()==1=>t.build=Some(n[0]),
       // how the bend is shared out along the back (`leans it 0.55 0.25 0.12 0.08`)
       "leans" if n.len()==4=>lean_by(std::array::from_fn(|i|n[i])),
       "hand" if n.len()==6=>t.hands.push((name.to_string(),std::array::from_fn(|i|n[i]))),
       _=>{}
    }
 }
 let on=t.cam.is_some()||t.see.is_some()||!t.holds.is_empty()||!t.hands.is_empty();
 if let Ok(mut q)=TUNE.lock(){*q=t}TUNED.store(on,std::sync::atomic::Ordering::Release);
}
fn tuning()->bool{TUNED.load(std::sync::atomic::Ordering::Acquire)}
fn held_as(h:Hold)->Hold{if !tuning(){return h}TUNE.lock().ok().and_then(|t|t.holds.iter().find(|q|q.0==h).map(|q|q.1)).unwrap_or(h)}
fn hand_as(name:&str,own:[f32;6])->[f32;6]{if !tuning(){return own}TUNE.lock().ok().and_then(|t|t.hands.iter().find(|q|q.0==name).map(|q|q.1)).unwrap_or(own)}
/// The close camera at this table: eye, point looked at, width of view.
pub(crate) fn tuned_view(id:&str)->Option<([f32;3],[f32;3],f32)>{
 if !tuning(){return None}let n=TUNE.lock().ok()?.cam?;let c=Cloth::of(id)?;Some((c.site(n[0],n[1],n[2]),c.site(n[3],n[4],n[5]),n[6]))
}
/// How a slot machine is looked at (see SEE in shot.rs).
pub(crate) fn tuned_see()->Option<[f32;6]>{if !tuning(){return None}TUNE.lock().ok()?.see}
/// Reads the file again if it has changed: true when there is something new.
pub(crate) fn poll_tune(now:u32,read:impl Fn()->String)->bool{
 static AT:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);static LAST:std::sync::Mutex<String>=std::sync::Mutex::new(String::new());
 if now.wrapping_sub(AT.load(std::sync::atomic::Ordering::Relaxed))<400{return false}AT.store(now,std::sync::atomic::Ordering::Relaxed);
 let t=read();LAST.lock().is_ok_and(|mut l|*l!=t&&{tune(&t);*l=t;true})
}
/// How the things of the uniform sit on the chest (pins.rs), `hand PIN up ahead left  turn turn turn`, `hand BOW ...`.
pub(crate) fn sewn_at(name:&str,own:[f32;6])->[f32;6]{hand_as(name,own)}
pub(crate) fn asked_build()->Option<f32>{TUNE.lock().ok()?.build.take()}
/// The clothes asked for since the last question.
pub(crate) fn wardrobe()->Vec<(bool,u32,u32)>{TUNE.lock().map(|mut t|std::mem::take(&mut t.wear)).unwrap_or_default()}

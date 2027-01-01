use std::{cell::RefCell,ffi::CString};
use crate::ink::{drawImagePart,drawLine,drawPoly,drawRect,drawTextFont};
#[link(name="ViceHook",kind="raw-dylib")] extern "C"{
 fn getTextWidthFont(s:*const i8,size:f32,font:i32)->f32;
 fn createTexture(p:*const i8)->i32;
 fn preloadTextures(ids:*const i32,n:i32);
}
fn load()->[i32;8]{
 let ids=ICONS.map(|name|{
    let Ok(c)=CString::new(crate::tester_assets().join("art").join(name).to_string_lossy().into_owned())else{return -1};
    unsafe{createTexture(c.as_ptr())}
 });
 unsafe{preloadTextures(ids.as_ptr(),8)}
 ids
}
/// What the tables remember from one turn to the next. The game gives the plugin's turn to whichever of its threads is free,
/// so it must not hang on a thread: until 21 Dec 2026 it did, and every thread had its own idea of the hand on the table.
/// Only the plugin's own turn comes here, and that is one at a time.
///
/// Since 30 Dec 2026 several tables play at once (the owner: "dealers should also be dealing the games... not just standing there until I play at a
/// table"): the one he sits at or the nearest (stage 0, as it always was) and those around him (around.rs), each with a memory of its own. Which one
/// is meant is said for the length of a call (`on_stage`) and is back at 0 before the turn is given away.
pub(crate) const AROUND:usize=9;pub(crate) const STAGES:usize=1+AROUND;
/// Not a thread's own: a turn does not stay on one thread to its end. Whatever asks the game for a model or an object can give
/// the turn away in the middle, and it comes back on another thread. With a number of the thread's own the first table then
/// played on the last one's stage, and neither dealt (the builds of 30 Dec 2026 before this one: his own blackjack table and the
/// nearest one stood with chips down and no cards). The turn itself is still one at a time.
static STAGE_NO:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
pub(crate) fn stage_no()->usize{STAGE_NO.load(std::sync::atomic::Ordering::Relaxed)}
/// What `f` does, it does at the k-th of the tables that play.
pub(crate) fn on_stage<R>(k:usize,f:impl FnOnce()->R)->R{let was=STAGE_NO.swap(k.min(STAGES-1),std::sync::atomic::Ordering::Relaxed);let r=f();STAGE_NO.store(was,std::sync::atomic::Ordering::Relaxed);r}
pub(crate) struct Kept<T>{cells:[std::sync::OnceLock<Own<T>>;STAGES],first:fn()->T,one:bool}
struct Own<T>(T);
unsafe impl<T> Send for Own<T>{}
unsafe impl<T> Sync for Own<T>{}
impl<T> Kept<T>{
 /// One for each table that plays.
 pub(crate) const fn new(first:fn()->T)->Self{Self{cells:[const{std::sync::OnceLock::new()};STAGES],first,one:false}}
 /// The same for all of them: pictures, the panel on the screen, what belongs to him alone.
 pub(crate) const fn one(first:fn()->T)->Self{Self{cells:[const{std::sync::OnceLock::new()};STAGES],first,one:true}}
 pub(crate) fn with<R>(&self,f:impl FnOnce(&T)->R)->R{let k=if self.one{0}else{stage_no()};f(&self.cells[k].get_or_init(||Own((self.first)())).0)}
}
static ASSETS:Kept<[i32;8]>=Kept::one(load);
static BLACKJACK:Kept<i32>=Kept::one(load_blackjack);
static PANEL:Kept<RefCell<Option<Box<Panel>>>>=Kept::one(||RefCell::new(None));
static DRAW:Kept<RefCell<Board>>=Kept::new(||RefCell::new(Board::new()));
static CROUPIER:Kept<RefCell<Croupier>>=Kept::new(||RefCell::new(Croupier::default()));
static SHOW:Kept<RefCell<Show>>=Kept::new(||RefCell::new(Show::default()));
static SECRET:Kept<RefCell<Option<Public>>>=Kept::new(||RefCell::new(None));
/// What the session keeps to itself until it pays. Only the dealer's hands get it, never the panel.
pub(crate) fn secret(v:Option<Public>){SECRET.with(|s|*s.borrow_mut()=v)}
/// The dealer of this table plays a written scene right now.
pub(crate) fn shows(id:&str)->bool{staged(id)&&crate::adapter::things::real(id)}
static PLACE:[std::sync::atomic::AtomicU8;STAGES]=[const{std::sync::atomic::AtomicU8::new(0)};STAGES];
/// Where he stands at a table without chairs.
pub(crate) fn standing(n:Option<u8>){PLACE[stage_no()].store(n.unwrap_or(0),std::sync::atomic::Ordering::Relaxed)}
pub(crate) fn place_of()->Option<u8>{Some(PLACE[stage_no()].load(std::sync::atomic::Ordering::Relaxed)).filter(|&n|n!=0)}
/// A table that plays for the eye only (demo.rs): nothing of it is painted, and it is as loud as it is near.
static QUIET:[std::sync::atomic::AtomicBool;STAGES]=[const{std::sync::atomic::AtomicBool::new(false)};STAGES];
static LOUDNESS:[std::sync::atomic::AtomicU32;STAGES]=[const{std::sync::atomic::AtomicU32::new(1000)};STAGES];
pub(crate) fn quiet(on:bool){QUIET[stage_no()].store(on,std::sync::atomic::Ordering::Relaxed);loudness(1.)}
pub(crate) fn loudness(k:f32){LOUDNESS[stage_no()].store((k.clamp(0.,1.)*1000.) as u32,std::sync::atomic::Ordering::Relaxed)}
fn loud()->f32{LOUDNESS[stage_no()].load(std::sync::atomic::Ordering::Relaxed) as f32/1000.}
fn unseen()->bool{QUIET[stage_no()].load(std::sync::atomic::Ordering::Relaxed)}
pub(crate) fn show_busy()->bool{SHOW.with(|s|s.borrow().busy())}
pub(crate) fn show_hurry(){SHOW.with(|s|s.borrow_mut().hurry())}
pub(crate) fn show_dice()->bool{SHOW.with(|s|s.borrow().dice())}
pub(crate) fn show_holds()->bool{SHOW.with(|s|s.borrow().holds())}
pub(crate) fn show_due(state:State)->Option<u64>{SHOW.with(|s|s.borrow().due(state))}
static EAR:Kept<RefCell<Ear>>=Kept::new(||RefCell::new(Ear::default()));

fn load_blackjack()->i32{
 let path=crate::tester_assets().join("art").join("blackjack.png").to_string_lossy().into_owned();
 if !std::path::Path::new(&path).is_file(){return -1}
 let Ok(c)=CString::new(path)else{return -1};
 let tex=unsafe{createTexture(c.as_ptr())};
 if tex>=0{unsafe{preloadTextures(&tex,1)}}
 tex
}
fn deck_ready()->bool{BLACKJACK.with(|t|*t>=0)}
pub fn warm(){ASSETS.with(|_|{});BLACKJACK.with(|_|{});}
pub fn capture(p:&Panel){PANEL.with(|cell|{let mut s=cell.borrow_mut();if let Some(item)=&mut *s{**item=*p}else{*s=Some(Box::new(*p))}})}
fn paint(b:&Board,top:f32,sy:f32){
 let sx=sy/COMPOSE.with(|a|a.get().1);let left=COMPOSE.with(|a|a.get().0[0])-512.*sx;
 let x=|u:&f32|left+u*sx;let y=|v:&f32|top+v*sy;
 let alpha=COMPOSE.with(|a|a.get().3);
 let fade=|c:u32| (c & !255)|(((c & 255)as f32*alpha) as u32);
 for item in &b.items{unsafe{match item{
   Item::Rect(a,d,w,h,c)=>drawRect(x(a),y(d),w*sx,h*sy,fade(*c)),
   Item::Line(a,d,u,v,k,c)=>drawLine(x(a),y(d),x(u),y(v),k*sy,fade(*c)),
   Item::Poly(z,c)=>{
     if z.len()>128{continue}
     let mut p=[0f32;128];for (i,v) in z.iter().enumerate(){p[i]=if i%2==0{x(v)}else{y(v)}}drawPoly(p.as_ptr(),(z.len()/2) as i32,fade(*c));
   },
   Item::Label(a,d,h,c,align,font,text,max)=>{
     let Ok(s)=CString::new(text.as_str())else{continue};
     let size=h*sy;let w=getTextWidthFont(s.as_ptr(),size,*font);
     let actual=if w>max*sx{size*max*sx/w}else{size};
     drawTextFont(s.as_ptr(),x(a),y(d)+(size-actual)*0.5,actual,fade(*c),*align,*font);
   },
   Item::Tile(8,n,a,d,w,h,_,_)=>{
     let id=BLACKJACK.with(|t|*t);
     if id>=0{
        if let Some((u,v,p,q))=card_crop(*n){
           drawImagePart(id,u,v,p,q,x(a),y(d),w*sx,h*sy,alpha)
        }
     }
   },
   Item::Tile(art,n,a,d,w,h,lo,hi)=>{
     let id=ASSETS.with(|s|s[*art as usize]);
     let tw=if *art<4{240.}else{160.};
     if id>=0 {drawImagePart(id,*n as f32*tw,148.*lo,tw,148.*(hi-lo),x(a),y(d),w*sx,h*sy,alpha)}
   }
 }}}
}
/// The game's pictures come at uneven moments. What moves by the clock would stumble with them, so it moves by this one: the
/// same time, but in even steps.
#[derive(Default)]
struct Even{real:u32,now:f64,step:f64}
impl Even{fn at(&mut self,t:u32)->f64{
 let d=t.wrapping_sub(self.real) as f64;self.real=t;if d>150.||self.now==0.{self.now=t as f64;self.step=d.clamp(8.,40.);return self.now}
 if d==0.{return self.now}
 self.step+=(d-self.step)*0.12;self.now+=self.step;let off=t as f64-self.now;self.now+=off*0.10;if off.abs()>40.{self.now=t as f64}self.now
}}
static CHIMES:Kept<RefCell<Chimes>>=Kept::new(||RefCell::new(Chimes::default()));
static EVEN:Kept<RefCell<Even>>=Kept::new(||RefCell::new(Even::default()));
pub fn emit(time:u32,v:&Public){
 PANEL.with(|p|if let Some(p)=p.borrow().as_ref(){
    DRAW.with(|b|{let mut b=b.borrow_mut();
        // Blackjack has real cards and chips when their models are in. Its deal then runs at a pace hands can keep.
        let spun=matches!(v.face,Face::Wheel(..))&&crate::adapter::things::real(v.id)&&crate::news::wheels_turn();
        let staged=shows(v.id);b.shows=staged;b.known=!staged||SHOW.with(|s|s.borrow().known());b.open=if staged&&v.id=="F1"{SHOW.with(|s|{let s=s.borrow();(s.turned()&&!s.known()).then_some(s.open as usize)})}else{None};b.says=if staged{SHOW.with(|s|SECRET.with(|q|s.borrow().words(q.borrow().as_ref().unwrap_or(v),v)))}else{None};
        let glass=if matches!(v.face,Face::Poker(..))&&crate::adapter::things::able(){glass_of(v.id)}else{None};
        b.half=v.single;b.real=glass.is_some()||spun||staged||v.single&&crate::adapter::things::real(v.id);
        b.seat=crate::adapter::viewer_seat().or_else(place_of).unwrap_or(3);
        // `time_`: the clock on the wall; `own`: the table's (the same, unless he hurries the dealer of a blackjack table)
        let time_=time;let own=if v.single{time.wrapping_sub(b.lag)}else{time};let time=b.clock(own);let even=EVEN.with(|e|e.borrow_mut().at(own));b.build(v,p,time);if b.quick&&!b.held&&!b.deal.active(time){b.quick=false}
        // the dealer's own scene brings its sounds along, and so does the man at the wheel
        EAR.with(|e|{let mut e=e.borrow_mut();e.by_hand=v.single&&b.real;e.hear(v,&b.deal,time,&mut Loud,staged||spun)});
        if v.single&&b.real{for (n,l) in b.rattle(v,b.seat,own){Loud.play(n,l,false);}for (n,l) in b.swept_heard(v,b.seat,b.fine_(even)){Loud.play(n,l,false);}}
        if staged{SHOW.with(|s|s.borrow_mut().sounds(|n,l|{Loud.play(n,l,false);}))}
        // and he calls what he does
        CALLER.with(|c|{let mut c=c.borrow_mut();
           if staged{let mut cues=vec![];SHOW.with(|s|s.borrow_mut().passed(|q|cues.push(q)));SECRET.with(|q|{let q=q.borrow();let w=q.as_ref().unwrap_or(v);for k in cues{c.cue(v,w,k,time_)}});c.scene(v,time_)}
           else if v.single&&b.real{let s=*b.signal.borrow();if s.0==v.id{c.blackjack(v,(s.1,s.2,s.3),own)}}
           c.due(own,call)});
        // the stage of The Final Table follows what lies on the felt
        if v.id=="F1"{let (open,mine,known,turned,busy)=SHOW.with(|s|{let s=s.borrow();(s.open,s.mine,s.known(),s.turned(),s.busy())});let l=crate::final41::VOICE.lock().ok().and_then(|mut c|c.seen(v,open,mine,known,turned,busy,time));if let Some(l)=l{crate::bridge::tell("legendary.final",&l)}}
        if b.real{
           let chair=crate::adapter::viewer_seat().or_else(place_of).unwrap_or(3);let mut things=Vec::with_capacity(48);
           if let Some(x)=glass{
              // the machine's own glass: it is asked for as soon as he sits there
              crate::adapter::things::fetch(&GLASS);if let Some(g)=Glass::of(v){g.lay(x,&mut things);CHIMES.with(|c|c.borrow_mut().hear(v,&g,|n,l|{Loud.play(n,l,false);}))}
              crate::adapter::things::lay(v.id,&things,None,time_)
           }else if spun{if let Some(w)=crate::news::now(){
              let alive=crate::adapter::things::working(v.id);let (s,l,din,calls)=CROUPIER.with(|c|{let mut c=c.borrow_mut();let s=c.turn(v,w,even,time_,chair,alive,&mut things);(s,c.told(),c.heard(),c.calls())});
              CALLER.with(|c|for q in calls{c.borrow_mut().wheel(v,q,time_)});
              for (n,loud) in din{let id=Loud.play(n,loud,false);if n.starts_with("ball_run"){EAR.with(|e|e.borrow_mut().runs(id,&mut Loud))}}
              crate::news::seated(v.id);for l in l{crate::bridge::tell("legendary.roulette",&l)}
              crate::adapter::things::lay(v.id,&things,s,time_)
           }}
           else if staged{let (s,m,w)=SHOW.with(|s|SECRET.with(|q|{let mut s=s.borrow_mut();s.mated=crate::adapter::things::mated(v.id);let a=s.turn(v,q.borrow().as_ref(),even,chair,&mut things);
              // he stands at the craps rail himself: his chips are in its grooves before him
              if v.id=="04"&&stage_no()==0&&!QUIET[0].load(std::sync::atomic::Ordering::Relaxed){if let Some(n)=place_of(){rail_chips(n,&mut things)}}
              (a,s.mate(),s.deeds())}));crate::adapter::things::lay(v.id,&things,s,time_);crate::adapter::things::second(m);crate::adapter::things::wishes(v.id,w,time_)}
           else if v.single{b.able=crate::adapter::things::led(v.id);let s=b.play(v,b.fine_(even),own,chair,&mut things);if s.is_some(){crate::adapter::things::lay(v.id,&things,s,time_);let w=b.asks_of_others(v.id.starts_with('T'),time);crate::adapter::things::round21(v.id,b.turn21(time),b.paid.get());crate::adapter::things::wishes(v.id,w,time_)}}
           else if b.solids(v,time,chair,&mut things){crate::adapter::things::lay(v.id,&things,None,time_)}
        }
        let (where_,aspect,button,alpha)=COMPOSE.with(|a|a.get());
        if alpha<=0.||unseen(){return}
        if matches!(v.face,Face::Reels{..}){
           let h=where_[2].clamp(0.32,0.58);paint(&b,where_[1]-0.5*h,h/800.);
           if let (Face::Reels{age:Some(age),..},Some([x,y]))=(&v.face,button){
              if *age<210{
                let r=0.023*(1.-*age as f32/210.);
                let mut ring=[0.;32];
                for j in 0..16{let (a,b)=(j as f32*TAU/16.).sin_cos();ring[j*2]=x+r*a/aspect;ring[j*2+1]=y+r*b}
                unsafe{drawPoly(ring.as_ptr(),16,0x77FFD488)}
              }
           }
        }else{paint(&b,TOP,SCALE);crate::bridge::told(&b.rows,alpha,aspect)}
    })
 })
}
pub fn teller(w:&crate::cashier::Window,pocket:u64,chips:u64,b:&crate::Bar){
 crate::bridge::told(&crate::screen::till(w,pocket,chips,&b.line.to_string_lossy()),1.,COMPOSE.with(|s|s.get().1));
}
/// The table sounds lie beside the slots' own, in sounds\tables. A missing file is silence, never an error on screen.
#[link(name="ViceHook",kind="raw-dylib")] extern "C"{
 fn audioPlay(path:*const u16,volume:f32,looped:i32)->i32;
 fn audioStop(id:i32)->i32;
}
static CALLER:Kept<RefCell<Caller>>=Kept::new(||RefCell::new(Caller::default()));
/// A dealer's call, from sounds\voice.
fn call(name:&str){
 // of the tables around him only the hands are heard: one voice at a time is the dealer's he stands before
 if stage_no()!=0{return}
 use std::os::windows::ffi::OsStrExt;let p=crate::tester_assets().join("sounds").join(if name.starts_with("w_"){"voicew"}else{"voice"}).join(format!("{name}.wav"));if !p.is_file(){return}
 let w:Vec<u16>=p.as_os_str().encode_wide().chain(Some(0)).collect();unsafe{audioPlay(w.as_ptr(),0.92*loud(),0);}
}
static HUM:[std::sync::atomic::AtomicI32;STAGES]=[const{std::sync::atomic::AtomicI32::new(0)};STAGES];
struct Loud;
impl Speaker for Loud{
 fn play(&mut self,name:&'static str,volume:f32,looped:bool)->i32{
    use std::os::windows::ffi::OsStrExt;
    let p=crate::tester_assets().join("sounds").join("tables").join(format!("{name}.wav"));
    if !p.is_file(){return 0}
    let w:Vec<u16>=p.as_os_str().encode_wide().chain(Some(0)).collect();
    let k=loud();if k<=0.004{return 0}
    let id=unsafe{audioPlay(w.as_ptr(),volume*k,looped as i32)};
    if looped{HUM[stage_no()].store(id,std::sync::atomic::Ordering::Release)}
    id
 }
 fn stop(&mut self,id:i32){unsafe{audioStop(id);}let _=HUM[stage_no()].compare_exchange(id,0,std::sync::atomic::Ordering::AcqRel,std::sync::atomic::Ordering::Relaxed);}
}
/// The player left the table.
pub fn hush(){SHOW.with(|s|if let Ok(mut s)=s.try_borrow_mut(){*s=Show::default()});secret(None);CROUPIER.with(|c|if let Ok(mut c)=c.try_borrow_mut(){*c=Croupier::default()});CALLER.with(|c|if let Ok(mut c)=c.try_borrow_mut(){*c=Caller::default()});EAR.with(|e|e.borrow_mut().stop(&mut Loud))}
/// The plugin is being taken out, on whatever thread that happens: no loop may outlive it.
pub fn silence(){for h in &HUM{let id=h.swap(0,std::sync::atomic::Ordering::AcqRel);if id>0{unsafe{audioStop(id);}}}}
type Framing=([f32;3],f32,Option<[f32;2]>,f32);
const DEFAULT_VIEW:Framing=([0.5,0.433,0.483],16./9.,None,1.);
static COMPOSE:Kept<std::cell::Cell<Framing>>=Kept::new(||std::cell::Cell::new(DEFAULT_VIEW));
pub(crate) fn dealer_strokes(t:u32,table:Option<&[u8]>)->Option<DealerStrokes>{
    Some(DRAW.with(|b|{let b=b.borrow();b.deal.recent(b.clock(t.wrapping_sub(b.lag)),table)}))
}
/// A hand is being played: nobody is choosing chips.
pub fn in_hand()->bool{DRAW.with(|b|matches!(b.borrow().deal.phase,Some(State::Playing)|Some(State::Revealing{..})))}
/// Test runs: where this stage's show and board stand.
pub(crate) fn stage_said(now:u32)->String{
 let show=SHOW.with(|s|{let s=s.borrow();format!("show {} round {} at {:.0} of {:.0} busy {} scene {}",s.table,s.round,s.at,if s.stop>1e12{-1.}else{s.stop},s.busy(),s.scene.is_some())});
 let board=DRAW.with(|b|{let b=b.borrow();format!("board real {} half {} shows {} deal {}",b.real,b.half,b.shows,b.deal.active(b.clock(now)))});
 format!("{show}; {board}")}
pub fn in_deal(now:u32)->bool{DRAW.with(|b|{let b=b.borrow();b.held||b.deal.active(b.clock(now.wrapping_sub(b.lag)))})}
/// He presses while the others at his blackjack table play: the dealer is quicker until it is his turn.
pub(crate) fn hurry21(now:u32){DRAW.with(|b|{let mut b=b.borrow_mut();if !b.mates.is_empty()&&(b.held||b.deal.active(b.clock(now.wrapping_sub(b.lag)))){b.quick=true}})}
pub(crate) fn hurried()->bool{DRAW.with(|b|b.borrow().quick)}
/// The clock of a blackjack table runs with the rules' own, also when he is in a hurry.
pub(crate) fn lags(by:u32){DRAW.with(|b|b.borrow_mut().lag=by)}
/// Which chairs of each table that plays have a guest of the house, one bit each: they are in the next hand of blackjack (bj_company.rs).
static COMPANY:[std::sync::atomic::AtomicU8;STAGES]=[const{std::sync::atomic::AtomicU8::new(0)};STAGES];
pub(crate) fn come(chairs:u8){COMPANY[stage_no()].store(chairs,std::sync::atomic::Ordering::Relaxed)}
/// The chair of whoever plays this table's game, and the others.
pub(crate) fn company()->(u8,u8){let own=crate::adapter::viewer_seat().or_else(place_of).unwrap_or(3).clamp(1,5);(own,COMPANY[stage_no()].load(std::sync::atomic::Ordering::Relaxed)&!(1<<(own-1))&0x1F)}
/// What the rules say about the others.
pub(crate) fn mates21(l:&[Seat21]){DRAW.with(|b|{let mut b=b.borrow_mut();if b.mates!=l{b.mates=l.to_vec()}})}
pub fn reset_framing(){COMPOSE.with(|s|s.set(DEFAULT_VIEW));DRAW.with(|b|{let mut b=b.borrow_mut();b.deal=Deal::default();b.held=false;b.station=""})}
pub fn start_framing(){COMPOSE.with(|s|s.set((DEFAULT_VIEW.0,DEFAULT_VIEW.1,None,0.)))}
pub fn place(p:[f32;3],aspect:f32,hit:Option<[f32;2]>,age:u32){
 let a=(age.saturating_sub(305) as f32/122.).min(1.);
 COMPOSE.with(|s|s.set((p,aspect,hit,a*a*(3.-2.*a))))
}
pub fn framing()->(f32,f32,f32){
 let [x,y,h]=COMPOSE.with(|s|s.get().0);(x,y,h)
}
pub fn alpha()->f32{COMPOSE.with(|a|a.get().3)}

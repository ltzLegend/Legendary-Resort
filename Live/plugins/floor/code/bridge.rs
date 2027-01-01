#![allow(dead_code,unused_imports)]
use crate::engine::{Game, Link};
use crate::host::{Host, Key, Station, View};
use crate::machine::{Floor, SCREEN_H, SCREEN_W};
use crate::pack::{Canvas, Pack};
use crate::screen::{self, Scene};
use std::ffi::{c_char, c_void, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector3 { x: f32, y: f32, z: f32, w: f32 }

type KeyboardHandler = extern "C" fn(key: u32, repeats: u16, scan: u8, extended: i32, alt: i32, was_down: i32, is_up: i32);
type EventHandler = extern "C" fn(name: *const c_char, json: *const c_char, ctx: *mut c_void);

use crate::ink::{drawImage,drawImagePart,drawLine,drawPoly,drawRect,drawTextFont};
#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    fn scriptRegister(module: *mut c_void, entry: extern "C" fn());
    fn scriptUnregister(module: *mut c_void);
    fn scriptWait(ms: u32);
    fn unloadHandlerRegister(module: *mut c_void, handler: extern "C" fn());
    fn keyboardHandlerRegister(handler: KeyboardHandler);
    fn keyboardHandlerUnregister(handler: KeyboardHandler);
    fn blockGameInput(what: u32);
    fn getGameVersion() -> u32;
    fn getHookVersion() -> u32;
    fn getHookFeature(name: *const c_char) -> i32;
    fn logLine(line: *const c_char);
    fn nativeExists(id: u64) -> i32;
    fn nativeInit(id: u64);
    fn nativePush64(value: u64);
    fn nativeCall() -> *const u64;
 
    fn createTextureFromPixels(bgra: *const u32, width: i32, height: i32) -> i32;
    fn setTexturePixels(texture: i32, bgra: *const u32, width: i32, height: i32) -> i32;
    fn audioPlay(path: *const u16, volume: f32, looped: i32) -> i32;
    fn audioPlayAt(path: *const u16, pos: Vector3, range: f32, volume: f32, looped: i32) -> i32;
    fn audioStop(id: i32) -> i32;
    fn audioVolume(id: i32, volume: f32) -> i32;
    fn eventEmit(name: *const c_char, json: *const c_char) -> i32;
    fn eventSubscribe(module: *mut c_void, name: *const c_char, handler: EventHandler, ctx: *mut c_void) -> i32;
}

const GET_ASPECT_RATIO:u64=0xF9F0FE6C20641BA6;
static TEXTURE: AtomicI32 = AtomicI32::new(-1);
static PAINTER_OK: AtomicBool = AtomicBool::new(false);
static PAINTS: AtomicU64 = AtomicU64::new(0);
static PAINT_US: AtomicU64 = AtomicU64::new(0);
static PAINT_WORST_US: AtomicU64 = AtomicU64::new(0);

fn cstr(s: &str) -> CString { CString::new(s.replace('\0', " ")).unwrap_or_default() }
extern "C" fn wheel_said(_:*const c_char,json:*const c_char,_:*mut c_void){
    if json.is_null(){return}if let Ok(s)=unsafe{std::ffi::CStr::from_ptr(json)}.to_str(){crate::display::hear(s)}
}
static HEARS:AtomicI32=AtomicI32::new(0);
/// What the sportsbook at the pool deck (LegendaryBoard88) asks of his casino money: a stake, a win, or only how much there is.
static BETS:std::sync::Mutex<Vec<crate::home::Slip>>=std::sync::Mutex::new(Vec::new());static HEARS_BETS:AtomicI32=AtomicI32::new(0);
extern "C" fn bet_said(_:*const c_char,json:*const c_char,_:*mut c_void){
    if json.is_null(){return}
    if let Some(o)=unsafe{std::ffi::CStr::from_ptr(json)}.to_str().ok().and_then(crate::home::slip){if let Ok(mut b)=BETS.lock(){if b.len()<32{b.push(o)}}}
}
pub(crate) fn slips()->Vec<crate::home::Slip>{BETS.lock().map(|mut b|b.drain(..).collect()).unwrap_or_default()}
#[link(name="ViceHook",kind="raw-dylib")] extern "C"{fn eventUnsubscribe(id:i32)->i32;}
/// Where the ball of a wheel lies when somebody sits down to it.
pub(crate) fn listen(module:*mut c_void){
    let id=unsafe{eventSubscribe(module,c"legendary.wheel".as_ptr(),wheel_said,std::ptr::null_mut())};
    if id>0{HEARS.store(id,SeqCst)}else{log("Floor49: no word from the wheels")}
    let id=unsafe{eventSubscribe(module,c"legendary.bet".as_ptr(),bet_said,std::ptr::null_mut())};if id>0{HEARS_BETS.store(id,SeqCst)}
    let id=unsafe{eventSubscribe(module,c"legendary.wash".as_ptr(),crate::adapter::wash_said,std::ptr::null_mut())};if id<=0{log("Floor137: no word from the shower")}
}
/// A word to the other plugins.
pub(crate) fn tell(name:&str,json:&str){let (n,j)=(cstr(name),cstr(json));unsafe{eventEmit(n.as_ptr(),j.as_ptr());}}
fn log(s: &str) { let c = cstr(s); unsafe { logLine(c.as_ptr()); } }
unsafe fn native(id: u64, args: &[u64]) -> Option<[u64; 2]> {
    if nativeExists(id) == 0 { return None; }
    nativeInit(id);
    for &a in args { nativePush64(a); }
    let p = nativeCall();
    if p.is_null() { None } else { Some(p.cast::<[u64; 2]>().read_unaligned()) }
}
static SENT:AtomicU64=AtomicU64::new(u64::MAX);
// Private 41D. One input reader, one simulated purse, one ticket book for the actor.
use crate::{world,players,Player,bank::Visit,economy};
use resort_games::core_lib::Bank;

static AUDIO:AtomicBool=AtomicBool::new(false);
extern "C" fn end_paint(){
    let ear=HEARS.swap(0,SeqCst);if ear>0{unsafe{eventUnsubscribe(ear);}}
    let ear=HEARS_BETS.swap(0,SeqCst);if ear>0{unsafe{eventUnsubscribe(ear);}}
    crate::adapter::release_dealers();
    crate::adapter::release_makers();
    crate::adapter::release_shot();
    crate::display::silence();
    crate::focus::tidy();
}
pub unsafe fn set_unload(module:*mut c_void){unloadHandlerRegister(module,end_paint)}
pub struct Vice<'a>{
    funds:&'a mut economy::Session,
    pos:Option<[f32;3]>,
    edge:Option<Key>,
    label:&'a mut Option<String>,
    dir:std::path::PathBuf,
    sound:bool,
    sent:u64, aspect:(f32,u64),
    /// the machine he plays
    at:Option<String>,
}
impl<'a> Vice<'a>{
    fn wide(&self,rel:&str)->Vec<u16>{
        use std::os::windows::ffi::OsStrExt;
        self.dir.join(rel).as_os_str().encode_wide().chain(Some(0)).collect()
    }
    fn first(&self,_:u32)->bool{false}
    fn new(funds:&'a mut economy::Session,label:&'a mut Option<String>)->Self{
        Self{funds,label,pos:None,edge:None,dir:crate::tester_assets(),sound:true,sent:0,aspect:LOOK.with(|c|c.get()),at:None}
    }
}
static SCENE:crate::display::Kept<std::cell::RefCell<Option<Scene>>>=crate::display::Kept::one(||std::cell::RefCell::new(None));
static LOOK:crate::display::Kept<std::cell::Cell<(f32,u64)>>=crate::display::Kept::one(||std::cell::Cell::new((16./9.,0)));
#[link(name="ViceHook",kind="raw-dylib")] extern "C"{
    fn getTextWidthFont(s:*const c_char,size:f32,font:i32)->f32;
}
fn faded(c:u32,o:f32)->u32{(c&!255)|((c&255) as f32*o) as u32}
fn disc(x:f32,y:f32,r:f32,aspect:f32,c:u32){
    let mut p=[0f32;44];for i in 0..22{let (s,q)=(i as f32*std::f32::consts::TAU/22.).sin_cos();p[2*i]=x+r*q/aspect;p[2*i+1]=y+r*s}
    unsafe{drawPoly(p.as_ptr(),22,c)}
}
/// A button as it is on the pad: a round one with its letter, or the cross with the arms that count lit.
use crate::hands;
include!("../../common/caps.rs");
/// The keys that stand for a button while he plays at the keyboard.
fn caps(k:screen::Btn)->&'static [u32]{use screen::Btn;match k{Btn::A=>&[hands::A],Btn::B=>&[hands::B],Btn::X=>&[hands::X],Btn::Y=>&[hands::Y],Btn::Lb=>&[hands::LB],Btn::Rb=>&[hands::RB],Btn::Lt=>&[hands::LT],
    Btn::UpDown=>&[hands::UP|hands::DOWN],Btn::LeftRight=>&[hands::LEFT|hands::RIGHT],Btn::Left=>&[hands::LEFT],Btn::Right=>&[hands::RIGHT],Btn::Cross=>&[hands::CROSS]}}
/// The room a button takes, as a part of the screen's width.
fn wide(k:screen::Btn,size:f32,aspect:f32)->f32{if hands::typing(){keys_wide(caps(k),size,aspect)}else{size*if matches!(k,screen::Btn::Lb|screen::Btn::Rb|screen::Btn::Lt){1.60}else{1.16}/aspect}}
fn button(k:screen::Btn,x:f32,y:f32,size:f32,o:f32,aspect:f32){
    use screen::Btn;
    if hands::typing(){return keys_draw(caps(k),x,y,size,aspect,o)}
    let (cx,cy)=(x+size*0.58/aspect,y+size*0.62);
    match k{
        Btn::A|Btn::B=>{
            let (c,t)=if k==Btn::A{(0x3FA95BE6u32,c"A")}else{(0xC9473EE6,c"B")};
            disc(cx,cy,size*0.60,aspect,faded(0x0A0D10B0,o));disc(cx,cy,size*0.53,aspect,faded(c,o));
            unsafe{drawTextFont(t.as_ptr(),cx,cy-size*0.47,size*0.80,faded(0xFFFFFFFF,o),1,0)}
        }
        Btn::X|Btn::Y=>{
            let (c,t)=if k==Btn::X{(0x3D7FD0E6u32,c"X")}else{(0xD9A322E6,c"Y")};
            disc(cx,cy,size*0.60,aspect,faded(0x0A0D10B0,o));disc(cx,cy,size*0.53,aspect,faded(c,o));
            unsafe{drawTextFont(t.as_ptr(),cx,cy-size*0.47,size*0.80,faded(0xFFFFFFFF,o),1,0)}
        }
        // the shoulders and the trigger: a pale key with its letters
        Btn::Lb|Btn::Rb|Btn::Lt=>{
            let t=match k{Btn::Lb=>c"LB",Btn::Rb=>c"RB",_=>c"LT"};let cx=x+size*0.80/aspect;
            for (r,c) in [(0.62f32,0x0A0D10B0u32),(0.54,0xD7D2C6E8)]{let (w,h)=(size*(r+0.18),size*r);let q=h*0.42;
                let p=[-w+q,-h,w-q,-h,w,-h+q,w,h-q,w-q,h,-w+q,h,-w,h-q,-w,-h+q];let mut v=[0f32;16];for i in 0..8{v[2*i]=cx+p[2*i]/aspect;v[2*i+1]=cy+p[2*i+1]*0.92}
                unsafe{drawPoly(v.as_ptr(),8,faded(c,o))}}
            unsafe{drawTextFont(t.as_ptr(),cx,cy-size*0.42,size*0.70,faded(0x14161CFF,o),1,0)}
        }
        _=>{
            let on=|a:u8|matches!((k,a),(Btn::UpDown,0|1)|(Btn::LeftRight,2|3)|(Btn::Left,2)|(Btn::Right,3)|(Btn::Cross,_));
            disc(cx,cy,size*0.60,aspect,faded(0x0A0D10B0,o));
            let (w,l)=(size*0.15,size*0.46);
            for (a,(dx,dy)) in [(0.,-1.),(0.,1.),(-1.,0.),(1.,0.)].into_iter().enumerate(){
                let c=faded(if on(a as u8){0xF3CC74FF}else{0x8E8B84C8},o);
                let q=[(dx*w-dy*w,dy*w+dx*w),(dx*l-dy*w,dy*l+dx*w),(dx*l+dy*w,dy*l-dx*w),(dx*w+dy*w,dy*w-dx*w)];
                let mut p=[0f32;8];for (i,(u,v)) in q.into_iter().enumerate(){p[2*i]=cx+u/aspect;p[2*i+1]=cy+v}
                unsafe{drawPoly(p.as_ptr(),4,c)}
            }
        }
    }
}
/// A dark breath behind the lines, so that they can be read over a bright machine: strongest in the corner, gone where they begin.
fn shade()->i32{
    let old=TEXTURE.load(SeqCst);if old!=-1{return old}
    const W:usize=96;const H:usize=48;let soft=|t:f32|{let t=t.clamp(0.,1.);t*t*(3.-2.*t)};
    let mut px=vec![0u32;W*H];
    for y in 0..H{for x in 0..W{
        let a=soft((x as f32+0.5)/W as f32/0.42)*soft((y as f32+0.5)/H as f32/0.55);
        let k=|c:f32|(c*a+0.5) as u32;px[y*W+x]=k(255.)<<24|k(5.)<<16|k(6.)<<8|k(9.);
    }}
    let made=unsafe{createTextureFromPixels(px.as_ptr(),W as i32,H as i32)};TEXTURE.store(if made>=0{made}else{-2},SeqCst);made
}
/// The small lines in the lower right corner, the lowest first, all ending at the same edge.
fn lines(rows:&[screen::Row],o:f32,aspect:f32){
    use screen::Bit;
    const EDGE:f32=0.976;let (mut y,mut left)=(0.952f32,EDGE);
    let laid:Vec<_>=rows.iter().map(|r|{
        y-=r.size*1.42;
        let made:Vec<(f32,Option<CString>)>=r.bits.iter().map(|b|match b{
            Bit::Text(s,_)=>{let c=cstr(s);(unsafe{getTextWidthFont(c.as_ptr(),r.size,0)},Some(c))}
            Bit::Key(k)=>(wide(*k,r.size,aspect),None),Bit::Gap(k)=>(k*r.size/aspect,None)}).collect();
        let x=EDGE-made.iter().map(|m|m.0).sum::<f32>();left=left.min(x);(r,made,x,y)
    }).collect();
    if !rows.is_empty(){crate::ask::tall(0.952-y)}
    if left<EDGE{let t=shade();if t>=0{let (a,b)=((left-0.085).max(0.),(y-0.060).max(0.));unsafe{drawImage(t,a,b,1.-a,1.-b,0.66*o)}}}
    for (r,made,mut x,y) in laid{
        for (b,(w,c)) in r.bits.iter().zip(&made){
            match (b,c){
                (Bit::Text(_,col),Some(c))=>unsafe{
                    let d=(r.size*0.055).max(0.0010);
                    for (dx,dy) in [(d,d),(-d*0.6,d*0.8),(d*0.8,-d*0.5)]{drawTextFont(c.as_ptr(),x+dx/aspect,y+dy,r.size,faded(0x05070A9E,o),0,0)}
                    drawTextFont(c.as_ptr(),x,y,r.size,faded(*col,o),0,0)
                },
                (Bit::Key(k),_)=>button(*k,x,y,r.size,o,aspect),
                _=>{}
            }
            x+=w;
        }
    }
}
/// How many times wider than high the picture is.
pub(crate) fn aspect()->f32{unsafe{native(GET_ASPECT_RATIO,&[])}.map(|r|f32::from_bits(r[0] as u32)).filter(|a|a.is_finite()&&*a>0.5&&*a<5.0).unwrap_or(16./9.)}
/// A table's word, in the same corner and the same hand as the machines' lines.
pub(crate) fn told(rows:&[screen::Row],o:f32,aspect:f32){if !rows.is_empty(){lines(rows,o,aspect)}}
/// Credit, bet and win on the machine's own glass.
fn meters(sc:&Scene,id:&str,o:f32,aspect:f32){
    static FIGURES:std::sync::atomic::AtomicI32=std::sync::atomic::AtomicI32::new(-1);
    use crate::meters::Mark;
    let mut tex=FIGURES.load(SeqCst);
    if tex==-1{let (px,w,h)=crate::meters::picture();let made=unsafe{createTextureFromPixels(px.as_ptr(),w as i32,h as i32)};tex=if made>=0{made}else{-2};FIGURES.store(tex,SeqCst)}
    if tex<0{return}
    let (marks,seen)=crate::meters::meters(id,sc.credit,sc.bet,sc.win,aspect,|u,v|crate::adapter::on_glass(id.as_bytes(),u,v));let o=o*seen;if o<=0.01{return}
    for m in &marks{unsafe{match m{
        Mark::Poly(q,c)=>{let p=[q[0][0],q[0][1],q[1][0],q[1][1],q[2][0],q[2][1],q[3][0],q[3][1]];drawPoly(p.as_ptr(),4,faded(*c,o))}
        Mark::Line(a,b,k,c)=>drawLine(a[0],a[1],b[0],b[1],*k,faded(*c,o)),
        Mark::Piece(_,s,d)=>drawImagePart(tex,s[0],s[1],s[2],s[3],d[0],d[1],d[2],d[3],o),
    }}}
}
/// The winning symbols on the real reels: they stay bright in a frame of light, the others step back. A held coin has its worth on it.
fn light(sc:&Scene,id:&str,o:f32,aspect:f32){
    let id=id.as_bytes();let (cols,rows)=(sc.game.reels,sc.game.rows.min(3));
    let quad=|c:usize,r:usize,k:f32,col:u32|if let Some(q)=crate::adapter::reel_cell(id,c,r,k){let p=[q[0][0],q[0][1],q[1][0],q[1][1],q[2][0],q[2][1],q[3][0],q[3][1]];unsafe{drawPoly(p.as_ptr(),4,col)}};
    let ring=|c:usize,r:usize,k:f32,width:f32,col:u32|if let Some(q)=crate::adapter::reel_cell(id,c,r,k){for i in 0..4{let (a,b)=(q[i],q[(i+1)%4]);unsafe{drawLine(a[0],a[1],b[0],b[1],width,col)}}};
    let hit=|c:usize,r:usize|sc.highlight.contains(&(c,r));
    if sc.highlight.iter().any(|&(c,r)|c<cols&&r<rows){
        for c in 0..cols{for r in 0..rows{if !hit(c,r){quad(c,r,1.,faded(0x04050888,o))}}}
        for c in 0..cols{for r in 0..rows{if hit(c,r){
            let beat=0.5+0.5*(sc.time*6.5+c as f32*0.7).sin();
            quad(c,r,0.96,faded(0xFFE09A00|(14.+20.*beat) as u32,o));
            ring(c,r,1.02,0.0125,faded(0xFFC24A00|(34.+34.*beat) as u32,o));ring(c,r,0.965,0.0062,faded(0xFFD67000|(90.+60.*beat) as u32,o));ring(c,r,0.955,0.0026,faded(0xFFF2C8FF,o));
        }}}
    }
    if sc.respins.is_some(){
        for &(c,r,v) in &sc.held{if c<cols&&r<rows{
            ring(c,r,0.96,0.0028,faded(0xF3CC74F0,o));
            if v!=u64::MAX{if let Some(q)=crate::adapter::reel_cell(id,c,r,0.9){
                let (x,y,h)=((q[2][0]+q[3][0])*0.5,(q[2][1]+q[3][1])*0.5,(q[3][1]-q[0][1]).abs()*0.26);let t=cstr(&v.to_string());
                unsafe{drawTextFont(t.as_ptr(),x+0.0014/aspect,y-h*1.12+0.0014,h,faded(0x05070AE0,o),1,0);drawTextFont(t.as_ptr(),x,y-h*1.12,h,faded(0xFFF6E0FF,o),1,0)}
            }}
        }}
    }
}
static CLOCK:std::sync::OnceLock<Instant>=std::sync::OnceLock::new();
impl Host for Vice<'_>{
    fn now_ms(&mut self)->u64{1000+CLOCK.get_or_init(Instant::now).elapsed().as_millis() as u64}
    fn log(&mut self,s:&str){log(s)}
    fn notice(&mut self,s:&str){let c=cstr(s);unsafe{crate::ask::hudNotice(11,c.as_ptr(),3.5);}}
    fn player(&mut self)->Option<[f32;3]>{self.pos}
    fn offer(&mut self,label:Option<&str>){*self.label=label.map(str::to_owned)}
    fn offer_taken(&mut self)->bool{self.edge.take()==Some(Key::A)}
    fn keys(&mut self,out:&mut Vec<Key>){out.extend(self.edge.take())}
    fn lock_input(&mut self){unsafe{blockGameInput(1|2)}}
    fn wallet(&mut self)->Option<i64>{self.funds.purse(false).balance()}
    fn wallet_take(&mut self,d:i64)->bool{d>0 && u32::try_from(d).is_ok_and(|n|self.funds.purse(false).take(n))}
    fn wallet_pay(&mut self,d:i64)->bool{d>0 && u32::try_from(d).is_ok_and(|n|self.funds.purse(false).pay(n))}
    fn load_book(&mut self)->Option<String>{None}
    fn save_book(&mut self,text:&str)->bool{
        // The only live owner is Floor.book. Like all other Trial balances it expires with the actor.
        crate::ledger::Book::from_text(text).is_ok()
    }
    fn sit(&mut self,_:&Station)->View{self.lock_input();View::Panel}
    fn stand(&mut self,s:&Station){log(&format!("41D left {}. Pocket test dollars {:?}",s.id,self.wallet()))}
    fn emit(&mut self,name:&str,msg:&str){if name=="legendary.slots"{tell(name,msg)}else{log(&format!("41D {} {}",name,msg))}}
    fn entropy(&mut self)->u32{
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d|d.as_nanos() as u32).unwrap_or(95281)
    }
    fn paints(&mut self)->bool{true}
    fn paint(&mut self,scene:Scene){SCENE.with(|c|*c.borrow_mut()=Some(scene))}
    /// Nothing covers the machine: he looks at the real one. What he has to know stands in the corner, and the symbols that win
    /// are lit on the reels themselves.
    fn show(&mut self,_canvas:&Canvas,_view:View,opacity:f32){
        let now=self.now_ms();
        if now>=self.aspect.1{
            let a=unsafe{native(GET_ASPECT_RATIO,&[])}.map(|r|f32::from_bits(r[0] as u32)).filter(|a|a.is_finite()&&*a>0.5&&*a<5.0);
            self.aspect=(a.unwrap_or(16.0/9.0),now+1000);
        }
        let o=opacity.clamp(0.,1.)*crate::display::alpha();
        if o<=0.01{return}
        SCENE.with(|c|if let Some(sc)=c.borrow().as_ref(){
            if let Some(id)=self.at.as_deref(){meters(sc,id,o,self.aspect.0);light(sc,id,o,self.aspect.0)}
            lines(&screen::corner(sc),o,self.aspect.0);
            // the note and the ticket at the slots
            if let Some(id)=self.at.as_deref(){use crate::adapter::things::{paper,Paper};use screen::Overlay::*;
                paper(id,match &sc.overlay{CashIn{ticket,u,..}=>Some(Paper::In(*ticket,*u)),Printing{u,..}=>Some(Paper::Out(*u)),TicketOut{..}=>Some(Paper::Waits),_=>Option::None},now as u32)}
        })
    }
    fn sound(&mut self, cue: &str, at: Option<[f32; 3]>, range: f32, volume: f32, looped: bool) -> u32 {
        if !self.sound { return 0; }
        let path = self.wide(&format!("sounds\\{}.wav", cue.replace('/', "\\")));
        let volume = (volume * 0.85).clamp(0.0, 1.0);
        let id = unsafe { match at { Some(p) => audioPlayAt(path.as_ptr(), Vector3 { x: p[0], y: p[1], z: p[2], w: 0.0 }, range.max(0.5), volume, looped as i32), None => audioPlay(path.as_ptr(), volume, looped as i32) } };
        if id > 0 { if self.first(4) { log(&format!("LegendarySlots: first sound {} -> id {}", cue, id)); } id as u32 }
        else { if self.first(8) { log(&format!("LegendarySlots: a sound did not start: {} (ViceHook.log says why; later ones are not listed)", cue)); } 0 }
    }
    fn sound_stop(&mut self, id: u32) { unsafe { audioStop(id as i32); } }
    fn sound_volume(&mut self, id: u32, volume: f32) { unsafe { audioVolume(id as i32, (volume * 0.85).clamp(0.0, 1.0)); } }

}
fn start(h:&mut Vice)->Result<Box<Floor>,String>{
    let dir=h.dir.clone();
    let floor=crate::catalog::load(h,&dir)?;
    SENT.store(u64::MAX,SeqCst);
    log("41D 22 titles active at 211 cabinets. Session test cash only.");
    Ok(floor)
}
pub fn manage(funds:&mut economy::Session,ride:&mut Visit,p:Player,cast:&players::Players,
    available:bool,focus:&crate::focus::State,invitation:&mut Option<(crate::focus::At,String)>)->bool{
    if ride.changed(p.who) {
        if let Some(f)=ride.floor.as_mut(){f.shutdown(&mut Vice::new(funds,&mut ride.status))}
        ride.change(p);
    }
    if ride.failed {return false}
    // Preload once when the player is on the resort parcel and has a live character.
    if !ride.tried {
        if !(-22.0..128.0).contains(&p.p[0])||!(-38.0..46.0).contains(&p.p[1]){return false}
        ride.tried=true;
        match start(&mut Vice::new(funds,&mut ride.status)){
            Ok(f)=>ride.floor=Some(f),Err(e)=>{log(&format!("41D floor cannot open: {}",e));ride.failed=true;return false}
        }
    }
    let Some(f)=ride.floor.as_mut() else{return false};
    for (i,s) in f.stations.iter().enumerate(){f.occupied[i]=cast.busy(s.id.as_bytes())}
    let was=f.session.as_ref().map(|s|s.st);
    let offer=available.then(||crate::bank::candidate(&f.stations,p)).flatten();
    let target=was.or(offer);
    let live=target.is_some_and(|i|!f.occupied[i]&&available&&p.can_talk);
    let press=if !live{None}else if was.is_some(){focus.action}
        else{offer.filter(|i|focus.join(crate::focus::At::Feature(*i))&&crate::adapter::available(p,f.stations[*i].id.as_bytes())).map(|_|Key::A)};
    let mut h=Vice::new(funds,&mut ride.status);
    h.edge=press;
    let w=world(p.p);
    // Keep the original spatial sound listener, suppress the offer when a different game owns the approach.
    h.pos=if let Some(i)=was{
        (live&&(w[2]-f.stations[i].seat[2]).abs()<0.65&&crate::gap(w,f.stations[i].seat)<1.65*1.65).then_some(w)
    }else{Some(w)};
    f.block_offer=!(live&&offer.is_some());
    h.at=was.map(|i|f.stations[i].id.clone());
    if was.is_none(){crate::adapter::things::no_paper()}
    f.tick(&mut h);
    let look=h.aspect;LOOK.with(|c|c.set(look));
    if let Some(i)=offer.filter(|_|f.session.is_none()){
        let id=&f.stations[i].id;

        if f.occupied[i]{
            // one small line in the corner; until 31 Dec 2026 a green box stood across the screen here ("this green ui needs to go")
            told(&[crate::screen::Row::news().aside("Somebody is playing here")],1.,aspect());
        }else{
            *invitation=Some((crate::focus::At::Feature(i),match h.label.as_deref(){Some(l)=>l.to_string(),None=>format!("Play {}",crate::wording::plain(f.title_for(i)))}));
        }
    }
    target.is_some()||f.session.is_some()
}

pub fn receipt(paid:u64,change:u64){log(&format!("41D voucher paid {} cents once, {} retained on ticket",paid,change))}

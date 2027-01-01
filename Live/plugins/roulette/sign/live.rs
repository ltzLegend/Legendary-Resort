//! All calls occur on the current script turn. No worker, OS thread identity or TLS.
use super::{projection::{Face,quad,CAP},History,Point,XY,at,axis,paint,C,W,H};
use crate::sdk::{read,exists};
use core::cell::UnsafeCell;
const CAM:u64=0x13D4BE90ACAD1FDA;
const PROJECT:u64=0x3374F13934AF2850;
const CAST:u64=0xC22B06F181160A27;
const RESULT:u64=0xAEF704E212175383;
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{
    fn createTextureFromPixels(bgra:*const u32,w:i32,h:i32)->i32;
    fn setTexturePixels(id:i32,bgra:*const u32,w:i32,h:i32)->i32;
    fn drawImage(id:i32,x:f32,y:f32,w:f32,h:f32,opacity:f32);
    fn releaseTexture(id:i32);
}
fn xy(p:Point)->u64{p[0].to_bits() as u64|((p[1].to_bits() as u64)<<32)}
fn z(p:Point)->u64{p[2].to_bits() as u64}
fn project(p:Point)->Option<XY>{
    // One full native cell per float output, padded for hosts that store the whole cell.
    let mut uv=[f32::NAN.to_bits() as u64;2];
    let (u,v)=(uv.as_mut_ptr(),uv.as_mut_ptr().wrapping_add(1));
    if read::<u8>(PROJECT,&[xy(p),z(p),u as u64,v as u64])?==1{
        Some(uv.map(|bits|f32::from_bits(bits as u32)))
    }else{None}
}
fn distance2(a:Point,b:Point)->f32{
    let [x,y,z]=[a[0]-b[0],a[1]-b[1],a[2]-b[2]];x*x+y*y+z*z
}
#[derive(Clone,Copy)]
struct Sight{
    request:i32,from:Point,side:usize,time:u32,clear:u8,next:usize,
    checked:[u32;3],origins:[Point;3]
}
const CLEAR:Sight=Sight{request:0,from:[0.;3],side:2,time:0,clear:0,next:0,checked:[0;3],origins:[[0.;3];3]};
impl Sight{
    fn poll(&mut self,ms:u32){
        if self.request==0{return}
        let mut hit=2u64;
        let mut end=[0u64;4];
        let mut normal=[0u64;4];
        let mut entity=[0u64;4];
        let status=read::<i32>(RESULT,&[self.request as u64,&mut hit as *mut _ as u64,
            end.as_mut_ptr() as u64,normal.as_mut_ptr() as u64,entity.as_mut_ptr() as u64,0]);
        if status==Some(1)&&ms.wrapping_sub(self.time)<250{return}
        self.request=0;
        if status==Some(2)&&hit==0 && ms.wrapping_sub(self.time)<225{
            self.clear|=1<<self.next;
            self.checked[self.next]=self.time;
            self.origins[self.next]=self.from;
        }else{
            self.clear=0;
        }
        self.next=(self.next+1)%3;
    }
    fn cancel(&mut self,ms:u32){
        self.poll(ms);
        self.clear=0;self.side=2;
    }
    fn visible(&mut self,t:usize,side:usize,cam:Point,ms:u32)->bool{
        self.poll(ms);
        if self.side!=side{
            self.clear=0;
            if self.request!=0{return false}
            self.side=side;
        }
        // One asynchronous test at a time. Rotate through upper, middle and
        // lower thirds. Do not project a face through a wall or an occupied ray.
        for i in 0..3{
            if ms.wrapping_sub(self.checked[i])>225||distance2(cam,self.origins[i])>0.25{
                self.clear&=!(1<<i);
            }
        }
        if self.request==0{
            let end=at(t,side,0.,0.049,[0.,0.246,-0.246][self.next]);
            let id=read::<i32>(CAST,&[xy(cam),z(cam),xy(end),z(end),511,0,0,7]).unwrap_or(0);
            if id<=0{self.clear=0;return false}
            self.request=id;self.from=cam;self.time=ms;
        }
        self.clear==7
    }
}
struct Cache{
    tex:i32,ready:Option<bool>,shape:Option<Face>,board:Option<(History,bool)>,
    sight:Sight,pixels:[u32;W*H],output:[u32;CAP]
}
const NEW:Cache=Cache{tex:-1,ready:None,shape:None,board:None,
    sight:CLEAR,pixels:[0;W*H],output:[0;CAP]};
struct Screens(UnsafeCell<[Cache;3]>);
// Invoked only on ViceHook's serialized script callbacks, never across scriptWait.
unsafe impl Sync for Screens{}
static SCREENS:Screens=Screens(UnsafeCell::new([NEW,NEW,NEW]));
fn view(t:usize)->Option<(usize,Point,Face)>{
    let cam=read::<Point>(CAM,&[])?;
    let d=distance2(cam,C[t]);
    let facing=(cam[0]-C[t][0])*0.5-(cam[1]-C[t][1])*0.8660254;
    if !(0.22..=225.).contains(&d)||(cam[2]-C[t][2]).abs()>3.0||facing*facing<0.04*d{return None}
    let s=if facing*axis(t,0)>0.{0}else{1};
    let p=|x,y|project(at(t,s,x,0.026,y));
    let bounds=quad([p(-0.156,0.346)?,p(0.156,0.346)?,p(0.156,-0.346)?,p(-0.156,-0.346)?])?;
    Some((s,cam,bounds))
}
pub fn draw(t:usize,history:&History,open:bool,ms:u32,refresh:bool){
    let cache=unsafe{&mut (*SCREENS.0.get())[t]};
    if !*cache.ready.get_or_insert_with(||[CAM,PROJECT,CAST,RESULT].iter().all(|&n|exists(n))){return}
    let Some((side,cam,face))=view(t) else{cache.sight.cancel(ms);return};
    if !cache.sight.visible(t,side,cam,ms){return}
    // A later sign can reuse its current image after the refresh budget is spent.
    // Leave the physical winner visible if the result changed in the meantime.
    if !refresh {
        if cache.board==Some((*history,open))&&cache.tex>=0&&cache.shape.is_some_and(|s|face.same_shape(&s)){
            let [x,y,w,h]=face.rect;
            unsafe{drawImage(cache.tex,x,y,w,h,1.)}
        }
        return
    }
    if cache.board!=Some((*history,open)){
        paint(t,history,open,&mut cache.pixels);
        cache.board=Some((*history,open));cache.shape=None;
    }
    if !cache.shape.is_some_and(|s|face.same_shape(&s)){
        face.render(&cache.pixels,&mut cache.output);
        let data=cache.output.as_ptr();
        let [w,h]=face.size.map(|x|x as i32);
        if cache.tex<0{
            cache.tex=unsafe{createTextureFromPixels(data,w,h)};
            if cache.tex<0{return}
        }else if unsafe{setTexturePixels(cache.tex,data,w,h)}==0{return}
        cache.shape=Some(face);
    }
    let [x,y,w,h]=face.rect;
    unsafe{drawImage(cache.tex,x,y,w,h,1.)};
}
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{
    fn drawTextFont(s:*const core::ffi::c_char,x:f32,y:f32,size:f32,rgba:u32,align:i32,font:i32);
    fn drawPoly(p:*const f32,n:i32,rgba:u32);
    fn drawLine(a:f32,b:f32,c:f32,d:f32,w:f32,rgba:u32);
}
struct Screen;
impl super::board::Pen for Screen{
    fn text(&mut self,s:&[u8],x:f32,y:f32,size:f32,c:u32,font:i32){
        let mut b=[0u8;32];if s.len()>=32{return}let mut i=0;while i<s.len(){b[i]=s[i];i+=1}
        unsafe{drawTextFont(b.as_ptr().cast(),x,y,size,c,1,font)}
    }
    fn poly(&mut self,p:&[f32],c:u32){unsafe{drawPoly(p.as_ptr(),(p.len()/2) as i32,c)}}
    fn line(&mut self,a:[f32;2],b:[f32;2],w:f32,c:u32){unsafe{drawLine(a[0],a[1],b[0],b[1],w,c)}}
}
struct Seat{weight:f32,at:u32,last:(usize,u8,u8),hit:u32,aspect:f32,look:u32}
struct Kept(UnsafeCell<[Seat;3]>);
unsafe impl Sync for Kept{}
static SEAT:Kept=Kept(UnsafeCell::new([const{Seat{weight:0.,at:0,last:(99,0,0),hit:0,aspect:0.,look:0}};3]));
const ASPECT:u64=0xF9F0FE6C20641BA6;
/// The board at the edge of the picture while a guest sits at this table; it comes and goes softly.
pub fn seated(t:usize,history:&History,open:bool,here:bool,ms:u32){
    let s=unsafe{&mut (*SEAT.0.get())[t]};
    let dt=ms.wrapping_sub(s.at).min(100) as f32;s.at=ms;
    s.weight=if here{(s.weight+dt/700.).min(1.)}else{(s.weight-dt/260.).max(0.)};
    if s.weight<=0.{s.last.0=99;return}
    let now=(history.len,history.nums[0],history.nums[1]);
    if s.last!=now{s.hit=if s.last.0==99{ms.wrapping_sub(60_000)}else{ms};s.last=now}
    if s.aspect==0.||ms.wrapping_sub(s.look)>1500{s.look=ms;s.aspect=read::<f32>(ASPECT,&[]).filter(|a|a.is_finite()&&*a>0.5&&*a<5.).unwrap_or(1.7777778)}
    // he sees his chair and the table first
    let k=((s.weight-0.35)/0.65).max(0.);
    super::board::board(&mut Screen,history,open,ms.wrapping_sub(s.hit),k*k*(3.-2.*k),s.aspect);
}
pub fn hide(t:usize){
    let cache=unsafe{&mut (*SCREENS.0.get())[t]};
    let ms=cache.sight.time;
    cache.sight.cancel(ms);
}
pub fn unload(){
    for t in 0..3{
        hide(t);
        let c=unsafe{&mut (*SCREENS.0.get())[t]};
        c.sight=CLEAR;c.shape=None;c.board=None;
        if c.tex>=0{
            // ViceHook keeps texture IDs valid after release. Clear our backing
            // before releasing the decoded picture, then retain no local handle.
            unsafe{setTexturePixels(c.tex,&0u32,1,1);releaseTexture(c.tex)}
            c.tex=-1;
        }
    }
}

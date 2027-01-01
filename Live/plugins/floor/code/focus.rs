//! One in-game prompt. Claim navigation only for an accepted offer, through button release.
use crate::{Id,host::Key};
#[cfg(not(test))]
use std::ffi::{CString,c_void,c_char};
#[derive(Debug,Clone,Copy,Eq,PartialEq)]
pub enum At { Floor(usize,Option<usize>), Bar(usize,Id), Feature(usize), /** the easel in the penthouse, and which of its offers */ Home(u8) }
#[derive(Default)]
pub struct Press {
    neutral:bool, quiet:bool, stick:i8,
}
pub type Pad=(u16,u8,u8);
fn released(v:Pad)->bool{matches!(v,(0,0..=30,0..=30))}
impl Press {
    pub fn read(&mut self,good:bool, pad:Option<Pad>, k:u32, axes:[i16;2])->Option<Key>{
        if !good{*self=Self::default();return None}
        let ready=self.neutral;
        let key_ready=self.quiet;
        let [x,y]=axes.map(|a|a as i32);
        let axis=if x.abs().max(y.abs())<9000{0}
            else if x.abs().max(y.abs())<22500 || x.abs().min(y.abs())>15000{5}
            else if x.abs()>y.abs(){if x<0{3}else{4}}else if y>0{1}else{2};
        let stick=self.stick;
        self.stick=if axis==5{stick}else{axis};
        self.neutral=pad.is_some_and(released)&&axis==0&&k==0;
        self.quiet=k==0 && pad.is_none_or(released) && axis==0;
        if k!=0 {
            if !key_ready || pad.is_some_and(|s|!released(s)) || axis!=0{return None}
            return match k{
                0x0d|0x20=>Some(Key::A),0x08=>Some(Key::B),
                0x27|0xDD=>Some(Key::Right),0x25|0xDB=>Some(Key::Left),
                0x26=>Some(Key::Up),0x28=>Some(Key::Down),
                0x54|0x59=>Some(Key::Y),0x58=>Some(Key::X),0x21=>Some(Key::R),0x22=>Some(Key::L),0x49=>Some(Key::Info),
                v if v==crate::Cmd::Talk as u32=>Some(Key::A),
                v if v==crate::Cmd::Next as u32=>Some(Key::Left),_=>None
            }
        }
        if !ready||stick!=0{return None}
        let (buttons,0..=30,0..=30)=pad? else{return None};
        if buttons==0 {
            return match axis{1=>Some(Key::Up),2=>Some(Key::Down),3=>Some(Key::Left),4=>Some(Key::Right),_=>None}
        }
        if axis!=0{return None}
        match buttons{0x1000=>Some(Key::A),0x2000=>Some(Key::B),0x4000=>Some(Key::X),0x8000=>Some(Key::Y),0x100=>Some(Key::L),0x200=>Some(Key::R),1=>Some(Key::Up),2=>Some(Key::Down),4=>Some(Key::Left),8=>Some(Key::Right),_=>None}
    }
}
#[derive(Default)]
pub struct State {
    prompt:Option<(At,i32)>, owner:i32, pending:Option<At>, pub action:Option<Key>, actor:Id,
    press:Press, clean:u8, ending:Option<u32>, pub muted:bool,
}
pub trait Ui{
    fn show(&mut self,title:&str)->i32;
    fn accepted(&mut self,id:i32)->bool;
    fn hide(&mut self,id:i32);
    fn acquire(&mut self)->i32;
    fn top(&self)->i32;
    fn release(&mut self,id:i32);
}
impl State{
    fn hide(&mut self,u:&mut impl Ui){
        if let Some((_,i))=self.prompt.take(){u.hide(i)}
    }
    pub fn stop(&mut self,u:&mut impl Ui){
        self.hide(u);
        if self.owner>0{u.release(self.owner)}
        *self=Self::default();
    }
    pub fn begin(&mut self,u:&mut impl Ui,who:Id,valid:bool,busy:bool,pad:Option<Pad>,k:u32,xy:[i16;2]){
        if self.actor!=who{self.stop(u);self.actor=who}
        self.pending=None;
        self.action=None;
        self.muted=false;
        if !valid{self.press=Press::default();self.hide(u);self.muted=true;return}
        let top=u.top();
        if top!=0 && top!=self.owner{
            self.hide(u);self.press=Press::default();self.muted=true;return
        }
        if busy {
            self.ending=None;
            if self.owner==0{self.owner=u.acquire();self.press=Press::default()}
            if self.owner>0 && u.top()==self.owner {
                self.action=self.press.read(true,pad,k,xy)
            }else{self.muted=true}
        }else if self.owner==0{
            if let Some((where_,handle))=self.prompt{
                if u.accepted(handle){
                    self.hide(u);self.owner=u.acquire();
                    self.press=Press::default();self.clean=0;
                    if self.owner>0 && u.top()==self.owner{self.pending=Some(where_)}
                }
            }
        }else{self.muted=true}
    }
    pub(crate) fn joining(&self)->bool{self.pending.is_some()}
    pub fn join(&self,where_:At)->bool{self.pending==Some(where_)}
    pub fn finish(&mut self,u:&mut impl Ui,now:u32,busy:bool,pad:Option<Pad>,offer:Option<(At,String)>){
        if busy{self.hide(u);self.ending=None;self.clean=0;return}
        if self.owner>0{
            let age=now.wrapping_sub(*self.ending.get_or_insert(now));
            self.clean=if pad.is_none_or(released){self.clean.saturating_add(1)}else{0};
            if self.clean>=2||age>=1250{self.stop(u)}
            return
        }
        if self.muted||u.top()!=0{self.hide(u);return}
        if self.prompt.map(|p|p.0)==offer.as_ref().map(|p|p.0){return}
        self.hide(u);
        if let Some((where_,title))=offer{
            let id=u.show(&title);
            if id>0{self.prompt=Some((where_,id))}
        }
    }
}
#[cfg(not(test))] use crate::ask::{hudPrompt, hudPromptPressed, hudPromptDelete};
#[cfg(not(test))]
#[link(name="ViceHook",kind="raw-dylib")]
extern "C"{
    fn inputOwnerPush(module:*mut c_void,name:*const c_char,mask:u32)->i32;
    fn inputOwnerPop(id:i32)->i32;
    fn inputOwnerTop(name:*mut c_char,cap:i32)->i32;
 
    fn blockGameInput(mask:u32);
}
#[cfg(not(test))]
pub struct Native(pub *mut c_void);
/// The one prompt that is on the screen: taken away when the plugin goes, or it would stand there for ever.
#[cfg(not(test))]
static SHOWN:std::sync::atomic::AtomicI32=std::sync::atomic::AtomicI32::new(0);
#[cfg(not(test))]
pub fn tidy(){let i=SHOWN.swap(0,std::sync::atomic::Ordering::SeqCst);if i>0{unsafe{hudPromptDelete(i)}}}
#[cfg(not(test))]
pub fn capture(){unsafe{blockGameInput(1|2)}}
#[cfg(not(test))]
impl Ui for Native {
    fn show(&mut self,s:&str)->i32{
        let Ok(t)=CString::new(s) else{return 0};
        let i=unsafe{hudPrompt(t.as_ptr())};SHOWN.store(i,std::sync::atomic::Ordering::SeqCst);i
    }
    fn accepted(&mut self,id:i32)->bool{let his=unsafe{hudPromptPressed(id)}!=0;his||crate::adapter::ordered(Some(Key::A)).is_some()}
    fn hide(&mut self,id:i32){let _=SHOWN.compare_exchange(id,0,std::sync::atomic::Ordering::SeqCst,std::sync::atomic::Ordering::SeqCst);unsafe{hudPromptDelete(id)}}
    fn acquire(&mut self)->i32{unsafe{inputOwnerPush(self.0,c"Legendary Casino".as_ptr(),1|2|8)}}
    fn release(&mut self,id:i32){unsafe{inputOwnerPop(id);}}
    fn top(&self)->i32{let mut buf=[0i8;104];unsafe{inputOwnerTop(buf.as_mut_ptr(),104)}}
}

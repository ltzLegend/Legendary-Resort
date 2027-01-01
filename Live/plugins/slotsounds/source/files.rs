//! Worker-side file access. Map each distinct immutable PCM source once for
//! the whole session. Changing a mix level never reopens a WAV.
use core::{ffi::c_void,ptr::{null_mut,null},slice};
use super::config::{N,BED};
pub type Handle=*mut c_void;
#[link(name="kernel32")]
extern "system"{
    fn GetModuleFileNameW(module:Handle,ptr:*mut u16,capacity:u32)->u32;
    fn CreateFileW(path:*const u16,access:u32,share:u32,sa:Handle,mode:u32,attr:u32,template:Handle)->Handle;
    fn GetFileSizeEx(file:Handle,size:*mut i64)->i32;
    fn CreateFileMappingW(file:Handle,sa:Handle,mode:u32,hi:u32,lo:u32,name:*const u16)->Handle;
    fn MapViewOfFile(map:Handle,access:u32,hi:u32,lo:u32,bytes:usize)->*mut u8;
    fn UnmapViewOfFile(p:*const u8)->i32;
    fn ReadFile(file:Handle,dst:*mut u8,size:u32,got:*mut u32,overlapped:Handle)->i32;
    fn CloseHandle(h:Handle)->i32;
}
struct File(Handle);
impl Drop for File{fn drop(&mut self){unsafe{CloseHandle(self.0);}}}
impl File{
    fn open(path:&[u16])->Option<Self>{
        if path.last()!=Some(&0){return None}
        let h=unsafe{CreateFileW(path.as_ptr(),0x8000_0000,1|4,null_mut(),3,0x80,null_mut())};
        (h as isize != -1).then(||Self(h))
    }
    fn size(&self)->Option<usize>{
        let mut n=0;
        (unsafe{GetFileSizeEx(self.0,&mut n)}!=0 && n>0).then_some(n as usize)
    }
}
pub const PATH_LEN:usize=1024;
pub fn directory(m:Handle,p:&mut [u16])->Option<&[u16]>{
    let n=unsafe{GetModuleFileNameW(m,p.as_mut_ptr(),p.len() as u32)} as usize;
    if n==0 || n>=p.len(){return None}
    let i=p[..n].iter().rposition(|&c|c==92||c==47)?;
    Some(&p[..=i])
}
pub fn join(base:&[u16],folder:&str,name:&str,ext:&str,p:&mut [u16])->Option<usize>{
    let prefix=if folder.as_bytes().get(1)==Some(&b':'){&[][..]}else{base};
    p.get_mut(..prefix.len())?.copy_from_slice(prefix);
    let mut used=prefix.len();
    let sep=if !folder.is_empty() && !folder.ends_with(['\\','/']){"\\"}else{""};
    for s in [folder,sep,name,ext]{
        for mut c in s.encode_utf16(){
            if c==0{return None}
            if c==47{c=92}
            *p.get_mut(used)?=c;used+=1;
        }
    }
    *p.get_mut(used)?=0;
    Some(used+1)
}
pub fn read_settings(base:&[u16],dst:&mut [u8])->Option<usize>{
    let mut path=[0;PATH_LEN];
    let n=join(base,"","LegendaryFloor76",".txt",&mut path)?;
    let f=File::open(&path[..n])?;
    let size=f.size()?;
    if size>dst.len(){return None}
    let mut got=0;
    let ok=unsafe{ReadFile(f.0,dst.as_mut_ptr(),size as u32,&mut got,null_mut())};
    (ok!=0 && got as usize==size).then_some(size)
}

pub struct Mapping{raw:*mut u8,len:usize}
impl Mapping{
    pub const EMPTY:Self=Self{raw:null_mut(),len:0};
    pub fn wave(base:&[u16],k:usize)->Option<Self>{
        if k>=N{return None}
        let digits=[b'0'+((k+1)/10) as u8,b'0'+((k+1)%10) as u8];
        let name=if k==BED{"floor"}else{core::str::from_utf8(&digits).ok()?};
        let folder="sounds\\slots";
        let mut path=[0;PATH_LEN];
        let n=join(base,folder,name,".wav",&mut path)?;
        let f=File::open(&path[..n])?;
        let len=f.size()?;
        if !(44..=if k==BED{128*1024*1024}else{8*1024*1024}).contains(&len){return None}
        unsafe{
            let h=CreateFileMappingW(f.0,null_mut(),2,0,0,null());
            if h.is_null(){return None}
            let map=File(h);
            let raw=MapViewOfFile(map.0,4,0,0,0);
            (!raw.is_null()).then(||Self{raw,len})
        }
    }
    pub fn bytes(&self)->&[u8]{
        if self.raw.is_null(){return &[]}
        unsafe{slice::from_raw_parts(self.raw,self.len)}
    }
}
impl Drop for Mapping{
    fn drop(&mut self){if !self.raw.is_null(){unsafe{UnmapViewOfFile(self.raw);}}}
}
pub struct Pcm<'a>{pub channels:u16,pub rate:u32,pub bytes:&'a [u8]}
pub fn pcm(b:&[u8])->Option<Pcm<'_>>{
    let u16at=|i:usize|->Option<u16>{Some(u16::from_le_bytes(b.get(i..i+2)?.try_into().ok()?))};
    let u32at=|i:usize|->Option<u32>{Some(u32::from_le_bytes(b.get(i..i+4)?.try_into().ok()?))};
    if b.get(..4)?!=b"RIFF" || b.get(8..12)?!=b"WAVE" || u32at(4)? as usize+8!=b.len(){return None}
    let (mut format,mut data,mut at)=(None,None,12);
    while at<b.len(){
        let id=b.get(at..at+4)?;
        let n=u32at(at+4)? as usize;
        at+=8;
        let raw=b.get(at..at+n)?;
        match id{
            b"fmt "=>{
                if format.is_some() || n<16 || u16at(at)?!=1 || u16at(at+14)?!=16{return None}
                let ch=u16at(at+2)?;
                let hz=u32at(at+4)?;
                if !matches!(ch,1|2) || !(8000..=96000).contains(&hz) || u16at(at+12)?!=2*ch || u32at(at+8)?!=hz*2*ch as u32{return None}
                format=Some((ch,hz))
            },
            b"data"=>{if data.is_some(){return None};data=Some(raw)},
            _=>()
        }
        at+=n+(n&1);
    }
    let (channels,rate)=format?;
    let bytes=data?;
    if bytes.is_empty() || bytes.len()%(channels as usize*2)!=0 || at!=b.len(){return None}
    Some(Pcm{channels,rate,bytes})
}


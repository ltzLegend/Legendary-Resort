//! Isolated Windows ABI fixture for the supplied ASI only. No external process or game.
//! Create this fixture in a disposable test directory, never ship the generated DLL.
#![allow(non_snake_case,static_mut_refs)]
use std::ffi::{c_void,c_char,CStr};
type P=*mut c_void;
type Fiber=extern "C" fn();
type Handler=extern "C" fn(*const c_char,*const c_char,P);
#[link(name="kernel32")]extern "system"{
    fn ConvertThreadToFiber(context:P)->P;
    fn CreateFiber(stack:usize,f:extern "system" fn(P),ctx:P)->P;
    fn SwitchToFiber(f:P);
    fn DeleteFiber(f:P);
    fn ConvertFiberToThread()->i32;
}
#[repr(C)]#[derive(Copy,Clone,Debug)]
pub struct Vec4(f32,f32,f32,f32);
static mut CALLBACK:Option<Handler>=None;
static mut SCRIPTS:[Option<Fiber>;3]=[None;3];
static mut UNSUB:Option<Fiber>=None;
static mut FIBERS:[P;3]=[std::ptr::null_mut();3];
static mut ROOT:P=std::ptr::null_mut();
static mut TIMER:u32=0;
static mut FRAME:u32=0;
static mut WHERE:Vec4=Vec4(0.,0.,0.,0.);
static mut CALL:u64=0;
static mut ARGS:[u64;12]=[0;12];
static mut ARGC:usize=0;
static mut RET:[u64;4]=[0;4];
static mut COUNT:u32=0;
#[no_mangle]pub unsafe extern "C" fn scriptRegister(_:P,f:Fiber){SCRIPTS[COUNT as usize]=Some(f);COUNT+=1}
#[no_mangle]pub unsafe extern "C" fn scriptRegisterAdditionalThread(m:P,f:Fiber){scriptRegister(m,f)}
#[no_mangle]pub unsafe extern "C" fn scriptUnregister(_:P){}
#[no_mangle]pub unsafe extern "C" fn unloadHandlerRegister(_:P,f:Fiber){UNSUB=Some(f)}
#[no_mangle]pub unsafe extern "C" fn scriptWait(_:u32){SwitchToFiber(ROOT)}
#[no_mangle]pub unsafe extern "C" fn getGameVersion()->u32{1794606036}
#[no_mangle]pub unsafe extern "C" fn getHookVersion()->u32{0x001700}
#[no_mangle]pub unsafe extern "C" fn logLine(p:*const c_char){println!("SDK {}",CStr::from_ptr(p).to_string_lossy())}
#[no_mangle]pub unsafe extern "C" fn eventSubscribe(_:P,name:*const c_char,f:Handler,_:P)->i32{
    assert_eq!(CStr::from_ptr(name).to_bytes(),b"legendary.slots");CALLBACK=Some(f);37
}
#[no_mangle]pub unsafe extern "C" fn eventUnsubscribe(id:i32)->i32{assert_eq!(id,37);CALLBACK=None;1}
#[no_mangle]pub unsafe extern "C" fn eventEmit(name:*const c_char,j:*const c_char)->i32{
    assert_eq!(CStr::from_ptr(name).to_bytes(),b"legendary.slots");
    if let Some(f)=CALLBACK{f(name,j,std::ptr::null_mut());1}else{0}
}
#[no_mangle]pub unsafe extern "C" fn nativeExists(_:u64)->i32{1}
#[no_mangle]pub unsafe extern "C" fn nativeInit(k:u64){CALL=k;ARGC=0;RET=[0;4];}
#[no_mangle]pub unsafe extern "C" fn nativePush64(v:u64){ARGS[ARGC]=v;ARGC+=1}
fn bits(a:u64,b:u64)->Vec4{Vec4(f32::from_bits(a as u32),f32::from_bits((a>>32)as u32),f32::from_bits(b as u32),0.)}
#[no_mangle]pub unsafe extern "C" fn nativeCall()->*const u64{
    let a=ARGS;
    let index=a[0] as usize;

    match CALL{
        0x6471F11FF69D8A77=>RET=[1024,500,0,0],
        0x73934974EDACB3CB|0xD1F0E9882BD42914=>RET[0]=(index==1024) as u64,
        0x582C0998B0981713=>RET[0]=TIMER as u64,
        0x6C660BB25792A0F9=>{assert_eq!(index,1024);RET.as_mut_ptr().cast::<Vec4>().write(WHERE)},
        0x20D007B80AB8D37F=>RET[0]=FADED as u64,
        0x13D4BE90ACAD1FDA=>{RET.as_mut_ptr().cast::<Vec4>().write(EYE);}
        0x3374F13934AF2850=>{
            let q=bits(a[0],a[1]);
            assert_eq!(ARGC,4);
            let dot=|b:Vec4|(q.0-EYE.0)*b.0+(q.1-EYE.1)*b.1+(q.2-EYE.2)*b.2;
            let z=dot(LOOK);
            let x=0.5+dot(RIGHT)/z;
            let y=0.5+dot(DOWN)/z;
            if z>0.01&&(0.0..=1.0).contains(&x)&&(0.0..=1.0).contains(&y){
                *(a[2] as *mut f32)=x;
                *(a[3] as *mut f32)=y;
                RET[0]=1;
            }
        }
        0xC22B06F181160A27=>{
            assert_eq!(ARGC,8);
            CASTS+=1;assert!(CASTS<=12);
            let pos=RAYS.iter().position(|v|*v==0).expect("too many pending casts");
            RAYS[pos]=FRAME;RET[0]=(pos+1) as u64;
        }
        0xAEF704E212175383=>{
            let r=&mut RAYS[index-1];
            assert!(*r>0&&*r<FRAME);
            if FRAME-*r<=DELAY{RET[0]=1;}else{
                *(a[1] as *mut i32)=OCCLUDED;RET[0]=2;*r=0;
            }
        }
        _=>panic!("unexpected native {CALL:016x}"),
    }
    RET.as_ptr()
}
static mut RAYS:[u32;128]=[0;128];
static mut DELAY:u32=0;
static mut CASTS:usize=0;
static mut OCCLUDED:i32=0;
static mut FADED:i32=0;
static mut TEX:bool=false;
static mut RELEASED:bool=false;
static mut EYE:Vec4=Vec4(0.,0.,0.,0.);
static mut LOOK:Vec4=Vec4(0.,0.,0.,0.);
static mut RIGHT:Vec4=Vec4(0.,0.,0.,0.);
static mut DOWN:Vec4=Vec4(0.,0.,0.,0.);
#[repr(C)]#[derive(Copy,Clone)]
pub struct Op{kind:u32,xy:[f32;4],width:f32,rgba:u32}
static mut CMDS:[Op;1024]=[Op{kind:0,xy:[0.;4],width:0.,rgba:0};1024];
static mut LEN:usize=0;
static mut KERNEL:[u32;28*28]=[0;28*28];
#[no_mangle]pub unsafe extern "C" fn kernel()->*const u32{KERNEL.as_ptr()}
#[no_mangle]pub unsafe extern "C" fn commands()->*const Op{CMDS.as_ptr()}
#[no_mangle]pub unsafe extern "C" fn casts()->usize{CASTS}
#[no_mangle]pub unsafe extern "C" fn camera(v:*const Vec4){
    EYE=*v;LOOK=*v.add(1);RIGHT=*v.add(2);DOWN=*v.add(3);
}
#[no_mangle]pub unsafe extern "C" fn conditions(wall:i32,faded:i32,delay:u32){OCCLUDED=wall;FADED=faded;DELAY=delay}
#[no_mangle]pub unsafe extern "C" fn createTextureFromPixels(p:*const u32,w:i32,h:i32)->i32{
    assert_eq!((w,h),(28,28));assert!(!TEX);
    std::ptr::copy_nonoverlapping(p,KERNEL.as_mut_ptr(),KERNEL.len());
    TEX=true;0
}
#[no_mangle]pub unsafe extern "C" fn setTexturePixels(id:i32,p:*const u32,w:i32,h:i32)->i32{
    assert!(TEX&&id==0&&w==1&&h==1&&*p==0);
    1
}
#[no_mangle]pub unsafe extern "C" fn releaseTexture(id:i32){assert!(TEX&&id==0);TEX=false;RELEASED=true}
#[no_mangle]pub unsafe extern "C" fn drawImageAdd(id:i32,x:f32,y:f32,w:f32,h:f32,tint:u32){
    assert!(TEX&&id==0&&x.is_finite()&&y.is_finite()&&w>0.&&h>0.);
    CMDS[LEN]=Op{kind:1,xy:[x,y,w,h],width:0.,rgba:tint};LEN+=1;
}
#[no_mangle]pub unsafe extern "C" fn drawLine(x:f32,y:f32,u:f32,v:f32,width:f32,rgba:u32){
    let xy=[x,y,u,v];
    assert!(xy.iter().all(|n|n.is_finite())&&width>0.);
    assert!(LEN==0||CMDS[LEN-1].kind==0);
    CMDS[LEN]=Op{kind:0,xy,width,rgba};LEN+=1;
}
extern "system" fn enter(_:P){unsafe{SCRIPTS[0].unwrap()()}}
#[no_mangle]pub unsafe extern "C" fn start(){
    assert_eq!(COUNT,1);
    ROOT=ConvertThreadToFiber(std::ptr::null_mut());assert!(!ROOT.is_null());
    FIBERS[0]=CreateFiber(1<<20,enter,std::ptr::null_mut());assert!(!FIBERS[0].is_null());
}
#[no_mangle]pub unsafe extern "C" fn tick(ms:u32,p:*const Vec4)->usize{
    FRAME+=1;LEN=0;CASTS=0;TIMER=ms;WHERE=*p;
    SwitchToFiber(FIBERS[0]);
    LEN
}
#[no_mangle]pub unsafe extern "C" fn finish()->i32{
    UNSUB.unwrap()();
    assert!(CALLBACK.is_none()&&!TEX&&RELEASED);
    DeleteFiber(FIBERS[0]);assert_ne!(ConvertFiberToThread(),0);
    1
}


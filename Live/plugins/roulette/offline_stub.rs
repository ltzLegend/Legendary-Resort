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
#[repr(C)]#[derive(Copy,Clone,Debug)]
pub struct Obj{key:u64,serial:u64,pos:Vec4,rot:Vec4,show:u32,flags:u32}
const ZERO:Obj=unsafe{std::mem::zeroed()};
static mut WORLD:[Obj;80]=[ZERO;80];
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
static mut SERIAL:u64=0;
static mut CREATED:u32=0;
static mut REFS:i32=0;
static mut COUNT:u32=0;
static mut PENDING:i32=0;
#[no_mangle]pub unsafe extern "C" fn scriptRegister(_:P,f:Fiber){SCRIPTS[COUNT as usize]=Some(f);COUNT+=1}
#[no_mangle]pub unsafe extern "C" fn scriptRegisterAdditionalThread(m:P,f:Fiber){scriptRegister(m,f)}
#[no_mangle]pub unsafe extern "C" fn scriptUnregister(_:P){}
#[no_mangle]pub unsafe extern "C" fn unloadHandlerRegister(_:P,f:Fiber){UNSUB=Some(f)}
#[no_mangle]pub unsafe extern "C" fn scriptWait(_:u32){SwitchToFiber(ROOT)}
#[no_mangle]pub unsafe extern "C" fn getGameVersion()->u32{1794606036}
#[no_mangle]pub unsafe extern "C" fn getHookVersion()->u32{0x001700}
#[no_mangle]pub unsafe extern "C" fn logLine(p:*const c_char){println!("SDK {}",CStr::from_ptr(p).to_string_lossy())}
#[no_mangle]pub unsafe extern "C" fn eventSubscribe(_:P,name:*const c_char,f:Handler,_:P)->i32{
    assert_eq!(CStr::from_ptr(name).to_bytes(),b"legendary.roulette");CALLBACK=Some(f);37
}
#[no_mangle]pub unsafe extern "C" fn eventUnsubscribe(id:i32)->i32{assert_eq!(id,37);CALLBACK=None;1}
#[no_mangle]pub unsafe extern "C" fn eventEmit(name:*const c_char,j:*const c_char)->i32{
    assert_eq!(CStr::from_ptr(name).to_bytes(),b"legendary.roulette");
    if let Some(f)=CALLBACK{f(name,j,std::ptr::null_mut());1}else{0}
}
#[no_mangle]pub unsafe extern "C" fn nativeExists(_:u64)->i32{1}
#[no_mangle]pub unsafe extern "C" fn nativeInit(k:u64){CALL=k;ARGC=0;RET=[0;4];}
#[no_mangle]pub unsafe extern "C" fn nativePush64(v:u64){ARGS[ARGC]=v;ARGC+=1}
fn bits(a:u64,b:u64)->Vec4{Vec4(f32::from_bits(a as u32),f32::from_bits((a>>32)as u32),f32::from_bits(b as u32),0.)}
#[no_mangle]pub unsafe extern "C" fn nativeCall()->*const u64{
    let a=ARGS;
    let index=a[0] as usize;
    let active=index<80&&WORLD[index].serial==a[1]&&a[1]!=0;
    match CALL{
        0x6471F11FF69D8A77=>RET=[1024,500,0,0],
        0x73934974EDACB3CB=>RET[0]=(index==1024) as u64,
        0x582C0998B0981713=>RET[0]=TIMER as u64,
        0x030EFF3E882056A7=>RET[0]=FRAME as u64,
        0x6C660BB25792A0F9=>{assert_eq!(index,1024);RET.as_mut_ptr().cast::<Vec4>().write(WHERE)},
        0xD1F0E9882BD42914=>RET[0]=(active||index==1024) as u64,
        0x5C8A0210F5D85AB9=>RET[0]=active as u64,
        0x6DEF2C9A2589560C=>{assert!(active);RET[0]=WORLD[index].key},
        0x37B27ED0E86B4B03=>{assert!(active);WORLD[index].show=a[2] as u32},
        0xF6BAC47309907DF6=>{assert!(active&&a[2..5]==[0;3]);WORLD[index].flags|=1},
        0x294E68AB82610485=>{assert!(active&&a[2]==1);WORLD[index].flags|=2},
        0x53E25C7ADC65CCAE=>{assert!(active&&ARGC==8);WORLD[index].pos=bits(a[2],a[3]);WORLD[index].flags|=4},
        0x0121BBE16337CEB2=>{assert!(active&&ARGC==6&&a[4]==2);WORLD[index].rot=bits(a[2],a[3]);WORLD[index].flags|=8},
        0x78DD3D9C6CE6EBD9=>{
            let [n,serial]=*(a[0] as *const [u64;2]);
            assert_eq!(WORLD[n as usize].serial,serial);WORLD[n as usize]=ZERO;
        }
        0xF848F103C6D37271|0x622A2E49ED7C4747=>{assert!(a[0]>0xffffffff);RET[0]=1},
        0x9DB903CF05D701C5=>REFS+=1,
        0xD742B065B5269106=>{REFS-=1;assert!(REFS>=0)}
        0x13D4BE90ACAD1FDA=>{RET.as_mut_ptr().cast::<Vec4>().write(Vec4(-39.55,3089.5,8.95,0.));}
        0x3374F13934AF2850=>{
            let q=bits(a[0],a[1]);
            assert!(ARGC>=4);
            // Pinhole test camera at the sign of 07 looking along the face normal.
            let d=-(q.0+39.55)*0.5+(q.1-3089.5)*0.8660254+SKEW*((q.0+39.55)*0.8660254+(q.1-3089.5)*0.5);
            if d>0.01{
                *(a[2] as *mut f32)=0.5+((q.0+39.55)*0.8660254+(q.1-3089.5)*0.5)*0.64/d;
                *(a[3] as *mut f32)=0.5-(q.2-8.89)*1.14/d;
                RET[0]=1;
            }
        }
        0xC22B06F181160A27=>RET[0]=1234,
        0xAEF704E212175383=>{
            assert_eq!(a[0],1234);
            *(a[1] as *mut i32)=OCCLUDED;
            RET[0]=2;
        }
        _=>panic!("unexpected native {CALL:016x}"),
    }
    RET.as_ptr()
}
#[no_mangle]pub unsafe extern "C" fn scriptSpawnCount(kind:i32,c:*mut i32,l:*mut i32)->i32{
    assert_eq!(kind,2);*c=WORLD.iter().filter(|v|v.key!=0).count() as i32;*l=0;1
}
#[no_mangle]pub unsafe extern "C" fn spawnObject(key:u64,pos:Vec4,out:*mut [u64;2])->i32{
    let i=WORLD.iter().position(|v|v.key==0).expect("81st object");
    SERIAL+=1;CREATED+=1;assert!(CREATED<=4);
    assert!(pos.2<0.);
    // The mock may publish a visible object before returning to the worker.
    WORLD[i]=Obj{key,serial:SERIAL,pos,show:1,..ZERO};
    *out=[i as u64,SERIAL];
    PENDING+=1;scriptWait(0);scriptWait(0);PENDING-=1;
    1
}
extern "system" fn enter(ctx:P){unsafe{SCRIPTS[ctx as usize].unwrap()()}}
#[no_mangle]pub unsafe extern "C" fn start(){
    assert_eq!(COUNT,3);
    ROOT=ConvertThreadToFiber(std::ptr::null_mut());assert!(!ROOT.is_null());
    for i in 0..3{FIBERS[i]=CreateFiber(1<<20,enter,i as P);assert!(!FIBERS[i].is_null());}
}
#[no_mangle]pub unsafe extern "C" fn tick(ms:u32,p:Vec4,snapshot:*mut Obj)->u32{
    FRAME+=1;CREATED=0;TIMER=ms;WHERE=p;
    for f in FIBERS{SwitchToFiber(f)}
    for i in WORLD.iter(){if i.show!=0&&i.pos.2>=0.{assert_eq!(i.flags,15)}}
    std::ptr::copy_nonoverlapping(WORLD.as_ptr(),snapshot,80);
    CREATED
}
#[no_mangle]pub unsafe extern "C" fn finish()->i32{
    UNSUB.unwrap()();
    assert!(CALLBACK.is_none()&&REFS==0&&WORLD.iter().all(|v|v.key==0));
    assert!(TEX.iter().all(|x| !*x));
    for f in FIBERS{DeleteFiber(f)}
    assert_ne!(ConvertFiberToThread(),0);
    PENDING
}
static mut TEX:[bool;32]=[false;32];
// Include a CPU-side copy in each measured upload. No GPU work in this fixture.
static mut UPLOAD:[u32;192*426]=[0;192*426];
unsafe fn backup(p:*const u32,w:i32,h:i32){
    let n=(w*h) as usize;
    assert!(n<=UPLOAD.len());
    std::ptr::copy_nonoverlapping(p,UPLOAD.as_mut_ptr(),n);
    std::hint::black_box(&UPLOAD[..n]);
}
static mut DRAWS:u32=0;
static mut OCCLUDED:i32=0;
static mut SKEW:f32=0.;
#[no_mangle] pub unsafe extern "C" fn skew(x:f32){SKEW=x;}
static mut CHANGES:u32=0;
#[no_mangle] pub unsafe extern "C" fn occlude(x:i32){OCCLUDED=x;}
#[no_mangle] pub unsafe extern "C" fn draws()->u32{DRAWS}
#[no_mangle] pub unsafe extern "C" fn uploads()->u32{CHANGES}
#[no_mangle] pub unsafe extern "C" fn createTextureFromPixels(p:*const u32,w:i32,h:i32)->i32{
    assert!(!p.is_null()&&w>0&&h>0);
    let i=TEX.iter().position(|b|!*b).unwrap();
    backup(p,w,h);TEX[i]=true;CHANGES+=1;i as i32
}
#[no_mangle] pub unsafe extern "C" fn setTexturePixels(i:i32,p:*const u32,w:i32,h:i32)->i32{
    assert!(!p.is_null()&&w>0&&h>0&&TEX[i as usize]);
    backup(p,w,h);CHANGES+=1;1
}
#[no_mangle] pub unsafe extern "C" fn drawImage(i:i32,x:f32,y:f32,w:f32,h:f32,_a:f32){
    assert!(TEX[i as usize]&&x.is_finite()&&y.is_finite()&&w>0.&&h>0.);
    DRAWS+=1;
}
#[no_mangle] pub unsafe extern "C" fn releaseTexture(i:i32){
    assert!(TEX[i as usize]);TEX[i as usize]=false;
}
#[no_mangle] pub unsafe extern "C" fn touch_clock(ms:u32){TIMER=ms;}




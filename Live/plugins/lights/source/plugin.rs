#[cfg(not(test))]
mod plugin {
    use super::*;
    use core::ffi::{c_char,c_void};
    #[link(name="ViceHook",kind="raw-dylib")]
    extern "C" {
        fn drawText(text:*const c_char,x:f32,y:f32,size:f32,rgba:u32,align:i32);
        fn drawRect(x:f32,y:f32,w:f32,h:f32,rgba:u32);
        fn scriptRegister(module:*mut c_void,main:extern "C" fn());
        fn scriptUnregister(module:*mut c_void);
        fn unloadHandlerRegister(module:*mut c_void,gone:extern "C" fn());
        fn scriptWait(ms:u32);
        fn getGameVersion()->u32;
        fn getHookVersion()->u32;
        fn logLine(msg:*const c_char);
        fn nativeExists(id:u64)->i32;
        fn nativeInit(id:u64);
        fn nativePush64(cell:u64);
        fn nativeCall()->*const u64;
        fn getGameImage(size:*mut u64)->*const u8;
        fn timecycleVarSet(name:u32,value:f32)->i32;
        fn timecycleVarClear(name:u32);
        fn hookInstall(module:*mut c_void,target:*const c_void,detour:*const c_void,original:*mut *const c_void,expected:*const u8,len:i32)->i32;
    }
    #[link(name="kernel32",kind="raw-dylib")]
    extern "system" {
        fn GetModuleHandleExW(flags:u32,name:*const u16,module:*mut *mut c_void)->i32;
        fn GetTickCount64()->u64;
    }

    const PROJECT:u64=0x3374F13934AF2850; // GET_SCREEN_COORD_FROM_WORLD_COORD
    const GAMEPLAY:u64=0xB7CB1BED799F158E; // IS_GAMEPLAY_CAM_RENDERING
    #[repr(C,align(16))]
    struct Output([f32;4]);
    unsafe fn project(p:Pt)->Option<[f32;2]> {
        let mut x=Output([f32::NAN;4]);
        let mut y=Output([f32::NAN;4]);
        nativeInit(PROJECT);
        nativePush64(p[0].to_bits() as u64 | ((p[1].to_bits() as u64)<<32));
        nativePush64(p[2].to_bits() as u64);
        nativePush64(&mut x as *mut Output as u64);
        nativePush64(&mut y as *mut Output as u64);
        let r=nativeCall();
        if r.is_null() || r.cast::<i32>().read_unaligned()==0 {return None;}
        let xy=[x.0[0],y.0[0]];
        if xy.iter().all(|v|(0.0..=1.0).contains(v)) {Some(xy)} else {None}
    }
    const CAMERA:u64=0x13D4BE90ACAD1FDA; // GET_FINAL_RENDERED_CAM_COORD()
    const HOURS:u64=0x3D4E6E6637D30DF7;  // GET_CLOCK_HOURS()
    const MINUTES:u64=0x47DC2440B1E9DDCE;// GET_CLOCK_MINUTES()
    const TIMER:u64=0x582C0998B0981713; // GET_GAME_TIMER(), signed 32-bit ms
    const DRAW:u64=0xF206D80B2D261FB3;   // DRAW_LIGHT_WITH_RANGE(vec3,int,int,int,float,float)
    const MOOD_SET:u64=0x0B7E27F3006D85F6;  // SET_TRANSITION_TIMECYCLE_MODIFIER(name number, seconds)
    const MOOD_GAIN:u64=0x3AB3C0C80248B363; // SET_TIMECYCLE_MODIFIER_STRENGTH(float)
    const MOOD_OUT:u64=0xDF26AA2B44938F80;  // SET_TRANSITION_OUT_OF_TIMECYCLE_MODIFIER(seconds)
    const MOOD_NOW:u64=0x6C1D4C2C58FAC6BD;  // GET_TIMECYCLE_MODIFIER_INDEX()
    const EYE_PACE:u32=0xAE98C911;             // postfx_exposure_adaption_step_mult
    /// The picture has jumped when the camera is this far (metres, squared) from where it was in the frame before.
    const JUMP:f32=12.*12.;

    // Consume each result immediately, before the next nativeInit.
    unsafe fn integer(id:u64)->Option<i32> {
        nativeInit(id);
        let r=nativeCall();
        if r.is_null() {None} else {Some(r.cast::<i32>().read_unaligned())}
    }
    unsafe fn camera()->Pt {
        nativeInit(CAMERA);
        let r=nativeCall();
        if r.is_null() {return [0.;3];}
        xyz(r.read_unaligned(),r.add(1).read_unaligned())
    }

    const BONE_ID:u64=0x41A551CEC0BD72F7;
    const BONE_POS:u64=0xCB97E35A7D305AF1;
    const PLAYER_PED_ID:u64=0x6471F11FF69D8A77;
    const GET_ENTITY_COORDS:u64=0x6C660BB25792A0F9;
    /// Where he is (his middle, a metre over the floor).
    unsafe fn player()->Option<Pt> {
        nativeInit(PLAYER_PED_ID);
        let obj=nativeCall();
        if obj.is_null() {return None;}
        let (a,b)=(obj.read_unaligned(),obj.add(1).read_unaligned());
        if a==0 && b==0 {return None;}
        nativeInit(GET_ENTITY_COORDS);
        nativePush64(a);nativePush64(b);nativePush64(0);
        let q=nativeCall();
        if q.is_null(){return None;}
        Some(xyz(q.read_unaligned(),q.add(1).read_unaligned())).filter(|p|p.iter().all(|x|x.is_finite()))
    }
    // SDK entity arguments occupy two cells. Copy both before the next SDK call.
    unsafe fn guard(cam:Pt,bones:bool)->Option<Actor> {
        nativeInit(PLAYER_PED_ID);
        let obj=nativeCall();
        if obj.is_null() {return None;}
        let (a,b)=(obj.read_unaligned(),obj.add(1).read_unaligned());
        if a==0 && b==0 {return None;}
        nativeInit(GET_ENTITY_COORDS);
        nativePush64(a);nativePush64(b);nativePush64(0);
        let q=nativeCall();
        if q.is_null(){return None;}
        let p=xyz(q.read_unaligned(),q.add(1).read_unaligned());
        if !p.iter().all(|x|x.is_finite()) || !(0.68..180.).contains(&dist2(cam,p)){return None;}
        let mut head=None;
        if bones {
            // SKEL_Head is 21030 here. Two independent queries agreed in the private test.
            nativeInit(BONE_ID);nativePush64(a);nativePush64(b);nativePush64(21030);
            let r=nativeCall();
            if !r.is_null() {
                let id=r.cast::<i32>().read_unaligned();
                if (1..1024).contains(&id){
                    nativeInit(BONE_POS);nativePush64(a);nativePush64(b);nativePush64(id as u64);
                    let q=nativeCall();
                    if !q.is_null(){head=Some(xyz(q.read_unaligned(),q.add(1).read_unaligned()));}
                }
            }
        }
        Actor::track(cam,p,head,|v|project(v))
    }
    // ---- lamps that stay lit (keep.rs) ----
    use core::sync::atomic::{AtomicBool,AtomicI32,AtomicUsize,Ordering::*};
    #[repr(C)] struct Call{args:*const u64,ret:*mut u64,argc:i32,retc:i32}
    type Native=unsafe extern "C" fn(*mut Call);
    const FRAME:u64=0x030EFF3E882056A7; // GET_FRAME_COUNT
    static MODULE:AtomicUsize=AtomicUsize::new(0);
    static LOCK:AtomicBool=AtomicBool::new(false);
    static mut KEEP:Keep=KEEP_EMPTY;
    static ASK:AtomicUsize=AtomicUsize::new(0);         // the game's own functions, behind the hooks
    static SEND:AtomicUsize=AtomicUsize::new(0);
    static HOST:[AtomicUsize;2]=[const{AtomicUsize::new(0)};2]; // the host's module, from and to
    static LAST:AtomicUsize=AtomicUsize::new(0);        // where the host notes the frame of the plugins' turn
    static TURN:AtomicI32=AtomicI32::new(i32::MIN);
    static SETTLED:AtomicI32=AtomicI32::new(i32::MIN);
    static ON:AtomicBool=AtomicBool::new(false);
    static EYE:[AtomicUsize;3]=[const{AtomicUsize::new(0)};3];    // where the camera is, the bits of its numbers
    static REACH:AtomicUsize=AtomicUsize::new(240f32.to_bits() as usize);    // how far off an asked light may be (twins.rs)
    static TWILIGHT:AtomicUsize=AtomicUsize::new(0);    // 0 by day, 1 at night: the bits of the number (twins.rs)
    unsafe fn rd<T:Copy>(p:usize)->T{(p as *const T).read_unaligned()}
    fn locked<R>(f:impl FnOnce(&mut Keep)->R)->R{
        while LOCK.compare_exchange_weak(false,true,Acquire,Relaxed).is_err(){core::hint::spin_loop()}
        let r=f(unsafe{&mut *core::ptr::addr_of_mut!(KEEP)});
        LOCK.store(false,Release);r
    }
    unsafe fn native(at:&AtomicUsize,c:*mut Call){let p=at.load(Acquire);if p!=0{core::mem::transmute::<usize,Native>(p)(c)}}
    unsafe fn frame()->i32{let mut ret=[0u64;8];let mut c=Call{args:core::ptr::null(),ret:ret.as_mut_ptr(),argc:0,retc:1};native(&ASK,&mut c);ret[0] as i32}
    // ---- the game's own light list ----
    // The scripts run beside the game's main thread. Once a picture the main thread closes the list of lights and opens
    // an empty one: a long turn of the plugins puts its lamps into the next list, and one picture has none. So the lamps
    // of the last turn go in on the main thread, right when a list opens. The turn itself adds only what is not there.
    const CLOSE:usize=0x54c1c20;
    const CLOSE_HEAD:[u8;64]=[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x38, 0x48, 0x8d, 0x0d, 0x91, 0x8c, 0x2f, 0x03, 0xe8, 0x04, 0x2f, 0xb4, 0xfa, 0x48, 0x63, 0x05, 0xcd, 0xf0, 0xd4, 0x04, 0x45, 0x31, 0xc0, 0x48, 0x8d, 0x0d, 0xc3, 0xc3, 0x40, 0x03, 0xc5, 0xf8, 0x57, 0xc0, 0x48, 0x8d, 0x15, 0x28, 0xc4, 0x40, 0x03, 0xbb, 0x00, 0x00, 0x00, 0x00, 0x44, 0x89, 0x05];
    const LIST:usize=0x6b52050;     // -> the open list: 0x3d0 bytes a light, its place first
    const COUNT:usize=0x88cd814;
    const LONG:u64=600_000;         // ms without a turn (a pause) after which no lamps go in any more
    static BASE:AtomicUsize=AtomicUsize::new(0);
    static SHUT:AtomicUsize=AtomicUsize::new(0);         // the game's function behind the hook
    static OPENS:AtomicBool=AtomicBool::new(false);
    static BUSY:AtomicI32=AtomicI32::new(0);
    static TURNED_AT:AtomicUsize=AtomicUsize::new(0);
    static TALLY:[AtomicI32;3]=[const{AtomicI32::new(0)};3];   // lists closed, those without a lamp of ours, lamps the turn had to add
    fn at(r:&Packed)->[f32;3]{[f32::from_bits(r[0] as u32),f32::from_bits((r[0]>>32) as u32),f32::from_bits(r[1] as u32)]}
    /// Is there a light at `p` in the open list?
    unsafe fn lit(p:[f32;3])->bool{
        let b=BASE.load(Relaxed);let list=((b+LIST) as *const usize).read_volatile();let n=((b+COUNT) as *const i32).read_volatile().clamp(0,384) as usize;
        list!=0 && (0..n).any(|i|{let q=rd::<[f32;3]>(list+0x3d0*i);(0..3).all(|k|(q[k]-p[k]).abs()<0.002)})
    }
    static mut MINE:[Packed;KEEP_ROWS]=[[0;7];KEEP_ROWS];      // the main thread's copy, only for on_close
    unsafe fn kept()->&'static [Packed]{
        let mine=&mut *core::ptr::addr_of_mut!(MINE);
        let n=locked(|k|{mine[..k.n].copy_from_slice(&k.rows[..k.n]);k.n});&mine[..n]
    }
    unsafe extern "C" fn on_close(){
        BUSY.fetch_add(1,AcqRel);
        #[cfg(lab)] snap();
        {let b=BASE.load(Relaxed);if b!=0{let held=((b+COUNT) as *const i32).read_volatile();REACH.store(breathe(f32::from_bits(REACH.load(Relaxed) as u32),held).to_bits() as usize,Relaxed);}}
        let on=OPENS.load(Acquire);
        if on{
            let rows=kept();
            if !rows.is_empty(){TALLY[0].fetch_add(1,Relaxed);if !rows.iter().any(|r|lit(at(r))){TALLY[1].fetch_add(1,Relaxed);}}
        }
        let p=SHUT.load(Acquire);if p!=0{core::mem::transmute::<usize,unsafe extern "C" fn()>(p)()}
        if on && OPENS.load(Acquire) && GetTickCount64().wrapping_sub(TURNED_AT.load(Relaxed) as u64)<LONG{
            for row in kept(){send(row)}
        }
        BUSY.fetch_sub(1,AcqRel);
    }
    unsafe fn send(row:&Packed){let mut ret=[0u64;8];let mut c=Call{args:row.as_ptr(),ret:ret.as_mut_ptr(),argc:7,retc:4};native(&SEND,&mut c);
        #[cfg(lab)] retouch(at(row));}
    /// Only in the workshop's build: numbers of a lamp just handed over changed in the game's list (place, bits kept, bits added).
    #[cfg(lab)] #[no_mangle] pub static legendary_light_ops:[[core::sync::atomic::AtomicU32;3];6]=[const{[const{core::sync::atomic::AtomicU32::new(0)};3]};6];
    /// The whole list as it is when the game closes it, for the workshop: ask with -1, the number of lights comes back.
    #[cfg(lab)] #[no_mangle] pub static legendary_light_count:AtomicI32=AtomicI32::new(0);
    #[cfg(lab)] #[no_mangle] pub static mut legendary_light_snap:[u8;384*0x3d0]=[0;384*0x3d0];
    #[cfg(lab)] unsafe fn snap(){
        if legendary_light_count.load(Acquire)!=-1{return}
        let b=BASE.load(Relaxed);if b==0{return}let list=((b+LIST) as *const usize).read_volatile();let n=((b+COUNT) as *const i32).read_volatile().clamp(0,384) as usize;
        if list==0{return}let to=core::ptr::addr_of_mut!(legendary_light_snap) as *mut u64;let from=list as *const u64;for i in 0..n*0x3d0/8{to.add(i).write_volatile(from.add(i).read_unaligned())}
        legendary_light_count.store(n as i32,Release);
    }
    #[cfg(lab)] unsafe fn retouch(p:[f32;3]){
        let b=BASE.load(Relaxed);if b==0{return}let list=((b+LIST) as *const usize).read_volatile();let n=((b+COUNT) as *const i32).read_volatile();
        if list==0||n<1||n>384{return}let e=list+0x3d0*(n as usize-1);let q=rd::<[f32;3]>(e);if !(0..3).all(|k|(q[k]-p[k]).abs()<0.002){return}
        for o in &legendary_light_ops{let (at,keep,add)=(o[0].load(Relaxed),o[1].load(Relaxed),o[2].load(Relaxed));if at&0x8000_0000!=0{let a=(e+(at&0x3ff) as usize) as *mut u32;a.write_volatile(a.read_volatile()&keep|add);}}
    }
    /// The turn of the plugins, as the host counts it: the same number from its first to its last light.
    unsafe fn turn_now()->i32{let last=LAST.load(Relaxed);if last!=0{(last as *const i64).read_volatile() as i32}else{frame()}}
    extern "C" fn gone(){
        OPENS.store(false,Release);ON.store(false,Release);
        for _ in 0..1000{if BUSY.load(Acquire)==0{break}core::hint::spin_loop()}
    }
    unsafe extern "C" fn on_ask(c:*mut Call){
        native(&ASK,c);
        if !ON.load(Relaxed) || OPENS.load(Relaxed){return}
        let f=(*c).ret.cast::<i32>().read_unaligned();
        if SETTLED.load(Relaxed)==f{return}
        let last=LAST.load(Relaxed);
        let turned=if last!=0{(last as *const i64).read_volatile()==f as i64}else{TURN.load(Relaxed)==f};
        let n=locked(|k|k.ask(f,turned));
        if turned{SETTLED.store(f,Relaxed)}
        if let Some(n)=n{
            SETTLED.store(f,Relaxed);
            for i in 0..n{let row=locked(|k|k.rows[i.min(KEEP_ROWS-1)]);send(&row);}   // one at a time: 256 of them are too much for a script's stack
        }
    }
    unsafe extern "C" fn on_light(c:*mut Call){
        let a=(*c).args as usize;
        if ON.load(Relaxed) && (*c).argc==7 && a>=HOST[0].load(Relaxed) && a<HOST[1].load(Relaxed){
            let mut row=rd::<Packed>(a);
            let less=beside(&mut row,f32::from_bits(TWILIGHT.load(Relaxed) as u32),[0,1,2].map(|i|f32::from_bits(EYE[i].load(Relaxed) as u32)));
            if less==Some(false){return}
            let eye=[0,1,2].map(|i|f32::from_bits(EYE[i].load(Relaxed) as u32));let p=at(&row);
            let left=heard(root((0..3).map(|k|(p[k]-eye[k])*(p[k]-eye[k])).sum()),f32::from_bits(row[5] as u32),f32::from_bits(REACH.load(Relaxed) as u32));
            if left<=0.004{return}
            let less=if left<1.{row[6]=(f32::from_bits(row[6] as u32)*left).to_bits() as u64;Some(true)}else{less};
            if OPENS.load(Relaxed){
                let f=turn_now();
                let (near,n)=locked(|k|{k.light(f,&row);k.near(&row)});
                if near[..n].iter().any(|r|lit(at(r))){return}
                TALLY[2].fetch_add(1,Relaxed);
            }else{
                let f=frame();
                if !locked(|k|k.light(f,&row)){return}
            }
            if less.is_some(){send(&row);return}
        }
        native(&SEND,c);
        #[cfg(lab)] if (*c).argc==7{retouch(at(&rd::<Packed>((*c).args as usize)));}
    }
    /// The game's own functions carry their number: the way the host itself finds them, a slice at a time.
    struct Search{base:usize,list:usize,count:usize,text:(u32,u32),at:usize,found:[(u64,usize,u32);2]}
    impl Search{
        unsafe fn new()->Option<Self>{
            let mut size=0u64;let base=getGameImage(&mut size) as usize;
            if base==0 || size<0x1000{return None}
            let nt=base+rd::<i32>(base+0x3c) as usize;
            if rd::<u32>(nt)!=0x4550{return None}
            let (n,opt)=(rd::<u16>(nt+6) as usize,rd::<u16>(nt+20) as usize);
            let (list,len)=(rd::<u32>(nt+24+136) as usize,rd::<u32>(nt+24+140) as usize);
            for i in 0..n{
                let s=nt+24+opt+40*i;
                if rd::<u32>(s)==0x7865742E && rd::<u16>(s+4)==0x74{      // ".text"
                    let v=rd::<u32>(s+12);
                    return Some(Search{base,list,count:len/12,text:(v,v+rd::<u32>(s+8)),at:0,found:[(DRAW,0,0),(FRAME,0,0)]});
                }
            }
            None
        }
        /// true when through
        unsafe fn step(&mut self,n:usize)->bool{
            let end=(self.at+n).min(self.count);
            while self.at<end{
                let r=self.base+self.list+12*self.at;self.at+=1;
                let (b,e)=(rd::<u32>(r),rd::<u32>(r+4));
                if b<self.text.0 || e>self.text.1 || e<b+0x10{continue}
                let (f,len)=(self.base+b as usize,(e-b) as usize);
                let Some(o)=(0..=len.min(0x50)-4).find(|&o|rd::<u32>(f+o)==0x00107983) else{continue};
                let mut to=0;
                for k in o+4..(o+16).min(len-5){
                    if rd::<u8>(f+k)==0x78{to=(f+k+2).wrapping_add_signed(rd::<i8>(f+k+1) as isize);break}
                    if rd::<u16>(f+k)==0x880F{to=(f+k+6).wrapping_add_signed(rd::<i32>(f+k+2) as isize);break}
                }
                if to<self.base+self.text.0 as usize || to+24>self.base+self.text.1 as usize{continue}
                for k in 0..14{
                    if matches!(rd::<u8>(to+k),0x48|0x49) && (0xB8..=0xBF).contains(&rd::<u8>(to+k+1)){
                        let id=rd::<u64>(to+k+2);
                        for x in &mut self.found{if x.0==id{x.1=f;x.2+=1;}}
                        break
                    }
                }
            }
            self.at>=self.count
        }
    }
    unsafe fn keep_on(s:&Search,inside_host:usize)->bool{
        let [(_,light,a),(_,ask,b)]=s.found;
        if (a,b)!=(1,1){return false}
        let mut m=core::ptr::null_mut();
        if GetModuleHandleExW(6,inside_host as *const u16,&mut m)==0 || m.is_null(){return false}
        let h=m as usize;let nt=h+rd::<i32>(h+0x3c) as usize;let size=rd::<u32>(nt+24+56) as usize;
        HOST[0].store(h,Relaxed);HOST[1].store(h+size,Relaxed);
        // This host build notes the frame of the plugins' turn here. Another build: our own turn tells, a little later.
        if size>0x23b9a0 && rd::<[u8;7]>(h+0xed91)==[0x48,0x89,0x1D,0x90,0x64,0x1E,0x00] && rd::<[u8;7]>(h+0xed4d)==[0x48,0x8B,0x0D,0x44,0xCC,0x22,0x00]{
            if rd::<usize>(h+0x23b998)!=ask{return false}
            LAST.store(h+0x1f5228,Relaxed);
        }
        let own=MODULE.load(Relaxed) as *mut c_void;
        // The game's function is reachable through the hook from the first moment.
        ASK.store(ask,Release);SEND.store(light,Release);
        let mut o=core::ptr::null();
        if hookInstall(own,light as *const c_void,on_light as *const c_void,&mut o,core::ptr::null(),0)==0 || o.is_null(){return false}
        SEND.store(o as usize,Release);
        let mut o=core::ptr::null();
        if hookInstall(own,ask as *const c_void,on_ask as *const c_void,&mut o,core::ptr::null(),0)==0 || o.is_null(){return false}
        ASK.store(o as usize,Release);
        ON.store(true,Release);
        // This build of the game: the lamps go in when its light list opens. Another build: only the older way above.
        BASE.store(s.base,Relaxed);TURNED_AT.store(GetTickCount64() as usize,Relaxed);
        let mut o=core::ptr::null();
        if hookInstall(own,(s.base+CLOSE) as *const c_void,on_close as *const c_void,&mut o,CLOSE_HEAD.as_ptr(),64)!=0 && !o.is_null(){
            SHUT.store(o as usize,Release);OPENS.store(true,Release);
            logLine(c"LegendaryLights 48 lamps go in when the game opens its light list".as_ptr());
        }
        true
    }
    fn put(out:&mut [u8],at:&mut usize,s:&[u8]){for &b in s{if *at+1<out.len(){out[*at]=b;*at+=1;}}out[*at]=0;}
    fn number(out:&mut [u8],at:&mut usize,mut v:u32){let mut d=[0u8;10];let mut n=10;loop{n-=1;d[n]=b'0'+(v%10) as u8;v/=10;if v==0{break}}put(out,at,&d[n..]);}
    extern "C" fn main() {
        // All work below runs on the SDK's script fiber.
        unsafe {
            if getGameVersion()!=1794606036 || getHookVersion()!=0x001700 ||
               [CAMERA,HOURS,MINUTES,DRAW,TIMER].iter().any(|&id|nativeExists(id)==0) {
                logLine(c"LegendaryLights 42 Wave disabled (version or native mismatch)".as_ptr());
                loop {scriptWait(60000)}
            }
            logLine(c"LegendaryLights 45 ready (41Q, 49 fixtures + 3 guest lights, hot reload)".as_ptr());
            let available=nativeExists(PROJECT)!=0 && nativeExists(GAMEPLAY)!=0;
            if !available {logLine(c"LegendaryLights 42 projection unavailable, wave only".as_ptr());}
            let track=nativeExists(PLAYER_PED_ID)!=0 && nativeExists(GET_ENTITY_COORDS)!=0;
            let bones=nativeExists(BONE_ID)!=0 && nativeExists(BONE_POS)!=0;
            let mut measured=false;
            let mut guarded=false;
            let mut no_actor=false;
            let mut time_grace=0u8;
            let mut house=LightPass::default();
            // One SDK script owns the live bank. Do not put a 10 KiB array on its fiber stack.
            static mut BANK:Config=EMPTY;
            let config=&mut *core::ptr::addr_of_mut!(BANK);
            // Always light the first frame, even during an editor's atomic save.
            if parse_config(DEFAULTS,config).is_err(){logLine(c"Lights42 built-in preset invalid".as_ptr());return;}
            let moods=[MOOD_SET,MOOD_GAIN,MOOD_OUT,MOOD_NOW].iter().all(|&id|nativeExists(id)!=0);
            let mut mood=Mood::default();
            let (mut share,mut eye,mut eye_at)=(Share::default(),Eye::default(),None::<Pt>);
            let mut mood_logged=false;
            let mut walked=false;
            let mut beam_logged=false;
            let mut wave=Wave::default();
            let mut show=Sundown::default();
            let mut playing=false;
            let mut on=false;
            let mut logged=false;
            let mut search=if nativeExists(FRAME)!=0{Search::new()}else{None};
            let (mut told,mut tell_at)=(0u32,0u32);
            loop {
                if let Some(s)=&mut search{
                    if s.step(24_000){
                        nativeInit(HOURS);let inside=nativeCall() as usize;
                        logLine(if keep_on(s,inside){c"LegendaryLights 44 lamps stay lit when the game skips the plugins' turn"}else{c"LegendaryLights 44 cannot keep lamps lit in skipped frames"}.as_ptr());
                        search=None;
                    }
                }
                let kept=ON.load(Relaxed);
                let this=if kept{let f=if OPENS.load(Relaxed){TURNED_AT.store(GetTickCount64() as usize,Relaxed);turn_now()}else{frame()};TURN.store(f,Relaxed);locked(|k|k.turn(f));f}else{0};
                if let Some(change)=reload::poll(config) {
                    match change {
                        Ok(())=>logLine(c"Lights42 applied LegendaryLights41.txt".as_ptr()),
                        Err(0)=>logLine(c"Lights42 config unavailable, keeping previous levels".as_ptr()),
                        Err(mut line)=>{
                            let mut msg=*b"Lights42 rejected line 00000 - keeping previous levels\0";
                            for i in (23..28).rev(){ msg[i]=b'0'+(line%10) as u8;line/=10; }
                            logLine(msg.as_ptr().cast());
                        }
                    }
                }
                let cam=camera();
                for i in 0..3{EYE[i].store(cam[i].to_bits() as usize,Relaxed)}
                let close=in_site(cam);
                let cut=eye_at.is_some_and(|p|dist2(p,cam)>JUMP);eye_at=Some(cam);
                // the hall's lamps, which burn for the daylight outside, too
                if cut{house.glow=None}
                let (h,m)=(integer(HOURS).unwrap_or(-1),integer(MINUTES).unwrap_or(-1));
                let t=dusk(h,m);
                TWILIGHT.store(t.to_bits() as usize,Relaxed);
                let now=if t>0. {integer(TIMER).map(|v|v as u32)} else {None};
                let advancing=matches!((wave.previous,now),(Some(old),Some(new)) if (1..1000).contains(&new.wrapping_sub(old)));
                let report=wave.advance(now);
                let elapsed=show.update(h,m,now);
                if playing!=elapsed.is_some() {
                    playing=elapsed.is_some();
                    logLine(if playing {c"LegendaryLights 42 sunset performance started"} else {c"LegendaryLights 42 sunset performance finished"}.as_ptr());
                }
                let phase=clock_phase(wave.phase,elapsed);
                let clock_ok=(0..24).contains(&h) && (0..60).contains(&m);
                house.clock=GetTickCount64() as u32;
                let (n,moving)=house.frame(config,cam,t,phase,clock_ok,|| now.or_else(||integer(TIMER).map(|v|v as u32)),|buf|{
                    nativeInit(DRAW);
                    for cell in buf {nativePush64(cell);}
                    nativeCall();
                });
                if kept{
                    let (missed,resent,silent,turns,usual)=locked(|k|{k.close(this);(k.missed,k.resent,k.silent,k.turns,k.usual)});
                    let [lists,dark,late]=[0,1,2].map(|i|TALLY[i].load(Relaxed) as u32);
                    if OPENS.load(Relaxed){
                        if integer(TIMER).is_some_and(|t|(t as u32).wrapping_sub(tell_at)>20_000 || tell_at==0) && lists>0{
                            tell_at=integer(TIMER).map_or(1,|t|(t as u32).max(1));for x in &TALLY{x.store(0,Relaxed)}
                            let mut line=[0u8;200];let at=&mut 0;let o=&mut line;
                            put(o,at,b"LegendaryLights 48 light lists ");number(o,at,lists);put(o,at,b", without a lamp ");number(o,at,dark);
                            put(o,at,b", lamps added by the turn ");number(o,at,late);logLine(line.as_ptr().cast());
                        }
                    }else if missed.wrapping_sub(told)>=5 && integer(TIMER).is_some_and(|t|(t as u32).wrapping_sub(tell_at)>30_000 || tell_at==0){
                        told=missed;tell_at=integer(TIMER).map_or(1,|t|(t as u32).max(1));
                        let mut line=[0u8;200];let at=&mut 0;let o=&mut line;
                        put(o,at,b"LegendaryLights 44 skipped frames ");number(o,at,missed);put(o,at,b", lit again ");number(o,at,resent);
                        put(o,at,b", silent ");number(o,at,silent);put(o,at,b", plugin turns ");number(o,at,turns);put(o,at,b", place ");number(o,at,usual);
                        logLine(line.as_ptr().cast());
                    }
                }
                if moods {
                    let (inside,floor,t)=if close {mood_room(cam,if track {player()} else {None},t)} else {(0.,0.,t)};
                    let ms=now.or_else(||integer(TIMER).map(|v|v as u32)).unwrap_or(0);
                    if cut{mood.jumped(ms)}
                    let goal=if close{mood_share(cam,house.last.unwrap_or(0.))}else{1.};
                    let act=mood.step(inside,floor,t,ms,||integer(MOOD_NOW));
                    match act {
                        MoodAct::Keep=>{}
                        MoodAct::Set(name,seconds)=>{
                            nativeInit(MOOD_SET);nativePush64(name as u64);nativePush64(seconds.to_bits() as u64);nativeCall();
                            if !mood_logged {mood_logged=true;logLine(c"LegendaryLights 42 indoor exposure on".as_ptr());}
                        }
                        MoodAct::Clear(seconds)=>{nativeInit(MOOD_OUT);nativePush64(seconds.to_bits() as u64);nativeCall();}
                    }
                    let put=matches!(act,MoodAct::Set(..));
                    // from the drive into the hall the mood stays and only the share changes: for the eye that is a change too
                    let changed=act!=MoodAct::Keep || mood.room!=Room::Out && share.at.is_some_and(|a|(a-goal).abs()>0.25);
                    if let Some(g)=share.step(goal,ms,cut,put){if mood.room!=Room::Out{nativeInit(MOOD_GAIN);nativePush64(g.to_bits() as u64);nativeCall();}}
                    match eye.step(ms,cut&&close,changed) {
                        EyeAct::Keep=>{}
                        EyeAct::Quick(pace)=>{timecycleVarSet(EYE_PACE,pace);}
                        EyeAct::Usual=>timecycleVarClear(EYE_PACE),
                    }
                }
                // Repeated clock samples on successive render ticks should not blink out
                // the whole display. Do suspend when the simulation has stopped.
                if advancing {time_grace=3;} else {time_grace=time_grace.saturating_sub(1);}
                let playing_cam=if available && time_grace>0 && t>0. && close {integer(GAMEPLAY)} else {None};
                if active_walk(cam,playing_cam) && !showcase(cam) && zones(cam).inside==0. {
                    let mask=if track {guard(cam,bones)}else{None};
                    if !measured && mask.is_some_and(|m|m.head.is_some()) {
                        logLine(c"LegendaryLights 42 tracked head and shoulders".as_ptr());
                        measured=true;
                    }
                    if mask.is_some() && !guarded {logLine(c"LegendaryLights 42 projected player guard active".as_ptr());guarded=true;}
                    if mask.is_none() && !no_actor {logLine(c"LegendaryLights 42 player outside projection, lighting continues".as_ptr());no_actor=true;}
                    if playing_cam==Some(1) && !walked {logLine(c"LegendaryLights 42 night lighting in normal gameplay".as_ptr());walked=true;}
                    if walk_tower(cam) {
                        let rays=beams(cam,t,phase,|p|project(p),|x,y,w,h,c|{
                            if let Some(m)=mask {m.clip(x,y,w,h,|a,b,u,v|drawRect(a,b,u,v,c));}
                            else {drawRect(x,y,w,h,c);}
                        });
                        if rays>0 && !beam_logged {logLine(c"LegendaryLights 42 rooftop rays".as_ptr());beam_logged=true;}
                    }
                }
                if moving && showcase(cam) && playing_cam==Some(0) {
                    let _=marquee(cam,t,|p|project(p),|x,y,w,h,c|drawRect(x,y,w,h,c),|c,x,y,h,col|drawText(c.as_ptr().cast(),x,y,h,col,1));
                    let _=wing_and_marquee(cam,t,|p|project(p),|x,y,w,h,c|drawRect(x,y,w,h,c));
                    let drawn=beams(cam,t,phase,|p|project(p),|x,y,w,h,c|drawRect(x,y,w,h,c));
                    if drawn>0 && !beam_logged {
                        logLine(c"LegendaryLights 42 concert rooftop rays".as_ptr());
                        beam_logged=true;
                    }
                }
                if now.is_none() {
                    wave.previous=None;
                    wave.phase=0;
                } else if now.is_some() && !logged {
                    logged=true;
                    logLine(c"LegendaryLights 42 Wave active (7 rows, 12000 ms)".as_ptr());
                } else if report {
                    logLine(c"LegendaryLights 42 Wave cycle complete".as_ptr());
                }
                if (n>0)!=on {
                    on=n>0;
                    logLine(if on {c"LegendaryLights 42 sending world lights"} else {c"LegendaryLights 42 inactive"}.as_ptr());
                }
                scriptWait(if !close {400} else if n==0 && zones(cam).inside==0. {80} else {0});
            }
        }
    }

    #[no_mangle]
    pub extern "system" fn DllMain(module:*mut c_void,reason:u32,_:*mut c_void)->i32 {
        unsafe {
            match reason {
                1=>{MODULE.store(module as usize,core::sync::atomic::Ordering::Relaxed);unloadHandlerRegister(module,gone);scriptRegister(module,main)},
                0=>{reload::detach();scriptUnregister(module)},
                _=>{}
            }
        }
        1
    }
    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo)->! {
        // The script never allocates. Reload errors are handled explicitly.
        loop {unsafe{scriptWait(60000)}}
    }
    #[no_mangle]
    pub static _fltused:i32=0;
}


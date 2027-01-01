// Optional swim-only capability group. Missing APIs never suppress dry-land guests.
// Hashes and signatures: package SDK/inc/natives.h. Vector3 uses xy and z slots
// exactly as CLOSEST does. Probe destination is initialized and padded.
use super::*;
const HEIGHT:u64=0xD77EC09603574DC0;
const IN_WATER:u64=0x53BB98DC221A3EDA;
const BELOW:u64=0xAC66D0CB3FDB7965;
const DIVING:u64=0x901064EEAAD847DB;
const WATER_TIME:u64=0xF99DEEC2BC37AE96;
const AIR_TIME:u64=0xD7261ADD945BD73A;
const WANDER_SWIM:u64=0x74380FC4AD815C24;
#[repr(C,align(16))]
struct Height([f32;4]);
impl crate::swimmers::Swim for Game {
    fn swim_supported(&self)->bool{
        [HEIGHT,IN_WATER,BELOW,DIVING,WATER_TIME,AIR_TIME,WANDER_SWIM]
            .iter().all(|&n|unsafe{nativeExists(n)!=0})
    }
    fn swim_report(&self,s:&Spot,id:Id,q:V,phase:Text){
        // Only on the masked entry or loss of validation, never every frame.
        // The generic arrival dz references the lowered request. This line
        // reports the actual root and its error from the intended water site.
        let a=&[id.0,id.1];
        let probe=if q.iter().all(|n|n.is_finite()){self.swim_height(q)}else{None};
        if let Ok(line)=std::ffi::CString::new(format!(
            "41Q swim {} {} root {:.3} target_delta {:.3} xy_error {:.3} height {:?} masked {:?} loaded {:?} falling {:?} in_water {:?} swimming {:?} submerged {:?} diving {:?}",
            s.id.to_string_lossy(),phase.to_string_lossy(),q[2]+1.045,q[2]-s.p[2],gap(q,s.p).sqrt(),
            probe,flag(VISIBLE,a).map(|v|!v),flag(LOADED,a),flag(FALLING,a),flag(IN_WATER,a),
            flag(SWIMMING,a),flag(BELOW,a),flag(DIVING,a))){
            unsafe{logLine(line.as_ptr())}
        }
    }
    fn swim_height(&self,p:V)->Option<f32>{
        let q=world(p);
        let mut out=Height([f32::NAN;4]);
        yes(HEIGHT,&[xy(q),f(4.72),out.0.as_mut_ptr() as u64]).then_some(out.0[0])
    }
    fn swim_begin(&mut self,id:Id){
        // Only called on a verified local actor. Extra headroom is a backstop.
        // No diving is requested; submerged or diving actors are retired.
        call(WATER_TIME,&[id.0,id.1,f(900.)]);
        call(AIR_TIME,&[id.0,id.1,f(90.)]);
        call(WANDER_SWIM,&[id.0,id.1,f(1.)]);
    }
    fn swim_aim(&mut self,id:Id,point:V,yaw:f32)->bool{
        // Existing TASK_GO_STRAIGHT_TO_COORD invocation, at water height
        // only. Never considered evidence the ped is swimming or moved.
        self.walk(id,point,yaw,9200)
    }
    fn swim_float(&self,id:Id)->Option<bool>{
        let a=&[id.0,id.1];
        if ![DEAD,SHOOTING,RAGDOLL,MELEE,FLEEING,BELOW,DIVING].iter().all(|&n|no(n,a)){
            return None
        }
        Some(!flag(FALLING,a)? && flag(LOADED,a)? && flag(IN_WATER,a)? && flag(SWIMMING,a)?)
    }
    fn swim_hidden(&self,id:Id)->bool{no(VISIBLE,&[id.0,id.1])}
}

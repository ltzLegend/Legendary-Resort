// Test-only water controls. Dry land Mock semantics remain unchanged.
#[derive(Default)]
struct SimSwim{
    unsupported:bool, dry:bool, height:Option<f32>, unsafe_state:bool, not_yet:bool, no_mask:bool,
    lift:Option<f32>, offset_x:f32, requests:Vec<V>,
    active:Vec<(Id,V)>, goals:Vec<(Id,V,f32)>,
}
impl Mock{
    fn advance_swimmers(&mut self,t:u32){
        for &(id,origin) in &self.swim.active {
            let Some(a)=self.actors.iter_mut().find(|a|a.id==id && a.alive==Some(true)) else{continue};
            let phase=(t%6500) as f32*0.000967+id.0 as f32*0.12;
            a.p=[origin[0]+phase.sin()*0.65,origin[1]+phase.cos()*0.65,origin[2]];
        }
    }
}
impl swimmers::Swim for Mock{
    fn swim_supported(&self)->bool{!self.swim.unsupported}
    fn swim_spawn(&mut self,request:&Spot)->Option<Id>{
        // Replay the measured post-spawn rise after the production correction.
        // Ordinary Mock::spawn remains untouched for non-swimmer tests.
        self.swim.requests.push(request.p);
        let id=self.spawn(request)?;
        let lift=self.swim.lift.unwrap_or(1.);
        let offset=self.swim.offset_x;
        self.edit(id).p[2]+=lift;
        self.edit(id).p[0]+=offset;
        Some(id)
    }
    fn swim_height(&self,_p:V)->Option<f32>{
        (!self.swim.dry).then_some(self.swim.height.unwrap_or(4.3))
    }
    fn swim_begin(&mut self,id:Id){
        self.record(id,"swim");
        self.swim.active.push((id,self.actor(id).p));
    }
    fn swim_aim(&mut self,id:Id,point:V,yaw:f32)->bool{
        self.record(id,"steer");self.swim.goals.push((id,point,yaw));true
    }
    fn swim_float(&self,id:Id)->Option<bool>{
        (!self.swim.unsafe_state).then_some(!self.swim.not_yet&&self.actor(id).calm)
    }
    fn swim_hidden(&self,id:Id)->bool{!self.swim.no_mask && !self.visible(id)}
}
mod swimmers41g{
    use super::*;
    use crate::swimmers::{Pool,CAP};
    fn visitor()->Player{Player{p:[4.,64.,4.45],..approach(2)}}
    fn settle()->(Room,Mock,Pool,Id){
        let (mut r,mut w,mut s)=(Room::default(),Mock::default(),Pool::default());
        for t in (0..1500).step_by(50){w.advance_swimmers(t);s.tick(&mut r,&mut w,visitor(),13,t,1);}
        assert_eq!((s.count(),s.visible(),w.count("show")),(1,1,1));
        let id=w.swim.active[0].0;
        (r,w,s,id)
    }
    #[test]
    fn swimmers_require_height_vacancy_and_valid_capabilities(){
        for mode in 0..8 {
            let (mut r,mut w,mut s)=(Room::default(),Mock::default(),Pool::default());
            match mode{
                0=>w.swim.unsupported=true,
                1=>w.swim.dry=true,
                2=>w.swim.height=Some(f32::NAN),
                3=>w.swim.height=Some(0.),
                4=>w.swim.height=Some(3.96),
                5=>w.swim.height=Some(4.75),
                6=>w.unknown=true,
                _=>{}
            }
            for t in (0..750).step_by(50){
                assert!(!s.tick(&mut r,&mut w,visitor(),13,t,if mode==7{0}else{6}));
            }
            assert_eq!((w.attempts,s.count()),(0,0));
        }
    }
    #[test]
    fn swimmers_cannot_enter_when_a_resident_steps_in(){
        let (mut r,mut w,mut s)=(Room::default(),Mock::default(),Pool::default());
        w.late=Some((2,ME));
        assert!(!s.tick(&mut r,&mut w,visitor(),13,0,1));
        assert!(!s.tick(&mut r,&mut w,visitor(),13,51,1));
        assert_eq!((w.attempts,s.count()),(0,0))
    }
    #[test]
    fn swimmers_never_show_a_standing_stationary_falling_or_unmasked_guest(){
        for mode in 0..5{
            let (mut r,mut w,mut s)=(Room::default(),Mock::default(),Pool::default());
            w.swim.no_mask=mode==1;
            w.swim.not_yet=mode==2;
            w.swim.unsafe_state=mode==3;
            w.spawn_fails=mode==4;
            for t in (0..5500).step_by(50){
                if mode!=0{w.advance_swimmers(t)}
                s.tick(&mut r,&mut w,visitor(),13,t,1);
                assert_eq!(s.visible(),0);
            }
            assert_eq!(w.count("show"),0);
            assert_eq!(w.count("swim"),if mode==1 || mode==4{0}else{w.attempts});
            assert!(w.actors.iter().all(|a|!a.visible));
        }
    }
    #[test]
    fn swimmers_retire_when_depth_or_motion_or_position_is_unsafe(){
        for mode in 0..6{
            let (mut r,mut w,mut s,id)=settle();
            match mode{
                0=>w.swim.dry=true,
                1=>w.swim.not_yet=true,
                2=>w.swim.unsafe_state=true,
                3=>w.edit(id).p[2]=4.45,
                4=>w.edit(id).p=[58.,74.,3.01],
                _=>w.edit(id).p[2]=f32::NAN,
            }
            s.tick(&mut r,&mut w,visitor(),13,1700,1);
            assert_eq!((s.visible(),s.count(),w.count("remove")),(0,0,1));
            assert_eq!(w.actor(id).alive,Some(false))
        }
    }
    #[test]
    fn swimmers_never_delete_reused_or_unverified_handles(){
        for mode in 0..3{
            let (mut r,mut w,mut s,id)=settle();
            if mode==0{w.edit(id).model=0}else{w.edit(id).alive=None}
            if mode==2{s.clear(&mut w)}else{s.tick(&mut r,&mut w,visitor(),13,1700,1);}
            assert_eq!((s.count(),w.count("remove")),(0,0));
        }
    }
    #[test]
    fn swimmers_steer_before_basin_edge(){
        let (mut r, mut w,mut s,id)=settle();
        let anchor=w.swim.active[0].1;
        assert_eq!(&anchor[..2],&[16.4,72.9]);
        for i in 1..=4{
            w.edit(id).p[0]=16.4-0.9*i as f32;
            s.tick(&mut r,&mut w,visitor(),13,1450+i*150,1);
        }
        assert_eq!((w.swim.goals.len(),s.visible()),(1,1));
        let (who,goal,yaw)=w.swim.goals[0];
        assert_eq!(who,id);assert!(yaw.is_finite());
        assert!(goal[0]>16.4 && goal[2]==4.30 && gap(goal,anchor)<square(4.3));
        // Even if the game ignores the direction, the edge check remains live.
        w.edit(id).p[0]=10.;
        s.tick(&mut r,&mut w,visitor(),13,2500,1);
        assert_eq!(w.count("remove"),1);
    }
    #[test]
    fn swimmers_release_off_camera_under_pressure_and_clear_on_teardown(){
        let (mut r,mut w,mut s,id)=settle();
        s.tick(&mut r,&mut w,visitor(),13,1750,0);
        assert_eq!((s.visible(),s.count()),(1,1));
        w.edit(id).away=true;
        s.tick(&mut r,&mut w,visitor(),13,1800,0);
        assert_eq!((s.count(),w.count("remove")),(0,1));
        let (_,mut w,mut s,_id)=settle();
        s.clear(&mut w);s.clear(&mut w);
        assert_eq!((s.count(),s.visible(),w.count("remove")),(0,0,1));
    }
    #[test]
    fn swimmers_share_the_clock_and_bound_hidden_as_well_as_visible(){
        for (site,target) in [([4.,64.,4.45],5),([37.,69.,4.45],5),([80.,87.,4.45],3),([-18.,106.,4.45],2)]{
            let (mut r,mut w,mut s)=(Room::default(),Mock::default(),Pool::default());
            let mut last=u32::MAX-72;r.last_spawn=Some(last);
            for i in 0..240{
                let t=(u32::MAX-72).wrapping_add(i*16);
                w.advance_swimmers(t);
                if s.tick(&mut r,&mut w,Player{p:site,..visitor()},11,t,usize::MAX){
                    assert_eq!(r.last_spawn,Some(t));assert!(t.wrapping_sub(last)>=SPAWN_MS);last=t;
                }
                assert!(s.visible()<=s.count() && s.count()<=CAP);
            }
            assert!(s.visible()>=target,"{site:?} count {} visible {}",s.count(),s.visible());
        }
    }
}

mod swimmers41h{
    use super::*;
    use crate::swimmers::Pool;
    fn pool_a()->Player{Player{p:[6.,60.,4.45],..approach(2)}}
    fn start(lift:f32,offset:f32)->(Room,Mock,Pool){
        let (mut r,mut w,mut pool)=(Room::default(),Mock::default(),Pool::default());
        w.swim.lift=Some(lift);
        w.swim.offset_x=offset;
        assert!(!pool.tick(&mut r,&mut w,pool_a(),14,0,1));
        assert!(pool.tick(&mut r,&mut w,pool_a(),14,50,1));
        assert_eq!(w.swim.requests.len(),1);
        (r,w,pool)
    }
    #[test]
    fn swimmers_replay_the_41g_lift_and_first_frame_at_pool_a(){
        for (dz,delay) in [(1.0_f32,16),(1.,20),(1.,38),(0.99617577,19),(1.,41)]{
            // This was the actual pre-correction z rejection: the observed
            // root alone exceeded the strict 4.68 m ceiling.
            assert!(4.06+dz>4.68);
            let (mut r,mut w,mut s)=start(dz,0.);
            let (id,anchor)=w.swim.active[0];
            assert!((w.swim.requests[0][2]+1.045-3.06).abs()<0.001);
            assert!((anchor[2]+1.045-4.06).abs()<0.005);
            w.swim.not_yet=true;
            s.tick(&mut r,&mut w,pool_a(),14,50+delay,1);
            assert_eq!((s.count(),s.visible(),w.count("remove")),(1,0,0));
            w.swim.not_yet=false;
            s.tick(&mut r,&mut w,pool_a(),14,145,1);
            w.edit(id).p[0]+=0.24;
            s.tick(&mut r,&mut w,pool_a(),14,250,1);
            assert_eq!(s.visible(),0);
            s.tick(&mut r,&mut w,pool_a(),14,300,1);
            assert_eq!((s.visible(),w.count("show")),(1,1));
        }
    }
    #[test]
    fn swimmers_wrong_or_absent_lift_never_starts_a_task(){
        for (dz,dx) in [(0.,0.),(2.,0.),(f32::NAN,0.),(1.,1.1)]{
            let (_,w,s)=start(dz,dx);
            assert_eq!((s.count(),w.count("swim"),w.count("show"),w.count("remove")),(0,0,0,1));
        }
    }
    #[test]
    fn swimmers_do_not_move_the_water_vacancy_query_down_a_metre(){
        let (mut r,mut w,mut s)=(Room::default(),Mock::default(),Pool::default());
        for (id,x,y) in [(c"SW-A1",16.4,72.9),(c"SW-A2",21.2,75.3),(c"SW-A3",16.4,77.7),
                         (c"SW-C1",-15.9,56.7),(c"SW-C2",-18.4,59.7)]{
            let p=[x,y,4.06-1.045];
            w.add(&Spot{id,p,at:p,role:Role::Ambient,yaw:0.,action:0,hours:(0,24),
                models:[1;2],dedicated:false},false);
        }
        // No other basins are within range here.
        let p=Player{p:[4.,64.,4.45],..pool_a()};
        for t in (0..1200).step_by(60){s.tick(&mut r,&mut w,p,13,t,6);}
        assert_eq!((w.attempts,w.count("show"),w.count("remove")),(0,0,0));
    }
    #[test]
    fn swimmers_corrected_lift_does_not_relax_the_visibility_guard(){
        let (mut r,mut w,mut s)=start(1.,0.);
        let id=w.swim.active[0].0;
        w.edit(id).p[2]=4.70-1.045;
        s.tick(&mut r,&mut w,pool_a(),14,100,1);
        assert_eq!((s.count(),s.visible(),w.count("remove")),(0,0,1));
        assert!(w.logs.contains(&c"swim root too high"));
    }
    #[test]
    fn swimmers_three_pool_a_actors_can_settle_without_concealing_their_count(){
        let (mut r,mut w,mut s)=(Room::default(),Mock::default(),Pool::default());
        for t in (0..2400).step_by(20){
            w.advance_swimmers(t);
            s.tick(&mut r,&mut w,pool_a(),14,t,6);
        }
        let pool_a=w.swim.active.iter().filter(|(id,p)|p[0]>0.&&p[0]<30.&&w.visible(*id)).count();
        assert_eq!(pool_a,3);
        assert!(w.swim.active.iter().all(|(_,q)|(q[2]+1.045-4.06).abs()<0.005));
    }
}

mod pool_b_entry {
    use super::*;
    #[test]fn still_water_gets_one_request_and_never_counts_as_a_swimmer(){
        let (mut r,mut w,mut s)=(Room::default(),Mock::default(),swimmers::Pool::default());
        let p=Player{p:[49.,85.,4.45],..approach(2)};
        for t in (0..4300).step_by(50){s.tick(&mut r,&mut w,p,13,t,2);}
        // Other pools may fill the vacated capacity. Check the two B actors individually.
        assert_eq!((s.visible(),w.count("show")),(0,0));
        assert_eq!(w.swim.goals.len(),2);
        for &(id,g,yaw) in &w.swim.goals {
            assert_eq!(w.actor(id).alive,Some(false));
            let q=w.actor(id).p;
            assert!(g[2]==4.30 && yaw.is_finite() && gap(g,q)<square(2.1));
            assert!((q[0]==53.6 && q[1]==73.2 && g[1]<q[1]) || (q[0]==59.2 && q[1]==72.4 && g[1]>q[1]));
        }
    }
    #[test]fn directed_start_still_requires_verified_continuous_movement(){
        for mode in 0..4{
            let (mut r,mut w,mut s)=(Room::default(),Mock::default(),swimmers::Pool::default());
            let base=if mode==1{u32::MAX-880}else{0};
            let mut p=Player{p:[49.,85.,4.45],..approach(2)};
            for n in 0..=36u32{
                if n==12{
                    if mode==2{p.p=[53.,71.,4.45]}
                    if mode==3{w.swim.not_yet=true}
                }
                s.tick(&mut r,&mut w,p,13,base.wrapping_add(n*50),1);
                assert_eq!(s.visible(),0);
            }
            if mode>=2 {assert!(w.swim.goals.is_empty());continue}
            assert_eq!(w.swim.goals.len(),1);
            let id=w.swim.goals[0].0;
            w.edit(id).p[1]-=0.22;
            s.tick(&mut r,&mut w,p,13,base.wrapping_add(1850),1);
            assert_eq!((s.visible(),w.count("show")),(1,1));
        }
    }
}

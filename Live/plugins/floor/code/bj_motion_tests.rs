#[test]
fn bj_dealer_stage_uses_only_own_visible_timeline(){
    use crate::display::DealerStroke::*;
    for tag in [b"09".as_slice(),b"T04".as_slice()] {
        let (mut w,_,mut shift,p,id)=dealer_ready(tag);
        let mut rig=DealerRig::default();
        let mut show=|cue,clock|{
            shift.perform_stage(&mut w,&mut rig,p,Some(tag),Some(3),cue,Some([clock,None]));
            (rig.calls.len(),rig.restored.len())
        };
        assert_eq!(show(Some((3,255)),None),(0,0)); // no launch from player action
        assert_eq!(show(None,Some((Opening,243))),(8,0));
        assert_eq!(show(Some((85,155)),Some((Turn,302))),(16,0));
        assert_eq!(show(None,Some((Draw,255))),(24,0));
        assert_eq!(show(None,Some((Gather,521))),(32,0));
        assert_eq!(show(Some((4,110)),Some((Gather,1001))),(32,8));
        assert_eq!(show(None,None),(32,8));
        assert!(rig.calls.iter().all(|x|x.0==id));
    }
}

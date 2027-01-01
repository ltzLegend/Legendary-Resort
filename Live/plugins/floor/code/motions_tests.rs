#[test] fn chair_survey_covers_games_and_skips_rail_and_scenery(){
 assert_eq!(MARKS.len(),331);
 for (i,m) in MARKS.iter().enumerate(){
   assert!(m.yaw.is_finite()&&m.yaw.abs()<=std::f32::consts::PI);
   assert!(m.can_enter(m.foot));
   assert!(!m.can_enter([m.foot[0],m.foot[1],m.foot[2]-5.]));
   assert!(MARKS[..i].iter().all(|n|(m.foot[2]-n.foot[2]).abs()>2.||gap(m.foot,n.foot)>square(0.49)),
     "overlap {} {}",String::from_utf8_lossy(m.id),m.n);
 }
 for k in [b"13",b"14",b"15",b"16"]{
  for n in 1..=8{assert_eq!(mark(k,n).is_none(),n>6)}
 }
 assert!(mark(b"04",1).is_none());assert!(mark(b"09",3).is_some());
 assert!(mark(b"18S1",0).is_some());assert!(mark(b"B08",0).is_some());
}
#[test] fn tag_values_match_sdk_and_tracks_clear(){
 assert_eq!(tag(b"SKEL_HEAD"),0x5226);
 assert_eq!(tag(b"SKEL_R_FOREARM"),0xd3ab);
 for n in 1..=6{
   assert!(pose(n,0).is_none());assert!(pose(n,700).is_none());
   assert!(pose(n,158).is_some());
   for ms in 0..700{if let Some(p)=pose(n,ms){
     assert!(p.iter().flatten().all(|a|a.is_finite()&&a.abs()<=14.))
   }}
 }
}


#[test]fn delayed_tap_never_survives_back_actor_loss_or_stalls(){
 use crate::host::Key::{A,B};
 let m=mark(b"18S1",0).unwrap();
 let mut l=Lease::start(m,Id(44,88),0,true);
 assert_eq!(l.observe(80,true,true,true),Transition::Hold);
 assert_eq!(l.observe(425,true,true,true),Transition::Confirmed);
 for i in 0..4{
  l.tap=None;
  assert_eq!(l.key(540,Some(A),true,true),None);
  match i{
    0=>assert_eq!(l.key(643,Some(B),true,true),Some(B)),
    1=>assert_eq!(l.key(763,None,true,false),None),
    2=>assert_eq!(l.key(723,None,false,true),None),
    _=>assert_eq!(l.key(850,None,true,true),None),
  }
  assert_eq!(l.tap,None);assert_eq!(l.key(890,None,true,true),None);
 }
 assert_eq!(l.key(u32::MAX-61,Some(A),true,true),None);
 assert_eq!(l.key(101,None,true,true),Some(A));
 assert_eq!(l.observe(402,false,false,false),Transition::Hold);
 assert!(!l.accepting());assert_eq!(l.observe(643,false,false,false),Transition::Lost);
 assert_eq!(l.phase,Phase::WalkUp);
 assert!(l.accepting(),"a stopped seat must not permanently swallow the player's commands");
 assert_eq!(l.key(656,None,true,true),None);
 assert_eq!(l.key(675,Some(A),false,true),Some(A))
}
#[test]fn player_and_dealer_cues_follow_public_state_changes(){
 let ready=Trace{state:1,table:true,..Trace::default()};
 let mut playing=Trace{state:2,cards:2,chips:100,..ready};
 let finish=Trace{state:4,..playing};
 assert_eq!(ready.cue(ready,true),0);
 assert_eq!(ready.cue(playing,true),3);
 assert_eq!(ready.cue(Trace{chips:10,..ready},true),2);
 assert_eq!(playing.cue(finish,true),6);
 playing.cards=3;assert_eq!(Trace{cards:2,..playing}.cue(playing,true),4);
 assert_eq!(Trace{state:3,..ready}.cue(finish,false),5);
 assert_eq!(Trace{state:4,reels:true,..ready}.cue(Trace{state:3,..ready},true),1);
}

#[test]fn feature_starts_with_one_tap_and_never_repeats_it_on_free_spins(){
 let ready=Trace{state:1,reels:true,..Trace::default()};
 let bonus=Trace{state:2,..ready};let reveal=Trace{state:3,..ready};
 assert_eq!(ready.cue(bonus,true),1);assert_eq!(bonus.cue(bonus,true),0);
 assert_eq!(bonus.cue(reveal,false),0);assert_eq!(bonus.cue(reveal,true),0);
}

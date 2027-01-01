use super::*;
fn guest(p:V)->Player{Player{who:Id(823,13),p,can_talk:true,f:[0.,1.]}}
fn funds(p:Player)->economy::Session{
    let mut f=economy::Session::default();f.attach(p.who);
    f.exchange(p.who,f.view(p.who).unwrap(),chips::Exchange::Buy(500000)).unwrap();f
}
#[test]fn all_positions_use_correct_game_and_account(){
    let mut sessions=0;
    for (k,a) in PLACES.iter().enumerate(){
        let mut p=guest(a.feet);let mut f=funds(p);let mut q=EMPTY;
        let s=&FLOOR[a.site];assert!(s.min>0);assert!(a.n>0);
        assert_eq!(target(p),Some(a.site),"{k} {} pos {}",s.title.to_str().unwrap(),a.n);
        assert!(q.frame(&mut f,p,100,Cmd::Talk).is_some());assert!(!q.seated());
        q.frame(&mut f,p,220,Cmd::Talk);assert!(q.seated());assert_eq!(q.place,Some(k));
        q.frame(&mut f,p,250,Cmd::None);assert!(q.seated());
        p.p[2]+=5.;q.frame(&mut f,p,260,Cmd::None);assert!(!q.seated());assert_eq!(q.place,None);
        let v=f.view(p.who).unwrap();assert_eq!(v.redeemable,500000);assert_eq!(f.purse(false).balance(),Some(5000));
        q.frame(&mut f,p,300,Cmd::None);assert_eq!(v,f.view(p.who).unwrap());
        sessions+=1;
    }
    assert_eq!(sessions,117);
}
#[test]fn each_table_prompt_reaches_a_real_position_then_releases(){
    let mut count=0;
    for (i,s) in FLOOR.iter().enumerate().filter(|(_,s)|s.min>0){
        let mut p=guest(s.at);let mut f=funds(p);let mut q=EMPTY;
        q.frame(&mut f,p,101,Cmd::None);q.frame(&mut f,p,210,Cmd::Talk);
        let pos=PLACES[q.place.unwrap()];assert_eq!(pos.site,i);
        p.p=pos.feet;q.frame(&mut f,p,256,Cmd::None);assert!(q.at_place&&q.seated());
        p.p[0]+=1.25;q.frame(&mut f,p,268,Cmd::None);assert!(!q.seated());
        assert_eq!(f.view(p.who).unwrap().redeemable,500000);count+=1;
    }
    assert_eq!(count,23);
}
/// He stands behind a taken chair and asks: the free one beside it is his (31 December 2026: the table let him stand there without a word). With every chair taken he is told so for a while, and
/// none of his chips are kept.
#[test]fn a_taken_chair_sends_him_to_the_free_one_beside_it(){
    let mut p=guest(PLACES[0].feet);let site=PLACES[0].site;let all:Vec<V>=PLACES.iter().filter(|a|a.site==site).map(|a|a.feet).collect();
    let mut f=funds(p);let v=f.view(p.who).unwrap();let mut q=EMPTY;
    q.frame(&mut f,p,100,Cmd::None);
    let b=q.on_floor(&mut f,p,115,Cmd::Talk,None,&all).unwrap();
    assert_eq!(b.line,c"Every seat here is taken");assert!(!q.seated());assert_eq!(v,f.view(p.who).unwrap());
    assert_eq!(q.on_floor(&mut f,p,900,Cmd::None,None,&[]).unwrap().line,c"Every seat here is taken");
    assert!(q.on_floor(&mut f,p,2700,Cmd::None,None,&[]).unwrap().keys.to_bytes().ends_with(b"Join"));
    q.on_floor(&mut f,p,2800,Cmd::Talk,None,&[PLACES[0].feet]);
    let k=q.place.unwrap();assert!(q.seated()&&k!=0&&PLACES[k].site==site,"{k}");
    assert!(PLACES.iter().enumerate().all(|(i,a)|i==0||a.site!=site||gap(a.feet,p.p)>=gap(PLACES[k].feet,p.p)-1e-3));
    let mut q=EMPTY;p.p=PLACES[1].feet;let mut f=funds(p);
    q.frame(&mut f,p,3000,Cmd::None);
    q.on_floor(&mut f,p,3100,Cmd::Talk,None,&[PLACES[0].feet]);
    assert_eq!(q.place,Some(1));assert!(q.seated());
}
#[test]fn crossing_to_neighbor_does_not_reuse_a_join(){
    let mut p=guest(PLACES[0].feet);let mut f=funds(p);let mut q=EMPTY;
    q.frame(&mut f,p,100,Cmd::None);p.p=PLACES[1].feet;
    q.frame(&mut f,p,150,Cmd::Talk);assert!(!q.seated());
    q.frame(&mut f,p,180,Cmd::None);p.can_talk=false;
    q.frame(&mut f,p,220,Cmd::Talk);assert!(!q.seated());
    p.can_talk=true;q.frame(&mut f,p,250,Cmd::Talk);assert!(!q.seated());
}
#[test]fn rail_gap_and_non_player_poker_chairs_excluded(){
    for a in PLACES{
        let s=FLOOR[a.site].code;
        if s==b"04"{assert!(![10,11].contains(&a.n));}
        if [b"13",b"14",b"15",b"16"].iter().any(|k|s==**k){assert!((1..=6).contains(&a.n));}
    }
    for p in [[88.5965,-3.2549,7.03],[88.3421,-2.5409,7.03]]{assert_eq!(target(guest(p)),None);}
}
#[test]fn physical_button_trace_joins_and_plays_once_at_blackjack_09(){
    let a=PLACES.iter().find(|a|FLOOR[a.site].code==b"09" && a.n==3).unwrap();
    let mut p=guest(a.feet);let mut f=funds(p);let mut trial=EMPTY;
    let mut edges=pad::Edges::default();let mut time=800;
    for bits in [0,0,8,8,8,8,0,8,0,4,0,4,0,4,0,4,0,8,8,0]{
        let command=edges.sample(trial.ready(p),Some((bits,0,0)),Cmd::None);
        trial.frame(&mut f,p,time,command);time+=35;
    }
    assert!(trial.seated());assert!(f.purse(true).balance().unwrap()<5000);
    p.p[0]+=3.;trial.frame(&mut f,p,time,Cmd::None);assert!(!trial.seated());
    let v=f.view(p.who).unwrap();
    for dt in 1..32{trial.frame(&mut f,p,time+dt*30,Cmd::None);}
    assert_eq!(v,f.view(p.who).unwrap());assert_eq!(f.purse(false).balance(),Some(5000));
}
#[test]fn beside_the_guests_at_the_ultimate_table_he_gets_a_free_chair(){
    let site=FLOOR.iter().position(|s|s.code==b"16").unwrap();let n=|x:f32,d:f32,held:u8|pick(site,guest([x,d,7.03]),held,|_|false).map(|k|PLACES[k].n);
    // nobody there: the nearest, and behind a chair that very one
    assert_eq!(n(97.04,23.40,0),Some(2));
    // guests in 1, 2 and 6: he comes from the aisle, stands behind one of them, comes from the other end
    assert_eq!(n(96.14,24.61,0b100011),Some(4));assert!(matches!(n(97.04,23.60,0b100011),Some(3|4)));assert!(matches!(n(94.80,23.30,0b100011),Some(5|4)));
    // never a chair that somebody has
    for i in 0..40{let a=i as f32*0.157;if let Some(q)=n(96.14+1.9*a.cos(),22.47+1.9*a.sin(),0b100011){assert!(matches!(q,3|4|5),"{q}")}}
    assert_eq!(pick(site,guest([96.14,24.61,7.03]),0b111111,|_|false),None);
}

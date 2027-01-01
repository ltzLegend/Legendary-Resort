fn at_dealer()->(Mock,Room,Player,Id) {
    let (mut w,mut r,p,id)=staffed(index_of(c"HL04"),true);
    w.funds=Some(demo());
    let mut last=c"";
    for (i,c) in [Cmd::None,Cmd::Talk,Cmd::Next,Cmd::Next,Cmd::Next].into_iter().enumerate() {
        last=r.frame(&mut w,p,19,i as u32*100,c).unwrap().line;
    }
    assert_eq!(last,c"Buy value chips at the table");
    assert_eq!(r.frame(&mut w,p,19,500,Cmd::Talk).unwrap().line,c"Buy $100 in chips");
    (w,r,p,id)
}
#[test]fn dealer_only_takes_confirmed_buys_and_presents_one_exact_mix(){
    let (mut w,mut r,p,id)=at_dealer();
    assert_eq!(r.frame(&mut w,p,19,610,Cmd::Next).unwrap().line,c"Buy $500 in chips");
    r.frame(&mut w,p,19,720,Cmd::Talk);
    assert_eq!(w.funds.as_ref().unwrap().cash.calls,0);
    assert_eq!(r.frame(&mut w,p,19,830,Cmd::Talk).unwrap().line,c"Value chips issued.");
    for t in [940,1050,1160]{r.frame(&mut w,p,19,t,Cmd::Talk);}
    let d=w.funds.as_ref().unwrap();
    assert_eq!((d.cash.calls,d.cash.cents),(1,550_000));
    assert_eq!(w.issues,vec![(id,c"HL04",d.account().view(),tray::Pack::issue(50_000).unwrap())]);
    let (mut cage,mut room,guest,_)=staffed(index_of(c"C03"),true);
    cage.funds=w.funds;
    for (i,c) in [Cmd::None,Cmd::Talk,Cmd::Next,Cmd::Next,Cmd::Next,Cmd::Next,Cmd::Next,Cmd::Talk,Cmd::Talk].into_iter().enumerate(){
        room.frame(&mut cage,guest,19,i as u32*110,c);
    }
    let d=cage.funds.unwrap();
    assert_eq!((d.cash.calls,d.cash.cents,d.account().view().redeemable),(2,600_000,0));
    assert!(cage.issues.is_empty());
}
#[test]fn dealer_does_not_offer_redemption(){
    let (mut w,mut r,p,_)=at_dealer();
    let mut last=c"";
    for i in 1..=5{
        last=r.frame(&mut w,p,19,500+i*110,Cmd::Next).unwrap().line;
        assert_ne!(last,c"Cash in all value chips");
    }
    assert_eq!(last,c"Leave the table");
    r.frame(&mut w,p,19,1180,Cmd::Talk);
    assert!(w.issues.is_empty());
    assert_eq!(w.funds.unwrap().cash.calls,0);
}
#[test]fn dealer_loses_confirmation_on_exit_and_attention_loss(){
    for mode in 0..6{
        let (mut w,mut r,p,id)=at_dealer();
        r.frame(&mut w,p,19,610,Cmd::Talk);
        let mut q=p;
        match mode {
            0=>q.f=[0.,-1.],1=>q.p[0]+=0.85,2=>q.can_talk=false,
            3=>q.who=Id(72,8),4=>w.edit(id).visible=false,_=>{}
        }
        let t=if mode==5{13_000}else{740};
        r.frame(&mut w,q,19,t,Cmd::Talk);
        w.edit(id).visible=true;
        r.frame(&mut w,p,19,t+140,Cmd::Talk);
        assert!(w.issues.is_empty());
        assert_eq!(w.funds.unwrap().cash.calls,0);
    }
}
#[test]fn uncertain_dealer_charge_never_spawns_chips(){
    let (mut w,mut r,p,_)=at_dealer();
    w.funds.as_mut().unwrap().cash.lost=true;
    r.frame(&mut w,p,19,630,Cmd::Talk);
    let bar=r.frame(&mut w,p,19,760,Cmd::Talk).unwrap();
    assert_eq!(bar.line,c"Exchange under review. Do not retry.");
    assert!(w.issues.is_empty());
    assert!(w.funds.unwrap().store.row.pending().is_some());
}
#[test]fn cashier_presets_match_all_issued_trays(){
    for (index,n) in [10000,50000,100000,200000,500000].into_iter().enumerate(){
        let (mut w,mut r,p,id)=staffed(index_of(c"C01"),true);
        w.funds=Some(demo());
        r.frame(&mut w,p,18,0,Cmd::None);
        r.frame(&mut w,p,18,100,Cmd::Talk);
        for i in 0..index{r.frame(&mut w,p,18,200+i as u32*100,Cmd::Next);}
        r.frame(&mut w,p,18,900,Cmd::Talk);
        r.frame(&mut w,p,18,1000,Cmd::Talk);
        let d=w.funds.as_ref().unwrap();
        assert_eq!(w.issues,vec![(id,c"C01",d.account().view(),tray::Pack::issue(n).unwrap())]);
        assert_eq!(w.issues[0].3.total(),Some(n));
    }
}
/// He is lent to his table while somebody plays there: told once, reminded now and then, and let go once.
#[test]
fn the_rooms_own_man_is_lent_to_the_upstairs_wheel_and_given_back(){
    let (mut w,mut r,p,id)=staffed(index_of(c"HL04"),true);let mut shift=crate::dealers::Shift::default();
    let man=r.croupier(&w,p);assert_eq!(man.map(|m|m.0),Some(id));
    let stands=|w:&Mock|w.count("stand");
    for k in 0..20{shift.borrow(&mut w,man,1000+k*16);}
    assert_eq!(shift.held(),Some(id));assert_eq!(shift.lent(),Some(id));let once=stands(&w);
    shift.borrow(&mut w,man,6000);assert_eq!(stands(&w),once+1);
    r.lent=shift.lent();let before=w.events.len();for k in 0..400{r.next(&mut w,p,20,7000+k*150)}
    assert!(w.events[before..].iter().all(|e|e.0!=id),"his post left him alone");
    shift.borrow(&mut w,None,70_000);assert_eq!(shift.held(),None);assert_eq!(stands(&w),once+2);r.lent=shift.lent();assert!(r.lent.is_none());
}

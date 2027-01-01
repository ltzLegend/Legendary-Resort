use crate::chips::{Account, Cash, Colour as Paint, Error, Exchange::*, Intent, Receipt, Record, Stake::*, Store, Wheel, exchange, reconcile, snapshot};
#[derive(Copy,Clone)]
struct Log {row:Record, fail_prepare:bool, fail_commit:bool}
impl Store for Log {
    fn read(&self,key:u64)->Option<Record>{
        (key==77).then_some(self.row)
    }
    fn compare_swap(&mut self,old:Record,new:Record)->bool{
        if old!=self.row || (new.pending().is_some() && self.fail_prepare)
            || (old.pending().is_some() && self.fail_commit) {return false}
        self.row=new;true
    }
}
struct Wallet {cents:u64,calls:u32,lost:bool}
impl Cash for Wallet{
    fn apply(&mut self,job:Intent)->Receipt{
        assert_eq!(job.owner,77);self.calls+=1;
        let Some(n)=(match job.exchange{Buy(n)=>self.cents.checked_sub(n),Redeem(n)=>self.cents.checked_add(n)})
            else{return Receipt::Rejected};
        self.cents=n;
        if self.lost{Receipt::Unknown}else{Receipt::Applied}
    }
}
struct Demo{actor:Id,store:Log,cash:Wallet}
fn demo()->Demo{
    Demo{actor:ME,store:Log{row:Record::new(77).unwrap(),fail_prepare:false,fail_commit:false},
        cash:Wallet{cents:600_000,calls:0,lost:false}}
}
impl Demo{
    fn change(&mut self,e:chips::Exchange)->Result<chips::View,Error>{
        let v=snapshot(&self.store,77)?;
        exchange(&mut self.store,&mut self.cash,v,e)
    }
    fn account(&self)->Account{*self.store.row.account().unwrap()}
}
#[test]fn cage_all_windows_purchase_then_redeem(){
    for post in [c"C01",c"C02",c"C03"]{
        let (mut w,mut r,p,id)=staffed(index_of(post),true);
        w.funds=Some(demo());
        let mut t=0;
        let mut press=|button:Cmd,w:&mut Mock|{
            t+=130;
            r.frame(w,p,20,t,button).unwrap().line
        };
        press(Cmd::Talk,&mut w); // no action from a cold button
        assert_eq!(press(Cmd::Talk,&mut w),c"Buy $100 in chips");
        assert_eq!(press(Cmd::Next,&mut w),c"Buy $500 in chips");
        assert_eq!(press(Cmd::Talk,&mut w),c"Exchange $500 for chips?");
        assert_eq!(w.funds.as_ref().unwrap().cash.calls,0);
        assert_eq!(press(Cmd::Talk,&mut w),c"Value chips issued.");
        assert_eq!(w.funds.as_ref().unwrap().cash.cents,550_000);
        assert_eq!(w.funds.as_ref().unwrap().account().view().redeemable,50_000);
        press(Cmd::Talk,&mut w);press(Cmd::Talk,&mut w);
        for _ in 0..5{press(Cmd::Next,&mut w);}
        assert_eq!(press(Cmd::Talk,&mut w),c"Redeem the total shown?");
        assert_eq!(press(Cmd::Talk,&mut w),c"Value chips redeemed.");
        press(Cmd::Talk,&mut w);
        let d=w.funds.unwrap();
        assert_eq!(d.cash.cents,600_000);
        assert_eq!(d.cash.calls,2);
        assert_eq!(d.account().view().redeemable,0);
        assert!(w.events.contains(&(id,"face")));
    }
}
#[test]fn cage_visibility_distance_and_aborted_sessions(){
    for action in 0..10 {
        let i=index_of(c"C02");
        let (mut w,mut r,p,id)=staffed(i,true);w.funds=Some(demo());
        for (t,c) in [(0,Cmd::None),(200,Cmd::Talk),(400,Cmd::Talk)]{r.frame(&mut w,p,12,t,c).unwrap();}
        let mut q=p;
        match action{
            0=>q.p[0]=101.86, 1=>q.f=[-1.,0.], 2=>q.can_talk=false, 3=>q.p[2]+=5.,
            4=>q.p[0]=106.,5=>q.who=Id(8,9),6=>w.edit(id).visible=false,
            7=>r.reset(),8=>{r.frame(&mut w,p,12,450,Cmd::Next);},_=>{}
        }
        let now=if action==9{13_000}else{500};
        r.frame(&mut w,q,12,now,Cmd::Talk);w.edit(id).visible=true;
        if action!=8{r.frame(&mut w,p,12,now+200,Cmd::Talk);}
        assert_eq!(w.funds.unwrap().cash.calls,0,"case {action}");
    }
}
#[test]fn cage_does_not_handle_unknown_players_or_passersby(){
    let i=index_of(c"C02");
    let (mut w,mut r,p,_)=staffed(i,true);
    r.frame(&mut w,p,11,100,Cmd::None);
    assert_eq!(r.frame(&mut w,p,11,220,Cmd::Talk).unwrap().line,c"Cash service is offline.");
    let (mut w,mut r,p,id)=staffed(i,true);w.funds=Some(demo());
    r.slots[i].own=false;w.edit(id).animation=Some(SPOTS[i].action);
    assert!(r.frame(&mut w,p,12,10,Cmd::Talk).is_none());
    assert!(r.frame(&mut w,p,12,20,Cmd::Talk).is_none());
    assert_eq!(w.funds.unwrap().cash.calls,0);
}
#[test]fn cage_upper_and_lower_floors(){
    let mut route=route::Route::default();
    assert!(!route.begin(5,[66.25,2.35,12.03]));
    for x in [3.,47.2]{
        assert!(route.begin(5,[x,14.,7.03]));
        assert_eq!(route.guide([x,14.,7.03],[1.,0.]).unwrap().0,c"Ahead to the cashier line");
        assert!(route.guide([98.90,14.,7.03],[1.,0.]).is_none());
    }
}
#[test]fn cage_staff_coverage(){
    for hour in [1,8,13,21] {
        let i=index_of(c"C02");
        let p=Player{p:[98.6,14.,7.03],..approach(i)};
        let(mut r,mut w)=(Room::default(),Mock::default());
        for tick in 0..500 {
            r.next(&mut w,p,hour,tick*100);
            assert!(r.slots.iter().filter(|s|s.own).count()<=MAX);
        }
        for name in [c"C02",c"C03",c"C01"]{
            let k=index_of(name);
            assert_eq!(r.slots[k].own,on_duty(&SPOTS[k],hour),"{hour} {name:?}");
        }
    }
}
#[test]fn chips_half_dollars_display_and_rack_total(){
    assert_eq!(core::ffi::CStr::from_bytes_until_nul(&cashier::display(125_050)).unwrap(),c"VALUE CHIPS   $1,250.50");
    assert_eq!(core::ffi::CStr::from_bytes_until_nul(&cashier::display(chips::LIMIT)).unwrap(),c"VALUE CHIPS   $1,000,000,000");
    let mut d=demo();d.cash.cents=chips::LIMIT;
    for n in 1..=1250{
        let v=d.change(Buy(n*50)).unwrap();
        let total:u64=d.account().rack().into_iter().zip(chips::DENOMINATIONS).map(|(q,f)|q*f).sum();
        assert_eq!(total,v.redeemable);
        assert_eq!(total+d.cash.cents,chips::LIMIT);
    }
}
#[test]fn chips_validate_amount_funds_and_snapshot(){
    let mut d=demo();
    let original=d.account().view();
    assert_eq!(d.change(Buy(0)),Err(Error::Invalid));
    assert_eq!(d.change(Buy(101)),Err(Error::Invalid));
    assert_eq!(d.change(Redeem(100)),Err(Error::Insufficient));
    assert_eq!(d.change(Buy(chips::LIMIT+50)),Err(Error::Limit));
    assert_eq!(d.cash.calls,0);
    assert_eq!(d.change(Buy(600_050)),Err(Error::Declined));
    assert_eq!(exchange(&mut d.store,&mut d.cash,original,Buy(100)),Err(Error::Stale));
    assert_eq!(d.cash.calls,1);
    assert_eq!(d.account().view().redeemable,0);
    assert_eq!(snapshot(&d.store,78),Err(Error::Unavailable));
}
#[test]fn chips_crash_after_debit_and_uncertain_credit(){
    let mut d=demo();d.store.fail_prepare=true;
    assert_eq!(d.change(Buy(10000)),Err(Error::Stale));assert_eq!(d.cash.calls,0);
    d.store.fail_prepare=false;d.store.fail_commit=true;
    assert_eq!(d.change(Buy(10000)),Err(Error::Pending));assert_eq!(d.cash.calls,1);
    d.store.fail_commit=false;
    let pending=d.store.row.pending().unwrap();
    assert_eq!(d.change(Buy(10000)),Err(Error::Pending));
    assert_eq!(reconcile(&mut d.store,pending,Receipt::Applied).unwrap().redeemable,10000);
    assert_eq!(reconcile(&mut d.store,pending,Receipt::Applied),Err(Error::Stale));
    d.cash.lost=true;
    assert_eq!(d.change(Redeem(10000)),Err(Error::Pending));
    let pending=d.store.row.pending().unwrap();
    assert_eq!(d.change(Redeem(10000)),Err(Error::Pending));
    assert_eq!(reconcile(&mut d.store,pending,Receipt::Applied).unwrap().redeemable,0);
    assert_eq!((d.cash.calls,d.cash.cents),(2,600000));
}
#[test]fn chips_double_and_single_zero_do_not_share_colour(){
    let mut d=demo();let v=d.change(Buy(50000)).unwrap();
    let assign=Wheel{table:1,colour:Paint::Aqua,unit:500,count:100};
    chips::assign(&mut d.store,v,assign).unwrap();
    assert_eq!(d.change(Redeem(500)),Err(Error::Insufficient));
    let v=d.account().view();
    assert_eq!(chips::reserve(&mut d.store,v,2,Colour(1)),Err(Error::WrongTable));
    let bet=chips::reserve(&mut d.store,v,1,Colour(10)).unwrap();
    assert_eq!(d.change(Buy(100)),Err(Error::Busy));
    assert_eq!(chips::settle(&mut d.store,77,bet,Value(100)),Err(Error::Invalid));
    chips::settle(&mut d.store,77,bet,Colour(20)).unwrap();
    let v=d.account().view();
    assert_eq!(chips::colour_up(&mut d.store,v,2),Err(Error::WrongTable));
    chips::colour_up(&mut d.store,v,1).unwrap();
    d.change(Redeem(55000)).unwrap();
    assert_eq!((d.cash.calls,d.cash.cents),(2,605_000));
}
#[test]fn chips_blackjack_return_and_duplicate_results(){
    let mut d=demo();
    let mut v=d.change(Buy(10000)).unwrap();
    for gross in [10000,25000,0]{
        let bet=chips::reserve(&mut d.store,v,12,Value(10000)).unwrap();
        assert_eq!(d.change(Redeem(100)),Err(Error::Busy));
        assert_eq!(chips::settle(&mut d.store,88,bet,Value(1)),Err(Error::Stale));
        chips::settle(&mut d.store,77,bet,Value(gross)).unwrap();
        assert_eq!(chips::settle(&mut d.store,77,bet,Value(gross)),Err(Error::Stale));
        v=d.account().view()
    }
    assert_eq!(v.redeemable,15000);
    d.change(Redeem(15000)).unwrap();assert_eq!(d.cash.cents,605000);
}

fn reload(d:&mut Demo){
    let bytes=d.store.row.encode();
    let row=Record::decode(77,&bytes).unwrap();
    assert_eq!(row,d.store.row);
    d.store.row=row;
}
#[test]fn chips_restart_before_receipt_does_not_reapply_cash(){
    let mut d=demo();
    reload(&mut d);
    d.cash.lost=true;
    assert_eq!(d.change(Buy(50_000)),Err(Error::Pending));
    reload(&mut d);
    let intent=d.store.row.pending().unwrap();
    assert_eq!(reconcile(&mut d.store,intent,Receipt::Unknown),Err(Error::Pending));
    assert_eq!(d.change(Buy(50_000)),Err(Error::Pending));
    let v=reconcile(&mut d.store,intent,Receipt::Applied).unwrap();
    assert_eq!((v.redeemable,d.cash.cents,d.cash.calls),(50_000,550_000,1));
    reload(&mut d);
    assert_eq!(reconcile(&mut d.store,intent,Receipt::Applied),Err(Error::Stale));
    d.cash.lost=false;
    assert_eq!(d.change(Redeem(12_500)).unwrap().redeemable,37_500);
    assert_eq!(d.cash.cents,562_500);
}
#[test]fn chips_round_trip_each_colour_all_in_and_loss(){
    for colour in [Paint::White,Paint::Orange,Paint::Salmon,Paint::Blue,Paint::Green,Paint::Aqua]{
        let mut d=demo();
        let v=d.change(Buy(10_000)).unwrap();
        chips::assign(&mut d.store,v,Wheel{table:99,colour,unit:500,count:20}).unwrap();
        reload(&mut d);
        let v=d.account().view();
        let b=chips::reserve(&mut d.store,v,99,Colour(20)).unwrap();
        reload(&mut d);
        assert_eq!(d.account().wager(),Some(b));
        chips::settle(&mut d.store,77,b,Colour(0)).unwrap();
        reload(&mut d);
        let v=d.account().view();
        chips::colour_up(&mut d.store,v,99).unwrap();
        assert_eq!(d.account().view().redeemable,0);
        assert_eq!(d.cash.calls,1);
    }
}
#[test]fn chips_restore_checks_owner_length_version_and_reserved_fields(){
    let mut d=demo();let v=d.change(Buy(12_500)).unwrap();
    let b=chips::reserve(&mut d.store,v,44,Value(500)).unwrap();
    reload(&mut d);
    let buf=d.store.row.encode();
    assert_eq!(Record::decode(78,&buf),Err(Error::Invalid));
    for j in 0..buf.len(){assert_eq!(Record::decode(77,&buf[..j]),Err(Error::Invalid))}
    for j in [0,7,24,40,72,95] {
        let mut bad=buf;bad[j]=255;
        assert!(Record::decode(77,&bad).is_err());
    }
    chips::settle(&mut d.store,77,b,b.stake).unwrap();
    reload(&mut d);
    assert_eq!(d.account().view().redeemable,12_500);
}
#[test]fn cage_changed_balance_requires_new_confirmation(){
    let (mut w,mut r,p,_)=staffed(index_of(c"C02"),true);
    w.funds=Some(demo());
    for (t,c) in [(0,Cmd::None),(200,Cmd::Talk),(400,Cmd::Talk)]{r.frame(&mut w,p,12,t,c).unwrap();}
    w.funds.as_mut().unwrap().change(Buy(500)).unwrap();
    let bar=r.frame(&mut w,p,12,600,Cmd::Talk).unwrap();
    assert_eq!(bar.line,c"Balance changed. Review it again.");
    assert_eq!(w.funds.unwrap().cash.calls,1);
}


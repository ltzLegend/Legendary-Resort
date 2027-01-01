fn session(n:u64)->(Session,Id,View){
    let mut s=Session::default();let a=Id(41,2);s.attach(a);
    let v=s.exchange(a,s.view(a).unwrap(),Exchange::Buy(n)).unwrap();
    (s,a,v)
}
#[test]fn checking_pay_once_across_cash_chips_and_winnings(){
    let (mut s,a,v)=session(10_050);
    let before=s.statement(a).bank;
    assert_eq!(before.savings,Some(750_000));
    s.enter().unwrap();
    assert_eq!(s.deposit(a,v,250_000),Err(Error::Busy));
    assert!(s.purse(true).take(20));
    assert!(s.purse(true).pay(50));
    s.exit().unwrap();
    assert_eq!(s.deposit(a,v,250_000),Err(Error::Stale));
    let v=s.view(a).unwrap();
    assert_eq!(s.deposit(a,v,249_900),Err(Error::Stale));
    assert_eq!(s.deposit(Id(20,20),v,250_000),Err(Error::Unavailable));
    let cash=s.pocket();
    let out=s.deposit(a,v,250_000).unwrap();
    assert_eq!(out.redeemable,50);
    assert_eq!(s.statement(a).bank,Accounts{checking:Some(263_000),savings:before.savings});
    assert_eq!(s.deposit(a,v,250_000),Err(Error::Stale));
    assert_eq!(s.deposit(a,out,263_000),Err(Error::Insufficient));
    assert_eq!(s.pocket(),cash);
    assert!(!s.purse(false).take(10_001));
    assert_eq!(s.statement(a).bank.checking,Some(263_000));
    assert_eq!(s.statement(a).vouchers,None);
}
#[test]fn unavailable_bank_does_not_affect_pocket(){
    let (mut s,a,v)=session(20_000);s.trial.checking=None;
    assert_eq!(s.deposit(a,v,0),Err(Error::Unavailable));
    assert_eq!(s.exchange(a,v,Exchange::Redeem(20_000)).unwrap().redeemable,0);
    assert_eq!(s.pocket(),1_000_000);
    assert_eq!(bank_cents(-1),None);assert_eq!(bank_cents(0),Some(0));
    assert_eq!(bank_cents(i64::MAX),None);
    assert!(!Checking(&mut s.trial).take(1));
}
#[test]fn checking_limits_and_chip_dust(){
    assert_eq!(quote(99,Some(0)),Err(Error::Insufficient));
    assert_eq!(quote(DEPOSIT_MAX+99,Some(0)),Ok(DEPOSIT_MAX));
    assert_eq!(quote(DEPOSIT_MAX+100,Some(0)),Err(Error::Limit));
    assert_eq!(quote(100,Some(chips::LIMIT)),Err(Error::Limit));
    assert_eq!(quote(10_000,Some(99)),Err(Error::Invalid));
    assert_eq!(quote(10_000,Some(u64::MAX-15)),Err(Error::Limit));
    assert_eq!(quote(10_000,None),Err(Error::Unavailable));
}
struct Probe{total:i64,writes:u32,delay:usize,accepted:bool,credit:i64}
impl Bank for Probe{
    fn balance(&mut self)->Option<i64>{
        if self.writes==0{return Some(self.total)}
        if self.delay!=0{self.delay-=1;return Some(self.total)}
        Some(self.total+self.credit)
    }
    fn take(&mut self,_:u32)->bool{panic!("bank withdrawal")}
    fn pay(&mut self,n:u32)->bool{assert_eq!(n,100);self.writes+=1;self.accepted}
}
#[test]fn checking_reject_delay_uncertainty_and_player_switch(){
    for (delay,ok,delta,stop,expected) in [
        (0,true,100,99,Ok(())),(8,true,100,99,Ok(())),
        (9,true,100,99,Err(Error::Pending)),(0,false,0,99,Err(Error::Declined)),
        (0,false,100,99,Err(Error::Pending)),(0,true,91,99,Err(Error::Pending)),
        (0,true,100,1,Err(Error::Pending)),(0,true,100,0,Err(Error::Declined)),
    ]{
        let (mut s,_,v)=session(10_000);let store=s.store.as_mut().unwrap();
        let mut probe=Probe{total:5,writes:0,delay,accepted:ok,credit:delta};
        let mut j=0;
        let result=remit(store,v,500,&mut probe,|_|{j+=1;j!=stop+1});
        assert_eq!(result.map(|_|()),expected);
        assert!(remit(store,v,500,&mut probe,|_|true).is_err());
        assert_eq!(probe.writes,if stop==0{0}else{1});
        match expected{
            Ok(())=>assert_eq!(chips::snapshot(store,v.owner).unwrap().redeemable,0),
            Err(Error::Pending)=>assert_eq!(chips::snapshot(store,v.owner),Err(Error::Pending)),
            _=>assert_eq!(chips::snapshot(store,v.owner).unwrap().redeemable,10_000),
        }
    }
}
#[test]fn checking_is_per_character(){
    let (mut s,a,v)=session(10_000);s.deposit(a,v,250_000).unwrap();
    let a2=Id(7,8);s.attach(a2);
    assert_eq!(s.statement(a).bank,Accounts::default());assert_eq!(s.statement(a2).bank.checking,Some(250_000));
    assert_eq!(s.view(a2).unwrap().redeemable,0);assert!(s.deposit(a2,v,250_000).is_err());
}

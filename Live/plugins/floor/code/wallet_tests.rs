#[test]fn all_three_cashiers_deposit_cancel_and_confirm(){
    for post in [c"C01",c"C02",c"C03"]{
        let (mut w,mut r,p,_)=staffed(index_of(post),true);
        let mut s=economy::Session::default();s.attach(p.who);w.teller=Some(s);
        let mut t=0;
        let mut press=|cmd:Cmd,w:&mut Mock|{t+=150;r.frame(w,p,20,t,cmd).unwrap().line};
        press(Cmd::None,&mut w);
        for _ in 0..3{press(Cmd::Talk,&mut w);}
        assert_eq!(w.teller.as_ref().unwrap().pocket(),990_000);
        press(Cmd::Talk,&mut w);press(Cmd::Talk,&mut w);
        for _ in 0..5{press(Cmd::Next,&mut w);}
        assert_eq!(press(Cmd::Next,&mut w),c"Deposit chips to Buck Me");
        assert_eq!(press(Cmd::Talk,&mut w),c"Deposit to Buck Me checking?");
        assert_eq!(press(Cmd::Next,&mut w),c"Deposit chips to Buck Me");
        assert_eq!(w.statement(p.who).bank.checking,Some(250_000));
        press(Cmd::Talk,&mut w);
        assert_eq!(press(Cmd::Talk,&mut w),c"Deposited to Buck Me checking.");
        press(Cmd::Talk,&mut w);
        assert_eq!(w.chip_view(p.who).unwrap().redeemable,0);
        assert_eq!(w.statement(p.who).bank.checking,Some(260_000));
        assert_eq!(w.statement(p.who).bank.savings,Some(750_000));
        assert_eq!(w.teller.as_ref().unwrap().pocket(),990_000);
    }
}
#[test]fn wallet_format_does_not_round_or_cap(){
    for (n,s) in [(0,c"$0"),(1,c"$0.01"),(50,c"$0.50"),(100_005,c"$1,000.05"),(u64::MAX,c"$184,467,440,737,095,516.15")]{
        assert_eq!(CStr::from_bytes_until_nul(&cashier::price(n)).unwrap(),s);
    }
}

// Use one simulated player, wallet and table host from buy-in through cash-out.
use super::*;

#[test]
fn one_visit_cage_bj_bar_private_bj_bar_redemption_and_checking() {
    let mut p = Player { who: Id(313,33), p: [0.;3], can_talk: true, f: [0.,1.] };
    let mut f = economy::Session::default();
    let mut t = EMPTY;
    f.attach(p.who);
    let start = f.view(p.who).unwrap();
    f.exchange(p.who,start,chips::Exchange::Buy(100_000)).unwrap();
    assert_eq!(f.purse(false).balance(),Some(9_000));
    assert_eq!(f.view(p.who).unwrap().redeemable,100_000);
    for (round, code) in ["09","B02","T04","B01"].into_iter().enumerate() {
        let s = FLOOR.iter().find(|x| x.code == code.as_bytes()).unwrap();
        let table = s.min != 0;
        assert_eq!(table,matches!(code,"09"|"T04"));
        p.p = s.at;
        let mut now = 2_000 + round as u32 * 5_000;
        let cash = f.purse(false).balance().unwrap();
        let stack = f.view(p.who).unwrap().redeemable;
        let before = if table { (stack/100) as i64 } else { cash };
        // past the rows of the two side bets at the public blackjack table
        let past=if code=="09"{Cmd::Next}else{Cmd::None};for (n,c) in [Cmd::None,Cmd::Talk,Cmd::Talk,past,past,Cmd::Next,Cmd::Next,Cmd::Talk].into_iter().enumerate() {
            t.frame(&mut f,p,now,c);
            if n==0 {
                assert_eq!(f.view(p.who).unwrap().redeemable,stack);
                assert_eq!(f.purse(false).balance(),Some(cash));
            } else if n<7 { assert_eq!(f.purse(table).balance(),Some(before),"premature debit at {code}"); }
            now+=200;
        }
        let wager = before-f.purse(table).balance().unwrap();
        if table { assert_eq!(wager,s.min as i64,"{code}"); }
        else { assert!(wager>0,"{code}"); }
        p.p[0]+=4.;
        t.frame(&mut f,p,now+500,Cmd::None);
        assert!(!t.seated(),"{code}");
        let exit_cash = f.purse(false).balance().unwrap();
        let exit_chips = f.view(p.who).unwrap().redeemable;
        if table { assert_eq!(cash,exit_cash,"{code}"); }
        else { assert_eq!(stack,exit_chips,"{code}"); }
        t.frame(&mut f,p,now+900,Cmd::None);
        assert_eq!(f.purse(false).balance(),Some(exit_cash),"duplicate exit {code}");
        assert_eq!(f.view(p.who).unwrap().redeemable,exit_chips,"duplicate exit {code}");
    }
    let v = f.view(p.who).unwrap();
    let cash = f.purse(false).balance().unwrap();
    let op = chips::Exchange::Redeem(v.redeemable);
    f.exchange(p.who,v,op).unwrap();
    assert!(f.exchange(p.who,v,op).is_err());
    let after = cash + (v.redeemable/100) as i64;
    assert_eq!(f.purse(false).balance(),Some(after));
    let v = f.view(p.who).unwrap();
    let fresh = f.exchange(p.who,v,chips::Exchange::Buy(10_000)).unwrap();
    f.deposit(p.who,fresh,250_000).unwrap();
    assert!(f.deposit(p.who,fresh,250_000).is_err());
    assert_eq!(f.purse(false).balance(),Some(after-100));
    assert_eq!(f.statement(p.who).bank.checking,Some(260_000));
    assert_eq!(f.statement(p.who).bank.savings,Some(750_000));
    assert_eq!(f.view(p.who).unwrap().redeemable,0);
}

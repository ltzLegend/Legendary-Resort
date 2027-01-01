use crate::{Id,bank::payout,economy::Session,ledger::{Book,Op},chips::Error};
use resort_games::core_lib::Bank;
const WHO:Id=Id(7,12);
fn book_with_ticket() -> (Session,Book){
 let mut f=Session::default();f.attach(WHO);assert!(f.purse(false).take(20));
 let mut b=Book::new([10.,20.,30.,40.]);
 for op in [Op::Bill{amount:2000},Op::Spin{bet:175,win:30,stops:vec![1,2,3],meters:[10.,20.,30.,40.]},Op::Print,Op::Take]{
   b=b.apply("01S1",&op).unwrap();
 }
 (f,b)
}
#[test]fn ticket_pays_once_and_still_spends_the_remaining_cents(){
 for booth in [b"C01",b"C02",b"C03"]{
    let (mut f,mut b)=book_with_ticket();
    let old=f.purse(false).balance().unwrap();
    let q=(b.rev,1855);
    assert_eq!(payout(&mut f,WHO,booth,q,&mut b),Ok(1800));
    assert_eq!(f.purse(false).balance(),Some(old+18));
    b.verify().unwrap();assert_eq!(b.redeemed,1800);assert_eq!(b.unused()[0].amount,55);
    assert_eq!(payout(&mut f,WHO,booth,q,&mut b),Err(Error::Stale));
    assert_eq!(payout(&mut f,WHO,booth,(b.rev,55),&mut b),Err(Error::Insufficient));
    assert_eq!(f.purse(false).balance(),Some(old+18));
    let b=b.apply("04N2",&Op::Insert{id:2}).unwrap();assert_eq!(b.credit,55);
    assert!(b.apply("04N2",&Op::Insert{id:2}).is_err());b.verify().unwrap();
 }
}
#[test]fn stale_amount_wrong_actor_busy_and_wrong_counter_never_mutate(){
 let (mut f,mut b)=book_with_ticket();
 let old=f.purse(false).balance();let snapshot=b.to_text();let q=(b.rev,1855);
 assert_eq!(payout(&mut f,WHO,b"09",q,&mut b),Err(Error::WrongTable));
 assert_eq!(payout(&mut f,Id(3,2),b"C01",q,&mut b),Err(Error::Unavailable));
 assert_eq!(payout(&mut f,WHO,b"C02",(b.rev,1999),&mut b),Err(Error::Stale));
 b.pending_bill=2000;assert_eq!(payout(&mut f,WHO,b"C03",q,&mut b),Err(Error::Busy));b.pending_bill=0;
 assert_eq!(b.to_text(),snapshot);assert_eq!(old,f.purse(false).balance());
}

//! Isolated test session, reset on character change or unload. Cash source is fixed at build time, never silently substituted.
use super::*;
use chips::{Exchange,Error,Record,View,Receipt,Intent,Stake,Wager};
use resort_games::core_lib::{Bank,MOVE_MAX};
struct Register(Record);
impl chips::Store for Register{
    fn read(&self,_:u64)->Option<Record>{Some(self.0)}
    fn compare_swap(&mut self,old:Record,new:Record)->bool{
        if self.0!=old{return false}
        self.0=new;true
    }
}
pub fn hold(){
    #[cfg(all(native_wallet,not(test)))] unsafe{resort_games::vh::holdGameSaves(500);}
}
#[cfg(all(native_wallet,not(test)))]
fn live_cents()->Option<u64>{
    u64::try_from(resort_games::vh::Wallet.balance()?).ok()?.checked_mul(100).filter(|x|*x<=chips::LIMIT)
}
// An accepted wallet transaction can become visible on the next game tick.
// Submit once only. Re-read under the same player, with a bounded time to settle.
// Never treat an unexplained delta as a receipt or retry an uncertain payment.
#[cfg(any(test,native_wallet))]
fn move_once(wallet:&mut dyn Bank,before:u64,after:u64)->Receipt{
    #[cfg(test)]
    let checkpoint=|_:bool|true;
    #[cfg(all(native_wallet,not(test)))]
    let checkpoint={
        let Some(actor)=super::adapter::wallet_actor() else{return Receipt::Rejected};
        move |wait:bool|super::adapter::wallet_checkpoint(actor,wait)
    };
    move_checked(wallet,before,after,checkpoint)
}
fn move_checked(wallet:&mut dyn Bank,before:u64,after:u64,mut check:impl FnMut(bool)->bool)->Receipt{
    if before%100!=0||after%100!=0||after>chips::LIMIT||before>chips::LIMIT{return Receipt::Rejected}
    let delta=before.abs_diff(after)/100;
    let initial=Some((before/100)as i64);
    let target=Some((after/100)as i64);
    if delta==0||delta>MOVE_MAX as u64||wallet.balance()!=initial||!check(false){return Receipt::Rejected}
    hold();
    let accepted=if after<before{wallet.take(delta as u32)}else{wallet.pay(delta as u32)};
    for frame in 0..=8 {
        if !check(frame!=0){return Receipt::Unknown}
        let actual=wallet.balance();
        if !accepted{return if actual==initial{Receipt::Rejected}else{Receipt::Unknown}}
        if actual==target{return Receipt::Applied}
        if actual.is_some() && actual!=initial{return Receipt::Unknown}
    }
    Receipt::Unknown
}
include!("checking.rs");
struct Cash(u64);
impl chips::Cash for Cash{
    fn apply(&mut self,i:Intent)->Receipt{
        let next=match i.exchange{
            Exchange::Buy(v)=>self.0.checked_sub(v),
            Exchange::Redeem(v)=>self.0.checked_add(v),
        };
        if let Some(n)=next{
            #[cfg(all(native_wallet,not(test)))]
            match move_once(&mut resort_games::vh::Wallet,self.0,n){
                Receipt::Applied=>{},other=>return other
            }
            self.0=n;Receipt::Applied}else{Receipt::Rejected}
    }
}
#[derive(Default)]
pub struct Session{
    #[cfg(any(test,not(native_wallet)))] trial:Accounts,
    actor:Id,serial:u64,blocked:bool,store:Option<Register>,cash:u64,held:Option<Wager>,table:u64,
}
impl Session{
    pub fn attach(&mut self,actor:Id){
        if self.actor==actor{return}
        let serial=self.serial.wrapping_add(1).max(1);
        *self=Self{actor,serial,..Self::default()};
        #[cfg(any(test,not(native_wallet)))]
        if actor.valid(){self.trial=Accounts{checking:Some(250_000),savings:Some(750_000)};}
        if actor.valid(){self.store=Record::new(serial).ok().map(Register);self.cash=if cfg!(all(native_wallet,not(test))){0}else{1_000_000}}
        // Claude's own test starts begin with $2,000 in chips; they are told by his bench plugin beside this one.
        #[cfg(all(not(test),not(native_wallet)))]
        if actor.valid()&&crate::adapter::testing(){
            if let Ok(v)=self.view(actor){let _=self.exchange(actor,v,Exchange::Buy(200_000));}
        }
    }
    pub fn refresh(&mut self)->bool{
        if self.blocked{return false}
        #[cfg(all(native_wallet,not(test)))] {
            let Some(balance)=live_cents() else{return false};
            self.cash=balance;
            if self.held.is_some()||self.view(self.actor).is_ok_and(|v|v.redeemable>0){hold()}
        }
        true
    }
    pub fn view(&self,actor:Id)->Result<View,Error>{
        if self.blocked||actor!=self.actor||!actor.valid(){return Err(Error::Unavailable)}
        let s=self.store.as_ref().ok_or(Error::Unavailable)?;
        if self.held.is_some(){return Err(Error::Busy)}
        chips::snapshot(s,self.serial)
    }
    pub fn exchange(&mut self,actor:Id,v:View,op:Exchange)->Result<View,Error>{
        if self.view(actor)?!=v{return Err(Error::Stale)}
        let mut money=Cash(self.cash);
        let result=chips::exchange(self.store.as_mut().ok_or(Error::Unavailable)?,&mut money,v,op)?;
        self.cash=money.0;Ok(result)
    }
    /// What he has, in cents: cash, chips and both accounts. None while his chips are on a table, or where the money is the game's own.
    pub fn amounts(&self,actor:Id)->Option<[u64;4]>{
        #[cfg(any(test,not(native_wallet)))]{let v=self.view(actor).ok()?;Some([self.cash,v.redeemable,self.trial.checking.unwrap_or(0),self.trial.savings.unwrap_or(0)])}
        #[cfg(all(native_wallet,not(test)))]{let _=actor;None}
    }
    /// Puts back what was kept from the last time.
    pub fn restore(&mut self,actor:Id,v:[u64;4]){
        #[cfg(any(test,not(native_wallet)))]{
            let Ok(now)=self.view(actor) else{return};let v=v.map(|n|n/100*100);
            if now.redeemable>0&&self.exchange(actor,now,Exchange::Redeem(now.redeemable)).is_err(){return}
            self.cash=v[0]+v[1];self.trial=Accounts{checking:Some(v[2]),savings:Some(v[3])};
            if v[1]>0{if let Ok(w)=self.view(actor){let _=self.exchange(actor,w,Exchange::Buy(v[1]));}}
        }
        #[cfg(all(native_wallet,not(test)))]{let _=(actor,v);}
    }
    /// What he can pay with away from the tables. Chips have to be cashed first.
    pub fn spare(&self,actor:Id)->u64{self.amounts(actor).map_or(0,|v|v[0]+v[2]+v[3])}
    /// Puts cash in his pocket.
    pub fn earn(&mut self,actor:Id,cents:u64)->bool{
        if self.amounts(actor).is_none()||cents==0||cents>100_000_000{return false}
        #[cfg(any(test,not(native_wallet)))]{self.cash=self.cash.saturating_add(cents);return true}
        #[cfg(all(native_wallet,not(test)))]{false}
    }
    /// Takes a price: cash first, then the current account, then the savings.
    pub fn spend(&mut self,actor:Id,cents:u64)->bool{
        let Some(v)=self.amounts(actor) else{return false};
        if cents==0||v[0]+v[2]+v[3]<cents{return false}
        #[cfg(any(test,not(native_wallet)))]{
            let mut left=cents;let mut take=|n:u64|{let k=n.min(left);left-=k;n-k};
            self.cash=take(v[0]);self.trial=Accounts{checking:Some(take(v[2])),savings:Some(take(v[3]))};return left==0
        }
        #[cfg(all(native_wallet,not(test)))]{false}
    }
    #[cfg(test)]pub fn enter(&mut self)->Result<(),Error>{self.enter_for(10,9)}
    pub fn enter_for(&mut self,minimum:u32,id:u32)->Result<(),Error>{
        let v=self.view(self.actor)?;
        if v.redeemable<minimum as u64*100{return Err(Error::Insufficient)}
        let stake=Stake::Value(v.redeemable);
        self.held=Some(chips::reserve(self.store.as_mut().ok_or(Error::Unavailable)?,v,id,stake)?);
        self.table=v.redeemable;Ok(())
    }
    pub fn exit(&mut self)->Result<(),Error>{
        let bet=self.held.ok_or(Error::Stale)?;
        chips::settle(self.store.as_mut().ok_or(Error::Unavailable)?,self.serial,bet,Stake::Value(self.table))?;
        self.held=None;self.table=0;Ok(())
    }
    pub fn label(&self)->[u8;48]{
        let mut out=[0u8;48];let tag:&[u8]=if cfg!(native_wallet){b"SAVE COPY   "}else{b"CASH        "};
        out[..tag.len()].copy_from_slice(tag);
        let v=cashier::display(self.cash);
        out[tag.len()..tag.len()+18].copy_from_slice(&v[14..]);out
    }
    pub fn purse(&mut self,table:bool)->Purse<'_>{Purse(self,table)}
}
pub struct Purse<'a>(&'a mut Session,bool);
impl Purse<'_>{
    fn amount(&mut self)->Option<&mut u64>{
        if self.0.blocked||self.0.store.is_none()||self.0.held.is_some()!=self.1{return None}
        Some(if self.1{&mut self.0.table}else{&mut self.0.cash})
    }
}
impl Bank for Purse<'_>{
    fn balance(&mut self)->Option<i64>{self.amount().map(|v|(*v/100) as i64)}
    fn take(&mut self,n:u32)->bool{
        let Some(v)=self.amount() else{return false};
        let a=n as u64*100;
        if n>MOVE_MAX||*v<a{return false}
        let next=*v-a;
        #[cfg(all(native_wallet,not(test)))]
        if !self.1 && n!=0{
            match move_once(&mut resort_games::vh::Wallet,self.0.cash,next){
               Receipt::Applied=>{},
               Receipt::Rejected=>return false,
               Receipt::Unknown=>{self.0.blocked=true;return false}
            }
        }
        *self.amount().unwrap()=next;true
    }
    fn pay(&mut self,n:u32)->bool{
        let Some(v)=self.amount() else{return false};
        let a=n as u64*100;
        if n>MOVE_MAX || *v+a>chips::LIMIT{return false}
        let next=*v+a;
        #[cfg(all(native_wallet,not(test)))]
        if !self.1 && n!=0{
            match move_once(&mut resort_games::vh::Wallet,self.0.cash,next){
               Receipt::Applied=>{},
               Receipt::Rejected=>return false,
               Receipt::Unknown=>{self.0.blocked=true;return false}
            }
        }
        *self.amount().unwrap()=next;true
    }
}
#[cfg(test)]
mod test{
    use super::*;
    #[test]fn exchange_buy_in_redeem_and_play_leave_exact_cents(){
        let mut f=Session::default();let p=Id(8,9);f.attach(p);
        assert!(f.enter().is_err());
        let view=f.view(p).unwrap();
        let bought=f.exchange(p,view,Exchange::Buy(10050)).unwrap();
        assert_eq!(bought.redeemable,10050);
        assert_eq!(f.exchange(p,view,Exchange::Buy(10050)),Err(Error::Stale));
        f.enter().unwrap();
        assert!(!f.purse(false).take(1));
        assert_eq!(f.view(p),Err(Error::Busy));
        assert!(!f.purse(true).take(101));
        assert!(f.purse(true).take(20));assert!(f.purse(true).pay(50));
        f.exit().unwrap();assert!(f.exit().is_err());
        assert!(f.purse(false).take(5));assert!(!f.purse(true).pay(555));
        let won=f.view(p).unwrap();assert_eq!(won.redeemable,13050);
        f.exchange(p,won,Exchange::Redeem(13050)).unwrap();
        assert_eq!(f.cash,1_002_500);
        assert_eq!(f.view(p).unwrap().redeemable,0);
        f.attach(Id(99,7));assert!(f.view(p).is_err());assert_eq!(f.cash,1_000_000);
        assert!(f.exchange(Id(99,7),won,Exchange::Redeem(13050)).is_err());
    }
}

#[cfg(test)]mod bridge{
 use super::*;
 struct Fake(i64,u8);
 impl Bank for Fake{
  fn balance(&mut self)->Option<i64>{Some(self.0)}
  fn take(&mut self,n:u32)->bool{if self.1==1{return false}self.0-=n as i64;self.1!=2}
  fn pay(&mut self,n:u32)->bool{self.0+=n as i64;true}
 }
 struct Delayed{reads:std::vec::IntoIter<Option<i64>>,charges:u8}
 impl Delayed{fn new(values:&[Option<i64>])->Self{Self{reads:values.to_vec().into_iter(),charges:0}}}
 impl Bank for Delayed{
  fn balance(&mut self)->Option<i64>{self.reads.next().flatten()}
  fn take(&mut self,_:u32)->bool{self.charges+=1;true}
  fn pay(&mut self,_:u32)->bool{self.charges+=1;true}
 }
 #[test]fn delayed_wallet_debit_and_credit_read_once_per_tick(){
  for (a,b) in [(17090,16590),(16590,17090)]{
   let mut w=Delayed::new(&[Some(a),Some(a),None,Some(b)]);
   let mut ticks=0;
   assert!(matches!(move_checked(&mut w,a as u64*100,b as u64*100,|wait|{if wait{ticks+=1}true}),Receipt::Applied));
   assert_eq!((w.charges,ticks),(1,2));
  }
 }
 #[test]fn missing_or_conflicting_wallet_balance_stops_without_replay(){
  for reads in [&[Some(500),Some(410),Some(400)][..],&[Some(500),None][..]]{
   let mut w=Delayed::new(reads);let mut n=0;
   assert!(matches!(move_checked(&mut w,50000,40000,|wait|{if wait{n+=1}true}),Receipt::Unknown));
   assert_eq!(w.charges,1);assert_eq!(n,if reads[1].is_none(){8}else{0});
  }
 }
 #[test]fn interrupted_wallet_transaction_does_not_transfer_to_next_player(){
  let mut w=Delayed::new(&[Some(500),Some(500),Some(400)]);
  assert!(matches!(move_checked(&mut w,50000,40000,|wait|!wait),Receipt::Unknown));
  assert_eq!(w.charges,1);assert_eq!(w.balance(),Some(400));
 }
 #[test]fn readback_and_no_double_debit(){
  let mut w=Fake(500,0);
  assert!(matches!(move_once(&mut w,50000,40000),Receipt::Applied));
  assert!(matches!(move_once(&mut w,50000,40000),Receipt::Rejected));
  assert!(matches!(move_once(&mut w,40000,39950),Receipt::Rejected));
  assert!(matches!(move_once(&mut w,40000,52500),Receipt::Applied));assert_eq!(w.0,525);
  w.1=1;assert!(matches!(move_once(&mut w,52500,12500),Receipt::Rejected));
  w.1=2;assert!(matches!(move_once(&mut w,52500,12500),Receipt::Unknown));assert_eq!(w.0,125);
 }
}

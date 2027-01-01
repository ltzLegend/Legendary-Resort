// This file is included inside economy so the only redemption path uses
// the same register, owner, sequence and unresolved-payment lock as chips.
const DEPOSIT_MAX:u64=16_777_216*100;
#[derive(Default,Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Accounts{
    pub checking:Option<u64>, // cents
    pub savings:Option<u64>,
}
#[derive(Default,Clone,Copy)]
pub(super) struct Statement {
    pub bank:Accounts,
    // A slot controller may publish a verified, session-scoped snapshot.
    // None means disconnected. Never open the standalone pilot book here.
    pub vouchers:Option<u64>,
}
fn bank_cents(dollars:i64)->Option<u64>{
    u64::try_from(dollars).ok()?.checked_mul(100)
}
#[cfg(all(native_wallet,not(test)))]
const CHECKING:i32=2;
#[cfg(all(native_wallet,not(test)))]
const SAVINGS:i32=3;
#[cfg(all(native_wallet,not(test)))]
fn read_bank(which:i32)->Option<u64>{
    bank_cents(unsafe{resort_games::vh::moneyGet(which)})
}
struct Checking<'a>(&'a mut Accounts);
impl Bank for Checking<'_>{
    fn balance(&mut self)->Option<i64>{
        #[cfg(all(native_wallet,not(test)))]
        {self.0.checking=read_bank(CHECKING);}
        self.0.checking.map(|n|(n/100) as i64)
    }
    fn take(&mut self,_:u32)->bool{false}
    fn pay(&mut self,n:u32)->bool{
        if n==0||u64::from(n)*100>DEPOSIT_MAX{return false}
        #[cfg(all(native_wallet,not(test)))]
        {unsafe{resort_games::vh::moneyAdd(CHECKING,i64::from(n))!=0}}
        #[cfg(any(test,not(native_wallet)))]
        {
            let Some(t)=self.0.checking.and_then(|x|x.checked_add(u64::from(n)*100)) else{return false};
            if t>chips::LIMIT{return false}
            self.0.checking=Some(t);true
        }
    }
}
pub(super) fn quote(chips:u64,checking:Option<u64>)->Result<u64,Error>{
    let before=checking.ok_or(Error::Unavailable)?;
    let amount=chips/100*100;
    if amount==0{return Err(Error::Insufficient)}
    if before%100!=0{return Err(Error::Invalid)}
    if amount>DEPOSIT_MAX || before.checked_add(amount).is_none_or(|s|s>chips::LIMIT){return Err(Error::Limit)}
    Ok(amount)
}
struct Deposit<'a,F>{bank:&'a mut dyn Bank,check:F,initial:u64,amount:u64}
impl<F:FnMut(bool)->bool> chips::Cash for Deposit<'_,F>{
    fn apply(&mut self,i:Intent)->Receipt{
        if i.exchange!=Exchange::Redeem(self.amount) || self.amount>DEPOSIT_MAX{return Receipt::Rejected}
        let Some(after)=self.initial.checked_add(self.amount) else{return Receipt::Rejected};
        move_checked(self.bank,self.initial,after,&mut self.check)
    }
}
fn remit(store:&mut Register,v:View,before:u64,bank:&mut dyn Bank,check:impl FnMut(bool)->bool)->Result<View,Error>{
    let amount=quote(v.redeemable,Some(before))?;
    let mut deposit=Deposit{bank,check,initial:before,amount};
    chips::exchange(store,&mut deposit,v,Exchange::Redeem(amount))
}
impl Session{
    pub(super) fn pocket(&self)->u64{self.cash}
    pub(super) fn statement(&self,actor:Id)->Statement{
        if self.view(actor).is_err(){return Statement::default()}
        #[cfg(all(native_wallet,not(test)))]
        let bank={
            if super::adapter::wallet_actor()!=Some(actor){return Statement::default()}
            Accounts{checking:read_bank(CHECKING),savings:read_bank(SAVINGS)}
        };
        #[cfg(any(test,not(native_wallet)))]
        let bank=self.trial;
        Statement{bank,vouchers:None}
    }
    pub(super) fn deposit(&mut self,actor:Id,v:View,before:u64)->Result<View,Error>{
        if self.view(actor)?!=v{return Err(Error::Stale)}
        let mut observed=self.statement(actor).bank;
        if observed.checking.ok_or(Error::Unavailable)?!=before{return Err(Error::Stale)}
        #[cfg(all(native_wallet,not(test)))]
        let guard=move|wait|super::adapter::wallet_checkpoint(actor,wait);
        #[cfg(any(test,not(native_wallet)))]
        let guard=|_:bool|true;
        let answer=remit(self.store.as_mut().ok_or(Error::Unavailable)?,v,before,&mut Checking(&mut observed),guard);
        #[cfg(any(test,not(native_wallet)))]
        {self.trial=observed;}
        if answer==Err(Error::Pending){self.blocked=true}
        answer
    }
}
#[cfg(test)]
mod checking_tests{use super::*;include!("checking_tests.rs");}

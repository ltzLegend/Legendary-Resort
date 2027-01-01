//! Shared table chip ledger. Amounts are cents. No runtime, OS, clock or RNG.
//! The host serializes operations per persistent save + character key.
//! Player cash is queried through the host, never kept here.
#![allow(dead_code)]

pub const DENOMINATIONS: [u64; 10] = [
    2_500_000, 500_000, 100_000, 50_000, 10_000, 2_500, 500, 250, 100, 50
];
pub const LIMIT: u64 = 100_000_000_000;
pub type Key = u64;
pub type Table = u32;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error { Invalid, Insufficient, Busy, WrongTable, Stale, Limit, Unavailable, Declined, Pending }
type Result<T> = core::result::Result<T,Error>;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Exchange { Buy(u64), Redeem(u64) }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum Colour { White, Orange, Salmon, Blue, Green, Aqua }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Wheel { pub table:Table, pub colour:Colour, pub unit:u64, pub count:u32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Stake { Value(u64), Colour(u32) }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Wager { pub owner:Key, pub table:Table, pub ticket:u64, pub stake:Stake }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct View { pub owner:Key, pub revision:u64, pub redeemable:u64 }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Account {
    owner:Key, revision:u64, value:u64, wheel:Option<Wheel>, wager:Option<Wager>
}
fn amount(n:u64)->Result<u64>{
    if n==0 || n%50!=0 {return Err(Error::Invalid)}
    if n>LIMIT {return Err(Error::Limit)}
    Ok(n)
}
fn mul(unit:u64,count:u32)->Result<u64>{
    unit.checked_mul(count as u64).ok_or(Error::Limit)
}
fn plus(a:u64,b:u64)->Result<u64>{
    a.checked_add(b).filter(|&n| n<=LIMIT).ok_or(Error::Limit)
}

impl Account {
    pub fn new(owner:Key)->Result<Self>{
        if owner==0 {return Err(Error::Invalid)}
        Ok(Self{owner,revision:0,value:0,wheel:None,wager:None})
    }
    pub fn view(&self)->View{View{owner:self.owner,revision:self.revision,redeemable:self.value}}
    pub fn wheel(&self)->Option<Wheel>{self.wheel}
    pub fn wager(&self)->Option<Wager>{self.wager}
    // Re-make change on demand. Non-value chips and stakes are excluded.
    pub fn rack(&self)->[u64;10]{
        let mut left=self.value;
        DENOMINATIONS.map(|unit|{let count=left/unit;left%=unit;count})
    }
    fn advance(&mut self)->Result<()>{
        self.revision=self.revision.checked_add(1).ok_or(Error::Limit)?;
        Ok(())
    }
    fn check(&self,view:View)->Result<()>{
        if self.view()!=view {return Err(Error::Stale)}
        if self.wager.is_some(){return Err(Error::Busy)}
        Ok(())
    }
    fn exchanged(&self,view:View,operation:Exchange)->Result<Self>{
        self.check(view)?;
        let mut next=*self;
        match operation {
            Exchange::Buy(n)=>{
                let reserved=if let Some(w)=self.wheel {mul(w.unit,w.count)?}else{0};
                next.value=plus(self.value,amount(n)?)?;
                plus(next.value,reserved)?;
            }
            Exchange::Redeem(n)=>next.value=self.value.checked_sub(amount(n)?).ok_or(Error::Insufficient)?,
        }
        next.advance()?;
        Ok(next)
    }
    // The wheel's dealer chooses the colour and value on buy-in. Only one
    // colour assignment is open per player. Seat allocation belongs to the table.
    pub fn colour_in(&mut self,view:View,w:Wheel)->Result<()>{
        self.check(view)?;
        if self.wheel.is_some(){return Err(Error::Busy)}
        if w.table==0 || w.count==0 {return Err(Error::Invalid)}
        let cost=mul(amount(w.unit)?,w.count)?;
        let value=self.value.checked_sub(cost).ok_or(Error::Insufficient)?;
        self.advance()?;self.value=value;self.wheel=Some(w);Ok(())
    }
    pub fn colour_up(&mut self,view:View,table:Table)->Result<()>{
        self.check(view)?;
        let w=self.wheel.filter(|w|w.table==table).ok_or(Error::WrongTable)?;
        let value=plus(self.value,mul(w.unit,w.count)?)?;
        self.advance()?;self.value=value;self.wheel=None;Ok(())
    }
    // One open round per player. A game may aggregate multiple placements
    // into one reserved stake. A bet never calls a cash function.
    pub fn reserve(&mut self,view:View,table:Table,stake:Stake)->Result<Wager>{
        self.check(view)?;
        if table==0 {return Err(Error::Invalid)}
        let mut next=*self;
        match stake {
            Stake::Value(n)=>{
                next.value=self.value.checked_sub(amount(n)?).ok_or(Error::Insufficient)?;
            },
            Stake::Colour(n)=>{
                if n==0{return Err(Error::Invalid)}
                let w=next.wheel.as_mut().filter(|w|w.table==table).ok_or(Error::WrongTable)?;
                w.count=w.count.checked_sub(n).ok_or(Error::Insufficient)?;
            }
        }
        next.advance()?;
        let ticket=Wager{owner:self.owner,table,ticket:next.revision,stake};
        next.wager=Some(ticket);*self=next;Ok(ticket)
    }
    // Gross return includes returned stake. Push or rollback returns exactly
    // the wager. A losing round returns zero. The game decides the payout.
    pub fn settle(&mut self,owner:Key,bet:Wager,gross:Stake)->Result<()>{
        if self.owner!=owner || self.wager!=Some(bet){return Err(Error::Stale)}
        let mut next=*self;
        match (bet.stake,gross) {
            (Stake::Value(_),Stake::Value(n))=>{
                if n!=0{amount(n)?;}
                next.value=plus(self.value,n)?;
            }
            (Stake::Colour(_),Stake::Colour(n))=>{
                let w=next.wheel.as_mut().filter(|w|w.table==bet.table).ok_or(Error::WrongTable)?;
                w.count=w.count.checked_add(n).ok_or(Error::Limit)?;
            }
            _=>return Err(Error::Invalid)
        }
        if let Some(w)=next.wheel{
            plus(next.value,mul(w.unit,w.count)?)?;
        }
        next.advance()?;next.wager=None;*self=next;Ok(())
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Intent {pub owner:Key,pub sequence:u64,pub exchange:Exchange}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Receipt { Applied, Rejected, Unknown }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Record { account:Account, pending:Option<Intent> }
impl Record {
    pub fn new(owner:Key)->Result<Self>{Ok(Self{account:Account::new(owner)?,pending:None})}
    pub fn account(&self)->Result<&Account>{
        if self.pending.is_some(){return Err(Error::Pending)}
        Ok(&self.account)
    }
    pub fn pending(&self)->Option<Intent>{self.pending}
}
// Implement this on durable host state. compare_swap must write through before
// returning true. A failure must never be treated as permission to issue cash.
pub trait Store {
    fn read(&self,owner:Key)->Option<Record>;
    fn compare_swap(&mut self,old:Record,new:Record)->bool;
}
pub trait Cash {
    // A definitive receipt for this exact (save owner, sequence) is required.
    // A timeout or ambiguous effect returns Unknown, never Rejected.
    fn apply(&mut self,intent:Intent)->Receipt;
}
fn load(store:&impl Store,key:Key)->Result<Record>{
    store.read(key).filter(|s|s.account.owner==key).ok_or(Error::Unavailable)
}
pub fn snapshot(store:&impl Store,owner:Key)->Result<View>{
    Ok(load(store,owner)?.account()?.view())
}
// All game-side edits use the same serialized store and never bypass pending cash.
fn play<T>(store:&mut impl Store,owner:Key,step:impl FnOnce(&mut Account)->Result<T>)->Result<T>{
    let old=load(store,owner)?;
    let mut account=*old.account()?;
    let result=step(&mut account)?;
    if account.owner!=owner || account.revision<=old.account.revision {return Err(Error::Stale)}
    if !store.compare_swap(old,Record{account,pending:None}){return Err(Error::Stale)}
    Ok(result)
}
pub fn assign(store:&mut impl Store,view:View,wheel:Wheel)->Result<()>{
    play(store,view.owner,|a|a.colour_in(view,wheel))
}
pub fn colour_up(store:&mut impl Store,view:View,table:Table)->Result<()>{
    play(store,view.owner,|a|a.colour_up(view,table))
}
pub fn reserve(store:&mut impl Store,view:View,table:Table,stake:Stake)->Result<Wager>{
    play(store,view.owner,|a|a.reserve(view,table,stake))
}
pub fn settle(store:&mut impl Store,owner:Key,bet:Wager,gross:Stake)->Result<()>{
    if bet.owner!=owner{return Err(Error::Stale)}
    play(store,owner,|a|a.settle(owner,bet,gross))
}
pub fn exchange(store:&mut impl Store,cash:&mut impl Cash,view:View,op:Exchange)->Result<View>{
    let old=load(store,view.owner)?;
    let after=old.account()?.exchanged(view,op)?;
    let intent=Intent{owner:view.owner,sequence:after.revision,exchange:op};
    if !store.compare_swap(old,Record{account:old.account,pending:Some(intent)}){return Err(Error::Stale)}
    match reconcile(store,intent,cash.apply(intent)) {
        Err(Error::Unavailable)=>Err(Error::Pending),
        result=>result,
    }
}
// Restore only from a verified receipt. No payment call, even after a restart.
pub fn reconcile(store:&mut impl Store,intent:Intent,receipt:Receipt)->Result<View>{
    let pending=load(store,intent.owner)?;
    if pending.pending!=Some(intent){return Err(Error::Stale)}
    if receipt==Receipt::Unknown{return Err(Error::Pending)}
    let before=pending.account;
    let mut next=before.exchanged(before.view(),intent.exchange)?;
    if receipt==Receipt::Rejected{next.value=before.value}
    if !store.compare_swap(pending,Record{account:next,pending:None}){return Err(Error::Pending)}
    if receipt==Receipt::Rejected {Err(Error::Declined)}else{Ok(next.view())}
}


// Canonical little-endian record for the persistence adapter. Never write
// the raw Rust struct. The host owns file integrity and rollback handling.
// A pending intent always points to the NEXT revision. An open bet's ticket
// always matches the CURRENT revision. Neither can coexist with the other.
const HEADER:u64=u64::from_le_bytes(*b"LGCHIP01");
pub const RECORD_BYTES:usize=96;
impl Record {
    pub fn encode(&self)->[u8;RECORD_BYTES]{
        let a=self.account;
        let mut row=[HEADER,a.owner,a.revision,a.value,0,0,0,0,0,0,0,0];
        if let Some(w)=a.wheel {
            row[4]=w.table as u64;
            row[5]=1+w.colour as u64;
            row[6]=w.unit;
            row[7]=w.count as u64;
        }
        if let Some(bet)=a.wager {
            row[8]=bet.table as u64;
            (row[9],row[10])=match bet.stake {
                Stake::Value(n)=>(1,n),
                Stake::Colour(n)=>(2,n as u64)
            };
        }
        if let Some(intent)=self.pending{
            (row[9],row[10])=match intent.exchange{
                Exchange::Buy(n)=>(3,n),
                Exchange::Redeem(n)=>(4,n)
            };
        }
        let mut buf=[0;RECORD_BYTES];
        for (chunk,num) in buf.chunks_exact_mut(8).zip(row) {
            chunk.copy_from_slice(&num.to_le_bytes());
        }
        buf
    }
    pub fn decode(owner:Key,buf:&[u8])->Result<Self>{
        if buf.len()!=RECORD_BYTES{return Err(Error::Invalid)}
        let mut row=[0;12];
        for (word,chunk) in row.iter_mut().zip(buf.chunks_exact(8)) {
            *word=u64::from_le_bytes(chunk.try_into().map_err(|_|Error::Invalid)?);
        }
        let [header,key,seq,value,table,paint,unit,count,seat,kind,n,spare]=row;
        if owner!=key || header!=HEADER || spare!=0{return Err(Error::Invalid)}
        let mut state=Self::new(owner)?;
        let a=&mut state.account;
        a.revision=seq;
        if value!=0{a.value=amount(value)?;}
        let small=|n:u64|u32::try_from(n).map_err(|_|Error::Invalid);
        if table!=0{
            use Colour::*;
            let colour=match paint {
                1=>White,2=>Orange,3=>Salmon,4=>Blue,5=>Green,6=>Aqua,_=>return Err(Error::Invalid)
            };
            a.wheel=Some(Wheel{table:small(table)?,colour,unit:amount(unit)?,count:small(count)?});
        }
        let mut total=plus(a.value,mul(unit,small(count)?)?)?;
        if seq==0 && (table!=0 || value!=0){return Err(Error::Invalid)}
        match kind {
            0=>{},
            1|2=>{
                if seat==0 || seq<2 || n==0{return Err(Error::Invalid)}
                let stake=if kind==1{
                    total=plus(total,amount(n)?)?;
                    Stake::Value(n)
                }else{
                    if table!=seat || small(count)?.checked_add(small(n)?).is_none(){return Err(Error::Invalid)}
                    total=plus(total,mul(unit,small(n)?)?)?;
                    Stake::Colour(small(n)?)
                };
                a.wager=Some(Wager{owner,table:small(seat)?,ticket:seq,stake});
            },
            3|4=>{
                let exchange=if kind==3{Exchange::Buy(n)}else{Exchange::Redeem(n)};
                let sequence=a.exchanged(a.view(),exchange)?.revision;
                state.pending=Some(Intent{owner,sequence,exchange});
            },
            _=>return Err(Error::Invalid)
        }
        if total>LIMIT || state.encode()!=buf{return Err(Error::Invalid)}
        Ok(state)
    }
}


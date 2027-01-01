//! In-person exchange. Room owns focus, key edges and the teller identity.
use super::*;
use chips::{Error,Exchange,View};

#[derive(Default)]
pub(super) struct Window {
    seen: Option<View>,
    ticket:Option<(u64,u64)>,
    pub(super) statement:economy::Statement,
    pub(super) cage:bool,
    pub(crate) page:usize, pub(crate) buying:bool,
    pub(super) amount:Option<u64>,
    pub(super) paid:bool,
    stamp: u32,
    pub(super) phase: u8,
    pub(super) option: usize,
    receipt: Option<Text>,
}
pub(super) const TO_BANK:usize=6;
const CHOICES:[(Text,Text,Option<Exchange>);9]=[
    (c"Buy $100 in chips",c"Exchange $100 for chips?",Some(Exchange::Buy(10_000))),
    (c"Buy $500 in chips",c"Exchange $500 for chips?",Some(Exchange::Buy(50_000))),
    (c"Buy $1,000 in chips",c"Exchange $1,000 for chips?",Some(Exchange::Buy(100_000))),
    (c"Buy $2,000 in chips",c"Exchange $2,000 for chips?",Some(Exchange::Buy(200_000))),
    (c"Buy $5,000 in chips",c"Exchange $5,000 for chips?",Some(Exchange::Buy(500_000))),
    (c"Cash in all value chips",c"Redeem the total shown?",None),
    (c"Deposit chips to Buck Me",c"Deposit to Buck Me checking?",None),
    (c"Cash in all slot tickets",c"Pay out in cash?",None),
    (c"Leave the cashier",c"",None),
];
pub(super) fn failure(e:Error)->Text{
    match e{
        Error::Pending=>c"Exchange under review. Do not retry.",
        Error::Stale=>c"Balance changed. Review it again.",
        Error::Declined=>c"Payment declined. No exchange.",
        Error::Busy=>c"Finish your active wager first.",
        Error::Insufficient=>c"Not enough funds for this exchange.",
        Error::Limit=>c"Amount exceeds the chip limit.",
        Error::WrongTable=>c"Change colours at the original wheel.",
        Error::Invalid=>c"Check the exchange amount.",
        Error::Unavailable=>c"Cash service is offline.",
    }
}
impl Window {
    pub fn active(&self)->bool{self.phase!=0}
    pub fn total(&self)->Option<u64>{self.seen.map(|v|v.redeemable)}
    fn finish(&mut self,line:Text,t:u32){self.receipt=Some(line);self.phase=3;self.stamp=t}
    pub fn visit(&mut self,w:&mut impl World,p:Player,s:&Spot,id:Id,cmd:Cmd,t:u32)->Bar{
        let mut b=Bar{title:match s.id.to_bytes(){
            b"C01"=>c"CASHIER   /   01",b"C02"=>c"CASHIER   /   02",_=>c"CASHIER   /   03"},
            line:c"Exchange cash and value chips",keys:c"Right / E    Talk to cashier",metres:None};
        let dealer=s.role==Role::Dealer;
        if dealer{
            b.title=c"HIGH LIMIT    /    BUY-IN";
            b.line=c"Value chips only. Cash out downstairs.";
            b.keys=c"Right / E    Talk to dealer";
        }
        let redeem=TO_BANK-1;
        if self.phase!=0 && t.wrapping_sub(self.stamp)>12_000{
            *self=Self::default();return b
        }
        if self.phase==3{
            if cmd==Cmd::Talk || t.wrapping_sub(self.stamp)>4800{*self=Self::default();return b}
        }else if self.phase==0{
            if cmd!=Cmd::Talk{return b}
            w.face(id,p);
            match w.chip_view(p.who){
                Ok(v)=>{
                    self.cage=!dealer;
                    if self.cage{self.statement=w.statement(p.who)}
                    self.seen=Some(v);self.phase=1;self.stamp=t
                },
                Err(e)=>self.finish(failure(e),t),
            }
        }else if cmd==Cmd::Next{
            self.stamp=t;
            if self.phase==2{self.phase=1;self.amount=None;self.ticket=None}else{
                self.option=(self.option+1)%CHOICES.len();
                if dealer && self.option==redeem{self.option=CHOICES.len()-1}
            }
        }else if cmd==Cmd::Talk{
            self.stamp=t;
            if self.option==CHOICES.len()-1{*self=Self::default();return b}
            if self.phase==1 {
                if self.option==7 && !dealer{
                    match w.ticket_quote(p.who){
                       Some((_,0))=>self.finish(c"No tickets to cash in.",t),
                       Some((_,1..=99))=>self.finish(c"Under $1. Keep or play it.",t),
                       Some(q)=>{self.ticket=Some(q);self.amount=Some(q.1/100*100);self.phase=2},
                       None=>self.finish(c"Check previous machine.",t)
                    }
                }else if self.option==TO_BANK && !dealer{
                    self.statement=w.statement(p.who);
                    match economy::quote(self.total().unwrap_or(0),self.statement.bank.checking){
                        Ok(amount)=>{self.amount=Some(amount);self.phase=2},
                        Err(Error::Insufficient)=>self.finish(c"Deposit needs $1 in chips.",t),
                        Err(Error::Limit)=>self.finish(c"Checking deposit exceeds the limit.",t),
                        Err(_)=>self.finish(c"Buck Me checking unavailable.",t),
                    }
                }else if self.option==redeem && self.total()==Some(0){
                    self.finish(c"No value chips to redeem.",t);
                }else{
                    self.phase=2;
                }
            }else if self.option==7 && !dealer{
                let result=self.ticket.take().ok_or(Error::Stale).and_then(|q|w.ticket_pay(p.who,s.id.to_bytes(),q));
                self.statement=w.statement(p.who);
                match result{
                    Ok(n)=>{self.amount=Some(n);self.paid=true;self.finish(c"Tickets paid.",t)},
                    Err(e)=>{self.amount=None;self.finish(failure(e),t)}
                }
            }else if self.option==TO_BANK{
                if dealer{*self=Self::default();return b}
                let result=match (self.seen,self.statement.bank.checking){
                    (Some(v),Some(before)) if self.amount.is_some() && self.amount==economy::quote(v.redeemable,Some(before)).ok()=>
                        w.deposit(p.who,v,before),
                    _=>Err(Error::Stale)
                };
                self.statement=w.statement(p.who);
                match result{
                    Ok(v)=>{
                        self.seen=Some(v);self.paid=true;
                        self.finish(c"Deposited to Buck Me checking.",t);
                    },
                    Err(e)=>{
                        self.amount=None;
                        self.seen=w.chip_view(p.who).ok();
                        self.finish(match e{
                            Error::Declined=>c"Bank declined. Chips retained.",
                            Error::Unavailable=>c"Buck Me checking unavailable.",
                            _=>failure(e),
                        },t)
                    }
                }
            }else if let Some(snapshot)=self.seen.take(){
                let op=CHOICES[self.option].2.unwrap_or(Exchange::Redeem(snapshot.redeemable));
                if dealer && matches!(op,Exchange::Redeem(_)){*self=Self::default();return b}
                match w.chip_exchange(p.who,snapshot,op){
                    Ok(v)=>{
                        self.seen=Some(v);self.paid=true;
                        if let Exchange::Buy(n)=op{
                            if let Ok(pack)=tray::Pack::issue(n){
                                w.chip_handoff(id,s.id,v,pack);
                            }
                        }
                        self.finish(match op{
                            Exchange::Buy(_)=>c"Value chips issued.",
                            Exchange::Redeem(_)=>c"Value chips redeemed."
                        },t)
                    },
                    Err(e)=>{self.seen=w.chip_view(p.who).ok();self.finish(failure(e),t)},
                }
            }
        }
        (b.line,b.keys)=match self.phase{
            1=>(if dealer && self.option==CHOICES.len()-1{c"Leave the table"}else{CHOICES[self.option].0},c"Move    Choose       A    Select       B    Exit"),
            2=>(CHOICES[self.option].1,c"B    Cancel       A    Confirm"),
            _=>(self.receipt.unwrap_or(c"Service offline"),c"A    Close"),
        };
        b
    }
}
// Stack-only HUD text. Whole dollars for common amounts and explicit cents
// for a half-dollar remainder. No rounding and no heap allocation.
pub(super) fn display(cents:u64)->[u8;32]{
    let mut buf=[0;32];
    let prefix=b"VALUE CHIPS   $";
    buf[..prefix.len()].copy_from_slice(prefix);
    let mut i=prefix.len();
    let mut n=cents.min(chips::LIMIT)/100;
    let mut scale=1;
    while n/scale>=10{scale*=10;}
    loop{
        buf[i]=b'0'+(n/scale) as u8;i+=1;
        n%=scale;
        if scale==1{break}
        if scale==1_000_000_000||scale==1_000_000||scale==1_000{buf[i]=b',';i+=1}
        scale/=10
    }
    if cents%100!=0{
        buf[i]=b'.';buf[i+1]=b'0'+(cents/10%10) as u8;buf[i+2]=b'0'+(cents%10) as u8
    }
    buf
}

// Format the full range without rounding a large bank account to a chip limit.
pub(super) fn price(n:u64)->[u8;32]{
    let mut temp=[0u8;32];let mut i=31;
    if n%100!=0{
        i-=3;temp[i]=b'.';temp[i+1]=b'0'+(n/10%10)as u8;temp[i+2]=b'0'+(n%10)as u8;
    }
    let mut x=n/100;let mut group=0;
    loop{
        i-=1;temp[i]=b'0'+(x%10)as u8;x/=10;group+=1;
        if x==0{break}
        if group==3{i-=1;temp[i]=b',';group=0;}
    }
    i-=1;temp[i]=b'$';
    let mut output=[0u8;32];
    output[..32-i].copy_from_slice(&temp[i..]);
    output
}

// Selection is separate from the exchange. Nothing here changes a balance.
pub const AMOUNTS:[u64;5]=[10000,50000,100000,200000,500000];
pub const SERVICES:[&str;5]=["Buy value chips","Cash in chips","Deposit chips to checking","Redeem slot tickets","Leave cashier"];
impl Window{
 pub fn control(&mut self,key:Option<crate::host::Key>,t:u32)->Cmd{
    use crate::host::Key::*;
    if self.phase==1 {self.stamp=t} // Give the guest time to read prices.
    match (self.phase,key){
        (3,Some(A|B))=>Cmd::Talk,
        (2,Some(A))=>Cmd::Talk,
        (2,Some(B))=>Cmd::Next,
        (1,Some(B)) if self.buying&&self.cage=>{
            self.buying=false;self.option=0;self.page=0;Cmd::None
        },
        (1,Some(B))=>{*self=Self::default();Cmd::None}
        (1,Some(A)) if self.cage&&!self.buying=>{
            self.option=[0,5,6,7,8][self.page];
            if self.page==0{self.buying=true;Cmd::None}else{Cmd::Talk}
        },
        (1,Some(A))=>Cmd::Talk,
        (1,Some(k @ (Up|Down|Right|Left)))=>{
            let row=if self.cage&&!self.buying{&mut self.page}else{&mut self.option};
            *row=(*row+if matches!(k,Up|Left){4}else{1})%5;
            Cmd::None
        },
        _=>Cmd::None
    }
 }
}

//! Single-session bridge. Trial builds only. No saved cash or ticket imports.
#[cfg(native_wallet)]
compile_error!("41D is strictly a simulated wallet test");
use crate::{Player,Id,world,economy,chips::Error,host::{Key,Station},ledger::{Book,Ticket,Op},play,Cmd};
use resort_games::core_lib::Bank;
#[derive(Default)]
pub struct Visit {
    pub floor: Option<Box<crate::machine::Floor>>,
    who:Id,
    pub input:Buttons,
    pub failed:bool,
    pub tried:bool,
    pub status:Option<String>,
    pub open_at:Option<std::time::Instant>,
}
#[derive(Default)]
pub struct Buttons { last:Option<(Id,usize,bool)>, released:bool }
impl Buttons {
    pub fn reset(&mut self){ *self=Self::default() }
    pub fn get(&mut self,id:Id,i:usize,seated:bool,ok:bool,pad:Option<(u16,u8,u8)>,key:u32)->Option<Key>{
        if !ok {self.reset();return None}
        let identity=Some((id,i,seated));
        let armed=self.last==identity && self.released;
        self.last=identity;
        self.released=matches!(pad,None|Some((0,0..=30,0..=30))) && key==0;
        if !armed{return None}
        if key!=0{
            return match key {
                x if x==Cmd::Talk as u32 || x==0x27 => Some(if seated&&x==0x27{Key::Right}else{Key::A}),
                x if x==Cmd::Next as u32 => Some(Key::Left),
                0x0D|0x20 => Some(Key::A),
                0x26=>Some(Key::Up),0x28=>Some(Key::Down),0x08=>Some(Key::B),
                0x54=>Some(Key::Y),0x49=>Some(Key::Info),_=>None
            }
        }
        let Some((b,0..=30,0..=30))=pad else{return None};
        match b {
            0x1000=>Some(Key::A),0x2000=>Some(Key::B),
            1=>Some(Key::Up),2=>Some(Key::Down),4=>Some(Key::Left),
            8=>Some(if seated{Key::Right}else{Key::A}),_=>None
        }
    }
}
pub fn stations()->Result<Vec<Station>,String>{
    let mut list=Station::parse_list(include_str!("../data/stations-211.txt"))?;
    if list.len()!=211 {return Err("Missing cabinets".into())}
    for s in &mut list{
        for v in [&mut s.origin,&mut s.seat,&mut s.camera,&mut s.prompt,&mut s.stand,&mut s.screen]{
            if s.id.as_str()>="21" {v[0]+=46.25;v[1]+=7.;v[2]+=5.}
            *v=world([v[0],-v[1],v[2]+7.03]);
        }
        s.yaw+=(-20f32).to_radians();
        match s.id.as_str(){ // the feature banks (Feature-Seats-53) have their own openings
            "00W1"=>s.screen=[-72.07707356,3092.43369047,8.37400000],
            "00W2"=>s.screen=[-71.27833483,3092.14297335,8.37400000],
            "00W3"=>s.screen=[-70.47959611,3091.85225623,8.37400000],
            "00H1"=>s.screen=[-61.34003851,3088.30970122,8.13000000],
            "00H2"=>s.screen=[-60.49431515,3088.00188309,8.13000000],
            "00H3"=>s.screen=[-59.64859179,3087.69406496,8.13000000],
            "00L1"=>s.screen=[-32.85530966,3069.52978250,8.42800000],
            "00L2"=>s.screen=[-33.92655925,3069.91968546,8.42800000],
            "00L3"=>s.screen=[-34.99780884,3070.30958842,8.42800000],
            "00V1"=>s.screen=[-75.21583092,3085.41811792,8.39500000],
            "00C1"=>s.screen=[-23.58823333,3074.16822593,8.37400000],
            "00C2"=>s.screen=[-22.87298351,3075.18970853,8.37400000],
            "00C3"=>s.screen=[-23.39998848,3076.31987434,8.37400000],
            "00C4"=>s.screen=[-24.64224327,3076.42855755,8.37400000],
            "00C5"=>s.screen=[-25.35749309,3075.40707495,8.37400000],
            "00C6"=>s.screen=[-24.83048812,3074.27690914,8.37400000],
            _=>{} // three of the salon's machines stand in the penthouse as well (00P1 to 00P3): their place says it all
        }
    }
    Ok(list)
}
pub fn candidate(list:&[Station],p:Player)->Option<usize>{
    if !p.can_talk || !p.who.valid(){return None}
    let w=world(p.p);
    let (i,d)=list.iter().enumerate().filter(|(_,s)|(s.seat[2]-w[2]).abs()<0.58)
        .map(|(i,s)|(i,crate::gap(s.seat,w))).filter(|(_,d)|*d<1.35*1.35)
        .min_by(|a,b|a.1.total_cmp(&b.1))?;
    if play::closer_offer(p,d){return None}
    Some(i)
}
impl Visit{
    pub fn seated(&self)->bool{self.floor.as_ref().is_some_and(|f|f.session.is_some())}
    pub fn changed(&self,id:Id)->bool{self.who!=id}
    pub fn change(&mut self,p:Player){
        if self.who!=p.who{
            self.who=p.who;self.input.reset();self.status=None;self.open_at=None;
            self.tried=false;self.failed=false;self.floor=None;
        }
    }
    pub fn book(&self,who:Id)->Option<&Book>{
        if self.failed || !who.valid() || self.who!=who || self.seated(){return None}
        let f=self.floor.as_ref()?;
        if f.owed_dollars!=0 || f.book.pending_bill!=0{return None}
        Some(&f.book)
    }
    pub fn total(&self,who:Id)->Option<u64>{total(self.book(who)?)}
    pub fn quote(&self,who:Id)->Option<(u64,u64)>{
        let b=self.book(who)?;
        if b.at.is_some(){return None}
        Some((b.rev,total(b)?))
    }
    pub fn redeem(&mut self,f:&mut economy::Session,who:Id,at:&[u8],q:(u64,u64))->Result<u64,Error>{
        if self.quote(who)!=Some(q){return Err(Error::Stale)}
        let b=&mut self.floor.as_mut().ok_or(Error::Unavailable)?.book;
        payout(f,who,at,q,b)
    }
}
fn total(b:&Book)->Option<u64>{
    b.verify().ok()?;
    b.unused().iter().try_fold(0u64,|n,t|n.checked_add(u64::try_from(t.amount).ok()?))
}
pub fn payout(f:&mut economy::Session,who:Id,at:&[u8],q:(u64,u64),book:&mut Book)->Result<u64,Error>{
    f.view(who)?;
    if !matches!(at,b"C01"|b"C02"|b"C03"){return Err(Error::WrongTable)}
    if book.at.is_some()||book.pending_bill!=0{return Err(Error::Busy)}
    if book.rev!=q.0 || total(book)!=Some(q.1){return Err(Error::Stale)}
    let site=std::str::from_utf8(at).map_err(|_|Error::Invalid)?;
    let whole=u32::try_from(q.1/100).map_err(|_|Error::Limit)?;
    if whole==0{return Err(Error::Insufficient)}
    let mut next=book.clone();
    for t in book.unused(){
        next=next.apply(site,&Op::Cashier{id:t.id}).map_err(|_|Error::Invalid)?;
    }
    let change=(q.1%100) as i64;
    if change>0{
        next.redeemed-=change;
        next.tickets.push(Ticket{id:u32::try_from(next.tickets.len()+1).map_err(|_|Error::Limit)?,
            from:site.into(),amount:change,used:None});
    }
    next.verify().map_err(|_|Error::Invalid)?;
    // All validation and allocation precede both mutations. The only payer is the in-memory
    // trial purse, synchronous on this fibre. There is no external payment or reload path.
    if !f.purse(false).pay(whole){return Err(Error::Declined)}
    *book=next;
    Ok(u64::from(whole)*100)
}

//! Eight-ball as it is played among friends: solids and stripes, the eight last, a foul gives the other the cue ball in hand.
use crate::balls::*;
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Side{Me,Him} impl Side{pub fn other(self)->Side{if self==Side::Me{Side::Him}else{Side::Me}} pub fn i(self)->usize{self as usize}}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Kind{Solids,Stripes} impl Kind{pub fn has(self,b:u8)->bool{match self{Kind::Solids=>(1..=7).contains(&b),_=>(9..=15).contains(&b)}} pub fn other(self)->Kind{if self==Kind::Solids{Kind::Stripes}else{Kind::Solids}}}
/// What one shot did, collected while the balls roll.
#[derive(Clone,Debug,Default)]pub struct Shot{pub first:Option<u8>,/** a cushion or a pocket after the first meeting */pub rail:bool,pub down:Vec<u8>,pub cue:bool,/** different balls that reached a cushion */pub spread:u16}
impl Shot{pub fn hear(&mut self,e:&Event){match *e{
    Event::Meet{a,b,..}=>{if self.first.is_none(){if a==0{self.first=Some(b)}else if b==0{self.first=Some(a)}}}
    Event::Band{ball,..}=>{if self.first.is_some(){self.rail=true}if ball!=0{self.spread|=1<<ball}}
    Event::Fell{ball,..}=>{if ball==0{self.cue=true}else{self.down.push(ball);if self.first.is_some(){self.rail=true}}}}}}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Foul{Scratch,NoHit,WrongBall,NoRail}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Word{/** he goes on */Again,/** the other is on */Next,Foul(Foul),/** the groups are settled: he has these */Takes(Kind),Won(Side),/** a break that went nowhere */Rerack}
#[derive(Clone,Debug)]pub struct Match{pub turn:Side,pub kind:[Option<Kind>;2],pub broke:bool,pub hand:bool,pub over:Option<Side>,pub shots:u32}
impl Match{
    pub fn new(first:Side)->Match{Match{turn:first,kind:[None;2],broke:false,hand:true,over:None,shots:0}}
    pub fn left(b:&Balls,k:Kind)->usize{(1..16).filter(|&i|k.has(i as u8)&&b.b[i].on==On::Table).count()}
    /// Balls he may hit first.
    pub fn mine(&self,b:&Balls,s:Side)->Vec<u8>{
        let on=|i:&u8|b.b[*i as usize].on==On::Table;
        match self.kind[s.i()]{None=>(1..=15).filter(|&i|i!=8||!self.broke).filter(on).collect(),Some(k)=>{let v:Vec<u8>=(1..=15).filter(|&i|k.has(i)).filter(on).collect();if v.is_empty(){vec![8]}else{v}}}
    }
    /// The balls lie still again. `b`: as they lie now, `before`: how many of his group were left when he played.
    pub fn judge(&mut self,s:&Shot,b:&Balls,before:Option<usize>)->Vec<Word>{
        let me=self.turn;let mut w=vec![];self.shots+=1;let breaking=!self.broke;self.broke=true;self.hand=false;
        let foul=if s.cue{Some(Foul::Scratch)}else if s.first.is_none(){Some(Foul::NoHit)}else if !breaking&&!self.first_ok(s.first.unwrap(),me,before){Some(Foul::WrongBall)}else if !breaking&&!s.rail{Some(Foul::NoRail)}else{None};
        if s.down.contains(&8){
            // on the break it wins, unless the cue ball went with it; otherwise only when it was due
            let due=breaking||before==Some(0);let who=if due&&foul.is_none(){me}else{me.other()};if let Some(f)=foul{w.push(Word::Foul(f))}self.over=Some(who);w.push(Word::Won(who));return w}
        if breaking&&foul.is_none()&&s.down.is_empty()&&s.spread.count_ones()<4{self.broke=false;self.hand=true;self.turn=me.other();w.push(Word::Rerack);return w}
        let mut good=!s.down.is_empty();
        if let Some(k)=self.kind[me.i()]{good=s.down.iter().any(|&d|k.has(d))}
        else if !breaking&&foul.is_none(){
            // the first ball that falls after the break settles who plays what
            if let Some(&d)=s.down.first(){let k=if Kind::Solids.has(d){Kind::Solids}else{Kind::Stripes};self.kind[me.i()]=Some(k);self.kind[me.other().i()]=Some(k.other());w.push(Word::Takes(k))}}
        if let Some(f)=foul{w.push(Word::Foul(f));self.turn=me.other();self.hand=true}
        else if good{w.push(Word::Again)}else{self.turn=me.other();w.push(Word::Next)}
        let _=b;w
    }
    fn first_ok(&self,f:u8,me:Side,before:Option<usize>)->bool{match self.kind[me.i()]{None=>f!=8,Some(k)=>if before==Some(0){f==8}else{k.has(f)}}}
}
#[cfg(test)]mod tests{
    use super::*;
    fn table(on:&[u8])->Balls{let mut b=Balls{b:[Ball::off();COUNT]};for &i in on{b.b[i as usize]=Ball::at([i as f64*0.08-0.6,0.1])}b}
    fn shot(first:u8,rail:bool,down:&[u8],cue:bool)->Shot{Shot{first:(first>0).then_some(first),rail,down:down.to_vec(),cue,spread:0xffff}}
    #[test]fn a_game_from_break_to_eight(){
        let all:Vec<u8>=(0..16).collect();let b=table(&all);let mut m=Match::new(Side::Me);assert!(m.hand);
        assert_eq!(m.judge(&shot(1,true,&[3],false),&b,None),[Word::Again]);assert_eq!(m.kind,[None,None]);assert_eq!(m.turn,Side::Me);
        assert_eq!(m.judge(&shot(2,true,&[12],false),&b,None),[Word::Takes(Kind::Stripes),Word::Again]);assert_eq!(m.kind[1],Some(Kind::Solids));
        assert_eq!(m.judge(&shot(9,true,&[],false),&b,Some(6)),[Word::Next]);assert_eq!(m.turn,Side::Him);
        assert_eq!(m.judge(&shot(9,true,&[],false),&b,Some(6)),[Word::Foul(Foul::WrongBall)]);assert!(m.hand);assert_eq!(m.turn,Side::Me);
        assert_eq!(m.judge(&shot(10,false,&[],false),&b,Some(6)),[Word::Foul(Foul::NoRail)]);assert_eq!(m.judge(&shot(1,true,&[1],true),&b,Some(6)),[Word::Foul(Foul::Scratch)]);assert_eq!(m.turn,Side::Me);
        assert_eq!(m.judge(&shot(8,true,&[8],false),&b,Some(0)),[Word::Won(Side::Me)]);
    }
    #[test]fn the_eight_too_early_or_with_the_cue_ball_loses(){
        let b=table(&[0,1,9]);for (s,k,win) in [(shot(8,true,&[8],false),2,false),(shot(8,true,&[8],true),0,false),(shot(8,true,&[8],false),0,true),(shot(9,true,&[9,8],false),1,false)]{let mut m=Match::new(Side::Him);m.broke=true;m.kind=[Some(Kind::Solids),Some(Kind::Stripes)];let w=m.judge(&s,&b,Some(k));assert_eq!(*w.last().unwrap(),Word::Won(if win{Side::Him}else{Side::Me}),"{s:?}");assert!(m.over.is_some())}
        let mut m=Match::new(Side::Me);assert_eq!(m.judge(&shot(1,true,&[8],false),&b,None),[Word::Won(Side::Me)]);
    }
    #[test]fn a_weak_break_is_racked_again_for_the_other(){let b=table(&[0,1,2]);let mut m=Match::new(Side::Me);let mut s=shot(1,false,&[],false);s.spread=0b110;assert_eq!(m.judge(&s,&b,None),[Word::Rerack]);assert_eq!(m.turn,Side::Him);assert!(!m.broke&&m.hand)}
    #[test]fn whom_he_may_hit(){let b=table(&[0,1,2,8,9]);let mut m=Match::new(Side::Me);m.broke=true;assert_eq!(m.mine(&b,Side::Me),[1,2,9]);m.kind=[Some(Kind::Stripes),Some(Kind::Solids)];assert_eq!(m.mine(&b,Side::Me),[9]);let c=table(&[0,1,8]);assert_eq!(m.mine(&c,Side::Me),[8])}
}

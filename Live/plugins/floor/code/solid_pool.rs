// Keeps the real things on the felt in step with what solid.rs says lies there. Objects are made once and used again: a card
// that goes back to the discard holder waits out of sight for its next hand. All of it runs on the script's own turn.
/// What the pool needs from the game. solid_stage.rs answers with natives, the tests with a list.
pub trait Shelf{
 /// The model can be used right now. Asks the game to load it when it is not there yet.
 fn ready(&mut self,key:u64)->bool;
 fn make(&mut self,key:u64,at:[f32;3])->Option<(u64,u64)>;
 fn alive(&mut self,id:(u64,u64))->bool;
 fn put(&mut self,id:(u64,u64),at:[f32;3],turn:[f32;3]);
 fn show(&mut self,id:(u64,u64),on:bool);
 fn toss(&mut self,id:(u64,u64));
}
#[derive(Clone,Copy,Debug)]
struct Piece{key:u32,thing:Thing,id:(u64,u64),at:[f32;3],turn:[f32;3],mark:u32}
#[derive(Clone,Copy,Debug)]
struct Spare{thing:Thing,id:(u64,u64),since:u32}
#[derive(Default)]
pub struct Pool{live:Vec<Piece>,spare:Vec<Spare>,mark:u32,look:usize,pub missing:u32,pub made:u32}
/// New objects a frame, so a big payout never costs a visible hitch.
const MAKE:usize=6;
/// Things out of use are kept this long, and never more than this many. A deck lies ready for as long as he is about.
const KEEP_MS:u32=600_000;
const KEEP:usize=170;
const FAR_AWAY:f32=0.0004;
impl Pool{
 pub fn count(&self)->usize{self.live.len()}
 /// Everything on the felt is as `want` says, or as near as this frame allows. True: nothing is missing.
 pub fn tick(&mut self,s:&mut impl Shelf,want:&[Prop],now:u32)->bool{
    self.mark=self.mark.wrapping_add(1);self.missing=0;let mut left=MAKE;
    for p in want{
       if let Some(i)=self.live.iter().position(|q|q.key==p.key){
          if self.live[i].thing!=p.thing{
             // the same card shows its other face: another model takes its place in the same frame
             let Some(id)=self.fetch(s,p,&mut left) else{self.live[i].mark=self.mark;self.missing+=1;continue};
             let old=self.live[i];self.live[i]=Piece{key:p.key,thing:p.thing,id,at:p.at,turn:p.turn,mark:self.mark};
             s.put(id,p.at,p.turn);s.show(id,true);s.show(old.id,false);self.spare.push(Spare{thing:old.thing,id:old.id,since:now});
             continue
          }
          let q=&mut self.live[i];q.mark=self.mark;
          if (0..3).any(|k|(q.at[k]-p.at[k]).abs()>FAR_AWAY||(q.turn[k]-p.turn[k]).abs()>0.002){q.at=p.at;q.turn=p.turn;s.put(q.id,p.at,p.turn)}
          continue
       }
       match self.fetch(s,p,&mut left){
          Some(id)=>{s.put(id,p.at,p.turn);s.show(id,true);self.live.push(Piece{key:p.key,thing:p.thing,id,at:p.at,turn:p.turn,mark:self.mark})}
          None=>self.missing+=1,
       }
    }
    let mark=self.mark;let spare=&mut self.spare;
    self.live.retain(|q|{if q.mark==mark{return true}s.show(q.id,false);spare.push(Spare{thing:q.thing,id:q.id,since:now});false});
    // one look a frame at what the game may have taken away by itself, one at what has waited too long
    if !self.live.is_empty(){self.look=(self.look+1)%self.live.len();if !s.alive(self.live[self.look].id){self.live.swap_remove(self.look);self.missing+=1}}
    if let Some(i)=self.spare.iter().position(|q|now.wrapping_sub(q.since)>KEEP_MS).or((self.spare.len()>KEEP).then_some(0)){let q=self.spare.remove(i);s.toss(q.id)}
    self.missing==0
 }
 /// Makes one thing before anybody asks for it and keeps it out of sight: making it at the table holds the hands up for
 /// two pictures. True: it is there.
 pub fn stock(&mut self,s:&mut impl Shelf,thing:Thing,at:[f32;3],now:u32)->bool{
    if self.spare.iter().any(|q|q.thing==thing)||self.live.iter().any(|q|q.thing==thing){return true}
    if !s.ready(thing.key()){return false}
    if let Some(id)=s.make(thing.key(),at){s.show(id,false);self.made+=1;self.spare.push(Spare{thing,id,since:now})}
    false
 }
 /// Moves one thing a little from where it was just laid: the hand that holds it is not quite where it was meant to be.
 pub fn nudge(&mut self,s:&mut impl Shelf,key:u32,by:[f32;3]){
    if by.iter().all(|b|b.abs()<0.0002){return}
    if let Some(q)=self.live.iter_mut().find(|q|q.key==key){for k in 0..3{q.at[k]+=by[k]}s.put(q.id,q.at,q.turn)}
 }
 fn fetch(&mut self,s:&mut impl Shelf,p:&Prop,left:&mut usize)->Option<(u64,u64)>{
    while let Some(i)=self.spare.iter().rposition(|q|q.thing==p.thing){let q=self.spare.swap_remove(i);if s.alive(q.id){return Some(q.id)}}
    if *left==0||!s.ready(p.thing.key()){return None}
    let id=s.make(p.thing.key(),p.at)?;*left-=1;self.made+=1;Some(id)
 }
 /// Nothing is left behind: the player went away, or the plugin is being taken out.
 pub fn clear(&mut self,s:&mut impl Shelf){for q in self.live.drain(..){s.toss(q.id)}for q in self.spare.drain(..){s.toss(q.id)}}
 pub fn rest(&mut self,s:&mut impl Shelf,now:u32){self.tick(s,&[],now);}
 pub fn empty(&self)->bool{self.live.is_empty()&&self.spare.is_empty()}
 pub fn ids(&self)->impl Iterator<Item=(u64,u64)>+'_{self.live.iter().map(|q|q.id).chain(self.spare.iter().map(|q|q.id))}
}
#[cfg(test)]
mod pool_tests{
 use super::*;
 #[derive(Default)]struct Mock{next:u64,there:Vec<(u64,u64,bool,[f32;3])>,cold:bool,puts:usize,made:usize}
 impl Mock{fn seen(&self)->Vec<u64>{let mut v:Vec<_>=self.there.iter().filter(|q|q.2).map(|q|q.1).collect();v.sort();v}}
 impl Shelf for Mock{
  fn ready(&mut self,_:u64)->bool{!self.cold}
  fn make(&mut self,key:u64,at:[f32;3])->Option<(u64,u64)>{self.next+=1;self.made+=1;self.there.push((self.next,key,true,at));Some((self.next,1))}
  fn alive(&mut self,id:(u64,u64))->bool{self.there.iter().any(|q|q.0==id.0)}
  fn put(&mut self,id:(u64,u64),at:[f32;3],_:[f32;3]){self.puts+=1;self.there.iter_mut().find(|q|q.0==id.0).unwrap().3=at}
  fn show(&mut self,id:(u64,u64),on:bool){if let Some(q)=self.there.iter_mut().find(|q|q.0==id.0){q.2=on}}
  fn toss(&mut self,id:(u64,u64)){self.there.retain(|q|q.0!=id.0)}
 }
 fn p(key:u32,thing:Thing,x:f32)->Prop{Prop{key,thing,at:[x,0.,0.],turn:[0.;3]}}
 #[test]fn things_come_move_go_and_come_back(){
    let (mut m,mut q)=(Mock::default(),Pool::default());let a=[p(1,Thing::Card(5),0.),p(2,Thing::Chips(1,2),1.)];
    assert!(q.tick(&mut m,&a,0));assert_eq!(m.seen().len(),2);let puts=m.puts;
    assert!(q.tick(&mut m,&a,16));assert_eq!(m.puts,puts,"what lies still is left alone");
    assert!(q.tick(&mut m,&[p(1,Thing::Card(5),0.2)],32));assert_eq!(m.seen(),vec![Thing::Card(5).key()]);
    assert!(q.tick(&mut m,&a,48));assert_eq!(m.made,2,"the chips are used again");
    q.clear(&mut m);assert!(m.there.is_empty()&&q.empty());
 }
 #[test]fn a_card_turns_in_one_frame(){
    let (mut m,mut q)=(Mock::default(),Pool::default());
    q.tick(&mut m,&[p(7,Thing::Card(0),0.)],0);assert!(q.tick(&mut m,&[p(7,Thing::Card(9),0.)],16));assert_eq!(m.seen(),vec![Thing::Card(9).key()]);
 }
 #[test]fn a_big_payout_is_spread_and_nothing_flickers_while_models_load(){
    let (mut m,mut q)=(Mock::default(),Pool::default());let v:Vec<_>=(0..15).map(|i|p(i,Thing::Chips((i%7)as u8,(i%5)as u8),i as f32)).collect();
    assert!(!q.tick(&mut m,&v,0));assert_eq!(m.made,MAKE);assert!(!q.tick(&mut m,&v,16));assert!(q.tick(&mut m,&v,32));assert_eq!(m.seen().len(),15);
    m.cold=true;let mut w=v.clone();w[0].thing=Thing::Card(3);assert!(!q.tick(&mut m,&w,48));assert_eq!(m.seen().len(),15,"the old face stays until the new one can come");
    m.cold=false;assert!(q.tick(&mut m,&w,64));
 }
 #[test]fn the_shelf_is_kept_small_and_losses_are_noticed(){
    let (mut m,mut q)=(Mock::default(),Pool::default());let mut t=0;
    for k in 0..400u32{t+=16;q.tick(&mut m,&[p(k,Thing::Card((k%53) as u8),0.),p(k+1000,Thing::Chips((k%7)as u8,(k%7)as u8),0.)],t);}
    assert!(m.there.len()<=KEEP+4,"{}",m.there.len());
    for _ in 0..KEEP+10{t+=KEEP_MS;q.tick(&mut m,&[],t);}assert!(m.there.is_empty());
    q.tick(&mut m,&[p(1,Thing::Ball,0.)],t);m.there.clear();q.tick(&mut m,&[p(1,Thing::Ball,0.)],t+16);q.tick(&mut m,&[p(1,Thing::Ball,0.)],t+32);assert_eq!(m.seen().len(),1);
 }
}

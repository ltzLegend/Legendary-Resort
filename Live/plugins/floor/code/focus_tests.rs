use super::{focus::*,host::Key,Id};
#[derive(Default)]
struct Fake{prompt:i32,owned:i32,click:bool,hide:usize,release:usize}
impl Ui for Fake{
 fn show(&mut self,_:&str)->i32{self.prompt+=1;self.prompt}
 fn accepted(&mut self,id:i32)->bool{assert_eq!(id,self.prompt);std::mem::take(&mut self.click)}
 fn hide(&mut self,id:i32){assert_eq!(id,self.prompt);self.hide+=1}
 fn acquire(&mut self)->i32{assert_eq!(self.owned,0);self.owned=7;7}
 fn release(&mut self,i:i32){assert_eq!(i,7);self.owned=0;self.release+=1}
 fn top(&self)->i32{self.owned}
}
const N:Option<Pad>=Some((0,0,0));
const A:Option<Pad>=Some((4096,0,0));
const P:Id=Id(1,2);
#[test]fn one_station_no_join_replay(){
 let mut ui=Fake::default();let mut f=State::default();
 let a=At::Floor(14,None);let b=At::Feature(0);
 f.begin(&mut ui,P,true,false,N,0,[0,0]); f.finish(&mut ui,11,false,N,Some((a,"Lagoon".into())));
 ui.click=true; f.begin(&mut ui,P,true,false,A,0,[0,0]);
 assert!(f.join(a)); assert!(!f.join(b)); assert_eq!((ui.hide,ui.owned),(1,7));
 f.finish(&mut ui,23,true,A,None);
 for i in 30..150{f.begin(&mut ui,P,true,true,A,0,[0,0]);assert_eq!(f.action,None);f.finish(&mut ui,i,true,A,None);}
 for (n,k) in [(N,None),(A,Some(Key::A)),(A,None),(N,None),(Some((1,0,0)),Some(Key::Up))]{
    f.begin(&mut ui,P,true,true,n,0,[0,0]);assert_eq!(f.action,k);f.finish(&mut ui,163,true,n,None);
 }
 f.finish(&mut ui,202,false,A,None);assert_eq!(ui.owned,7);
 f.finish(&mut ui,216,false,N,None);assert_eq!(ui.owned,7);
 f.finish(&mut ui,235,false,N,None);assert_eq!(ui.owned,0);assert_eq!(ui.release,1);
}
#[test]fn disconnect_chord_or_held_on_approach_cannot_wager(){
 let mut p=Press::default();
 for sample in [A,None,A,N,Some((0x1001,0,0)),A,Some((0,60,0)),A]{assert_eq!(p.read(true,sample,0,[0,0]),None)}
 p.read(true,N,0,[0,0]);p.read(false,N,0,[0,0]);assert_eq!(p.read(true,A,0,[0,0]),None)
}
#[test]fn right_stick_and_buttons_take_one_action_until_neutral(){
 let mut p=Press::default();
 for (x,y,k) in [(0,0,None),(25000,0,Some(Key::Right)),(29000,0,None),(-28000,0,None),(0,0,None),(0,31000,Some(Key::Up)),(0,0,None),(0,-30000,Some(Key::Down))]{
    assert_eq!(p.read(true,N,0,[x,y]),k)
 }
}
#[test]fn another_input_owner_suspends_actions(){
 let mut f=State::default();let mut u=Fake::default();
 f.begin(&mut u,P,true,true,N,0,[0,0]);assert_eq!(u.owned,7);u.owned=42;
 f.begin(&mut u,P,true,true,A,0,[0,0]);assert!(f.muted&&f.action.is_none());
 u.owned=7;f.begin(&mut u,P,true,true,A,0,[0,0]);assert_eq!(f.action,None);
 f.stop(&mut u);assert_eq!(u.owned,0)
}

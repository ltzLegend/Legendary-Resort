// The wheels turn in a plugin of their own (LegendaryRoulette47): it is told what happens at the table the player sits at, and
// shows the wheel, the ball, the dolly and the sign for it. What a spin lands on is settled before the ball runs, as it always was.
#[derive(Default)]
pub(crate) struct Caller{id:&'static str,round:bool,betting:bool,number:u8}
/// A wheel at a moment: a spin is on, bets are taken, the number of the running or the last spin (37 is 00), milliseconds left.
#[derive(Clone,Copy,Debug)]
pub(crate) struct Wheel{pub round:bool,pub betting:bool,pub number:u8,pub left:u64}
impl Caller{
 pub(crate) fn seen(&mut self,id:&'static str,w:Wheel)->Vec<String>{
    let mut out=if self.id!=id{let o=self.gone();self.id=id;o}else{Vec::new()};
    if w.round&&!self.round{self.number=w.number;out.push(format!("{{\"id\":\"{id}\",\"e\":\"spin\",\"n\":{},\"ms\":{}}}",w.number,w.left.max(1)))}
    if self.round&&!w.round{out.push(format!("{{\"id\":\"{id}\",\"e\":\"result\",\"n\":{}}}",self.number))}
    if w.betting&&!self.betting{out.push(format!("{{\"id\":\"{id}\",\"e\":\"open\"}}"))}
    self.round=w.round;self.betting=w.betting;out
 }
 /// The player got up.
 pub(crate) fn gone(&mut self)->Vec<String>{
    if self.id.is_empty(){return Vec::new()}
    let l=format!("{{\"id\":\"{}\",\"e\":\"leave\"}}",self.id);*self=Self::default();vec![l]
 }
}
/// The wheel of the table the player sits at, as the last picture had it.
static NOW:std::sync::Mutex<Option<Wheel>>=std::sync::Mutex::new(None);
pub(crate) fn set(w:Wheel){if let Ok(mut n)=NOW.lock(){*n=Some(w)}}
pub(crate) fn now()->Option<Wheel>{NOW.lock().ok().and_then(|n|*n)}
/// The dealer tells the wheels himself what he does there.
pub(crate) fn seated(id:&'static str){if let Ok(mut c)=CALLER.lock(){c.id=id}}
static CALLER:std::sync::Mutex<Caller>=std::sync::Mutex::new(Caller{id:"",round:false,betting:false,number:0});
pub(crate) fn wheel(id:&'static str,w:Wheel)->Vec<String>{CALLER.lock().map(|mut c|c.seen(id,w)).unwrap_or_default()}
pub(crate) fn nobody()->Vec<String>{CALLER.lock().map(|mut c|c.gone()).unwrap_or_default()}
/// The wheels have their own plugin in this start: the flat ball stays away.
pub(crate) fn wheels_turn()->bool{static T:std::sync::OnceLock<bool>=std::sync::OnceLock::new();*T.get_or_init(||crate::quick::loaded("LegendaryRoulette47.asi"))}
#[cfg(test)]
mod news_tests{
 use super::*;
 #[test]fn a_spin_is_told_once_from_the_first_bet_to_the_dolly(){
    let mut c=Caller::default();let w=|round,betting,left|Wheel{round,betting,number:37,left};let mut all=Vec::new();
    for _ in 0..3{all.extend(c.seen("07",w(false,true,0)))}
    for k in 0..5u64{all.extend(c.seen("07",w(true,false,9000-16*k)))}
    for _ in 0..3{all.extend(c.seen("07",w(false,false,0)))}
    for _ in 0..3{all.extend(c.seen("07",w(false,true,0)))}
    all.extend(c.gone());all.extend(c.gone());
    assert_eq!(all,[r#"{"id":"07","e":"open"}"#,r#"{"id":"07","e":"spin","n":37,"ms":9000}"#,r#"{"id":"07","e":"result","n":37}"#,r#"{"id":"07","e":"open"}"#,r#"{"id":"07","e":"leave"}"#]);
    let mut c=Caller::default();c.seen("07",w(false,true,0));assert_eq!(c.seen("T01",w(false,true,0)).len(),2,"the old table is left first");
 }
}

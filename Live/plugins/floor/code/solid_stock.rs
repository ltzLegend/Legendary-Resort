// Cards, chips and dice are made by scripts of their own. The hook's spawnObject waits for the game, two pictures each time, and it was called in the middle of the
// house's turn. With ten tables dealing, the turn stood still in every fourth picture (30 Dec 2026): the lines in the corner were gone in it, the dealers' hands
// stopped for it, and a button came late. Now an order is written down, one of these scripts makes the thing, out of sight, and the next picture that asks for it
// takes it.
struct Order{stage:usize,key:u64,at:V}
struct Lies{stage:usize,key:u64,id:Id,since:u32}
struct Stock{orders:std::collections::VecDeque<Order>,/** what is being made at this moment */hands:Vec<(usize,u64)>,made:Vec<Lies>,/** how often a thing was asked for in this turn */asked:Vec<(usize,u64,usize)>,shut:bool,count:u32}
static STOCK:std::sync::Mutex<Stock>=std::sync::Mutex::new(Stock{orders:std::collections::VecDeque::new(),hands:Vec::new(),made:Vec::new(),asked:Vec::new(),shut:false,count:0});
/// The thing if it lies ready, else it is ordered: as many as were asked for in this turn, not one more for every picture he has to wait. `early`: nobody waits for it.
fn from_stock(key:u64,at:V,early:bool)->Option<Id>{
 let stage=crate::display::stage_no();let mut s=STOCK.lock().ok()?;let s=&mut *s;
 if let Some(i)=s.made.iter().position(|m|m.key==key&&m.stage==stage){return Some(s.made.swap_remove(i).id)}
 let n=match s.asked.iter_mut().find(|a|a.0==stage&&a.1==key){Some(a)=>{a.2+=1;a.2}None=>{s.asked.push((stage,key,1));1}};
 let coming=s.orders.iter().filter(|o|o.stage==stage&&o.key==key).count()+s.hands.iter().filter(|h|**h==(stage,key)).count();
 if n>coming&&s.orders.len()<600&&!s.shut{let o=Order{stage,key,at};if early{s.orders.push_back(o)}else{s.orders.push_front(o)}}
 None
}
/// At the beginning of the house's turn. What nobody has fetched for half a minute goes back.
pub(super) fn stock_turn(now:u32){
 let mut old=vec![];if let Ok(mut s)=STOCK.lock(){s.asked.clear();if s.made.iter().any(|m|now.wrapping_sub(m.since)>30_000){s.made.retain(|m|{let keep=now.wrapping_sub(m.since)<=30_000;if !keep{old.push(m.id)}keep})}}
 for mut q in old{if yes(EXISTS,&[q.0,q.1]){call(TOSS,&[&mut q as *mut Id as u64]);}}
}
/// For the test run's line: made so far, ordered, lying ready.
pub(super) fn stock_said()->String{STOCK.lock().map_or(String::new(),|s|format!("stock made {} ordered {} ready {}",s.count,s.orders.len(),s.made.len()))}
pub(super) extern "C" fn stock_1(){stock()}
pub(super) extern "C" fn stock_2(){stock()}
pub(super) extern "C" fn stock_3(){stock()}
fn stock(){
 loop{
    let o={match STOCK.lock(){Ok(mut s)=>{if s.shut{return}let o=s.orders.pop_front();if let Some(o)=&o{s.hands.push((o.stage,o.key))}o}Err(_)=>None}};
    let Some(o)=o else{unsafe{scriptWait(0)}continue};
    let mut id=Id::default();let ok=unsafe{spawnObject(o.key,Xyz(o.at[0],o.at[1],o.at[2],0.),&mut id)}!=0&&id.valid();
    if ok{call(DISPLAY,&[id.0,id.1,0]);call(SOLID,&[id.0,id.1,0,0,0]);call(FREEZE,&[id.0,id.1,1]);call(RANGE,&[id.0,id.1,45]);}
    let mut left=false;if let Ok(mut s)=STOCK.lock(){if let Some(i)=s.hands.iter().position(|h|*h==(o.stage,o.key)){s.hands.swap_remove(i);}if ok{if s.shut{left=true}else{s.count+=1;s.made.push(Lies{stage:o.stage,key:o.key,id,since:read::<u32>(TIMER,&[]).unwrap_or(0)})}}}
    if left{call(TOSS,&[&mut id as *mut Id as u64]);}
    if !ok{unsafe{scriptWait(100)}}
 }
}
pub(super) fn stock_shut(){
 let ids:Vec<Id>=match STOCK.lock(){Ok(mut s)=>{s.shut=true;s.orders.clear();s.made.drain(..).map(|m|m.id).collect()}Err(_)=>vec![]};
 for mut q in ids{if yes(EXISTS,&[q.0,q.1]){call(TOSS,&[&mut q as *mut Id as u64]);}}
}

//! The meters of the main floor's progressives. One belongs to the Ultimate table: a straight flush in the first five cards takes a tenth of it, a royal
//! flush all of it. Three are shared by all blackjack tables, for three sevens: Mega (diamonds), Major (another suit), Minor (one colour). They climb all
//! the time, with what the other guests put in and with a part of every five dollars he bets himself; one that is taken begins again. They are kept beside
//! his wallet, with the moment, so that they have gone on climbing while he was away.
use std::sync::Mutex;use std::sync::atomic::{AtomicU8,AtomicU16,Ordering::Relaxed};
pub const ROYAL:usize=0;pub const MEGA:usize=1;pub const MAJOR:usize=2;pub const MINOR:usize=3;
/// In cents: where a meter begins, how high it goes, what comes in every second, what out of his five dollars goes into it, where it stood the first time (as
/// it is printed on the screens), and whether somebody else takes it one day when it is that high (it begins again then) or it waits for him up there.
pub struct Kind{pub seed:u64,pub top:u64,rate:u64,his:u64,first:u64,round:bool}
pub const KINDS:[Kind;4]=[
 Kind{seed:2_500_000,top:25_000_000,rate:9,his:100,first:2_541_862,round:false},
 Kind{seed:1_000_000,top:9_900_000,rate:5,his:60,first:1_240_673,round:true},
 Kind{seed:500_000,top:990_000,rate:3,his:30,first:561_820,round:true},
 Kind{seed:250_000,top:490_000,rate:2,his:20,first:279_455,round:true}];
#[cfg(test)]pub const SEED:u64=KINDS[ROYAL].seed;#[cfg(test)]pub const TOP:u64=KINDS[ROYAL].top;
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Meter{pub kind:usize,pub base:u64,pub since:u64}
impl Meter{
 fn of(&self)->&'static Kind{&KINDS[self.kind]}
 fn within(&self,c:u64)->u64{let k=self.of();if c<=k.top{c}else if k.round{k.seed+(c-k.top)%(k.top-k.seed)}else{k.top}}
 pub fn at(&self,now:u64)->u64{self.within(self.base+now.saturating_sub(self.since).min(100_000_000)*self.of().rate)}
 /// The same between two seconds, for the figures that run.
 pub fn fine(&self,ms:u64)->u64{self.within(self.base+ms.saturating_sub(self.since*1000).min(100_000_000_000)*self.of().rate/1000)}
 pub fn put(&mut self,now:u64,more:u64){self.base=(self.at(now)+more).min(self.of().top);self.since=now}
 pub fn hit(&mut self,now:u64,paid:u64,all:bool){let k=self.of();self.base=if all{k.seed}else{self.at(now).saturating_sub(paid).max(k.seed/5)};self.since=now}
 pub fn text(&self)->String{format!("{} {}\n",self.base,self.since)}
 pub fn read(kind:usize,t:&str)->Option<Meter>{let mut w=t.split_whitespace();let (a,b)=(w.next()?.parse().ok()?,w.next()?.parse().ok()?);let k=&KINDS[kind];(a<=k.top&&a>=k.seed/10).then_some(Meter{kind,base:a,since:b})}
}
type Four=[Meter;4];
fn fresh(t:u64)->Four{std::array::from_fn(|k|Meter{kind:k,base:KINDS[k].first,since:t})}
/// One line for each, in their order; a file from before there were four has one.
fn read(s:&str,t:u64)->Four{let mut m=fresh(t);for (k,l) in s.lines().take(4).enumerate(){if let Some(q)=Meter::read(k,l){m[k]=q}}m}
static METERS:Mutex<Option<Four>>=Mutex::new(None);
fn ms()->u64{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0,|d|d.as_millis() as u64)}
fn now()->u64{ms()/1000}
/// At the Ultimate table, whose sensor has a chip on it (chair 1 is the first bit); the same at a blackjack table, with its number in the upper byte.
pub(crate) static LIT:AtomicU8=AtomicU8::new(0);pub(crate) static EYES:AtomicU16=AtomicU16::new(0);
/// What has just been taken: cents, from which meter (1: a tenth of the Ultimate's; 2, 3, 4: Mega, Major, Minor), at which table.
static WON:Mutex<Option<(u64,u8,u8)>>=Mutex::new(None);
/// Beside the wallet; a test run has none and leaves his alone.
fn file()->Option<std::path::PathBuf>{#[cfg(test)]{None}#[cfg(not(test))]{if crate::adapter::testing(){return None}crate::tester_assets().ancestors().nth(3).map(|d|d.join("LegendaryProgressive.txt"))}}
fn with<T>(f:impl FnOnce(&mut Four,u64)->T)->T{
 let t=now();let mut m=METERS.lock().unwrap_or_else(|e|e.into_inner());
 let q=m.get_or_insert_with(||file().and_then(|p|std::fs::read_to_string(p).ok()).map_or_else(||fresh(t),|s|read(&s,t)));f(q,t)
}
fn keep(m:&Four){if let Some(p)=file(){let new=p.with_extension("new");if std::fs::write(&new,m.iter().map(|q|q.text()).collect::<String>()).is_ok(){let _=std::fs::rename(&new,&p);}}}
pub fn cents(k:usize)->u64{with(|m,t|m[k].at(t))}
pub fn dollars(k:usize)->u32{(cents(k)/100) as u32}
/// He has bet on the Ultimate's; on the sevens, which feed all three.
pub fn fed(){with(|m,t|{m[ROYAL].put(t,KINDS[ROYAL].his);keep(m)})}
pub fn fed7(){with(|m,t|{for k in [MEGA,MAJOR,MINOR]{m[k].put(t,KINDS[k].his)}keep(m)})}
/// The Ultimate's has paid so many dollars, all of it or a tenth.
pub fn hit(paid:u32,all:bool){with(|m,t|{m[ROYAL].hit(t,paid as u64*100,all);keep(m)});if let Ok(mut w)=WON.lock(){*w=Some((paid as u64*100,!all as u8,16))}}
/// Three sevens have taken Mega, Major or Minor at this table.
pub fn hit7(k:usize,paid:u32,table:u8){with(|m,t|{m[k].hit(t,paid as u64*100,true);keep(m)});if let Ok(mut w)=WON.lock(){*w=Some((paid as u64*100,k as u8+1,table))}}
/// For the tall screens at the tables: the meters three times a second, the sensors with a chip on them, and at once what has been won. `table`: where cards are
/// being dealt near him.
pub fn news(t:u32,table:Option<&[u8]>)->Option<String>{
 static TOLD:Mutex<(u32,[u64;4],u32)>=Mutex::new((0,[0;4],0));let mut q=TOLD.lock().unwrap_or_else(|e|e.into_inner());let age=t.wrapping_sub(q.0);
 let lit=if table==Some(b"16"){LIT.load(Relaxed)}else{0};let e=EYES.load(Relaxed);let eyes=if table.and_then(|t|std::str::from_utf8(t).ok()).and_then(|t|t.parse::<u16>().ok())==Some(e>>8)&&e>>8!=0{e}else{0};
 let seen=(lit as u32)<<16|eyes as u32;let won=WON.lock().ok().and_then(|mut w|w.take());
 if won.is_none()&&seen==q.2&&age<330{return None}let c=with(|m,_|{let n=ms();std::array::from_fn(|k|m[k].fine(n))});if won.is_none()&&seen==q.2&&c==q.1&&age<4000{return None}
 *q=(t,c,seen);let w=won.map_or(String::new(),|(w,what,at)|format!(",\"won\":{w},\"what\":{what},\"at\":{at}"));
 Some(format!("{{\"cents\":{},\"lit\":{lit},\"mega\":{},\"major\":{},\"minor\":{},\"bj\":{},\"eyes\":{}{w}}}",c[0],c[1],c[2],c[3],eyes>>8,eyes&255))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn it_climbs_is_fed_and_falls(){
    let mut m=Meter{kind:ROYAL,base:SEED,since:1000};assert_eq!(m.at(1000),SEED);assert_eq!(m.at(1010),SEED+90);m.put(1010,100);assert_eq!(m.at(1010),SEED+190);assert_eq!((m.fine(1_010_000),m.fine(1_010_500),m.fine(1_011_000)),(m.at(1010),m.at(1010)+4,m.at(1011)));
    let tenth=m.at(1010)/10;m.hit(1010,tenth,false);assert!(m.at(1010)<SEED&&m.at(1010)>SEED*8/10);m.hit(1020,m.at(1020),true);assert_eq!(m.at(1020),SEED);
    assert_eq!(m.at(1020+400_000_000),TOP);assert_eq!(Meter::read(ROYAL,&m.text()),Some(m));assert_eq!(Meter::read(ROYAL,"nothing"),None);assert_eq!(Meter::read(ROYAL,"5 5"),None);
 }
 #[test]fn the_three_of_the_sevens_have_always_as_many_figures(){
    // as they are printed: five figures before the point for Mega, four for the others, whoever takes them in the meantime
    for (k,lo,hi) in [(MEGA,1_000_000,9_999_999),(MAJOR,500_000,999_999),(MINOR,250_000,999_999)]{let mut m=Meter{kind:k,base:KINDS[k].first,since:7};
       for d in 0..900u64{let c=m.at(7+d*43_200);assert!((lo..=hi).contains(&c),"{k} {c}");assert!(m.fine((7+d*43_200)*1000)==c)}
       m.put(9,KINDS[k].his);assert!(m.at(9)>KINDS[k].first&&m.at(9)<KINDS[k].first+200);m.hit(9,m.at(9),true);assert_eq!(m.at(9),KINDS[k].seed);assert_eq!(Meter::read(k,&m.text()),Some(m));}
    // an old file has only the Ultimate's
    let f=read("2541990 1798000000\n",50);assert_eq!((f[0].base,f[0].since,f[1].base,f[3].since),(2_541_990,1_798_000_000,1_240_673,50));let all:String=f.iter().map(|q|q.text()).collect();assert_eq!(read(&all,99),f);
 }
 #[test]fn the_screens_hear_of_it(){
    LIT.store(0b101,Relaxed);EYES.store(9<<8|0b100,Relaxed);let a=news(1_000_000,Some(b"16")).unwrap();assert!(a.starts_with("{\"cents\":")&&a.contains(",\"lit\":5,\"mega\":")&&a.ends_with(",\"bj\":0,\"eyes\":0}"),"{a}");assert_eq!(news(1_000_100,Some(b"16")),None);
    let b=news(1_000_150,Some(b"09")).unwrap();assert!(b.contains("\"lit\":0,")&&b.ends_with(",\"bj\":9,\"eyes\":4}"),"{b}");assert!(news(1_000_200,None).unwrap().ends_with(",\"bj\":0,\"eyes\":0}"));
    hit(25_000,true);let w=news(1_000_250,None).unwrap();assert!(w.contains("\"won\":2500000,\"what\":0,\"at\":16"),"{w}");assert!(news(1_000_300,None).is_none());
    hit7(MEGA,12_400,9);let w=news(1_000_310,None).unwrap();assert!(w.contains("\"won\":1240000,\"what\":2,\"at\":9"),"{w}");hit7(MINOR,2_800,11);assert!(news(1_000_320,None).unwrap().contains("\"won\":280000,\"what\":4,\"at\":11"));LIT.store(0,Relaxed);EYES.store(0,Relaxed);
 }
 #[test]fn the_first_five_decide(){
    use resort_games::{cards::card,poker::best,uth::{progressive,envy}};
    let p=|c:[u8;5]|progressive(best(&c),5,25_418);
    assert_eq!(p([card(1,0),card(13,0),card(12,0),card(11,0),card(10,0)]),25_418);assert_eq!(p([card(9,0),card(13,0),card(12,0),card(11,0),card(10,0)]),2_541);
    assert_eq!(p([card(9,0),card(9,1),card(9,2),card(9,3),card(10,0)]),1500);assert_eq!(p([card(9,0),card(9,1),card(9,2),card(10,3),card(10,0)]),250);
    assert_eq!(p([card(2,0),card(13,0),card(12,0),card(11,0),card(10,0)]),200);assert_eq!(p([card(9,1),card(13,0),card(12,0),card(11,0),card(10,0)]),150);
    assert_eq!(p([card(9,0),card(9,1),card(9,2),card(10,3),card(12,0)]),45);assert_eq!(p([card(9,0),card(9,1),card(8,2),card(8,3),card(12,0)]),0);
    let e=|c:[u8;5]|envy(best(&c));assert_eq!((e([card(1,2),card(13,2),card(12,2),card(11,2),card(10,2)]),e([card(9,0),card(13,0),card(12,0),card(11,0),card(10,0)]),e([card(9,0),card(9,1),card(9,2),card(9,3),card(10,0)])),(5000,1500,0));
 }
}

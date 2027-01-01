//! The penthouse he can buy. An easel stands beside the lift upstairs; a step up to it brings the usual small prompt. The price goes
//! from his casino money (cash first, then both accounts), never from the game's own save. What he owns and what he has is kept in a
//! small file of its own, so the casino money lasts from one evening to the next. Test runs neither read nor write that file.
use super::*;
use focus::At;
/// Where he stands before the easel (site metres), and how near he has to be.
pub const EASEL:V=[-65.10,93.50,26.787];
/// Small enough that the lift beside it never speaks at the same time.
const NEAR:f32=0.72;
pub const PRICE:u64=50_000*100;
/// The second press counts within this time.
const SURE_MS:u32=9000;
/// Below this (all money together) the house lends him the first stake again.
const BROKE:u64=500*100;
pub const START:[u64;4]=[1_000_000,0,250_000,750_000];
/// Is he upstairs, close enough for the prompt?
pub fn near(p:V)->bool{(p[2]-EASEL[2]).abs()<1.4&&(p[0]-EASEL[0]).powi(2)+(p[1]-EASEL[1]).powi(2)<NEAR*NEAR}
/// Near his own three machines upstairs?
pub fn machines(p:V)->bool{(p[2]-EASEL[2]).abs()<1.4&&(-61.9..-56.6).contains(&p[0])&&(95.4..99.3).contains(&p[1])}
#[derive(Default)]
pub struct Home{pub owner:bool,asked:Option<u32>,told:Option<u32>,thanks:Option<u32>,actor:Id,kept:Option<[u64;4]>,looked:Option<u32>}
pub fn whole(cents:u64)->String{let s=ledger::dollars(cents as i64);s[..s.len()-3].to_string()}
impl Home{
    /// The offer for the small prompt. `price` in cents.
    pub fn offer(&mut self,p:V,t:u32,has:u64,price:u64)->Option<(At,String)>{
        if !near(p){self.asked=None;return None}
        if self.owner{return self.thanks.filter(|&a|t.wrapping_sub(a)<9000).map(|_|(At::Home(3),"Welcome home, Legend. The penthouse is yours".into()))}
        if has<price{return Some((At::Home(2),format!("The Legend Penthouse   {}   -   you have {}",whole(price),whole(has))))}
        if self.asked.is_some_and(|a|t.wrapping_sub(a)>=SURE_MS){self.asked=None}
        Some(if self.asked.is_some(){(At::Home(1),format!("Sure?   {} from your casino money",whole(price)))}else{(At::Home(0),format!("Buy the Legend Penthouse   {}",whole(price)))})
    }
    /// He pressed the button on that offer. True: take the money now.
    pub fn press(&mut self,at:At,t:u32)->bool{
        match at{At::Home(0)=>{self.asked=Some(t);false},At::Home(1) if self.asked.is_some_and(|a|(150..SURE_MS).contains(&t.wrapping_sub(a)))=>true,_=>false}
    }
    pub fn bought(&mut self,t:u32){self.owner=true;self.asked=None;self.thanks=Some(t);self.told=None}
    /// The other plugins hear every few seconds who owns it: the lift changes its words, the easel its board.
    pub fn word(&mut self,t:u32)->Option<&'static str>{
        if self.told.is_some_and(|a|t.wrapping_sub(a)<3000){return None}
        self.told=Some(t);Some(if self.owner{"{\"owner\":1}"}else{"{\"owner\":0}"})
    }
    /// Loads what was kept when a new character takes over, writes it when it changed. `file`: None in test runs.
    pub fn keep(&mut self,funds:&mut economy::Session,actor:Id,t:u32,file:Option<&std::path::Path>){
        let Some(file)=file else{return};if !actor.valid(){return}
        if self.actor!=actor{
            self.actor=actor;let (mut v,own)=std::fs::read_to_string(file).ok().map_or((START,false),|s|read(&s));
            if v.iter().sum::<u64>()<BROKE{v=START}
            self.owner|=own;funds.restore(actor,v);self.kept=None;self.looked=Some(t);return
        }
        if self.looked.is_some_and(|a|t.wrapping_sub(a)<2000){return}self.looked=Some(t);
        let Some(v)=funds.amounts(actor) else{return};
        if self.kept==Some(v){return}
        if std::fs::write(file,write(v,self.owner)).is_ok(){self.kept=Some(v)}
    }
    pub fn save_now(&mut self){self.kept=None;self.looked=None}
}
/// A word of the sportsbook about his money: take a stake, give a win, or neither (only say how much there is).
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Slip{pub id:u32,pub take:u64,pub give:u64}
pub fn slip(json:&str)->Option<Slip>{
    let n=|k:&str|{let i=json.find(k)?+k.len();let t:String=json[i..].chars().skip_while(|c|*c==' ').take_while(|c|c.is_ascii_digit()).collect();t.parse::<u64>().ok()};
    let s=Slip{id:n("\"id\":")?.try_into().ok()?,take:n("\"take\":").unwrap_or(0),give:n("\"give\":").unwrap_or(0)};
    // a stake is at most ten thousand dollars, a win what the longest price makes of it; both at once is nothing
    (s.take<=1_000_000&&s.give<=60_000_000&&(s.take==0||s.give==0)).then_some(s)
}
/// Does what the slip says and answers it.
pub fn serve(o:Slip,funds:&mut economy::Session,actor:Id)->String{
    let ok=if o.take>0{funds.spend(actor,o.take)}else if o.give>0{funds.earn(actor,o.give)}else{funds.amounts(actor).is_some()};
    format!("{{\"id\":{},\"ok\":{},\"spare\":{}}}",o.id,ok as u8,funds.spare(actor))
}
fn write(v:[u64;4],own:bool)->String{
    format!("# Casino money of the Legendary resort, in cents. It is not the game's own money. Delete this file to start again.\r\ncash {}\r\nchips {}\r\nchecking {}\r\nsavings {}\r\npenthouse {}\r\n",v[0],v[1],v[2],v[3],own as u8)
}
fn read(s:&str)->([u64;4],bool){
    let get=|k:&str|s.lines().filter_map(|l|l.trim().split_once(' ')).find(|(a,_)|*a==k).and_then(|(_,b)|b.trim().parse::<u64>().ok()).map(|n|n.min(chips::LIMIT/4/100*100));
    (["cash","chips","checking","savings"].map(|k|get(k).unwrap_or(0)),get("penthouse")==Some(1))
}
/// The price from LegendaryTune.txt (`homeprice 5000`, in dollars) or the usual one.
#[cfg(not(test))]
pub fn price()->u64{
    static P:std::sync::OnceLock<u64>=std::sync::OnceLock::new();
    *P.get_or_init(||crate::adapter::tune_text().lines().filter_map(|l|l.trim().strip_prefix("homeprice ")).find_map(|v|v.trim().parse::<u64>().ok()).map_or(PRICE,|v|v.clamp(1,10_000_000)*100))
}
#[cfg(test)]mod tests{
    use super::*;
    fn me()->Id{Id(7,9)}
    #[test]fn the_sportsbook_takes_and_gives(){
        let mut f=economy::Session::default();f.attach(me());f.restore(me(),[2_000_000,100_000,0,0]);assert_eq!(slip("{\"id\":7,\"take\":25000}"),Some(Slip{id:7,take:25_000,give:0}));assert_eq!(slip("{\"id\":7,\"take\":2500000}"),None);assert_eq!(slip("{\"take\":25}"),None);assert_eq!(slip("{\"id\":7,\"take\":5,\"give\":5}"),None);
        assert_eq!(serve(Slip{id:7,take:25_000,give:0},&mut f,me()),"{\"id\":7,\"ok\":1,\"spare\":1975000}");assert_eq!(serve(Slip{id:8,take:0,give:47_727},&mut f,me()),"{\"id\":8,\"ok\":1,\"spare\":2022727}");assert_eq!(serve(Slip{id:9,take:0,give:0},&mut f,me()),"{\"id\":9,\"ok\":1,\"spare\":2022727}");
        assert_eq!(f.amounts(me()),Some([2_022_727,100_000,0,0]));f.restore(me(),[1_000,0,0,0]);assert!(serve(Slip{id:3,take:25_000,give:0},&mut f,me()).contains("\"ok\":0"));
    }
    #[test]fn he_is_asked_twice_and_pays_once(){
        let mut f=economy::Session::default();f.attach(me());f.restore(me(),[2_000_000,100_000,1_500_000,2_500_000]);let mut h=Home::default();
        let has=f.spare(me());assert_eq!(has,6_000_000);
        let (a,s)=h.offer(EASEL,1000,has,PRICE).unwrap();assert_eq!(a,At::Home(0));assert!(s.ends_with("$50,000"),"{s}");assert!(!h.press(a,1000));
        let (b,_)=h.offer(EASEL,1016,has,PRICE).unwrap();assert_eq!(b,At::Home(1));assert!(!h.press(b,1100));assert!(h.press(b,1400));
        assert!(f.spend(me(),PRICE));h.bought(1400);assert_eq!(f.spare(me()),1_000_000);assert_eq!(f.amounts(me()),Some([0,100_000,0,1_000_000]));
        assert_eq!(h.offer(EASEL,1500,1_000_000,PRICE).unwrap().0,At::Home(3));assert!(h.offer(EASEL,20_000,1_000_000,PRICE).is_none());assert!(!h.press(At::Home(3),1600));
        assert_eq!(h.word(1500),Some("{\"owner\":1}"));assert!(h.word(1600).is_none());
    }
    #[test]fn without_the_money_or_the_second_press_nothing_happens(){
        let mut h=Home::default();let (a,s)=h.offer(EASEL,0,900_000,PRICE).unwrap();assert_eq!(a,At::Home(2));assert!(s.contains("$9,000"));assert!(!h.press(a,10));
        h.offer(EASEL,0,PRICE,PRICE);h.press(At::Home(0),100);assert_eq!(h.offer(EASEL,100+SURE_MS,PRICE,PRICE).unwrap().0,At::Home(0));assert!(h.offer([0.,0.,7.03],500,PRICE,PRICE).is_none());assert!(!h.press(At::Home(1),600));
        let mut f=economy::Session::default();f.attach(me());let v=f.amounts(me()).unwrap();assert!(!f.spend(me(),PRICE*9));assert_eq!(f.amounts(me()),Some(v));
    }
    #[test]fn his_money_lasts_until_the_next_evening(){
        let file=std::env::temp_dir().join(format!("legendary-wallet-{}.txt",std::process::id()));let _=std::fs::remove_file(&file);
        let mut f=economy::Session::default();f.attach(me());let mut h=Home::default();h.keep(&mut f,me(),0,Some(&file));assert_eq!(f.amounts(me()),Some(START));
        f.restore(me(),[300_000,77_500,250_000,6_000_000]);h.keep(&mut f,me(),2500,Some(&file));assert!(f.spend(me(),PRICE));h.bought(2600);h.save_now();h.keep(&mut f,me(),2700,Some(&file));let left=f.amounts(me()).unwrap();
        let mut g=economy::Session::default();g.attach(me());let mut k=Home::default();k.keep(&mut g,me(),50,Some(&file));assert_eq!(g.amounts(me()),Some(left));assert!(k.owner);
        std::fs::write(&file,write([0,1200,0,0],true)).unwrap();let mut g=economy::Session::default();g.attach(me());let mut k=Home::default();k.keep(&mut g,me(),50,Some(&file));assert_eq!(g.amounts(me()),Some(START));assert!(k.owner);
        std::fs::write(&file,"cash x\nchips -4\nnonsense").unwrap();let mut k=Home::default();let mut g=economy::Session::default();g.attach(me());k.keep(&mut g,me(),50,Some(&file));assert_eq!(g.amounts(me()),Some(START));assert!(!k.owner);
        let _=std::fs::remove_file(&file);
        // a test run keeps nothing
        let mut k=Home::default();let mut g=economy::Session::default();g.attach(me());k.keep(&mut g,me(),50,None);assert!(!file.exists());
    }
}

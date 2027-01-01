//! 41D credit rules. Deterministic port of slots-engine.js 1.2 with the titles-02 extensions.
//! A machine and its ledger convert whole credits to cents exactly once.
use crate::json::Json;

/// mulberry32, exactly as the JavaScript engine has it. next() is a float in [0, 1).
#[derive(Clone)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng { Rng(seed) }
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4_294_967_296.0
    }
    pub fn below(&mut self, n: usize) -> usize { (self.next() * n as f64).floor() as usize }
}

pub const MAX_REELS: usize = 5;
pub const MAX_ROWS: usize = 4;
/// grid[reel][row], row 0 at the top. Symbols are indexes into Game::symbols.
pub type Grid = [[u8; MAX_ROWS]; MAX_REELS];

#[derive(Debug, Clone, PartialEq)]
pub struct Win { pub symbol: u8, pub count: u8, pub ways: u32, pub pay: u64, pub line: Option<usize> }

#[derive(Debug, Clone)]
pub struct FreeSpin { pub stops: [u16; MAX_REELS], pub grid: Grid, pub wins: Vec<Win>, pub win: u64, pub added: u32, pub scatters: u32, pub sticky: Sticky }

#[derive(Debug, Clone)]
pub struct Feature { pub awarded: u32, pub played: u32, pub win: u64, pub spins: Vec<FreeSpin> }

#[derive(Debug, Clone)]
pub struct Spin {
    pub level: u32,
    /// What the spin cost, in credits.
    pub bet: u64,
    pub stops: [u16; MAX_REELS],
    pub grid: Grid,
    pub wins: Vec<Win>,
    pub scatters: u32,
    /// The scatter pay of the triggering spin, in credits (already inside `win`).
    pub scatter_win: u64,
    pub feature: Option<Feature>,
    pub hold: Option<Hold>, pub wheel: Option<Wheel>,
    /// Everything the spin paid, the feature included, in credits.
    pub win: u64,
}

pub struct Free { pub spins: [u32; 6], pub retrigger: [u32; 6], pub mult: u64, pub cap: u32, pub strips: Option<Vec<Vec<u8>>>, pub sticky_wild: Option<u8> }

pub struct Game {
    pub id: String,
    pub title: String,
    pub reels: usize,
    pub rows: usize,
    pub symbols: Vec<String>,
    pub wild: Option<u8>,
    pub scatter: Option<u8>,
    /// pays[symbol] = credits for 3, 4 and 5 reels at level 1; all zero for a symbol that never pays.
    pub pays: Vec<[u64; 3]>,
    pub scatter_pays: [u64; 6],
    pub free: Option<Free>,
    pub strips: Vec<Vec<u8>>,
    pub cost: u64,
    pub levels: Vec<u32>,
    /// One credit in cents, for each denomination the machine offers.
    pub denom_cents: Vec<u64>,
    pub lines: Vec<Vec<usize>>, pub wedges: Vec<String>, rules: Box<Rules>,
}

/// Values in hold grids are bet multiples. Zero is empty and -1 is a black pearl.
pub type Cells=[[i32;MAX_ROWS];MAX_REELS];
pub type Sticky=[[bool;MAX_ROWS];MAX_REELS];
#[derive(Debug,Clone,PartialEq)]
pub struct Hold {
    pub start:Cells,
    /// Step order is preserved even for empty respins: (reel, row, value).
    pub steps:Vec<Vec<(usize,usize,i32)>>,
    pub cells:Cells, pub stones:usize, pub blacks:usize,
    pub full:bool, pub rows:Vec<usize>, pub bet_multiple:u64, pub win:u64,
}
#[derive(Debug,Clone,PartialEq)]
pub struct Wheel {
    pub path:Vec<usize>, pub mode:String, pub mult:u64, pub credits:u64, pub win:u64,
    pub gems:usize, pub jackpot:bool,
}
impl Spin {
    /// Top Billing's wheel awards the free spins. Those records describe one win.
    pub fn bonus_win(&self)->u64 {
        if let Some(h)=&self.hold{h.win}
        else if let Some(w)=&self.wheel{w.win}
        else{self.feature.as_ref().map_or(0,|f|f.win)}
    }
    pub fn base_win(&self)->u64 { self.win-self.bonus_win() }
}
#[derive(Clone,Copy,PartialEq)]
enum Kind { Ways, Lines, Stepper1, Stepper3, Team3, Team5 }
struct Rules {
    kind:Kind,
    line_bet:u64,
    weight:Vec<Weights>,
    stepper:Option<Stepping>,
    classic:Vec<Classic>,
    mult:u64,
    expand:bool,
    hold:Option<HoldRules>,
    wheel:Option<WheelRules>,
}
struct Stepping {
    blank:Option<u8>,
    groups:Vec<(Vec<u8>,[u64;3])>,
    fallback:[[u64;3];2],
}
enum Match { Three(u8), Any(Vec<u8>), Cherries(u8) }
struct Classic { find:Match, pay:u64 }
struct HoldRules{
    symbol:u8, trigger:usize, respins:u32, land:f64, full:u64,
    chance:Option<f64>, cap:usize, values:Vec<i32>, weights:Weights, rows:Vec<u64>,
}
struct WheelRules{
    symbol:u8, count:usize, reels:Vec<usize>, mode:String, weights:Weights,
    chain:usize, spins:u32, gems:usize, prize:u64, slices:Vec<Wedge>,
}
struct Wedge { credits:u64, mult:u64, gem:bool, spins:u32 }

/// Like pickWeighted: a strict boundary and exactly one generator draw.
struct Weights { values:Vec<u64>, total:u64 }
impl Weights {
    fn new(values:Vec<u64>, n:usize)->Result<Self,String>{
        if values.len()!=n || n==0 || n>65535 || values.iter().any(|&v|v>1_000_000){
            return Err("weight count or range".into())
        }
        let total=values.iter().sum();
        if total==0{return Err("empty weighted distribution".into())}
        Ok(Self{values,total})
    }
    fn draw(&self,r:&mut Rng)->usize{
        let mut x=r.next()*self.total as f64;
        for (i,&v) in self.values.iter().enumerate(){x-=v as f64;if x<0.{return i}}
        self.values.len()-1
    }
}
fn bounded(j:&Json,low:u64,high:u64)->Result<u64,String>{
    j.int().filter(|&v|v>=0 && (low..=high).contains(&(v as u64))).map(|v|v as u64)
        .ok_or_else(||format!("expected integer {low}..{high}"))
}
fn optional(j:&Json,default:u64,high:u64)->Result<u64,String>{
    if j.is_null(){Ok(default)}else{bounded(j,0,high)}
}
fn chance(j:&Json)->Result<f64,String>{
    j.num().filter(|v|(0.0..=1.0).contains(v)).ok_or_else(||"invalid probability".into())
}
fn strings(j:&Json)->Result<Vec<String>,String>{
    j.arr().iter().map(|s|s.str().filter(|s|!s.is_empty()).map(String::from).ok_or_else(||"expected symbol".into())).collect()
}
fn id(names:&[String],s:&str)->Result<u8,String>{
    names.iter().position(|a|a==s).map(|v|v as u8).ok_or_else(||format!("unknown symbol {s}"))
}
fn symbol_names(j:&Json,names:&[String])->Result<Vec<u8>,String>{
    strings(j)?.iter().map(|s|id(names,s)).collect()
}
fn pay_table(j:&Json)->Result<[u64;3],String>{
    let mut a=[0;3];
    if j.is_null(){return Ok(a)}
    if j.arr().len()!=3{return Err("stepper pay levels".into())}
    for i in 0..3{a[i]=bounded(j.at(i),0,100_000)?}
    Ok(a)
}
/// Reconstruct the team library's circular symbol strips in rarity order.
fn team_strip(counts:&Json,n:usize)->Result<Vec<u8>,String>{
    let c=counts.arr().iter().map(|x|bounded(x,0,65535).map(|v|v as usize)).collect::<Result<Vec<_>,_>>()?;
    let size=c.iter().sum::<usize>();
    if c.len()!=n || !(1..=65535).contains(&size){return Err("team strip counts".into())}
    let mut out=vec![u8::MAX;size];
    let mut order=(0..n).collect::<Vec<_>>();order.sort_by_key(|&s|(c[s],s));
    for s in order{
        for k in 0..c[s]{
            let mut at=((k*size+size/(2*c[s]))/c[s]+s)%size;
            while out[at]!=u8::MAX{at=(at+1)%size}
            out[at]=s as u8
        }
    }
    Ok(out)
}

impl HoldRules {
    fn load(j:&Json,names:&[String],reels:usize,rows:usize)->Result<Option<Self>,String>{
        if j.is_null(){return Ok(None)}
        let values=j.get("values").arr().iter().map(|v|bounded(v,1,10000).map(|n|n as i32)).collect::<Result<Vec<_>,_>>()?;
        let weights=Weights::new(j.get("weights").arr().iter().map(|v|bounded(v,0,1000000)).collect::<Result<Vec<_>,_>>()?,values.len())?;
        let black=j.get("black");
        let (p,cap)=if black.is_null(){(None,0)}else{(Some(chance(black.get("chance"))?),bounded(black.get("max"),1,20)? as usize)};
        let bonus=j.get("rowBonus").arr().iter().map(|x|bounded(x,0,10000)).collect::<Result<Vec<_>,_>>()?;
        if !bonus.is_empty() && bonus.len()!=rows{return Err("row bonuses".into())}
        Ok(Some(Self{
            symbol:id(names,j.get("symbol").str().ok_or("held symbol")?)?,
            trigger:bounded(j.get("trigger"),1,(reels*rows) as u64)? as usize,
            respins:bounded(j.get("respins"),1,10)? as u32,land:chance(j.get("land"))?,
            full:bounded(j.get("full"),0,100000)?,chance:p,cap,values,weights,rows:bonus
        }))
    }
    fn draw(&self,rng:&mut Rng)->i32{
        if self.chance.is_some_and(|p|rng.next()<p){-1}else{self.values[self.weights.draw(rng)]}
    }
    fn award(&self,g:&Game,grid:&Grid,bet:u64,rng:&mut Rng,detail:bool)->Option<Hold>{
        let mut stones=g.count(grid,Some(self.symbol)) as usize;
        if stones<self.trigger{return None}
        let n=g.reels*g.rows;
        let mut cells=[[0;MAX_ROWS];MAX_REELS];
        for i in 0..g.reels{for r in 0..g.rows{if grid[i][r]==self.symbol{cells[i][r]=self.draw(rng)}}}
        let start=cells;let mut steps=Vec::new();let mut left=self.respins;
        while left>0 && stones<n {
            let before=stones;let mut landed=Vec::new();
            for i in 0..g.reels{for r in 0..g.rows{
                if cells[i][r]==0 && rng.next()<self.land{
                    let value=self.draw(rng);
                    cells[i][r]=value;stones+=1;
                    if detail{landed.push((i,r,value))}
                }
            }}
            left=if stones>before{self.respins}else{left-1};
            if detail{steps.push(landed)}
        }
        let blacks=cells.iter().flatten().filter(|&&x|x<0).count().min(self.cap);
        let mut mult=cells.iter().flatten().map(|&x|x.max(0) as u64).sum::<u64>()*(1+blacks as u64);
        let mut rows=Vec::new();
        for (r,&pay) in self.rows.iter().enumerate(){
            if cells[..g.reels].iter().all(|col|col[r]!=0){rows.push(r);mult+=pay}
        }
        let full=stones==n;
        if full{mult+=self.full}
        Some(Hold{start,steps,cells,stones,blacks,full,rows,bet_multiple:mult,win:mult*bet})
    }
}
impl WheelRules{
    fn load(j:&Json,names:&[String],reels:usize,labels:&mut Vec<String>)->Result<Option<Self>,String>{
        if j.is_null(){return Ok(None)}
        let mode=j.get("mode").str().unwrap_or("chain");
        let mut slices=Vec::new();let mut weights=Vec::new();
        for w in j.get("wheel").arr(){
            labels.push(w.get("label").str().ok_or("wheel label")?.to_owned());
            let wt=if !w.get("tier").is_null(){0}else{bounded(w.get("weight"),1,1_000_000)?};
            let v=Wedge{credits:optional(w.get("credits"),0,100_000)?,mult:optional(w.get("mult"),0,10)?,
                gem:matches!(w.get("gem"),Json::Bool(true)),spins:optional(w.get("spins"),0,60)? as u32};
            if wt>0 && !match mode{
                "chain"=>v.credits>0 || v.mult>0,
                "triple"=>v.credits>0,
                "gems"=>v.credits>0 || v.gem,
                "free"=>v.mult>0 && v.spins>0,_=>false
            }{return Err("invalid bonus wedge".into())}
            slices.push(v);weights.push(wt)
        }
        // Every chain must have a reachable cash wedge once the chain is full.
        if mode=="chain" && !slices.iter().zip(&weights).any(|(w,&n)|n>0 && w.mult==0 && w.credits>0){
            return Err("chain has no terminal prize".into())
        }
        let on=j.get("reels").arr().iter().map(|x|bounded(x,0,reels as u64-1).map(|i|i as usize)).collect::<Result<Vec<_>,_>>()?;
        let count=optional(j.get("count"),0,20)? as usize;
        if on.is_empty() && count==0{return Err("missing wheel trigger".into())}
        Ok(Some(Self{mode:mode.to_string(),symbol:id(names,j.get("symbol").str().ok_or("wheel symbol")?)?,
            count,reels:on,weights:Weights::new(weights,slices.len())?,slices,
            chain:if mode=="chain"{bounded(j.get("maxChain"),1,4)? as usize}else{0},
            spins:if mode=="triple"{bounded(j.get("spins"),1,20)? as u32}else{0},
            gems:if mode=="gems"{bounded(j.get("gemsToWin"),1,20)? as usize}else{0},
            prize:if mode=="gems"{bounded(j.get("gemPrize"),1,100000)?}else{0},
        }))
    }
    fn award(&self,g:&Game,spin:&mut Spin,rng:&mut Rng,detail:bool){
        let ok=if self.count>0{g.count(&spin.grid,Some(self.symbol)) as usize>=self.count}
            else{self.reels.iter().all(|&i|spin.grid[i][..g.rows].contains(&self.symbol))};
        if !ok{return}
        let mut f=Wheel{path:Vec::new(),mode:self.mode.clone(),mult:1,credits:0,win:0,gems:0,jackpot:false};
        let level=spin.level as u64;
        match self.mode.as_str(){
            "chain"=>loop{
                let i=self.weights.draw(rng);let wedge=&self.slices[i];
                if wedge.mult>0{
                    if f.path.len()<self.chain{f.mult*=wedge.mult;f.path.push(i)}
                    continue
                }
                f.path.push(i);f.credits=wedge.credits;f.win=f.credits*f.mult*level;break
            },
            "triple"=>{
                for _ in 0..self.spins{
                    let i=self.weights.draw(rng);f.path.push(i);f.credits+=self.slices[i].credits;
                }
                f.win=f.credits*level;
            },
            "gems"=>loop{
                let i=self.weights.draw(rng);f.path.push(i);let w=&self.slices[i];
                if w.gem{
                    f.gems+=1;
                    if f.gems<self.gems{continue}
                    f.jackpot=true;f.win=self.prize*spin.bet;
                }else{f.credits=w.credits;f.win=f.credits*level}
                break
            },
            "free"=>{
                let i=self.weights.draw(rng);f.path.push(i);let w=&self.slices[i];
                let feature=g.free_round(w.spins,w.mult,60,spin.level,spin.bet,rng,detail);
                f.win=feature.win;spin.feature=Some(feature)
            },
            _=>unreachable!(),
        }
        spin.wheel=Some(f)
    }
}

impl Game {
    pub fn load(text:&str)->Result<Self,String>{Self::load_machine(text,false)}
    /// Choose the original library's high-floor count table and stake when supplied.
    /// External denomination choices remain explicit machine configuration.
    pub fn load_machine(text:&str,high:bool)->Result<Self,String>{
        let j=Json::parse(text)?;
        let kind=match j.get("type").str(){
            Some("team3")=>Kind::Team3,Some("team5")=>Kind::Team5,Some("stepper1")=>Kind::Stepper1,
            Some("stepper3")=>Kind::Stepper3,Some("ways")=>Kind::Ways,Some("lines")=>Kind::Lines,
            _=>return Err("unsupported machine type".into())
        };
        let reels=bounded(j.get("reels"),3,MAX_REELS as u64)? as usize;
        let rows=bounded(j.get("rows"),1,MAX_ROWS as u64)? as usize;
        let step=matches!(kind,Kind::Stepper1|Kind::Stepper3);
        let team=matches!(kind,Kind::Team3|Kind::Team5);
        if (step||kind==Kind::Team3) && (reels!=3||rows!=3) || kind==Kind::Team5 && (reels!=5||rows!=3){
            return Err("wrong dimensions".into())
        }
        let mut symbols=strings(j.get("symbols"))?;
        if symbols.len()>=255 || symbols.iter().enumerate().any(|(i,v)|symbols[..i].contains(v)){return Err("symbol count or duplicate".into())}
        let machine=j.get("machines").get(if high{"high"}else{"main"});
        let line_bet=if team{bounded(machine.get("lineBet"),1,100)?}else{1};
        let mut strips=Vec::new();
        let mut weight=Vec::new();
        if team{
            for s in machine.get("counts").arr(){strips.push(team_strip(s,symbols.len())?)}
        }else{
            let mut strip=|s:&Json|->Result<Vec<u8>,String>{
                let names=strings(s)?;
                if names.is_empty() || names.len()>65535{return Err("empty or long strip".into())}
                let mut reel=Vec::new();
                for name in names{
                    if !symbols.contains(&name){
                        if symbols.len()>=254{return Err("symbol table full".into())}
                        symbols.push(name.clone())
                    }
                    reel.push(id(&symbols,&name)?)
                }
                Ok(reel)
            };
            if kind==Kind::Stepper1{
                let band=strip(j.get("strip"))?;
                for w in j.get("weights").arr(){
                    weight.push(Weights::new(w.arr().iter().map(|c|bounded(c,0,1000000)).collect::<Result<Vec<_>,_>>()?,band.len())?);
                    strips.push(band.clone())
                }
            }else{
                for s in j.get("strips").arr(){strips.push(strip(s)?)}
            }
        }
        if strips.len()!=reels{return Err("strip count".into())}
        let mut lines=Vec::new();
        for line in j.get("lines").arr(){
            if line.arr().len()!=reels{return Err("payline reel count".into())}
            lines.push(line.arr().iter().map(|x|bounded(x,0,rows as u64-1).map(|i|i as usize)).collect::<Result<Vec<_>,_>>()?)
        }
        if kind==Kind::Stepper1{lines.push(vec![1;3])}
        if (kind!=Kind::Ways && lines.is_empty()) || lines.len()>100 || kind==Kind::Stepper3 && lines.len()!=3{
            return Err("payline count".into())
        }
        let levels=j.get(if step{"coins"}else{"levels"}).arr().iter().map(|n|
            bounded(n,1,if step{3}else{1000}).map(|v|v as u32)).collect::<Result<Vec<_>,_>>()?;
        if levels.is_empty(){return Err("missing bet levels".into())}
        let denom_cents=j.get("denom").arr().iter().map(|d|{
            let n=d.num().ok_or("denomination")?*100.;
            if !(1.0..=100_000.0).contains(&n) || (n.round()-n).abs()>1e-6{return Err("invalid cent denomination")}
            Ok(n.round() as u64)
        }).collect::<Result<Vec<_>,_>>()?;
        if denom_cents.is_empty(){return Err("missing denominations".into())}
        let cost=if team{lines.len() as u64*line_bet}else if step{1}else{bounded(j.get("cost"),1,10000)?};
        let wild=if team{Some(id(&symbols,"WILD")?)}else{j.get("wild").str().map(|s|id(&symbols,s)).transpose()?};
        let scatter=if kind==Kind::Team5{Some(id(&symbols,"SCATTER")?)}else{j.get("scatter").str().map(|s|id(&symbols,s)).transpose()?};
        let mut pays=vec![[0;3];symbols.len()];
        let pj=j.get("pays");
        if kind!=Kind::Team3{
            for (key,value) in pj.obj().ok_or("missing pays")?{
                if kind==Kind::Stepper1 && matches!(key.as_str(),"A7"|"AB"|"C2"|"C1"){continue}
                let i=id(&symbols,key)? as usize;
                if kind==Kind::Stepper3{pays[i]=[bounded(value,0,100000)?;3]}
                else{
                    if value.arr().len()!=if kind==Kind::Stepper1{3}else{reels-2}{return Err("pay row length".into())}
                    for (n,x) in value.arr().iter().enumerate(){pays[i][n]=bounded(x,0,100000)?}
                }
            }
        }
        let mult=optional(j.get(if step{"wildMult"}else{"mult"}),1,10)?;
        let mut classic=Vec::new();
        if kind==Kind::Team3{
            let _=id(&symbols,"CHERRY")?;
            for rule in j.get("rules").arr(){
                let find=if let Some(sym)=rule.get("three").str(){Match::Three(id(&symbols,sym)?)}
                    else if !rule.get("any").arr().is_empty(){Match::Any(symbol_names(rule.get("any"),&symbols)?)}
                    else{Match::Cherries(bounded(rule.get("cherries"),1,3)? as u8)};
                classic.push(Classic{find,pay:bounded(rule.get("pay"),1,100000)?})
            }
            if classic.is_empty(){return Err("no classic rules".into())}
        }
        let stepper=if step{
            if wild.is_none(){return Err("missing stepper wild".into())}
            let mut groups=Vec::new();
            for x in j.get("groups").arr(){
                groups.push((symbol_names(x.get("symbols"),&symbols)?,pay_table(pj.get(x.get("key").str().ok_or("stepper group")?))?))
            }
            Some(Stepping{blank:j.get("blank").str().map(|s|id(&symbols,s)).transpose()?,groups,
                fallback:[pay_table(pj.get("C1"))?,pay_table(pj.get("C2"))?]})
        }else{None};
        let mut scatter_pays=[0;6];let fj=j.get("free");
        let free=if scatter.is_some(){
            let mut spins=[0;6];let mut retrigger=[0;6];
            for i in 3..=5{
                let key=i.to_string();
                let pay=if kind==Kind::Team5{j.get("scatterPays").at(i-3)}else{j.get("scatterPays").get(&key)};
                scatter_pays[i]=bounded(pay,0,100000)?;
                let n=if kind==Kind::Team5{fj.get("spins")}else{fj.get("spins").get(&key)};
                spins[i]=bounded(n,1,100)? as u32;
                retrigger[i]=optional(fj.get("retrigger").get(&key),0,100)? as u32;
            }
            let alt=if fj.get("strips").is_null(){None}else{
                let v=fj.get("strips").arr().iter().map(|q|symbol_names(q,&symbols)).collect::<Result<Vec<_>,_>>()?;
                if v.len()!=reels || v.iter().any(|s|s.is_empty()||s.len()>65535){return Err("free strip shape".into())}
                Some(v)
            };
            Some(Free{spins,retrigger,mult:optional(fj.get("mult"),1,100)?,cap:optional(fj.get("cap"),100,100)? as u32,
                      strips:alt,sticky_wild:fj.get("stickyWild").str().map(|s|id(&symbols,s)).transpose()?})
        }else{None};
        let mut wedges=Vec::new();
        let rules=Box::new(Rules{kind,line_bet,weight,stepper,classic,mult,
            expand:matches!(fj.get("expandWild"),Json::Bool(true)),
            hold:HoldRules::load(j.get("hold"),&symbols,reels,rows)?,
            wheel:WheelRules::load(j.get("bonus"),&symbols,reels,&mut wedges)?
        });
        Ok(Game{id:j.get("id").str().ok_or("missing game ID")?.to_owned(),
            title:j.get("title").str().ok_or("missing title")?.to_owned(),reels,rows,symbols,wild,scatter,pays,
            scatter_pays,free,strips,cost,levels,denom_cents,lines,wedges,rules})
    }

    pub fn symbol(&self, name: &str) -> Option<u8> { self.symbols.iter().position(|s| s == name).map(|i| i as u8) }

    fn grid_at(&self, stops: &[u16; MAX_REELS], strips: &[Vec<u8>]) -> Grid {
        let mut g = [[0u8; MAX_ROWS]; MAX_REELS];
        for i in 0..self.reels { let s = &strips[i]; for r in 0..self.rows { g[i][r] = s[(stops[i] as usize + r) % s.len()]; } }
        g
    }
    fn random_stops(&self, rng: &mut Rng, strips: &[Vec<u8>]) -> [u16; MAX_REELS] {
        let mut st = [0u16; MAX_REELS];
        for i in 0..self.reels { st[i] = rng.below(strips[i].len()) as u16; }
        st
    }
    fn count(&self, g: &Grid, sym: Option<u8>) -> u32 {
        let Some(s) = sym else { return 0 };
        let mut n = 0;
        for i in 0..self.reels { for r in 0..self.rows { if g[i][r] == s { n += 1; } } }
        n
    }
    /// Matching symbols on adjacent reels from the left, any rows. Pay = table value x number of ways.
    fn eval_ways(&self, g: &Grid, sticky: Option<&[[bool; MAX_ROWS]; MAX_REELS]>) -> (u64, Vec<Win>) {
        let (mut total, mut wins, mut seen) = (0u64, Vec::new(), vec![false; self.symbols.len()]);
        for r0 in 0..self.rows {
            let s = g[0][r0];
            if seen[s as usize] || self.pays[s as usize] == [0, 0, 0] { continue; }
            seen[s as usize] = true;
            let (mut ways, mut len) = (1u32, 0usize);
            for i in 0..self.reels {
                let mut c = 0;
                for r in 0..self.rows { let x = g[i][r]; if x == s || Some(x) == self.wild || sticky.map_or(false, |st| st[i][r]) { c += 1; } }
                if c == 0 { break; }
                ways *= c; len += 1;
            }
            if len >= 3 { let pay = self.pays[s as usize][len - 3] * ways as u64; if pay > 0 { total += pay; wins.push(Win { symbol: s, count: len as u8, ways, pay, line:None }); } }
        }
        (total, wins)
    }

    /// Triple Legend stores its middle stop. Every other cabinet stores the top stop.
    pub fn display_grid(&self,stops:&[u16;MAX_REELS])->Grid{
        if self.rules.kind!=Kind::Stepper1{return self.grid_at(stops,&self.strips)}
        let mut first=*stops;
        for (i,s) in self.strips.iter().enumerate(){first[i]=((stops[i] as usize+s.len()-1)%s.len()) as u16}
        self.grid_at(&first,&self.strips)
    }
    fn scatter_count(&self,grid:&Grid)->u32{
        if self.rules.kind==Kind::Team5{
            let s=self.scatter.unwrap();
            grid[..self.reels].iter().filter(|c|c[..self.rows].contains(&s)).count() as u32
        }else{self.count(grid,self.scatter)}
    }
    fn stepper_pay(&self,a:[u8;3],level:u32)->(u8,u64){
        let f=self.rules.stepper.as_ref().unwrap();
        let wild=self.wild.unwrap();
        let n=a.iter().filter(|&&s|s==wild).count();
        let i=if self.rules.kind==Kind::Stepper1{level as usize-1}else{0};
        let first=a.iter().copied().find(|&x|x!=wild);
        let Some(s)=first else{return (wild,self.pays[wild as usize][i])};
        if !a.iter().any(|&v|Some(v)==f.blank){
            let mult=self.rules.mult.pow(n as u32);
            if a.iter().all(|&v|v==s||v==wild) && self.pays[s as usize][i]>0{return (s,self.pays[s as usize][i]*mult)}
            for (syms,pay) in &f.groups{
                if a.iter().all(|v|*v==wild||syms.contains(v)){return (s,pay[i]*mult)}
            }
        }
        if n!=0{(wild,f.fallback[n-1][i])}else{(s,0)}
    }
    fn classic_pay(&self,a:[u8;3],level:u32)->(u8,u64){
        let wild=self.wild.unwrap();let cherry=self.symbol("CHERRY").unwrap();
        let n=a.iter().filter(|&&s|s==wild).count();
        let mut best=(a[0],0);
        for rule in &self.rules.classic{
            let (ok,s,boost)=match &rule.find{
                Match::Three(q) if *q==wild=>(n==3,wild,false),
                Match::Three(q)=>(n<3 && a.iter().all(|&s|s==*q||s==wild),*q,true),
                Match::Any(q)=>(n<3 && a.iter().all(|s|q.contains(s)||*s==wild),
                    a.iter().copied().find(|&s|s!=wild).unwrap_or(wild),true),
                Match::Cherries(k)=>(a.iter().filter(|&&s|s==cherry).count()>=*k as usize,cherry,false)
            };
            if ok{
                let pay=rule.pay*if boost{self.rules.mult.pow(n as u32)}else{1};
                if pay>best.1{best=(s,pay)}
            }
        }
        (best.0,best.1*self.rules.line_bet*level as u64)
    }
    /// Result records follow the reference. Team, stepper and ways pay scales differ.
    /// Consumers should use Spin::base_win() rather than infer money from highlights.
    fn evaluate(&self,g:&Grid,level:u32,mult:u64,sticky:Option<&Sticky>)->(u64,Vec<Win>){
        let kind=self.rules.kind;
        if kind==Kind::Ways{
            let (pay,rows)=self.eval_ways(g,sticky);return (pay*level as u64*mult,rows)
        }
        let mut win=0;let mut wins=Vec::new();
        for (li,l) in self.lines.iter().enumerate(){
            if kind==Kind::Stepper3 && li>=level as usize{break}
            let a=g[0][l[0]];
            let (symbol,count,pay)=match kind {
                Kind::Team3|Kind::Stepper1|Kind::Stepper3=>{
                    let symbols=[a,g[1][l[1]],g[2][l[2]]];
                    let (s,p)=if kind==Kind::Team3{self.classic_pay(symbols,level)}else{self.stepper_pay(symbols,level)};
                    (s,3,p)
                }
                _=>{
                    if kind==Kind::Team5 && (Some(a)==self.wild || Some(a)==self.scatter){continue}
                    let mut len=1;
                    while len<self.reels && (g[len][l[len]]==a || Some(g[len][l[len]])==self.wild){len+=1}
                    if len<3{continue}
                    let p=self.pays[a as usize][len-3];
                    let p=if kind==Kind::Team5{p*level as u64*self.rules.line_bet*mult}else{p};
                    (a,len as u8,p)
                }
            };
            if pay!=0{
                wins.push(Win{symbol,count,ways:1,pay,line:Some(li)});
                win+=if kind==Kind::Lines{pay*level as u64*mult}else{pay};
            }
        }
        (win,wins)
    }
    fn free_round(&self,awarded:u32,mult:u64,cap:u32,level:u32,bet:u64,rng:&mut Rng,detail:bool)->Feature{
        let mut out=Feature{awarded,played:0,win:0,spins:Vec::new()};
        let f=self.free.as_ref();
        let mut left=awarded;
        let mut sticky=[[false;MAX_ROWS];MAX_REELS];
        let strips=f.and_then(|f|f.strips.as_deref()).unwrap_or(&self.strips);
        while left>0 && out.played<cap{
            left-=1;out.played+=1;
            let stops=self.random_stops(rng,strips);
            let mut grid=self.grid_at(&stops,strips);
            let scatters=self.scatter_count(&grid);
            if let Some(sw)=f.and_then(|f|f.sticky_wild){
                for i in 1..self.reels{for r in 0..self.rows{sticky[i][r]|=grid[i][r]==sw}}
            }
            if self.rules.expand{
                if let Some(w)=self.wild{
                    for i in 0..self.reels{
                        let wide=grid[i][..self.rows].contains(&w);
                        sticky[i][..self.rows].fill(wide);
                        if wide{grid[i][..self.rows].fill(w)}
                    }
                }
            }
            let (mut win,wins)=self.evaluate(&grid,level,mult,Some(&sticky));
            let n=scatters.min(5) as usize;
            let added=f.map_or(0,|cfg|cfg.retrigger[n]);
            left+=added;
            win+=self.scatter_pays[n]*bet*if self.rules.kind==Kind::Team5{mult}else{1};
            out.win+=win;
            if detail{out.spins.push(FreeSpin{stops,grid,wins,win,added,scatters,sticky})}
        }
        out
    }
    pub fn spin(&self,level:u32,rng:&mut Rng,detail:bool)->Spin{
        let level=if self.rules.stepper.is_some(){level.clamp(1,3)}else{level.max(1)};
        let bet=self.cost*level as u64;
        let stops=if self.rules.kind==Kind::Stepper1{
            let mut out=[0;MAX_REELS];
            for (i,w) in self.rules.weight.iter().enumerate(){out[i]=w.draw(rng) as u16}
            out
        }else{self.random_stops(rng,&self.strips)};
        let grid=self.display_grid(&stops);
        let (base,wins)=self.evaluate(&grid,level,1,None);
        let scatters=self.scatter_count(&grid);
        let index=scatters.min(5) as usize;
        let scatter_win=self.scatter_pays[index]*bet;
        let mut spin=Spin{level,bet,stops,grid,wins,scatters,scatter_win,win:base+scatter_win,feature:None,hold:None,wheel:None};
        if let Some(f)=self.free.as_ref().filter(|_|scatters>=3){
            spin.feature=Some(self.free_round(f.spins[index],f.mult,f.cap,level,bet,rng,detail))
        }
        if spin.feature.is_none(){
            if let Some(h)=&self.rules.hold{spin.hold=h.award(self,&spin.grid,bet,rng,detail)}
            if spin.hold.is_none(){if let Some(w)=&self.rules.wheel{w.award(self,&mut spin,rng,detail)}}
        }
        spin.win+=spin.bonus_win();
        spin
    }

}

/// The Legendary Link: four meters every machine feeds, in dollars, as the JavaScript engine keeps them.
#[derive(Clone, Debug)]
pub struct Tier { pub name: String, pub seed: f64, pub rate: f64, pub interval: f64 }

#[derive(Clone, Debug)]
pub struct Link { pub tiers: Vec<Tier>, pub meters: Vec<f64> }

#[derive(Clone, Debug, PartialEq)]
pub struct Hit { pub tier: usize, pub cents: u64 }

impl Link {
    pub fn load(text: &str) -> Result<Link, String> {
        let j = Json::parse(text)?;
        let tiers: Vec<Tier> = j.get("tiers").arr().iter().map(|t| Tier { name: t.get("name").str().unwrap_or("").to_string(), seed: t.get("seed").num().unwrap_or(0.0), rate: t.get("rate").num().unwrap_or(0.0), interval: t.get("interval").num().unwrap_or(f64::INFINITY) }).collect();
        if tiers.is_empty() { return Err("the link has no tiers".into()); }
        let meters = tiers.iter().map(|t| t.seed).collect();
        Ok(Link { tiers, meters })
    }
    /// Every paid spin: each meter takes its share, and from the top tier down the spin gets one draw per tier until
    /// one hits. A hit pays the meter, rounded to the cent, and puts it back to its seed.
    pub fn on_spin(&mut self, bet_dollars: f64, rng: &mut Rng) -> Option<Hit> {
        let mut hit = None;
        for i in (0..self.tiers.len()).rev() {
            self.meters[i] += bet_dollars * self.tiers[i].rate;
            if hit.is_none() && rng.next() < bet_dollars / self.tiers[i].interval {
                hit = Some(Hit { tier: i, cents: ((self.meters[i] * 100.0).round() / 100.0 * 100.0).round() as u64 });
                self.meters[i] = self.tiers[i].seed;
            }
        }
        hit
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    pub const RULES: &str = include_str!("../data/standing-ovation.json");
    pub const LINK: &str = include_str!("../data/link.json");

    #[test]
    fn the_generator_matches_the_javascript_one() {
        // makeRng(12345): first values printed by node with 17 significant digits (see vectors/make.js).
        let v: Vec<f64> = include_str!("../vectors/rng-12345.txt").lines().filter(|l| !l.is_empty()).map(|l| l.parse().unwrap()).collect();
        assert!(v.len() >= 1000);
        let mut r = Rng::new(12345);
        for (i, want) in v.iter().enumerate() { assert_eq!(r.next().to_bits(), want.to_bits(), "draw {}", i); }
    }

    #[test]
    fn standing_ovation_loads_as_delivered() {
        let g = Game::load(RULES).unwrap();
        assert_eq!((g.reels, g.rows, g.cost), (5, 3, 88));
        assert_eq!(g.levels, vec![1, 2, 3, 5, 10]);
        assert_eq!(g.denom_cents, vec![1]);
        assert_eq!(g.pays[g.symbol("MIC").unwrap() as usize], [75, 230, 760]);
        let f = g.free.as_ref().unwrap();
        assert_eq!((f.spins[3], f.spins[4], f.spins[5], f.mult, f.cap), (8, 12, 20, 2, 60));
        // the wild never sits on the first or last reel
        let w = g.wild.unwrap();
        assert!(!g.strips[0].contains(&w) && !g.strips[4].contains(&w));
    }

    /// The first kit's 200 reference spins, as delivered on 19 December.
    #[test]
    fn replays_the_first_kits_reference_spins() {
        let g = Game::load(RULES).unwrap();
        let v = Json::parse(include_str!("../vectors/standing-ovation-200.json")).unwrap();
        let mut rng = Rng::new(v.get("seed").int().unwrap() as u32);
        let spins = v.get("spins").arr();
        assert_eq!(spins.len(), 200);
        for (i, row) in spins.iter().enumerate() {
            let s = g.spin(row.get("options").get("level").int().unwrap() as u32, &mut rng, false);
            let stops: Vec<i64> = row.get("stops").arr().iter().map(|x| x.int().unwrap()).collect();
            assert_eq!(s.stops.iter().map(|&x| x as i64).collect::<Vec<_>>(), stops, "stops of spin {}", i);
            assert_eq!((s.bet as i64, s.win as i64), (row.get("bet").int().unwrap(), row.get("win").int().unwrap()), "spin {}", i);
            assert_eq!(s.feature.is_some(), !row.get("feature").is_null(), "feature of spin {}", i);
        }
    }

    /// 20,000 further spins made with the delivered JavaScript engine, long enough to hold about a hundred features,
    /// each followed by the jackpot link's draw on the same generator: rows of [level, stops, win, feature win,
    /// free spins played, link tier or -1, link cents].
    #[test]
    fn replays_twenty_thousand_spins_with_features_and_the_link() {
        let g = Game::load(RULES).unwrap();
        let mut link = Link::load(LINK).unwrap();
        let v = Json::parse(include_str!("../vectors/standing-ovation-20000.json")).unwrap();
        let mut rng = Rng::new(v.get("seed").int().unwrap() as u32);
        let (mut features, mut hits, mut total) = (0, 0, 0u64);
        for (i, row) in v.get("rows").arr().iter().enumerate() {
            let s = g.spin(row.at(0).int().unwrap() as u32, &mut rng, true);
            let stops: Vec<i64> = row.at(1).arr().iter().map(|x| x.int().unwrap()).collect();
            assert_eq!(s.stops.iter().map(|&x| x as i64).collect::<Vec<_>>(), stops, "stops of spin {}", i);
            assert_eq!(s.win as i64, row.at(2).int().unwrap(), "win of spin {}", i);
            let (fw, fp) = s.feature.as_ref().map_or((0, 0), |f| (f.win as i64, f.played as i64));
            assert_eq!((fw, fp), (row.at(3).int().unwrap(), row.at(4).int().unwrap()), "feature of spin {}", i);
            if let Some(f) = &s.feature { features += 1; assert_eq!(f.spins.len() as u32, f.played); assert_eq!(f.spins.iter().map(|x| x.win).sum::<u64>(), f.win); }
            let hit = link.on_spin(s.bet as f64 * 0.01, &mut rng);
            let (ht, hc) = hit.as_ref().map_or((-1, 0), |h| (h.tier as i64, h.cents as i64));
            assert_eq!((ht, hc), (row.at(5).int().unwrap(), row.at(6).int().unwrap()), "link after spin {}", i);
            if hit.is_some() { hits += 1; }
            total += s.win;
        }
        assert_eq!(features as i64, v.get("features").int().unwrap());
        assert_eq!(hits as i64, v.get("linkHits").int().unwrap());
        assert_eq!(total as i64, v.get("totalWin").int().unwrap());
        for (i, m) in link.meters.iter().enumerate() { assert_eq!(m.to_bits(), v.get("meters").at(i).num().unwrap().to_bits(), "meter {}", i); }
        assert!(features > 50);
    }

    #[test]
    fn a_win_is_the_sum_of_its_parts() {
        let g = Game::load(RULES).unwrap();
        let mut rng = Rng::new(7);
        for _ in 0..50_000 {
            let s = g.spin(3, &mut rng, true);
            let base: u64 = s.wins.iter().map(|w| w.pay).sum::<u64>() * 3;
            assert_eq!(s.win, base + s.scatter_win + s.feature.as_ref().map_or(0, |f| f.win));
            for w in &s.wins { assert!(w.count >= 3 && w.ways >= 1 && w.pay == g.pays[w.symbol as usize][w.count as usize - 3] * w.ways as u64); }
        }
    }
}

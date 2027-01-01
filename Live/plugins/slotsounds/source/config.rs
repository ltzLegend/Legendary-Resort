//! Hot reload is all or nothing. None of these settings can increase the voice cap.
pub const DEFAULTS:&[u8]=include_bytes!("../compiled/LegendaryFloor76.txt");
pub const LIMIT:usize=8;
pub const KINDS:usize=8;
pub const VARIANTS:usize=5;
pub const BED:usize=KINDS*VARIANTS;
pub const N:usize=BED+1;
pub const SPIN:usize=0;
pub const STOP:usize=1;
pub const SMALL:usize=2;
pub const MEDIUM:usize=3;
pub const TEASE:usize=4;
pub const BIG:usize=5;
pub const PRINTER:usize=6;
pub const CHIPS:usize=7;
pub const GROUPS:[&str;KINDS]=["spin","stop","small","medium","tease","big","printer","chips"];
#[derive(Copy,Clone,Debug,PartialEq)]
pub struct Config{
    pub master:f32,pub bed:f32,pub effects:f32,pub levels:[f32;KINDS],
    pub range:f32,pub delay_lo:u32,pub delay_hi:u32,pub cooldown:u32,pub cheer:bool
}
fn number(s:&str,lo:f32,hi:f32)->Option<f32>{
    if s.len()>12 || s.bytes().any(|b|!b.is_ascii_digit() && b!=b'.'){return None}
    let f=s.parse::<f32>().ok()?;
    (lo..=hi).contains(&f).then_some(f)
}
fn duration(s:&str,lo:f32,hi:f32)->Option<u32>{Some((1000.*number(s,lo,hi)?+0.5) as u32)}
pub fn parse(bytes:&[u8])->Option<Config>{
    let text=core::str::from_utf8(bytes).ok()?.trim_start_matches('\u{feff}');
    let mut cfg=Config{master:0.,bed:0.,effects:0.,levels:[0.;KINDS],range:0.,delay_lo:0,delay_hi:0,cooldown:0,cheer:false};
    let mut seen=0u32;
    const END:usize=16;
    for line in text.lines(){
        let raw=line.split('#').next()?.trim();
        if raw.is_empty(){continue}
        if seen&(1<<END)!=0{return None}
        let mut it=raw.split_ascii_whitespace();
        let key=it.next()?;
        let arg=it.next().unwrap_or("");
        if it.next().is_some(){return None}
        let i=match key{
            "master"=>{cfg.master=number(arg,0.,1.)?;8},
            "floor_bed"=>{cfg.bed=number(arg,0.,1.)?;9},
            "effects"=>{cfg.effects=number(arg,0.,1.)?;10},
            "range_m"=>{cfg.range=number(arg,5.,24.)?;11},
            "interval_min"=>{cfg.delay_lo=duration(arg,0.30,6.)?;12},
            "interval_max"=>{cfg.delay_hi=duration(arg,0.30,6.)?;13},
            "big_cooldown"=>{cfg.cooldown=duration(arg,15.,600.)?;14},
            "send_cheer"=>{cfg.cheer=match arg{"1"=>true,"0"=>false,_=>return None};15},
            "end" if arg.is_empty()=>END,
            _=>{
                let index=GROUPS.iter().position(|&s|s==key)?;
                cfg.levels[index]=number(arg,0.,1.)?;
                index
            }
        };
        if seen&(1<<i)!=0{return None}
        seen|=1<<i;
    }
    if seen!=(1<<(END+1))-1 || cfg.delay_lo>cfg.delay_hi{return None}
    Some(cfg)
}


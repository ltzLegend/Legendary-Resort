//! Small, atomic-by-acceptance configuration. No file names from events.
use core::str;

pub const DEFAULTS:&[u8]=include_bytes!("../compiled/LegendarySound76.txt");
pub const TRACKS:[&str;8]=["lobby","latin","day","sunset","pulse","spa","casino","velvet"];
pub const BEDS:[&str;4]=["floor","lobby","pool","wind"];
pub const FIRST:usize=TRACKS.len()+BEDS.len();
pub const BOOTH:usize=FIRST;
pub const PULSE:usize=4;
pub const N:usize=FIRST+1;
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub enum Mode{Game,Rotate,Single}
pub const NONE:usize=N;

#[derive(Copy,Clone,Debug,PartialEq,Eq)]
#[repr(usize)]
pub enum Room { Entrance,Lobby,Gallery,Casino,HighLimit,Lounge,Spa,Gym,Penthouse,Pool,Beach,Terrace }
const KEYS:[&str;12]=["entrance","lobby","gallery","casino","high_limit","lounge","spa","gym","penthouse","pool","beach","terrace"];
#[derive(Copy,Clone,Debug,PartialEq)]
pub struct Cue{
    pub day:usize,pub night:usize,pub music:f32,pub bed:usize,pub ambience:f32,
}
impl Cue{
    pub const SILENT:Self=Self{day:NONE,night:NONE,music:0.,bed:NONE,ambience:0.};
}
pub struct Config {
    pub master:f32,pub music:bool,pub fade:u32,pub mode:Mode,pub pairs:[[usize;2];3],pub shift_gain:[f32;3],pub rooms:[Cue;KEYS.len()],
}
impl Config{
    pub const EMPTY:Self=Self{master:0.,music:false,fade:2000,mode:Mode::Game,pairs:[[NONE;2];3],shift_gain:[1.;3],rooms:[Cue::SILENT;KEYS.len()]};
}
#[cfg_attr(all(test,not(require_tracks)),allow(dead_code))]
pub struct Parsed<'a>{
    pub config:Config,pub tracks:&'a str,pub beds:&'a str,pub booth:&'a str
}
pub fn song(name:&str)->Option<usize>{ TRACKS.iter().position(|&n|n==name) }
fn music(name:&str)->Option<usize>{ if name=="none"{Some(NONE)}else{song(name)} }
fn bed(name:&str)->Option<usize>{ if name=="none"{Some(NONE)}else{BEDS.iter().position(|&n|n==name).map(|i|i+TRACKS.len())} }
fn number(s:&str,lo:f32,hi:f32)->Option<f32>{
    if s.len()>12 || s.bytes().any(|b|!b.is_ascii_digit() && b!=b'.'){ return None }
    let f=s.parse::<f32>().ok()?;
    (lo..=hi).contains(&f).then_some(f)
}
fn path(s:&str)->Option<&str>{
    let b=s.as_bytes();
    if b.is_empty() || b.len()>460 || s.starts_with(['\\','/']) || s.chars().any(|c|c.is_control() || matches!(c,'*'|'?'|'|'|'<'|'>'|'"')) { return None }
    if s.contains(':') && !(b.len()>=3 && b[0].is_ascii_alphabetic() && b[1]==b':' && matches!(b[2],b'\\'|b'/') && !s[2..].contains(':')){return None}
    Some(s)
}
fn pick(name:&str)->Option<usize>{
    if name=="booth"{Some(BOOTH)}else{song(name)}
}
pub fn parse(bytes:&[u8])->Option<Parsed<'_>>{
    let text=str::from_utf8(bytes).ok()?.trim_start_matches('\u{feff}');
    let (mut cfg,mut seen,mut tracks,mut beds,mut booth)=(Config::EMPTY,0u32,"","","");
    const END:usize=KEYS.len()+10;
    for line in text.lines(){
        let raw=line.split('#').next()?.trim();
        if raw.is_empty(){continue}
        if seen&(1<<END)!=0{return None}
        let mut words=raw.split_ascii_whitespace();
        let key=words.next()?;
        let arg=raw[key.len()..].trim();
        let k=KEYS.len();
        let i=match key{
            "master"=>{cfg.master=number(arg,0.,1.)?;k},
            "music"=>{cfg.music=match arg{"1"=>true,"0"=>false,_=>return None};k+1},
            "fade_seconds"=>{cfg.fade=(1000.*number(arg,1.5,3.)?+0.5) as u32;k+2},
            "tracks"=>{tracks=path(arg)?;k+3},
            "beds"=>{beds=path(arg)?;k+4},
            "booth"=>{booth=path(arg)?;k+5},
            "casino_mode"=>{cfg.mode=match arg{"rotate"=>Mode::Rotate,"game"=>Mode::Game,"single"=>Mode::Single,_=>return None};k+6},
            "casino_day"|"casino_evening"|"casino_late"=>{
                let ix=match key{"casino_day"=>0,"casino_evening"=>1,_=>2};
                cfg.pairs[ix]=[pick(words.next()?)?,pick(words.next()?)?];
                cfg.shift_gain[ix]=number(words.next()?,0.,1.)?;
                if words.next().is_some(){return None}
                k+7+ix
            },
            "end" if arg.is_empty()=>END,
            _=>{
                let index=KEYS.iter().position(|&s|s==key)?;
                let cue=Cue{day:music(words.next()?)?,night:music(words.next()?)?,music:number(words.next()?,0.,1.)?,
                     bed:bed(words.next()?)?,ambience:number(words.next()?,0.,1.)?};
                if words.next().is_some() || (index==Room::Penthouse as usize && cue.bed!=NONE){return None}
                cfg.rooms[index]=cue;
                index
            }
        };
        if seen&(1<<i)!=0{return None}
        seen|=1<<i;
    }
    if seen!=(1<<(END+1))-1 || tracks.eq_ignore_ascii_case(beds) || tracks.eq_ignore_ascii_case(booth) || beds.eq_ignore_ascii_case(booth){return None}
    Some(Parsed{config:cfg,tracks,beds,booth})
}

// Minimal strict JSON grammar for the three documented fields. No string
// escapes are necessary: all valid room, event and song names are ASCII.
pub const OFF:u8=0;
pub const DEFAULT_TRACK:u8=1;
pub const REQUEST:u8=2;
pub fn music_event(json:&[u8])->Option<u8>{
    struct In<'a>(&'a [u8]);
    impl<'a> In<'a>{
        fn get(&mut self)->Option<u8>{
            let i=self.0.iter().position(|b|!b.is_ascii_whitespace())?;
            let c=self.0[i];
            self.0=&self.0[i+1..];
            Some(c)
        }
        fn quoted(&mut self)->Option<&'a str>{
            if self.get()?!=b'"'{return None}
            let i=self.0.iter().position(|&b|b==b'"')?;
            let word=str::from_utf8(&self.0[..i]).ok()?;
            self.0=&self.0[i+1..];
            Some(word)
        }
    }
    if json.len()>192{return None}
    let mut p=In(json);
    if p.get()?!=b'{'{return None}
    let (mut room,mut track,mut on)=(false,None,None);
    loop{
        let key=p.quoted()?;
        if p.get()?!=b':'{return None}
        match key {
            "room" if !room && p.quoted()?=="penthouse"=>room=true,
            "track" if track.is_none()=>track=Some(REQUEST+song(p.quoted()?)? as u8),
            "on" if on.is_none()=>on=Some(match p.get()?{b'0'=>false,b'1'=>true,_=>return None}),
            _=>return None
        }
        match p.get()?{b'}'=>break,b','=>(),_=>return None}
    }
    if !room || p.get().is_some(){return None}
    Some(if on?{track.unwrap_or(DEFAULT_TRACK)}else{OFF})
}


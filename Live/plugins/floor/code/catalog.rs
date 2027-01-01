//! The review kit is immutable. Keys here are the physical cabinet IDs, never
//! an index into the obsolete fallback games. One Floor owns every ticket.
use crate::{engine::{Game,Link},host::{Host,Station},machine::Floor,pack::Pack};
use std::{sync::Arc,path::{PathBuf,Path},collections::BTreeMap};
include!("titles.rs");

fn high(s:&Station)->bool{s.seat[2]>10.||s.id=="00V1"}
pub struct Library {
    rules:BTreeMap<(String,bool),Arc<Game>>,
    directory:PathBuf,
}
impl Library {
    fn open(directory:&Path,stations:&[Station])->Result<Self,String>{
        let mut lib=Self{directory:directory.to_path_buf(),rules:BTreeMap::new()};
        for s in stations{
            let key=(s.game.clone(),high(s));
            if lib.rules.contains_key(&key){continue}
            let mut game=Game::load_machine(source(&s.game).ok_or("Unregistered title")?,key.1)?;
            let room=if key.1{"salon"}else{"main"};
            // Trial-only limits from the supplied room review. Leave the
            // team's line bet and independent high-limit reel strips intact.
            if let Some(credits)=denominations(&s.game,key.1){game.denom_cents=credits.to_vec()}
            let bet=game.cost*game.levels.first().copied().unwrap_or(0) as u64*game.denom_cents.first().copied().unwrap_or(0);
            if bet==0 || key.1&&bet<2200 || game.id!=s.game || game.strips.len()!=game.reels ||
                game.strips.iter().any(|s|s.is_empty()) || game.levels.iter().any(|&x|x==0) || game.denom_cents.contains(&0){
                return Err(format!("Invalid {} game {}, minimum {} cents",room,key.0,bet))
            }
            let p=lib.directory.join(format!("{}.pix",game.id));
            if !p.is_file(){return Err(format!("Missing {} artwork",game.id))}
            lib.rules.insert(key,Arc::new(game));
        }
        if lib.rules.len()!=26{return Err("Expected 18 main and 8 high-limit configurations".into())}
        Ok(lib)
    }
    pub fn get(&self,s:&Station)->Option<&Arc<Game>>{self.rules.get(&(s.game.clone(),high(s)))}
    pub fn pack(&self,id:&str)->Result<Pack,String>{
        let b=std::fs::read(self.directory.join(format!("{id}.pix"))).map_err(|e|e.to_string())?;
        Pack::read(&b)
    }
}

pub fn load(host:&mut dyn Host,path:&Path)->Result<Box<Floor>,String>{
    let stations=crate::bank::stations()?;
    let lib=Library::open(path,&stations)?;
    let game=Game::load(source("standing-ovation").unwrap())?;
    let link=Link::load(include_str!("../data/link.json"))?;
    let pack=lib.pack(&game.id)?;
    let mut floor=Box::new(Floor::new(host,game,link,pack,include_str!("../data/all-cues.txt"),stations)?);
    floor.library=Some(lib);
    Ok(floor)
}

impl Floor {
    pub fn title_for(&self,i:usize)->&str{
        self.library.as_ref().and_then(|lib|lib.get(&self.stations[i])).map_or(self.game.title.as_str(),|g|g.title.as_str())
    }
    pub fn activate_title(&mut self,i:usize)->Result<(),String>{
        let Some(lib)=&self.library else{return Ok(())};
        let game=lib.get(&self.stations[i]).ok_or("Missing configuration")?;
        // Reuse art between floors, always look up stakes for the destination.
        // A failed texture load must leave both the old session and purse alone.
        if self.game.id!=game.id{ self.pack=Arc::new(lib.pack(&game.id)?); }
        self.game=game.clone();
        self.denom_ix=0;
        Ok(())
    }
}
pub fn cue(id:&str,name:&str)->String{
    // No silent dead ends where title-specific audio has not been authored.
    let theme=match id{
        "triple-legend"|"legend-reserve"|"lucky-sevens"|"diamond-wild"|"cherry-strike"|"gold-multiplier"=>"triple-legend",
        "sapphire-nights"|"neon-tides"|"palm-royale"|"lucky-lagoon"|"velvet-rope"=>"sapphire-nights",
        "black-pearl"|"the-vault"|"amethyst-crown"|"champagne-tower"=>"black-pearl",
        "dealers-choice"|"top-billing"|"diamond-district"|"house-money"|"penthouse-key"=>"penthouse-key",
        _=>"standing-ovation",
    };
    format!("{}/{}",if knows(theme,name){theme}else{"standing-ovation"},name)
}
#[cfg(test)] pub fn rules(id:&str)->Game{Game::load(source(id).unwrap()).unwrap()}
#[cfg(test)] pub fn titles()->Vec<&'static str>{["amethyst-crown","black-pearl","champagne-tower","cherry-strike","dealers-choice","diamond-district","diamond-wild","gold-multiplier","house-money","lagoon-lights","legend-reserve","lucky-lagoon","lucky-sevens","neon-tides","palm-royale","penthouse-key","sapphire-nights","standing-ovation","the-vault","top-billing","triple-legend","velvet-rope"].to_vec()}

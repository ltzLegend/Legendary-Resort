// What people in the chairs do with their hands besides playing: they cheer when a hand is won, throw their hands up when it is lost, and talk to
// the ones beside them now and then. The game's own recorded gestures, from the hips up, over the way they sit. The clips' names are ViceHook's
// (menu/cliplist.h); how one is played was found on 22 Dec 2026: the block's third flag word keeps it off the legs.
use super::Id;
pub(crate) type Folder=&'static str;
const M:Folder="gameplay@gestures@amb@male@neutral@sitting";const MC:Folder="gameplay@gestures@amb@male@common@sitting";
const W:Folder="gameplay@gestures@amb@female@neutral@sitting";const WC:Folder="gameplay@gestures@amb@female@common@sitting";const WS:Folder="gameplay@gestures@amb@female@common@silent@sitting";
type Clip=(Folder,&'static str);
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub(crate) enum Mood{Glad,Sorry,Talk}
const GLAD:[&[Clip];2]=[&[(M,"mnu_pos_cheer_fronthigh_lr_001"),(M,"mnu_pos_cheer_fronthigh_r_003"),(MC,"m_pos_cheer_frontmid_lr_002"),(M,"mnu_pos_cheer_fronthigh_lr_003"),(MC,"m_pos_cheer_frontmid_lr_004"),(M,"mnu_pos_cheer_fronthigh_r_006"),(MC,"m_pos_laugh_frontmid_lr_001")],
    &[(WC,"f_cheer_punct_fronthigh_lr_001"),(WC,"f_cheer_punct_fronthigh_r_002"),(WS,"f_pos_cheer_fronthigh_lr_002"),(WC,"f_cheer_punct_frontmid_r_001"),(WS,"f_pos_cheer_frontmid_lr_001"),(WC,"f_pos_laugh_frontmid_lr_002")]];
const SORRY:[&[Clip];2]=[&[(M,"mnu_frust_dismiss_fronthigh_lr_001"),(M,"mnu_frustr_openarms_sidemid_lr_002"),(M,"mnu_frust_dismiss_frontmid_r_001"),(M,"mnu_neg_dismiss_frontmid_r_001")],
    &[(W,"fnu_frust_dismiss_frontmid_lr_001"),(WS,"f_desp_shrug_sidemid_lr_001"),(W,"fnu_frust_dismiss_frontmid_r_001"),(W,"fnu_con_shrug_sidemid_lr_003")]];
const TALK:[&[Clip];2]=[&[(M,"neut_neutr_punct_frontmid_lr_001"),(M,"mnu_con_punct_frontmid_lr_003"),(MC,"m_pos_chuckle_frontlow_r_001"),(M,"neut_con_punct_sidemid_lr_002"),(M,"neut_neutr_punct_frontmid_r_003"),(M,"neut_con_punct_frontmid_lr_004"),(M,"neut_neutr_punct_sidemid_r_001"),(MC,"m_pos_laugh_frontmid_lr_002")],
    &[(W,"neut_neu_punct_frontmid_r_005"),(W,"fnu_con_punct_frontmid_lr_002"),(WC,"f_chuckle_frontmid_r_002"),(W,"fnu_pos_punct_frontmid_lr_001"),(W,"fnu_con_punct_frontmid_lr_003"),(WC,"f_pos_laugh_frontmid_lr_003"),(W,"fnu_pos_shrug_sidemid_lr_001")]];
/// The women among the guests' models (a_f_..., s_f_...).
const WOMEN:[u64;15]=[0x462CA4008CE9CB29,0x42F8BE656D5B90EA,0xAC97ADEDD3E53F90,0x5EF62E4B7D333744,0xBEB10DB4355073C8,0x05FE32FB3876D61D,0x7CA631FEDD1F9B70,0x14025792E77E3CF0,0x2F494440329FBCE4,0xD4CB29AF7A2C9401,0x57E4F75D5A2B348A,0x9E64B8BEF9416991,0x2EBA96A1A9CA9C32,0xFBC6586561543E14,0xEE01AF7D857B53A9];
pub(crate) fn joaat(s:&str)->u32{let mut h=0u32;for b in s.bytes(){h=h.wrapping_add(b.to_ascii_lowercase() as u32);h=h.wrapping_add(h<<10);h^=h>>6}h=h.wrapping_add(h<<3);h^=h>>11;h.wrapping_add(h<<15)}
struct Due{at:u32,who:Id,model:u64,clip:Clip,since:u32}
/// Who has moved lately, and until when he is left alone.
pub(crate) struct Cheers{line:Vec<Due>,rest:Vec<(Id,u32)>,next:Option<u32>,dice:u32,n:usize}
impl Default for Cheers{fn default()->Self{Self{line:vec![],rest:vec![],next:None,dice:0x2545_F491,n:0}}}
impl Cheers{
    fn roll(&mut self,n:u32)->u32{self.dice^=self.dice<<13;self.dice^=self.dice>>17;self.dice^=self.dice<<5;(self.dice>>4)%n.max(1)}
    fn free(&self,id:Id,t:u32)->bool{!self.rest.iter().any(|r|r.0==id&&(r.1.wrapping_sub(t) as i32)>0)&&!self.line.iter().any(|d|d.who==id)}
    fn put(&mut self,m:Mood,who:Id,model:u64,at:u32,t:u32,hold:u32){
        let sex=usize::from(WOMEN.contains(&model));let list=match m{Mood::Glad=>GLAD[sex],Mood::Sorry=>SORRY[sex],Mood::Talk=>TALK[sex]};
        self.n=self.n.wrapping_add(1+self.dice as usize%3);let clip=list[self.n%list.len()];
        self.rest.retain(|r|r.0!=who&&(r.1.wrapping_sub(t) as i32)>0);self.rest.push((who,at.wrapping_add(hold)));self.line.push(Due{at,who,model,clip,since:at});
    }
    /// A hand is over at his table, or at the one that plays by itself: most of the company takes part, not all at once.
    pub(crate) fn over(&mut self,glad:bool,company:&[(Id,u64)],t:u32){
        self.line.retain(|d|(d.at.wrapping_sub(t) as i32)<0);let mut n=0;
        for &(id,model) in company{ if n==if glad{5}else{2}{break}if self.roll(100)>=if glad{85}else{45}{continue}let at=t.wrapping_add(120+self.roll(if glad{650}else{1200}));self.put(if glad{Mood::Glad}else{Mood::Sorry},id,model,at,t,4200);n+=1 }
    }
    /// Now and then somebody near him says something to the one beside him.
    pub(crate) fn chat(&mut self,near:&[(Id,u64)],t:u32){
        let Some(next)=self.next else{self.next=Some(t.wrapping_add(1500));return};if (t.wrapping_sub(next) as i32)<0{return}
        self.next=Some(t.wrapping_add(1100+self.roll(1900)));if near.is_empty(){return}
        let from=self.roll(near.len() as u32) as usize;if let Some(&(id,model))=(0..near.len()).map(|k|&near[(from+k)%near.len()]).find(|a|self.free(a.0,t)){self.put(Mood::Talk,id,model,t,t,9000+self.dice%7000)}
    }
    /// What is due. `fetch`: asks for a folder, true once it is in. `play`: false when this person may not be moved now.
    pub(crate) fn step(&mut self,t:u32,fetch:&mut dyn FnMut(u32)->bool,play:&mut dyn FnMut(Id,u64,u32,u32)->bool){
        let mut i=0;while i<self.line.len(){let d=&self.line[i];if (t.wrapping_sub(d.at) as i32)<0{let _=fetch(joaat(d.clip.0));i+=1;continue}
            if fetch(joaat(d.clip.0)){let _=play(d.who,d.model,joaat(d.clip.0),joaat(d.clip.1));self.line.remove(i);continue}
            if t.wrapping_sub(d.since)>1600{self.line.remove(i);continue}i+=1}
    }
    pub(crate) fn clear(&mut self){self.line.clear();self.next=None}
}
#[cfg(test)] mod tests{
    use super::*;
    fn who(n:u64)->Vec<(Id,u64)>{(1..=n).map(|k|(Id(k,1),if k%2==0{WOMEN[3]}else{7})).collect()}
    #[test] fn a_win_is_cheered_by_most_and_nobody_moves_at_the_same_moment(){
        let mut c=Cheers::default();let w=who(5);let mut most=0;for round in 0..40u32{let t0=10_000+round*20_000;c.over(true,&w,t0);let mut at=vec![];for t in (t0..t0+4000).step_by(16){c.step(t,&mut |_|true,&mut |id,m,d,k|{assert!(d!=0&&k!=0);assert_eq!(WOMEN.contains(&m),id.0%2==0);at.push((t,id));true})}
            assert!(at.iter().all(|a|(120..900).contains(&(a.0-t0))),"{at:?}");let mut ids:Vec<_>=at.iter().map(|a|a.1.0).collect();ids.sort();ids.dedup();assert_eq!(ids.len(),at.len());most+=at.len()}
        assert!((130..=200).contains(&most),"{most}");
    }
    #[test] fn talk_goes_round_and_leaves_people_in_peace(){
        let mut c=Cheers::default();let w=who(9);let mut last=std::collections::HashMap::new();let mut n=0;for t in (0..180_000u32).step_by(16){c.chat(&w,t+1);c.step(t+1,&mut |_|true,&mut |id,_,_,_|{if let Some(b)=last.insert(id.0,t){assert!(t-b>8900,"{} after {}",id.0,t-b)}n+=1;true})}
        assert!((60..=140).contains(&n),"{n}");assert_eq!(last.len(),9);
    }
    #[test] fn a_folder_that_never_comes_is_given_up(){let mut c=Cheers::default();c.over(true,&who(4),1000);let mut asked=0;for t in (1000..6000).step_by(16){c.step(t,&mut |_|{asked+=1;false},&mut |_,_,_,_|panic!())}assert!(asked>10&&c.line.is_empty())}
    #[test] fn the_gestures_are_the_games(){
        let Ok(l)=std::fs::read_to_string("cliplist.h")else{return};
        for (d,k) in GLAD.iter().chain(&SORRY).chain(&TALK).flat_map(|x|x.iter()){let row=l.lines().find(|r|r.contains(&format!("{{\"{d}\","))).unwrap_or_else(||panic!("no folder {d}"));assert!(row.split('"').nth(3).unwrap().split('|').any(|n|n==*k),"{d} {k}")}
    }
}

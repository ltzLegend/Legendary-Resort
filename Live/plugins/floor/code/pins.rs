// What makes the dealers' clothes a uniform: the house's name in gold on the left side of the waistcoat (a fan, LEGENDARY, CASINO) and a black
// bow tie. The owner asked for it on 19 Dec 2026 ("matching uniforms with Legendary Casino on them somewhere"). Things of their own, tied to
// the bone of the chest, for everybody whom the house made, who wears the waistcoat and stands near enough. The long ties the game gives to
// some of them hang out over the waistcoat; they are taken off when somebody is made (maker.rs).
/// The name lies ten millimetres further out since the waistcoat itself does (models/vest154, 31 December 2026).
/// The model, its name in LegendaryTune.txt, where it sits on the bone: up, ahead, to his left (metres), and its turn (degrees). The bone leans back by
/// nineteen degrees when he stands upright.
const SEWN:[(u64,&str,[f32;6]);11]=[(0x3F8B4AFCB66F80FB,"PIN",[0.058,0.244,0.090,22.,0.,11.]),(0x2102F778228D8B61,"BOW",[0.248,0.174,0.,0.,0.,4.]),
 // STAFF-109, the other agent's: caps, name plates, the house's badge, an ear piece; made for the bone itself
 (0x78A8394972DA7D96,"BELLCAP",[0.;6]),(0xC481DF89068CA727,"VALETCAP",[0.057,0.,0.,0.,0.,0.]),(0x50A1FFADD714D802,"TOQUE",[0.;6]),(0x5E8F8D248AECC8B0,"CONCIERGE",[0.;6]),(0xDA8E8044A63170B6,"HOST",[0.;6]),(0x1E124E3A75C126D6,"VALET",[0.;6]),(0x1018CB6D2AB6DDD9,"SECURITY",[0.;6]),(0xCE6B68BBF5570AE4,"BADGE",[0.;6]),(0xFDF00B0BCBB54DBD,"EAR",[0.;6])];
/// Which of them go on the head; all others sit on the chest.
const ON_HEAD:[usize;4]=[2,3,4,10];
/// Who of the house wears what, by his model. The dealers get theirs only over the waistcoat.
const WEARS:[(u64,&[usize]);13]=[(crate::dealers::FORMAL,&[0,1]),(0x241522BF3D5AF566,&[2,9]),(0x0B615201736CBF4F,&[2,9]),(0x4D681C71C666950C,&[3,7,9]),(0xD40928DE07ABF561,&[3,7,9]),
 (0xBEB10DB4355073C8,&[5,9]),(0x2BB2B91B64B55801,&[5,9]),(0x5EF62E4B7D333744,&[6,9]),(0xBE57B6A7B8E40B8C,&[6,9]),(0xE29F89F31D9CFBDA,&[10,8,9]),(0xD1C2D92A76D4C40C,&[9]),(0x15351206AFC0F40F,&[9]),(0x1E811153D56958CB,&[4,9])];
/// Where a long tie is worn; the shirt they all wear, and the way it is worn with a tie: the collar shut, and slim enough not to come through
/// the waistcoat at the shoulders.
const TIES:u32=0x5FC29285;const SHIRT:(u32,u32)=(0x5F48C201,0xDD6CF7CC);
// The game draws the hair for its own pose of a man, not for the one the table gives him: over the cards it hung a hand behind his head
// (seen 24 Dec 2026, every kind of hair). Without it the head shows its close-cropped, painted hair, which goes with the uniform.
/// He gets the build the clothes were cut for: on a heavy man the shirt came through the waistcoat in white patches as soon as he bent over his table (31 December 2026; the owner: "The dealer
/// having the clipping and glitching arms and shirt looks bad").
fn dress(id:Id){super::worn::strip(id,&[TIES,HAIR]);super::worn::wear_pack(id,SHIRT.0,SHIRT.1);super::worn::build(id,&BUILD.map(|b|(b.0,0.)));}
const KNOWN:u64=0xF848F103C6D37271;const SEW_NEAR:f32=13.;const SEW_FAR:f32=16.;const SEW_MOST:usize=12;
static PINNED:Mutex<Vec<Id>>=Mutex::new(Vec::new());
#[derive(Default)]struct Pins{/** on whom, the things, whether they show */all:Vec<(Id,Vec<Id>,bool)>,/** who wears something else */not:Vec<Id>,due:u32,at:[[f32;6];SEWN.len()],bad:u8,said:bool,/** for the log of a test run */step:u8,told:u32}
impl Pins{
 fn look(&mut self,t:u32,own:&[(Id,[u8;16])]){
    if self.bad>5||t.wrapping_sub(self.due)>0x8000_0000{return}self.due=t.wrapping_add(200);
    // set right by looking at it: only in a test run
    let at:[[f32;6];SEWN.len()]=std::array::from_fn(|i|crate::display::sewn_at(SEWN[i].1,SEWN[i].2));if at!=self.at{self.at=at;self.not.clear();for p in self.all.drain(..){for o in p.1{toss(o,DELETE_ANY)}}}
    let place=|i:&Id|read::<V>(POSITION,&[i.0,i.1,0]).filter(|q|q.iter().all(|n|n.is_finite()));
    let Some(me)=read::<Id>(PLAYER,&[]).filter(|i|i.valid()).and_then(|m|place(&m)) else{return};
    let far=|i:&Id|place(i).map(|q|(q[0]-me[0]).hypot(q[1]-me[1])+3.*(q[2]-me[2]).abs());
    self.all.retain(|p|{let stays=own.iter().any(|o|o.0==p.0)&&yes(EXISTS,&[p.0.0,p.0.1])&&far(&p.0).is_some_and(|d|d<SEW_FAR);if !stays{for &o in &p.1{toss(o,DELETE_ANY)}}stays});
    for p in self.all.iter_mut(){let on=yes(VISIBLE,&[p.0.0,p.0.1]);if on!=p.2{p.2=on;for &o in &p.1{call(DISPLAY,&[o.0,o.1,on as u64]);}}}
    self.not.retain(|i|own.iter().any(|o|o.0==*i));
    if crate::adapter::testing(){
       if let Some(k)=crate::display::asked_build(){if let Some(id)=own.iter().map(|o|o.0).filter(|i|read::<u64>(MODEL,&[i.0,i.1])==Some(crate::dealers::FORMAL)).filter_map(|i|far(&i).map(|d|(d,i))).min_by(|a,b|a.0.total_cmp(&b.0)).map(|x|x.1){
          let n=super::worn::build(id,&BUILD.map(|b|(b.0,b.1*k)));for at in [0x8usize,0x20,0x28,0x30,0x38]{tell(format!("Floor94 build times {k}: {n} numbers; +{at:X} {}",super::worn::numbers(id,&BUILD[..6],at)));}}}
     for (on,what,pack) in crate::display::wardrobe(){
       let Some(id)=own.iter().map(|o|o.0).filter(|i|read::<u64>(MODEL,&[i.0,i.1])==Some(crate::dealers::FORMAL)).filter_map(|i|far(&i).map(|d|(d,i))).min_by(|a,b|a.0.total_cmp(&b.0)).map(|x|x.1) else{continue};
       let was=super::worn::text(id);let r=if on{super::worn::wear_pack(id,what,pack)}else{super::worn::strip(id,&[what])};tell(format!("Floor94 wardrobe {what:08X}/{pack:08X} on {on}: {r}; he wore {was}"));}}
    if self.all.len()<SEW_MOST{
       let next=own.iter().map(|o|o.0).filter(|i|!self.all.iter().any(|p|p.0==*i)&&!self.not.contains(i)).filter_map(|i|far(&i).filter(|&d|d<SEW_NEAR).map(|d|(d,i)))
          .filter(|x|yes(VISIBLE,&[x.1.0,x.1.1])).min_by(|a,b|a.0.total_cmp(&b.0));
       if crate::adapter::testing()&&t.wrapping_sub(self.told)>4000{self.told=t;let near=own.iter().filter(|o|far(&o.0).is_some_and(|d|d<SEW_NEAR)).count();
          tell(format!("Floor94 uniforms: {} people, {near} near, {} without, {} sewn, {} failed, step {}, next {:?}",own.len(),self.not.len(),self.all.len(),self.bad,self.step,next.map(|n|n.0)))}
       if let Some((_,id))=next{self.sew(id)}
    }
    if let Ok(mut p)=PINNED.lock(){p.clear();p.extend(self.all.iter().flat_map(|p|p.1.iter().copied()))}
 }
 fn sew(&mut self,id:Id){
    self.step=1;let Some(what)=read::<u64>(MODEL,&[id.0,id.1]).and_then(|k|WEARS.iter().find(|w|w.0==k)).map(|w|w.1) else{self.not.push(id);return};
    self.step=2;if what[0]==0{match super::worn::waistcoat(id){Some(true)=>{}Some(false)=>{self.not.push(id);return}None=>return}}
    self.step=3;let mut here=true;for &i in what{if !yes(KNOWN,&[SEWN[i].0]){self.not.push(id);return}call(WANT,&[SEWN[i].0,0]);here&=yes(HERE,&[SEWN[i].0]);}if !here{return}
    self.step=4;let bone=|n:&str|read::<i32>(BONE_BY_NAME,&[id.0,id.1,jo(n)]).filter(|&b|b>=0);let (Some(chest),Some(head))=(bone("SKEL_Spine3"),bone("SKEL_Head")) else{self.not.push(id);return};
    let Some(q)=read::<V>(POSITION,&[id.0,id.1,0]).filter(|q|q.iter().all(|n|n.is_finite())) else{return};
    self.step=5;let mut things=vec![];let f=|v:f32|v.to_bits() as u64;let xy=|a:f32,b:f32|f(a)|f(b)<<32;
    for &i in what{
       let mut o=Id::default();if unsafe{spawnObject(SEWN[i].0,Xyz(q[0],q[1],q[2]+1.,0.),&mut o)}==0||!o.valid(){self.bad+=1;for o in things{toss(o,DELETE_ANY)}return}
       call(SOLID,&[o.0,o.1,0,0,0]);let a=self.at[i];let b=if ON_HEAD.contains(&i){head}else{chest};
       call(TIE,&[o.0,o.1,id.0,id.1,b as u32 as u64,xy(a[0],a[1]),f(a[2]),xy(a[3].to_radians(),a[4].to_radians()),f(a[5].to_radians()),0,0,0,0,2,1]);things.push(o);
    }
    self.all.push((id,things,true));if !self.said{self.said=true;tell(format!("Floor94 the first uniform is whole, bones {chest} {head}"))}
 }
}
fn pins_release(){if let Ok(mut p)=PINNED.try_lock(){for o in p.drain(..){toss(o,DELETE_ANY)}}}

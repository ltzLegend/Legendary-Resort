// Added by Claude, 21 Dec 2026. The game sets its picture exposure for a street scene, day and night. Inside the lobby and
// the casino that left the rooms nearly black by day, whatever the lamps did. The game's own interiors each bring an
// exposure curve along; this borrows two of those by name while the camera is in one of the resort's rooms.
// 22 Dec 2026: the resort has moods of its own now (kit "common", TC_mods_EXP_Curves.xml). Rooms: the same curves with the
// picture settings that all rooms of the game share. The casino floor, which has no windows: also without sun, moon and
// sky. Those used to shine into every glossy surface by day, as white patches, and cost a quarter of the draws. When the
// game does not know them (option "nomoods") the two borrowed ones are used.
const DAY_MOOD:u32=0xBA18F431;   // EXP_Generic_Brightest
const NIGHT_MOOD:u32=0x75F371E2; // EXP_Generic_Bright
const FLOOR_DAY:u32=0x04A16B32;  // legendary_floor_day
const FLOOR_NIGHT:u32=0x92589CC2;// legendary_floor_night
const ROOM_DAY:u32=0x258B32C9;   // legendary_room_day
const ROOM_NIGHT:u32=0x3A1D60FC; // legendary_room_night
// 24 Dec 2026: counted in the game's own time, not in pictures. With more than 66 turns a second the slow change at dusk was not over
// after 400 of them; the plugin took that for a game that does not know the names, and all rooms stayed dull until the next start.
const MOOD_READ:u32=900;         // ms after a change is over: now the game's number for the mood is read, and every half second from then on
const MOOD_GIVE:u32=5000;        // ms after it is over: no number by now. One more try, then the borrowed ones
const MOOD_LOOK:u32=150;         // frames between two looks whether it is still set
const MOOD_AGAIN:u32=60_000;     // ms with a borrowed one before our own are tried again; also whenever somebody comes in from outside
const MOOD_FAILS:u8=4;           // so often without success, one time after the other: this game does not know them (option "nomoods")
const MOOD_CUT:u32=500;          // ms after the picture has jumped somewhere else (a lift, the start in the lobby): what changes then changes at once
/// How quickly the game's eye gets used to another light, its own number postfx_exposure_adaption_step_mult: usually 0.65, which takes four to five
/// seconds. Out of the entrance hall by day the picture was white for two of them. So it is quicker for a while after a change, and at once after a
/// jump, while the picture is still dark (29 Dec 2026, films of the way out and of the lift with 0.65, 2, 5 and 12).
const EYE_WALK:(f32,u32)=(3.0,2600);const EYE_CUT:(f32,u32)=(12.0,900);
#[derive(Clone,Copy,PartialEq,Debug)]
enum MoodAct{Keep,Set(u32,f32),Clear(f32)}
#[derive(Clone,Copy,PartialEq,Debug,Default)]
enum Room{#[default]Out,In,Floor}
#[derive(Default)]
struct Mood{room:Room,night:bool,frames:u32,since:u32,takes:u32,tried:bool,index:Option<i32>,before:Option<i32>,/** the borrowed ones are on */plain:bool,/** how often our own were not to be had, one time after the other */fails:u8,/** when the picture jumped last */cut:Option<u32>}
impl Mood{
    fn name(&self)->u32{match (self.plain,self.room==Room::Floor,self.night){(true,_,false)=>DAY_MOOD,(true,_,true)=>NIGHT_MOOD,(_,true,false)=>FLOOR_DAY,(_,true,true)=>FLOOR_NIGHT,(_,_,false)=>ROOM_DAY,_=>ROOM_NIGHT}}
    fn again(&mut self,seconds:f32,other:bool,now:u32)->MoodAct{self.frames=0;self.since=now;self.takes=(seconds*1000.) as u32;self.before=self.index.take().filter(|_|other);MoodAct::Set(self.name(),seconds)}
    /// The picture is somewhere else from one frame to the next.
    fn jumped(&mut self,now:u32){self.cut=Some(now)}
    /// Once a frame. `inside`, `floor` 0..1 from zones(), `t` 0 day .. 1 night, `now` the game's time in ms. `index`: the game's current mood number.
    fn step(&mut self,inside:f32,floor:f32,t:f32,now:u32,index:impl FnOnce()->Option<i32>)->MoodAct{
        let within=|on:bool,w:f32|if on{w>0.35}else{w>0.65};
        let room=if within(self.room==Room::Floor,floor){Room::Floor}else if within(self.room!=Room::Out,inside){Room::In}else{Room::Out};
        let night=if self.night{t>0.35}else{t>0.65};
        let soon=self.cut.is_some_and(|c|now.wrapping_sub(c)<MOOD_CUT);let over=|s:f32|if soon{0.05}else{s};
        if room==Room::Out{
            if self.room==Room::Out{return MoodAct::Keep}
            *self=Mood{plain:self.fails>=MOOD_FAILS,fails:self.fails,cut:self.cut,..Mood::default()};
            return MoodAct::Clear(over(1.2));
        }
        if room!=self.room || night!=self.night{
            let first=self.room==Room::Out;let turn=night!=self.night && !first;let old=self.name();
            self.room=room;self.night=night;
            if !first && self.name()==old{return MoodAct::Keep}
            self.tried=false;return self.again(over(if first{0.8}else if turn{6.0}else{1.2}),true,now);
        }
        self.frames=self.frames.wrapping_add(1);
        if self.index.is_none(){
            // Read after the change is over, so the number is this mood's own.
            let gone=now.wrapping_sub(self.since);let late=gone>=self.takes+MOOD_GIVE;
            if gone>=self.takes+MOOD_READ && self.frames%30==0{
                let own=!self.plain;
                self.index=index().filter(|&i|i>=0 && !(own && Some(i)==self.before));
                if own && self.index.is_some(){self.fails=0}
                // A name the game does not know changes nothing: no number, or still the one before. Something else may have been in the way once.
                if own && late && self.index.is_none(){
                    let old=self.before;if self.tried{self.plain=true;self.fails=self.fails.saturating_add(1)}self.tried=true;
                    let a=self.again(1.2,true,now);self.before=if self.plain{None}else{old};return a
                }
            }
        }else if self.frames%MOOD_LOOK==0 && index().is_none_or(|i|i<0){
            // Something cleared it: put it back. Another one set by the game (a photo, a mission) is left alone.
            return self.again(0.8,false,now);
        }else if self.plain && self.fails<MOOD_FAILS && self.frames%30==0 && now.wrapping_sub(self.since)>=MOOD_AGAIN{
            // Once our own were not to be had. That is no reason to go without them for the rest of the evening.
            self.plain=false;self.tried=true;return self.again(1.2,true,now);
        }
        MoodAct::Keep
    }
}
/// The share of the exposure (mood_share) as it is told to the game: from 0 to 1 in 1.2 seconds, after a jump at once.
#[derive(Default)]
struct Share{at:Option<f32>,told:f32,seen:u32}
impl Share{
    /// The new share, when the game has to be told; `set` = a mood has just been put on, with which the game forgets the old one.
    fn step(&mut self,goal:f32,now:u32,cut:bool,set:bool)->Option<f32>{
        let most=now.wrapping_sub(self.seen).min(200) as f32/1200.;self.seen=now;
        let at=match self.at{Some(a) if !cut=>a+(goal-a).clamp(-most,most),_=>goal};
        self.at=Some(at);
        if set || (at-self.told).abs()>0.004 || (at==goal && self.told!=goal){self.told=at;Some(at)}else{None}
    }
}
/// When the game's eye is quick, and until when.
#[derive(Default)]
struct Eye{until:Option<(u32,f32)>}
#[derive(Clone,Copy,PartialEq,Debug)]
enum EyeAct{Keep,Quick(f32),Usual}
impl Eye{
    fn step(&mut self,now:u32,cut:bool,changed:bool)->EyeAct{
        let left=self.until.map(|(t,_)|t.wrapping_sub(now)).filter(|&d|d<1<<30);
        let want=if cut{Some(EYE_CUT)}else if changed{Some(EYE_WALK)}else{None};
        if let Some((pace,ms))=want{
            // a change right after a jump does not slow it down again
            if left.is_some() && self.until.is_some_and(|q|q.1>pace){return EyeAct::Keep}
            let new=self.until.is_none_or(|q|q.1!=pace);self.until=Some((now.wrapping_add(ms),pace));
            return if new{EyeAct::Quick(pace)}else{EyeAct::Keep}
        }
        if self.until.is_some() && left.is_none(){self.until=None;return EyeAct::Usual}
        EyeAct::Keep
    }
}
#[cfg(test)]
mod mood_tests{
    use super::*;
    use std::vec::Vec;use std::cell::Cell;
    std::thread_local!{static NOW:Cell<u32>=const{Cell::new(u32::MAX-9000)};}
    fn tick(ms:u32)->u32{NOW.with(|n|{n.set(n.get().wrapping_add(ms));n.get()})}
    fn run(m:&mut Mood,inside:f32,floor:f32,t:f32,n:u32,idx:Option<i32>)->Vec<MoodAct>{(0..n).map(|_|m.step(inside,floor,t,tick(17),||idx)).filter(|a|*a!=MoodAct::Keep).collect()}
    /// A game that knows (or does not know) the resort's own moods.
    fn play(m:&mut Mood,known:bool,game:&mut i32,inside:f32,floor:f32,t:&dyn Fn(f32)->f32,n:u32)->Vec<MoodAct>{let mut v=Vec::new();
        for k in 0..n{let a=m.step(inside,floor,t(k as f32/n as f32),tick(17),||Some(*game));match a{MoodAct::Keep=>{},MoodAct::Clear(_)=>{*game=-1;v.push(a)},MoodAct::Set(x,_)=>{
            if let Some(i)=[DAY_MOOD,NIGHT_MOOD,FLOOR_DAY,FLOOR_NIGHT,ROOM_DAY,ROOM_NIGHT].iter().position(|&q|q==x){if known||i<2{*game=4288+i as i32}}v.push(a)}}}v}
    #[test]fn in_and_out_once(){
        let (mut m,mut g)=(Mood::default(),-1);
        assert!(play(&mut m,true,&mut g,0.5,0.,&|_|0.,500).is_empty());
        assert_eq!(play(&mut m,true,&mut g,1.,0.,&|_|0.,2000),[MoodAct::Set(ROOM_DAY,0.8)]);
        assert!(play(&mut m,true,&mut g,0.5,0.,&|_|0.,500).is_empty());
        assert_eq!(play(&mut m,true,&mut g,0.,0.,&|_|0.,500),[MoodAct::Clear(1.2)]);
    }
    #[test]fn dusk_changes_it_once(){
        let (mut m,mut g)=(Mood::default(),-1);
        assert_eq!(play(&mut m,true,&mut g,1.,0.,&|k|k,3000),[MoodAct::Set(ROOM_DAY,0.8),MoodAct::Set(ROOM_NIGHT,6.0)]);
        assert_eq!(play(&mut m,true,&mut g,1.,0.,&|k|1.-k,3000),[MoodAct::Set(ROOM_DAY,6.0)]);
        assert_eq!(play(&mut m,true,&mut g,1.,1.,&|k|k,3000),[MoodAct::Set(FLOOR_DAY,1.2),MoodAct::Set(FLOOR_NIGHT,6.0)]);
    }
    #[test]fn the_floor_has_its_own_and_the_lobby_gets_the_rooms_back(){
        let (mut m,mut g)=(Mood::default(),-1);
        assert_eq!(play(&mut m,true,&mut g,1.,0.,&|_|0.,900),[MoodAct::Set(ROOM_DAY,0.8)]);
        assert_eq!(play(&mut m,true,&mut g,1.,1.,&|_|0.,2000),[MoodAct::Set(FLOOR_DAY,1.2)]);
        assert!(play(&mut m,true,&mut g,1.,0.5,&|_|0.,2000).is_empty());
        assert_eq!(play(&mut m,true,&mut g,1.,0.2,&|_|0.,2000),[MoodAct::Set(ROOM_DAY,1.2)]);
        assert_eq!(play(&mut m,true,&mut g,0.,0.,&|_|0.,500),[MoodAct::Clear(1.2)]);
        assert_eq!(play(&mut m,true,&mut g,1.,1.,&|_|1.,2000),[MoodAct::Set(FLOOR_NIGHT,0.8)]);
    }
    #[test]fn a_game_that_does_not_know_them_gets_the_borrowed_ones(){
        for (floor,t,own,borrowed) in [(1.,1.,FLOOR_NIGHT,NIGHT_MOOD),(1.,0.,FLOOR_DAY,DAY_MOOD),(0.,0.,ROOM_DAY,DAY_MOOD),(0.,1.,ROOM_NIGHT,NIGHT_MOOD)]{
            let (mut m,mut g)=(Mood::default(),-1);
            assert_eq!(play(&mut m,false,&mut g,1.,floor,&|_|t,2500),[MoodAct::Set(own,0.8),MoodAct::Set(own,1.2),MoodAct::Set(borrowed,1.2)]);
            assert!(play(&mut m,false,&mut g,1.,1.-floor,&|_|t,1500).is_empty(),"the other rooms have the same one then");
            assert_eq!(play(&mut m,false,&mut g,0.,0.,&|_|t,500),[MoodAct::Clear(1.2)]);
            // the next times he comes in our own are tried again, and at some time it is clear that they are not there
            for k in 2..=MOOD_FAILS{assert_eq!(play(&mut m,false,&mut g,1.,floor,&|_|t,3000),[MoodAct::Set(own,0.8),MoodAct::Set(own,1.2),MoodAct::Set(borrowed,1.2)],"{k}");assert_eq!(play(&mut m,false,&mut g,0.,0.,&|_|t,500),[MoodAct::Clear(1.2)]);}
            assert_eq!(play(&mut m,false,&mut g,1.,floor,&|_|t,12000),[MoodAct::Set(borrowed,0.8)],"and it stays with them");
        }
    }
    #[test]fn the_borrowed_ones_are_only_for_a_minute(){
        // something was in the way when he came in; a minute later our own are there
        let (mut m,mut g)=(Mood::default(),-1);
        assert_eq!(play(&mut m,false,&mut g,1.,1.,&|_|1.,1200).last(),Some(&MoodAct::Set(NIGHT_MOOD,1.2)));assert!(m.plain);
        assert_eq!(play(&mut m,true,&mut g,1.,1.,&|_|1.,8000),[MoodAct::Set(FLOOR_NIGHT,1.2)]);assert!(!m.plain&&m.fails==0);
        assert_eq!(play(&mut m,true,&mut g,1.,0.,&|_|1.,2000),[MoodAct::Set(ROOM_NIGHT,1.2)]);
        // nobody has them: four times, a minute apart, then no more
        let (mut m,mut g)=(Mood::default(),-1);let v=play(&mut m,false,&mut g,1.,1.,&|_|1.,40000);
        assert_eq!(v.iter().filter(|a|**a==MoodAct::Set(NIGHT_MOOD,1.2)).count(),MOOD_FAILS as usize);assert_eq!(v.len(),3+2*(MOOD_FAILS as usize-1),"{v:?}");
    }
    #[test]fn put_back_when_it_was_cleared_and_left_alone_when_the_game_set_another(){
        let mut m=Mood::default();run(&mut m,1.,0.,1.,400,Some(4289));
        assert!(run(&mut m,1.,0.,1.,2000,Some(63)).is_empty());
        let v=run(&mut m,1.,0.,1.,MOOD_LOOK,Some(-1));assert_eq!(v,[MoodAct::Set(ROOM_NIGHT,0.8)]);
        assert!(run(&mut m,1.,0.,1.,2000,Some(4289)).is_empty());
    }
    #[test]fn after_a_jump_all_of_it_changes_at_once(){
        let mut m=Mood::default();let mut now=5000;let mut go=|m:&mut Mood,inside:f32,floor:f32,t:f32,jump:bool|{now+=17;if jump{m.jumped(now)}m.step(inside,floor,t,now,||Some(4292))};
        assert_eq!(go(&mut m,1.,0.,0.,true),MoodAct::Set(ROOM_DAY,0.05));assert_eq!(go(&mut m,1.,0.,0.,false),MoodAct::Keep);
        assert_eq!(go(&mut m,1.,1.,0.,true),MoodAct::Set(FLOOR_DAY,0.05));assert_eq!(go(&mut m,0.,0.,0.,true),MoodAct::Clear(0.05));
        // a little later, on foot, it glides as before; also when night falls
        for _ in 0..40{go(&mut m,0.,0.,0.,false);}assert_eq!(go(&mut m,1.,0.,0.,false),MoodAct::Set(ROOM_DAY,0.8));
        for _ in 0..40{go(&mut m,1.,0.,0.,false);}assert_eq!(go(&mut m,1.,0.,1.,false),MoodAct::Set(ROOM_NIGHT,6.0));
    }
    #[test]fn the_share_glides_and_is_told_only_when_it_changes(){
        let mut s=Share::default();let mut now=u32::MAX-300;assert_eq!(s.step(0.6,now,false,true),Some(0.6));
        for _ in 0..50{now=now.wrapping_add(16);assert_eq!(s.step(0.6,now,false,false),None)}
        let mut told=Vec::new();for _ in 0..80{now=now.wrapping_add(16);if let Some(g)=s.step(1.,now,false,false){told.push(g)}}
        assert!(told.windows(2).all(|w|w[1]>w[0]&&w[1]-w[0]<0.02));assert_eq!(told.last(),Some(&1.));assert!((28..34).contains(&told.len()),"{}",told.len());
        now=now.wrapping_add(16);assert_eq!(s.step(0.42,now,true,false),Some(0.42));now=now.wrapping_add(16);assert_eq!(s.step(0.42,now,false,true),Some(0.42));assert_eq!(s.step(0.42,now,false,false),None);
    }
    #[test]fn the_eye_is_quick_for_a_while_and_then_as_usual(){
        let mut e=Eye::default();let mut now=u32::MAX-200;assert_eq!(e.step(now,false,false),EyeAct::Keep);
        assert_eq!(e.step(now,true,true),EyeAct::Quick(12.));
        // the mood is put on in the same moment or a little later: still as quick as after the jump
        for k in 0..52{now=now.wrapping_add(17);assert_eq!(e.step(now,false,k==3),EyeAct::Keep,"{k}")}
        now=now.wrapping_add(34);assert_eq!(e.step(now,false,false),EyeAct::Usual);assert_eq!(e.step(now,false,false),EyeAct::Keep);
        // on foot through a door and back again
        assert_eq!(e.step(now,false,true),EyeAct::Quick(3.));now=now.wrapping_add(2000);assert_eq!(e.step(now,false,true),EyeAct::Keep);
        now=now.wrapping_add(2500);assert_eq!(e.step(now,false,false),EyeAct::Keep);now=now.wrapping_add(200);assert_eq!(e.step(now,false,false),EyeAct::Usual);
        // a jump while it is quick already
        assert_eq!(e.step(now,false,true),EyeAct::Quick(3.));now=now.wrapping_add(100);assert_eq!(e.step(now,true,false),EyeAct::Quick(12.));
    }
    #[test]fn never_asks_every_frame_when_the_number_is_missing(){let mut m=Mood::default();assert_eq!(run(&mut m,1.,0.,0.,3000,None).len(),3);}
    #[test]fn neither_a_fast_nor_a_slow_picture_makes_it_give_up(){
        for ms in [3,4,8,17,33,100]{let mut m=Mood::default();let (mut shown,mut next,mut from,mut takes)=(-1,-1,0u32,0u32);let mut v=Vec::new();
            for k in 0..240_000/ms{let now=tick(ms);let t=if k*ms<30_000{0.}else if k*ms<120_000{1.}else{0.};if now.wrapping_sub(from)>=takes{shown=next}
                match m.step(1.,0.,t,now,||Some(shown)){MoodAct::Set(x,s)=>{from=now;takes=(s*1000.) as u32;next=match x{ROOM_DAY=>4292,ROOM_NIGHT=>4293,_=>0};v.push(x)}MoodAct::Clear(_)=>unreachable!(),MoodAct::Keep=>{}}}
            assert_eq!(v,[ROOM_DAY,ROOM_NIGHT,ROOM_DAY],"{ms} ms a picture");assert!(!m.plain&&m.index==Some(4292));}
    }
    #[test]fn once_in_the_way_is_not_the_end(){
        let mut m=Mood::default();let v=run(&mut m,1.,0.,1.,420,Some(-1));assert_eq!(v,[MoodAct::Set(ROOM_NIGHT,0.8),MoodAct::Set(ROOM_NIGHT,1.2)]);
        assert!(run(&mut m,1.,0.,1.,2000,Some(4293)).is_empty());assert!(!m.plain);
    }
}

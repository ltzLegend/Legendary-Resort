// At a card table he sits by a plain movement of the game's, not by its own way of sitting. That one has little habits: a fist at the temple, an arm thrown back, one hand laid on the
// other, and the game leads those arms to where it wants them by itself, after everything else. Beneath our hands that was seen as arms that ran away and sprang back seven times a
// second (31 December 2026, the owner: "arm gitching", "Everyone's arms are glitching at tables I see"; filmed from his own seat: the left hand 26 centimetres to the right and back).
// So the game sets him down as before, and in the same place the plain movement takes over: he sits at a table and breathes. He is held there while it goes. To get up the game has
// him back for a moment, and then stands him up as it always did.
/// Hands on the table, back straight: a man, a woman.
const PLAIN:[(&str,&str);2]=[("ambient@scenarios@sit@chair@attable@male_a@average@base","base"),("ambient@scenarios@sit@chair@attable@female_a@average@base","base")];
const MALE:u64=0x8B7745B99260A055;
/// So long after he was told to sit he is where he will be (ms), and so long the game has him again before he stands up.
const THERE:u32=430;const AGAIN:u32=380;
#[derive(Clone,Copy)]
struct Settled{who:Id,mark:&'static m::Mark,clip:(u32,u32),since:u32,seen:u32}
static SETTLED:std::sync::Mutex<Option<Settled>>=std::sync::Mutex::new(None);
/// He is to stand up: who, and since when the game has him again.
static STANDS:std::sync::Mutex<Option<(Id,u32)>>=std::sync::Mutex::new(None);
fn plain(id:Id)->(u32,u32){let c=PLAIN[(has(MALE)&&no(MALE,&[id.0,id.1])) as usize];(crate::cheers::joaat(c.0),crate::cheers::joaat(c.1))}
fn plays(s:&Settled)->bool{yes(PLAYING,&[s.who.0,s.who.1,s.clip.0 as u64,s.clip.1 as u64,3])}
/// He sits on this chair by the plain movement.
fn settled(l:&Lease)->bool{SETTLED.lock().ok().and_then(|s|*s).is_some_and(|s|s.who==l.actor&&std::ptr::eq(s.mark,l.mark))}
/// Once a picture while he sits: as soon as he is where he will be the plain movement takes over, and it is begun again if anything has ended it.
fn settle(l:&Lease,p:Player,t:u32){
 if l.mark.kind!=m::Kind::Table||l.mark.n==0||!worked(l.mark.id){return}let Ok(mut q)=SETTLED.lock() else{return};
 if let Some(s)=q.as_mut().filter(|s|s.who==p.who&&std::ptr::eq(s.mark,l.mark)){
    if t.wrapping_sub(s.seen)<200{return}s.seen=t;if t.wrapping_sub(s.since)>600&&!plays(s){s.since=t;sit_by(p.who,s.clip,0.20);log(*l,"his plain movement again")}return}
 if t.wrapping_sub(l.since)<THERE||[HAVE,PLAY,PLAYING,END,WHERE,PLACE,FACING,STILL,SOLID,NOW].iter().any(|&n|!has(n)){return}
 let clip=plain(p.who);call(ASK,&[clip.0 as u64]);if !yes(HAVE,&[clip.0 as u64]){return}
 let Some(at)=read::<V>(WHERE,&[p.who.0,p.who.1,0]).filter(|q|q.iter().all(|v|v.is_finite())) else{return};
 feet(p.who,false);call(NOW,&[p.who.0,p.who.1,1,1]);call(STILL,&[p.who.0,p.who.1,1]);call(SOLID,&[p.who.0,p.who.1,0,1,0]);
 call(PLACE,&[p.who.0,p.who.1,xy(at),f(at[2]),0,0,0,f(-1.)]);call(FACING,&[p.who.0,p.who.1,f(turned(p.f))]);sit_by(p.who,clip,0.);
 *q=Some(Settled{who:p.who,mark:l.mark,clip,since:t,seen:t});let foot=world(l.mark.foot);
 log(*l,&format!("sits by the plain movement, {:.3} {:.3} {:.3} from his mark",at[0]-foot[0],at[1]-foot[1],at[2]-foot[2]))
}
/// He came to a table's chair on his own way and is on the seat now: the plain movement takes over from the one he sat down with, without the game's own sitting in between.
fn arrives(w:&Walk,p:Player,t:u32)->bool{
 let m=w.g.mark;if m.kind!=m::Kind::Table||m.n==0||!worked(m.id)||w.who!=p.who||!safe_body(p.who)||w.s<w.g.way.till-0.05{return false}
 let clip=plain(p.who);if !yes(HAVE,&[clip.0 as u64]){return false}let Ok(mut q)=SETTLED.lock() else{return false};
 let e=w.g.stand(world(m.foot),w.g.way.till);call(PLACE,&[w.who.0,w.who.1,xy(e.at),f(e.at[2]),1,1,0,f(-1.)]);call(FACING,&[w.who.0,w.who.1,f(m.yaw)]);feet(w.who,false);call(STILL,&[w.who.0,w.who.1,1]);call(SOLID,&[w.who.0,w.who.1,0,1,0]);
 sit_by(w.who,clip,0.45);*q=Some(Settled{who:w.who,mark:m,clip,since:t,seen:t});true
}
/// The whole of him, for ever.
fn sit_by(who:Id,c:(u32,u32),into:f32){
 #[repr(C,align(16))] struct Block([u8;0x100]);let mut b=Block([0;0x100]);let mut set=|at:usize,v:[u8;4]|b.0[at..at+4].copy_from_slice(&v);
 set(0x08,c.0.to_le_bytes());set(0x0C,c.1.to_le_bytes());set(0x14,1f32.to_le_bytes());set(0x18,1f32.to_le_bytes());set(0x20,into.to_le_bytes());set(0x24,0.25f32.to_le_bytes());set(0x28,(-1i32).to_le_bytes());set(0x38,1u32.to_le_bytes());set(0x50,(-1f32).to_le_bytes());
 call(PLAY,&[who.0,who.1,b.0.as_ptr() as u64]);
}
/// He is not held any more.
fn unhand(who:Id){call(STILL,&[who.0,who.1,0]);call(SOLID,&[who.0,who.1,1,1,0]);feet(who,true)}
/// He leaves this chair. True: that is seen to here. `gently`: the game sits him down once more and then stands him up; otherwise he stands behind his chair at once.
fn unsettle(l:&Lease,gently:Option<u32>)->bool{
 let Some(s)=SETTLED.lock().ok().and_then(|mut q|q.take()) else{return false};if s.who!=l.actor||!yes(EXISTS,&[s.who.0,s.who.1]){return false}unhand(s.who);
 // somebody has put him elsewhere meanwhile: he stays there
 let foot=world(s.mark.foot);if read::<V>(WHERE,&[s.who.0,s.who.1,0]).is_some_and(|q|(q[0]-foot[0]).hypot(q[1]-foot[1])>0.8||(q[2]-foot[2]).abs()>1.6){call(NOW,&[s.who.0,s.who.1,1,1]);return true}
 if let Some(t)=gently.filter(|_|safe_body(s.who)){take_seat(s.who,s.mark);if let Ok(mut q)=STANDS.lock(){*q=Some((s.who,t))}return true}
 call(NOW,&[s.who.0,s.who.1,1,1]);let (sn,cs)=s.mark.yaw.sin_cos();call(PLACE,&[s.who.0,s.who.1,xy([foot[0]+sn*0.72,foot[1]-cs*0.72,0.]),f(foot[2]+crate::sitdown::TALL),0,0,0,f(-1.)]);true
}
/// The game has had him long enough: he stands up.
fn stands_up(p:Player,t:u32){let Ok(mut q)=STANDS.lock() else{return};let Some((who,since))=*q else{return};
 if who!=p.who||t.wrapping_sub(since)>2500{*q=None;return}if t.wrapping_sub(since)<AGAIN{return}*q=None;if safe_body(who){call(FINISH,&[who.0,who.1,0,0]);}}
/// Its movements are asked for while he is about.
fn fetch_plain(id:Id){if has(ASK){call(ASK,&[plain(id).0 as u64]);}}

//! The man at the other end of the cue. He looks for a ball and a pocket, plays every good idea through in his head with the same balls as on the
//! table, takes the best, and then is a man: his hand is a little off.
use crate::balls::*;use crate::rules::*;
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Plan{pub dir:V2,pub speed:f64,pub side:f64,pub high:f64,/** a ball he means to sink, for the word above the table */pub target:Option<(u8,u8)>,pub worth:f64}
/// How steady his hand is: the spread of his aim in degrees and of his strength in parts.
#[derive(Clone,Copy,Debug)]pub struct Skill{pub aim:f64,pub force:f64,pub ideas:usize}
/// The house pro. 31 December 2026, the owner: he "hardly ever misses": he sank seven of ten and ran one and a half balls at a visit; now it is one of two, and two visits of three bring him one ball or none.
pub const FRIEND:Skill=Skill{aim:0.90,force:0.07,ideas:12};
pub const MASTER:Skill=Skill{aim:0.10,force:0.03,ideas:60};
pub fn clear(b:&Balls,a:V2,z:V2,wide:f64,but:&[usize])->bool{let d=sub(z,a);let l=len(d);if l<1e-9{return true}let u=mul(d,1.0/l);(0..COUNT).all(|i|{if but.contains(&i)||b.b[i].on!=On::Table{return true}let q=sub(b.b[i].p,a);let s=dot(q,u).clamp(0.0,l);len(sub(q,mul(u,s)))>=wide})}
/// The straight ways to sink one of `mine`: direction for the cue ball, how thin the cut is, how far it all is. Best first.
pub fn pots(t:&Table,b:&Balls,mine:&[u8])->Vec<(V2,f64,u8,u8,f64)>{
    let r=t.m.ball;let c=b.b[0].p;let mut v=vec![];
    for &m in mine{let o=b.b[m as usize].p;for (h,hole) in t.holes.iter().enumerate(){
        let goal=add(hole.mouth,mul(unit(sub(hole.at,hole.mouth)),0.012));let way=sub(goal,o);let far=len(way);let w=unit(way);
        // into a side pocket only from the front
        let open=unit(sub(hole.at,hole.mouth));let front=dot(w,open);if front<if h%3==1{0.52}else{0.30}{continue}
        let ghost=sub(o,mul(w,2.0*r));let line=sub(ghost,c);let dist=len(line);if dist<1e-6{continue}let d=unit(line);let cut=dot(d,w);if cut<0.16{continue}
        if !clear(b,c,ghost,2.0*r-0.002,&[0,m as usize])||!clear(b,o,goal,2.0*r-0.002,&[0,m as usize]){continue}
        if ghost[0].abs()>t.m.half_long-r*0.9||ghost[1].abs()>t.m.half_wide-r*0.9{continue}
        // how many degrees he may be off and still sink it, roughly
        let room=(hole.r*0.52).atan2(far)*cut*2.0*r/dist.max(0.12)*front.sqrt();v.push((d,cut,m,h as u8,room))}}
    v.sort_by(|a,b|b.4.partial_cmp(&a.4).unwrap());v
}
/// One idea played to its end. Gives the balls as they lie then and what happened.
pub fn think(t:&Table,b:&Balls,p:&Plan)->(Balls,Shot){let mut q=b.clone();let mut s=Shot::default();q.strike(p.dir,p.speed,p.side,p.high,t.m.ball);let mut n=0;while !q.still()&&n<9000{q.step(t,|e|s.hear(&e));n+=1}(q,s)}
/// What it is worth to him to have the table like this.
fn worth(t:&Table,m:&Match,me:Side,before:&Balls,after:&Balls,s:&Shot)->f64{
    let mine=m.mine(before,me);let last=mine==[8];
    let foul=s.cue||s.first.is_none_or(|f|!mine.contains(&f))||!s.rail;
    if s.down.contains(&8){return if last&&!foul{1000.0}else{-1000.0}}
    if foul{return -60.0-if s.cue{10.0}else{0.0}}
    let kind=m.kind[me.i()];let got=s.down.iter().filter(|&&d|kind.is_none_or(|k|k.has(d))).count();let gave=s.down.len()-got;
    let mut v=0.0;
    if got>0{v+=40.0+6.0*(got as f64-1.0)-8.0*gave as f64;let mut n=m.clone();if kind.is_none(){let k=if Kind::Solids.has(s.down[0]){Kind::Solids}else{Kind::Stripes};n.kind[me.i()]=Some(k);n.kind[me.other().i()]=Some(k.other())}n.broke=true;
        // the next ball lies well?
        if let Some(q)=pots(t,after,&n.mine(after,me)).first(){v+=(q.4.to_degrees()*9.0).min(26.0)}}
    else{// nothing sunk: the other should not have it easy
        v-=10.0*gave as f64;if let Some(q)=pots(t,after,&m.mine(after,me.other())).first(){v-=(q.4.to_degrees()*8.0).min(30.0)}}
    v
}
/// All he can think of, best idea first in line. `c`: chance, the same chance gives the same idea.
pub fn choose(t:&Table,b:&Balls,m:&Match,me:Side,k:Skill,c:&mut Chance)->Plan{
    let mine=m.mine(b,me);let r=t.m.ball;
    if !m.broke{let o=b.b[1].p;let d=unit(sub([o[0]-r*0.2,o[1]+0.25*r*c.bell()],b.b[0].p));return Plan{dir:turned(d,k.aim*0.5*c.bell()),speed:9.2+0.8*c.part(),side:0.0,high:0.08,target:None,worth:0.0}}
    let mut n=0;fn tryit(best:&mut Option<Plan>,p:Plan,n:&mut usize,t:&Table,b:&Balls,m:&Match,me:Side){*n+=1;let (a,s)=think(t,b,&p);let w=worth(t,m,me,b,&a,&s)+p.worth;if best.as_ref().is_none_or(|b|w>b.worth){*best=Some(Plan{worth:w,..p})}}let mut best:Option<Plan>=None;
    for (d,cut,ball,h,room) in pots(t,b,&mine){
        // a man does not try what he sinks one time in ten
        let sure=(room.to_degrees()/k.aim).min(3.0);if n>=k.ideas{break}
        let way=len(sub(b.b[ball as usize].p,b.b[0].p))+len(sub(t.holes[h as usize].mouth,b.b[ball as usize].p));let base=(1.05+0.75*way)/cut.max(0.35).sqrt();
        for (f,high) in [(1.0,0.0),(1.35,-0.25),(1.2,0.3),(1.8,0.1)]{if n<k.ideas{tryit(&mut best,Plan{dir:d,speed:(base*f).min(6.0),side:0.0,high,target:Some((ball,h)),worth:-(3.0-sure)*14.0},&mut n,t,b,m,me)}}
    }
    // no ball to sink: hit one of his own fairly and leave little
    if best.as_ref().is_none_or(|b|b.worth<14.0){for i in 0..k.ideas{let o=b.b[mine[i%mine.len()] as usize].p;let d=unit(sub(o,b.b[0].p));let off=(2.0*r/len(sub(o,b.b[0].p)).max(0.1)).min(0.6)*0.9*(2.0*c.part()-1.0);tryit(&mut best,Plan{dir:turned(d,off.to_degrees()),speed:0.9+2.4*c.part(),side:0.0,high:0.0,target:None,worth:-6.0},&mut n,t,b,m,me)}
        // all blocked: over the cushions
        for i in 0..k.ideas{let a=i as f64*360.0/k.ideas as f64+7.0*c.part();tryit(&mut best,Plan{dir:turned([1.0,0.0],a),speed:2.6+1.6*c.part(),side:0.0,high:0.0,target:None,worth:-10.0},&mut n,t,b,m,me)}}
    let p=best.unwrap();Plan{dir:turned(p.dir,k.aim*c.bell()),speed:p.speed*(1.0+k.force*c.bell()),..p}
}
pub fn turned(d:V2,deg:f64)->V2{let (s,c)=deg.to_radians().sin_cos();[d[0]*c-d[1]*s,d[0]*s+d[1]*c]}
/// Where he puts the cue ball when he has it in hand.
pub fn lay(t:&Table,b:&Balls,m:&Match,me:Side,c:&mut Chance)->V2{
    let r=t.m.ball;let mut best=([-t.m.half_long*0.5,0.0],-1.0);
    if !m.broke{return [-t.m.half_long*0.5-0.05,0.12*(2.0*c.part()-1.0)]}
    let mine=m.mine(b,me);let mut q=b.clone();
    for i in 0..220{let p=if i<120&&!mine.is_empty(){// straight behind a ball that hangs before a pocket
            let o=b.b[mine[i%mine.len()] as usize].p;let h=t.holes[(i/mine.len())%6];let w=unit(sub(h.mouth,o));sub(o,mul(w,2.0*r+0.22+0.12*c.part()))}else{[(2.0*c.part()-1.0)*(t.m.half_long-0.1),(2.0*c.part()-1.0)*(t.m.half_wide-0.1)]};
        if !free(t,b,p){continue}q.b[0]=Ball::at(p);let v=pots(t,&q,&mine).first().map_or(0.0,|x|x.4);if v>best.1{best=(p,v)}}
    if !free(t,b,best.0){for _ in 0..4000{let p=[(2.0*c.part()-1.0)*(t.m.half_long-0.1),(2.0*c.part()-1.0)*(t.m.half_wide-0.1)];if free(t,b,p){return p}}}
    best.0
}
/// The cue ball may lie here: on the cloth and on no other ball.
pub fn free(t:&Table,b:&Balls,p:V2)->bool{t.inside(p)&&(1..COUNT).all(|i|b.b[i].on!=On::Table||len(sub(b.b[i].p,p))>2.0*t.m.ball+0.001)}
#[cfg(test)]mod tests{
    use super::*;
    fn play(seed:u64,a:Skill,z:Skill)->(Side,u32,u32,[u32;2]){
        let t=Table::new(crate::place::MEASURE);let mut c=Chance(seed);let mut b=rack(&t,&mut c);let mut m=Match::new(if seed&1==0{Side::Me}else{Side::Him});let mut fouls=0;let mut pots=[0u32;2];
        for n in 0..400{let me=m.turn;let k=if me==Side::Me{a}else{z};if m.hand{b.b[0]=Ball::at(lay(&t,&b,&m,me,&mut c));assert!(free(&t,&b,b.b[0].p))}
            let before=m.kind[me.i()].map(|k|Match::left(&b,k));let p=choose(&t,&b,&m,me,k,&mut c);let (q,s)=think(&t,&b,&p);b=q;let w=m.judge(&s,&b,before);if w.iter().any(|w|matches!(w,Word::Foul(_))){fouls+=1}if w.contains(&Word::Again){pots[me.i()]+=1}
            if w.contains(&Word::Rerack){b=rack(&t,&mut c)}if let Some(s)=m.over{return (s,n+1,fouls,pots)}}
        panic!("no end {seed} {m:?}")}
    #[test]fn two_friends_finish_every_game(){let mut len=0;let mut f=0;let mut me=0;let n=24;let mut p=0;for s in 0..n{let (w,k,fouls,pots)=play(s,FRIEND,FRIEND);len+=k;f+=fouls;p+=pots[0]+pots[1];if w==Side::Me{me+=1}}println!("{n} games between friends: {:.1} shots, {:.1} fouls, {:.1} runs on, first won {me}",len as f64/n as f64,f as f64/n as f64,p as f64/n as f64);assert!(len/(n as u32)<70)}
    #[test]fn the_master_beats_the_friend(){let mut won=0;let n=16;for s in 100..100+n{if play(s,MASTER,FRIEND).0==Side::Me{won+=1}}println!("the master won {won} of {n}");assert!(won*10>=n*6)}
    #[test]fn how_long_he_thinks(){let t=Table::new(crate::place::MEASURE);let mut c=Chance(3);let mut b=rack(&t,&mut c);let m0=Match::new(Side::Him);let p=choose(&t,&b,&m0,Side::Him,FRIEND,&mut c);b=think(&t,&b,&p).0;if b.b[0].on!=On::Table{b.b[0]=Ball::at([-0.6,0.0])}let mut m=m0;m.broke=true;let s=std::time::Instant::now();let p=choose(&t,&b,&m,Side::Him,FRIEND,&mut c);println!("one thought {:.0} ms: {p:?}",s.elapsed().as_secs_f64()*1e3)}
}

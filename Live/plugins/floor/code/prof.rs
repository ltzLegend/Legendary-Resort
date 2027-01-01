// Test help: with the bench plugin beside it this one says every ten seconds how long the parts of its turn took and which
// questions to the game were asked how often. Without it nothing is measured.
use std::{cell::RefCell,collections::HashMap,time::Instant};
#[derive(Default)]
struct Prof{on:Option<bool>,at:Option<Instant>,name:&'static str,parts:Vec<(&'static str,f64)>,asked:HashMap<u64,(u32,f64)>,turns:u32,since:Option<Instant>,most:f64,turn:f64}
thread_local!{static P:RefCell<Prof> =RefCell::default();}
fn add(p:&mut Prof,now:Instant){
    if let Some(a)=p.at{let d=(now-a).as_secs_f64()*1e3;p.turn+=d;let n=p.name;
        if let Some(q)=p.parts.iter_mut().find(|q|q.0==n){q.1+=d}else{p.parts.push((n,d))}}
}
/// From here on the time belongs to this part.
pub(crate) fn part(name:&'static str){P.with(|p|if let Ok(mut p)=p.try_borrow_mut(){
    if p.on!=Some(true){return}let now=Instant::now();add(&mut p,now);p.at=Some(now);p.name=name})}
/// The turn is over; what comes until the next one is not ours.
pub(crate) fn rest(mut say:impl FnMut(String)){P.with(|p|if let Ok(mut p)=p.try_borrow_mut(){
    let on=*p.on.get_or_insert_with(super::testing);if !on{return}
    let now=Instant::now();add(&mut p,now);p.at=None;p.turns+=1;p.most=p.most.max(p.turn);p.turn=0.;
    let since=*p.since.get_or_insert(now);if (now-since).as_secs_f64()<10.{return}
    let n=p.turns.max(1) as f64;let mut parts=std::mem::take(&mut p.parts);parts.sort_by(|a,b|b.1.total_cmp(&a.1));
    say(format!("Prof turn {:.2} ms, most {:.1}; {}",parts.iter().map(|q|q.1).sum::<f64>()/n,p.most,parts.iter().take(11).map(|q|format!("{} {:.2}",q.0,q.1/n)).collect::<Vec<_>>().join(" ")));
    let mut asked:Vec<_>=std::mem::take(&mut p.asked).into_iter().collect();asked.sort_by(|a,b|b.1.1.total_cmp(&a.1.1));
    let (c,t)=asked.iter().fold((0u32,0.),|s,a|(s.0+a.1.0,s.1+a.1.1));
    say(format!("Prof asks {:.0} a turn, {:.2} ms: {}",c as f64/n,t/n,asked.iter().take(7).map(|a|format!("{:X} x{:.1} {:.3}",a.0>>40,a.1.0 as f64/n,a.1.1/n)).collect::<Vec<_>>().join(", ")));
    say(crate::quick::told());
    p.turns=0;p.most=0.;p.since=Some(now);
})}
/// One question to the game, timed.
#[inline] pub(crate) fn ask<T>(id:u64,f:impl FnOnce()->T)->T{
    if !P.with(|p|p.try_borrow().is_ok_and(|p|p.on==Some(true)&&p.at.is_some())){return f()}
    let a=Instant::now();let r=f();let d=a.elapsed().as_secs_f64()*1e3;
    P.with(|p|if let Ok(mut p)=p.try_borrow_mut(){let e=p.asked.entry(id).or_default();e.0+=1;e.1+=d});r
}

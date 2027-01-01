use super::*;
#[path="preview.rs"] mod preview;
use std::collections::{HashMap,HashSet};

#[derive(Default)]
struct Offline{
    serial:u64,owned:HashMap<u64,(u64,bool,V,V)>,requests:HashSet<u64>,
    max:usize,refuse:bool,delayed:bool,foreign:u64,
}
impl Host for Offline{
    fn ours(&mut self,id:Id,key:u64)->Option<bool>{
        Some(self.owned.get(&id.0).is_some_and(|o|o.0==key)&&id.1==42)
    }
    fn hide(&mut self,id:Id,hide:bool){assert_ne!(id.0,self.foreign);self.owned.get_mut(&id.0).unwrap().1=!hide;}
    fn setup(&mut self,id:Id,p:V){assert_ne!(id.0,self.foreign);self.owned.get_mut(&id.0).unwrap().2=p}
    fn rotate(&mut self,id:Id,v:V,_order:u64){assert_ne!(id.0,self.foreign);self.owned.get_mut(&id.0).unwrap().3=v}
    fn destroy(&mut self,id:Id){assert_ne!(id.0,self.foreign);if !self.delayed{self.owned.remove(&id.0).unwrap();}}
    fn request(&mut self,k:u64)->bool{if self.refuse{return false} assert!(self.requests.insert(k));true}
    fn loaded(&mut self,k:u64)->bool{assert!(self.requests.contains(&k));!self.refuse}
    fn release(&mut self,k:u64){assert!(self.requests.remove(&k));}
}
fn step(r:&mut Runtime,h:&mut Offline,p:V,at:u32){
    r.tick(h,Some(p),at);
    let mut created=0;
    while let Some(job)=r.begin(h,at){
        h.serial+=1;
        h.owned.insert(h.serial,(job.key,false,job.at,[0.;3]));
        r.finish(job,Id(h.serial,42));
        created+=1;
        assert!(created<=PACE as usize);
        assert!(h.owned.len()<=MAX);
        h.max=h.max.max(h.owned.len());
    }
    assert!(r.selection.n<=CABINETS);
    let mut places=HashSet::new();
    // the books say the same as looking through the lists
    for (i,s) in r.slots.iter().enumerate(){if s.stage!=Stage::Free{assert_eq!(r.stands.at(s.place),Some(i),"{:?}",s.place)}}
    assert_eq!(r.stands.0.iter().flatten().flatten().filter(|c|**c!=0).count(),r.slots.iter().filter(|s|s.stage!=Stage::Free).count());
    for w in &r.plan.w[..r.plan.n]{assert_eq!(r.plan.get(w.place).map(|x|(x.angle,x.show)),r.plan.w[..r.plan.n].iter().find(|v|v.place==w.place).map(|x|(x.angle,x.show)))}
    assert_eq!(r.plan.book.0.iter().flatten().flatten().filter(|c|**c!=0).count(),{let mut v:Vec<_>=r.plan.w[..r.plan.n].iter().map(|w|(w.place.station,w.place.col,w.place.row)).collect();v.sort();v.dedup();v.len()});
    for s in &r.slots{
        if matches!(s.stage,Stage::Free|Stage::Retiring){continue}
        assert!(places.insert((s.place.station,s.place.col,s.place.row)))
    }
}
fn frame(r:&mut Runtime,h:&mut Offline,s:usize,t:u32){step(r,h,STATIONS[s].center,t)}
fn js(id:usize,event:&str)->String{
    format!(r#"{{"id":"{}","e":"{}"}}"#,std::str::from_utf8(STATIONS[id].id).unwrap(),event)
}
fn stop(i:usize,rows:usize,text:bool)->String{
    let st=&STATIONS[i];let keys=TITLES[st.title].symbols;
    let grid=(0..rows).map(|row|{
        let vals=(0..st.cols).map(|c|{
            let n=(c+row)%keys.len();
            if text{format!("\"{}\"",std::str::from_utf8(keys[n]).unwrap())}else{n.to_string()}
        }).collect::<Vec<_>>();
        format!("[{}]",vals.join(","))
    }).collect::<Vec<_>>();
    format!("{{ \"cells\":[{}],\"e\":\"stop\",\"win\":1.25e2, \"id\":\"{}\" }}",grid.join(","),std::str::from_utf8(st.id).unwrap())
}
fn pick(slug:&[u8])->usize{STATIONS.iter().position(|s|TITLES[s.title].slug==slug).unwrap()}
#[test]
fn wire_grid_all_211_stations(){
    for (i,st) in STATIONS.iter().enumerate(){
        assert_eq!(parse_event(js(i,"spin").as_bytes()),Some((i,Action::Spin)));
        assert_eq!(parse_event(js(i,"leave").as_bytes()),Some((i,Action::Leave)));
        let a=parse_event(stop(i,3,true).as_bytes()).unwrap();
        let b=parse_event(stop(i,3,false).as_bytes()).unwrap();
        assert_eq!(a,b);
        let four=parse_event(stop(i,4,true).as_bytes());
        if matches!(TITLES[st.title].slug,b"lagoon-lights"|b"champagne-tower"){assert_eq!(four,Some(a))}else{assert_eq!(four,None)}
    }
}
#[test]
fn bad_input_cannot_move_the_display(){
    let mut r=INITIAL;let i=0;assert!(r.event(js(i,"spin").as_bytes(),100));
    let x=stop(0,3,false);
    for bad in [String::new(),x.replace("[0,1,2,3,4]","[1,2,3]"),x.replace("0,1","999,1"),
                x.replace("0,1","00,1"),x.replace("0,1","-1,1"),x.replace("stop","won"),x.replace("1.25e2","NaN"),
                x.replace("1.25e2","0,\"win\":0"),x.replace("01S1","missing"),x.clone()+"x"," ".repeat(3000)]{
        assert!(!r.event(bad.as_bytes(),122));assert!(r.focus.target.is_none())
    }
    r.event(js(1,"leave").as_bytes(),242);assert_eq!(r.focus.station,0);
    assert!(r.event(stop(1,3,true).as_bytes(),244));assert!(r.focus.target.is_none());
}
#[test]
fn fake_sender_and_final_cells(){
    for (slug,rows) in [(&b"standing-ovation"[..],3),(&b"cherry-strike"[..],3),(&b"lagoon-lights"[..],4),(&b"champagne-tower"[..],4)]{
        let i=pick(slug);let st=&STATIONS[i];let mut r=INITIAL;let mut h=Offline::default();
        for n in 0..45{frame(&mut r,&mut h,i,n*16)}
        assert!(r.event(js(i,"spin").as_bytes(),760));
        for n in 0..40{frame(&mut r,&mut h,i,760+16*n)}
        let shown=|r:&Runtime,row:i8|r.slots.iter().filter(|s|s.visible&&s.place.station==i&&s.place.row==row).count();
        assert_eq!(shown(&r,BLUR),st.cols);assert_eq!(shown(&r,0),0);
        assert!(r.event(stop(i,rows,true).as_bytes(),1500));
        for n in 0..100{frame(&mut r,&mut h,i,1500+27*n)}
        for row in [-1,0,1]{
            assert_eq!(shown(&r,row),st.cols);
            for j in 0..st.cols{
                let s=r.slots.iter().find(|s|s.place==Place{station:i,col:j,row}).unwrap();
                let (_,on,q,v)=h.owned[&s.id.0];
                let target=face(i,(j as i8+1-row) as u8);
                assert!(on);assert!(d2(q,st.pos(j,row,&DEFAULT))<1e-10);
                assert!(d2(v,st.rot(target,&DEFAULT))<1e-8)
            }
        }
        assert_eq!(shown(&r,BLUR),0);
        assert!(r.event(js(i,"leave").as_bytes(),4400));
        // what it stopped on stays while he is near, and the machine lives on by itself once he is gone
        for n in 0..40{frame(&mut r,&mut h,i,4401+n*500)}
        assert_eq!(shown(&r,1),st.cols);assert_eq!(shown(&r,-1),st.cols);
        r.tick(&mut h,Some([500.,500.,0.]),24500);assert_eq!(r.focus.station,NONE);
        for n in 0..5{frame(&mut r,&mut h,i,24600+n*16)}
        assert_eq!(shown(&r,1),0);assert_eq!(shown(&r,-1),0);
        r.cleanup(&mut h);assert!(h.owned.is_empty()&&h.requests.is_empty());
        println!("fake sender | {} | {}x{} -> {} visible cells, peak {} owned, 0 on unload",
                 std::str::from_utf8(slug).unwrap(),st.cols,rows,st.cols*3,h.max);
    }
}
#[test]
fn clock_wrap_and_skipped_turns(){
    let mut f=IDLE;
    f.receive(0,Action::Spin,0,&DEFAULT);
    let mut g=f;
    let mut clock=Clock{last:u32::MAX-49,total:0};
    assert_eq!(clock.stamp(50),100);
    for k in 0..710{let _=g.pose(0,0,k,&DEFAULT);}
    for m in [&mut f,&mut g]{m.receive(0,Action::Stop([[1;5];3]),710,&DEFAULT)}
    for j in 0..5{
        for k in [732,950,1107,1612,2103,4000]{
            assert_eq!(f.pose(0,j,k,&DEFAULT),g.pose(0,j,k,&DEFAULT))
        }
        let stop=710+BRAKE+STAGGER*j as u64;
        assert!(!f.pose(0,j,stop-1,&DEFAULT).rows);
        assert!(f.pose(0,j,stop,&DEFAULT).rows);
        let target=face(0,1);
        assert!((f.pose(0,j,stop+56,&DEFAULT).angle-target-4.).abs()<0.001);
        assert_eq!(f.pose(0,j,stop+240,&DEFAULT).angle,target);
    }
}
#[test]
fn reload_all_or_nothing(){
    let mut c=DEFAULT;parse_config(CONFIG_BYTES,&mut c).unwrap();assert_eq!(c,DEFAULT);
    let data=std::str::from_utf8(CONFIG_BYTES).unwrap();
    let good=data.replace("axis x","axis y").replace("direction 1","direction -1");
    parse_config(good.as_bytes(),&mut c).unwrap();assert_eq!(c.axis,1);assert_eq!(c.dir,-1.);
    let prior=c;
    for bad in [good.replace("axis y","axis w"),good.replace("order 2","order 6"),good.replace("units rad",""),good.replace("rise_m 0","rise_m NaN"),good.clone()+"\naxis z\n"]{
        assert!(parse_config(bad.as_bytes(),&mut c).is_err());assert_eq!(c,prior);
    }
}
#[test]
fn hysteresis(){
    // Isolate the furthest cabinet by height and inspect thresholds directly.
    let i=0;
    let at=|r:f32|{let mut p=STATIONS[i].center;p[2]-=r;p};
    let s=NO_STATIONS.near(at(32.05));assert!(!s.ids.contains(&i));
    let s=s.near(at(31.99));assert!(s.ids.contains(&i));
    let s=s.near(at(37.99));assert!(s.ids.contains(&i));
    assert!(!s.near(at(38.01)).ids.contains(&i));
}
#[test]
fn proximity_order_and_budgets(){
    let mut r=INITIAL;let mut h=Offline::default();
    for i in 0..211{
        let p=STATIONS[i].center;
        for n in 0..28{step(&mut r,&mut h,p,16*(i as u32*28+n))}
        let mut expected:Vec<_>=(0..211).filter(|&j|d2(p,STATIONS[j].center)<=COME).collect();
        expected.sort_by(|&a,&b|d2(p,STATIONS[a].center).total_cmp(&d2(p,STATIONS[b].center)));
        for (n,&e) in expected.iter().take(CABINETS).enumerate(){assert_eq!(r.selection.ids[n],e)}
    }
    println!("211 station fly-through | {} objects peak, {} successful creates",h.max,h.serial);
    step(&mut r,&mut h,[0.;3],100000);assert!(h.owned.is_empty()&&h.requests.is_empty());
}
#[test]
fn cleanup_when_spawn_blocked_or_delete_delayed(){
    let mut r=INITIAL;let mut h=Offline{refuse:true,..Offline::default()};
    frame(&mut r,&mut h,0,100);assert!(h.owned.is_empty());
    h.refuse=false;for n in 0..80{frame(&mut r,&mut h,0,2000+n*25)}
    h.delayed=true;
    for n in 0..40{frame(&mut r,&mut h,78,4000+n*25)}
    assert!(h.max<=MAX);
    h.delayed=false;r.cleanup(&mut h);assert!(h.owned.is_empty()&&h.requests.is_empty())
}
#[test]
fn unrelated_or_recycled_id_is_never_mutated(){
    let mut r=INITIAL;let mut h=Offline::default();frame(&mut r,&mut h,0,42);frame(&mut r,&mut h,0,43);
    h.foreign=1;h.owned.get_mut(&1).unwrap().0=999999;
    frame(&mut r,&mut h,0,44);
    r.cleanup(&mut h);assert_eq!(h.owned.len(),1);assert!(h.owned.contains_key(&1))
}
#[test]
fn pending_spawns_reserve_budget_and_are_rechecked(){
    let mut r=INITIAL;let mut h=Offline::default();r.tick(&mut h,Some(STATIONS[0].center),42);
    let jobs:Vec<_>=(0..8).filter_map(|_|r.begin(&mut h,9)).collect();assert_eq!(jobs.len(),PACE as usize);
    r.tick(&mut h,None,90);
    for (j,item) in jobs.iter().enumerate(){
        let id=j as u64+1;h.owned.insert(id,(item.key,false,item.at,[0.;3]));
        r.finish(*item,Id(id,42));
    }
    r.tick(&mut h,None,120);assert!(h.owned.is_empty());
    r.cleanup(&mut h);assert!(h.requests.is_empty())
}


fn timed(i:usize,at:&[u16])->String{
    let list=at.iter().map(|n|n.to_string()).collect::<Vec<_>>().join(",");
    stop(i,3,true).replace("\"win\"",&format!("\"at\":[{list}],\"win\""))
}
#[test]
fn every_reel_rests_when_it_is_told_to(){
    let i=0;let st=&STATIONS[i];
    // the player waits, has two scatters in view, or stops the reels at once
    for at in [[700u16,970,1240,1510,1780],[700,970,2190,3410,4630],[0,0,0,0,0]]{
        let Some((_,Action::Rest(cells,times)))=parse_event(timed(i,&at).as_bytes()) else{panic!()};
        assert_eq!(times,at);
        let mut f=IDLE;f.receive(i,Action::Spin,1000,&DEFAULT);
        f.receive(i,Action::Rest(cells,times),1430,&DEFAULT);
        for j in 0..st.cols{
            let rest=1430+(at[j] as u64).max(SNAP);
            assert!(!f.pose(i,j,rest-1,&DEFAULT).rows&&f.pose(i,j,rest,&DEFAULT).rows,"reel {j} of {at:?}");
            assert_eq!(f.pose(i,j,rest+240,&DEFAULT).angle,face(i,cells[1][j]));
            // it never jumps and never turns back before it rests
            let mut last=f.pose(i,j,1000,&DEFAULT).angle;
            for t in 1001..rest{let a=f.pose(i,j,t,&DEFAULT).angle;let d=signed(a-last);assert!((-0.02..5.).contains(&d),"{j} {t}: {d}");last=a}
        }
    }
    // without a spin before it the reels still end where they must
    let mut f=IDLE;f.receive(i,Action::Rest([[2;5];3],[900;5]),50,&DEFAULT);
    assert_eq!(f.pose(i,3,50+900+240,&DEFAULT).angle,face(i,2));
    for bad in ["\"at\":[1,2,3],","\"at\":[1,2,3,4,99999],","\"at\":[1,2,3,4,-5],","\"at\":[1,2,3,4,5,6],","\"held\":\"111\","]{
        assert_eq!(parse_event(stop(i,3,true).replace("\"win\"",&format!("{bad}\"win\"")).as_bytes()),None,"{bad}");
    }
}
#[test]
fn held_cells_stay_and_the_others_turn_by_themselves(){
    let i=pick(b"black-pearl");let st=&STATIONS[i];let mut r=INITIAL;let mut h=Offline::default();
    for n in 0..45{frame(&mut r,&mut h,i,n*16)}
    assert!(r.event(stop(i,3,true).as_bytes(),760));
    for n in 0..200{frame(&mut r,&mut h,i,760+16*n)}
    let again=|held:&str|stop(i,3,true).replace("\"stop\"","\"again\"").replace("[0,1","[0,1").replace("\"win\"",&format!("\"held\":\"{held}\",\"ms\":560,\"win\""));
    let held="100000010000001";let mut ask=again(held);
    let keys=TITLES[st.title].symbols;let name=|n:usize|format!("\"{}\"",std::str::from_utf8(keys[n]).unwrap());
    ask=ask.replace(&name(2),"§").replace(&name(4),&name(2)).replace("§",&name(4));       // some cells get another face
    let Some((_,Action::Again(cells,stay,ms)))=parse_event(ask.as_bytes()) else{panic!("{ask}")};
    assert_eq!(ms,560);assert!(stay[0][0]&&stay[1][2]&&stay[2][4]&&!stay[0][1]);
    let shown=|r:&Runtime,row:i8,col:usize|{let s=r.slots.iter().find(|s|s.place==Place{station:i,col,row}).unwrap();assert!(s.visible,"{row} {col}");s.rot};
    let before:Vec<V>=(0..15).map(|k|shown(&r,1-(k/5) as i8,k%5)).collect();
    assert!(r.event(ask.as_bytes(),4000));
    let mut turned=[false;15];
    for n in 0..60{
        frame(&mut r,&mut h,i,4000+16*n);
        for k in 0..15{let v=shown(&r,1-(k/5) as i8,k%5);if d2(v,before[k])>1e-8{turned[k]=true;assert!(!stay[k/5][k%5])}}
    }
    for k in 0..15{assert_eq!(turned[k],!stay[k/5][k%5],"{k}");
        assert!(d2(shown(&r,1-(k/5) as i8,k%5),st.rot(face(i,cells[k/5][k%5]),&DEFAULT))<1e-8)}
    for bad in [ask.replace(held,"1"),ask.replace(held,"10000001000000x"),ask.replace("\"ms\":560,","")]{assert_eq!(parse_event(bad.as_bytes()),None)}
    assert!(r.event(js(i,"spin").as_bytes(),6000));frame(&mut r,&mut h,i,6200);assert!(r.focus.again.is_none());
    r.cleanup(&mut h);assert!(h.owned.is_empty()&&h.requests.is_empty())
}
/// Every line the slot game of the floor plugin sends, for all titles and features (its own checks write the list).
#[test]
fn all_the_slot_game_says_is_understood(){
    let Ok(list)=std::fs::read_to_string("slot-events.txt")else{println!("no list");return};
    let mut n=[0;5];
    for l in list.lines(){
        let Some((_,a))=parse_event(l.as_bytes())else{panic!("not understood: {l}")};
        n[match a{Action::Spin=>0,Action::Stop(_)=>1,Action::Rest(..)=>2,Action::Again(..)=>3,Action::Leave=>4,Action::Sit=>5}]+=1;
    }
    println!("spin {} stop {} timed {} again {} leave {}",n[0],n[1],n[2],n[3],n[4]);assert!(n[0]>40&&n[1]==0&&n[2]>=n[0]&&n[2]<=2*n[0]&&n[3]>20&&n[4]==22,"{n:?}");
}

#[test]
fn the_player_stops_the_reels_himself(){
    let i=0;let st=&STATIONS[i];
    let Some((_,Action::Rest(cells,times)))=parse_event(timed(i,&[460,730,1000,1270,1540]).as_bytes()) else{panic!()};
    for press in [1420u64,1800,2100,2700,4000]{
        let mut f=IDLE;f.receive(i,Action::Spin,1000,&DEFAULT);f.receive(i,Action::Rest(cells,times),1300,&DEFAULT);let mut slow=f;
        let mut last=[0.;5];for t in 1000..=press{for j in 0..5{last[j]=f.pose(i,j,t,&DEFAULT).angle}}
        f.receive(i,Action::Rest(cells,[0;5]),press,&DEFAULT);
        for j in 0..st.cols{
            let done=1300+times[j] as u64<=press;let mut a=last[j];
            for t in press..press+SNAP{let p=f.pose(i,j,t,&DEFAULT);let d=signed(p.angle-a);if done{assert_eq!(p,slow.pose(i,j,t,&DEFAULT))}else{assert!((-0.05..8.).contains(&d),"{press} {j} {t} {d}");assert!(!p.fast)}a=p.angle}
            let p=f.pose(i,j,press+SNAP,&DEFAULT);assert!(p.rows);assert_eq!(f.pose(i,j,press+SNAP+BOUNCE,&DEFAULT).angle,face(i,cells[1][j]));
        }
        // the next spin starts from there
        f.receive(i,Action::Spin,6000,&DEFAULT);assert!(f.snap.is_none()&&f.target.is_none());let _=&mut slow;
    }
}

/// What is asked of the game each picture once everything stands: that is what the reels cost.
#[test]
fn a_full_floor_of_reels_stays_cheap(){
    #[derive(Default)]struct Count{inner:Offline,asked:usize,moved:usize}
    impl Host for Count{
        fn ours(&mut self,id:Id,key:u64)->Option<bool>{self.asked+=1;self.inner.ours(id,key)}
        fn hide(&mut self,id:Id,h:bool){self.moved+=1;self.inner.hide(id,h)}fn setup(&mut self,id:Id,p:V){self.inner.setup(id,p)}
        fn rotate(&mut self,id:Id,v:V,o:u64){self.moved+=1;self.inner.rotate(id,v,o)}fn destroy(&mut self,id:Id){self.inner.destroy(id)}
        fn request(&mut self,k:u64)->bool{self.inner.request(k)}fn loaded(&mut self,k:u64)->bool{self.inner.loaded(k)}fn release(&mut self,k:u64){self.inner.release(k)}
    }
    let mut r=INITIAL;let mut h=Count::default();let p=STATIONS[pick(b"top-billing")].center;let mut at=0;
    let mut turn=|r:&mut Runtime,h:&mut Count|{at+=16;r.tick(h,Some(p),at);while let Some(job)=r.begin(h,at){h.inner.serial+=1;h.inner.owned.insert(h.inner.serial,(job.key,false,job.at,[0.;3]));r.finish(job,Id(h.inner.serial,42));}};
    for _ in 0..400{turn(&mut r,&mut h)}
    let there=h.inner.owned.len();assert!(there>=200,"{there}");
    let shown=r.slots.iter().filter(|s|s.visible).count();assert!(shown*10>=there*7,"{shown} of {there}");
    (h.asked,h.moved)=(0,0);for _ in 0..1000{turn(&mut r,&mut h)}
    println!("{there} reels, {shown} in sight: {:.1} checks and {:.1} moves a picture",h.asked as f32/1000.,h.moved as f32/1000.);
    assert!(h.asked<=1000*(there/LOOK+3),"{}",h.asked);assert!(h.moved<=1000*45,"{}",h.moved);
    r.cleanup(&mut h);assert!(h.inner.owned.is_empty());
}
/// A machine that comes nearer does not change what it shows.
#[test]
fn resting_and_turning_reels_agree(){
    for id in [0usize,40,120]{for col in 0..STATIONS[id].cols{for t in (0..60_000u64).step_by(37){
        let p=IDLE.pose(id,col,t,&DEFAULT);let (_,age,brake)=Focus::phase(id,col,t);
        if age>=brake+BRAKE+BOUNCE{assert_eq!(p.angle,IDLE.rest(id,col,t,&DEFAULT))}
    }}}
}

/// He sits down: reels that turn come to rest once, those that rest do not move, and nothing turns until he plays.
#[test]
fn the_reels_wait_for_him(){
    let i=0;let mut turning=0;
    for sat in (0..40_000u64).step_by(331){
        let mut f=IDLE;let before:Vec<_>=(0..5).map(|j|f.pose(i,j,sat,&DEFAULT)).collect();
        let Some((_,a))=parse_event(js(i,"sit").as_bytes()) else{panic!()};f.receive(i,a,sat,&DEFAULT);
        for j in 0..5{
            let mut last=before[j].angle;let mut way=0.;
            for t in sat..sat+BRAKE+BOUNCE{let p=f.pose(i,j,t,&DEFAULT);assert_eq!(p.rows,t>=sat+BRAKE||f.start[j]==f.seat.unwrap()[j]);let d=signed(p.angle-last);assert!(d.abs()<20.,"{sat} {j} {t} {d}");way+=d.abs();last=p.angle}
            let end=f.pose(i,j,sat+BRAKE+BOUNCE,&DEFAULT);assert!(!end.fast);assert!((0..TITLES[STATIONS[i].title].symbols.len()).any(|n|signed(end.angle-face(i,n as u8)).abs()<0.01),"{sat} {j} {}",end.angle);
            if way>10.{turning+=1}
            for t in (sat+BRAKE+BOUNCE..sat+60_000).step_by(997){assert_eq!(f.pose(i,j,t,&DEFAULT),end)}
        }
        f.receive(i,Action::Spin,sat+5000,&DEFAULT);assert!(f.seat.is_none());assert!(f.pose(i,0,sat+5400,&DEFAULT).fast);
        let mut g=IDLE;g.receive(i,Action::Sit,sat,&DEFAULT);g.receive(i,Action::Rest([[1;5];3],[500,700,900,1100,1300]),sat+5000,&DEFAULT);
        for j in 0..5{assert_eq!(g.pose(i,j,sat+5000+1300+BOUNCE,&DEFAULT).angle,face(i,1))}
        // he stands up and plays the next one
        g.receive(i,Action::Leave,sat+9000,&DEFAULT);assert_eq!(g.station,i);g.receive(i+1,Action::Sit,sat+9500,&DEFAULT);assert_eq!(g.station,i+1);assert!(!g.left);
    }
    assert!(turning>40&&turning<560,"{turning}");
}

/// While he has not played yet, the rows above and below the middle show what the drum has there.
#[test]
fn the_waiting_window_shows_three_flat_rows(){
    for i in [0usize,STATIONS.len()-1]{
        let n=TITLES[STATIONS[i].title].symbols.len();let step=360./n as f32;
        let mut f=IDLE;f.receive(i,Action::Sit,5000,&DEFAULT);let t=5000+BRAKE+BOUNCE+500;
        let mut sel=NO_STATIONS;sel.ids[0]=i;sel.n=1;let mut p=Plan{w:[NO_WANT;MAX],n:0,book:EMPTY_BOOK};p.prepare(sel,&f,t,&DEFAULT);
        for j in 0..STATIONS[i].cols{
            let q=|row|p.get(Place{station:i,col:j,row}).unwrap();
            assert!(q(0).show&&q(1).show&&q(-1).show);
            assert!(signed(q(1).angle-q(0).angle-step).abs()<0.01&&signed(q(0).angle-q(-1).angle-step).abs()<0.01);
        }
    }
}

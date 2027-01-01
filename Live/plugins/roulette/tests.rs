use super::*;
#[test]
fn every_deadline_phase_and_seam(){
    let mut worst=0.0f32;
    for t in 0..3{
        let count=if t==2{37}else{38};
        for k in 0..count{
            let n=motion::ORDER[t][k];
            for phase in 0..3750u64{
                let start=phase+6000;
                let mut b=motion::Ball::new((n+1)%count as u8);
                let before=b.position(t,start,RPM);
                b.spin(t,n,start,9000,RPM,None);
                assert_eq!(before,b.position(t,start,RPM));
                let end=start+9000;
                let hit=b.position(t,end,RPM);
                let c=motion::CENTERS[t];
                let theta=motion::angle(t,end,RPM) as f64-std::f64::consts::TAU*k as f64/count as f64;
                let (s,cos)=theta.sin_cos();
                let r=motion::RADIUS[t] as f64;
                let dx=(hit[0]-c[0]) as f64+r*s;
                let dy=(hit[1]-c[1]) as f64-r*cos;
                assert!(dx.hypot(dy)<0.000124);
                for sample in [end-1,end+1]{
                    let point=b.position(t,sample,RPM);
                    let distance=((point[0]-hit[0]).powi(2)+(point[1]-hit[1]).powi(2)+(point[2]-hit[2]).powi(2)).sqrt();
                    worst=worst.max(distance);
                }
            }
        }
    }
    assert!(worst<0.0007);
    println!("423750 timed launches. Largest displacement in either millisecond flanking settle {:.4} mm",worst*1000.);
}
#[test]
fn strict_events_and_both_zeroes(){
    assert_eq!(parse(br#" {"n":37, "ms":9000,"id":"07","e":"spin"} "#),Some((0,Event::Spin(37,9000,None))));
    assert_eq!(parse(br#"{"id":"T01","e":"spin","n":0,"ms":8500}"#),Some((2,Event::Spin(0,8500,None))));
    for bad in [
        r#"{"e":"open","id":"7"}"#,r#"{"e":"open","id":"07","id":"08"}"#,
        r#"{"id":"T01","e":"spin","n":37,"ms":8000}"#,r#"{"e":"spin","id":"07","ms":0,"n":12}"#,
        r#"{"id":"07","e":"spin","n":1,"ms":4294967296}"#,r#"{"id":"07","e":"history","n":[0,1,]}"#,
        r#"{"id":"T01","e":"history","n":[12,37]}"#,r#"{"id":"08","e":"result","n":38}"#,
        r#"{"id":"07","e":"spin","n":1,"ms":-9}"#,r#"{"id":"07","e":"leave"}null"#,
        r#"{"id":"07","e":"history","n":17}"#,r#"{"id":"07","e":"spin","n":[17],"ms":100}"#
    ]{assert!(parse(bad.as_bytes()).is_none(),"{bad}");}
}
#[test]
fn all_events_with_result_before_and_after_deadline(){
    for t in 0..3{
        let mut s=Table::new(t);
        for n in 0..if t==2{37}else{38}{
            let a=13000*n as u64;
            s.event(Event::Open,a,&DEFAULT);assert_eq!(s.dolly,None);
            s.event(Event::Spin(n,9000,None),a+10,&DEFAULT);
            let history=s.history;
            assert!(!s.event(Event::Result((n+1)%37),a+12,&DEFAULT));
            if n%2==0{assert!(s.event(Event::Result(n),a+13,&DEFAULT));}
            s.tick(a+9009,true,&DEFAULT);
            assert_eq!(s.history,history);assert!(s.dolly.is_none());
            s.tick(a+9010,true,&DEFAULT);
            if n%2==1{
                assert_eq!(s.dolly,None);
                s.event(Event::Result(n),a+9100,&DEFAULT);
            }
            assert_eq!(s.dolly,Some(n));
            let p=poses(&s,&DEFAULT,a+9100);
            assert_eq!(p[2].unwrap().p,motion::DOLLIES[t][n as usize]);
            assert_eq!(p[3].unwrap().key,KEYS[4+n as usize]);
            assert_eq!(p[4].unwrap().key,p[3].unwrap().key);
            assert_eq!(p.iter().filter(|x|x.is_some()).count(),5);
            let h=s.history;assert_eq!(h.front(),Some(n));
            assert!(s.event(Event::Result(n),a+9170,&DEFAULT));
            assert_eq!(h,s.history);
        }
        s.event(Event::Leave,700000,&DEFAULT);assert!(!s.seated);
    }
}
#[test]
fn history_sync_repeat_and_rolloff(){
    let mut s=Table::new(1);
    let (_,e)=parse(br#"{"id":"08","e":"history","n":[17,4,37,11,8,0,17,4,37,11,8,0,17,4,37,11,8,0,17,4,37]}"#).unwrap();
    s.event(e,1,&DEFAULT);assert!(!s.seated);
    assert_eq!(s.history.len,20);assert_eq!(s.history.nums[19],4);
    for ms in [10000,20000]{
        s.event(Event::Spin(17,7000,None),ms,&DEFAULT);
        s.event(Event::Result(17),ms+7000,&DEFAULT);
    }
    assert_eq!(&s.history.nums[..6],&[17,17,17,4,37,11]);
    s.event(Event::Spin(17,7000,None),30000,&DEFAULT);s.event(e,37000,&DEFAULT);
    s.event(Event::Result(17),37000,&DEFAULT);assert_eq!(s.history.nums[1],4);
    s.event(Event::History(History::EMPTY),38000,&DEFAULT);assert_eq!(s.history.len,0);
}
#[test]
fn seat_interrupts_ambient_and_leave_preserves_flight(){
    let mut s=Table::new(0);
    s.tick(1,true,&DEFAULT);s.tick(s.next,true,&DEFAULT);
    let t=s.round.unwrap().due-1200;
    let p=s.ball.position(0,t,RPM);
    s.event(Event::Open,t,&DEFAULT);s.event(Event::Spin(15,8500,None),t,&DEFAULT);
    assert_eq!(s.ball.position(0,t,RPM),p);
    s.event(Event::Leave,t+10,&DEFAULT);
    s.tick(t+8499,true,&DEFAULT);assert!(s.dolly.is_none());
    s.tick(t+8501,true,&DEFAULT);assert_eq!(s.dolly,Some(15));
    s.tick(t+18000,true,&DEFAULT);assert!(s.open&&s.dolly.is_none());
}
#[test]
fn independent_schedules_across_3000_spins(){
    let mut first=[0;3];
    for i in 0..3{
        let mut s=Table::new(i);s.tick(123,true,&DEFAULT);first[i]=s.next;
        let mut seen=0u64;
        for _ in 0..1000{
            let t=s.next;s.tick(t,true,&DEFAULT);
            let r=s.round.unwrap();assert!(r.auto);
            seen|=1<<r.n;
            assert!((40000..=60000).contains(&(s.next-t)));
            s.tick(t+9000,true,&DEFAULT);assert_eq!(s.history.front(),Some(r.n));
            s.tick(t+17000,true,&DEFAULT);assert!(s.dolly.is_none()&&s.open);
        }
        assert_eq!(seen,(1u64<<if i==2{37}else{38})-1);
        s.event(Event::Open,s.next-1,&DEFAULT);
        s.tick(s.next+100000,true,&DEFAULT);assert!(s.round.is_none());
    }
    assert!(first[0]<first[1]&&first[1]<first[2]);
}
#[test]
fn timer_wrap_and_distance(){
    let mut clock=Clock::NEW;let a=clock.update(u32::MAX-90);
    assert_eq!(clock.update(29)-a,120);assert_eq!(clock.update(29)-a,120);
    for i in 0..3{
        let mut p=motion::CENTERS[i];p[0]+=45.;assert!(on_floor(i,p,45.));
        p[0]+=0.01;assert!(!on_floor(i,p,45.));
    }
}
#[test]
fn reload_atomic(){
    let mut c=DEFAULT;parse_config(CONFIG_BYTES,&mut c).unwrap();assert_eq!(c,DEFAULT);
    for (a,b) in [("roll_ms 9000","roll_ms 1"),("wheel_07 0","wheel_07 nan"),
       ("show_ms 8000","show_ms 8000\nsign 0"),("ambient 1",""),("40000","39000")]{
        let text=std::str::from_utf8(CONFIG_BYTES).unwrap().replace(a,b);
        assert!(parse_config(text.as_bytes(),&mut c).is_err());assert_eq!(c,DEFAULT);
    }
}

/// The dealer takes the ball out of its pocket, holds it, and spins it from the rim: it starts at his fingers, keeps the way they
/// went, never jumps, and still rests in time on the number that was settled before.
#[test]
fn he_spins_it_by_hand(){
    assert_eq!(parse(br#"{"id":"07","e":"take"}"#),Some((0,Event::Take)));
    assert_eq!(parse(br#"{"id":"08","e":"spin","n":37,"ms":8600,"from":4321}"#),Some((1,Event::Spin(37,8600,Some(4321)))));
    for bad in [r#"{"id":"07","e":"spin","n":1,"ms":10,"from":6284}"#,r#"{"id":"07","e":"take","from":1}"#,r#"{"id":"07","e":"result","n":1,"from":1}"#]{assert!(parse(bad.as_bytes()).is_none(),"{bad}")}
    let mut most=0f32;
    for t in 0..3{let count=if t==2{37}else{38};for k in 0..count as u64*7{
        let n=motion::ORDER[t][(k%count as u64) as usize];let mut s=Table::new(t);let a=20_000+k*977;
        s.event(Event::Open,a,&DEFAULT);assert!(poses(&s,&DEFAULT,a)[1].unwrap().visible);
        assert!(s.event(Event::Take,a+5,&DEFAULT));assert!(!poses(&s,&DEFAULT,a+6)[1].unwrap().visible);
        s.event(Event::Open,a+50,&DEFAULT);assert!(s.held,"a new round of bets does not put it back");
        let from=(k*811%6283) as u32;let at=a+3000;assert!(s.event(Event::Spin(n,8640,Some(from)),at,&DEFAULT));assert!(!s.event(Event::Take,at+100,&DEFAULT));
        let ball=|ms:u64|{let p=s.ball.position(t,at+ms,RPM);let c=motion::CENTERS[t];[(p[0]-c[0]) as f64,(p[1]-c[1]) as f64,p[2] as f64]};
        let p=ball(0);let w=(-p[0]).atan2(p[1]).rem_euclid(std::f64::consts::TAU);let d=(w-from as f64/1000.+3.*std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)-std::f64::consts::PI;
        assert!(d.abs()<0.0006,"{t} {k} {d}");assert!((p[0].hypot(p[1])-motion::TRACK[t] as f64).abs()<4e-4);
        // clockwise from the first moment, and no step longer than the ball is fast
        let mut last=p;let mut speed=0f64;
        for ms in 1..=8640u64{let q=ball(ms);let turn=last[0]*q[1]-last[1]*q[0];if ms<4000{assert!(turn<0.,"{t} {k} {ms}")}
            let d=((q[0]-last[0]).powi(2)+(q[1]-last[1]).powi(2)+(q[2]-last[2]).powi(2)).sqrt();if ms>1{most=most.max((d-speed).abs() as f32)}speed=d;assert!(d<0.0078,"{t} {k} {ms} {d}");last=q}
        s.tick(at+8640,true,&DEFAULT);s.event(Event::Result(n),at+8640,&DEFAULT);assert_eq!(s.history.front(),Some(n));
        assert!(!poses(&s,&DEFAULT,at+8700)[2].unwrap().visible,"the marker is in his hand");
        s.event(Event::Take,at+9000,&DEFAULT);s.event(Event::Leave,at+9100,&DEFAULT);assert!(!s.held&&poses(&s,&DEFAULT,at+9100)[1].unwrap().visible);
    }}
    println!("ball from the hand: largest change of its step from one ms to the next {:.3} mm",most*1000.);assert!(most<0.0012);
}

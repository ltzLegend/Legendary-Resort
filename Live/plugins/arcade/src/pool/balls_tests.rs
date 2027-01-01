use crate::balls::*;
pub fn eight()->Table{Table::new(crate::place::MEASURE)}
fn power(b:&Balls,r:f64)->f64{b.b.iter().filter(|b|b.on==On::Table).map(|b|0.5*dot(b.v,b.v)+0.2*r*r*(b.w[0]*b.w[0]+b.w[1]*b.w[1]+b.w[2]*b.w[2])).sum()}
fn run(t:&Table,b:&mut Balls,most:f64)->(f64,Vec<(f64,Event)>){let mut s=0.0;let mut e=vec![];while !b.still()&&s<most{let q=s;b.step(t,|x|e.push((q,x)));s+=STEP}(s,e)}
fn clear(t:&Table,b:&Balls){for i in 0..COUNT{if b.b[i].on!=On::Table{continue}for j in i+1..COUNT{if b.b[j].on==On::Table{let d=len(sub(b.b[i].p,b.b[j].p));assert!(d>2.0*t.m.ball-2e-5,"{i} {j} {d}")}}}}
#[test]fn a_ball_rolls_true_and_comes_to_rest(){
    let t=eight();
    for v in [0.4,1.0,2.0]{let mut b=Balls{b:[Ball::off();COUNT]};b.b[0]=Ball::at([-1.0,0.0]);b.strike([1.0,0.0],v,0.0,0.0,t.m.ball);
        let mut top=0.0f64;let mut s=0.0;let mut way=0.0;let mut last=b.b[0].p;while !b.still(){let e0=power(&b,t.m.ball);b.step(&t,|_|{});assert!(power(&b,t.m.ball)<=e0*(1.0+1e-9));way+=len(sub(b.b[0].p,last));last=b.b[0].p;top=top.max(b.b[0].p[1].abs());s+=STEP;assert!(s<30.0)}
        println!("speed {v}: rolls {way:.2} m in {s:.1} s");assert!(top<1e-6);assert!(way>v*v*1.2)}
}
#[test]fn a_full_hit_stops_the_cue_ball_and_top_and_draw_do_what_they_should(){
    let t=eight();
    for (high,want) in [(0.0,0),(0.45,1),(-0.45,-1)]{let mut b=Balls{b:[Ball::off();COUNT]};b.b[0]=Ball::at([-0.35,0.0]);b.b[1]=Ball::at([-0.10,0.0]);b.strike([1.0,0.0],2.2,0.0,high,t.m.ball);
        let mut hit=None;let mut s=0.0;while s<1.1{b.step(&t,|e|if let Event::Meet{..}=e{hit.get_or_insert(-0.10-2.0*t.m.ball);});s+=STEP}
        let d=b.b[0].p[0]-hit.unwrap();println!("tip {high}: cue ball {d:+.3} m from the meeting, object ball at {:.2}",b.b[1].p[0]);
        match want{0=>assert!(d.abs()<0.10),1=>assert!(d>0.12),_=>assert!(d< -0.12)}}
}
#[test]fn cut_shots_leave_at_a_right_angle_when_the_ball_slides(){
    let t=eight();let mut b=Balls{b:[Ball::off();COUNT]};let r=t.m.ball;b.b[0]=Ball::at([-0.3,0.0]);b.b[1]=Ball::at([-0.1,r]);b.strike([1.0,0.0],3.0,0.0,-0.10,r);
    let mut hit=false;for _ in 0..200{b.step(&t,|e|if let Event::Meet{..}=e{hit=true});if hit{break}}assert!(hit);let a=dot(unit(b.b[0].v),unit(b.b[1].v)).acos().to_degrees();println!("angle between the ways {a:.1}");assert!((84.0..94.0).contains(&a));
}
#[test]fn a_cushion_gives_the_ball_back_at_about_its_own_angle(){
    let t=eight();
    for deg in [20.0f64,45.0,60.0]{let mut b=Balls{b:[Ball::off();COUNT]};let a=deg.to_radians();b.b[0]=Ball::at([-1.1,0.10]);b.strike([a.sin(),a.cos()],1.8,0.0,0.4,t.m.ball);let mut n=0;let mut s=0.0;
        while s<3.0&&n<1{b.step(&t,|e|if let Event::Band{..}=e{n+=1});s+=STEP}for _ in 0..160{b.step(&t,|e|if let Event::Band{..}=e{n+=1})}let v=b.b[0].v;let out=(v[0]/-v[1]).atan().to_degrees();println!("in {deg} out {out:.1}, speed {:.2}",len(v));assert!(v[1]<0.0&&(out-deg).abs()<13.0)}
    // running english opens it, check side closes it
    let go=|side:f64|{let mut b=Balls{b:[Ball::off();COUNT]};b.b[0]=Ball::at([-0.3,0.2]);b.strike([0.0,1.0],1.6,side,0.2,t.m.ball);for _ in 0..330{b.step(&t,|_|{})}b.b[0].v};
    let (l,m,r)=(go(-0.4),go(0.0),go(0.4));println!("straight at the cushion: left {:+.2} none {:+.2} right {:+.2}",l[0],m[0],r[0]);assert!(m[0].abs()<1e-6&&l[0]< -0.05&&r[0]>0.05);
}
#[test]fn a_break_spreads_them_and_everything_stays_on_the_table(){
    let t=eight();let (mut down,mut long,mut bands)=(0,0f64,0);let n=300;let mut hist=[0;8];let mut wet=0;
    for seed in 0..n{let mut c=Chance(seed);let mut b=rack(&t,&mut c);clear(&t,&b);b.b[0].p[1]=c.bell()*0.05;let aim=unit(sub(b.b[1].p,b.b[0].p));b.strike(aim,9.6,0.0,0.05,t.m.ball);
        let mut last=power(&b,t.m.ball);let mut s=0.0;let mut k=0;let mut fell=vec![];
        while !b.still(){let mut gone=false;b.step(&t,|e|match e{Event::Band{..}=>k+=1,Event::Fell{ball,..}=>{gone=true;fell.push(ball)}_=>{}});let p=power(&b,t.m.ball);assert!(p<=last*(1.0+1e-6)||gone,"energy {last} {p}");last=p;s+=STEP;assert!(s<40.0);for q in b.b.iter(){if q.on==On::Table{assert!(q.p[0].abs()<t.m.half_long+0.08&&q.p[1].abs()<t.m.half_wide+0.08,"{:?}",q)}}}
        clear(&t,&b);for q in b.b.iter(){if q.on==On::Table{assert!(q.p[0].abs()<t.m.half_long+0.05&&q.p[1].abs()<t.m.half_wide+0.05,"{:?}",q)}}
        if fell.contains(&0){wet+=1}let f=fell.iter().filter(|&&b|b!=0).count();down+=f;hist[f.min(7)]+=1;long=long.max(s);bands+=k;}
    println!("{n} breaks: balls down on average {:.2}, histogram {hist:?}, cue ball lost {wet}, longest {long:.1} s, cushions {:.1}",down as f64/n as f64,bands as f64/n as f64);
    assert!(down as f64/n as f64>0.4&&(down as f64/n as f64)<2.5);
}
#[test]fn straight_shots_into_every_pocket_fall_and_bad_ones_do_not(){
    let t=eight();
    for h in 0..6{let hole=t.holes[h];let from=mul(hole.mouth,0.45);let d=unit(sub(hole.mouth,from));
        for v in [0.7,1.5,3.0]{let mut b=Balls{b:[Ball::off();COUNT]};b.b[0]=Ball::at(from);b.strike(d,v,0.0,0.2,t.m.ball);let (_,e)=run(&t,&mut b,20.0);assert!(e.iter().any(|(_,e)|matches!(e,Event::Fell{ball:0,hole,..} if *hole as usize==h)),"pocket {h} speed {v} {:?}",b.b[0])}
        // how wide the way in is, in degrees either side
        let mut w=[0.0f64;2];for (k,s) in [-1.0,1.0].iter().enumerate(){let mut a=0.0;loop{let g=(a*s as &f64).to_radians();let q=[d[0]*g.cos()-d[1]*g.sin(),d[0]*g.sin()+d[1]*g.cos()];let mut b=Balls{b:[Ball::off();COUNT]};b.b[0]=Ball::at(from);b.strike(q,1.2,0.0,0.2,t.m.ball);let mut s=0.0;let mut got=false;while s<1.6{b.step(&t,|e|if let Event::Fell{hole,..}=e{got=hole as usize==h});s+=STEP}if !got||a>20.0{break}a+=0.25}w[k]=a}
        println!("pocket {h}: from {:.2} m the way in is {:.2} and {:.2} degrees wide",len(sub(hole.mouth,from)),w[0],w[1]);assert!(w[0]>1.0&&w[0]<9.0)}
}
#[test]fn the_same_shot_is_the_same_twice(){let t=eight();let go=||{let mut c=Chance(5);let mut b=rack(&t,&mut c);b.strike([1.0,0.004],7.0,0.1,0.1,t.m.ball);run(&t,&mut b,40.0);b.b.map(|b|b.p)};assert_eq!(go(),go())}
#[test]fn how_long_a_shot_takes_to_work_out(){let t=eight();let s=std::time::Instant::now();let mut n=0;for seed in 0..20{let mut c=Chance(seed);let mut b=rack(&t,&mut c);b.strike([1.0,0.0],8.0,0.0,0.0,t.m.ball);while !b.still(){b.step(&t,|_|{});n+=1}}println!("{:.2} us a step on average, a break {:.1} ms",s.elapsed().as_secs_f64()*1e6/n as f64,s.elapsed().as_secs_f64()*50.0)}

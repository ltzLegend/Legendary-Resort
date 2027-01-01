// Deterministic random public-result fixtures. Never runs the live floor.
fn next(s:&mut u32)->u32{*s=s.wrapping_mul(1664525).wrapping_add(1013904223);*s}
fn hand(id:&'static str,seed:u32)->(Public,Public){
    let (mut v,p)=fixture(id,seed%65000+1);
    let mut r=seed;
    let mut deck:Vec<u8>=(0..52).map(|k|resort_games::cards::card(1+k%13,k/13)).collect();
    for i in 1..52{let j=next(&mut r)as usize%(i+1);deck.swap(i,j)}
    match id{
        "04"=>{},
        "13"|"14"|"15"|"F1"=>{
            v.face=Face::Hands(vec![CardRow::new("Board",&deck[..5]),CardRow::new("Your hand",&deck[5..7])]);
            for (i,seat) in v.pot.as_mut().unwrap().others.iter_mut().enumerate(){
                seat.as_mut().unwrap().face=[deck[7+2*i],deck[8+2*i]]
            }
        }
        "16"=>{
            use resort_games::{uth::*,core_lib::ChipBank,table::TableGame,wager::BetSlip};
            let mut g=Uth::new(seed as u64);let mut slip=BetSlip::default();
            slip.add(&SPOTS[0],20,LIMITS).unwrap();
            slip.add(&SPOTS[1],10,LIMITS).unwrap();
            let mut bank=ChipBank::new(1000);
            g.start(&slip);
            let path:&[u8]=match seed%5{0=>&[BET4],1=>&[BET3],2=>&[CHECK,BET2],3=>&[CHECK,CHECK,BET1],_=>&[CHECK,CHECK,FOLD]};
            for &id in path{g.act(&mut bank,id).unwrap();}
            let (player,dealer)=(g.hand(&g.player),g.hand(&g.dealer));
            let mut gross=[0u32;4];
            if let Some(o)=trips_odds(player){gross[2]=g.trips+o.winnings(g.trips)}
            if !g.folded{
                gross[0]=if !g.qualifies()||player==dealer{g.ante}else if player>dealer{2*g.ante}else{0};
                if player>=dealer{gross[1]=g.ante;gross[3]=g.play}
                if player>dealer{
                    gross[1]+=blind_odds(player).map_or(0,|o|o.winnings(g.ante));
                    gross[3]+=g.play;
                }
            }
            assert_eq!(gross.iter().sum::<u32>(),g.returned());
            v.face=Face::Hands(vec![CardRow::new("Dealer",if g.folded{&[0,0]}else{&g.dealer}),CardRow::new("Board",&g.board),CardRow::new("Your hand",&g.player)]);
            v.placed=vec![g.ante,g.ante,g.trips,g.play,if g.folded{7}else{4}];
            v.placed.extend(gross)
        }
        _=>{
            use resort_games::baccarat::*;
            let mut p=vec![deck[0],deck[2]];let mut b=vec![deck[1],deck[3]];
            let (a,c)=(total(&p),total(&b));
            if a<8&&c<8{
                if a<=5{p.push(deck[4])}
                if banker_draws(c,p.get(2).copied().map(points)){b.push(deck[2+p.len()])}
            }
            v.face=Face::Hands(vec![CardRow::new("Player",&p),CardRow::new("Banker",&b)]);
        }
    }
    (v,p)
}
fn stack_heights(f:&Frame,top:f32)->Vec<(P3,f32)>{
    let mut out=vec![];
    for obj in &f.pieces{
        let Piece::Stack(mut n)=obj.piece else{continue};
        let mut count=0;
        for val in [5000,1000,500,100,25,5,1]{count+=n/val;n%=val}
        out.push((add3(obj.at,[0.,0.,top]),count as f32*0.0033));
    }
    out
}
fn surface(id:&str)->Vec<f32>{
    let id=match id{"02"|"03"=>"01","14"|"15"=>"13","T06"=>"T03",x=>x};
    let Ok(path)=std::env::var("MOVES51_FRAMES")else{return vec![]};
    let b=std::fs::read(std::path::Path::new(&path).join(format!("{id}.surf"))).unwrap();
    assert_eq!(b.len(),4*480*480);
    b.chunks_exact(4).map(|x|f32::from_le_bytes(x.try_into().unwrap())).collect()
}
fn above(p:P3,h:&[f32],top:f32)->f32{
    let index=|u:f32|((u+1.2)*200.).round().clamp(0.,479.)as usize;
    let z=if h.is_empty(){top}else{top.max(h[480*index(p[0])+index(p[1])])};
    p[2]-z
}
#[test]
fn random_rounds(){
    let mut r=5101703;
    let mut actors=0u64;
    let mut held=0;
    let mut total=0;
    let mut failure=false;
    let mut nprop=0u64;
    for id in ["01","02","03","T03","T06","04","13","14","15","16"]{
        let obstacle=surface(id);
        let cloth=Cloth::of(id).unwrap();let top=cloth.top();
        let mut speed=0f32;let mut tip_speed=0f32;let mut command=0f32;let mut bend=0f32;
        let mut error=0f32;let mut rest=0f32;
        let mut elbow=180f32;let mut table=(20f32,0,0.,0);let mut chips=(20f32,0,0.,0);
        let mut gap=1f32;let mut stick=1f32;
        let count=if id=="04"{12}else{6};
        for chair in 1..=count{
            let (v,prior)=hand(id,next(&mut r));
            let s=plan(&v,Some(&prior),chair).unwrap();
            assert!(s.cues.iter().any(|(_,label)|*label=="No more bets"));
            assert!(s.cues.iter().any(|(_,label)|*label=="Bets open"));
            assert!(s.cues.iter().any(|(_,label)|*label=="Rest"));
            let mut paid=false;
            for &(_,label) in &s.cues{
                if label=="Count from tray"{paid=true}
                if label=="Collect loss"{assert!(!paid)}
            }
            let mut rigs=[Rig::new(),Rig::new()];
            let mut prev:[Option<(Shape,Actor)>;2]=[None,None];
            let mut stop=[[[0.;3];2];2];
            let dur=s.duration_ms;
            total+=1;
            for tick in -80..=((dur/16.).ceil()as i32){
                let t=tick as f32*16.;let mut f=s.sample(t);
                let stacks=stack_heights(&f,top);
                for (j,a) in [Some(f.dealer),f.stickman].into_iter().enumerate(){
                    let Some(a)=a else{continue};
                    let (turn,shape)=rigs[j].step(&a.stance,top,0.016);
                    if j==0{f.bind(&shape,top)}
                    if tick>=0{
                        actors+=1;
                        let rot=about(2,a.turn);
                        for k in 0..2{
                            let [_,u,e,w]=shape.arms[k];
                            let ang=dot3(norm3(sub3(e,u)),norm3(sub3(w,e))).clamp(-1.,1.).acos().to_degrees();
                            elbow=elbow.min(ang);
                            let (x,y,_)=turn.bent[k];bend=bend.max(x.hypot(y));
                            let want=a.stance.hands[k];
                            let tip=Doll::tip(&shape,k,want.hold.tip);
                            if let Some((old,state))=&prev[j]{
                                speed=speed.max(len3(sub3(w,old.arms[k][3]))/0.016);
                                command=command.max(len3(sub3(want.at,state.stance.hands[k].at))/0.016);
                                let was=Doll::tip(old,k,state.stance.hands[k].hold.tip);
                                tip_speed=tip_speed.max(len3(sub3(tip,was))/0.016)
                            }
                            if t<dur-400.{stop[j][k]=tip}else{rest=rest.max(len3(sub3(stop[j][k],tip)))}
                            if let Some(g)=a.stance.held.filter(|g|g.arm==k&&g.firm>=0.999999){
                                let off=s.grips.iter().find(|m|m.key==g.key&&m.arm==k).unwrap().offset;
                                let o=f.pieces.iter().find(|p|p.key==g.key).unwrap();
                                error=error.max(len3(sub3(add3(o.at,[0.,0.,top]),add3(tip,off))));
                                held+=1
                            }
                            let radii=[0.018,0.0105,0.0105,0.0085,0.008];
                            for (i,p) in shape.fingers[k].iter().flatten().chain([&w]).enumerate(){
                                assert!(p.iter().all(|x|x.is_finite()));
                                let q=add3(a.origin,carry(&rot,*p));
                                let radius=if i==25{0.026}else{radii[i%5]};
                                let g=above(q,&obstacle,top)-radius;
                                if g<table.0{table=(g,chair,t,i)}
                                for &(l,h) in &stacks{
                                    let dz=(l[2]-q[2]).max(q[2]-l[2]-h).max(0.);
                                    let dr=((q[0]-l[0]).hypot(q[1]-l[1])-0.0195).max(0.);
                                    let g=dr.hypot(dz)-radius;
                                    if g<chips.0{chips=(g,chair,t,i)}
                                }
                                if k==0{
                                    for (ix,p2) in shape.fingers[1].iter().flatten().enumerate(){
                                        gap=gap.min(len3(sub3(*p,*p2))-radius-radii[ix%5])
                                    }
                                }
                            }
                        }
                    }
                    prev[j]=Some((shape,a))
                }
                if tick<0{continue}
                nprop+=f.pieces.len()as u64;
                if let Some(path)=f.stick{
                    for line in path.windows(2){
                        for j in 0..=100{
                            let mut p=blend3(line[0],line[1],j as f32/100.);
                            p[2]+=top;
                            stick=stick.min(above(p,&obstacle,top)-0.008);
                        }
                    }
                }
                for p in &f.pieces{
                    if let Piece::Card(_)=p.piece{
                        assert!(p.at[2]-0.03175*p.rot[1].to_radians().sin().abs()>=0.);
                    }
                }
            }
        }
        println!("{id} n={count} m/s wrist={speed:0.4} pinch={tip_speed:0.4} target={command:0.4} wrist_deg={bend:0.2} elbow_deg={elbow:0.2} still={rest:0.6} pin_error={error:0.7} hand_gap={gap:0.5} obstacle={table:?} stack={chips:?} stick_gap={stick:0.5}");
        failure|=speed>2.2||command>2.2||tip_speed>2.2||rest>=0.001||error>0.000001||gap<=0.||chips.0<0.||table.0<0.||stick<0.||bend>45.||elbow<1.;
    }
    println!("Total rounds {total}, actor samples {actors}, bound pinches {held}, active prop samples {nprop}.");
    assert!(!failure);
}
#[test]
fn board_goes_guest_left_to_right(){
    for id in ["13","14","15","16"] {
        let (v,p)=fixture(id,0);
        let s=plan(&v,Some(&p),2).unwrap();
        let f=s.sample(s.reveal_ms);
        let row:Vec<_>=f.pieces.iter().filter(|p|(0x420..=0x424).contains(&p.key)).collect();
        assert_eq!(row.len(),5);assert!(row.windows(2).all(|w|w[0].at[0]<w[1].at[0]));
        let early=s.sample(3750.);
        assert!(early.pieces.iter().all(|p|!matches!(p.piece,Piece::Card(c) if c!=0)));
    }
}
#[test]
fn quiet_and_unrelated_tables(){
    let (v,_)=fixture("09",0);assert!(plan(&v,None,1).is_none());
    for id in ["01","T03","13","04","16"]{
        let (_,mut v)=fixture(id,10);
        if id!="04"{v.face=Face::Hands(vec![])}
        let s=plan(&v,None,1).unwrap();
        assert!(!s.cues.iter().any(|x|x.1=="No more bets"));
        assert!(!s.sample(30000.).pieces.iter().any(|p|matches!(p.piece,Piece::Card(c) if c!=0)));
    }
}

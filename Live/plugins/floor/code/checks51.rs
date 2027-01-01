use std::io::Write;
include!("random51.rs");
fn fixture(id:&'static str,n:u32)->(Public,Public) {
    let prior=puppet_tests::table(State::Betting,&[],&[],id);
    let mut v=puppet_tests::table(State::Result{until:60000},&[],&[],id);
    let mut prior=prior;
    match id{
        "04"=>{
            prior.face=Face::Dice(None,if n%2==0{Some(6)}else{None});
            prior.placed=vec![0;46];prior.placed[0]=25;prior.placed[12]=10;
            let r=if n==0{Roll::new(4,2)}else{Roll::new((n%6+1)as u8,((n/6)%6+1)as u8)};
            v.face=Face::Dice(Some(r),if let Face::Dice(_,Some(p))=prior.face{
                if [7,p].contains(&r.total()){None}else{Some(p)}
            }else if [4,5,6,8,9,10].contains(&r.total()){Some(r.total())}else{None});
        },
        "16"=>{
            v.face=Face::Hands(vec![CardRow::new("Dealer",&[0x17,0x3a]),
                CardRow::new("Board",&[0x2c,0x23,0x1c,0x14,0x09]),CardRow::new("Your hand",&[0x0c,0x04])]);
            v.placed=if n%2==0{vec![10,10,5,40,4,20,40,45,80]}else{vec![10,10,5,10,5,0,0,0,0]};
        },
        "13"|"14"|"15"|"F1"=>{
            v.face=Face::Hands(vec![CardRow::new("Board",&[0x2c,0x23,0x1c,0x14,0x09]),CardRow::new("Your hand",&[0x0c,0x04])]);
            v.placed=vec![0,0,(n+1)%6,n%6,0];
            v.pot=Some(Pot{stack:100,total:60,live:10,min:10,turn:None,ins:[10;6],out:0,act:255,won:[0;6],tour:None,tale:Tale::default(),
                stacks:[198,412,155,203,87,240],others:std::array::from_fn(|i|Some(Other{face:[[0x17,0x3a],[0x11,0x2a],[0x37,0x2b],[0x35,0x3d],[0x05,0x07]][i],active:false,stake:10}))});
        },
        _=>{
            use resort_games::baccarat::*;
            let mut p=vec![(n%13+1)as u8,0x12];let mut b=vec![0x21,(0x31+n/13%13)as u8];
            let (a,c)=(total(&p),total(&b));
            if a<8&&c<8 {
                if a<=5{p.push(0x17)}
                if banker_draws(c,p.get(2).copied().map(points)){b.push(0x34)}
            }
            v.face=Face::Hands(vec![CardRow::new("Player",&p),CardRow::new("Banker",&b)]);
            v.placed=vec![20,40,5];
        }
    }
    (v,prior)
}
struct Rig {d:Doll,p:Puppet}
impl Rig {
    fn new()->Self{let d=Doll::new();let p=Puppet::new(d.bare(),POST);Rig{d,p}}
    fn step(&mut self,h:&Stance,top:f32,dt:f32)->(Turns,Shape){
        let a=self.p.step(&self.d.read(),h,top,dt);self.d.turns=Some(a.clone());(a,self.d.shape())
    }
}
fn report(out:&mut std::io::BufWriter<std::fs::File>,t:f32,f:&Frame,d:&Shape,second:Option<&Shape>,top:f32){
    writeln!(out,"T {t:0.2} {}",f.cue).unwrap();
    for (actor,rig) in [(Some(f.dealer),Some(d)),(f.stickman,second)]{
        if let (Some(h),Some(s))=(actor,rig){
            write!(out,"A").unwrap();
            for x in s.trunk.iter().chain([&s.head]).chain(s.arms.iter().flatten()).chain(s.fingers.iter().flatten().flatten()){
                let [u,v,z]=add3(h.origin,carry(&about(2,h.turn),*x));
                write!(out," {u:0.5} {v:0.5} {z:0.5}").unwrap();
            }
            writeln!(out).unwrap();
        }
    }
    for piece in &f.pieces {
        let (name,n)=match piece.piece{
            Piece::Card(c)=>("card",c as u32),Piece::Stack(n)=>("stack",n),Piece::Column(v,n)=>("stack",VALUES[v as usize]*n as u32),Piece::Die(n)=>("die",n as u32),
            Piece::Button=>("button",0),Piece::Puck(b)=>("puck",b as u32),Piece::Pack=>("deck",0)
        };
        let [x,y,z]=piece.at;let [a,b,c]=piece.rot;
        writeln!(out,"P {} {name} {n} {x:0.5} {y:0.5} {:0.5} {a:0.3} {b:0.3} {c:0.3}",piece.key,z+top).unwrap();
    }
    if let Some(m)=f.stick{
        write!(out,"S").unwrap();
        for [x,y,z] in m{write!(out," {x:0.5} {y:0.5} {:0.5}",z+top).unwrap()}
        writeln!(out).unwrap()
    }
}
#[test]
fn trials(){
    let dir=std::env::var("MOVES51_FRAMES").ok();
    for (id,chair) in [("01",3),("T03",2),("04",7),("13",3),("16",3)]{
        let (v,prior)=fixture(id,0);
        let s=plan(&v,Some(&prior),chair).unwrap();let cloth=Cloth::of(id).unwrap();let top=cloth.top();
        let mut out=dir.as_ref().map(|path|std::io::BufWriter::new(std::fs::File::create(std::path::Path::new(path).join(format!("{id}.frames"))).unwrap()));
        let mut rigs=[Rig::new(),Rig::new()];let mut last:[Option<Shape>;2]=[None,None];
        let mut n=0;
        let mut maxspeed=(0.,0.,0,0);let mut bend=(0.,0.,0,0);let mut rest=0f32;
        let mut min_hand=10f32; let mut min_cloth=10f32;let mut max_tip=0f32;let mut min_elbow=180f32;
        let mut held=0;
        let dur=s.duration_ms;
        let mut frame=0;
        for tick in -80..=((dur/16.).ceil()as i32) {
            let t=tick as f32*16.;let mut f=s.sample(t);let mut shapes=vec![];
            for (j,actor) in [Some(f.dealer),f.stickman].into_iter().enumerate(){
                let Some(actor)=actor else{continue};
                let (turns,shape)=rigs[j].step(&actor.stance,top,0.016);
                if j==0{f.bind(&shape,top)}
                if tick>=0{
                    for a in 0..2{
                        let [_,u,e,w]=shape.arms[a];
                        let angle=dot3(norm3(sub3(e,u)),norm3(sub3(w,e))).clamp(-1.,1.).acos().to_degrees();
                        min_elbow=min_elbow.min(angle);
                        let (x,y,_)=turns.bent[a];let b=x.abs().max(y.abs());
                        if b>bend.0{bend=(b,t,j,a)}
                        let target=actor.stance.hands[a];
                        let tip=Doll::tip(&shape,a,target.hold.tip);
                        for p in shape.fingers[a].iter().flatten(){min_cloth=min_cloth.min(p[2]-top)}
                        if let Some(old)=&last[j]{
                            let speed=len3(sub3(w,old.arms[a][3]))/0.016;
                            if speed>maxspeed.0{maxspeed=(speed,t,j,a)}
                            if t>dur-450.{rest=rest.max(len3(sub3(tip,Doll::tip(old,a,target.hold.tip))))}
                        }
                        if let Some(grip)=actor.stance.held.filter(|g|g.arm==a&&g.firm>0.99999){
                            let off=s.grips.iter().find(|g|g.key==grip.key&&g.arm==a).unwrap().offset;
                            let c=f.pieces.iter().find(|x|x.key==grip.key).unwrap();
                            max_tip=max_tip.max(len3(sub3(add3(c.at,[0.,0.,top]),add3(tip,off))));held+=1;
                        }
                    }
                    for a in shape.fingers[0].iter().flatten(){for b in shape.fingers[1].iter().flatten(){
                        min_hand=min_hand.min(len3(sub3(*a,*b)))
                    }}
                    n+=1;
                }
                last[j]=Some(shape.clone());shapes.push(shape);
            }
            if tick>=0 {
                if t>=frame as f32*dur/450. && frame<450 {
                    if let Some(log)=out.as_mut(){report(log,t,&f,&shapes[0],shapes.get(1),top)}
                    frame+=1;
                }
                let mut props=vec![];f.props(cloth,&mut props);
                assert!(props.iter().all(|a|a.at.iter().chain(a.turn.iter()).all(|x|x.is_finite())));
            }
        }
        assert_eq!(frame,450);
        println!("{id} duration_ms {dur} poses {n} speed {maxspeed:?} wrist {bend:?} elbow {min_elbow:0.2} hand {min_hand:0.5} cloth {min_cloth:0.5} rest {rest:0.6} pinches {held} error {max_tip:0.7}");
    }
}

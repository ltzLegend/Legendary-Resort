// Two independent rigs. The base dealer faces the stick side. The stick
// dealer's local cloth axes reverse so the same measured skeleton can be used.
const BASE:P3=[-0.735,0.455,0.];
const STICK_BASE:P3=[0.,-0.495,0.];
#[derive(Clone,Copy,Debug)]
struct Throw {start:Option<u8>,end:Option<u8>,roll:Option<Roll>,ready:bool,/** where the shooter stands, cloth metres */from:(f32,f32),/** his place, and which of its throws */shot:(usize,usize),/** what the dice show before the throw */old:(u8,u8)}
/// The standing places round the table, by number.
pub const SHOOTERS:[(u8,f32,f32);10]=[(1,1.160,1.118),(2,1.822,0.779),(3,2.077,0.065),(4,1.896,-0.672),(5,1.290,-1.107),(6,0.520,-1.118),(7,-0.520,-1.118),(8,-1.290,-1.107),(9,-1.896,-0.672),(12,-1.160,1.118)];
// Eight throws for every place at the rail, worked out beforehand with two real dice: weight, spin, felt, the rubber wall. (The
// maker is dice82/gen4.rs.) A throw begins with six knocks (milliseconds, loudness in thousandths), then 80 pictures, 40 a second,
// of two dice: the middle in tenths of a millimetre and the turn (w x y z). The turn is that of a die which ends flat: whatever
// lies on top at the end is put there by turning the die itself first (`die51`).
static THROWS:&[u8;10*8*TOLD*2]=include_bytes!("dice82.bin");
const TOLD:usize=12+80*14;
/// The scene of this table runs 1.25 times as fast as its own clock says; the dice do not. From `AWAY` on they fly.
const AWAY:f32=4250.;const PACE:f32=1.25;
type Turn4=[f32;4];
fn told(place:usize,shot:usize,i:usize)->f32{let o=2*((place%10*8+shot%8)*TOLD+i);i16::from_le_bytes([THROWS[o],THROWS[o+1]]) as f32}
/// Die `die` of this throw, `ms` after it left the hand.
fn flown(place:usize,shot:usize,die:usize,ms:f32)->(P3,Turn4){
    let f=(ms/25.).clamp(0.,79.);let i=f as usize;let k=f-i as f32;let v=|i:usize,n:usize|told(place,shot,12+i.min(79)*14+die*7+n);
    let at=std::array::from_fn(|n|(v(i,n)*(1.-k)+v(i+1,n)*k)/1e4);
    (at,one4(std::array::from_fn(|n|v(i,3+n)*(1.-k)+v(i+1,3+n)*k)))
}
/// When something knocks in this throw, in the scene's time, and how loudly.
pub(super) fn knocks(place:usize,shot:usize)->[(f32,f32);6]{std::array::from_fn(|k|{let (a,b)=(told(place,shot,2*k),told(place,shot,2*k+1));(if b>0.{AWAY+a*PACE}else{-1.},0.16+0.74*b/1000.)})}
fn one4(q:Turn4)->Turn4{let l=q.iter().map(|x|x*x).sum::<f32>().sqrt().max(1e-6);q.map(|x|x/l)}
fn mul4(a:Turn4,b:Turn4)->Turn4{[a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1],a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]]}
fn mix4(a:Turn4,b:Turn4,k:f32)->Turn4{let s=if (0..4).map(|i|a[i]*b[i]).sum::<f32>()<0.{-1.}else{1.};one4(std::array::from_fn(|i|a[i]*(1.-k)+s*b[i]*k))}
/// The turn that puts this face on top.
fn face4(value:u8)->Turn4{let [x,y,_]=die51(value);let (sx,cx)=(x.to_radians()/2.).sin_cos();let (sy,cy)=(y.to_radians()/2.).sin_cos();mul4([cy,0.,sy,0.],[cx,sx,0.,0.])}
/// The same turn as the pieces have it: degrees about X, then Y, then Z.
fn round_xyz(q:Turn4)->P3{let [w,x,y,z]=q;
    let b=(2.*(w*y-x*z)).clamp(-1.,1.).asin();let a=(2.*(w*x+y*z)).atan2(1.-2.*(x*x+y*y));let c=(2.*(w*z+x*y)).atan2(1.-2.*(y*y+z*z));[a.to_degrees(),b.to_degrees(),c.to_degrees()]}
/// What the dice showed last, what they show while the bets are open (two faces each), and how often the bets have been open.
#[cfg(not(test))] mod note{use std::sync::atomic::{AtomicU64,Ordering::*};static N:AtomicU64=AtomicU64::new(0x3434);pub fn get()->u64{N.load(Acquire)}pub fn set(n:u64){N.store(n,Release)}}
#[cfg(test)] mod note{use std::cell::Cell;thread_local!{static N:Cell<u64>=const{Cell::new(0x3434)}}pub fn get()->u64{N.get()}pub fn set(n:u64){N.set(n)}}
fn shooter(chair:u8)->(f32,f32){SHOOTERS.iter().find(|s|s.0==chair).map_or((-0.52,-1.118),|s|(s.1,s.2))}
/// The dice go to the far end: +1 or -1.
fn far_end(from:(f32,f32))->f32{if from.0>0.{-1.}else{1.}}
/// How long the guest's eyes follow the dice, in milliseconds of the scene, and from where he then sees them.
pub const DICE_SEEN:(f64,f64)=(3950.,7350.);
pub fn dice_view(chair:u8)->([f32;3],[f32;3],f32){let s=far_end(shooter(chair));([0.47*s,-0.60,0.80],[0.86*s,0.06,0.],40.)}
fn mark51(n:Option<u8>)->P3{
    let x=match n{Some(4)=>0.9706,Some(5)=>0.8423,Some(6)=>0.714,Some(8)=>0.5857,Some(9)=>0.4574,Some(10)=>0.3291,_=>1.0989};
    [-x,0.478,0.0048]
}
fn die51(value:u8)->P3{
    // the die lies with its 3 up; 1 is in front, 6 behind, 2 on the left, 5 on the right, 4 below
    match value{1=>[-90.,0.,0.],2=>[0.,90.,0.],4=>[180.,0.,0.],5=>[0.,-90.,0.],6=>[90.,0.,0.],_=>UP}
}
fn phase(a:P3,b:P3,start:f32,end:f32,t:f32)->P3{blend3(a,b,tween(start,end,t))}
/// `s`: the end of the table the dice went to. He leans over the felt for them, and across himself when they lie to his left.
/// `to`: where along the rail the shooter stands, his hand goes a third of that way when he sends him the dice.
/// `more`: how far from their usual place the dice came to rest, cloth metres; his arm goes some of the way.
fn stick_hand(t:f32,s:f32,to:f32,more:[f32;2])->[Hand;2]{
    let send=(-to*0.33).clamp(-0.40,0.12)+0.121;
    let reach=tween(4650.,5920.,t)*(1.-tween(7220.,9120.,t));
    let push=tween(2030.,3560.,t)*(1.-tween(3850.,4640.,t));
    [aim(0,[0.264,0.296,0.462+0.047*push],REST),
     aim(1,[-0.121+(if s>0.{-0.258}else{0.205}-0.30*more[0])*reach+send*push,0.359-(0.140+0.3*more[1])*reach-0.152*push,0.533+0.119*push+0.013*reach],PINCH)]
}
impl Throw {
    fn show(self,t:f32,f:&mut Frame){
        let t=if self.ready{t}else{t.min(1900.)};
        f.dealer.origin=BASE;
        let s=far_end(self.from);
        let (place,shot)=self.shot;let down=[flown(place,shot,0,1e6),flown(place,shot,1,1e6)];let land=mul3(add3(down[0].0,down[1].0),0.5);
        let more=[land[0]-0.858*s,land[1]-0.036];let hands=stick_hand(t,s,self.from.0.clamp(-1.12,1.12),more);
        let grip=[-hands[1].at[0],STICK_BASE[1]-hands[1].at[1],hands[1].at[2]];
        let (u,w)=self.from;
        let center=[0.,-0.33,0.0096];let front=[u.clamp(-1.12,1.12),w.clamp(-0.430,0.36),0.0096];
        
        let launch=[u+(front[0]-u)*0.81,w+(front[1]-w)*0.81,0.36];
        let bend=phase(center,front,2260.,3680.,t);
        let mut tip=if t<3850.{bend}
            else if t<6190.{phase(front,land,3850.,6190.,t)}
            else{phase(land,center,7220.,9450.,t)};
        // The hook rises clear of the shooting lane. A steady short grip
        // lets the fixed-length shaft project behind the thumb on short strokes.
        tip[2]+=0.373*tween(3750.,4540.,t)*(1.-tween(5600.,6180.,t));
        tip[1]+=0.021;
        let crook=add3(tip,[0.046,0.019,0.]);
        let shaft=norm3(sub3(grip,crook));
        f.stick=Some([add3(crook,mul3(shaft,1.320)),grip,add3(crook,mul3(shaft,0.064)),crook,
            add3(tip,[0.036,0.004,0.001]),add3(tip,[-0.03,0.,0.]),add3(tip,[-0.048,-0.009,0.001])]);
        f.stickman=Some(Actor{origin:STICK_BASE,turn:180.,stance:Stance{hands,soon:stick_hand(t+220.,s,self.from.0.clamp(-1.12,1.12),more),look:[-tip[0],STICK_BASE[1]-tip[1],tip[2]],held:None,chips:None,stoop:9.,salon:false,also:None,follow:[None;24],wheel:None,stand:None,deep:46.}});
        let z=tween(8300.,9600.,t);
        let flipped=self.start.is_some()!=self.end.is_some();
        let angle=blend(if self.start.is_some(){0.}else{180.},if self.end.is_some(){0.}else{180.},z);
        let mut puck=blend3(mark51(self.start),mark51(self.end),z);
        if flipped||self.start!=self.end{puck[2]+=0.083*4.*z*(1.-z)}
        f.pieces.push(Placed{key:0x401,piece:Piece::Puck(if z<0.5{self.start.is_some()}else{self.end.is_some()}),at:puck,rot:[angle,0.,0.]});
        for i in 0..2usize {
            let die=if i==0{-1.}else{1.};
            let face=self.roll.map_or(1,|r|if i==0{r.a}else{r.b});let old=if i==0{self.old.0}else{self.old.1};
            let beside=[die*0.016,0.,0.];let (first,begun)=flown(place,shot,i,0.);let begun=mul4(begun,face4(face));
            let (dice,turn)=if t<3680.{(add3(bend,beside),face4(old))}
            else if t<AWAY{let k=tween(3680.,AWAY,t);(add3(blend3(add3(front,beside),first,k),[0.,0.,0.02*(k*std::f32::consts::PI*3.).sin().abs()*(1.-k)]),mix4(face4(old),begun,k))}
            else if t<7220.||!self.ready{let (at,q)=flown(place,shot,i,(t-AWAY)/PACE);(at,mul4(q,face4(face)))}
            else{
                // the stick has them: side by side in front of it, squared up on the way
                let k=tween(7220.,8300.,t);let (at,q)=down[i];let yaw=(2.*(q[0]*q[3]+q[1]*q[2])).atan2(1.-2.*(q[2]*q[2]+q[3]*q[3]));
                let to=(yaw/std::f32::consts::FRAC_PI_2).round()*std::f32::consts::FRAC_PI_2;let (hs,hc)=(to/2.).sin_cos();
                (add3(phase(land,center,7220.,9450.,t),blend3(sub3(at,land),beside,k)),mul4(mix4(q,[hc,0.,0.,hs],k),face4(face)))
            };
            f.pieces.push(Placed{key:0x410+i as u32,piece:Piece::Die(if t<6180.{0}else{face}),at:dice,rot:round_xyz(turn)});
        }
    }
}
impl Script{
    fn craps(&mut self,v:&Public,prior:Option<&Public>,chair:u8){
        let Face::Dice(roll,point)=&v.face else{return};
        let start=if let Some(Public{face:Face::Dice(_,p),..})=prior{*p}else{*point};
        // open bets: the dice lie in the middle and still show the last throw. The throw itself is chosen by then, so that it stays the
        // same one when the result is told while they fly.
        let n=note::get();if betting(v){note::set((n&0xFF|(n&0xFF)<<8|(n>>16).wrapping_add(1)<<16)&0xFFFF_FFFF)}else if let Some(r)=roll{note::set(n&!0xFF|(r.a as u64)<<4|r.b as u64)}
        let n=note::get();let old=((n>>12&15).clamp(1,6) as u8,(n>>8&15).clamp(1,6) as u8);
        let place=SHOOTERS.iter().position(|s|s.0==chair).unwrap_or(6);let shot=(n>>16) as usize*5;
        self.throw=Some(Throw{start,end:*point,roll:*roll,ready:!betting(v),from:shooter(chair),shot:(place,shot%8),old});
        for a in 0..2{for (_,h) in &mut self.hands[a]{h.at[2]+=0.329;}}
        let slip=prior.unwrap_or(v);
        for (i,&bet) in slip.placed.iter().take(DICE_SPOTS.len()).enumerate(){
            if bet>0{let (x,y,_)=DICE_SPOTS[i];self.obj(0x6000+0x100*i as u32,Piece::Stack(bet),0.,[x,y,0.],UP);}
        }
        if betting(v){return}
        self.cue(2210.,"Dice out");self.cue(4220.,"Throw");self.reveal_ms=6180.;
        let Some(roll)=roll else{return};
        if !result(v){return}
        self.cue(6180.,"Call dice"); self.cue(7220.,"Retrieve");
        let mark=mark51(*point);
        self.key(1,7380.,[-0.29,0.155,0.413],OPEN);
        self.key(1,8220.,[-0.261,0.087,0.315],PINCH);
        self.key(1,9110.,[(mark[0]-BASE[0]).clamp(-0.293,-0.078),0.091,0.315],PINCH);
        self.key(1,9990.,[-0.31,0.238,0.431],REST);
        let n=roll.total();let mut pay=vec![];
        let _=n;
        if prior.is_some(){
            // the five biggest by hand, whatever else there is goes with the end of the scene
            let mut all=craps_money(&slip.placed,start,roll.a,roll.b);all.retain(|m|m.1!=m.2);
            all.sort_by_key(|m|std::cmp::Reverse(m.1.max(m.2)));all.truncate(5);
            for (i,bet,ret) in all{pay.push((0x6000+0x100*i as u32,bet,ret))}
        }
        let end=self.settle(10300.,&pay,true);
        self.cue(end,"Hands clear");
        for a in 0..2{
            self.key(a,end+590.,add3(park(a),[0.,-0.044,0.371]),FLAT);
            self.key(a,end+1090.,add3(park(a),[0.,0.,0.329]),REST)
        }
        self.cue(end+1090.,"Rest");
        self.duration_ms=end+2040.;
    }
}

/// What every bet on the layout comes to with this roll: its place, the bet, and what the dealer hands out with it (the bet
/// alone when nobody won). Bets that go on riding are not named. The money itself is the session's; this is for his hands.
fn craps_money(b:&[u32],start:Option<u8>,x:u8,y:u8)->Vec<(usize,u32,u32)>{
    use resort_games::{craps::{true_odds,lay_odds,place_odds,NUMBERS,HARDWAYS},wager::Odds};
    enum Fate{Stay,Lost,Back,Won(Odds)}use Fate::*;
    let t=x+y;let to=|n:u32|Won(Odds{num:n,den:1});let one=|hit:bool,n:u32|if hit{to(n)}else{Lost};
    let mut out=vec![];
    for (i,&bet) in b.iter().enumerate().filter(|(_,b)|**b>0){
        let n=match i{6..=11=>NUMBERS[i-6],22..=27=>NUMBERS[i-22],28..=33=>NUMBERS[i-28],34..=39=>NUMBERS[i-34],40..=45=>NUMBERS[i-40],13..=16=>HARDWAYS[i-13],_=>0};
        let fate=match i{
            0=>match start{None=>match t{7|11=>to(1),2|3|12=>Lost,_=>Stay},Some(p) if p==t=>to(1),Some(_) if t==7=>Lost,_=>Stay},
            1=>match start{None=>match t{7|11=>Lost,2|3=>to(1),12=>Back,_=>Stay},Some(p) if p==t=>Lost,Some(_) if t==7=>to(1),_=>Stay},
            2=>match t{7|11=>to(1),2|3|12=>Lost,_=>Stay},
            3=>match t{7|11=>Lost,2|3=>to(1),12=>Back,_=>Stay},
            4=>match start{Some(p) if p==t=>Won(true_odds(p)),Some(_) if t==7=>Lost,_=>Stay},
            5=>match start{Some(p) if p==t=>Lost,Some(p) if t==7=>Won(lay_odds(p)),_=>Stay},
            6..=11=>if start.is_none(){Stay}else if t==n{Won(place_odds(n))}else if t==7{Lost}else{Stay},
            12=>match t{2=>to(2),12=>to(3),3|4|9|10|11=>to(1),_=>Lost},
            13..=16=>if t==n&&x==y{to(if n==6||n==8{9}else{7})}else if t==7||t==n{Lost}else{Stay},
            17=>one(t==7,4),18=>one(matches!(t,2|3|12),7),19=>one(t==11,15),20=>one(t==2,30),21=>one(t==12,30),
            22..=27=>if t==n{if start.is_none(){Back}else{Won(true_odds(n))}}else if t==7{if start.is_none(){Back}else{Lost}}else{Stay},
            28..=33=>if t==n{Lost}else if t==7{Won(lay_odds(n))}else{Stay},
            34..=39=>if t==n{to(1)}else if t==7{Lost}else{Stay},
            40..=45=>if t==n{Lost}else if t==7{to(1)}else{Stay},
            _=>Stay
        };
        match fate{Stay=>{},Lost=>out.push((i,bet,0)),Back=>out.push((i,bet,bet)),Won(o)=>out.push((i,bet,bet+o.winnings(bet)))}
    }
    out
}
/// The same against the real rules, bet by bet.
#[cfg(test)]#[test]fn the_dealer_pays_what_the_rules_pay(){
    use resort_games::{craps::*,table::TableGame,dice::Roll};
    let mut n=0;
    for point in [None,Some(4u8),Some(5),Some(6),Some(8),Some(9),Some(10)]{for x in 1..=6u8{for y in 1..=6u8{for i in 0..46usize{
        let mut g=Craps::new(5);g.point=point;let bet=60u32;let b=&mut g.bets;
        match i{0=>b.pass=bet,1=>b.dont=bet,2=>b.come=bet,3=>b.dont_come=bet,4=>b.pass_odds=bet,5=>b.lay=bet,6..=11=>b.place[i-6]=bet,12=>b.field=bet,13..=16=>b.hard[i-13]=bet,
            17=>b.any_seven=bet,18=>b.any_craps=bet,19=>b.yo=bet,20=>b.aces=bet,21=>b.twelve=bet,22..=27=>b.come_odds[i-22]=bet,28..=33=>b.dc_lay[i-28]=bet,34..=39=>b.come_on[i-34]=bet,_=>b.dc_on[i-40]=bet}
        let back=g.apply(Roll{a:x,b:y});let left=g.bets.total();
        let mut v=vec![0;46];v[i]=bet;let m=craps_money(&v,point,x,y);
        if point.is_none()&&(i==4||i==5){continue}
        let said=m.first().map_or(0,|m|m.2);
        if left==bet{assert!(m.is_empty()||said-bet==back,"{i} {point:?} {x}{y}: stays up, {said} {back}")}
        else{assert_eq!((m.len(),said),(1,back),"{i} {point:?} {x}{y}: left {left}")}
        n+=1
    }}}}
    assert!(n>10000);let _=Craps::new(1).staked();
}

#[cfg(test)]#[test]fn the_number_he_rolled_lies_on_top(){
    for (n,face) in [(1u8,[0.,-1.,0.]),(2,[-1.,0.,0.]),(3,[0.,0.,1.]),(4,[0.,0.,-1.]),(5,[1.,0.,0.]),(6,[0.,1.,0.])]{
        let [x,y,z]=die51(n);let ax=both(&about(2,z),&both(&about(1,y),&about(0,x)));let up=carry(&ax,face);
        assert!(up[2]>0.999,"{n}: {up:?}");
    }
}

// Include once at the end of display.rs. Public motion only. No session writes.
pub mod moves51 {
use super::*;
include!("moves_craps.rs");
include!("moves_holdem.rs");
include!("moves_uth.rs");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise{Slide,Lay,Turn,Gather,Square,Rack,Stack,Cut,Stick,Dice}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece { Card(u8), Stack(u32), /** equal chips: which value, how many */ Column(u8,u8), Die(u8), Puck(bool), Button, Pack }
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub key:u32, pub piece:Piece, pub at:P3,
    /// Local degrees around X, Y then Z. A hidden card carries byte zero.
    pub rot:P3,
}
#[derive(Clone, Copy, Debug)]
pub struct Actor {pub origin:P3,pub turn:f32,pub stance:Stance}
#[derive(Clone, Debug)]
pub struct Frame {
    pub dealer: Actor, pub stickman:Option<Actor>, pub stick:Option<[P3;7]>,
    pub pieces:Vec<Placed>,pub cue:&'static str, pub commission:u32
}
impl Frame {
    /// Bind the pinch to the virtual measured rig after the host solves it.
    /// Always call on a fresh sample. The wrist solver can lift a hand.
    pub fn bind(&mut self,shape:&Shape,top:f32){
        let s=&self.dealer.stance;
        if let Some(h)=s.held {
            if let Some(card)=self.pieces.iter_mut().find(|x|x.key==h.key) {
                let tip=Doll::tip(shape,h.arm,s.hands[h.arm].hold.tip);
                let by=sub3(tip,add3(s.hands[h.arm].at,[0.,0.,top]));
                card.at=add3(card.at,mul3(by,h.firm));
            }
        }
    }
    /// Append the pieces supported by the current host. The host draws the
    /// curved stick, deck packet and ON/OFF puck using the exposed poses.
    pub fn props(&self,cloth:Cloth,out:&mut Vec<Prop>){
        for p in &self.pieces {
            let at=p.at;
            let kind=match p.piece {
                Piece::Card(c)=>Thing::Card(face(c)),Piece::Die(_)=>Thing::Die,
                Piece::Button=>Thing::Dealer,
                Piece::Stack(amount)=>{pile(out,cloth,p.key,(at[0],at[1],at[2]),(1.,0.),amount);continue},
                Piece::Column(v,n)=>{column(out,cloth,p.key,(at[0],at[1],at[2]),v,n);continue},
                Piece::Pack|Piece::Puck(_)=>continue
            };
            let [x,y,z]=p.rot;
            let ax=both(&about(2,z),&both(&about(1,y),&about(0,x)));
            out.push(cloth.prop(p.key,kind,at,&ax));
        }
    }
}
#[derive(Clone, Copy)]
struct Key {ms:f32,p:P3,rot:P3}
struct Item {id:u32,piece:Piece,keys:Vec<Key>,show:f32,end:f32}
struct Grip {t:f32,until:f32,key:u32,arm:usize,offset:P3}
pub struct Script {
    pub id:&'static str, pub duration_ms:f32,pub reveal_ms:f32,pub settle_ms:f32,
    pub cues:Vec<(f32,&'static str)>,
    hands:[Vec<(f32,Hand)>;2],items:Vec<Item>,grips:Vec<Grip>,
    commission:u32,throw:Option<Throw>,
    /// What the players' own hands do in this scene: when, which chair, what, and where on the cloth.
    pub acts:Vec<(f32,u8,Did,Point)>,
    /// What those hands take with them (Ultimate).
    pub ways:Vec<Way>
}
fn tween(a:f32,b:f32,t:f32)->f32{let u=((t-a)/(b-a).max(0.001)).clamp(0.,1.); u*u*(3.-2.*u)}
impl Item {
    fn to(&mut self,t:f32,p:P3,r:P3)->&mut Self{
        self.keys.push(Key{ms:t,p,rot:r});self
    }
    fn pose(&self,t:f32)->Option<Placed>{
        let a=self.keys.first()?;
        if t<a.ms || t>=self.end{return None}
        let j=self.keys.partition_point(|k|k.ms<=t);
        let a=self.keys[j-1];let b=*self.keys.get(j).unwrap_or(&a);
        let k=tween(a.ms,b.ms,t);
        let piece=match self.piece {Piece::Card(_) if t<self.show=>Piece::Card(0),p=>p};
        let mut at=blend3(a.p,b.p,k);let rot=blend3(a.rot,b.rot,k);
        if matches!(piece,Piece::Card(_)){at[2]=at[2].max(0.0006+0.03175*rot[1].to_radians().sin().abs())}
        Some(Placed{key:self.id,piece,at,rot})
    }
}
fn aim(a:usize,p:P3,h:Hold)->Hand{
    let yaw=((p[0]-(if a==0{0.27}else{-0.27})).atan2((0.70-p[1]).max(0.21))).to_degrees()*0.76;
    Hand {at:p,hold:h,yaw,pitch:-25.,roll:if a==0{7.}else{10.}}
}
fn park(a:usize)->P3{[if a==0{0.31}else{-0.31},0.238,0.102]}
const DOWN:P3=[0.,180.,0.];
const UP:P3=[0.;3];
const HEAP:P3=[-0.184,0.327,0.074];
const BURN:P3=[-0.302,0.194,0.006];
impl Script {
    fn cue(&mut self,t:f32,text:&'static str){self.cues.push((t,text))}
    fn obj(&mut self,id:u32,piece:Piece,t:f32,p:P3,r:P3)->&mut Item{
        self.items.push(Item{id,piece,keys:vec![],show:0.,end:f32::INFINITY});
        self.items.last_mut().unwrap().to(t,p,r)
    }
    fn key(&mut self,a:usize,t:f32,p:P3,h:Hold){self.hands[a].push((t,aim(a,p,h)))}
    fn wave(&mut self,t:f32,open:bool){
        self.cue(t,if open{"Bets open"}else{"No more bets"});
        for a in 0..2 {
            let s=if a==0{1.}else{-1.};
            self.key(a,t,park(a),REST);
            self.key(a,t+270.,[s*if open{0.143}else{0.403},0.145,0.17],FLAT);
            self.key(a,t+620.,[s*if open{0.403}else{0.143},0.135,0.153],FLAT);
            self.key(a,t+920.,park(a),REST);
        }
    }
    fn marks(&self,a:usize,t:f32)->Hand{
        let m=&self.hands[a];
        let j=m.partition_point(|(u,_)|*u<=t);
        if j==0{return m[0].1}
        let (ta,h)=m[j-1]; let Some((tb,n))=m.get(j) else{return h};
        let k=tween(ta,*tb,t);let (x,y)=(h.flat(),n.flat());
        Hand::of(&std::array::from_fn(|i|blend(x[i],y[i],k)))
    }
    pub fn sample(&self,t:f32)->Frame{
        let t=t.max(0.);
        let mut pieces:Vec<_>=self.items.iter().filter_map(|x|x.pose(t)).collect();
        let hands=[self.marks(0,t),self.marks(1,t)];
        let soon=[self.marks(0,t+220.),self.marks(1,t+220.)];
        let mut held=None;let mut chips=None;let mut follow=[None;24];
        for g in self.grips.iter().filter(|g|g.t<=t && t<g.until){
            if let Some(q)=pieces.iter_mut().find(|p|p.key==g.key){
                let firm=tween(g.t,g.t+70.,t)*(1.-tween(g.until-70.,g.until,t));
                q.at=blend3(q.at,add3(hands[g.arm].at,g.offset),firm);
                if matches!(q.piece,Piece::Stack(_)){if g.arm==1{chips=Some((g.key,firm))}else{follow[0]=Some((g.key,0u8,firm))}}
                else {held=Some(Held{key:g.key,arm:g.arm,firm})}
            }
        }
        let cue=self.cues.iter().rev().find(|x|x.0<=t).map_or("Ready",|x|x.1);
        let active=held.map_or(1,|h|h.arm);let look=hands[active].at;
        let stance=Stance{hands,soon,look,held,chips,stoop:14.,salon:self.id.starts_with('T'),also:None,follow,wheel:None,stand:None,deep:46.};
        let mut f=Frame{dealer:Actor{origin:UP,turn:0.,stance},stickman:None,stick:None,pieces,cue,
            commission:if t>=self.settle_ms{self.commission}else{0}};
        if let Some(game)=self.throw {game.show(t,&mut f)}
        f
    }
    /// Everything that can be heard between two moments of the scene: how loud, and from which family of sounds.
    pub fn heard(&self,from:f32,to:f32,mut each:impl FnMut(Noise,f32)){
        let now=|t:f32|t>from&&t<=to;
        for item in &self.items{
            let (Some(a),Some(b))=(item.keys.first(),item.keys.last())else{continue};
            match item.piece{
                Piece::Card(_)=>{
                    if a.ms>0.&&now(a.ms+60.){each(Noise::Slide,0.62)}
                    // where it comes down for the first time, and every time it is turned over
                    if let Some(w)=item.keys.windows(2).find(|w|w[0].p[2]>0.02&&w[1].p[2]<0.012){if now(w[1].ms-40.){each(Noise::Lay,0.60)}}
                    if item.show>0.&&now(item.show-90.){each(Noise::Turn,0.66)}
                }
                Piece::Stack(_)=>{
                    if a.ms>0.&&now(a.ms+40.){each(Noise::Rack,0.55)}
                    if item.keys.len()>1&&now(b.ms-30.){each(if item.end<f32::INFINITY{Noise::Rack}else{Noise::Stack},0.70)}
                }
                _=>{}
            }
        }
        for c in &self.cues{if now(c.0){match c.1{
            "Gather face down"=>each(Noise::Gather,0.62),"Square deck"=>each(Noise::Square,0.55),"Cut and prove"=>each(Noise::Cut,0.55),"Dice out"=>each(Noise::Stick,0.45),"Retrieve"=>each(Noise::Stick,0.38),_=>{}}}}
        if let Some(q)=self.throw.filter(|t|t.ready){for (t,loud) in knocks(q.shot.0,q.shot.1){if now(t){each(Noise::Dice,loud)}}}
    }
    fn done(&mut self,t:f32){
        self.cue(t,"Hands clear");
        for a in 0..2{
            let x=if a==0{1.}else{-1.};
            self.key(a,t+530.,[x*0.24,0.154,0.155],OPEN);
            self.key(a,t+910.,[x*0.325,0.179,0.176],FLAT);
            self.key(a,t+1360.,park(a),REST)
        }
        self.duration_ms=t+2060.;
        self.cue(t+1360.,"Rest");
    }
    fn flip(&mut self,id:u32,ms:f32,angle:f32){
        let Some(p)=self.items.iter_mut().find(|x|x.id==id)else{return};
        let k=*p.keys.last().unwrap();let to=k.p;
        p.show=ms+160.;
        p.to(ms,to,k.rot).to(ms+80.,add3(to,[0.009,0.,0.035]),[0.,142.,angle])
         .to(ms+160.,add3(to,[0.014,0.,0.045]),[0.,90.,angle])
         .to(ms+245.,add3(to,[0.009,0.,0.034]),[0.,38.,angle])
         .to(ms+340.,to,[0.,0.,angle]);
    }
    fn clear(&mut self,t:f32,poker:bool)->f32{
        self.cue(t,"Gather face down");
        self.key(1,t+430.,[-0.045,0.128,0.069],FLAT);
        self.key(1,t+1030.,[-0.235,0.202,0.077],PINCH);
        let bin=if poker{[-0.235,0.335,0.041]}else{[-0.6,0.37,0.142]};
        let bin=if self.id.starts_with('T'){[-0.575,0.372,0.142]}else{bin};
        self.key(1,t+1650.,add3(bin,[0.014,-0.021,0.039]),PINCH);
        self.key(1,t+1870.,add3(bin,[0.012,-0.021,0.052]),OPEN);
        let mut i=0;
        for item in &mut self.items {
            if !matches!(item.piece,Piece::Card(_))|| item.end<t{continue}
            let a=*item.keys.last().unwrap();
            let z=i as f32*0.00065;
            let mid=[-0.235,0.182,0.007+z];
            let dir=if a.rot[1]<90.{90.}else{180.};
            let b=t+40.+i as f32*14.;
            item.to(b,a.p,a.rot).to(b+320.,add3(blend3(a.p,mid,0.50),[0.,0.,0.058]),[0.,dir,0.])
             .to(t+1000.,mid,DOWN).to(t+1650.,add3(bin,[0.,0.,z]),DOWN)
             .to(t+1900.,[bin[0],bin[1],0.008+z],DOWN);
            item.end=t+1920.;i+=1;
        }
        if poker{
            self.cue(t+1940.,"Square deck");
            self.key(0,t+2270.,[0.142,0.260,0.085],FLAT);
            self.key(1,t+2270.,[0.015,0.270,0.085],FLAT);
            self.key(0,t+2670.,[0.248,0.277,0.092],OPEN);
            self.key(1,t+2670.,[-0.147,0.277,0.092],OPEN);
            return t+2740.
        }
        t+2030.
    }
}
/// Make one plan when a public hand changes. A fresh call for the same public
/// facts returns the same poses at any timestamp, including backwards seeks.
/// For craps keep the last visible betting slip in prior until the call ends.
pub fn plan(v:&Public,prior:Option<&Public>,chair:u8)->Option<Script>{
    let mut s=Script{id:v.id,duration_ms:0.,reveal_ms:f32::INFINITY,settle_ms:f32::INFINITY,
        cues:vec![],hands:[vec![],vec![]],items:vec![],grips:vec![],commission:0,throw:None,acts:vec![],ways:vec![]};
    s.wave(0.,true);
    if !matches!(v.state,State::Betting|State::Idle|State::Offered){s.wave(1100.,false)}
    match v.id{
        "01"|"02"|"03"|"T03"|"T06"=>s.baccarat(v,chair),
        "04"=>s.craps(v,prior.filter(|p|p.id==v.id),chair),
        "13"|"14"|"15"|"F1"=>s.holdem(v,chair,prior.filter(|p|p.id==v.id)),
        "16"=>s.ultimate(v,chair),
        _=>return None
    }
    for track in &mut s.hands{ track.sort_by(|a,b|a.0.total_cmp(&b.0)) }
    s.cues.sort_by(|a,b|a.0.total_cmp(&b.0));
    if s.duration_ms==0.{s.duration_ms=s.hands.iter().filter_map(|h|h.last()).map(|x|x.0).fold(0.,f32::max)+650.}
    Some(s)
}
fn amount(v:&Public,i:usize)->u32{v.placed.get(i).copied().unwrap_or(0)}
fn result(v:&Public)->bool{matches!(v.state,State::Result{..})}
fn betting(v:&Public)->bool{matches!(v.state,State::Idle|State::Offered|State::Betting)}
fn shoe_at(salon:bool)->P3{if salon{[0.493,0.246,0.083]}else{[0.568,0.248,0.070]}}
impl Script {
    /// From the lip, under the left thumb, through the right pinch, and out
    /// flat. The two fingertips meet opposite ends of the same 89 mm card.
    fn pass(&mut self,id:u32,t:f32,card:u8,to:P3,yaw:f32){
        let src=shoe_at(self.id.starts_with('T'));
        let meet=[0.19,0.181,0.112];let right=[0.151,0.181,0.112];let left=[0.229,0.181,0.112];
        let launch=[to[0].clamp(-0.154,0.111),to[1].clamp(0.106,0.232),0.065];
        self.key(0,t,src,COVER);
        self.key(0,t+380.,left,PINCH); self.key(0,t+414.,left,OPEN);
        self.key(0,t+826.,src,COVER);
        self.key(1,t+357.,right,OPEN);self.key(1,t+393.,right,PINCH);
        self.key(1,t+740.,launch,PINCH);self.key(1,t+787.,launch,OPEN);
        let warm=add3(src,[-0.039,0.,-0.012]);
        self.obj(id,Piece::Card(card),t,warm,[0.,180.,90.])
            .to(t+380.,meet,[0.,180.,90.])
            .to(t+716.,add3(launch,[0.039,0.,-0.012]),[0.,180.,90.])
            .to(t+976.,to,[0.,180.,yaw]);
        self.grips.push(Grip{key:id,t,until:t+391.,arm:0,offset:[-0.039,0.,-0.012]});
        self.grips.push(Grip{key:id,t:t+391.,until:t+735.,arm:1,offset:[0.039,0.,-0.012]});
    }
    fn baccarat(&mut self,v:&Public,chair:u8){
        let Face::Hands(rows)=&v.face else{return};
        let (Some(p),Some(b))=(rows.first(),rows.get(1))else{return};
        let mut slips=vec![];
        // Player, Banker, Tie, and the two side bets: Panda 8 and Dragon 7
        for i in 0..5{
            if let Some((x,y,_))=stake41(v.id,chair,i){
                let k=0x1000*(i+1) as u32;let sum=amount(v,i);
                if sum>0{self.obj(k,Piece::Stack(sum),0.,[x,y,0.],UP);slips.push((k,sum,i,0u8,x))}
            }
        }
        // and what the others have (bac_company.rs): each puts it down in his own time; who was slow does it while the dealer closes the bets
        let mut late=0;
        for m in v.mates.iter().filter(|m|m.ante>0&&(1..=5).contains(&m.seat)){
            let i=m.cards[0] as usize;let Some((x,y,_))=stake41(v.id,m.seat,i)else{continue};let k=super::punter_key(m.seat);
            let t=if betting(v){m.trips as f32}else if m.cards[1]!=0{0.}else{late+=1;super::OPENED as f32+230.*late as f32-170.};
            self.obj(k,Piece::Stack(m.ante),t,[x,y,0.],UP);if t>0.{self.acts.push((t,m.seat,Did::Bet,(x,y)))}
            slips.push((k,m.ante,i,m.seat,x));
        }
        if betting(v)||p.cards.len()<2||b.cards.len()<2{return}
        self.cue(2240.,"Burn");
        self.pass(0x601,2550.,0,[-0.415,0.300,0.006],0.);
        self.cue(3376.,"Deal");
        for (j,(r,i)) in [(p,0),(b,0),(p,1),(b,1)].into_iter().enumerate(){
            let ((x,y),k)=if j%2==0{(BAC_PLAYER[i],0x100)}else{(BAC_BANKER[i],0x200)};
            self.pass(k+i as u32,3376.+826.*j as f32,r.cards[i],[x,y,0.001],0.);
        }
        self.reveal_ms=7030.;
        if !result(v)||p.cards.iter().chain(&b.cards).any(|c|*c==0){return}
        let mut now=self.reveal_ms;
        for (ix,call) in [(0,"Player"),(1,"Banker")]{
            self.cue(now,call);
            let x=if ix==0{-0.11}else{0.11};
            self.key(1,now+350.,[x,0.191,0.057],PINCH);
            for i in 0..2{ self.flip(0x100*(ix+1)+i,now+350.+i as f32*45.,0.); }
            self.key(1,now+540.,[x,0.174,0.117],PINCH);
            self.key(1,now+775.,[x,0.203,0.066],FLAT);now+=810.;
        }
        use resort_games::baccarat::{total,points,banker_draws};
        let (pt,bt)=(total(&p.cards[..2]),total(&b.cards[..2]));
        let natural=pt>=8||bt>=8;
        let draw_p=!natural&&pt<=5;
        let draw_b=!natural&&banker_draws(bt,p.cards.get(2).copied().map(points));
        for (draw,r,spot,k,label) in [(draw_p,p,BAC_PLAYER[2],0x102,"Player draws"),(draw_b,b,BAC_BANKER[2],0x202,"Banker draws")]{
            if draw {
                let Some(&card)=r.cards.get(2) else {self.cue(now,"Await card");return};
                self.cue(now,label);self.pass(k,now,card,[spot.0,spot.1,0.001],90.);
                self.flip(k,now+976.,90.);now+=1350.;
            }
        }
        let (pt,bt)=(total(&p.cards),total(&b.cards));
        let winner=if pt>bt{0}else if bt>pt{1}else{2};
        // the Player's three-card 8 and the Banker's three-card 7 pay their side bet
        let panda=winner==0&&pt==8&&p.cards.len()==3;let dragon=winner==1&&bt==7&&b.cards.len()==3;
        self.cue(now,if panda{"Panda 8"}else if dragon{"Dragon 7"}else{["Player wins","Banker wins","Tie"][winner]});
        self.key(1,now+445.,[[-0.153,0.153,0.][winner],0.158,0.070],POINT);
        self.key(0,now+540.,park(0),REST);
        // from the dealer's right to his left
        slips.sort_by(|a,b|a.4.total_cmp(&b.4));
        let mut pay=vec![];let mut won=vec![];
        for (k,n,i,who,_) in slips{
            let ret=if i==3{if panda{n*26}else{0}}else if i==4{if dragon{n*41}else{0}}
              else if i==winner{match i{1=>{if who==0{self.commission=n/20}n+(n/20)*19},2=>n*9,_=>n*2}}
              else if winner==2&&i!=2{n}else{0};
            pay.push((k,n,ret));if who>0&&ret>n{won.push((k,who))}
        }
        let t=self.settle(now+930.,&pay,false);
        // who has won draws it in when the dealer has let go of it
        for (k,who) in won{let Some(at)=self.items.iter().find(|q|q.id==k+0x80).and_then(|q|q.keys.last()).copied()else{continue};self.acts.push((at.ms+420.,who,Did::Draw,(at.p[0]-0.024,at.p[1])))}
        let end=self.clear(t,false);self.done(end);
    }
}
#[cfg(test)]mod audit51{use super::*;include!("checks51.rs");}
}

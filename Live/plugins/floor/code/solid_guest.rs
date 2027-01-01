// The guest himself, sitting at a table: his own arm puts the chips on the felt, taps for a card, waves one off, knocks, takes
// what he won. The dealers' sums from the other side: a cloth of his own (his left is u, he sits at v+, the table lies before
// him), his body lower than a standing man's, and both hands start from and come back to where his own way of sitting has them,
// so that nobody sees where the one ends and the other begins. Pure sums; solid_stage.rs does the rest.
/// What he has just done.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Did{Bet,Tap,Wave,Take,Knock,Peek,Fold,Shove,/** what the dealer has pushed to him, drawn in at once with the chips in his hand */Draw,
 // Ultimate: he draws the two cards to him that the dealer has pitched, taps the felt (check), puts his chips on Play and his cards under them, or
 // tosses the cards back up toward the dealer
 Fetch,Check,Play,Toss}
impl Did{
 /// The table's own word for it (motions.rs).
 pub fn of(cue:u8)->Option<Did>{Some(match cue{2|7|8|13|14=>Did::Bet,4=>Did::Tap,5=>Did::Take,6|9=>Did::Wave,11=>Did::Peek,12=>Did::Knock,15=>Did::Fold,16=>Did::Shove,_=>return None})}
}
/// How far his chair's mark lies behind the middle of his own cloth.
pub const SEAT:f32=0.62;
/// Milliseconds of putting chips down: he has them in his fingers, they lie, he lets go, his hand is back.
const GRASP:f32=210.;const LAID:f32=590.;const GO:f32=670.;const HOME:f32=1160.;
/// He sits still for this long after the last thing he did; then he is his own man again.
const LINGER:f32=700.;
/// How fast his hand is at its fastest on the way to something, and on the way back (metres a second): what people do at a table. Until 30 December 2026 it was on the felt a quarter of a second
/// after he had been asked, over four metres a second from his chin, and the hair on his arm stayed behind in the air.
const OUT_FAST:f32=1.75;const HOME_FAST:f32=1.35;
/// The longest he takes over that beyond the marks below (ms).
const LEAD_MOST:f32=450.;
/// The dealer pays before a guest reaches for it.
const AFTER_PAY:f64=1650.;
/// Ultimate, by his own clock: his hand is on the packet, and how long he draws it to him; the hand is on his cards and pushes them under the chips; he throws.
pub const FETCH:(f32,f32)=(430.,540.);pub const TUCK:(f32,f32)=(1010.,470.);pub const TOSS:(f32,f32)=(390.,150.);
/// Index and middle finger straight, the others closed.
const TWO:Hold=Hold{curl:[[16.,8.,4.],[18.,10.,5.],[62.,92.,46.],[66.,92.,46.]],thumb:[-26.1,22.8,2.9,17.4,13.8],tip:[0.5,0.5,0.]};
const FIST:Hold=Hold{curl:[[66.,88.,46.],[68.,92.,47.],[70.,93.,47.],[72.,92.,46.]],thumb:[-22.,24.,4.,26.,24.],tip:[0.5,0.5,0.]};
impl Cloth{
 /// The same felt as a guest has it before him: `foot` is his chair's mark in the site, `yaw` his heading in the world.
 pub fn before(self,foot:[f32;3],yaw:f32)->Cloth{
    let (x,y)=(-yaw.sin(),yaw.cos());let (fx,fd)=(0.9396926*x-0.3420201*y,-0.3420201*x-0.9396926*y);
    Cloth{at:[foot[0]+fx*SEAT,foot[1]+fd*SEAT,self.at[2]],g:[fx,fd],top:self.top}
 }
}
/// Where he stands at the craps table (the place's number), turned to it: across the long sides, toward the middle at the round
/// ends, and close enough to bend over the rail: his belly touches it (the game would push him off, so he is held there).
const AT_RAIL:f32=0.165;
/// The rail before him, in his own metres (v grows toward him, his feet are at SEAT, the table's outline 0.15 before them): the
/// padded armrest from 0.36 to 0.47, the walnut chip rail from 0.27 to 0.358 with its two grooves, the wall down to the felt at 0.262.
/// Heights over the felt: the pad 0.305, the chip rail 0.279, the floor of a groove 0.263.
pub const GROOVES:[f32;2]=[0.291,0.336];pub const GROOVE_FLOOR:f32=0.263;const CHIP_WIDE:f32=0.039;
/// Where his own chips stand in the rail: a little to the right of his middle, between his hands.
const RACK_U:f32= -0.060;
/// His chips at the craps rail, on edge in the two grooves before him: reds in the near one of the table, greens and a few blacks behind
/// them. Until 30 Dec 2026 nothing stood there, and he reached into the air for every bet (the owner: "My character animations when
/// grabbing chips and placing bets on craps is off").
pub fn rail_chips(place:u8,out:&mut Vec<Prop>){
 let (Some(c),Some(m))=(Cloth::of("04"),at_the_rail(place)) else{return};let own=c.before(m.foot,m.yaw);let z=GROOVE_FLOOR+CHIP_WIDE*0.5;
 let reds=14u8;let long=reds as f32*CHIP_THICK;chip_row(out,own,0x7200,(RACK_U+long*0.5,GROOVES[0],z),(-1.,0.),5,reds);
 let greens=9u8;let long=(greens+4) as f32*CHIP_THICK;let far=chip_row(out,own,0x7210,(RACK_U+long*0.5,GROOVES[1],z),(-1.,0.),4,greens);
 chip_row(out,own,0x7220,(RACK_U+long*0.5-far,GROOVES[1],z),(-1.,0.),3,4);
}
pub fn at_the_rail(n:u8)->Option<crate::motions::Mark>{
 let c=Cloth::of("04")?;let (_,u,v)=*moves51::SHOOTERS.iter().find(|s|s.0==n)?;
 let to=unit((u.clamp(-1.20,1.20)-u,-v));let p=c.site(u+to.0*AT_RAIL,v+to.1*AT_RAIL,-c.top());
 Some(crate::motions::Mark{id:b"04",n:0,foot:p,yaw:c.heading(to.0,to.1),kind:crate::motions::Kind::Table,cushion:0.})
}
/// Where he stands at a wheel: `foot` before the long side of its numbers, turned to them.
pub fn at_the_wheel(code:&'static [u8],foot:[f32;3])->Option<crate::motions::Mark>{
 let c=std::str::from_utf8(code).ok().filter(|c|wheel(c)).and_then(Cloth::of)?;
 Some(crate::motions::Mark{id:code,n:0,foot,yaw:c.heading(0.,1.),kind:crate::motions::Kind::Table,cushion:0.})
}
impl Hand{
 /// A hand as it lies there: from its axes and the place of its wrist over the felt.
 pub fn lying(arm:usize,ax:&M3,wrist:P3,hold:Hold,size:f32)->Hand{
    let f=ax[0];let down=square([0.,0.,-1.],f);let side=norm3(if arm==0{cross3(f,[0.,0.,1.])}else{cross3([0.,0.,1.],f)});let q=if arm==0{ax[2]}else{mul3(ax[2],-1.)};
    let tip=tip_of(&hand_points(arm,&digits(arm,&hold),size),hold.tip);
    Hand{at:add3(wrist,carry(ax,tip)),yaw:f[0].atan2(-f[1]).to_degrees(),pitch:f[2].clamp(-1.,1.).asin().to_degrees(),roll:dot3(q,side).atan2(dot3(q,down)).to_degrees(),hold}
 }
}
/// Where a hand of his lies at a card table when he has not laid it there himself: before him, a little turned in, the fingers on the felt and the wrist on the padded edge.
pub fn laid(arm:usize,pad:&Pad)->Hand{laid_at(arm,pad,0.165)}
/// The same with the tip of his middle finger so far from his middle.
pub fn laid_at(arm:usize,pad:&Pad,far:f32)->Hand{let k=if arm==0{1.}else{-1.};let x=far*k;Hand{at:[x,pad.inside(x)-0.072,0.012],yaw:-24.*k,pitch:-6.,roll:8.,hold:REST}}
/// The places of a wheel's layout that somebody in this chair reaches as he sits: what lies before him, a little farther out on the side of the hand he bets with.
pub fn in_reach(code:&str,chair:u8,spots:usize)->Vec<usize>{
 let (Some(c),Some(m))=(Cloth::of(code),crate::motions::mark(code.as_bytes(),chair)) else{return vec![]};let own=c.before(m.foot,m.yaw);
 let at=|k:usize|cell(k,spots).map(|(u,v)|{let (a,b,_)=own.own(c.site(u,v,0.));(a,(a+0.10).hypot(b-0.34))});
 let mut near:Vec<usize>=(0..spots).filter(|&k|at(k).is_some_and(|(a,d)|(-0.52..0.34).contains(&a)&&d<BY_HAND)).collect();
 // from a chair where none is within reach: the three that are the least far
 if near.is_empty(){near=(0..spots).filter(|&k|at(k).is_some()).collect();near.sort_by(|&i,&j|at(i).unwrap().1.total_cmp(&at(j).unwrap().1));near.truncate(3)}
 near
}
const BY_HAND:f32=0.68;
/// How far to his left and to his right the hands lie at a chair of the ultimate table; `own`: how far to his left a place of the cloth is.
pub fn aside16(chair:u8,own:&dyn Fn(Point)->f32)->[f32;2]{let [play,chips]=moves51::uth_sides(chair);[(own(play)+0.10).max(0.135),(0.105-own(chips)).max(0.165)]}
/// So far his left hand lifts the chips on Play while the cards go under them.
pub const LIFT:f32=0.012;
/// How far he bends: a little over a table he sits at, far down over a rail he stands at.
/// Not further than this: what lies further out than his hair is counted for is not drawn.
pub fn deep_at(rail:f32)->f32{if rail>0.{34.}else{32.}}
/// Nothing to do: both hands anywhere, before his body is known.
pub fn at_rest()->Stance{let h=Hand{at:[0.,0.2,0.1],yaw:0.,pitch:-20.,roll:10.,hold:REST};Stance{hands:[h;2],soon:[h;2],look:[0.,-0.45,0.30],held:None,chips:None,stoop:0.,salon:false,also:None,follow:[None;24],wheel:None,stand:None,deep:32.}}
/// How somebody holds his fingers just now, from the turns of their joints in their parents, thumb first.
pub fn natural(arm:usize,seen_:&[[M3;4];5])->Hold{
 let m=if arm==0{-1.}else{1.};let mut h=REST;
 let of=|k:usize,i:usize|{let t=DIGITS[k][i].1;let own=turned([t[0]*m,t[1]*m,if k==0{t[2]}else{0.}]);angles(&within(&own,&seen_[k][i]))};
 for k in 1..5{for i in 1..4{h.curl[k-1][i-1]=(-of(k,i)[2]).clamp(-12.,105.)}}
 let t=of(0,0);h.thumb=[(t[0]*m).clamp(-60.,60.),(t[1]*m).clamp(-60.,60.),t[2].clamp(-60.,60.),(-of(0,1)[2]).clamp(-25.,80.),(-of(0,2)[2]).clamp(-25.,80.)];h
}
#[derive(Clone,Debug)]
struct Doing{did:Did,to:P3,since:f64,/** bending over a rail takes longer */slow:f32,way:[Track;2],end:f32,look:P3,/** he starts so many ms before the marks begin: from as far off as his hands are */lead:f32}
/// Both his hands, and what they are at.
#[derive(Clone,Debug)]
pub struct Arms{pub rest:[Hand;2],now:Option<Doing>,/** his right shoulder over the felt, and how far his hand comes from it with his back's help */reach:(P3,f32),/** the rail he stands at (craps), over the felt */rail:f32,/** where his own stack stands (Hold'em) */pile:Option<P3>,/** the padded edge before his chair */pad:Option<Pad>}
impl Arms{
 pub fn new(rest:[Hand;2],shoulder:P3,arm:f32)->Arms{Arms{rest,now:None,reach:(shoulder,arm+0.26),rail:0.,pile:None,pad:None}}
 /// The edge of his table as it was measured: his own chips stand on the felt behind it, and his hands go over it on their way out of his lap and back.
 pub fn at_edge(mut self,pad:Option<Pad>)->Arms{self.pad=pad;self}
 /// His chips stand here, and he takes them from there and puts there what he wins.
 pub fn with_pile(mut self,at:Option<P3>)->Arms{self.pile=at.map(|p|[p[0],p[1],0.016]).filter(|&p|self.beyond(p).is_none());self}
 /// He stands at a rail: his chips are on it, and his hand goes over it.
 pub fn at_rail(mut self,high:f32)->Arms{self.rail=high;if high>0.{self.reach.1+=0.17}self}
 /// A place he cannot put his hand on: the point on the way there where his hand ends.
 pub fn beyond(&self,to:P3)->Option<P3>{let (s,l)=self.reach;let d=sub3(to,s);let r=len3(d);(r>l).then(||{let mut q=add3(s,mul3(d,l/r));q[2]=q[2].max(0.035);q})}
 /// Where he has his own chips: before his right hand.
 fn heap(&self)->P3{if let Some(p)=self.pile{return p}if self.rail>0.{return [RACK_U,GROOVES[0],GROOVE_FLOOR+CHIP_WIDE+0.004]}let r=self.rest[1].at;let u=r[0].clamp(-0.42,-0.10);
    // on the felt, not on the leather: until 30 December 2026 it was up to 24 cm before him, and at a wheel that is the middle of the padded rail
    let v=(r[1]-0.05).clamp(-0.05,0.24);[u,self.pad.map_or(v,|p|v.min(p.inside(u)-0.055)),0.016]}
 /// He does something, at `to` over the felt; his cards lie at `cards`.
 pub fn begin(&mut self,did:Did,to:P3,cards:P3,now:f64){
    let (l,r)=(self.rest[0],self.rest[1]);let mut a=Track::default();let mut b=Track::default();let at=self.hands(now);a.stop(0.,at[0],0.);b.stop(0.,at[1],0.);let mut again=false;let heap=self.heap();let mut since=now;let mut look=to;let slow=if self.rail>0.{1.7f32}else{1.};
    let w=|at:P3,more:f32,pitch:f32,roll:f32,hold:Hold|hand(1,at,more,pitch,roll,hold);
    let end=match did{
       Did::Bet=>{
          // once more on the same place: his hand is still over it
          if let Some((d,age))=self.age(now){if d.did==Did::Bet&&(d.to[0]-to[0]).hypot(d.to[1]-to[1])<0.09&&(GRASP..HOME-200.).contains(&age){since=now-(GRASP as f64+150.)*slow as f64;again=true}}
          let half=[blend(heap[0],to[0],0.5),blend(heap[1],to[1],0.5),if self.rail>0.{self.rail+0.085}else{0.100}];
          // at the rail his chips stand on edge in its groove: the open hand comes over them, the fingers close on a few, and up they go
          if self.rail>0.{b.stop(GRASP-60.,w(add3(heap,[0.,0.,0.032]),0.,-36.,14.,OPEN),0.045);b.stop(GRASP+40.,w(heap,0.,-36.,14.,PINCH),0.);b.past(GRASP+200.,w([half[0],half[1],half[2].max(to[2]+0.05)],2.,-28.,16.,PINCH))}
          else{b.stop(GRASP-30.,w(heap,0.,-30.,18.,PINCH),0.);b.past(GRASP+170.,w([half[0],half[1],half[2].max(to[2]+0.05)],2.,-28.,16.,PINCH))}
          if again{b=Track::default();b.stop(GRASP+150.,at[1],0.)}
          b.stop(LAID,w(to,2.,-34.,12.,PINCH),if again{0.035}else{0.});b.stop(GO,w(add3(to,[0.,0.004,0.012]),2.,-32.,12.,OPEN),0.);if self.rail>0.{b.past(GO+230.,w([blend(to[0],heap[0],0.8),0.24,self.rail+0.10],0.,-20.,14.,OPEN));b.stop(HOME+160.,r,0.);HOME+160.}
          else{b.past(GO+190.,w([blend(to[0],r.at[0],0.45),blend(to[1],r.at[1],0.45),0.085],0.,-24.,14.,OPEN));b.stop(HOME,r,0.);HOME}}
       Did::Tap=>{
          // two fingers on the felt behind his cards, twice
          let p=[cards[0]-0.015,cards[1]+0.085,0.010];let up=|h:f32|w([p[0],p[1],p[2]+h],4.,-34.,14.,TWO);look=cards;
          b.stop(250.,up(0.050),0.);b.stop(330.,up(0.),0.);b.stop(410.,up(0.034),0.);b.stop(490.,up(0.),0.);b.stop(570.,up(0.040),0.);b.stop(980.,r,0.03);980.}
       Did::Wave=>{
          // the flat hand over his cards, from side to side
          let p=[cards[0],cards[1]+0.045,0.070];let at=|x:f32,z:f32|w([p[0]+x,p[1],p[2]+z],-x*70.,-8.,-6.,FLAT);look=cards;
          b.past(240.,at(0.085,0.012));b.stop(420.,at(-0.105,0.),0.);b.stop(610.,at(0.095,0.),0.);b.past(760.,at(0.,0.014));b.stop(1150.,r,0.02);1150.}
       Did::Take|Did::Draw=>{
          if did==Did::Take{since=now+AFTER_PAY}let near=add3(heap,[0.03,0.02,0.]);
          b.stop(330.,w(add3(to,[0.,-0.020,0.030]),2.,-26.,20.,OPEN),0.02);b.stop(450.,w(add3(to,[0.,-0.016,0.012]),2.,-24.,24.,REST),0.);b.stop(980.,w(near,0.,-22.,22.,REST),0.);b.stop(1080.,w(add3(near,[0.,0.01,0.03]),0.,-22.,16.,OPEN),0.);b.stop(1450.,r,0.);1450.}
       Did::Knock=>{
          let p=[cards[0]-0.12,cards[1]+0.10,0.050];let up=|h:f32|w([p[0],p[1],p[2]+h],2.,-16.,40.,FIST);
          b.stop(240.,up(0.055),0.);b.stop(320.,up(0.),0.);b.stop(400.,up(0.038),0.);b.stop(480.,up(0.),0.);b.stop(560.,up(0.035),0.);b.stop(960.,r,0.02);960.}
       Did::Peek=>{
          // both hands round his two cards, the thumbs lift the near corners
          look=cards;let (p,q)=([cards[0]+0.050,cards[1]+0.045,0.014],[cards[0]-0.050,cards[1]+0.045,0.014]);
          a.stop(330.,hand(0,p,-8.,-26.,34.,OPEN),0.03);a.stop(470.,hand(0,add3(p,[-0.012,0.,0.010]),-8.,-22.,38.,PINCH),0.);a.stop(1300.,hand(0,add3(p,[-0.012,0.,0.012]),-8.,-22.,38.,PINCH),0.);a.stop(1420.,hand(0,p,-8.,-26.,34.,OPEN),0.);a.stop(1850.,l,0.02);
          b.stop(330.,w(q,-8.,-26.,34.,OPEN),0.03);b.stop(470.,w(add3(q,[0.012,0.,0.010]),-8.,-22.,38.,PINCH),0.);b.stop(1300.,w(add3(q,[0.012,0.,0.012]),-8.,-22.,38.,PINCH),0.);b.stop(1420.,w(q,-8.,-26.,34.,OPEN),0.);b.stop(1850.,r,0.02);1850.}
       Did::Fold=>{
          look=[cards[0],cards[1]-0.2,0.];b.stop(300.,w(add3(cards,[0.,0.030,0.034]),2.,-24.,2.,FLAT),0.03);b.stop(380.,w(add3(cards,[0.,0.030,0.020]),2.,-24.,2.,FLAT),0.);b.stop(660.,w(add3(cards,[0.02,-0.140,0.022]),2.,-20.,2.,FLAT),0.);b.stop(1120.,r,0.04);1120.}
       Did::Fetch=>{
          // over the packet, flat on it, and back with it before him, where he lays the two apart
          let (on,with)=(FETCH.0,FETCH.0+FETCH.1);
          b.past(on-190.,w([blend(r.at[0],to[0],0.60),blend(r.at[1],to[1],0.60),0.080],0.,-20.,8.,OPEN));b.stop(on,w(add3(to,[0.,0.026,0.020]),0.,-24.,6.,FLAT),0.);
          b.stop(with,w(add3(cards,[0.,0.026,0.026]),0.,-26.,8.,FLAT),0.);b.stop(with+260.,w(add3(cards,[-0.030,0.030,0.040]),0.,-24.,14.,OPEN),0.);b.stop(1540.,r,0.03);1540.}
       Did::Check=>{
          // a tap on the felt with the fingers, twice; his eyes are on the dealer
          let up=|h:f32|w([to[0],to[1],0.011+h],4.,-32.,14.,REST);look=[to[0]*0.3,-0.75,0.30];
          b.stop(230.,up(0.062),0.02);b.stop(310.,up(0.),0.);b.stop(400.,up(0.042),0.);b.stop(480.,up(0.),0.);b.stop(580.,up(0.046),0.);b.stop(1000.,r,0.02);1000.}
       Did::Play=>{
          // the chips go into the ring, as with every bet, and from there his hand goes to his cards
          let half=[blend(heap[0],to[0],0.5),blend(heap[1],to[1],0.5),0.100];let top=to[2];
          b.stop(GRASP-30.,w(heap,0.,-30.,18.,PINCH),0.);b.past(GRASP+170.,w([half[0],half[1],half[2].max(top+0.05)],2.,-28.,16.,PINCH));
          b.stop(LAID,w(to,2.,-34.,12.,PINCH),0.);b.stop(GO,w(add3(to,[0.,0.006,0.016]),2.,-32.,12.,OPEN),0.);
          let (on,in_)=(TUCK.0,TUCK.0+TUCK.1);let at=|k:f32|[cards[0]+(to[0]-cards[0])*k,cards[1]+(to[1]-cards[1])*k];let (p,q)=(at(0.),at(0.62));
          b.past(on-150.,w([p[0]-0.004,p[1]+0.030,0.060],0.,-22.,8.,OPEN));b.stop(on,w([p[0]-0.010,p[1]+0.034,0.018],0.,-20.,6.,FLAT),0.);
          b.stop(in_,w([q[0]-0.012,q[1]+0.044,0.018],0.,-20.,6.,FLAT),0.);b.stop(in_+110.,w([q[0]-0.030,q[1]+0.055,0.050],0.,-22.,10.,OPEN),0.);b.stop(in_+620.,r,0.03);
          // his left lifts them that little bit
          let l2=|h:f32,g:Hold|hand(0,[to[0]+0.004,to[1]+0.004,top+h],-14.,-34.,16.,g);
          a.past(on-230.,hand(0,[blend(l.at[0],to[0],0.7),blend(l.at[1],to[1],0.7),top+0.080],-10.,-28.,16.,OPEN));a.stop(on-60.,l2(0.014,OPEN),0.);a.stop(on+20.,l2(0.,PINCH),0.);
          a.stop(on+110.,l2(LIFT,PINCH),0.);a.stop(in_+20.,l2(LIFT,PINCH),0.);a.stop(in_+110.,l2(0.,PINCH),0.);a.stop(in_+190.,l2(0.018,OPEN),0.);a.stop(in_+640.,l,0.04);in_+640.}
       Did::Toss=>{
          // he takes them up by the near edge, a little back, and away over the felt out of the wrist
          look=[to[0],to[1]-0.10,0.];let p=add3(cards,[0.,0.022,0.012]);let (go,fly)=(TOSS.0,TOSS.0+TOSS.1);let at=|k:f32,z:f32|[p[0]+(to[0]-p[0])*k,p[1]+(to[1]-p[1])*k,z];
          b.past(150.,w(add3(p,[0.,0.012,0.045]),0.,-30.,12.,OPEN));b.stop(260.,w(p,0.,-32.,14.,PINCH),0.);b.stop(go,w(add3(p,[0.,0.034,0.036]),0.,-36.,14.,PINCH),0.);
          b.past(fly,w(at(0.40,0.070),0.,-14.,10.,OPEN));b.stop(fly+190.,w(at(0.62,0.105),0.,2.,8.,OPEN),0.);b.stop(1260.,r,0.04);1260.}
       Did::Shove=>{
          let (p,q)=([heap[0]+0.10,heap[1],0.052],[heap[0]-0.04,heap[1],0.052]);let go=if self.pile.is_some(){let d=sub3(to,heap);[d[0],d[1],0.]}else{[0.,-0.24,0.]};
          a.stop(380.,hand(0,p,-6.,-20.,60.,FLAT),0.03);a.stop(980.,hand(0,add3(p,go),-6.,-18.,58.,FLAT),0.);a.stop(1500.,l,0.05);
          b.stop(380.,w(q,-6.,-20.,60.,FLAT),0.03);b.stop(980.,w(add3(q,go),-6.,-18.,58.,FLAT),0.);b.stop(1500.,r,0.05);1500.}
    };
    // where the leather stands behind his fingers his hand comes down more steeply, so that the wrist is over it
    if let Some(pad)=self.pad{let size=((self.reach.1-0.26)/0.5583).clamp(0.8,1.2);for (i,w) in [&mut a,&mut b].into_iter().enumerate(){let n=w.0.len();for m in w.0.iter_mut().take(n.saturating_sub(1)).skip(1){let h=&mut m.h;if h.at[1]>pad.inside(h.at[0]){continue}
       let tip=tip_of(&hand_points(i,&digits(i,&h.hold),size),h.hold.tip);while h.pitch> -52.{let w=sub3(h.at,carry(&palm(i,h.yaw,h.pitch,h.roll),tip));if w[2]>=pad.high(w[0],w[1])+0.029{break}h.pitch-=1.5}}}}
    // out of his lap, or back into it: over the padded edge and down behind it, never through it
    let mut out=[false;2];let mut back=[false;2];
    if let Some(pad)=self.pad{for (i,w) in [&mut a,&mut b].into_iter().enumerate(){let m=&mut w.0;let n=m.len();if n<2{continue}
       let lap=|h:&Hand|h.at[2]< -0.03&&h.at[1]>pad.edge(h.at[0])-0.01;let over=|h:&Hand,q:&Hand|{let u=blend(h.at[0],q.at[0],0.3);hand(i,[u,pad.edge(u)+0.045,pad.top()+0.065],0.,-10.,14.,OPEN)};
       if lap(&m[n-1].h)&&!lap(&m[n-2].h){let h=over(&m[n-1].h,&m[n-2].h);let t=blend(m[n-2].t,m[n-1].t,0.5);m.insert(n-1,Mark{t,h,stop:false,lift:0.,rest:false});back[i]=true}
       if lap(&m[0].h)&&!lap(&m[1].h){let h=over(&m[0].h,&m[1].h);let t=blend(m[0].t,m[1].t,0.5);m.insert(1,Mark{t,h,stop:false,lift:0.,rest:false});out[i]=true}}}
    // Ultimate's cards run by the marks themselves; everywhere else he may take his time to get there
    let mut lead=0f32;let mut end=end;
    for (i,w) in [&mut a,&mut b].into_iter().enumerate(){let m=&mut w.0;let n=m.len();if n<2{continue}let far=|p:&Mark,q:&Mark|len3(sub3(p.h.at,q.h.at));let k=1+out[i] as usize;
       if !again&&!matches!(did,Did::Fetch|Did::Play|Did::Toss){lead=lead.max(1875.*(0..k).map(|j|far(&m[j+1],&m[j])).sum::<f32>()/(OUT_FAST*slow)-m[k].t)}
       let k=n-2-back[i] as usize;if n>2{let l=|j:usize|far(&m[j+1],&m[j]);let all=(k..n-1).map(l).sum::<f32>();let home=1875.*all/(HOME_FAST*slow);let share=if back[i]{l(k)/all.max(0.01)}else{0.};
          if m[n-1].t-m[k].t<home{m[n-1].t=m[k].t+home;end=end.max(m[n-1].t)}if back[i]{m[n-2].t=blend(m[k].t,m[n-1].t,share)}}}
    let lead=lead.clamp(0.,LEAD_MOST);if lead>0.{for w in [&mut a,&mut b]{w.0[0].t=-lead}if did!=Did::Take{since+=(lead*slow) as f64}}
    for (i,w) in [&mut a,&mut b].into_iter().enumerate(){if out[i]{let m=&mut w.0;let (x,y)=(len3(sub3(m[1].h.at,m[0].h.at)),len3(sub3(m[2].h.at,m[1].h.at)));m[1].t=blend(m[0].t,m[2].t,x/(x+y).max(0.01))}}
    self.now=Some(Doing{did,to,since,slow,way:[a,b],end,look,lead});
 }
 /// Where his hands are now: at work, or as he sits.
 fn hands(&self,now:f64)->[Hand;2]{match self.age(now){Some((d,age))if age<d.end=>std::array::from_fn(|i|d.way[i].at(age.max(-d.lead)).unwrap_or(self.rest[i])),_=>self.rest}}
 fn age(&self,now:f64)->Option<(&Doing,f32)>{let d=self.now.as_ref()?;Some((d,(now-d.since) as f32/d.slow))}
 /// He is at something, or has just been.
 pub fn at_work(&self,now:f64)->bool{self.age(now).is_some_and(|(d,a)|a<d.end+LINGER)}
 /// What both hands do at this moment. None: nothing for a while, he may sit as he likes.
 pub fn stance(&self,now:f64)->Option<Stance>{
    let (d,age)=self.age(now)?;if age>d.end+LINGER{return None}
    let h=|t:f32|[d.way[0].at(t).unwrap_or(self.rest[0]),d.way[1].at(t).unwrap_or(self.rest[1])];
    let busy=age>=-d.lead&&age<d.end-250.;
    Some(Stance{hands:h(age.max(-d.lead)),soon:h((age+200.).max(-d.lead)),look:if busy{d.look}else{[0.,-0.45,0.30]},deep:deep_at(self.rail),..at_rest()})
 }
 /// The chips he puts down: where they are, seen from their place on the felt, while they are not lying there yet. `tip` is
 /// where his fingers really are.
 pub fn carries(&self,now:f64,tip:P3)->Option<P3>{
    let (d,age)=self.age(now)?;
    // all of it, pushed over the felt between both hands
    if d.did==Did::Shove&&self.pile.is_some(){let k=1.-((age-380.)/600.).clamp(0.,1.);if k<=0.||age< -d.lead-1.{return None}let h=sub3(self.heap(),d.to);return Some([h[0]*k*k*(3.-2.*k),h[1]*k*k*(3.-2.*k),0.])}
    if !matches!(d.did,Did::Bet|Did::Play)||!(-d.lead-1. ..LAID).contains(&age){return None}
    if age<GRASP-30.{return Some(sub3(self.heap(),d.to))}
    // they come out of his heap into his fingers, and out of them onto the felt, without a jump
    let k=((age-(GRASP-30.))/60.).clamp(0.,1.)*((LAID-age)/40.).clamp(0.,1.);let by=sub3(tip,d.to);
    Some(if age<GRASP+30.{let h=sub3(self.heap(),d.to);std::array::from_fn(|i|h[i]+(by[i]-h[i])*k)}else{mul3(by,k)})
 }
 /// The chips he draws to himself, the same way: from their place on the felt to his heap, where they stay.
 pub fn draws(&self,now:f64,tip:P3)->Option<P3>{
    let (d,age)=self.age(now)?;if d.did!=Did::Draw||age<430.{return None}
    let end=sub3(self.heap(),d.to);if age>=980.{return Some([end[0],end[1],0.])}
    let by=sub3(tip,add3(d.to,[0.,-0.016,0.]));let k=((age-430.)/60.).clamp(0.,1.);let j=((980.-age)/80.).clamp(0.,1.);
    Some([(by[0]*j+end[0]*(1.-j))*k,(by[1]*j+end[1]*(1.-j))*k,0.])
 }
}
/// The dice in his hand: the stick leaves them before him, he takes them up and lets them fly. `dice` is where they are in his
/// own cloth, the middle of both; their way is the scene's, his hand only goes along.
#[derive(Clone,Copy,Debug,Default)]
pub struct Toss{on:u8,since:f64,last:Option<(P3,f64)>,still:f64,from:P3,end:P3}
impl Toss{
 pub fn ask(&mut self,now:f64){*self=Toss{on:1,since:now,..Toss::default()}}
 pub fn busy(&self)->bool{self.on!=0}
 /// What his right hand does now, and where he looks. None: nothing.
 pub fn step(&mut self,dice:Option<P3>,rest:Hand,now:f64)->Option<(Hand,P3)>{
    if self.on==0{return None}if now-self.since>14_000.{self.on=0;return None}
    let w=|at:P3,pitch:f32,roll:f32,hold:Hold|hand(1,at,2.,pitch,roll,hold);
    if self.on==3{let age=now-self.still;if age>1500.{self.on=0;return None}return Some(if age<330.{(w(self.end,14.,10.,OPEN),[self.end[0]*3.,-1.2,0.1])}else{(rest,[self.end[0]*3.,-1.2,0.1])})}
    let d=dice?;let far=d[0].hypot(d[1]);let (go,dt)=match self.last{Some((p,t)) if now>t=>(sub3(d,p),(now-t) as f32/1000.),_=>([0.;3],0.016)};self.last=Some((d,now));let v=len3(go)/dt.max(0.004);
    if self.on==1{
       // they are being pushed to him, or still lie in the middle
       if far>0.80||v>2.2{self.still=0.;return None}
       if v<0.05{if self.still==0.{self.still=now}}else if d[2]<0.03{self.still=0.}
       if d[2]>0.03||self.still>0.&&now-self.still>90.{self.on=2;self.from=d}
       return Some((w([d[0],d[1]+0.035,0.075],-46.,10.,OPEN),d))
    }
    // his: up from the felt, back a little, and away
    if d[2]>self.from[2]{self.from=d}
    if v>1.4&&len3(sub3(d,self.from))>0.30||far>1.05{let u=mul3(go,1./len3(go).max(1e-4));self.on=3;self.still=now;let p=self.last.map_or(d,|_|sub3(d,mul3(go,0.5)));self.end=[p[0]+u[0]*0.05,p[1]+u[1]*0.05,(p[2]+0.05).max(0.30)];return Some((w(self.end,14.,10.,OPEN),d))}
    Some((w([d[0],d[1]+0.010,d[2]+0.010],-40.+60.*(d[2]/0.36).clamp(0.,1.),14.,PINCH),d))
 }
}
#[cfg(test)]
mod guest_tests{
 use super::*;use super::doll_tests::{bones,pass,TURN};use crate::figure;
 /// He sits: hips low, his arms before him on the edge of the table.
 fn sitting()->(Doll,Cast,figure::Hold,super::doll_tests::Bones,f32){
    let mut b=bones();b.rest[1].0[2]=0.70;b.rest[1].1=both(&turned([0.,0.,0.]),&b.rest[1].1);
    let who=0x5150_0070usize;let mut shake=3;let h=figure::Hold::take(who,1).unwrap();for _ in 0..3{pass(&b,who,&mut shake);}
    let (mut doll,cast,_)=cast(&h.pose().unwrap(),&b.parent,&b.ids).unwrap();doll.size(0.98);doll.stand(&([0.,0.50,0.],UNIT3),(0.,0.50));let drop=doll.sits();(doll,cast,h,b,drop)
 }
 #[test]fn his_chair_is_behind_the_middle_of_his_own_cloth(){
    let c=Cloth::of("05").unwrap();let foot=[71.428486,1.556004,7.03];let q=c.before(foot,-0.43633231);
    let (u,v,_)=q.own(foot);assert!(u.abs()<1e-4&&(v-SEAT).abs()<1e-4);
    // the middle of the table lies before him, the wager of the middle chair too, and what he gets is where it was
    let (u,v,_)=q.own(c.site(0.,0.,0.));assert!(v< -0.3&&u.abs()<0.12,"{u} {v}");
    let (_,w)=blackjack_anchors(false,3);let (u,v,z)=q.own(c.site(w.0,w.1,0.));assert!(u.abs()<0.12&&(-0.35..0.10).contains(&v)&&z.abs()<1e-4,"{u} {v}");
    let a=q.site(0.1,-0.2,0.03);let (u,v,z)=q.own(a);assert!((u-0.1).abs()<1e-4&&(v+0.2).abs()<1e-4&&(z-0.03).abs()<1e-4);
    assert!((q.heading(0.,-1.)+0.43633231).abs()<1e-3);
 }
 #[test]fn every_chair_has_its_bet_in_reach(){
    for (id,salon) in [("05",false),("06",false),("09",false),("12",false),("T02",true),("T04",true)]{for n in 1..=5u8{
       let m=crate::motions::mark(id.as_bytes(),n).unwrap();let c=Cloth::of(id).unwrap();let q=c.before(m.foot,m.yaw);
       let (h,w)=blackjack_anchors(salon,n);let (a,b)=(q.own(c.site(h.0,h.1,0.)),q.own(c.site(w.0,w.1,0.)));
       eprintln!("{id} {n}: cards {:.3} {:.3}, wager {:.3} {:.3}",a.0,a.1,b.0,b.1);
       assert!(a.0.abs()<0.30&&b.0.abs()<0.30&&(-0.45..0.25).contains(&a.1)&&(-0.45..0.25).contains(&b.1),"{id} {n} {a:?} {b:?}");
    }}
 }
 #[test]fn a_lying_hand_is_found_again(){
    for (arm,yaw,pitch,roll) in [(0,-20.,-25.,30.),(1,14.,-34.,12.),(1,-40.,10.,95.),(0,60.,-50.,-20.)]{
       let m=palm(arm,yaw,pitch,roll);let h=Hand::lying(arm,&m,[0.1,0.2,0.05],REST,1.);assert!((h.yaw-yaw).abs()<0.01&&(h.pitch-pitch).abs()<0.01&&(h.roll-roll).abs()<0.01,"{h:?}");
       let w=sub3(h.at,carry(&palm(arm,h.yaw,h.pitch,h.roll),tip_of(&hand_points(arm,&digits(arm,&REST),1.),REST.tip)));assert!(len3(sub3(w,[0.1,0.2,0.05]))<1e-5);
    }
 }
 #[test]fn he_lays_his_chips_where_they_belong(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());
    for did in [Did::Bet,Did::Tap,Did::Wave,Did::Take,Did::Knock,Did::Peek,Did::Fold,Did::Shove,Did::Draw,Did::Fetch,Did::Check,Did::Play,Did::Toss]{
       let (mut doll,cast,h,b,drop)=sitting();let sh=doll.shape().arms[1][1];let sh=[sh[0],sh[1],sh[2]-0.90];assert!((0.2..0.5).contains(&drop),"{drop}");assert!(h.parts(&cast.parts));
       let s=doll.shape();let read=doll.read();let size=(read.arm.0+read.arm.1)/0.5583;let top=0.90;
       // his own hands: on the edge of the table, as people sit there
       let edge=[Hand{at:[0.17,0.15,0.03],yaw:-30.,pitch:-12.,roll:20.,hold:REST},Hand{at:[-0.17,0.15,0.03],yaw:30.,pitch:-12.,roll:20.,hold:REST}];let _=(s,size);
       let mut own=Arms::new(edge,sh,read.arm.0+read.arm.1);assert!(own.beyond([-0.02,-0.16,0.012]).is_none(),"his own bet is in reach of {sh:?}");assert!(own.beyond([0.6,-0.8,0.01]).is_some());let mut p=Puppet::new(doll.bare(),read.at).seated(drop);let to=match did{Did::Fetch=>[0.06,-0.31,0.],Did::Check=>[-0.10,-0.08,0.],Did::Play=>[0.106,-0.052,0.016],Did::Toss=>[0.03,-0.31,0.],_=>[-0.02,-0.16,0.012]};let cards=[0.01,-0.03,0.];
       let mut sheet=vec![];let mut was:Option<[P3;2]>=None;let mut old:Option<[P3;2]>=None;let mut worst=(0f32,0f32);let mut landed=9f32;let mut rough=0f32;
       own.begin(did,to,cards,1000.);let mut t=1000f64;let mut last=None;
       while let Some(q)=own.stance(t){
          let k=p.step(&doll.read(),&q,top,0.016);doll.turns=Some(k.clone());cast.sheet(&k,&mut sheet);h.show(1.,&sheet,doll.step());assert!(sheet.iter().flatten().all(|x|x.is_finite()));
          let s=doll.shape();let now=[s.arms[0][3],s.arms[1][3]];let age=(t-1000.) as f32;
          // the arm does what it is told, once it is all his
          if age>520.{for a in 0..2{let e=len3(sub3(Doll::tip(&s,a,q.hands[a].hold.tip),add3(q.hands[a].at,[0.,0.,top])));if e>worst.0{worst=(e,age)}}}
          if did==Did::Bet&&(age-LAID).abs()<9.{landed=len3(sub3(Doll::tip(&s,1,PINCH.tip),add3(to,[0.,0.,top])))}
          if let (Some(a),Some(b))=(was,old){for i in 0..2{let j=len3(add3(sub3(now[i],mul3(a[i],2.)),b[i]));if age>330.{rough=rough.max(j)}}}
          if age>600.{for f in s.fingers.iter().flatten().flatten(){assert!(f[2]>top-0.004,"{did:?}: a finger is in the felt at {age}")}}
          old=was;was=Some(now);last=Some(q);t+=16.;assert!(t<9000.);
       }
       let q=last.unwrap();assert_eq!(q.hands,edge,"{did:?}: back where he had them");assert!(worst.0<0.012,"{did:?} is {:.1} mm off at {}",worst.0*1000.,worst.1);assert!(rough<0.016,"{did:?} jerks {:.1} mm",rough*1000.);
       if did==Did::Bet{assert!(landed<0.010,"{:.1} mm",landed*1000.)}
       eprintln!("{did:?}: off {:.1} mm, roughest {:.1} mm, over after {} ms",worst.0*1000.,rough*1000.,t-1000.);h.leave(9);let _=b;
    }
 }
 #[test]fn who_stands_at_a_wheel_has_its_rail_before_him(){
    for code in [b"07".as_slice(),b"08",b"T01"]{let id=std::str::from_utf8(code).unwrap();let code:&'static [u8]=crate::motions::mark(code,2).unwrap().id;let seat=crate::motions::mark(code,2).unwrap();let c=Cloth::of(id).unwrap();
       for off in [-0.10f32,0.,0.15]{let q=c.before(seat.foot,seat.yaw);let foot=q.site(0.3,SEAT-off,-c.top());let m=at_the_wheel(code,foot).unwrap();let p=Pad::at(id,&m).unwrap();
          // the same place of the rail, seen by both
          let (a,b)=(q.site(0.3,Pad::of(id,2).unwrap().edge(0.),0.),c.before(m.foot,m.yaw).site(0.,p.edge(0.),0.));assert!(len3(sub3(a,b))<0.004,"{id} {off}: {a:?} {b:?}");assert!((p.edge(0.)-Pad::of(id,2).unwrap().edge(0.)-off).abs()<0.004)}}
 }
 /// The padded edge before his chair is another one at every table, 35 mm high at the cards and 75 at the wheels: hand and forearm go over it, wherever it is.
 #[test]fn his_arms_go_over_every_padded_edge(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());let mut most=(0f32,String::new());
    for (table,chair,top) in [("05",3u8,0.90f32),("05",1,0.90),("05",5,0.90),("16",3,0.90),("13",1,0.895),("07",2,0.92),("07",4,0.92),("T01",4,0.92),("T04",5,0.90)]{let pad=*Pad::of(table,chair).unwrap();
     for did in [Did::Bet,Did::Tap,Did::Wave,Did::Take,Did::Draw,Did::Shove]{for lap in [false,true]{
       let (mut doll,cast,h,_b,drop)=sitting();let sh=doll.shape().arms[1][1];let sh=[sh[0],sh[1],sh[2]-top];assert!(h.parts(&cast.parts));let read=doll.read();
       // his own hands: on the leather, or on his knees
       let on=|u:f32|if lap{[u,pad.edge(u)+0.13,-0.20]}else{[u,pad.edge(u)-0.030,pad.high(u,pad.edge(u)-0.030)+0.030]};
       let edge=[Hand{at:on(0.17),yaw:-30.,pitch:-12.,roll:20.,hold:REST},Hand{at:on(-0.17),yaw:30.,pitch:-12.,roll:20.,hold:REST}];
       let mut own=Arms::new(edge,sh,read.arm.0+read.arm.1);own=own.at_edge(Some(pad));let mut p=Puppet::new(doll.bare(),read.at).seated(drop);p.pad=Some(pad);own.begin(did,[-0.02,-0.16,0.012],[0.01,-0.03,0.],1000.);let mut t=1000f64;let mut worst=(0f32,0f32,0);
       while let Some(q)=own.stance(t){let k=p.step(&doll.read(),&q,top,0.016);doll.turns=Some(k);let s=doll.shape();let age=(t-1000.) as f32;let down=|q:P3|[q[0],q[1],q[2]-top];
          // once the arms are all his
          if age>520.{for a in 0..2{let l=Limb3{elbow:down(s.arms[a][2]),wrist:down(s.arms[a][3]),fingers:std::array::from_fn(|k|std::array::from_fn(|i|down(s.fingers[a][k][i])))};let d=l.deep(&pad);if d>worst.0{worst=(d,age,a)}}}
          t+=16.;assert!(t<9000.);}
       let said=format!("{table}/{chair} {did:?} from his {}: {:.0} mm in the pad at {}, arm {}",if lap{"lap"}else{"rail"},worst.0*1000.,worst.1,worst.2);if worst.0>most.0{most=(worst.0,said.clone())}if worst.0>0.010{eprintln!("{said}")}h.leave(9);
    }}}
    assert!(most.0<0.022,"{}",most.1);
 }
 /// Whose hands are somewhere else when he has sat down gets them laid on the table: they come to lie there, in front of him, and nothing of his arms is in the padded edge.
 #[test]fn his_hands_are_laid_on_the_table(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());
    for (table,chair,top) in [("05",3u8,0.90f32),("05",1,0.90),("11",3,0.90),("11",5,0.90),("16",3,0.90),("16",1,0.90),("16",6,0.90),("13",1,0.895),("01",2,0.90),("T04",5,0.90)]{let Some(pad)=Pad::of(table,chair).copied() else{continue};
       let by=if table=="16"{let c=Cloth::of("16").unwrap();let m=crate::motions::mark(b"16",chair).unwrap();let q=c.before(m.foot,m.yaw);aside16(chair,&|p|q.own(c.site(p.0,p.1,0.)).0)}else{[0.165;2]};
       let (mut doll,cast,h,_b,drop)=sitting();assert!(h.parts(&cast.parts));let read=doll.read();let to=[laid_at(0,&pad,by[0]),laid_at(1,&pad,by[1])];
       let mut p=Puppet::new(doll.bare(),read.at).seated(drop);p.pad=Some(pad);let mut last=0f32;
       for i in 0..220{let k=p.step(&doll.read(),&Stance{hands:to,soon:to,..at_rest()},top,0.016);doll.turns=Some(k);if i<120{continue}let s=doll.shape();let down=|q:P3|[q[0],q[1],q[2]-top];
          for a in 0..2{last=last.max(len3(sub3(Doll::tip(&s,a,to[a].hold.tip),add3(to[a].at,[0.,0.,top]))));let l=Limb3{elbow:down(s.arms[a][2]),wrist:down(s.arms[a][3]),fingers:std::array::from_fn(|k|std::array::from_fn(|i|down(s.fingers[a][k][i])))};let d=l.deep(&pad);assert!(d<0.022,"{table}/{chair}: {:.0} mm in the edge",d*1000.);
             assert!(l.wrist[1]>to[a].at[1]+0.08&&l.wrist[2]<0.130&&l.elbow[1]>l.wrist[1]&&(l.elbow[0]-l.wrist[0])*if a==0{1.}else{-1.}>if by[a]>0.25{-0.03}else{0.},"{table}/{chair}: {l:?}")}}
       eprintln!("{table}/{chair}: his hands lie {:.0} mm from where they should",last*1000.);assert!(last<0.030,"{table}/{chair}: {last}");h.leave(9);
    }
 }
 /// Table 16: everything he does there is in reach of his hand, or his hand goes as far as it can.
 #[test]fn at_the_ultimate_table_everything_lies_before_him(){
    let c=Cloth::of("16").unwrap();
    for n in 1..=6u8{let m=crate::motions::mark(b"16",n).unwrap();let q=c.before(m.foot,m.yaw);let own=|p:Point|{let (a,b,_)=q.own(c.site(p.0,p.1,0.));(a,b)};
       let s=moves51::uth_seat(n);let p=moves51::PRINTS[n as usize-1];let l:Vec<(f32,f32)>=p.iter().chain(s.iter()).map(|&x|own(x)).collect();
       eprintln!("{n}: ante {:.2?} blind {:.2?} trips {:.2?} play {:.2?} | cards {:.2?} {:.2?} come {:.2?} under {:.2?} thrown {:.2?} chips {:.2?} tap {:.2?}",l[0],l[1],l[2],l[3],l[4],l[5],l[6],l[7],l[8],l[11],l[12]);
       // his cards, his bets and his chips before him, the cards right of Play as he sees it (his left is +)
       assert!(l[..6].iter().all(|a|a.0.abs()<0.34&&(-0.45..0.30).contains(&a.1)),"{n}");assert!(own(p[3]).0>own(s[0]).0&&own(s[0]).0>own(s[1]).0,"{n}: the cards are not right of Play");
       // thrown away they lie beyond Trips, from him
       assert!(own(s[4]).1<own(p[2]).1-0.03,"{n}");
    }
 }
 /// 31 December 2026: his right hand lay on his cards there.
 #[test]fn at_the_ultimate_table_his_hands_lie_beside_everything(){
    let c=Cloth::of("16").unwrap();
    for n in 1..=6u8{let m=crate::motions::mark(b"16",n).unwrap();let pad=Pad::of("16",n).unwrap();let q=c.before(m.foot,m.yaw);let own=|p:Point|{let (a,b,_)=q.own(c.site(p.0,p.1,0.));(a,b)};
       let by=aside16(n,&|p|own(p).0);let hands=[laid_at(0,pad,by[0]),laid_at(1,pad,by[1])];let s=moves51::uth_seat(n);let p=moves51::PRINTS[n as usize-1];eprintln!("{n}: left {:.3} right {:.3}",hands[0].at[0],hands[1].at[0]);
       // two cards (32 mm to either side), the ring for Play (40), his chips (22); a hand is 45 mm wide to either side of its middle finger
       for (at,half) in [(own(s[0]),0.032f32),(own(s[1]),0.032),(own(p[3]),0.040),(own(s[8]),0.022)]{for h in &hands{assert!((h.at[0]-at.0).abs()>half+0.045,"{n}: a hand at {:.3} on what lies at {:.3}",h.at[0],at.0);}}
       assert!(by.iter().all(|b|(0.13..0.33).contains(b)),"{n}: {by:?}");
    }
 }
 #[test]fn at_every_place_of_the_rail_the_table_is_before_him(){
    let c=Cloth::of("04").unwrap();
    for (n,u,v) in moves51::SHOOTERS{let m=at_the_rail(n).unwrap();let q=c.before(m.foot,m.yaw);let (a,b,_)=q.own(m.foot);assert!(a.abs()<1e-3&&(b-SEAT).abs()<1e-3,"{n}");let (x,y,z)=c.own(m.foot);assert!((x-u).hypot(y-v)<0.17&&(z+c.top()).abs()<1e-3);
       let (x,y,_)=c.own(q.site(0.,-0.10,0.));assert!((x.abs()+y.abs())<(u.abs()+v.abs())-0.3,"{n}: {x} {y} from {u} {v}");}
    assert!(at_the_rail(77).is_none());
 }
 #[test]fn he_bends_over_the_rail_and_lays_his_chips_on_the_line(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());let b=bones();let who=0x5150_0090usize;let mut shake=3;let h=figure::Hold::take(who,1).unwrap();for _ in 0..3{pass(&b,who,&mut shake);}
    let cloth=Cloth::of("04").unwrap();let m=at_the_rail(7).unwrap();let own_=cloth.before(m.foot,m.yaw);
    // the pass line, don't pass and the field
    for (spot,most) in [((-0.52f32,-0.4647f32),0.04f32),((-0.52,-0.352),0.04),((-0.52,-0.278),0.08)]{
       let (mut doll,cast,_)=cast(&h.pose().unwrap(),&b.parent,&b.ids).unwrap();doll.size(1.02);doll.stand(&([0.,SEAT,0.],UNIT3),(0.,SEAT));let drop=doll.sits();assert!(drop.abs()<0.1,"{drop}");
       let top=0.711;let s=doll.shape();let bare=doll.bare();let r=doll.read();let size=(r.arm.0+r.arm.1)/0.5583;let hand=|a:usize|{let mut w=s.arms[a][3];w[2]-=top;Hand::lying(a,&s.limb[a][3],w,natural(a,&bare[a]),size)};let sh=s.arms[1][1];
       let mut own=Arms::new([hand(0),hand(1)],[sh[0],sh[1],sh[2]-top],r.arm.0+r.arm.1).at_rail(0.30);let mut p=Puppet::new(doll.bare(),r.at).seated(drop);p.rail=0.30;
       let (x,y,_)=own_.own(cloth.site(spot.0,spot.1,0.));let to=[x,y,0.012];let far=own.beyond(to);
       let to=far.unwrap_or(to);own.begin(Did::Bet,to,[0.;3],1000.);let lead=own.now.as_ref().unwrap().lead;let mut t=1000f64;let mut landed=9f32;let mut bent=0f32;let mut low=9f32;
       while let Some(q)=own.stance(t){let k=p.step(&doll.read(),&q,top,0.016);bent=bent.max(p.back().lean);doll.turns=Some(k);let d=doll.shape();
          let e=len3(sub3(Doll::tip(&d,1,q.hands[1].hold.tip),add3(to,[0.,0.,top])));if (t-1000.-1.7*(LAID+lead) as f64).abs()<40.{landed=landed.min(e)}
          if t>1500.{for f in d.fingers[1].iter().flatten(){if (0.255..0.47).contains(&f[1]){low=low.min(f[2]-top)}}}t+=16.;}
       eprintln!("he bends {bent:.0} degrees for {x:.2} {y:.2} (too far: {}), his chips land {:.0} mm off, his hand passes the rail at {low:.2}",far.is_some(),landed*1000.);assert!(landed<most,"{landed}");assert!(bent<37.,"{bent}");drop_(cast.parts.len());
    }h.leave(9);
 }
 fn drop_(_:usize){}
 #[test]fn his_own_way_to_hold_his_fingers_is_found(){
    for arm in 0..2{for h in [REST,FLAT,PINCH,POINT]{let q=natural(arm,&digits(arm,&h));for (a,b) in q.curl.iter().flatten().zip(h.curl.iter().flatten()){assert!((a-b).abs()<0.05,"{q:?} {h:?}")}for (a,b) in q.thumb.iter().zip(&h.thumb){assert!((a-b).abs()<0.05,"thumb {q:?} {h:?}")}}}
 }
 #[test]fn the_dice_leave_his_hand(){
    // the scene's own way of the dice, as somebody at the rail before (-0.52,-1.118) sees it
    let rest=Hand{at:[-0.24,0.52,0.10],yaw:0.,pitch:-80.,roll:80.,hold:REST};let mut t=Toss::default();assert!(t.step(Some([0.;3]),rest,0.).is_none());t.ask(0.);let mut states=vec![];let mut near=9f32;let mut let_go=0.;
    let way=|a:P3,b:P3,x:f32|->P3{let k=swing(x);std::array::from_fn(|i|a[i]+(b[i]-a[i])*k)};
    let (mid,front,launch,wall)=([-0.52,-0.79+0.0,0.0096],[0.,-0.07,0.0096],[0.,0.055,0.36],[-1.95,-1.10,0.126]);
    for n in 0..420{let ms=n as f32*16.;let d=if ms<2260.{mid}else if ms<3680.{way(mid,front,(ms-2260.)/1420.)}else if ms<4250.{way(front,launch,(ms-3680.)/570.)}else if ms<5000.{way(launch,wall,(ms-4250.)/750.)}else{wall};
       let h=t.step(Some(d),rest,ms as f64);if states.last()!=Some(&t.on){states.push(t.on);if t.on==3{let_go=ms}}
       if (3750.0..4250.).contains(&ms){near=near.min(9.);let q=h.expect("his hand is at them").0.at;assert!(len3(sub3(q,d))<0.05,"{q:?} {d:?} at {ms}")}
       if ms<2200.{assert!(h.is_none())}}
    assert_eq!(states,[1,2,3,0]);assert!((4300.0..4700.).contains(&let_go),"{let_go}");
 }
 #[test]fn at_the_rail_his_hand_goes_over_it(){
    // his hands lie on the pad of the rail, as the game's own way to stand at a counter has them
    let rest=[Hand{at:[0.25,0.40,0.33],yaw:0.,pitch:-20.,roll:10.,hold:REST},Hand{at:[-0.25,0.40,0.33],yaw:0.,pitch:-20.,roll:10.,hold:REST}];
    let mut o=Arms::new(rest,[-0.19,0.60,0.72],0.55).at_rail(0.30);o.begin(Did::Bet,[0.02,0.03,0.012],[0.;3],0.);let mut t=0.;let mut over=false;
    while let Some(q)=o.stance(t){let h=q.hands[1].at;if (0.262..0.47).contains(&h[1]){assert!(h[2]>0.30,"through the rail at {t}: {h:?}");over=true}t+=8.}assert!(over);
    // over his chips he closes his fingers before he lifts them: the hand is there for a tenth of a second and more
    let mut o=Arms::new(rest,[-0.19,0.60,0.72],0.55).at_rail(0.30);o.begin(Did::Bet,[0.02,0.03,0.012],[0.;3],0.);let heap=o.heap();
    let near=(0..400).filter(|k|o.stance(*k as f64*8.).is_some_and(|q|len3(sub3(q.hands[1].at,heap))<0.012)).count();assert!(near>=14,"{near} pictures of 8 ms at his chips");
 }
 #[test]fn his_chips_stand_in_the_grooves_of_the_rail_before_him(){
    let c=Cloth::of("04").unwrap();let rest=[Hand{at:[0.25,0.55,0.08],yaw:0.,pitch:-80.,roll:80.,hold:REST},Hand{at:[-0.25,0.55,0.08],yaw:0.,pitch:-80.,roll:80.,hold:REST}];
    for (n,_,_) in moves51::SHOOTERS{
       let mut out=vec![];rail_chips(n,&mut out);assert!(out.len()>=4,"{n}");let m=at_the_rail(n).unwrap();let own=c.before(m.foot,m.yaw);
       let mut keys:Vec<u32>=out.iter().map(|p|p.key).collect();keys.sort();keys.dedup();assert_eq!(keys.len(),out.len(),"every piece has a number of its own");
       for p in &out{let (u,v,z)=own.own(p.at);
          // on edge, in a groove, between his hands
          assert!((p.turn[0].abs()-std::f32::consts::FRAC_PI_2).abs()<1e-3&&p.turn[1].abs()<1e-3,"{n} {:?}",p.turn);
          assert!(GROOVES.iter().any(|g|(v-g).abs()<1e-3)&&(-0.14..0.02).contains(&u)&&(z-(GROOVE_FLOOR+0.0195)).abs()<1e-3,"{n}: {u} {v} {z}");}
    }
    // the hand that takes the chips of a bet closes on the near row, at their top
    let h=Arms::new(rest,[-0.19,0.60,0.72],0.55).at_rail(0.30).heap();assert!((h[1]-GROOVES[0]).abs()<1e-3&&h[2]>GROOVE_FLOOR+0.039&&h[2]<GROOVE_FLOOR+0.050,"{h:?}");
    // on the long sides the grooves are where the table's model has them: 0.179 and 0.134 inside its outline, which is 0.803 from its middle
    let mut out=vec![];rail_chips(7,&mut out);let (_,v,z)=c.own(out[0].at);assert!((v.abs()-(0.803-0.179)).abs()<0.004&&(z-0.2825).abs()<0.002,"{v} {z}");
    let (_,v,_)=c.own(out.last().unwrap().at);assert!((v.abs()-(0.803-0.1338)).abs()<0.004,"{v}");
 }
 #[test]fn who_sits_at_a_wheel_has_numbers_in_reach(){
    for (table,spots) in [("07",resort_games::roulette::SPOT_COUNT),("08",resort_games::roulette::SPOT_COUNT),("T01",resort_games::single::SPOT_COUNT)]{for chair in 1..=4u8{
       let l=in_reach(table,chair,spots);let c=Cloth::of(table).unwrap();let m=crate::motions::mark(table.as_bytes(),chair).unwrap();let own=c.before(m.foot,m.yaw);
       eprintln!("{table}/{chair}: {} places: {}",l.len(),l.iter().take(60).map(|&k|{let (u,v)=cell(k,spots).unwrap();let (a,b,_)=own.own(c.site(u,v,0.));format!("{k}({a:.2},{b:.2})")}).collect::<Vec<_>>().join(" "));
       if chair>1{assert!(l.len()>=3,"{table}/{chair}: {l:?}")}
    }}
 }
 /// Whoever sits at a wheel lays his bets on what he reaches (`in_reach`, demo.rs), some of them with two chips. Nothing of his arms may fly.
 #[test]fn at_the_wheel_his_arm_goes_calmly_from_bet_to_bet(){
    let _turn=TURN.lock().unwrap_or_else(|e|e.into_inner());let mut dice=0x1234_5678_9ABC_DEFFu64;let mut roll=move|n:u32|{dice^=dice<<13;dice^=dice>>7;dice^=dice<<17;((dice>>24) as u32)%n.max(1)};let mut most=(0f32,String::new());
    for (table,chair) in [("07",4u8),("08",4),("08",3),("08",2)]{for round in 0..6{
       let pad=*Pad::of(table,chair).unwrap();let c=Cloth::of(table).unwrap();let m=crate::motions::mark(table.as_bytes(),chair).unwrap();let own=c.before(m.foot,m.yaw);let top=c.top();
       let (mut doll,cast,h,_b,drop)=sitting();let sh=doll.shape().arms[1][1];let sh=[sh[0],sh[1],sh[2]-top];assert!(h.parts(&cast.parts));let read=doll.read();
       let on=|u:f32|[u,pad.edge(u)-0.030,pad.high(u,pad.edge(u)-0.030)+0.030];let edge=[Hand{at:on(0.17),yaw:-30.,pitch:-12.,roll:20.,hold:REST},Hand{at:on(-0.17),yaw:30.,pitch:-12.,roll:20.,hold:REST}];
       let mut arms=Arms::new(edge,sh,read.arm.0+read.arm.1).at_edge(Some(pad));let mut p=Puppet::new(doll.bare(),read.at).seated(drop);p.pad=Some(pad);
       // his slip: numbers, chips on each, when
       let mut ask:Vec<(f64,P3,usize,bool)>=vec![];let mut t0=1000f64;for _ in 0..2+roll(4){let near=in_reach(table,chair,resort_games::roulette::SPOT_COUNT);let k=near[roll(near.len() as u32) as usize];let (u,v)=cell(k,resort_games::roulette::SPOT_COUNT).unwrap();let n=1+roll(2);for i in 0..n{
          let (a,b,_)=own.own(c.site(u,v,0.));let to=if (a.hypot(b+0.10))<0.95&&b> -0.95{[a,b,0.006+0.0033*(i as f32+1.)]}else{[0.,-0.045,0.016]};ask.push((t0,to,k,i>0));t0+=if i+1<n{430.+roll(200) as f64}else{2100.+roll(1200) as f64}}}
       let mut was:Option<[P3;4]>=None;let mut t=1000f64;let mut worst=[(0f32,0f64,0usize);4];let mut now_at=0usize;let mut clamped=vec![];
       while t<t0+1500.{
          if let Some(q)=ask.first().copied().filter(|q|q.0<=t){ask.remove(0);let to=match arms.beyond(q.1){Some(b)=>{clamped.push(q.2);b},None=>q.1};arms.begin(Did::Bet,to,[0.,-0.20,0.],t);now_at=q.2}
          let q=arms.stance(t).unwrap_or(Stance{hands:arms.rest,soon:arms.rest,..at_rest()});let k=p.step(&doll.read(),&q,top,0.016);doll.turns=Some(k);let s=doll.shape();let is=[s.arms[1][3],s.arms[1][2],s.arms[0][3],s.arms[0][2]];
          if let Some(w)=was.filter(|_|t>1600.){for i in 0..4{let v=len3(sub3(is[i],w[i]))/0.016;if v>worst[i].0{worst[i]=(v,t-1000.,now_at)}}}was=Some(is);t+=16.}
       let said=format!("{table}/{chair} round {round}: right wrist {:.1} m/s at {:.0} (cell {}), elbow {:.1} at {:.0} (cell {}); left wrist {:.1}, elbow {:.1}; out of reach {clamped:?}",worst[0].0,worst[0].1,worst[0].2,worst[1].0,worst[1].1,worst[1].2,worst[2].0,worst[3].0);eprintln!("{said}");let w=worst.iter().map(|w|w.0).fold(0f32,f32::max);if w>most.0{most=(w,said)}h.leave(9);
    }}
    assert!(most.0<2.3,"{}",most.1);
 }
 #[test]fn chips_go_with_his_fingers_and_stay_where_he_put_them(){
    let edge=[Hand{at:[0.17,0.15,0.03],yaw:-30.,pitch:-12.,roll:20.,hold:REST},Hand{at:[-0.17,0.15,0.03],yaw:30.,pitch:-12.,roll:20.,hold:REST}];let mut o=Arms::new(edge,[-0.2,0.4,0.4],0.55);let to=[-0.02,-0.16,0.012];
    o.begin(Did::Bet,to,[0.;3],0.);let mut was:Option<P3>=None;
    for n in 0..80{let t=n as f64*16.;let tip=o.stance(t).unwrap().hands[1].at;match o.carries(t,tip){Some(by)=>{if let Some(w)=was{assert!(len3(sub3(by,w))<0.055,"a jump of {:.0} mm at {t}",len3(sub3(by,w))*1000.)}was=Some(by)}None=>{if let Some(w)=was{assert!(len3(w)<0.012,"they fall {:.0} mm at {t}",len3(w)*1000.);was=None}}}}
    // one more on the same place: his hand does not go home first
    let mut o=Arms::new(edge,[-0.2,0.4,0.4],0.55);o.begin(Did::Bet,to,[0.;3],0.);let there=(LAID+o.now.as_ref().unwrap().lead) as f64;o.begin(Did::Bet,to,[0.;3],there+50.);assert!(o.stance(there+50.).unwrap().hands[1].at[1]<0.02&&o.now.as_ref().unwrap().lead==0.);
    // and a bet on another place starts where his hand is: he fetches the chips, nothing jumps
    let t0=there+300.;let was=o.stance(t0).unwrap().hands[1].at;o.begin(Did::Bet,[0.2,-0.3,0.01],[0.;3],t0);let is=o.stance(t0).unwrap().hands[1].at;assert!(len3(sub3(was,is))<0.002,"{was:?} {is:?}");
    let d=o.now.as_ref().unwrap();let (lead,end)=(d.lead,d.end);assert!((0.0..=LEAD_MOST).contains(&lead)&&o.stance(t0+(lead+GRASP) as f64).unwrap().hands[1].at[1]>0.05);assert!(o.at_work(t0+(lead+end) as f64)&&!o.at_work(t0+(lead+end+LINGER) as f64+20.));
    // nobody's hand flies: from his chin to his cards and back
    let high=[Hand{at:[0.10,0.22,0.36],..edge[0]},Hand{at:[-0.10,0.22,0.36],..edge[1]}];for did in [Did::Tap,Did::Wave,Did::Bet,Did::Knock,Did::Fold,Did::Check]{let mut o=Arms::new(high,[-0.2,0.4,0.4],0.55);o.begin(did,to,[0.,-0.20,0.],0.);let mut was=high[1].at;let mut most=0f32;for n in 1..200{let t=n as f64*8.;let Some(q)=o.stance(t) else{break};let v=len3(sub3(q.hands[1].at,was))/0.008;was=q.hands[1].at;most=most.max(v)}eprintln!("{did:?}: at most {most:.1} m/s, over after {:.0} ms",{let d=o.now.as_ref().unwrap();d.lead+d.end});assert!(most<2.6,"{did:?} {most}")}
    // what he won comes to him and stays there
    let mut o=Arms::new(edge,[-0.2,0.4,0.4],0.55);o.begin(Did::Draw,to,[0.;3],0.);assert!(o.draws(100.,[0.;3]).is_none());let a=o.draws(1100.,[0.;3]).unwrap();assert!(a[1]>0.2&&a[2]==0.);
 }
}

/// A glance between nearby points, with a quiet pause at each. All timings
/// are in game milliseconds. The cycle divides the full timer range.
fn glance_cycle(now:u32,a:P3,b:P3,c:P3)->P3{
    let t=(now&16383) as f32;
    let mut gaze=a;
    for (start,span,target) in [
        (1840.,640.,b),(3690.,780.,a),(6570.,860.,c),
        (8800.,690.,b),(11340.,790.,a),(13780.,630.,b),(14960.,710.,a)
    ]{
        if t<start{break}
        let w=swing((t-start)/span);
        gaze=std::array::from_fn(|i|gaze[i]+(target[i]-gaze[i])*w);
    }
    gaze
}
/// The betting player, their stack and the next spot on the arc. The
/// interaction, timing and both of the dealer's hands are unchanged.
fn bj_wait_look(real:u32,chair:u8,guest:P3,ring:P3)->P3{
    let near=[ring[0],ring[1],0.028];
    let off=[(ring[0]*0.55+if chair<=3{0.29}else{-0.29}).clamp(-0.55,0.55),-0.135,0.075];
    glance_cycle(real.wrapping_add(1187*chair as u32),guest,near,off)
}
#[cfg(test)]
mod tour_waiting{
    use super::*;
    #[test]
    fn blackjack_waiting_look_cannot_snap(){
        for salon in [false,true]{
            for chair in 1u8..=5{
                let (hand,wager)=seat_cards(salon,chair);
                let up=unit((hand.0-wager.0,hand.1-wager.1));
                let ring=[wager.0+up.0*0.027,wager.1+up.1*0.027,0.];
                let player=[ring[0]-0.36*up.0,ring[1]-0.36*up.1,0.44];
                let mut old=bj_wait_look(u32::MAX,chair,player,ring);
                let mut widest=0f32;
                for t in 0..=16384{
                    let p=bj_wait_look(t,chair,player,ring);
                    assert!(len3(sub3(p,old))<0.006,"{salon} {chair} {t}");
                    widest=widest.max(len3(sub3(p,player)));
                    old=p;
                }
                assert!(widest>0.50);
            }
        }
    }
}

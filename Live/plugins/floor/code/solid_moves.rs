// How the dealer works, taken from a dealer of ten years at his table (video of 15 Dec 2026, his hands followed picture by
// picture): a card about every 0.77 s. The left hand rests on the next card at the shoe. It drags the card out, the thumb goes
// under it, the card hangs from the fingers and swings over to the right hand, and the left one is back at the shoe while the
// right one is still laying the card down. The dealer's own cards and those of the seat beside the shoe the left hand lays by
// itself. Whose turn it is he shows with a finger that lies on the felt just short of the cards.
// Times are real milliseconds, places the cloth's metres (u to the dealer's left, v toward him, height over the cloth).
/// The shoe of a table: the middle of the next card, the way out of the mouth, and the card's long side.
#[derive(Clone,Copy)]
struct Shoe{at:P3,out:P3}
fn shoe(salon:bool)->Shoe{let (u,v)=if salon{(0.4952,0.2482)}else{(0.5752,0.2582)};Shoe{at:[u,v,0.0302],out:[-0.4695,-0.8829,0.]}}
impl Shoe{fn long(&self)->P3{[-self.out[1],self.out[0],0.]}}
/// How high the table's own things stand at a place: the shoe with its sloping back and its lip, the chips in the rack, the
/// discard holder. No hand goes into any of them.
pub fn stands(salon:bool,u:f32,v:f32)->f32{
 // the height falls off over the last two centimetres round a thing, so that a hand glides over its edge
 let edge=|out:f32|1.-swing((out/0.020).clamp(0.,1.));let out=|p:f32,half:f32|(p.abs()-half).max(0.);
 let s=shoe(salon);let q=[u-s.at[0],v-s.at[1],0.];let y=dot3(q,s.out)+0.138;let x=dot3(q,s.long());
 let back=if y<=0.112{0.129-0.083*((y+0.128)/0.245).clamp(0.,1.)}else{blend(0.0474,0.0305,swing((y-0.112)/0.014))};
 let a=back*edge(out(x,0.071).hypot((y-0.153).max(-0.153-y).max(0.)));
 let b=0.0235*edge(out(u,0.297).hypot((v-0.496).max(0.318-v).max(0.)));
 let (hu,hv)=if salon{(-0.575,0.372)}else{(-0.600,0.370)};let (c,d)=(u-hu,v-hv);let (p,q)=(c*0.9135+d*0.4067,d*0.9135-c*0.4067);
 a.max(b).max(0.098*edge(out(p,0.056).hypot(out(q,0.052))))
}
/// One hand at a moment: where its working point is, where the fingers point (degrees to his left of straight ahead, up), its
/// roll (0 palm down, 90 thumb up) and how the fingers are held.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hand{pub at:P3,pub yaw:f32,pub pitch:f32,pub roll:f32,pub hold:Hold}
pub const CHANNELS:usize=26;
impl Hand{
 pub fn flat(&self)->[f32;CHANNELS]{
    let mut a=[0.;CHANNELS];a[..3].copy_from_slice(&self.at);a[3]=self.yaw;a[4]=self.pitch;a[5]=self.roll;
    for k in 0..4{a[6+3*k..9+3*k].copy_from_slice(&self.hold.curl[k])}
    a[18..23].copy_from_slice(&self.hold.thumb);a[23..26].copy_from_slice(&self.hold.tip);a
 }
 pub fn of(a:&[f32;CHANNELS])->Self{
    Hand{at:[a[0],a[1],a[2]],yaw:a[3],pitch:a[4],roll:a[5],hold:Hold{curl:std::array::from_fn(|k|[a[6+3*k],a[7+3*k],a[8+3*k]]),thumb:[a[18],a[19],a[20],a[21],a[22]],tip:[a[23],a[24],a[25]]}}
 }
 fn with(mut self,hold:Hold)->Self{self.hold=held_as(hold);self}
 fn moved(mut self,by:P3)->Self{self.at=add3(self.at,by);self}
}
/// Where the elbow is, roughly, when a hand works at a place: a hand points away from its elbow.
fn plain(arm:usize,at:P3,more:f32)->f32{let e=if arm==0{(0.31,0.63)}else{(-0.31,0.63)};(at[0]-e.0).atan2((e.1-at[1]).max(0.05)).to_degrees()*0.86+more}
fn hand(arm:usize,at:P3,more:f32,pitch:f32,roll:f32,hold:Hold)->Hand{Hand{at,yaw:plain(arm,at,more),pitch,roll,hold:held_as(hold)}}
/// A place where a hand stays for a while, out of the list of such places: u, v, height, more yaw, pitch, roll.
fn stay(name:&str,arm:usize,own:[f32;6],hold:Hold)->Hand{let n=hand_as(name,own);hand(arm,[n[0],n[1],n[2]],n[3],n[4],n[5],hold)}
/// Slow, fast, slow, the way a hand travels.
pub fn swing(x:f32)->f32{let x=x.clamp(0.,1.);x*x*x*(10.-15.*x+6.*x*x)}
#[derive(Clone,Copy,Debug)]
struct Mark{t:f32,h:Hand,stop:bool,lift:f32,/** at rest: it goes wherever he goes */rest:bool}
/// A hand's way through the marks: it rests at a stop and passes the others without slowing down.
#[derive(Clone,Debug,Default)]
struct Track(Vec<Mark>);
impl Track{
 fn stop(&mut self,t:f32,h:Hand,lift:f32){self.push(t,h,true,lift)}
 fn past(&mut self,t:f32,h:Hand){self.push(t,h,false,0.)}
 fn push(&mut self,t:f32,h:Hand,stop:bool,lift:f32){
    // a mark that comes before the last one is out of time: the hand has something newer to do
    while self.0.last().is_some_and(|m|m.t>=t-1.){self.0.pop();}
    self.0.push(Mark{t,h,stop,lift,rest:false})
 }
 /// Like a stop, at a place beside his body, which he takes along when he walks.
 fn home(&mut self,t:f32,h:Hand,lift:f32){self.stop(t,h,lift);if let Some(m)=self.0.last_mut(){m.rest=true}}
 /// How much of the hand is at rest at a moment: 0 it works, 1 it goes along with him.
 fn idle(&self,t:f32)->f32{
    let m=&self.0;let of=|b:bool|if b{1.}else{0.};let i=m.iter().position(|q|q.t>t);
    match i{None=>m.last().map_or(0.,|q|of(q.rest)),Some(0)=>of(m[0].rest),Some(i)=>{let (a,b)=(&m[i-1],&m[i]);blend(of(a.rest),of(b.rest),swing((t-a.t)/(b.t-a.t)))}}
 }
 fn at(&self,t:f32)->Option<Hand>{
    let m=&self.0;let i=m.iter().position(|q|q.t>t);
    let i=match i{None=>return m.last().map(|q|q.h),Some(0)=>return m.first().map(|q|q.h),Some(i)=>i-1};
    let (a,b)=(&m[i],&m[i+1]);let long=b.t-a.t;let s=((t-a.t)/long).clamp(0.,1.);
    let (p,q)=(a.h.flat(),b.h.flat());
    let speed=|k:usize,c:usize|->f32{if m[k].stop||k==0||k+1==m.len(){0.}else{(m[k+1].h.flat()[c]-m[k-1].h.flat()[c])/(m[k+1].t-m[k-1].t)*long}};
    let mut o=[0.;CHANNELS];
    for c in 0..CHANNELS{
       let (v0,v1)=(speed(i,c),speed(i+1,c));let r=q[c]-p[c]-v0;let d=v1-v0;
       o[c]=p[c]+v0*s+s*s*s*((10.*r-4.*d)+s*((-15.*r+7.*d)+s*(6.*r-3.*d)));
    }
    let up=16.*s*s*(1.-s)*(1.-s);o[2]+=b.lift*up;
    Some(Hand::of(&o))
 }
}
/// Who lays a card: the right hand after the pass, the left one turning it over, the left one face down.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
enum Way{Right,Left,Under}
/// A card that comes out of the shoe: where it goes, which way its top points there, when it leaves the mouth.
#[derive(Clone,Copy,Debug)]
struct Dealt{key:u32,to:P3,up:P3,card:u8,t:f32,way:Way}
const OUT:f32=95.;const HANG:f32=155.;const OVER:f32=225.;const GRAB:f32=275.;const LEAVE:f32=285.;const PRESS:f32=60.;
/// The two ends of a card where the fingers hold it, from its middle.
const END:f32=0.030;
impl Dealt{
 /// The time from the shoe until the card touches the felt.
 fn land(&self,s:&Shoe)->f32{match self.way{
    Way::Right=>LEAVE+265.+235.*len3(sub3(self.to,pass(s).0)),
    _=>HANG+165.+300.*len3(sub3(self.to,[0.42,0.235,0.])).min(0.55),
 }}
 fn done(&self,s:&Shoe)->f32{self.land(s)+PRESS}
}
/// The left hand where it gives the card away, and the way the card points from there to the right hand.
fn pass(s:&Shoe)->(P3,P3){([s.at[0]-0.262,0.285,0.122],norm3([-0.80,-0.10,-0.56]))}
fn cover(s:&Shoe)->Hand{let n=hand_as("cover",[0.014,0.,0.010,30.,-20.,-4.]);let p=add3(add3(s.at,mul3(s.out,n[0])),mul3(s.long(),n[1]));Hand{at:[p[0],p[1],s.at[2]+n[2]],yaw:n[3],pitch:n[4],roll:n[5],hold:held_as(COVER)}}
/// Over the shoe's mouth, on the way down to the next card.
fn above(h:Hand)->Hand{h.moved([-0.034,-0.030,0.052])}
/// The right hand rests loosely closed beside the chip rack.
fn by_rack()->Hand{stay("rack",1,[-0.352,0.372,0.012,-4.,-24.,14.],REST)}
/// The right hand between two cards: open in front of the rack, or out of the way when the left one lays the dealer's own.
fn ready(aside:bool)->Hand{if aside{stay("aside",1,[-0.255,0.335,0.020,0.,-22.,12.],REST)}else{stay("ready",1,[0.050,0.300,0.058,4.,-14.,6.],OPEN)}}
/// His finger lies on the felt just short of the cards of the hand in play.
fn pointing(arm:usize,cards:P3,up:P3)->Hand{
 let n=hand_as("point",[0.070,0.040,0.0085,6.,-37.,52.]);let p=add3(cards,mul3(up,0.0445+n[0]));let m=if arm==0{n[1]}else{-n[1]};
 hand(arm,[p[0]+up[1]*m,p[1]-up[0]*m,n[2]],if arm==0{-n[3]}else{n[3]},n[4],n[5],POINT)
}
/// A card's axes: `top` the way its long side points, `face` the way its face looks.
fn facing(top:P3,face:P3)->M3{let y=norm3(top);let z=square(face,y);[cross3(y,z),y,z]}
/// What both hands do with the cards that come out of the shoe. `home`: where the right hand was, `after`: what both do then.
fn deal_tracks(s:&Shoe,cards:&[Dealt],home:Hand,after:[Hand;2])->[Track;2]{
 let mut l=Track::default();let mut r=Track::default();let over=cover(s);let (give,to)=pass(s);
 let Some(first)=cards.first() else{l.stop(0.,after[0],0.);r.stop(0.,after[1],0.);return [l,r]};
 // from another guest far out on his right that hand sets out a little earlier
 let many=cards.iter().any(|c|c.key>=0x300);let far=if many&&first.way==Way::Right{len3(sub3(home.at,give))}else{0.};l.stop(first.t-420.,after[0],0.);r.stop(first.t-230.-((far-0.75)*620.).max(0.),home,0.);
 for (i,c) in cards.iter().enumerate(){
    let t=c.t;let next=cards.get(i+1).map(|n|n.t);
    // ---- the left hand
    l.stop(t-25.,over,0.);
    let out=add3(s.at,mul3(s.out,0.070));let near=sub3(out,mul3(s.long(),END+0.004));
    let pull=hand(0,[near[0],near[1],0.024],4.,-20.,12.,PINCH);
    let done=c.done(s);
    match c.way{
       Way::Right=>{
          l.past(t+OUT,pull);
          l.past(t+HANG,hand(0,[blend(near[0],give[0],0.42),0.246,0.112],-16.,-34.,22.,PINCH));
          let there=hand(0,give,-34.,-36.,30.,PINCH);l.stop(t+OVER,there,0.);l.stop(t+GRAB,there.moved([0.006,0.002,0.003]).with(OPEN),0.);
          let back=(t+GRAB+325.).min(next.map_or(f32::MAX,|n|n-25.));l.past(back-95.,above(over));l.stop(back,over,0.);
       }
       Way::Left=>{
          l.past(t+OUT,pull);
          let end=add3(c.to,mul3(c.up,END+0.004));
          let half=[blend(near[0],end[0],0.45),blend(near[1],end[1],0.45)-0.012,0.118];l.past(t+HANG+45.,hand(0,half,-12.,-30.,24.,PINCH));
          let down=hand(0,[end[0],end[1],0.012],-6.,-24.,6.,PINCH);
          l.stop(t+c.land(s),down.moved(mul3(c.up,0.010)),0.);l.stop(t+done,down,0.);
          let back=(t+done+330.).min(next.map_or(f32::MAX,|n|n-25.));
          l.past((t+done).max(back-215.).min(t+done+70.),down.moved([0.012,0.010,0.030]).with(OPEN));l.past(back-95.,above(over));l.stop(back,over,0.);
       }
       Way::Under=>{
          l.past(t+OUT*0.8,hand(0,[out[0],out[1],0.014],4.,-14.,4.,FLAT));
          let end=hand(0,[c.to[0]+0.004,c.to[1]+0.012,0.012],-10.,-16.,4.,FLAT);l.stop(t+c.land(s),end.moved([0.010,0.,0.]),0.006);l.stop(t+done,end,0.);
          let back=(t+done+330.).min(next.map_or(f32::MAX,|n|n-25.));
          l.past((t+done).max(back-215.).min(t+done+70.),end.moved([0.012,0.012,0.028]));l.past(back-95.,above(over));l.stop(back,over,0.);
       }
    }
    // ---- the right hand
    if c.way==Way::Right{
       let take=add3(give,mul3(to,2.*END+0.004));let open=hand(1,take,6.,-16.,-4.,OPEN);
       if let Some(m)=r.0.last().copied(){let lead=if many{360f32.max(560.*len3(sub3(m.h.at,open.at)))}else{360.};if t+OVER-20.-m.t>lead+70.{r.stop(t+OVER-20.-lead,m.h,0.)}}
       r.stop(t+OVER-20.,open.moved([-0.012,0.004,0.004]),0.022);r.stop(t+GRAB,open.with(PINCH),0.);r.stop(t+LEAVE,open.with(PINCH),0.);
       let end=add3(c.to,mul3(c.up,END));let down=hand(1,[end[0],end[1],0.012],5.,-24.,2.,PINCH);
       r.stop(t+c.land(s),down.moved(mul3(c.up,0.012)),0.020);r.stop(t+done,down,0.);
       r.past(t+done+75.,down.moved(add3(mul3(c.up,0.030),[0.,0.,0.034])).with(OPEN));
       // with the next card close behind (a guest beside this one is served next) it goes straight back for it
       let aside=cards.get(i+1).is_none_or(|n|n.way!=Way::Right);let back=t+done+if aside{470.}else{430.};if aside||cards[i+1].t+OVER-20.-back>230.{r.stop(back,ready(aside),0.020)}
    }
 }
 let last=cards.last().unwrap();let end=last.t+last.done(s);
 // back on the shoe it stays there; at the seat beside the shoe it goes over to point at the cards, and that takes its time
 let way=len3(sub3(after[0].at,over.at));l.stop(l.0.last().map_or(end,|m|m.t)+if way<0.05{60.}else{200.+640.*way},after[0],if way<0.05{0.}else{0.030});
 let free=r.0.last().map_or(end,|m|m.t);let late=(end+40.).max(free.min(end+40.));
 if last.way==Way::Right{let i=r.0.len()-1;r.0[i].h=after[1];r.0[i].lift=0.026}
 else{let h=r.0.last().map_or(home,|m|m.h);if late>free{r.stop(late,h,0.)}r.stop(late.max(free)+430.,after[1],0.030)}
 [l,r]
}
/// Which hand holds a card, and how firmly (1: the card goes wherever the hand really is).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Held{pub key:u32,pub arm:usize,pub firm:f32}
/// The lip of the shoe slopes toward the felt: which way is up for the card on it.
fn slope_of(s:&Shoe)->P3{[s.out[0]*0.1045,s.out[1]*0.1045,0.9945]}
/// A card on its way: its middle, its axes, and the hand that has it. None: it has not left the shoe.
fn flight(s:&Shoe,c:&Dealt,now:f32,hands:&[Hand;2])->Option<(P3,M3,Option<Held>)>{
 let age=now-c.t;if age<0.{return None}
 let flat=facing(c.up,[0.,0.,if c.card==0{-1.}else{1.}]);
 let (land,done)=(c.land(s),c.done(s));if age>=done{return Some((c.to,flat,None))}
 let long=s.long();let slope=slope_of(s);let down=[0.,0.,-1.];
 let hold=|arm:usize,from:f32|Some(Held{key:c.key,arm,firm:swing((age-from)/60.)*(1.-swing((age-land)/PRESS))});
 let slip=|a:f32,b:f32|swing((age-a)/(b-a));
 // the first centimetres it slides on the shoe's lip and the felt, under the fingers
 let start=add3(s.at,mul3(s.out,0.070*swing(age/OUT)));let start=[start[0],start[1],blend(s.at[2]+0.0014,0.020,swing(age/OUT))];
 let turn=|k0:&M3,rest:&[(f32,f32,M3)]|{let mut m=*k0;for (a,b,to) in rest{m=part(&m,to,slip(*a,*b))}m};
 Some(match c.way{
    Way::Right=>{
       let lip=facing(long,mul3(slope,-1.));let (_,to)=pass(s);
       let hang=facing([0.22,-0.32,-0.92],[-0.80,0.46,0.]);let give=facing(to,[-0.50,0.42,0.75]);
       let ax=turn(&lip,&[(20.,OUT,facing(long,down)),(OUT*0.7,HANG+20.,hang),(HANG-25.,GRAB,give),(LEAVE,LEAVE+(land-LEAVE)*0.80,flat)]);
       if age<OUT{(start,ax,None)}
       else if age<GRAB-15.{(add3(hands[0].at,mul3(ax[1],END+0.004)),ax,hold(0,OUT))}
       else{
          let low=hands[1].at[2]-c.to[2];let k=slip(blend(LEAVE,land,0.45),land);let _=low;
          let mut p=sub3(hands[1].at,mul3(ax[1],END));p[2]-=(0.012-c.to[2])*k;p[2]=p[2].max(c.to[2]);(p,ax,hold(1,GRAB-40.))
       }
    }
    Way::Left=>{
       // the other end is in his fingers: it hangs, he turns his wrist, and it lies down away from him, face up
       let back=mul3(long,-1.);let lip=facing(back,mul3(slope,-1.));
       let hang=facing([-0.10,0.22,0.97],[-0.85,0.45,0.]);let over=facing([-0.02,0.34,0.94],[0.15,-0.94,0.34]);
       let ax=turn(&lip,&[(20.,OUT,facing(back,down)),(OUT*0.7,HANG,hang),(HANG-20.,blend(HANG,land,0.55),over),(blend(HANG,land,0.40),land,flat)]);
       if age<OUT{(start,ax,None)}
       else{
          let k=slip(blend(HANG,land,0.45),land);let mut p=sub3(hands[0].at,mul3(ax[1],END+0.004));p[2]-=(0.012-c.to[2])*k;p[2]=p[2].max(c.to[2]);(p,ax,hold(0,OUT))
       }
    }
    Way::Under=>{
       let back=mul3(long,-1.);let lip=facing(back,mul3(slope,-1.));let ax=turn(&lip,&[(20.,OUT,facing(back,down)),(OUT,land,flat)]);
       let k=swing((age-OUT*0.5)/(land-OUT*0.5));let h=hands[0].at;
       let mut p=[blend(start[0],h[0]-0.004,swing(age/OUT)),blend(start[1],h[1]-0.012,swing(age/OUT)),0.];p[2]=blend(start[2],c.to[2]+0.002*(1.-k),swing(age/OUT)).max(c.to[2]);
       (p,ax,hold(0,OUT))
    }
 })
}

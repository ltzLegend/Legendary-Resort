// Ultimate at table 16: the dealer, and everybody who sits there. The six seats are in the same guest coordinates as the held cards.
/// Ante, blind, trips and play of the six seats, where the cloth of 24 Dec 2026 has them (after the owner's photo of his own table; written by uth114/felt.py).
const PRINTED:[[Point;4];6]=[
 [(0.7693,-0.0743),(0.8385,0.0225),(0.6926,-0.0097),(0.8382,-0.1345)],
 [(0.4906,-0.2644),(0.5982,-0.2136),(0.4551,-0.1705),(0.5213,-0.3505)],
 [(0.1345,-0.3374),(0.2529,-0.3257),(0.1327,-0.2371),(0.1344,-0.4288)],
 [(-0.2440,-0.3266),(-0.1255,-0.3383),(-0.2262,-0.2279),(-0.2618,-0.4163)],
 [(-0.5900,-0.2174),(-0.4824,-0.2682),(-0.5401,-0.1304),(-0.6370,-0.2959)],
 [(-0.8332,0.0152),(-0.7641,-0.0817),(-0.7472,0.0668),(-0.9125,-0.0304)]];
/// The other places of a seat (uth114/felt.py's frames, 24 Dec 2026): his two cards before him, right of Play; where the dealer's packet of two comes to
/// lie; his cards under the chips on Play; where cards go that he throws away, up beside Trips; where the dealer opens them; his own chips; where he taps;
/// the middle of his bets; the red sensor of the progressive.
const SEATS16:[[Point;11];6]=[
 [(0.9037,-0.0806),(0.9432,-0.0252),(0.6613,0.0703),(0.8621,-0.1406),(0.6811,0.0980),(0.6355,0.0445),(0.6762,0.1015),(1.0070,0.0177),(0.9356,0.0588),(0.8106,-0.0424),(0.6064,0.1243)],
 [(0.6048,-0.3354),(0.6663,-0.3063),(0.4669,-0.0854),(0.5393,-0.3675),(0.4976,-0.0709),(0.4317,-0.0953),(0.4950,-0.0654),(0.7430,-0.3000),(0.7007,-0.2293),(0.5422,-0.2566),(0.4453,-0.0115)],
 [(0.2182,-0.4427),(0.2859,-0.4361),(0.1724,-0.1608),(0.1456,-0.4508),(0.2062,-0.1575),(0.1360,-0.1584),(0.2057,-0.1515),(0.3601,-0.4559),(0.3442,-0.3751),(0.1857,-0.3474),(0.1769,-0.0840)],
 [(-0.1824,-0.4462),(-0.1147,-0.4529),(-0.1724,-0.1608),(-0.2551,-0.4401),(-0.1386,-0.1642),(-0.2077,-0.1513),(-0.1380,-0.1582),(-0.0457,-0.4868),(-0.0456,-0.4044),(-0.1957,-0.3464),(-0.1530,-0.0864)],
 [(-0.5723,-0.3508),(-0.5108,-0.3798),(-0.4669,-0.0854),(-0.6387,-0.3205),(-0.4361,-0.0999),(-0.4969,-0.0646),(-0.4336,-0.0945),(-0.4572,-0.4350),(-0.4295,-0.3574),(-0.5512,-0.2523),(-0.4236,-0.0218)],
 [(-0.8828,-0.1099),(-0.8433,-0.1652),(-0.6613,0.0703),(-0.9260,-0.0511),(-0.6415,0.0427),(-0.6773,0.1031),(-0.6367,0.0462),(-0.8234,-0.2395),(-0.7613,-0.1854),(-0.8164,-0.0342),(-0.5925,0.1047)]];
const HELD_:usize=0;const COME:usize=2;const UNDER:usize=3;const THROWN:usize=4;const OPENED_:usize=5;const PILE_:usize=7;const TAP_:usize=8;const MID_:usize=9;const LENS_:usize=10;
/// Ante, blind, trips and play of a seat, where they are printed on the cloth.
pub fn uth_spots(chair:u8)->[Point;4]{PRINTED[chair_index(chair,0)]}
#[cfg(test)]pub fn uth_seat(n:u8)->&'static [Point;11]{&SEATS16[chair_index(n,0)]}
#[cfg(test)]pub const PRINTS:&[[Point;4];6]=&PRINTED;
/// What lies nearest to his left and to his right at a chair, from 1: the ring for Play, and his own chips.
pub fn uth_sides(chair:u8)->[Point;2]{let k=chair_index(chair,0);[PRINTED[k][3],SEATS16[k][PILE_]]}
/// The sensor before a chair, from 1.
pub fn uth_lens(chair:u8)->Point{SEATS16[chair_index(chair,0)][LENS_]}
/// Where a chair's own chips stand at this table, from 0.
pub fn uth_pile(k:usize)->Point{SEATS16[k%6][PILE_]}
/// The middle of a chair's two cards while he has them before him, from 0.
pub fn uth_cards(k:usize)->Point{let q=&SEATS16[k%6];(0.5*(q[HELD_].0+q[HELD_+1].0),0.5*(q[HELD_].1+q[HELD_+1].1))}
/// The dealer's own two cards lie over the fourth card of the board: this far to the guests' right of the middle.
const HOUSE_X:f32=0.0740;
/// Two cards that lie on each other: the upper one a little askew.
const ASKEW:P3=[0.004,-0.003,0.0006];
/// What a player's own hand does to a thing: by the hand's clock, not by the scene's. At `t` of the scene the thing is where it will be from then on;
/// on the way there it is shown between `from` and that place.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Path{/** drawn over the felt under his flat hand; `open`: and then turned up before him */Slide{wait:f32,ms:f32,open:bool},/** his cards, turned down, pushed together and under the chips */Under{wait:f32,ms:f32},/** lifted a little and set down again */Lift{wait:f32,ms:f32,high:f32},/** tossed away over the felt */Fly}
#[derive(Clone,Copy,Debug)]
pub struct Way{pub t:f32,pub key:u32,pub from:P3,pub rot:P3,pub path:Path}
fn soft(x:f32)->f32{let u=x.clamp(0.,1.);u*u*(3.-2.*u)}
/// The short way from one angle to another.
fn swung(a:f32,b:f32,k:f32)->f32{a+((b-a+540.).rem_euclid(360.)-180.)*k}
impl Way{
    /// How long it takes, in ms of the hand's own clock.
    pub fn lasts(&self)->f32{match self.path{Path::Slide{wait,ms,open}=>wait+ms+if open{430.}else{0.},Path::Under{wait,ms}=>wait+ms,Path::Lift{wait,ms,..}=>wait+ms,Path::Fly=>1010.}}
    /// Where it is `age` ms after his hand has begun: `p`, `rot` is the place the scene has for it.
    pub fn at(&self,age:f32,p:P3,rot:P3)->(P3,P3){
        let (a,ra)=(self.from,self.rot);let mix=|k:f32|[swung(ra[0],rot[0],k),swung(ra[1],rot[1],k),swung(ra[2],rot[2],k)];
        match self.path{
            Path::Slide{wait,ms,open}=>{
                let k=soft((age-wait)/ms);let at=blend3(a,p,k);let z=swung(ra[2],rot[2],k);
                if !open{return (at,[ra[1]*0.+rot[0],if k>=1.{rot[1]}else{ra[1]},z])}
                // laid before him, then turned up by its edge
                let q=((age-wait-ms-60.)/330.).clamp(0.,1.);let e=soft(q);let up=180.*(1.-e);let lift=(std::f32::consts::PI*e).sin();
                (add3(at,[0.010*lift,0.,0.040*lift]),[0.,up,z])
            }
            Path::Under{wait,ms}=>{
                // first over on its face while the hand comes down on it, then under the chips
                let q=soft((age-(wait-300.))/240.);let lift=(std::f32::consts::PI*q).sin();let k=soft((age-wait)/ms);let at=blend3(a,p,k);
                (add3(at,[0.008*lift,0.,0.036*lift]),[0.,swung(ra[1],180.,q),swung(ra[2],rot[2],k)])
            }
            Path::Lift{wait,ms,high}=>{
                let k=soft((age-wait)/90.)*(1.-soft((age-(wait+ms-90.))/90.));let e=soft((age-wait)/90.);let z=a[2]+(p[2]-a[2])*e;([a[0]+(p[0]-a[0])*e,a[1]+(p[1]-a[1])*e,z+high*k],rot)
            }
            Path::Fly=>{
                // up and a little back with his fingers, then it flies low over the felt, comes down and slides to rest, spinning
                let (go,fly)=(TOSS.0,TOSS.0+TOSS.1);let back=soft((age-270.)/(go-270.));let u=((age-go)/(1010.-go)).clamp(0.,1.);let k=1.-(1.-u).powf(2.4);
                let d=sub3(p,a);let l=d[0].hypot(d[1]).max(0.01);let hold=0.012*back*(1.-u).powi(3);let _=fly;
                let high=0.030*back*(1.-soft(u/0.12))+0.055*(std::f32::consts::PI*(u/0.52).clamp(0.,1.)).sin()+0.030*soft(u/0.12)*(1.-soft((u-0.10)/0.42));
                let at=[a[0]+d[0]*k-d[0]/l*hold,a[1]+d[1]*k-d[1]/l*hold,a[2]+(p[2]-a[2])*k+high];
                (at,[0.,swung(ra[1],180.,back),swung(ra[2],rot[2],1.-(1.-u).powi(2))])
            }
        }
    }
}
/// A move in his turn.
#[derive(Clone,Copy,Debug,PartialEq)]
enum Turn16{Check,Play(u32),Fold}
/// One player's hand on the table: his chair from 0, the numbers of his cards and stacks in the scene, his cards and bets, in which street he plays
/// (0 before the board, 1 after three cards, 2 at the end, 3 he folds; none: not known yet) and what his Play bet is.
struct Hand16{k:usize,own:bool,ids:[u32;2],chips:u32,cards:[u8;2],ante:u32,trips:u32,prog:u32,when:Option<u8>,play:u32,back:[u32;5]}
impl Hand16{
    fn yaw(&self)->f32{let q=&SEATS16[self.k];seat_angle(q[HELD_],q[HELD_+1])}
    /// Ante, blind, trips, play, and the sensor, on whose glass a chip lies a little higher.
    fn spot(&self,i:usize)->P3{if i==4{return xy(SEATS16[self.k][LENS_],0.0046)}let (x,y)=PRINTED[self.k][i];[x,y,0.]}
    /// The numbers of a bet in the scene, and of what is paid on it.
    fn stack(&self,i:usize)->(u32,u32){if i==4{(self.chips+0x40,self.chips+0x60)}else{(self.chips+0x100*i as u32,self.chips+0x100*i as u32+0x80)}}
    fn place(&self,w:usize,z:f32)->P3{xy(SEATS16[self.k][w],z)}
    fn chair(&self)->u8{self.k as u8+1}
    fn bets(&self)->[(usize,u32);4]{[(0,self.ante),(1,self.ante),(2,self.trips),(4,self.prog)]}
    fn turn(&self,street:u8)->Turn16{match self.when{Some(3) if street==2=>Turn16::Fold,Some(w) if w==street&&w<3=>Turn16::Play(self.play),_=>Turn16::Check}}
    /// He still has a word to say in this street.
    fn speaks(&self,street:u8)->bool{self.when.is_none_or(|w|w>=street)}
}
/// How long after a player's move the next one goes on, in ms of the scene.
const CHECKED:f32=980.;const PLAYED:f32=2050.;const FOLDED16:f32=1150.;
impl Script {
    /// The cards that lie face down on the board are turned over one after the other by his right hand.
    fn turn_up(&mut self,t:f32,name:&'static str,ids:&[(u32,P3)])->f32{
        self.cue(t,name);
        let first=ids[0].1;self.key(1,t+340.,add3(first,[0.012,0.004,0.074]),OPEN);
        let mut at=t+490.;
        for &(id,p) in ids{
            self.key(1,at,add3(p,[0.010,-0.006,0.050]),PINCH);self.flip(id,at+30.,0.);
            self.key(1,at+240.,add3(p,[-0.018,0.,0.066]),PINCH);at+=370.;
        }
        self.key(1,at+60.,add3(ids[ids.len()-1].1,[-0.010,0.030,0.080]),OPEN);self.key(1,at+420.,[-0.075,0.203,0.089],OPEN);
        at+460.
    }
    /// Losses come in before any win is cut. Each chip amount is gross less
    /// the stake left in its ring. Short reaches end in a slide on the felt.
    fn settle(&mut self,mut t:f32,entries:&[(u32,u32,u32)],dice:bool)->f32{
        /// So far from his shoulders his hand still goes without being stretched (m; measured on the figure).
        const LEANS:f32=1.0;
        self.settle_ms=t;
        let high=if dice{0.329}else{0.0};
        let origin=if dice{BASE}else{UP};
        for loss in [true,false]{
            for &(key,bet,ret) in entries{
                if (ret==0)!=loss || bet==0||ret==bet{continue}
                let Some(i)=self.items.iter().position(|p|p.id==key)else{continue};
                let spot=self.items[i].keys[0].p;
                let side=if spot[0]-origin[0]>0.14{1.}else{-1.};
                let arm=if side==1.{0}else{1};
                let count=[0.153*side,0.21,0.082+high];
                let slot=[0.116*side,0.345,0.113+high];
                let under=[0.,-0.034,-0.059];
                let sk=add3(add3(origin,slot),under);
                // At baccarat he leans over to the bet as far as his arm goes. Until 31 December 2026 his hand stayed half a metre from it, and the chips slid to him and back by themselves
                let bank=super::baccarat(self.id);
                let end=if bank{let from=[side*0.12,0.80];let d=[spot[0]-from[0],spot[1]-from[1]];let k=(LEANS/d[0].hypot(d[1])).min(1.);[from[0]+d[0]*k,from[1]+d[1]*k,0.087]}
                    else{[side*(spot[0]-origin[0]).abs().clamp(0.112,0.328),0.108,0.087+high]};
                let touch=add3(origin,end);
                let release=add3(touch,under);
                // over a long way his hand takes its time
                let ms=|a:P3,b:P3,least:f32|if bank{least.max(760.*len3(sub3(a,b)))}else{least};let rest=add3(park(arm),[0.,0.,high]);
                if loss{
                    self.cue(t,"Collect loss");
                    let a=t+ms(rest,end,540.);let b=a+155.+ms(end,slot,485.);
                    self.key(arm,a,end,FLAT); self.key(arm,a+155.,end,PINCH);
                    self.key(arm,b,slot,PINCH); self.key(arm,b+90.,slot,OPEN);
                    let p=&mut self.items[i];
                    // (at baccarat what lies beyond his fingers is drawn in when they are there)
                    let (off,has)=if bank{(a-140.,a+110.)}else{(t+130.,t+607.)};
                    p.to(off,spot,UP).to(has,release,UP).to(b,sk,UP).end=b+50.;
                    self.grips.push(Grip{key,t:has-3.,until:b-5.,arm,offset:add3(origin,under)});
                    t=b+ms(slot,rest,480.);
                }else {
                    self.cue(t,"Count from tray");
                    self.key(arm,t+355.,slot,OPEN); self.key(arm,t+446.,slot,PINCH);
                    self.key(arm,t+740.,count,PINCH); self.key(arm,t+858.,count,PINCH);
                    let b=t+858.+ms(count,end,326.);
                    self.key(arm,b,end,PINCH); self.key(arm,b+118.,end,OPEN);
                    let pay=ret.saturating_sub(bet);let dest=add3(spot,[0.048,0.,0.]);
                    self.cue(t+740.,"Cut and prove");
                    let x=add3(add3(origin,count),under);
                    self.obj(key+0x80,Piece::Stack(pay),t+398.,sk,UP)
                        .to(t+740.,x,UP).to(t+858.,x,UP).to(b,release,UP)
                        .to(b+392.,dest,UP);
                    self.grips.push(Grip{key:key+0x80,t:t+410.,until:b,arm,offset:add3(origin,under)});
                    t=b+118.+ms(end,rest,358.);
                }
                self.key(arm,t,rest,REST);
                t+=70.;
            }
        }
        t+120.
    }
    /// Where this hand of the dealer has been last.
    fn marks_last(&self,a:usize)->P3{self.hands[a].iter().max_by(|x,y|x.0.total_cmp(&y.0)).map_or(park(a),|h|h.1.at)}
    /// What a player's hand moves goes on from here: the thing is at `to` from now on, his hand brings it there.
    fn along(&mut self,t:f32,key:u32,to:P3,rot:P3,path:Path){
        let Some(q)=self.items.iter_mut().rfind(|q|q.id==key)else{return};let last=*q.keys.last().unwrap();
        q.to(t,last.p,last.rot).to(t+1.,to,rot);self.ways.push(Way{t,key,from:last.p,rot:last.rot,path});
    }
    /// One man's turn. Gives the moment when the next one may go on.
    fn turn16(&mut self,t:f32,s:&Hand16,street:u8)->f32{
        let yaw=s.yaw();
        match s.turn(street){
            Turn16::Check=>{self.acts.push((t+1.,s.chair(),Did::Check,SEATS16[s.k][TAP_]));t+CHECKED}
            Turn16::Play(sum)=>{
                self.acts.push((t+1.,s.chair(),Did::Play,PRINTED[s.k][3]));let id=s.chips+0x300;
                self.obj(id,Piece::Stack(sum),t+1.,s.spot(3),UP);
                self.along(t+2.,id,add3(s.spot(3),[0.,0.,0.0018]),UP,Path::Lift{wait:TUCK.0+20.,ms:TUCK.1+90.,high:LIFT});
                for j in 0..2{let by=mul3(ASKEW,j as f32);self.along(t+1.,s.ids[j],add3(s.place(UNDER,0.0006),by),[0.,180.,yaw+2.5*j as f32],Path::Under{wait:TUCK.0,ms:TUCK.1})}
                t+PLAYED
            }
            Turn16::Fold=>{
                self.acts.push((t+1.,s.chair(),Did::Toss,SEATS16[s.k][THROWN]));
                // never twice alike: the angle belongs to his cards
                let n=(s.cards[0] as f32*17.+s.cards[1] as f32*31.).rem_euclid(50.);
                for j in 0..2{let q=add3(s.place(THROWN,0.0010+0.0006*j as f32),[0.016*(j as f32-0.5),0.012*(0.5-j as f32),0.]);self.along(t+1.,s.ids[j],q,[0.,180.,yaw+38.+n+24.*j as f32],Path::Fly)}
                t+FOLDED16
            }
        }
    }
    /// Those who sit before the one who is asked (`who`: false) or after him, each in his turn.
    fn others16(&mut self,mut t:f32,all:&[Hand16],street:u8,after:bool)->f32{
        let me=all.iter().position(|s|s.own).unwrap_or(0);
        for (i,s) in all.iter().enumerate(){if s.own||(i>me)!=after||!s.speaks(street){continue}t=self.turn16(t,s,street)}
        t
    }
    /// What one player gets or loses: his cards come out from under the chips and are opened, everything he has lost goes in one way, what he has won is
    /// cut from the tray and set beside his bets in the next.
    /// The second number is the hand that did it.
    fn settle16(&mut self,mut t:f32,s:&Hand16,before:usize)->(f32,usize){
        let folded=s.when==Some(3);let yaw=s.yaw();let mid=s.place(MID_,0.);let a=if mid[0]>0.{0usize}else{1};let side=if a==0{1f32}else{-1.};
        let near=|p:P3,h:f32|add3(UP,[side*(p[0]*side).clamp(0.112,0.330),p[1].max(0.100),h]);
        if before!=a{self.key(before,t,self.marks_last(before),REST);self.key(before,t+420.,park(before),REST)}
        if !folded{
            self.cue(t,"Open his cards");
            let o=s.place(OPENED_,0.);self.key(a,t+300.,near(o,0.070),FLAT);self.key(a,t+620.,add3(near(o,0.090),[0.,0.020,0.]),OPEN);
            for j in 0..2{
                let Some(q)=self.items.iter_mut().rfind(|q|q.id==s.ids[j])else{continue};let last=*q.keys.last().unwrap();let to=s.place(OPENED_+j,0.001);let u=t+80.+70.*j as f32;
                if q.show==0.&&last.rot[1]>90.||q.show>u{q.show=u+330.}
                q.to(u,last.p,last.rot).to(u+240.,add3(blend3(last.p,to,0.55),[0.,0.,0.020]),[0.,150.,yaw]).to(u+330.,add3(blend3(last.p,to,0.80),[0.,0.,0.040]),[0.,90.,yaw]).to(u+500.,to,[0.,0.,yaw]);
            }
            t+=860.;
        }
        let stacks:Vec<(usize,u32,u32,u32)>=(0..5).map(|i|(i,s.stack(i).0,[s.ante,s.ante,s.trips,if folded{0}else{s.play},s.prog][i],s.back[i])).filter(|b|b.2>0).collect();
        let tray=[0.116*side,0.345,0.113];let under=[0.,-0.034,-0.059];
        let lost:Vec<_>=stacks.iter().filter(|b|b.3==0).collect();
        if !lost.is_empty(){
            self.cue(t,"Collect loss");let reach=near(mid,0.087);self.key(a,t+430.,reach,FLAT);self.key(a,t+580.,reach,PINCH);self.key(a,t+1080.,tray,PINCH);self.key(a,t+1190.,tray,OPEN);
            for (n,&&(_,key,..)) in lost.iter().enumerate(){let Some(q)=self.items.iter_mut().rfind(|q|q.id==key)else{continue};let p=q.keys.last().unwrap().p;let aside=[side*0.044*(n%2) as f32,0.040*(n/2) as f32,0.];
                q.to(t+40.+24.*n as f32,p,UP).to(t+560.,add3(add3([reach[0],reach[1]-0.030,0.],aside),[0.,0.,0.002]),UP).to(t+1080.,add3(add3(tray,under),mul3(aside,0.3)),UP).end=t+1120.}
            t+=1240.;
        }
        let won:Vec<_>=stacks.iter().filter(|b|b.3>b.2).collect();
        if !won.is_empty(){
            self.cue(t,"Count from tray");self.key(a,t+300.,tray,OPEN);self.key(a,t+390.,tray,PINCH);let mut u=t+390.;
            for &&(i,key,bet,ret) in &won{
                let p=s.spot(i);let to=add3(p,[0.043*side,0.012,0.]);let by=near(p,0.087);self.key(a,u+400.,by,PINCH);self.key(a,u+470.,by,OPEN);self.key(a,u+540.,by,PINCH);
                self.cue(u+60.,"Cut and prove");
                let _=key;self.obj(s.stack(i).1,Piece::Stack(if i==4{ret}else{ret-bet}),t+350.,add3(tray,under),UP).to(u,add3(tray,under),UP).to(u+400.,add3(by,under),UP).to(u+690.,to,UP);u+=540.;
            }
            t=u+120.;
        }
        (t+90.,a)
    }
    fn ultimate(&mut self,v:&Public,chair:u8){
        let Face::Hands(rows)=&v.face else{return};
        let stage=amount(v,4);let done=result(v);let me=chair_index(chair,0);
        let hidden=[0u8;5];let board:[u8;5]=if rows.len()<3{hidden}else{std::array::from_fn(|i|rows[1].cards.get(i).copied().unwrap_or(0))};
        let house=rows.first().filter(|r|r.cards.len()==2).map_or([0;2],|r|[r.cards[0],r.cards[1]]);
        // everybody at the table, in the order the dealer serves them: from his left
        let mut all=vec![Hand16{k:me,own:true,ids:[0x510,0x511],chips:0x4100,cards:rows.get(2).filter(|r|r.cards.len()==2).map_or([0;2],|r|[r.cards[0],r.cards[1]]),ante:amount(v,0),trips:amount(v,2),
            prog:v.prog[0],
            when:match stage{4=>Some(0),5=>Some(1),6=>Some(2),7=>Some(3),_=>None},play:amount(v,3),back:std::array::from_fn(|i|if i==4{v.prog[1]}else{amount(v,5+i)})}];
        for m in &v.mates{
            let k=chair_index(chair,m.seat as usize);let n=0x10*m.seat as u32;let when=moves_of(m.cards,&board);let play=m.ante*match when{Some(0)=>4,Some(1)=>2,Some(2)=>1,_=>0};
            all.push(Hand16{k,own:false,ids:[0x550+n,0x551+n],chips:0x8000+0x400*m.seat as u32,cards:m.cards,ante:m.ante,trips:m.trips,prog:m.prog,when,play,
                back:if done&&!house.contains(&0)&&!board.contains(&0)&&!m.cards.contains(&0){comes_back(m,house,&board,play,when==Some(3),v.prog[2])}else{[0;5]}});
        }
        all.sort_by_key(|s|s.k);
        #[cfg(not(test))]crate::progressive::LIT.store(all.iter().filter(|s|s.prog>0).fold(0,|a,s|a|1<<s.k),std::sync::atomic::Ordering::Relaxed);
        // their own chips at the rail
        for s in all.iter().filter(|s|!s.own){
            let q=&SEATS16[s.k];let (dx,dy)=(q[HELD_+1].0-q[HELD_].0,q[HELD_+1].1-q[HELD_].1);let l=dx.hypot(dy);let sum=[1185,740,465,980,620,1410][s.k];
            self.columns(0x2800+0x20*s.k as u32,sum,16,0.,|c|xy((q[PILE_].0+dx/l*0.0425*c as f32,q[PILE_].1+dy/l*0.0425*c as f32),0.0005));
        }
        let open=betting(v)||rows.len()<3;let mut wait=760.;
        for s in &all{
            for (i,sum) in s.bets(){
                if sum==0{continue}let id=s.stack(i).0;let p=s.spot(i);
                if open&&!s.own{self.obj(id,Piece::Stack(sum),wait,p,UP);self.acts.push((wait,s.chair(),Did::Bet,(p[0],p[1])));wait+=1000.}
                else{self.obj(id,Piece::Stack(sum),0.,p,UP);}
            }
            if !s.own{wait-=520.}
        }
        if open{return}
        // two cards for everybody, two for himself, then the five for all, closed
        self.cue(2450.,"Pitch");let mut t=2450.;
        for s in &all{
            let come=s.place(COME,0.001);let yaw=s.yaw();self.pass(s.ids[0],t,s.cards[0],come,yaw);let there=t+976.;
            self.obj(s.ids[1],Piece::Card(s.cards[1]),there,add3(come,ASKEW),[0.,180.,yaw+1.5]);
            // he draws them to him; the one who plays turns his up
            let take=there+90.;self.acts.push((take,s.chair(),Did::Fetch,SEATS16[s.k][COME]));let up=s.own&&s.cards[0]!=0;
            for j in 0..2{
                self.along(take,s.ids[j],s.place(HELD_+j,0.001+0.0004*j as f32),[0.,if up{0.}else{180.},yaw],Path::Slide{wait:FETCH.0,ms:FETCH.1,open:up});
                if let Some(q)=self.items.iter_mut().rfind(|q|q.id==s.ids[j]){q.show=if s.own{take+(FETCH.0+FETCH.1+60.)*1.35}else{f32::INFINITY}}
            }
            if !s.own{self.acts.push((take+2150.,s.chair(),Did::Peek,uth_cards(s.k)))}
            t+=826.;
        }
        let lay=|j:usize|[HOUSE_X+0.0358-0.0716*j as f32,0.262,0.001];
        self.pass(0x530,t,house[0],lay(0),0.);self.obj(0x531,Piece::Card(house[1]),t+976.,add3(lay(0),[0.,0.,0.0006]),[0.,180.,0.]).to(t+1010.,add3(lay(0),[0.,0.,0.0006]),[0.,180.,0.]).to(t+1230.,lay(1),[0.,180.,0.]);
        self.key(1,t+1010.,add3(lay(0),[0.,-0.012,0.060]),FLAT);self.key(1,t+1230.,add3(lay(1),[-0.02,-0.012,0.062]),FLAT);
        for j in 0..2{if let Some(q)=self.items.iter_mut().rfind(|q|q.id==0x530+j){q.show=f32::INFINITY}}
        t+=1290.;
        // the five come as one packet, and his right hand spreads them from his left to his right
        let spot=|i:usize|[-0.148+0.074*i as f32,0.148,0.001];
        self.pass(0x424,t,board[4],spot(4),0.);let from=t+1010.;let step=165.;
        for i in 0..4usize{let z=add3(spot(4),[0.,0.,0.0005*(4-i) as f32]);self.obj(0x420+i as u32,Piece::Card(board[i]),t+976.,z,[0.,180.,0.]).to(from,z,[0.,180.,0.]);
            for j in 1..=4-i{let q=spot(4-j);self.items.last_mut().unwrap().to(from+step*j as f32,add3(q,[0.,0.,0.0005*(4-i-j) as f32]),[0.,180.,0.]);}}
        self.key(1,from-110.,add3(spot(4),[0.,0.006,0.066]),FLAT);for j in 0..5usize{self.key(1,from+step*j as f32,add3(spot(4-j),[-0.006,0.006,0.060]),FLAT)}
        for i in 0..5{if let Some(q)=self.items.iter_mut().rfind(|q|q.id==0x420+i){q.show=f32::INFINITY}}
        // in the order in which they lie there, from the guests' left
        if let Some(at)=self.items.iter().position(|q|q.id==0x424){let q=self.items.remove(at);self.items.push(q)}
        t=from+step*4.;self.key(0,t,park(0),REST);self.key(1,t+420.,[-0.075,0.203,0.089],OPEN);t+=430.;
        self.cue(t,"Read hand");
        // who is asked waits for those before him; those after him wait for him
        let own=all.iter().position(|s|s.own).unwrap();
        let asked=|q:u8|match stage{1=>q==0,2=>q==1,3=>q==2,_=>false};
        macro_rules! round{($q:expr)=>{{
            t=self.others16(t,&all,$q,false);
            if asked($q){self.reveal_ms=t;return}
            if all[own].speaks($q)||all[own].when.is_none(){t=self.turn16(t,&all[own],$q)}
            t=self.others16(t,&all,$q,true);
        }}}
        round!(0);
        if board[..3].contains(&0){self.reveal_ms=t;return}
        for i in 0..3{if let Some(q)=self.items.iter_mut().rfind(|q|q.id==0x420+i){q.show=0.}}
        t=self.turn_up(t+120.,"Flop",&[(0x420,spot(0)),(0x421,spot(1)),(0x422,spot(2))])+240.;
        round!(1);
        for i in 3..5{
            if board[i]==0{self.reveal_ms=t;return}
            t=self.turn_up(t+80.,["Turn","River"][i-3],&[(0x420+i as u32,spot(i))]);
        }
        t+=240.;round!(2);
        self.reveal_ms=t;
        if !done{return}
        if !house.contains(&0){
            self.cue(t,"Turn dealer");
            for j in 0..2{self.flip(0x530+j,t+60.+j as f32*160.,0.)}
            self.key(1,t+20.,add3(lay(0),[0.,-0.010,0.064]),PINCH);self.key(1,t+330.,add3(lay(1),[-0.020,-0.010,0.070]),PINCH);self.key(0,t+620.,park(0),REST);self.key(1,t+640.,[HOUSE_X-0.073,0.21,0.069],POINT);
            t+=1500.;
        }
        // from his right to his left
        let mut hand=1;for s in all.iter().rev(){(t,hand)=self.settle16(t,s,hand)}if hand==0{self.key(0,t+400.,park(0),REST)}
        // who has something there again draws it to himself, his bet and what he has won
        let mut end=t;
        for s in all.iter(){
            let mine:Vec<u32>=(0..5usize).filter(|&i|s.back[i]>0&&!(i==3&&s.when==Some(3))).flat_map(|i|[s.stack(i).0,s.stack(i).1]).filter(|k|self.items.iter().any(|q|q.id==*k&&q.end==f32::INFINITY)).collect();
            if mine.is_empty(){continue}
            self.acts.push((t+60.,s.chair(),Did::Draw,SEATS16[s.k][MID_]));let q=&SEATS16[s.k];let (dx,dy)=(q[HELD_+1].0-q[HELD_].0,q[HELD_+1].1-q[HELD_].1);let l=dx.hypot(dy);
            for (n,k) in mine.into_iter().enumerate(){let (a,b)=(-0.012-0.0425*(n%3) as f32,0.046+0.043*(n/3) as f32);let to=[q[PILE_].0+dx/l*a-dy/l*b,q[PILE_].1+dy/l*a+dx/l*b,0.];
                self.along(t+60.,k,to,UP,Path::Slide{wait:450.,ms:540.,open:false})}
            end=t+900.;
        }
        let end=self.clear(end,false);self.done(end);
    }
}

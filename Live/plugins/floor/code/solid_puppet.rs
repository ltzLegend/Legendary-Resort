// The dealer himself: from what his hands are to do and where his joints were in the last picture to a turn for every joint in
// the next one. Pure sums; solid_stage.rs reads the joints and hands the turns to the game.
/// What was read of him: both arms (0 his left) and the lengths of upper arm and forearm.
#[derive(Clone,Copy,Debug)]
pub struct Read{pub limbs:[Limb;2],pub arm:(f32,f32),pub at:(f32,f32)}
/// Turns on top of his animation: four joints of the back, the head, both arms, all fingers. And where his hands will be.
#[derive(Clone,Debug)]
pub struct Turns{pub back:[P3;4],pub head:P3,pub collar:[P3;2],pub arms:[[P3;3];2],pub digits:[[[P3;4];5];2],pub tips:[P3;2],pub stretch:[f32;2],/** how far each wrist is bent: back, to the thumb's side */pub bent:[(f32,f32,f32);2]}
/// A value that follows another like a mass on a spring that never swings over.
#[derive(Clone,Copy,Debug,Default)]
struct Soft{x:f32,v:f32}
impl Soft{fn to(&mut self,goal:f32,w:f32,dt:f32)->f32{let mut left=dt;while left>1e-5{let h=left.min(0.008);self.v+=(w*w*(goal-self.x)-2.*w*self.v)*h;self.x+=self.v*h;left-=h}self.x}}
/// What a hand has been told lately. A new order starts from where the hand is, and as fast as it moves.
#[derive(Clone,Debug)]
struct Course{plan:[f32;CHANNELS],is:[f32;CHANNELS],speed:[f32;CHANNELS],off:[f32;CHANNELS],push:[f32;CHANNELS],age:f32,long:f32,fresh:bool}
impl Course{
 fn new()->Self{Course{plan:[0.;CHANNELS],is:[0.;CHANNELS],speed:[0.;CHANNELS],off:[0.;CHANNELS],push:[0.;CHANNELS],age:9.,long:0.3,fresh:true}}
 fn step(&mut self,want:&Hand,dt:f32)->Hand{
    let p=want.flat();let dt=dt.max(1e-3);
    if self.fresh{self.fresh=false;self.plan=p;self.is=p;return *want}
    let d=|i:usize|(p[i]-self.plan[i]).abs();let quick=(0..3).map(|i|self.speed[i]*self.speed[i]).sum::<f32>().sqrt();
    let far=(d(0).powi(2)+d(1).powi(2)+d(2).powi(2)).sqrt();
    if far>0.028+quick*dt*2.2+2.4*(dt-0.017).max(0.)||d(3).max(d(4)).max(d(5))>16.+700.*(dt-0.017).max(0.)||(6..23).any(|i|d(i)>30.+900.*(dt-0.017).max(0.)){
       for i in 0..CHANNELS{self.off[i]=self.is[i]-p[i];self.push[i]=self.speed[i]}
       let l=(self.off[0].powi(2)+self.off[1].powi(2)+self.off[2].powi(2)).sqrt();self.long=(0.24+0.62*l).clamp(0.26,0.62);self.age=0.;
    }
    self.plan=p;let s=(self.age/self.long).min(1.);let k=1.-swing(s);let q=1.-s;let mut o=p;
    for i in 0..CHANNELS{o[i]+=self.off[i]*k+self.push[i]*self.long*s*q*q*q*if s<1.{1.}else{0.}}
    self.age+=dt;
    for i in 0..CHANNELS{self.speed[i]=(o[i]-self.is[i])/dt;self.is[i]=o[i]}
    Hand::of(&o)
 }
}
pub struct Puppet{own:Option<[Bare;2]>,spot:[P3;2],put:[[P3;3];2],pull:[P3;2],bare:[[[M3;4];5];2],back:Back,lean:Soft,turn:Soft,side:Soft,gaze:(Soft,Soft),course:[Course;2],lift:[Soft;2],elbow:[(f32,Soft);2],stoop:Soft,repose:Soft,shoulders:[P3;2],last:P3,pub come:f32,clock:f32,/** nothing of the dealer's stands on this side of the table: no shoe, no rack */pub open:bool,/** how high the rail before him stands over the felt (craps) */pub rail:f32,/** the padded edge before his chair, as it was measured (solid_rails.rs) */pub pad:Option<Pad>,/** how much quicker than a dealer he begins and is let go */haste:f32,pub out:Option<Turns>}
impl Puppet{
 /// `bare`: every finger joint as the animation alone turns it in its parent, thumb first.
 pub fn new(bare:[[[M3;4];5];2],at:(f32,f32))->Self{
    Puppet{own:None,spot:[[0.;3];2],put:[[[0.;3];3];2],pull:[[0.;3];2],bare,back:Back{at,lean:0.,turn:0.,side:0.,drop:0.},lean:Soft::default(),turn:Soft::default(),side:Soft::default(),gaze:Default::default(),course:[Course::new(),Course::new()],lift:Default::default(),elbow:Default::default(),repose:Soft::default(),stoop:Soft{x:4.5,v:0.},shoulders:[[0.;3];2],last:[6.,0.,0.],come:0.,clock:0.,open:false,rail:0.,pad:None,haste:1.,out:None}
 }
 /// The guest: he sits `drop` lower than a dealer stands, and works from the free side of the table.
 pub fn seated(mut self,drop:f32)->Self{self.back.drop=drop;self.open=true;self.haste=2.6;self.stoop=Soft::default();self.last=[0.;3];self}
 /// The next picture. `top`: the felt over the floor.
 pub fn step(&mut self,read:&Read,want:&Stance,top:f32,dt:f32)->Turns{
    self.step_at_table(read,want,top,dt,false)
 }
 pub(crate) fn step_at_table(&mut self,read:&Read,want:&Stance,top:f32,dt:f32,blackjack_dealer:bool)->Turns{
    let dt=dt.clamp(0.001,0.080);self.clock+=dt;self.back.at=read.at;self.come=(self.come+dt*self.haste/0.55).min(1.);let come=swing(self.come);
    let size=(read.arm.0+read.arm.1)/0.5583;
    // his animation, with what was on top of it taken out
    let now:[Bare;2]=std::array::from_fn(|a|Bare::of(&read.limbs[a],&self.put[a]));
    // the collar bone as it was before it gave way, and the shoulder at its end
    let collars:[M3;2]=std::array::from_fn(|a|{let u=turned(self.pull[a]);let c=read.limbs[a].collar;std::array::from_fn(|i|carry(&c,[u[0][i],u[1][i],u[2][i]]))});let all=read.arm.0+read.arm.1;
    let shoulders:[P3;2]=std::array::from_fn(|a|self.back.before(add3(read.limbs[a].shoulder,mul3(sub3(collars[a][0],read.limbs[a].collar[0]),0.297*all))));
    // He was read one picture ago. If the game moves him meanwhile (he scratches his neck, shifts his weight), the next
    // picture is guessed from the last two, so that nothing of it is left in his hands.
    let own:[Bare;2]=match &self.own{None=>now,Some(was)=>std::array::from_fn(|a|Bare(std::array::from_fn(|i|ahead(&was[a].0[i],&now[a].0[i]))))};
    self.shoulders=if self.own.is_none(){shoulders}else{std::array::from_fn(|a|{let d=sub3(shoulders[a],self.spot[a]);let l=len3(d);add3(shoulders[a],mul3(d,if l>0.04{0.04/l}else{1.}))})};
    self.own=Some(now);self.spot=shoulders;
    let relax=if blackjack_dealer&&!self.open&&want.held.is_none()&&want.also.is_none()&&want.chips.is_none(){
          let rack=by_rack().at;
          let shoe=cover(&shoe(want.salon)).at;
          let gap=len3(sub3(want.hands[1].at,rack)).max(len3(sub3(want.hands[0].at,shoe)))
             .max(len3(sub3(want.soon[1].at,rack))).max(len3(sub3(want.soon[0].at,shoe)));
          swing(1.-gap/0.045)
       }else{0.};
    let relax=self.repose.to(relax,28.,dt);
    // both hands: fingers first, they say where the wrist has to be
    let mut hands=[want.hands[0];2];let mut axes=[UNIT3;2];let mut fingers=[[[UNIT3;4];5];2];let mut wrists=[[0.;3];2];let mut ends=[[0.;3];2];
    for a in 0..2{
       let mut h=self.course[a].step(&want.hands[a],dt);
       // Keep both contact points fixed. The dealer settles onto the fingertips
       // by the rack and the shoe independently, with a small slow change of
       // wrist angle. Ease off before the next working motion. Only this solver
       // sees the offset. The table clock, targets and props stay untouched.
       let rest=if blackjack_dealer&&a==1&&!self.open&&want.held.is_none()&&want.chips.is_none(){
          let rack=len3(sub3(h.at,by_rack().at));
          let shoe=len3(sub3(hands[0].at,cover(&shoe(want.salon)).at));
          swing(1.-rack.max(shoe)/0.070)
       }else{0.};
       h.yaw-=8.*rest;
       h.pitch+=3.*rest;
       let mut pole=20.*rest;
       if relax>0.{
           let settle=relax*if a==0{1.}else{rest};
           let sway=(self.clock*0.91+if a==0{1.4}else{0.}).sin();
           if a==1{
               pole+=(9.+3.5*sway)*settle;
               h.yaw-=(6.+1.*sway)*settle;
               h.pitch+=(1.+1.5*sway)*settle;
               h.roll-=(6.-1.*sway)*settle;
               for k in 0..4{for j in 0..3{
                   h.hold.curl[k][j]+=(FLAT.curl[k][j]-h.hold.curl[k][j])*(0.15+0.04*sway)*settle;
               }}
           }else{
               pole+=(12.+2.8*sway)*settle;
               h.roll+=(2.+1.1*sway)*settle;
               h.yaw+=(2.+1.*sway)*settle;
           }
       }
       hands[a]=h;axes[a]=palm(a,h.yaw,h.pitch,h.roll);fingers[a]=digits(a,&h.hold);
       let pts=hand_points(a,&fingers[a],size);let tip=tip_of(&pts,h.hold.tip);
       // where the forearm comes from, as he stands now; a hand never kinks away from it
       let s=self.back.carry(self.shoulders[a]);let at=[h.at[0],h.at[1],h.at[2]+top+if self.open{self.lift[a].x.max(0.)}else{0.}];
       let (goal,soft)=&mut self.elbow[a];let mut w=soft.x;
       for turn in 0..2{
          let on=sub3(at,carry(&axes[a],tip));if turn==0{let (rail,pad)=(self.rail,self.pad);let over=|e:P3,w:P3|under_edge(rail,pad.as_ref(),top,e,w);let next=self.open.then(||{let q=&want.soon[a];sub3([q.at[0],q.at[1],at[2]-h.at[2]+q.at[2]],carry(&palm(a,q.yaw,q.pitch,q.roll),tip))});
             *goal=easy_elbow_near(a,s,read.arm,on,&palm(a,h.yaw,h.pitch,h.roll),top+0.075,*goal,pole,if self.open{Some(&over)}else{None},next);
             // out of the leather it goes quickly, everywhere else at its ease
             let deep=self.open&&over(elbow_of(a,s,read.arm,on,soft.x),on)>0.004;w=soft.to(*goal,if deep{12.}else{5.5},dt)}
          let fore=norm3(sub3(on,elbow_of(a,s,read.arm,on,w)));axes[a]=eased(a,fore,&palm(a,h.yaw,h.pitch,h.roll));
       }
       ends[a]=carry(&axes[a],tip);
       let mut w=sub3([h.at[0],h.at[1],h.at[2]+top],ends[a]);
       // no part of the hand goes into the felt
       let mut up=0f32;let mut keep=|q:P3,thick:f32|{let p=add3(w,carry(&axes[a],q));up=up.max(top+if self.open{edge_of(self.rail,self.pad.as_ref(),[p[0],p[1],p[2]-top])}else{want.wheel.map_or_else(||stands(want.salon,p[0],p[1]),|h|stands_wheel(h,p[0],p[1]))}+thick-p[2])};
       keep([0.;3],0.027);for f in pts.iter(){for (i,p) in f.iter().enumerate(){keep(*p,match i{4=>0.0080,3=>0.0085,0=>0.018,_=>0.0105})}}
       // out of the way at once, back again without haste
       let now=up.max(0.);let l=&mut self.lift[a];if now>l.x{l.to(now,34.,dt);l.x=l.x.max(now-0.007)}else{l.to(now,11.,dt);}
       w[2]+=l.x.max(0.);
       wrists[a]=w;
    }
    // the back leans and turns as far as the arms need it, a little later than they
    // while he works he stays bent over the table and only straightens up afterwards
    let easy=[self.stoop.to(want.stoop,3.2,dt),0.,0.];
    let ahead:[P3;2]=std::array::from_fn(|a|{let h=&want.soon[a];let f=digits(a,&h.hold);let e=carry(&palm(a,h.yaw,h.pitch,h.roll),tip_of(&hand_points(a,&f,size),h.hold.tip));sub3([h.at[0],h.at[1],h.at[2]+top],e)});
    self.last=Back::wanted(self.back.at,self.back.drop,self.shoulders,[wrists,ahead],all,easy,self.last,want.deep);
    let breath=(self.clock*1.46).sin()*0.35;let shift=(self.clock*0.79).sin()*0.45;
    // down with the hand, up again without haste
    // (somebody who sits there as a guest straightens up more gently than a dealer at work, for his hair's sake)
    let up=if self.open{4.6}else{5.6};let pace=|s:&Soft,goal:f32,rest:f32|if (goal-rest).abs()<(s.x-rest).abs(){up}else{9.5};
    let (l,t,i)=(self.last[0]+breath,self.last[1]+shift,self.last[2]+0.5*shift);let (wl,wt,wi)=(pace(&self.lean,l,easy[0]),pace(&self.turn,t,0.),pace(&self.side,i,0.));
    let lean=self.lean.to(l,wl,dt);let turn=self.turn.to(t,wt,dt);let side=self.side.to(i,wi,dt);
    let before=self.back;let back=Back{at:read.at,lean:lean*come,turn:turn*come,side:side*come,drop:before.drop};
    let delta=both(&back.chest(),&{let m=before.chest();[[m[0][0],m[1][0],m[2][0]],[m[0][1],m[1][1],m[2][1]],[m[0][2],m[1][2],m[2][2]]]});
    let mut out=Turns{back:std::array::from_fn(|i|[back.turn*TURNS[i],-back.side*leans()[i],back.lean*leans()[i]]),head:[0.;3],collar:[[0.;3];2],arms:[[[0.;3];3];2],digits:[[[[0.;3];4];5];2],tips:[[0.;3];2],stretch:[0.;2],bent:[(0.,0.,0.);2]};
    let some=|t:P3|angles(&part(&UNIT3,&turned(t),come));
    for a in 0..2{
       let s=back.carry(self.shoulders[a]);let collar=both(&delta,&collars[a]);
       let b=reach(s,&collar,&own[a],read.arm,wrists[a],elbow_side(a,self.elbow[a].1.x),&axes[a]);let q=wrist(a,norm3(sub3(b.wrist,b.elbow)),&axes[a]);out.bent[a]=(q.0,q.1,self.elbow[a].1.x);
       out.stretch[a]=b.stretch;out.arms[a]=b.turns.map(some);self.put[a]=out.arms[a];out.collar[a]=some(b.collar);self.pull[a]=out.collar[a];
       let t=add3(b.wrist,ends[a]);out.tips[a]=[t[0],t[1],t[2]-top];
       for k in 0..5{for i in 0..4{out.digits[a][k][i]=angles(&part(&UNIT3,&within(&self.bare[a][k][i],&fingers[a][k][i]),come))}}
    }
    let g=gaze(&back,[want.look[0],want.look[1],want.look[2]+top]);let quick=if self.open{6.5}else{10.};let (y,p)=(self.gaze.0.to(g.0,quick,dt),self.gaze.1.to(g.1,quick,dt));out.head=[y*come,0.,p*come];
    self.back=back;self.out=Some(out.clone());out
 }
 /// A finger as the animation alone holds it, read again now and then.
 pub fn finger(&mut self,a:usize,k:usize,seen:[M3;4],put:[P3;4]){for i in 0..if k==0{3}else{4}{let u=turned(put[i]);self.bare[a][k][i]=std::array::from_fn(|c|carry(&seen[i],[u[0][c],u[1][c],u[2][c]]))}}
 /// He is let go: everything back to his own ways within half a second. None: done.
 pub fn leave(&mut self,dt:f32)->Option<Turns>{
    let out=self.out.clone()?;self.come-=dt/0.45;if self.come<=0.{return None}let k=swing(self.come);
    let some=|t:P3|angles(&part(&UNIT3,&turned(t),k));
    Some(Turns{back:out.back.map(|t|mul3(t,k)),head:mul3(out.head,k),collar:out.collar.map(some),arms:out.arms.map(|a|a.map(some)),digits:out.digits.map(|h|h.map(|f|f.map(some))),..out})
 }
 pub fn back(&self)->Back{self.back}
}
/// How high the guest's side of the table stands under the point `p` of his hand (his own cloth, the felt as nought): the felt and the padded edge as they were measured before
/// his chair, at craps the rail he reaches over, and behind the edge nothing: his hands may lie in his lap.
fn edge_of(rail:f32,pad:Option<&Pad>,p:P3)->f32{
 let v=p[1];let k=|x:f32,w:f32|swing((x/w).clamp(0.,1.));
 if rail<=0.{return match pad{Some(q)=>if v>q.edge(p[0])&&p[2]<UNDER{-0.6}else{q.high(p[0],v).max(-0.6)},None=> -0.6*k(v-0.28,0.09)}}
 // the wall of the craps table stands at 0.262 before him and the pad's outer edge at 0.47, where his belly is (until 30 Dec 2026 both were
 // counted 7 cm further into the table, and his forearm went through the outer half of the pad)
 rail*k(v-0.222,0.030)-(0.6+rail)*k(v-0.462,0.045)
}
/// How deep a guest's forearm, from elbow to wrist, would lie in the padded edge of his table or in the rail he stands at.
fn under_edge(rail:f32,pad:Option<&Pad>,top:f32,elbow:P3,wrist:P3)->f32{
 const THICK:f32=0.048;
 (1..=8).map(|i|{let k=i as f32/9.;let p:P3=std::array::from_fn(|c|elbow[c]+(wrist[c]-elbow[c])*k);
    let high=if rail>0.{if (0.225..0.495).contains(&p[1]){rail}else{return 0.}}else if let Some(q)=pad{let e=q.edge(p[0]);if p[1]>e+0.02{return 0.}q.high(p[0],p[1].min(e-0.001))}
       else if (0.13..0.33).contains(&p[1]){0.040}else if p[1]<=0.13{0.}else{return 0.};
    top+high+THICK-p[2]}).fold(0.,f32::max)
}
/// One step further the way a joint just went, unless it jumped.
fn ahead(was:&M3,now:&M3)->M3{let q=quat(&within(was,now));if 2.*q[3].abs().clamp(0.,1.).acos()>0.45{return *now}part(was,now,2.)}
/// Turns of the head to look at `to`, given what the back already does: to his left, down.
pub fn gaze(back:&Back,to:P3)->(f32,f32){
 let head=back.carry([back.at.0,back.at.1-0.02,1.66-back.drop]);
 let (du,ahead)=(to[0]-head[0],head[1]-to[1]);let far=du.hypot(ahead).max(0.05);
 let yaw=du.atan2(ahead).to_degrees();let down=(head[2]-to[2]).atan2(far).to_degrees();
 (((yaw-back.turn)*0.74).clamp(-52.,52.),((down-back.lean)*0.74).clamp(-30.,40.))
}

// Hold'em at 13–15. The button and blind are game-seat indices.
// Rotate once to the requested physical chair, then use the art's marks.
const SECOND:[Point;6]=[(0.6797,0.2862),(0.8357,-0.0964),(0.445,-0.325),(-0.415,-0.325),(-0.8256,-0.1246),(-0.7054,0.2708)];
const POTS:[Point;6]=[(0.6204,0.1585),(0.699,-0.0629),(0.43,-0.185),(-0.43,-0.185),(-0.699,0.0629),(-0.6204,0.1585)];
const BUTTON:[Point;6]=[(0.5509,0.2564),(0.7815,0.0243),(0.54,-0.233),(-0.32,-0.233),(-0.7067,-0.1826),(-0.7394,0.1429)];
fn xy((x,y):Point,z:f32)->P3{[x,y,z]}
fn star(p:P3,k:usize)->P3{let (x,y)=STAR[k.min(6)];add3(p,[x,y,0.])}
fn seat_angle(a:Point,b:Point)->f32{(b.1-a.1).atan2(b.0-a.0).to_degrees()}
const LEFT:P3=[0.128,0.207,0.119];
const DECK:P3=[0.089,0.207,0.103];
/// A line on the cloth along the rail, 0.247 m inside the table's edge, measured from the middle of the guests' side.
fn along(s:f32)->Point{
    const R:f32=0.378;const L:f32=0.525;
    let (a,sign)=(s.abs(),s.signum());let bend=std::f32::consts::PI*R;
    let (x,y)=if a<=L{(a,-R)}else if a<=L+bend{let q=(a-L)/R;(L+R*q.sin(),-R*q.cos())}else{(L-(a-L-bend),R)};
    (x*sign,y)
}
/// Where the cards of a chair lie on that line. A player's chips stand beside them, away from the button.
const RAIL:[f32;6]=[1.508,0.9877,0.43,-0.43,-0.9877,-1.508];
/// The pot is pushed together in the star on the cloth.
const STAR:[Point;7]=[(0.,0.),(0.0425,0.004),(-0.0425,-0.003),(0.020,-0.0385),(-0.023,-0.0375),(0.022,0.0385),(-0.020,0.038)];
impl Script{
    /// Chips by value, side by side. `at` gives the place of each column.
    fn columns(&mut self,id:u32,amount:u32,want:u32,t:f32,at:impl Fn(usize)->P3)->Vec<u32>{
        let mut ids=vec![];
        for (v,&n) in split(amount,want).iter().enumerate(){
            if n==0{continue}
            let k=ids.len();self.obj(id+4*k as u32,Piece::Column(v as u8,n as u8),t,at(k),UP);ids.push(id+4*k as u32);
        }
        ids
    }
    fn pitch51(&mut self,id:u32,t:f32,card:u8,to:P3,yaw:f32){
        let from=[0.05,0.207,0.119];
        let edge=[to[0].clamp(-0.14,0.04),to[1].clamp(0.083,0.172),0.083];
        self.key(0,t,LEFT,PINCH);
        self.key(1,t,from,PINCH);
        self.key(1,t+233.,edge,PINCH);
        self.key(1,t+299.,add3(edge,[0.0,-0.015,0.004]),OPEN);
        self.key(1,t+606.,from,OPEN);
        let mut flat=add3(edge,[0.039,0.,-0.016]);
        let spin=yaw+if to[0]<0.{24.}else{-24.};
        flat[2]=0.067;
        self.obj(id,Piece::Card(card),t,DECK,[0.,180.,90.])
            .to(t+232.,flat,[0.,180.,90.])
            .to(t+402.,add3(blend3(flat,to,0.55),[0.,0.,0.004]),[0.,180.,spin])
            .to(t+661.,to,[0.,180.,yaw]);
        self.grips.push(Grip{key:id,t,until:t+231.,arm:1,offset:[0.039,0.,-0.016]});
    }
    fn cards51(&mut self,mut t:f32,board:&[u8],ult:bool)->f32{
        let mut index=0;
        for (street,size) in [3,1,1].into_iter().enumerate(){
            if board.len()<index+size{break}
            self.cue(t,"Burn");
            self.pitch51(0x460+street as u32,t,0,add3(BURN,[0.,0.,0.0007*street as f32]),0.);
            t+=640.;
            self.cue(t,["Flop","Turn","River"][street]);
            for _ in 0..size{
                let id=0x420+index as u32;
                let spot=[-0.148+0.074*index as f32,if ult{0.148}else{-0.07},0.001];
                self.pitch51(id,t,board[index],spot,0.);
                if board[index]!=0{self.flip(id,t+665.,0.)}
                t+=640.;index+=1;
            }
            t+=390.;
        }
        t
    }
    /// When the last of the players' cards lies face up (0: nobody has to show his).
    pub(crate) fn last_turned(&self)->f32{self.items.iter().filter(|q|(0x110..0x11C).contains(&q.id)&&q.show>0.&&q.show.is_finite()).map(|q|q.show+260.).fold(0.,f32::max)}
    /// The bets of a street come together in the middle: both hands go out, what lies on their side slides to them, and they bring
    /// it to the star. `bets`: the stacks and where they lie. Gives the moment when everything is there.
    fn gather51(&mut self,t:f32,bets:&[(u32,P3)])->f32{
        if bets.is_empty(){return t}
        self.cue(t,"Gather bets");let mut end=t+820.;let mut ways=vec![];
        for a in 0..2usize{
            let s=if a==0{1.}else{-1.};let mut mine:Vec<_>=bets.iter().copied().filter(|b|b.1[0]*s>0.).collect();if mine.is_empty(){continue}
            // the far ones first
            mine.sort_by(|p,q|p.1[1].total_cmp(&q.1[1]));let mut u=t+340.;let mut marks=vec![];
            for (_,at) in &mine{let h=[s*(at[0]*s).clamp(0.20,0.42),at[1].clamp(-0.03,0.13),0.046];self.key(a,u,h,FLAT);marks.push((u,h));u+=230.}
            end=end.max(u+170.);ways.push((a,s,mine,marks));
        }
        for (a,s,mine,marks) in ways{
            self.key(a,end,[s*0.100,0.150,0.050],FLAT);self.key(a,end+130.,[s*0.105,0.165,0.075],REST);
            for (n,(id,at)) in mine.into_iter().enumerate(){
                let Some(item)=self.items.iter_mut().rfind(|q|q.id==id) else{continue};let aside=n as f32*0.044;
                item.to(marks[n].0-210.,at,UP);
                for &(u,h) in &marks[n..]{item.to(u,[h[0]-s*aside,h[1]+0.046,0.001],UP);}
                item.to(end,[s*(0.056+0.5*aside),0.176+0.022*(n%2) as f32,0.001],UP).end=end+12.;
            }
        }
        end
    }
    /// One card burned, the cards of a street pitched and turned.
    fn street51(&mut self,mut t:f32,board:&[u8],street:usize)->f32{
        let (first,size)=[(0,3),(3,1),(4,1)][street];
        self.cue(t,"Burn");
        self.pitch51(0x460+street as u32,t,0,add3(BURN,[0.,0.,0.0007*street as f32]),0.);
        t+=640.;
        self.cue(t,["Flop","Turn","River"][street]);
        for index in first..first+size{
            let id=0x420+index as u32;
            self.pitch51(id,t,board[index],[-0.148+0.074*index as f32,-0.07,0.001],0.);
            if board[index]!=0{self.flip(id,t+665.,0.)}
            t+=640.;
        }
        t+390.
    }
    /// Everybody's chips at the rail, by value.
    fn stacks51(&mut self,chair:u8,id:u32,left:&[u32;6],from:f32,until:f32){
        for (i,&w) in left.iter().enumerate(){
            let s=RAIL[chair_index(chair,i)]-0.128;
            for k in self.columns(id+0x20*i as u32,w,22,from,|k|xy(along(s-0.0425*k as f32),0.0005)){if let Some(q)=self.items.iter_mut().rfind(|q|q.id==k){q.end=until}}
        }
    }
    /// What has been put in lies in the star, until the next bets come to it.
    fn pot51(&mut self,id:u32,total:u32,from:f32)->Vec<u32>{self.columns(id,total,13,from,|k|star([0.,0.16,0.001],k))}
    fn ends(&mut self,ids:&[u32],t:f32){for q in self.items.iter_mut().filter(|q|ids.contains(&q.id)){q.end=t}}
    fn holdem(&mut self,v:&Public,chair:u8,_:Option<&Public>){
        let (Face::Hands(rows),Some(pot))=(&v.face,&v.pot) else{return};
        let seat=|i|chair_index(chair,i);
        let small=amount(v,2) as usize%6;let button=amount(v,3) as usize%6;
        self.obj(0x701,Piece::Button,0.,xy(BUTTON[seat(button)],0.002),UP);
        if betting(v)||rows.len()<2{self.stacks51(chair,0x2800,&pot.stacks,0.,f32::INFINITY);return}
        let own=rows[1].cards.len()==2;let guess;
        let tale=if pot.tale.on{&pot.tale}else{guess=Tale::guess(pot,own,amount(v,4)!=0,rows[0].cards.len(),result(v));&guess};
        let face=|i:usize|->[u8;2]{if i==0{if own{[rows[1].cards[0],rows[1].cards[1]]}else{[0,0]}}else{pot.others[i-1].as_ref().map_or([0,0],|o|o.face)}};
        let mut t=2560.;
        self.cue(t,"Pitch from small blind");
        self.obj(0x702,Piece::Pack,2240.,[0.215,0.345,0.014],UP).to(t,[0.089,0.207,0.08],[0.,0.,90.]);
        for pass in 0..2 {
            for i in (small..small+6).map(|i|i%6) {
                if !tale.dealt[i]{continue}
                let k=seat(i);
                let loc=if pass==0{HOLD_POINTS[k]}else{SECOND[k]};
                self.pitch51(0x110+(2*i+pass) as u32,t,face(i)[pass],xy(loc,0.001+0.001*pass as f32),seat_angle(HOLD_POINTS[k],SECOND[k]));
                // who has both looks at them
                if pass==1&&i!=0{self.acts.push((t+940.,k as u8+1,Did::Peek,cards_at(k)))}
                t+=640.;
            }
        }
        t+=340.;
        let board=&rows[0].cards;let mut total=0;let mut since=0.;let mut mucked=0;let mut heap:Vec<u32>=vec![];
        // everything is in the middle and nobody has a word left: the hands are turned up before the next card comes
        let live:Vec<usize>=(0..6).filter(|&i|tale.live(i)).collect();
        let last=tale.adds.iter().map(|a|a.0 as usize).max().unwrap_or(0);
        let nothing_left=tale.over&&last<3&&board.len()==5&&live.len()>1&&live.iter().filter(|&&i|tale.left[i]>0).count()<2&&live.iter().all(|&i|!face(i).contains(&0));let mut up=false;
        for q in 0..4 {
            let mut lie=vec![];
            for i in 0..6 {
                for (n,&(..,w)) in tale.adds.iter().filter(|a|(a.0,a.1)==(q as u8,i as u8)).enumerate(){
                    let p=xy(put_at(seat(i),n),0.001);let id=STAKES+0x1000*q as u32+0x100*i as u32+0x10*n.min(15) as u32;
                    self.obj(id,Piece::Stack(w),since,p,UP);lie.push((id,p));
                }
            }
            // cards thrown away in this street lie with the dealer from then on
            for i in (small..small+6).map(|i|i%6){
                if tale.out[i]!=Some(q as u8){continue}
                for pass in 0..2{
                    self.ends(&[0x110+(2*i+pass) as u32],t);let (p,r)=muck(mucked);
                    self.obj(MUCKED+(2*i+pass) as u32,Piece::Card(0),t,p,[0.,180.,r]);mucked+=1;
                }
            }
            if !tale.over&&q==tale.street{
                // here the table waits for the bets
                self.reveal_ms=t;self.stacks51(chair,0x2800,&tale.left,0.,f32::INFINITY);return
            }
            t+=if tale.late[q]{880.}else{240.};
            total+=tale.bets[q].iter().sum::<u32>();let there=self.gather51(t,&lie);
            if there>t{self.ends(&heap,there);heap=self.pot51(0x2600+0x40*q as u32,total,there);t=there+300.}
            if nothing_left&&!up&&q>=last&&q<3{
                up=true;self.cue(t,"Hands up");
                for &i in &live{let k=seat(i);for j in 0..2{self.flip(0x110+(i*2+j) as u32,t+j as f32*48.,seat_angle(HOLD_POINTS[k],SECOND[k]))}t+=420.;}
                t+=1900.;
            }
            let next=[3,4,5,9][q];if board.len()<next{break}
            t=self.street51(t,board,q);since=t;
        }
        self.reveal_ms=t;
        self.cue(t,"Read hands");
        let mut ranks=vec![];
        if live.len()>1{for &i in &live {
            let pair=face(i);if pair.contains(&0){continue}
            let mut all=board.clone();all.extend(pair);
            if all.len()==7 && !all.contains(&0){
                let k=seat(i);ranks.push((resort_games::poker::best(&all),i));
                if !up{for j in 0..2{self.flip(0x110+(i*2+j) as u32,t+j as f32*48.,seat_angle(HOLD_POINTS[k],SECOND[k]))}t+=340.;}
            }
        }}
        // who gets what: the rules say it; without them the best hand
        let mut wins:Vec<(usize,u32)>=(0..6).filter(|&i|tale.won[i]>0).map(|i|(i,tale.won[i])).collect();
        if wins.is_empty(){
            let w:Vec<usize>=if live.len()==1{live.clone()}else if ranks.len()==live.len(){ranks.iter().map(|x|x.0).max().map_or(vec![],|b|ranks.iter().filter(|x|x.0==b).map(|x|x.1).collect())}else{vec![]};
            let n=w.len() as u32;wins=w.into_iter().enumerate().map(|(j,i)|(i,total/n+u32::from((j as u32)<total%n))).collect();
        }
        // long enough to read the hands that were turned up
        t+=if !wins.is_empty()&&live.len()>1{2500.}else{400.};
        self.settle_ms=t;let won=!wins.is_empty();
        self.key(0,t,park(0),OPEN);
        self.key(1,t,[-0.105,0.223,0.143],OPEN);
        let mut after=tale.left;
        if total>0 && won{
            self.cue(t,"Push pot");self.ends(&heap,t);
            for (j,(i,payout)) in wins.into_iter().enumerate(){
                after[i]+=payout;let k=seat(i);
                let target=xy(POTS[k],0.001);
                let p=add3([0.,0.16,0.001],[0.135*j as f32,0.,0.]);
                let a=if target[0]>0.{0}else{1};
                self.key(a,t+420.,[if a==0{0.074}else{-0.074},0.209,0.082],FLAT);
                self.key(a,t+810.,[target[0].clamp(-0.256,0.256),target[1].clamp(0.092,0.158),0.087],FLAT);
                for id in self.columns(0x2A00+0x40*j as u32,payout,13,t,|k|star(p,k)){
                    let q=self.items.iter_mut().rfind(|q|q.id==id).unwrap();let a=q.keys[0].p;
                    q.to(t+421.,a,UP).to(t+1220.,add3(a,sub3(target,p)),UP);
                }
                // he draws them to himself, with his own hand
                self.acts.push((t+1290.,k as u8+1,Did::Draw,POTS[k]));
                self.key(a,t+1260.,park(a),REST);t+=1310.;
            }
            t+=DRAWN;self.stacks51(chair,0x2800,&tale.left,0.,t);self.stacks51(chair,0x2900,&after,t,f32::INFINITY);
            for q in self.items.iter_mut().filter(|q|(0x2A00..0x2C00).contains(&q.id)){q.end=t}
        }else{
            if total>0{self.cue(t,"Await public winner")}
            self.stacks51(chair,0x2800,&tale.left,0.,f32::INFINITY);
        }
        let end=self.clear(t+if won{260.}else{170.},true);self.done(end);
        if let Some(pack)=self.items.iter_mut().find(|p|p.id==0x702){
            pack.to(self.settle_ms-420.,[0.089,0.207,0.08],[0.,0.,90.])
                .to(self.settle_ms,[0.215,0.345,0.014],UP)
                .to(end-740.,[0.215,0.345,0.014],UP).to(end-455.,[0.083,0.268,0.014],UP)
                .to(end,[0.215,0.345,0.014],UP);
        }
    }
}
/// Cards that were thrown away: their numbers in the scene, and where they come to lie beside the burned ones, never quite alike.
pub(super) const MUCKED:u32=0x180;
fn muck(n:usize)->(P3,f32){let a=n as f32*2.4;([-0.232+0.013*a.sin(),0.262+0.011*(1.7*a).cos(),0.0012+0.0006*n as f32],78.+(n*37%40) as f32)}
/// How such a card lies there, turned.
pub(super) fn mucked_angle(s:&Script,key:u32)->f32{s.items.iter().find(|q|q.id==key).and_then(|q|q.keys.last()).map_or(90.,|k|k.rot[2])}
/// The bets of a hand: their numbers in the scene.
pub(super) const STAKES:u32=0x2_0000;
/// Where a chair's chips lie when he has bet: the first before his cards, what he adds beside it, then a row further in.
pub(super) fn put_at(k:usize,n:usize)->Point{
    let (x,y)=POTS[k%6];let (dx,dy)=(-x,0.16-y);let l=dx.hypot(dy).max(0.01);let (dx,dy)=(dx/l,dy/l);
    let (a,b)=[(0.,0.),(0.046,0.),(-0.046,0.),(0.023,0.041),(-0.023,0.041),(0.069,0.041),(-0.069,0.041),(0.,0.082)][n.min(7)];
    (x-dy*a+dx*b,y+dx*a+dy*b)
}
/// Where a chair's own chips stand at the rail.
pub(super) fn pile_at(k:usize)->Point{along(RAIL[k%6]-0.128-0.0425)}
/// The middle of a chair's two cards on the cloth.
pub(super) fn cards_at(k:usize)->Point{let (a,b)=(HOLD_POINTS[k%6],SECOND[k%6]);(0.5*(a.0+b.0),0.5*(a.1+b.1))}
/// Where a chair's card lies: the first or the second.
pub(super) fn card_at(k:usize,pass:usize)->(P3,f32){(xy(if pass==0{HOLD_POINTS[k%6]}else{SECOND[k%6]},0.001+0.001*pass as f32),seat_angle(HOLD_POINTS[k%6],SECOND[k%6]))}
/// How long the winner needs to draw his chips in (ms of the scene).
const DRAWN:f32=1900.;

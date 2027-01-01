// Only the public session reaches this painter. Face 0 means the back of a card.
include!("poker_places.rs");
fn chair_index(chair:u8,offset:usize)->usize{(chair.clamp(1,6) as usize-1+offset)%6}
fn board_anchor(ultimate:bool)->Point{
    let (x,y)=felt(0.,if ultimate{0.148}else{0.},0.906).unwrap_or((512.,360.));
    (x.clamp(246.,778.),y.clamp(203.,448.))
}
fn action_delay(stage:u32)->u64{match stage{1=>2410,2=>1100,3=>1900,_=>0}}
fn dealer_time(stage:u32)->u64{match stage{4=>3100,5=>2300,_=>700}}
fn board_turn(stage:u32,i:usize)->Option<u64>{
    let street=if i<3{0}else{i-2};
    match stage{
        2 if street==0=>Some(300),
        3 if street>0=>Some(300+800*(street as u64-1)),
        4=>Some(700+800*street as u64),
        5 if street>0=>Some(700+800*(street as u64-1)),
        _=>None,
    }
}
impl Deal{
    // The previous beat remains available for blending. Avoid clock drift on a slow frame.
    fn pitch(&mut self,t:u32,age:u64,when:u64,stroke:DealerStroke){
        if age>=when && age-when<1700{
            self.strokes=[Some((stroke,t.wrapping_sub((age-when) as u32))),self.strokes[0]];
        }
    }
}
impl Board{
    fn place_card(&mut self,shoe:Point,at:Point,width:f32,c:u8,ms:u64,
                  release:Option<u64>,flip:Option<u64>,shine:bool){
        let (x,y)=at;
        let mut lift=1.;
        let mut seen=c;
        if let Some(start)=flip{
            let k=ease(ms.saturating_sub(start) as f32/245.);
            if k<0.5{seen=0}
            lift=(k*2.-1.).abs();
        }
        let f=if let Some(start)=release{
            if ms<start{return}
            ease((ms-start) as f32/245.)
        }else{1.};
        if f<1.{seen=0}
        self.bj_face(blend(shoe.0,x,f),blend(shoe.1,y,f)-65.*f*(1.-f),
            width*(0.74+0.26*f),seen,false,shine,lift,deck_ready());
    }
    fn ultimate(&mut self,v:&Public,rows:&[CardRow],t:u32,chair:u8){
        use DealerStroke::*;
        self.deal=Deal{station:v.id,..Deal::default()};
        let [ante,blind,trips,play,stage,ra,rb,rt,rp]=v.placed[..] else{return};
        let (x,y)=board_anchor(true);
        let (a,b)=UTH_POINTS[chair_index(chair,0)];
        let (px,_)=felt(a,b,0.902).unwrap_or((x,y));
        let px=px.clamp(x-168.,x+168.);
        let shoe=felt(0.505,0.318,0.942).unwrap_or((x+125.,y-90.));
        let age=v.age;
        let result=matches!(v.state,State::Result{..});
        let betting=v.state==State::Betting;
        let down=stage==1;
        let flip=dealer_time(stage);
        let settle=age.saturating_sub(flip+1300).min(10000) as u32;
        if !betting&&rows.len()==3{
            if down{
                for i in 0..9{self.deal.pitch(t,age,i*200,if i==0||i==2{Give(1)}else{Draw})}
            }
            for j in [0,3,4]{if let Some(turn)=board_turn(stage,j){self.deal.pitch(t,age,turn,Turn)}}
            if stage>=4{self.deal.pitch(t,age,flip,Turn)}
            if result{self.deal.pitch(t,age,flip+1300,Gather)}
            for (i,c) in rows[1].cards.iter().copied().take(5).enumerate(){
                let dst=(x+(i as f32-2.)*47.,y);
                let start=board_turn(stage,i).map(|s|s+if i<3{i as u64*75}else{0});
                self.place_card(shoe,dst,43.,c,age,down.then_some(980+200*i as u64),start,false);
            }
            for (i,c) in rows[0].cards.iter().copied().take(2).enumerate(){
                self.place_card(shoe,(x+(i as f32-0.5)*48.,y-78.),45.,c,age,
                    down.then_some(380+400*i as u64),(stage>=4).then_some(flip+i as u64*148),false);
            }
            for (i,c) in rows[2].cards.iter().copied().take(2).enumerate(){
                let fold=if stage==7{ease(age as f32/510.)}else{0.};
                if fold>=1.{continue}
                let k=if down{ease((age as f32-2025.)/245.)}else{1.};
                let hand=(blend(px+(i as f32-0.5)*55.,x-91.,fold),blend(y+88.-8.*k,y-66.,fold));
                self.place_card(shoe,hand,50.-13.*fold,if stage==7{0}else{c},age,
                    down.then_some(180+i as u64*400),down.then_some(2025),true);
            }
        }
        // Compact labels travel with the player's side, away from the five-card board.
        for (i,(name,amount,paid)) in [("ANTE",ante,ra),("BLIND",blind,rb),("TRIPS",trips,rt),("PLAY",play,rp),("JACKPOT",v.prog[0],v.prog[1])].into_iter().enumerate(){
            let active=betting&&((v.cursor==0&&i<2)||(v.cursor==1&&i==2)||(v.cursor==2&&i==4));
            if amount==0&&!active&&i!=0||i==4&&!self.shows{continue}
            let (mut sx,mut sy)=(px+(i as f32-1.5)*78.,y+158.);
            // with real chips the label belongs to the ring that is printed on the cloth
            if self.shows{let (a,b)=if i==4{moves51::uth_lens(chair)}else{moves51::uth_spots(chair)[i]};if let Some((a,b))=felt(a,b,0.905){sx=a;sy=b-(if i==2||i==4{58.}else{6.})}}
            if result{
                // First sweep losses, then pay the bets that survived.
                if paid==0{self.pay_chips((sx,sy),(x,y-80.),amount,0,settle)}
                else if settle<645{self.chips(sx,sy,amount,12.)}
                else{self.pay_chips((sx,sy),(x,y-80.),amount,paid,settle-645)}
                continue
            }
            if amount>0{
                let k=if i==3{ease(age as f32/430.)}else{1.};
                self.chips(sx,sy+42.*(1.-k),amount,12.);
            }
            if active{self.ring(sx,sy,14.5,3.2,0x04060A78);self.ring(sx,sy,14.5,1.5,AIM)}
            // the cloth has the names printed and real chips lie on them
            if self.shows{continue}
            self.boxx(sx-36.,sy+18.,72.,30.,5.,0x031418DD);
            self.mid(sx,sy+18.,12.,if active{ICE}else{GOLD},name,66.);
            self.mid(sx,sy+31.,13.,WHITE,&cash(amount),66.);
        }
    }
}
impl Board {
    fn live_holdem(&mut self,v:&Public,rows:&[CardRow],t:u32,chair:u8){
        use DealerStroke::*;
        let fresh_result=matches!(v.state,State::Result{..})&&self.deal.phase!=Some(v.state);
        let prev=self.deal.strokes;
        self.deal=Deal{station:v.id,phase:Some(v.state),..Deal::default()};
        let Some(pot)=&v.pot else{return};
        let [len,age,small,button,folded]=v.placed[..] else{return};
        if rows.len()!=2||v.state==State::Betting{return}
        let ms=age as u64;
        let opening=len==3400;
        let (x,y)=board_anchor(false);
        let shoe=felt(0.363,0.405,0.942).unwrap_or((x+125.,y-90.));
        if opening{
            for i in 0..12{
                let seat=chair_index(chair,(small as usize+i)%6)+1;
                self.deal.pitch(t,ms,245*i as u64,Give(seat as u8));
            }
        }else if len>0{
            self.deal.pitch(t,ms,0,Gather);
            for i in 0..if len==3000{3}else{1}{self.deal.pitch(t,ms,790+370*i,Turn);}
        }else if matches!(v.state,State::Result{..}){
            self.deal.strokes=if fresh_result{[Some((Gather,t)),None]}else{prev};
        }
        // his own two cards, large, once they lie in front of him
        if self.shows&&folded==0&&rows[1].cards.len()==2&&!rows[1].cards.contains(&0)&&self.says.as_deref().is_none_or(|s|!matches!(s,"Dealing"|"Clearing the cards"|"Next round")){
            for (i,&c) in rows[1].cards.iter().enumerate(){self.card(58.+84.*i as f32,578.,76.,c,false)}
        }
        let n=rows[0].cards.len();
        for (i,c) in rows[0].cards.iter().copied().take(5).enumerate(){
            let new_card=len>0&&!opening&&(len==3000||i+1==n);
            let at=if new_card{Some(850+if len==3000{i as u64*370}else{0})}else{None};
            self.place_card(shoe,(x+46.*(i as f32-2.),y),42.,c,ms,at,at.map(|q|q+280),false);
        }
        for j in 0..6{
            let (coords,active,w,bet)=if j==0{
                if folded!=0{continue}
                (&rows[1].cards[..],pot.turn.is_none()&&len==0,49.,0)
            }else{
                let Some(other)=&pot.others[j-1] else{continue};
                (&other.face[..],other.active&&len==0,if other.face[0]==0{24.}else{35.},other.stake)
            };
            let (a,b)=HOLD_POINTS[chair_index(chair,j)];
            let (mut cx,mut cy)=felt(a,b,0.902).unwrap_or((x+297.*a,y-297.*b));
            cx=cx.clamp(82.,942.);cy=cy.clamp(75.,620.);
            if (cx-x).abs()<131.+w && (cy-y).abs()<55.+w*0.66{
                cy=y+if cy>=y{54.+w*0.66}else{-54.-w*0.66};
            }
            // with real cards on the table only a ring says whose turn it is
            if self.shows{if active&&v.state==State::Playing{if let Some((x,y))=felt(a,b,0.905){self.ring(x,y,34.,5.,0x04121dcc);self.ring(x,y,34.,2.4,ICE)}}continue}
            if active{self.boxx(cx-w-6.,cy-w*0.72,w*2.+12.,w*1.44,6.,0x9DEBC399)}
            let first=(j+6-small as usize)%6;
            for (i,c) in coords.iter().copied().enumerate(){
                let release=opening.then_some(150+245*(first+6*i) as u64);
                let flip=(opening&&j==0).then_some(3090);
                self.place_card(shoe,(cx+(i as f32-0.5)*(w+1.),cy),w,c,ms,release,flip,active);
            }
            if bet>0{self.chips(cx+w+14.,cy,bet,9.)}
            if j==button as usize{
                self.circle(cx-w-14.,cy,9.,WARM);
                self.mid(cx-w-14.,cy-7.,12.,INK,"D",14.);
            }
        }
    }
}

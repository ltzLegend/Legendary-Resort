use crate::display::{Face,Public,CardRow};
use resort_games::table::{State,TableGame};
impl Game {
    fn press(&mut self,h:&mut Host<'_>,level:&mut u32,n:Nav){
        macro_rules! bj_press { ($s:ident)=>{{
            if n!=Nav::Back && $s.state==State::Playing && $s.game.dealing(h.time){return}
            let was=$s.game.inner.round();let asked=$s.game.inner.asking();
            $s.rail(h,n,true,false,level);
            if $s.game.inner.round()!=was{$s.game.opened(h.time)}else if asked&&!$s.game.inner.asking(){$s.game.answered(h.time)}
        }} }
        // while the dealer deals, turns, pays or clears, a button only asks him to be quick about it
        if crate::final41::moment()==2&&matches!(self,Self::G5(s) if s.game.inner.tour.is_some()){if matches!(n,Nav::Select|Nav::Go|Nav::Back){crate::final41::enough()}return}
        if n!=Nav::Back&&crate::display::show_busy(){crate::display::show_hurry();return}
        match self{
            Self::G6(s)=>s.cabinet(h,level,n),
            Self::G7(s)=>s.cabinet(h,level,n),
            // Y: the cards at once, from wherever he is
            Self::G8(s)=>{if n==Nav::Go&&s.state==State::Playing{for _ in 0..6{if s.picked()>=5{break}s.cabinet(h,level,Nav::Right)}s.cabinet(h,level,Nav::Select)}else{s.cabinet(h,level,n)}},
            Self::G0(s)=>bj_press!(s),
            Self::G10(s)=>bj_press!(s),
            Self::G11(s)=>bj_press!(s),
            Self::G12(s)=>bj_press!(s),
            Self::G2(s)=>s.rail(h,n,false,true,level),
            Self::G9(s)=>s.rail(h,n,false,true,level),
            Self::G1(s)=>s.rail(h,n,false,false,level),
            Self::G3(s)=>s.rail(h,n,false,false,level),
            Self::G4(s)=>uth_shown::press(s,h,n,level),
            Self::G5(s)=>{
                if n!=Nav::Back && s.game.holding(s.elapsed()){return}
                if s.game.inner.tour.is_some()&&matches!(s.state,State::Betting|State::Result{..}){
                    if n==Nav::Back{s.stand(h);}else if matches!(n,Nav::Select|Nav::Go){s.straight_on(h);if s.state==State::Playing{s.game.sync_press(s.elapsed())}}
                    return
                }
                let first=if s.game.seats[holdem::PLAYER].stack==0{s.game.stakes.min_buy}else{0};
                let old=(s.state,s.game.shown);
                s.rail_with_buyin(h,n,false,false,level,first);
                if s.state==State::Playing && (s.state,s.game.shown)!=old{s.game.sync_press(s.elapsed())}
            },
            Self::G13(s)=>s.rail(h,n,false,false,level),
        }
    }
    /// The tournament: the next hand is dealt by itself, a moment after the last one is cleared away.
    fn goes_on(&mut self,h:&mut Host<'_>,onward:&mut bool,wait:&mut Option<u32>,leaving:&mut bool){
        let Self::G5(s)=self else{return};
        if *leaving&&matches!(s.state,State::Betting|State::Result{..})&&!crate::display::show_busy(){*leaving=false;*wait=None;s.stand(h);return}
        if s.state==State::Playing{*onward=true}
        if !(*onward&&s.state==State::Betting&&s.game.can_start_empty()&&!crate::display::show_busy()){*wait=None;return}
        if h.time.wrapping_sub(*wait.get_or_insert(h.time))>=2200{*wait=None;s.straight_on(h);if s.state==State::Playing{s.game.sync_press(s.elapsed())}}
    }
    // Everything below is read-only. Hidden cards never enter the draw list.
    fn show_state(&self,l:&Site,level:u32)->Public{
        fn base<G:TableGame>(s:&Session<G>,l:&Site,level:u32)->Public{
            let lim=s.game.limits();
            let pending=matches!(s.state,State::Revealing{..});
            let age=match s.state{
                State::Revealing{until}=>s.game.reveal_ms().saturating_sub(until.saturating_sub(s.elapsed())),
                _=>s.elapsed(),
            };
            let offer=if l.min==0{lim.min+s.game.spots()[0].unit*level}else if matches!(l.game,0|29..=31){s.chip()}else{s.game.stake(&s.slip)};
            let mut result=LogLine::new();
            if matches!(s.state,State::Result{..}){s.game.result(&mut result)}
            Public{title:std::str::from_utf8(s.game.name()).unwrap_or("Legendary"),id:std::str::from_utf8(l.code).unwrap_or(""),
                state:s.state,bet:offer,age,limit:(lim.min,lim.max-if matches!(l.game,0|29..=31){s.game.spots().iter().skip(1).map(|x|x.max).sum::<u32>()}else{0}),chip:s.chip(),paid:if pending||s.in_round(){0}else{s.game.returned()},
                stake:s.game.staked(),cursor:if l.game==3 && s.state==State::Betting {
                    s.game.spots().iter().enumerate().filter(|(_,spot)|s.game.spot_open(spot.id))
                       .nth(s.picked()).map_or(usize::MAX,|(k,_)|k)
                }else{s.picked()},result:String::from_utf8_lossy(result.bytes()).into_owned(),
                single:matches!(l.game,0|29..=31),placed:if matches!(l.game,1|2|3|28|32){s.game.spots().iter().map(|x|s.placed(x.id)).collect()}else{vec![]},
                face:Face::None,ball:None,trail:[None;4],go:s.go(),pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9]}
        }
        macro_rules! bj { ($s:ident)=>{{
            let g=&$s.game.inner;
            let mut v=base($s,l,level);
            // the side bet on the sensor: what lies there, what it has brought, and the meter (nothing where there is no such bet)
            if $s.game.spots().len()>1{
                let on=if v.state==State::Betting{$s.extra()}else if matches!(v.state,State::Idle|State::Offered){[0;2]}else{$s.game.side};
                // the dealer's hands need to know what they bring before it is said (display.rs waits for the last word here)
                let back=if $s.in_round()||matches!(v.state,State::Result{..}){$s.game.side_paid}else{[0;2]};
                v.prog[..6].copy_from_slice(&[on[0],back[0],crate::progressive::dollars(crate::progressive::MEGA),on[1],back[1],(matches!(v.state,State::Result{..})||$s.in_round()&&$s.game.sides_known()) as u32]);
            }
            // insurance: what lies there, what has come back for it, and whether he is being asked
            if $s.in_round()||matches!(v.state,State::Result{..}){v.prog[6]=g.insurance();v.prog[7]=g.insurance_paid();v.prog[8]=if g.asking(){1+g.even_money() as u32}else if g.even_paid(){3}else{0}}
            let dealer=$s.game.dealer_view(v.state,v.age);
            // Each returned amount is private until settlement. Never expose a
            // resolved split outcome through a hidden card or amount label.
            if matches!(v.state,State::Result{..}){
                v.placed=g.hands().iter().map(|h|u32::try_from(h.bet as i64+h.delta).unwrap_or(0)).collect();
            }
            let mut r=vec![CardRow::new("Dealer",&dealer)];
            for (i,h) in g.hands().iter().enumerate(){
                let label=if g.hands().len()==1{"Your hand"}else if $s.state==State::Playing&&i==g.active(){"Playing"}else{["Hand 1","Hand 2","Hand 3","Hand 4"][i.min(3)]};
                r.push(CardRow::new(label,h.cards.as_slice()).with_bet(h.bet));
            }
            v.face=Face::Hands(r);v
        }}}
        macro_rules! bac { ($s:ident)=>{{
            let g=&$s.game;let mut v=base($s,l,level);
            let (p,b):(&[u8],&[u8])=if $s.in_round(){(&[0,0],&[0,0])}else{(g.player(),g.banker())};
            v.face=Face::Hands(vec![CardRow::new("Player",p),CardRow::new("Banker",b)]);v
        }}}
        macro_rules! wheel { ($s:ident,$mod:ident)=>{{
            let g=&$s.game;let mut v=base($s,l,level);
            let visible=!$s.in_round()&&g.spins()>0;
            // Read the one result drawn by Session. Only the current physical position
            // is allowed through to the animation until the session pays.
            if $s.in_round(){
                let at=|ms|crate::display::rolling(g.wheel_index(),resort_games::$mod::WHEEL.len(),ms);
                v.ball=Some(at(v.age));
                for (k,q) in v.trail.iter_mut().enumerate(){*q=Some(at(v.age.saturating_sub(7*(k as u64+1))))}
            }
            v.face=Face::Wheel(&resort_games::$mod::WHEEL,if visible{Some(g.wheel_index())}else{None});v
        }}}
        match self{
            Self::G0(s)=>bj!(s),Self::G10(s)=>bj!(s),Self::G11(s)=>bj!(s),Self::G12(s)=>bj!(s),
            Self::G1(s)=>bac!(s),Self::G13(s)=>bac!(s),
            Self::G2(s)=>wheel!(s,roulette),Self::G9(s)=>wheel!(s,single),
            Self::G3(s)=>{
                let mut p=base(s,l,level);
                if !s.in_round() && matches!(s.state,State::Betting|State::Result{..}){
                    let b=&s.game.bets;
                    let mut live=vec![b.pass,b.dont,b.come,b.dont_come,b.pass_odds,b.lay];
                    live.extend(b.place);live.push(b.field);live.extend(b.hard);
                    live.extend([b.any_seven,b.any_craps,b.yo,b.aces,b.twelve]);live.extend(b.come_odds);live.extend(b.dc_lay);
                    if s.state==State::Betting{
                       for (slot,&offer) in live.iter_mut().zip(p.placed.iter()){*slot=slot.saturating_add(offer)}
                    }
                    live.extend(b.come_on);live.extend(b.dc_on);
                    p.placed=live;
                }
                if matches!(s.state,State::Result{..}){
                    // bets that go on riding are neither won nor lost
                    let n=resort_games::table::TableGame::net(&s.game);p.stake=p.stake.max((-n).max(0) as u32);p.paid=(p.stake as i64+n).max(0) as u32;
                }
                p.face=Face::Dice(if s.in_round(){None}else{s.game.last()},if s.in_round(){None}else{s.game.point});p
            },
            Self::G4(s)=>{
                use resort_games::uth::{ANTE,TRIPS};
                let mut p=base(s,l,level);
                let dealt=s.in_round()||matches!(s.state,State::Result{..});
                let ante=s.placed(ANTE);
                let trips=s.placed(TRIPS);
                // [Ante, Blind, Trips, Play, timing stage, gross return x4].
                // Only the first four slots are wagers. A result channel is
                // zero until Session has released this hand for settlement.
                p.placed=vec![ante,ante,trips,0,0,0,0,0,0];
                p.prog=[s.placed(resort_games::uth::PROG),0,crate::progressive::dollars(crate::progressive::ROYAL),0,0,0,0,0,0];
                p.face=if dealt{
                    let g=&s.game;
                    p.placed[3]=g.inner.play;
                    p.placed[4]=g.stage;
                    p.age=g.age;
                    if matches!(s.state,State::Result{..}){
                        p.placed[5..9].copy_from_slice(&g.breakdown());p.prog[1]=g.inner.prog_paid+g.inner.envy;
                    }
                    let (dealer,board,hand)=g.cards();
                    Face::Hands(vec![CardRow::new("Dealer",&dealer),
                        CardRow::new("Board",&board),CardRow::new("Your hand",&hand)])
                }else{
                    p.age=0;p.stake=0;p.paid=0;
                    Face::Hands(vec![])
                };
                p
            },
            Self::G5(s)=>{
                let mut p=base(s,l,level);let g=&s.game;
                let me=&g.seats[holdem::PLAYER];
                let (duration,age)=g.window(s.elapsed());
                p.placed=vec![duration,age,g.small_blind() as u32,g.button as u32,me.folded as u32];
                let showdown=g.phase==holdem::Phase::Done&&g.seats.iter().filter(|a|!a.folded).count()>1;
                p.pot=Some(crate::display::Pot{
                    stack:me.stack,total:g.pot(),live:me.put_in,min:g.stakes.min_buy,
                    stacks:std::array::from_fn(|j|g.seats[(holdem::PLAYER+j)%holdem::SEATS].stack),
                    ins:std::array::from_fn(|j|g.seats[(holdem::PLAYER+j)%holdem::SEATS].put_in),won:std::array::from_fn(|j|g.seats[(holdem::PLAYER+j)%holdem::SEATS].won),
                    out:(0..holdem::SEATS).fold(0,|a,j|a|(g.seats[(holdem::PLAYER+j)%holdem::SEATS].folded as u8)<<j),act:if g.phase==holdem::Phase::Hand{((g.to_act+holdem::SEATS-holdem::PLAYER)%holdem::SEATS) as u8}else{255},tale:Default::default(),
                    others:std::array::from_fn(|j|{
                        let i=(holdem::PLAYER+j+1)%holdem::SEATS;
                        let s=&g.seats[i];
                        if s.folded||g.phase==holdem::Phase::Idle{return None}
                        Some(crate::display::Other{
                            face:if showdown{s.cards}else{[0,0]},
                            active:g.phase==holdem::Phase::Hand&&g.to_act==i,
                            stake:s.bet
                        })
                    }),
                    turn:if g.phase==holdem::Phase::Hand&&g.to_act!=holdem::PLAYER{
                        std::str::from_utf8(g.seats[g.to_act].name).ok()
                    }else{None},
                    tour:crate::final41::tourney(&g.inner)
                });
                p.face=Face::Hands(if g.phase==holdem::Phase::Idle{vec![]}else{vec![
                    CardRow::new("Board",&g.board[..g.shown]),CardRow::new("Your hand",&g.seats[holdem::PLAYER].cards)]});p
            },
            Self::G6(s)=>{
                let mut p=base(s,l,level);
                let g=&s.game;let age=g.reel_age();
                let mut wins=[0u8;3];
                if !s.in_round()&&age.is_some(){for (i,rows) in resort_games::reels::LINES_3.iter().enumerate(){
                    if g.wins[i]>0{for (r,&row) in rows.iter().enumerate(){wins[row as usize]|=1<<r;}}
                }}
                p.face=Face::Reels{art:if l.game>=19{l.game-19}else{l.game-8},cells:g.window.cells,wins,
                    age,step:600,free:None};p
            },
            Self::G7(s)=>{
                let mut p=base(s,l,level);
                let g=&s.game;let age=g.reel_age();
                let mut wins=[0u8;3];
                if age.is_some_and(|ms|ms>=2000){for rows in &resort_games::reels::LINES_5{
                    let (pay,_,n)=g.m.theme.line_pay(g.window.line(rows));
                    if pay>0{for (r,&row) in rows.iter().take(n).enumerate(){wins[row as usize]|=1<<r;}}
                }}
                p.face=Face::Reels{art:if l.game>=23{l.game-19}else{l.game-8},cells:g.window.cells,wins,
                    age,step:400,free:if g.in_feature&&age.is_some_and(|ms|ms>=2000){Some(g.free_left)}else{None}};p
            },
            Self::G8(s)=>{
                let mut p=base(s,l,level);let g=&s.game;
                p.face=Face::Poker(g.hand,g.held,if g.staked()==0{""}else{std::str::from_utf8(g.made().name()).unwrap_or("")});p
            }
        }
    }
    /// What the round will turn out to be, for the dealer's hands alone.
    fn secret(&self,v:&Public)->Option<Public>{
        let mut q=v.clone();q.state=State::Result{until:0};
        match self{
            Self::G1(s) if s.in_round()=>q.face=Face::Hands(vec![CardRow::new("Player",s.game.player()),CardRow::new("Banker",s.game.banker())]),
            Self::G13(s) if s.in_round()=>q.face=Face::Hands(vec![CardRow::new("Player",s.game.player()),CardRow::new("Banker",s.game.banker())]),
            Self::G3(s) if s.in_round()=>{q.face=Face::Dice(s.game.last(),s.game.point);q.placed=Self::riding(&s.game.bets)},
            Self::G4(s) if s.in_round()=>{q.state=v.state;if let Face::Hands(r)=&mut q.face{if r.len()==3{r[2]=CardRow::new("Your hand",&s.game.inner.player);q.spare=s.game.inner.others}}}
            _=>return None
        }
        Some(q)
    }
    fn riding(b:&resort_games::craps::Layout)->Vec<u32>{
        let mut live=vec![b.pass,b.dont,b.come,b.dont_come,b.pass_odds,b.lay];
        live.extend(b.place);live.push(b.field);live.extend(b.hard);
        live.extend([b.any_seven,b.any_craps,b.yo,b.aces,b.twelve]);live.extend(b.come_odds);live.extend(b.dc_lay);
        live.extend(b.come_on);live.extend(b.dc_on);live
    }
    /// Between two hands of blackjack: whoever of the house's guests sits at the table is in the next one.
    #[cfg(not(test))]
    fn company(&mut self){
        let (own,chairs)=crate::display::company();
        macro_rules! come{($s:ident)=>{if matches!($s.state,State::Betting|State::Idle|State::Offered){$s.game.company(own,chairs)}}}
        match self{Self::G0(s)=>come!(s),Self::G10(s)=>come!(s),Self::G11(s)=>come!(s),Self::G12(s)=>come!(s),_=>{}}
    }
    #[cfg(not(test))]
    fn present(&self,l:&Site,time:u32,level:u32){
        let snapshot=self.show_state(l,level);
        crate::display::mates21(match self{Self::G0(s)=>&s.game.mates,Self::G10(s)=>&s.game.mates,Self::G11(s)=>&s.game.mates,Self::G12(s)=>&s.game.mates,_=>&[]});
        crate::display::secret(self.secret(&snapshot));
        macro_rules! news{($s:ident,$mod:ident)=>{Some(crate::news::Wheel{round:$s.in_round(),betting:$s.state==State::Betting,number:resort_games::$mod::WHEEL[$s.game.wheel_index()],
            left:if let State::Revealing{until}=$s.state{until.saturating_sub($s.elapsed())}else{0}})}}
        // where the wheel has a dealer of flesh and blood he tells it himself (stage.rs), elsewhere it hears the plain news
        if let Some(w)=match self{Self::G2(s)=>news!(s,roulette),Self::G9(s)=>news!(s,single),_=>None}{
            if crate::adapter::things::real(snapshot.id)&&crate::news::wheels_turn(){crate::news::set(w)}
            else{for l in crate::news::wheel(snapshot.id,w){crate::bridge::tell("legendary.roulette",&l)}}
        }
        crate::display::emit(time,&snapshot)
    }
}
#[cfg(test)] mod graphics_cases{include!("visuals.rs");}

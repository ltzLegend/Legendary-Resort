//! Table 16. Uth owns every wager and card; Session owns all transfers and retries.
//! Extends the 06-Ultimate Shown adapter to cover opening and checked streets.
//! Only visible faces leave this module, in guest-left to guest-right board order.
use resort_games::{
    core_lib::{Bank,LogLine},
    poker::{best,write_cards},
    table::{Actions,Lines,Nav,Refusal,Session,State,Step,TableGame,TableHost},
    uth::{self,Street,Uth},
    wager::{BetSlip,Limits,Odds,SlipError,Spot},
};
const PEEK:u64=2025; // 180 ms pickup, nine pitches 200 ms apart, 245 ms flight.
const READY:u64=2410;
const CHECK_LEAD:u64=300;
const PLAY_LEAD:u64=700;
const STREET:u64=800;
const DEALER:u64=900;
const SETTLE:u64=400;
const OPEN:u32=1;
const FLOP:u32=2;
const RIVER:u32=3;
const EARLY:u32=4;
const MIDDLE:u32=5;
const LATE:u32=6;
const FOLDED:u32=7;

pub(super) struct Shown{
    pub(super) inner:Uth,
    pub(super) stage:u32,
    pub(super) age:u64,
    now:u64,
    from:u64,
    rail_time:Option<u32>,
    told:u32,
}
impl Shown{
    pub(super) fn new(inner:Uth)->Self{
        Self{inner,stage:0,age:0,now:0,from:0,rail_time:None,told:0}
    }
    fn enter(&mut self,stage:u32){
        self.stage=stage;
        self.from=self.now;
        self.rail_time=None;
        self.age=0;
    }
    fn sample(&mut self,t:u64){self.now=t;self.age=t.saturating_sub(self.from)}
    fn locked(&self)->bool{
        self.age<match self.stage{
            OPEN=>READY, FLOP=>CHECK_LEAD+STREET, RIVER=>CHECK_LEAD+2*STREET,
            _=>0
        }
    }
    fn dealer_at(&self)->u64{
        PLAY_LEAD+STREET*match self.stage{EARLY=>3,MIDDLE=>2,_=>0}
    }
    // A familiar card back (zero), never a future community face.
    pub(super) fn shown(&self)->usize{
        match self.stage{
            FLOP=>if self.age<CHECK_LEAD{0}else{3},
            RIVER=>if self.age<CHECK_LEAD{3}else if self.age<CHECK_LEAD+STREET{4}else{5},
            EARLY=>if self.age<PLAY_LEAD{0}else if self.age<PLAY_LEAD+STREET{3}
                   else if self.age<PLAY_LEAD+2*STREET{4}else{5},
            MIDDLE=>if self.age<PLAY_LEAD{3}else if self.age<PLAY_LEAD+STREET{4}else{5},
            LATE|FOLDED=>5,
            _=>0
        }
    }
    /// What came out of the meter leaves it, once: a tenth or all of it.
    fn meter_paid(&mut self){
        let g=&self.inner;
        if g.street==Street::Done&&g.prog>0&&g.prog_paid>0&&self.told!=g.prog_paid{
            self.told=g.prog_paid;
            let v=g.first_five();
            if v.class()==resort_games::poker::Class::StraightFlush{crate::progressive::hit(g.prog_paid,v.is_royal())}
        }
        // somebody else has it: he takes his part of the meter, the envy is for the one who plays
        else if g.street==Street::Done&&g.envy>0&&self.told!=g.envy{
            self.told=g.envy;let royal=g.neighbour().is_some_and(|v|v.is_royal());
            crate::progressive::hit(if royal{g.meter}else{g.meter/10},royal)
        }
    }
    fn dealer_visible(&self)->bool{
        matches!(self.stage,EARLY|MIDDLE|LATE|FOLDED)&&self.age>=self.dealer_at()
    }
    fn player_visible(&self)->bool{self.stage!=0&&(self.stage!=OPEN||self.age>=PEEK)}
    pub(super) fn cards(&self)->([u8;2],[u8;5],[u8;2]){
        let up=self.shown();
        let mut board=[0;5];
        board[..up].copy_from_slice(&self.inner.board[..up]);
        (if self.dealer_visible(){self.inner.dealer}else{[0;2]},
            board,if self.player_visible(){self.inner.player}else{[0;2]})
    }
    // A result-only breakdown for the four physical bet markers. Uses the same
    // hand ranks and odds as Uth. Never feed this into settlement or the ledger.
    pub(super) fn breakdown(&self)->[u32;4]{
        let g=&self.inner;
        let player=g.hand(&g.player);
        let mut paid=[0;4];
        if let Some(o)=uth::trips_odds(player){paid[2]=g.trips+o.winnings(g.trips)}
        if !g.folded{
            let dealer=g.hand(&g.dealer);
            let qualifies=g.qualifies();
            paid[0]=if !qualifies||player==dealer{g.ante}else if player>dealer{2*g.ante}else{0};
            if player>=dealer{
                paid[1]=g.ante;
                paid[3]=g.play;
                if player>dealer{
                    paid[1]+=uth::blind_odds(player).map_or(0,|o|o.winnings(g.ante));
                    paid[3]+=g.play;
                }
            }
        }
        if paid.iter().sum::<u32>()+g.prog_paid+g.envy==g.returned(){paid}else{[0;4]}
    }
}

// The live rail precedes Session::tick, while queued inputs follow animate().
// Advance the gate to the current press and rebase accepted actions on the
// sampled Session clock, even when the preceding input was many frames ago.
pub(super) fn press(s:&mut Session<Shown>,h:&mut dyn TableHost,n:Nav,level:&mut u32){
    let now=h.now_ms();
    if s.state==State::Playing{
        if let Some(t)=s.game.rail_time{
            let dt=now.wrapping_sub(t);
            if dt<=i32::MAX as u32 {s.game.age=s.game.age.max(dt as u64)}
        }
    }
    let before=(s.state,s.game.stage);
    // the bet on the progressive is always the same: once more on the same place takes it off again
    if s.state==State::Betting&&n==Nav::Select&&s.picked()==uth::PROG as usize{
        let spot=&uth::SPOTS[uth::PROG as usize];
        if s.slip.amount(uth::PROG)>0{s.slip.remove(spot,spot.max)}else{let _=s.slip.add(spot,spot.min,uth::LIMITS);}
        return
    }
    s.rail(h,n,false,false,level);
    if before!=(s.state,s.game.stage)&&s.in_round(){
        let t=s.elapsed();
        s.game.from=t;
        s.game.sample(t);
        s.game.rail_time=Some(now);
    }
}

impl TableGame for Shown{
    fn name(&self)->&'static [u8]{self.inner.name()}
    fn start_label(&self)->&'static [u8]{self.inner.start_label()}
    fn spots(&self)->&'static [Spot]{self.inner.spots()}
    fn limits(&self)->Limits{self.inner.limits()}
    fn chips(&self)->&'static [u32]{self.inner.chips()}
    fn stake(&self,s:&BetSlip)->u32{self.inner.stake(s)}
    fn check(&self,s:&BetSlip)->Result<(),SlipError>{self.inner.check(s)}
    fn pays(&self,s:&Spot)->Option<Odds>{self.inner.pays(s)}
    fn start(&mut self,s:&BetSlip)->Step{
        self.inner.meter=crate::progressive::dollars(crate::progressive::ROYAL);self.inner.company=crate::display::neighbours16();
        #[cfg(not(test))]if let Some(c)=crate::adapter::next_cards().filter(|c|c.len()>=9){self.inner.stack(&c)}
        let step=self.inner.start(s);
        self.told=0;
        if self.inner.prog>0{crate::progressive::fed()}
        self.enter(OPEN);
        step
    }
    fn actions(&self,h:&mut dyn Bank,a:&mut Actions){
        if !self.locked(){self.inner.actions(h,a)}
    }
    fn act(&mut self,h:&mut dyn Bank,id:u8)->Result<Step,Refusal>{
        if self.locked(){return Err(Refusal::Unavailable)}
        let prior=self.inner.street;
        let step=self.inner.act(h,id)?;
        self.meter_paid();
        self.enter(match (id,prior){
            (uth::CHECK,Street::Preflop)=>FLOP,
            (uth::CHECK,_)=>RIVER,
            (uth::FOLD,_)=>FOLDED,
            (_,Street::Preflop)=>EARLY,
            (_,Street::Flop)=>MIDDLE,
            _=>LATE,
        });
        Ok(step)
    }
    fn reveal_ms(&self)->u64{
        if self.inner.street==Street::Done{self.dealer_at()+DEALER+SETTLE}else{0}
    }
    fn advance(&mut self,h:&mut dyn Bank,t:u64)->Option<Step>{
        self.sample(t);
        self.inner.advance(h,t)
    }
    fn animate(&mut self,t:u64){
        self.sample(t);
        self.inner.animate(t)
    }
    fn describe(&self,hidden:bool,out:&mut Lines){
        if !hidden{return self.inner.describe(false,out)}
        let g=&self.inner;
        let up=self.shown();
        let player=out.next();
        player.text(b"You: ");
        if self.player_visible(){write_cards(&g.player,player)}else{player.text(b"? ?");}
        if up>=3{
            let mut shown=[0;7];
            shown[..2].copy_from_slice(&g.player);
            shown[2..up+2].copy_from_slice(&g.board[..up]);
            player.text(b"  (");best(&shown[..up+2]).write(player);player.text(b")");
        }
        let board=out.next();
        board.text(b"Board: ");write_cards(&g.board[..up],board);
        for i in up..5{if i>0{board.text(b" ");}board.text(b"?");}
        let dealer=out.next();dealer.text(b"Dealer: ");
        if self.dealer_visible(){write_cards(&g.dealer,dealer)}else{dealer.text(b"? ?");}
        let bets=out.next();
        bets.text(b"Ante ").dollars(g.ante as i64).text(b"  Blind ").dollars(g.ante as i64);
        if g.trips>0{bets.text(b"  Trips ").dollars(g.trips as i64);}
        if g.prog>0{bets.text(b"  Progressive ").dollars(g.prog as i64);}
        if g.play>0{bets.text(b"  Play ").dollars(g.play as i64);}
        if g.folded{out.next().text(b"Folded");}
    }
    fn finish_now(&mut self)->Option<u32>{let r=self.inner.finish_now();if r.is_some(){self.meter_paid()}r}
    fn result(&self,out:&mut LogLine){self.inner.result(out)}
    fn staked(&self)->u32{self.inner.staked()}
    fn returned(&self)->u32{self.inner.returned()}
}

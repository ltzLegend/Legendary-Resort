// The four rulesets still own their shoe, payout, extra wagers and decisions.
// Session is the only owner of settlement, pending money and retry/walk-away.
use crate::display::Seat21;
use resort_games::{core_lib::{Bank,LogLine},cards::Cards,table::{Actions,Lines,Refusal,State,Step,TableGame},wager::{Spot,Limits,BetSlip}};

// The table shows the deal at this pace too (display::PACE), and in the tests as written.
const fn paced(ms:u64)->u64{ms*crate::display::PACE.0/crate::display::PACE.1}
const DEALER_MS:u64=paced(if cfg!(all(test,not(paced))){600}else{420});
const FIRST:u64=paced(180+245);
/// And after he has drawn a pair apart.
const PARTED:u64=paced(crate::display::PAIR as u64+245);
/// The first card of a hand comes after his wave.
const OPENING:u64=paced(crate::display::BEFORE as u64+245);
const SPACING:u64=paced(300);
const AGAIN:u64=paced(crate::display::AGAIN as u64);

/// The two side bets at the blackjack tables of the main floor (24 Dec 2026, the owner's wish, as he deals them): both on his first two cards and the
/// dealer's open one, both settled right after the deal.
/// "Legendary 7's", on the red sensor at his right: five dollars, no more and no less, so its pays are dollars. The bet itself does not come back. Three
/// sevens of diamonds take the Mega, three of another suit the Major, three of one colour the Minor; a third seven counts only after two of his own.
pub(super) const SEVENS:Spot=Spot::new(1,b"Legendary 7's",resort_games::wager::Odds::EVEN,5,5,5);
/// "Triple Legend", the spot at his left: flush 5 to 1, straight 10, three of a kind 20, straight flush 30.
pub(super) const TRIPLE:Spot=Spot::new(2,b"Triple Legend",resort_games::wager::Odds::EVEN,5,5,25);
/// What the sevens bring with the three meters so high, by what, and which meter falls.
pub(super) fn sevens(c:[u8;3],meters:[u32;3])->(u32,&'static str,Option<usize>){
    use crate::progressive::{MEGA,MAJOR,MINOR};
    let seven=|c:u8|resort_games::cards::rank(c)==7;let suit=resort_games::cards::suit;
    match (seven(c[0]) as u8+seven(c[1]) as u8,seven(c[2])){
        (0,_)=>(0,"",None),(1,_)=>(10,"a seven",None),(_,false)=>(125,"two sevens",None),
        _=>{let s=c.map(suit);let red=s.map(|s|matches!(s,1|2));
            if s[0]==s[1]&&s[1]==s[2]{if s[0]==2{(meters[0],"three sevens of diamonds",Some(MEGA))}else{(meters[1],"three suited sevens",Some(MAJOR))}}
            else if red[0]==red[1]&&red[1]==red[2]{(meters[2],"three sevens of one color",Some(MINOR))}else{(1000,"three sevens",None)}}
    }
}
/// What the three card bonus pays to one, and for what; nothing when it loses.
pub(super) fn triple(c:[u8;3])->(u32,&'static str){
    let mut r=c.map(resort_games::cards::rank);r.sort_unstable();let flush=c.iter().all(|&q|resort_games::cards::suit(q)==resort_games::cards::suit(c[0]));
    let straight=r[0]+1==r[1]&&r[1]+1==r[2]||r==[1,12,13];
    if flush&&straight{(30,"a straight flush")}else if r[0]==r[2]{(20,"three of a kind")}else if straight{(10,"a straight")}else if flush{(5,"a flush")}else{(0,"")}
}
/// How long the dealer is busy with the side bets after the deal, by the clock on the wall (solid_play.rs moves his hand by the same plan).
pub(crate) fn settling(bet:[u32;2],back:[u32;2])->u64{crate::display::asides(bet,back).1 as u64}
pub(super) struct Reveal<G>{
    pub(super) inner:G,
    /// The side bets of this hand (the sevens, the three card bonus), what they bring, and by what.
    pub(super) side:[u32;2],pub(super) side_paid:[u32;2],pub(super) side_name:[&'static str;2],
    /// How long this hand has been going by the table's clock.
    began:Option<u64>,since:u64,
    /// When he has answered the question about insurance (by the clock of the buttons).
    peeked:Option<u32>,
    /// So long the dealer then looks at his second card and takes a lost insurance.
    quiet:u64,
    /// With a ten up he looks for a blackjack before anybody plays: so long after the deal and the side bets.
    check:u64,
    opening:Option<u32>,
    intro:u64,
    // A rail press can precede Session::tick. Arm on that tick, never on the
    // previous frame's time, including after a long frame or clock wrap.
    start:Option<u64>,
    age:u64,
    /// The high limit room has its own layout; an ace lies before the dealer.
    salon:bool,ace:bool,
    /// The other guests in this hand (display's bj_company.rs), and the player's own chair. Between two hands: who will be in the next one, with his bet.
    pub(super) mates:Vec<Seat21>,own:u8,dice:u32,
}
impl<G> std::ops::Deref for Reveal<G>{
    type Target=G;
    fn deref(&self)->&G{&self.inner}
}
impl<G> Reveal<G>{
    pub(super) fn new(inner:G)->Self{Self{inner,side:[0;2],side_paid:[0;2],side_name:[""; 2],began:None,since:0,peeked:None,quiet:0,check:0,opening:None,intro:0,start:None,age:0,salon:false,ace:false,mates:vec![],own:3,dice:0x9E37_79B9}}
    /// The round's money with that of the side bets, when the round is over.
    fn with_side(&self,step:Step)->Step{match step{Step::Settled(t)=>Step::Settled(t+self.side_paid.iter().sum::<u32>()),s=>s}}
    /// The deal, and what the dealer has to do with the side bets after it.
    fn first(&self)->u64{self.laid()+settling(self.side,self.side_paid)}
    /// When the last card of the opening lies there: with a full table it takes longer.
    fn laid(&self)->u64{if self.mates.is_empty(){OPENING+3*SPACING}else{paced(crate::display::opened(self.salon,&crate::display::served(self.own,&self.mates)) as u64)}}
    /// How long the others have their turns: those before the player, and those after him.
    fn before(&self)->u64{crate::display::with_all(self.salon,self.mates.iter().filter(|m|m.chair>self.own))}
    fn after(&self)->u64{crate::display::with_all(self.salon,self.mates.iter().filter(|m|m.chair<self.own))}
    pub(super) fn opened(&mut self,now:u32){self.opening=Some(now)}
    pub(super) fn dealing(&self,now:u32)->bool{
        // under an ace the question comes first, and only then the first guest
        self.opening.is_some_and(|t|(now.wrapping_sub(t) as u64)<self.first()+self.check+if self.ace{0}else{self.before()})||self.peeked.is_some_and(|t|(now.wrapping_sub(t) as u64)<self.quiet+self.before())
    }
    pub(super) fn answered(&mut self,now:u32){self.peeked=Some(now)}
    /// The four cards lie there and the side bets have been settled: now it may be said what they brought.
    pub(super) fn sides_known(&self)->bool{self.since>=self.first()}
    /// `split`: he draws the pair apart first. `out`: so many of the player's hands went over 21 just now and are taken off the felt before the dealer goes on.
    fn prepare(&mut self,step:Step,added:usize,split:bool,out:usize){
        if matches!(step,Step::Settled(_)){
            self.intro=if added>=4&&!split{self.first()+self.check+self.before()}else if added==0{0}else{(if split{PARTED}else{FIRST})+AGAIN*(added as u64-1)};
            self.intro+=self.after()+out as u64*crate::display::sweep_own(self.salon,self.own) as u64;
            self.start=None;
            self.age=0;
        }
    }
    fn open(&self,len:usize,age:u64)->usize{
        if age<self.intro {1.min(len)} else {
            (2+((age-self.intro)/DEALER_MS).min(len as u64) as usize).min(len)
        }
    }
}
/// A number below `n`, for what the others do.
fn roll(dice:&mut u32,n:u32)->u32{*dice^=*dice<<13;*dice^=*dice>>17;*dice^=*dice<<5;(*dice>>8)%n.max(1)}
/// What somebody bets at a table that begins at `min`: even sums, so that a blackjack is paid in whole dollars.
fn bet21(dice:&mut u32,min:u32)->u32{min*[1,1,2,2,3,5,5,10][roll(dice,8) as usize]}
/// Whether a guest who knows the game takes a card with this hand against that open card.
pub(super) fn asks21(cards:&[u8],up:u8)->bool{
    let c=resort_games::blackjack::count(cards);let u=resort_games::cards::rank(up).min(10);let strong=u==1||u>=7;
    if c.total>=21{false}else if c.soft{c.total<18||c.total==18&&(u==1||u>=9)}else if c.total<12{true}else if c.total==12{strong||u<4}else{c.total<17&&strong}
}
/// What comes back to him: his bet and the win, his bet, or nothing.
pub(super) fn back21(bet:u32,cards:&[u8],house:resort_games::blackjack::Count)->u32{
    let c=resort_games::blackjack::count(cards);
    if c.total>21{0}else if c.blackjack{if house.blackjack{bet}else{bet/2*5}}else if house.blackjack{0}else if house.total>21||c.total>house.total{2*bet}else if c.total==house.total{bet}else{0}
}
/// The table he sits at, for the screen that shows what has been won there.
fn table_number()->u8{
    #[cfg(test)]{9}
    #[cfg(not(test))]{crate::adapter::viewer_table().and_then(|t|std::str::from_utf8(t).ok()).and_then(|t|t.parse().ok()).unwrap_or(0)}
}
macro_rules! blackjack {
    ($rule:ident,$seven:expr) => {
        impl Reveal<resort_games::$rule::Blackjack>{
            // Only the up card and a face-down sentinel leave the adapter
            // during a player's turn. Never copy unseen values into the UI.
            pub(super) fn dealer_view(&self,state:State,age:u64)->Vec<u8>{
                let d=self.inner.dealer();
                let count=match state{
                    State::Playing=>1.min(d.len()),
                    State::Revealing{..}=>self.open(d.len(),age),
                    State::Result{..}=>d.len(),
                    _=>return Vec::new()
                };
                let mut v=d[..count].to_vec();
                if count==1 && d.len()>=2{v.push(0)}
                v
            }
            /// So many of his hands have gone over 21.
            fn over21(&self)->usize{self.inner.hands().iter().filter(|h|resort_games::blackjack::count(h.cards.as_slice()).total>21).count()}
            fn player_cards(&self)->usize{
                self.inner.hands().iter().map(|h|h.cards.as_slice().len()).sum()
            }
            /// Between two hands: who sits there now is in the next one, with a bet of his own.
            pub(super) fn company(&mut self,own:u8,chairs:u8){
                self.own=own;let there=|c:u8|chairs>>(c-1)&1!=0&&c!=own;self.mates.retain(|m|there(m.chair));
                for m in &mut self.mates{if !m.cards.is_empty(){m.cards.clear();m.back=0;m.plays=false;if roll(&mut self.dice,3)==0{m.bet=bet21(&mut self.dice,resort_games::$rule::MIN_BET)}}}
                for c in 1..=5u8{if there(c)&&!self.mates.iter().any(|m|m.chair==c){let bet=bet21(&mut self.dice,resort_games::$rule::MIN_BET);self.mates.push(Seat21{chair:c,bet,..Seat21::default()})}}
            }
            /// The whole hand of each of them, out of the same shoe: two cards, and what he asks for against the dealer's open one.
            fn decide(&mut self){
                if self.mates.is_empty(){return}
                let up=self.inner.dealer().first().copied().unwrap_or(0);let caught=resort_games::$rule::count(self.inner.dealer()).blackjack;
                let mut mates=std::mem::take(&mut self.mates);mates.sort_by_key(|m|std::cmp::Reverse(m.chair));
                for m in &mut mates{m.cards=vec![self.inner.shoe.draw(),self.inner.shoe.draw()];m.back=0;m.plays=!caught&&!resort_games::blackjack::count(&m.cards).blackjack}
                for m in mates.iter_mut().filter(|m|m.plays){while m.cards.len()<8&&asks21(&m.cards,up){m.cards.push(self.inner.shoe.draw())}}
                self.mates=mates;if self.inner.phase()==resort_games::$rule::Phase::Done{self.settle()}
            }
            /// The hand is over: what each of them gets. When nobody was left to play against, the dealer has not drawn.
            fn settle(&mut self){
                if self.mates.is_empty(){return}
                if !self.mates.iter().any(|m|m.plays&&resort_games::blackjack::count(&m.cards).total<=21){self.inner.undraw()}
                let house=resort_games::blackjack::count(self.inner.dealer());for m in &mut self.mates{m.back=back21(m.bet,&m.cards,house)}
            }
        }
        impl TableGame for Reveal<resort_games::$rule::Blackjack>{
            fn name(&self)->&'static [u8]{self.inner.name()}
            fn start_label(&self)->&'static [u8]{self.inner.start_label()}
            fn spots(&self)->&'static [Spot]{static ALL:[Spot;3]=[resort_games::$rule::SPOTS[0],SEVENS,TRIPLE];if $seven{&ALL}else{self.inner.spots()}}
            fn limits(&self)->Limits{let l=self.inner.limits();Limits{max:l.max+if $seven{SEVENS.max+TRIPLE.max}else{0},..l}}
            fn chips(&self)->&'static [u32]{self.inner.chips()}
            fn start(&mut self,slip:&BetSlip)->Step{
                let side=if $seven{[slip.amount(SEVENS.id),slip.amount(TRIPLE.id)]}else{[0;2]};let mut own=*slip;if side!=[0;2]{own=BetSlip::default();let _=own.add(&self.inner.spots()[0],slip.amount(0),self.inner.limits());}
                #[cfg(not(test))]if let Some(c)=crate::adapter::next_cards(){self.inner.shoe.stack(&c,resort_games::cards::card(10,1));}
                self.salon=!$seven;self.inner.others=!self.mates.is_empty();
                let step=self.inner.start(&own);
                self.ace=self.inner.dealer().first().is_some_and(|&c|resort_games::cards::rank(c)==1);self.decide();
                self.side=side;self.side_paid=[0;2];self.side_name=[""; 2];self.began=None;self.since=0;self.peeked=None;self.quiet=0;self.check=if self.inner.dealer().first().is_some_and(|&c|resort_games::cards::rank(c)>=10){(crate::display::GAP+crate::display::peek_for(0,0)) as u64}else{0};
                if side!=[0;2]{
                    let h=self.inner.hands().first().map_or([0;2],|h|{let c=h.cards.as_slice();[c.first().copied().unwrap_or(0),c.get(1).copied().unwrap_or(0)]});let c=[h[0],h[1],self.inner.dealer().first().copied().unwrap_or(0)];
                    if side[0]>0{
                        use crate::progressive as p;p::fed7();let (paid,name,falls)=sevens(c,[p::MEGA,p::MAJOR,p::MINOR].map(p::dollars));
                        if let Some(k)=falls{p::hit7(k,paid,table_number())}self.side_paid[0]=paid;self.side_name[0]=name;
                    }
                    if side[1]>0{let (odds,name)=triple(c);if odds>0{self.side_paid[1]=side[1]*(odds+1);self.side_name[1]=name}}
                }
                let step=self.with_side(step);
                // A natural still needs the four-card opening deal.
                self.prepare(step,4,false,0);
                step
            }
            fn actions(&self,bank:&mut dyn Bank,out:&mut Actions){self.inner.actions(bank,out)}
            fn act(&mut self,bank:&mut dyn Bank,id:u8)->Result<Step,Refusal>{
                let before=self.player_cards();let asked=self.inner.asking();let out=self.over21();
                self.inner.others=self.mates.iter().any(|m|m.plays&&resort_games::blackjack::count(&m.cards).total<=21);
                let step=self.inner.act(bank,id)?;let step=self.with_side(step);if matches!(step,Step::Settled(_)){self.settle()}
                let out=if self.mates.is_empty()&&self.inner.hands().len()<2{0}else{self.over21().saturating_sub(out)};
                self.prepare(step,self.player_cards().saturating_sub(before),id==resort_games::$rule::Action::Split as u8,out);
                if asked{self.quiet=if self.inner.even_paid()&&!self.mates.iter().any(|m|m.plays){0}else{crate::display::peek_for(self.inner.insurance(),self.inner.insurance_paid()) as u64};self.intro=self.quiet+self.before()+self.after()}
                Ok(step)
            }
            fn finish_now(&mut self)->Option<u32>{let t=self.inner.finish_now().map(|t|t+self.side_paid.iter().sum::<u32>());if t.is_some(){self.settle()}t}
            // every hand of his own after the first is settled by itself as well
            fn result_ms(&self)->u64{
                let hands=self.inner.hands().len();let own=if self.mates.is_empty()&&hands<2{1}else{hands-self.over21()};
                crate::display::settling_all(own,self.mates.iter().filter(|m|!m.plays||resort_games::blackjack::count(&m.cards).total<22).count())
            }
            fn reveal_ms(&self)->u64{
                if self.inner.phase()!=resort_games::$rule::Phase::Done{return 0}
                self.intro+DEALER_MS*self.inner.dealer().len().saturating_sub(1) as u64
            }
            fn animate(&mut self,now:u64){
                self.inner.animate(now);self.since=now.saturating_sub(*self.began.get_or_insert(now));
                if self.inner.phase()==resort_games::$rule::Phase::Done{
                    self.age=now.saturating_sub(*self.start.get_or_insert(now));
                }
            }
            fn describe(&self,hidden:bool,out:&mut Lines){
                if !hidden || self.inner.phase()!=resort_games::$rule::Phase::Done{
                    self.inner.describe(hidden,out);
                    return
                }
                let d=self.inner.dealer();
                let mut shown=Cards::new();
                for &c in &d[..self.open(d.len(),self.age)]{shown.push(c)}
                let l=out.next();
                l.text(b"Dealer: ");
                shown.write(l,None);
                if self.age<self.intro {l.text(b"  ?");}
                else{l.text(b"  (").int(resort_games::$rule::count(shown.as_slice()).total as i64).text(b")");}
                for h in self.inner.hands(){
                    let l=out.next();
                    l.text(b"You: ");
                    h.cards.write(l,None);
                    l.text(b"  bet ").dollars(h.bet as i64);
                }
            }
            fn result(&self,out:&mut LogLine){self.inner.result(out);for (k,name) in [b"7's " as &[u8],b"Triple Legend "].into_iter().enumerate(){if self.side_paid[k]>0{out.text(b"   ").text(name).dollars(self.side_paid[k] as i64);}}}
            fn staked(&self)->u32{self.inner.staked()+self.side.iter().sum::<u32>()}
            fn returned(&self)->u32{self.inner.returned()+self.side_paid.iter().sum::<u32>()}
        }
    }
}
blackjack!(blackjack,true);
blackjack!(bj100,false);
blackjack!(bj500,false);
blackjack!(bj1000,false);
#[cfg(test)]mod tests{include!("bj_reveal_tests.rs");}

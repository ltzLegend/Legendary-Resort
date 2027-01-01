use super::*;
use Role::*;
#[derive(Default)]
pub(super) struct Lines{
    pub npc:Id,pub index:usize,pub since:u32,pub mode:u8,choice:usize
}
const STOPS:[Text;6]=[c"Maree Spa",c"Main floor table games",c"Single-zero roulette",c"High-limit slots bar",c"High-limit tables bar",c"Cashier on the main aisle"];
/// Whom he may talk to, by the words of the prompt. Guests are left alone.
pub(super) fn staff(r:Role)->Option<&'static str>{Some(match r{Desk=>"the front desk",Bell=>"the bellman",Concierge=>"the concierge",Floor=>"security",Host=>"your host",
    SlotsBar|TablesBar|Sky=>"the bartender",Dealer=>"the dealer",_=>return None})}
/// The same, but in the gym he who stands there with the duties of a concierge is the trainer. Whoever makes the shakes there is asked for one and for nothing else (plugins/moves).
pub(super) fn called(s:&Spot)->Option<&'static str>{if s.id==c"V17"{Some("the trainer")}else if s.id==c"V29"{None}else{staff(s.role)}}
fn title(r:Role)->Text{match r{
    Desk=>c"LEGENDARY    /    FRONT DESK",Bell=>c"BELL SERVICE",Concierge=>c"CONCIERGE",Floor=>c"CASINO    /    FLOOR SECURITY",
    SlotsBar=>c"HIGH LIMIT    /    SLOTS BAR",TablesBar=>c"HIGH LIMIT    /    TABLES BAR",
    Host=>c"HIGH LIMIT    /    HOST",Dealer=>c"HIGH LIMIT    /    ROULETTE",Sky=>c"SKY BAR",
    SlotsFan=>c"SLOTS    /    GUEST",TableFan=>c"TABLE GAMES    /    GUEST",PokerFan=>c"POKER    /    GUEST",
    MatchFan=>c"SPORTS LOUNGE    /    GUEST",LoungeFan=>c"SKY LOUNGE    /    GUEST",
    Sports=>c"SPORTS LOUNGE    /    GUEST",Pit=>c"TABLE GAMES    /    GUEST",Dance=>c"DANCE FLOOR    /    GUEST",
    _=>c"LEGENDARY    /    GUEST"
}}
fn invitation(r:Role,h:u32)->Text{match r{
    Bell|Concierge|Desk if h<12=>c"Good morning. Where are you headed?",
    Bell|Concierge|Desk if h<18=>c"Good afternoon. May I show you around?",
    Bell|Concierge|Desk=>c"Welcome to Legendary. May I help?",
    Floor=>c"Looking for a particular table?",
    Host=>c"Welcome upstairs. Which room?",
    Dealer=>c"Ask the dealer about this wheel",
    SlotsBar|TablesBar|Sky=>c"Talk to the bartender",
    _=>c"Say hello"
}}
pub(super) fn greeting(r:Role,h:u32)->Text {match r{
    Bell=>c"Welcome in. Checking in or heading to the casino?",
    Floor=>c"Welcome. Table games are straight ahead.",
    Host=>c"Welcome upstairs. Slots or table games?",
    Dealer=>c"Single zero. A hundred to join us.",
    TablesBar=>c"Welcome. Watching the wheel tonight?",
    SlotsBar=>c"Welcome in. Take any open seat.",
    Sky if h>=20||h<3=>c"You got here just as the floor filled up.",
    Sky=>c"That view is best right before sunset.",
    SlotsFan=>c"Did you see that white guitar on the way in?",
    TableFan=>c"Watch the rim. It goes red when bets close.",
    PokerFan=>c"They've been at that table all evening.",
    MatchFan=>c"Don't blink. This one's going down to the wire.",
    LoungeFan=>c"Come see the lights from the railing.",
    _=>invitation(r,h)
}}
fn question(r:Role,h:u32,n:usize)->(Text,Text) {match (r,n){
    (SlotsFan,0)=>(c"Did you see the collection?",c"Prince and that white guitar. First on the right."),
    (SlotsFan,1)=>(c"Where are the private slots?",c"Upstairs. Ask the host on the landing."),
    (SlotsFan,_)=>(c"Meeting someone?",c"We always meet here under the lights."),
    (TableFan,0)=>(c"Which wheel is single zero?",c"Upstairs, just left of the entrance."),
    (TableFan,1)=>(c"What's the lowest blackjack upstairs?",c"The first one starts at a hundred."),
    (TableFan,_)=>(c"Do you play baccarat?",c"I like the two tables on the right upstairs."),
    (PokerFan,0)=>(c"Waiting on a seat?",c"Just watching. See that stack on the end?"),
    (PokerFan,1)=>(c"Where's everyone going later?",c"The lounge upstairs, once the music starts."),
    (PokerFan,_)=>(c"Favorite piece in the hall?",c"Elvis. Look closely at the eagle on the belt."),
    (MatchFan,0)=>(c"How's the game?",c"Too close. I can't leave until it's over."),
    (MatchFan,1)=>(c"Anyone sitting here?",c"Go ahead. My friends are over by the tables."),
    (MatchFan,_)=>(c"Good view from here?",c"Best spot. I can see all the screens at once."),
    (LoungeFan,0)=>(c"What's worth a look?",c"The chandelier from the rail. Look down."),
    (LoungeFan,1)=>(c"Have you been downstairs?",c"Yes. I stopped at every guitar on the way in."),
    (LoungeFan,_)=>(c"Any plans for tonight?",c"One more song, then we're heading to the bar."),
    (Dealer,0)=>(c"How does this wheel play?",c"Single zero here. Two zeros downstairs."),
    (Dealer,1)=>(c"What is the minimum?",c"One hundred at this wheel."),
    (Dealer,_)=>(c"What does the red light mean?",c"Red means no more bets. Watch the rim."),
    (SlotsBar,0)=>(c"Where are the tables?",c"Across the landing, past our host."),
    (TablesBar,0)=>(c"Where is roulette?",c"First table on the left as you enter."),
    (SlotsBar|TablesBar,1)=>(c"Where is the other bar?",c"Each salon has its own private bar."),
    (TablesBar|SlotsBar,_)=>(c"Is there music tonight?",c"Try the mezzanine after six."),
    (Sky,0)=>(c"When does it get lively?",c"After eight. Stay for the late crowd."),
    (Sky,1)=>(c"Where can I play roulette?",c"The private wheel is in High Limit."),
    (Sky,_)=>(c"How late is your shift?",c"I finish at three in the morning."),
    (Pit,0)=>(c"Any advice for upstairs?",c"I like the hundred dollar blackjack table."),
    (Sports,0)=>(c"Where do you watch the game?",c"Right here. Best view of the big screens."),
    (Dance,0)=>(c"Mind if I join you?",c"Come on in. There's room for two!"),
    (Guest,0)=>(c"How's the view?",c"Look over the rail at the casino lights."),
    (Visitor,0) if h<18=>(c"Have you been here before?",c"First time. I came for the gardens."),
    (_,0)=>(c"Enjoying your evening?",c"The whole place changes after dark."),
    (_,1)=>(c"Where are you headed next?",c"I want to see the upstairs lounge."),
    _=>(c"What's worth seeing?",c"Take a walk down the gallery to the casino.")
}}
impl Lines{
    pub(super) fn buy_choice(&self,i:usize,id:Id,t:u32)->bool{
        self.mode==1 && self.index==i && self.npc==id && self.choice%4==3 && t.wrapping_sub(self.since)<=12000
    }
    pub(super) fn draw(&mut self,i:usize,s:&Spot,id:Id,t:u32,h:u32,c:Cmd,route:&mut route::Route,p:Player,owned:bool)->Bar{
        let mut b=Bar{title:if s.id==c"V17"{c"PULSE    /    TRAINER"}else{title(s.role)},line:invitation(s.role,h),keys:c"D-pad right  /  E    Talk",metres:None};
        if self.mode==0{
            if c!=Cmd::Talk{return b}
            *self=Lines{npc:id,index:i,since:t,mode:1,choice:0};
        }else if self.mode==2{
            if c==Cmd::Talk||t.wrapping_sub(self.since)>=5500{*self=Self::default();return b}
        }else if c==Cmd::Next{
            self.since=t;self.choice+=1
        }else if c==Cmd::Talk{
            self.since=t;self.mode=2;
        }
        let directions=matches!(s.role,Bell|Desk|Floor|Concierge|Host);
        if self.mode==1{
            b.line=if directions{STOPS[self.dest(s.role)]}else if owned && s.role==Dealer && self.buy_choice(i,id,t){
                c"Buy value chips at the table"
            }else{question(s.role,h,self.choice%if owned&&s.role==Dealer{4}else{3}).0};
            b.keys=if directions{c"Left    Next destination       Right / E    Guide me"}
                else{c"Left    Next question       Right / E    Ask"};
        }else{
            b.keys=c"D-pad right  /  E    Thanks";
            if directions{
                b.line=if route.begin(self.dest(s.role),p.p){c"Of course. Follow the directions."}else{c"Step toward the main aisle and ask again."}
            }else{b.line=question(s.role,h,self.choice%if owned&&s.role==Dealer{4}else{3}).1}
        }
        b
    }
    fn dest(&self,r:Role)->usize{
        match r{Host=>2+self.choice%3,Floor=>(self.choice+1)%6,_=>self.choice%6}
    }
}

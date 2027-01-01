// Every call uses one shared guard. Three extra lights belong to the unchanged
// 41Q patron plugin. There is no per-frame allocation, disk read or sorting of tables.
const CAP:usize=52-3;
struct Zones {inside:f32,floor:f32,upper:f32,lobby:f32,lane:f32,spa:f32,gym:f32,hall:f32,suite:f32,sky:f32,still:f32,club:f32,cellar:f32,steak:f32,wing:f32}
fn zones(cam:Pt)->Zones{
    let (x,d,z)=(local_x(cam),local_d(cam),cam[2]);
    let rect=|b,f|box_gain(x,d,z,b,f);
    // Include shoulder cameras behind the doorway, overhead roulette and craps
    // shots, and cameras just behind the end seats. Avoid toggling at the edge.
    let floor=rect([41.5,112.,-11.5,30.,5.6,20.0],2.45).max(
        rect([36.,52.,10.3,17.7,5.9,12.0],1.5)*ease((x-36.)/8.));
    let upper=rect([43.,91.,-10.,10.,10.70,18.7],1.30);
    let lobby=rect([-11.,15.,7.4,23.,5.8,13.0],1.78);
    let lane=rect([3.,51.,10.4,17.60,5.8,12.],1.4);
    let (_,a,b)=annex(x,d,z);
    let turn=ease((9.-(x-25.18).abs())/5.);
    let spa=a.max(turn*rect([16.,34.,9.,17.,6.,11.],0.9));
    let gym=b.max(turn*rect([16.,34.,11.,22.4,6.,11.],0.9));
    // The entrance hall: from the open doors under the sign to the two openings into the lobby.
    let hall=rect([-17.4,17.4,-21.4,8.6,1.6,13.4],1.9);
    // The suite on the top floor of the west wing, floor 26.79.
    // The balcony before it is outdoors: the game's daylight exposure, or the view over the lagoon turns white.
    // The three suites and their corridor one floor below it, floor 23.60 (23 Dec 2026). Their lamps are LegendarySuites85's;
    // here only the light mood of the rooms, and the penthouse's lamps stay out of the floor below.
    let six=rect([-67.3,-55.9,88.6,110.3,23.2,26.35],0.3);
    // Their corridor has no window: the casino floor's mood there, without sun and sky in the lacquer.
    let hallway=rect([-67.3,-64.95,88.6,110.3,23.2,26.35],0.12);
    // BACKSTAGE, the club inside the wing at the pool deck: no window either; its lamps are LegendaryClub86's (23 Dec 2026).
    let club=rect([-66.9,-55.6,90.3,110.3,4.2,11.0],0.6);
    // THE BOARD, the sportsbook in the same wing: its own directions, s along the wall of the deck, t into the house (LegendaryBoard88).
    let (bx,bd)=(x+44.42,d-57.41);let (bs,bt)=(-0.4274*bx+0.9041*bd,-0.9041*bx-0.4274*bd);
    let deep=|v:f32,lo:f32,hi:f32|((v-lo).min(hi-v)/0.6).clamp(0.,1.);
    let board=deep(bt,0.3,if bs<4.2 {7.5} else {13.1}).min(deep(bs,-0.6,12.6)).min(deep(z,4.2,10.2));
    // The boutique in the last two bays of the same wing: s along its room, t into the house from its middle (LegendaryBoutique95, 24 Dec 2026).
    let (cx,cd)=(x+57.90,d-122.36);let (cs,ct)=(0.2458*cx+0.9693*cd,-0.9693*cx+0.2458*cd);
    let shop=deep(ct,-5.75,6.2).min(deep(cs,-11.2,11.6)).min(deep(z,4.2,7.6));
    // Legendary Lanes, the bowling house north of the lagoon: glass in front, no other window (LegendaryLanes96).
    let bowl=rect([-43.2,-12.8,195.1,229.2,4.2,10.2],0.6);
    // HEADLINER in the same wing, between the two: u along the hotel, v toward the water (LegendaryHeadliner89). It has the rooms'
    // exposure too, or it is black by day behind its windows (24 Dec 2026).
    let (hx,hd)=(x+57.756,d-77.191);let (hu,hv)=(0.24597*hx-0.96928*hd,0.96928*hx+0.24597*hd);
    let steak=deep(hu,-9.95,9.95).min(deep(hv,-6.8,5.4)).min(deep(z,4.2,9.4));
    // Below the casino: the vault, its corridors, the planning room. No window, so it is night there all day (LegendaryVault92).
    let cellar=deep(x,41.,113.).min(deep(d,-11.7,30.)).min(deep(z,3.6,6.98));
    let still=hallway.max(club).max(board).max(cellar);
    let suite=rect([-67.3,-56.5,88.6,110.3,26.3,30.4],0.5)*(1.-six);
    // The lounge over the end of the casino, floor 12.03. Its own lamps come first, or the floor below has used them all.
    let sky=rect([76.5,110.,16.6,28.5,11.4,18.5],1.0);
    let inside=floor.max(lobby).max(lane).max(spa).max(gym).max(hall).max(suite).max(six).max(club).max(board).max(shop).max(bowl).max(cellar);
    Zones{inside,floor,upper,lobby,lane,spa,gym,hall,suite,sky,still,club,cellar,steak,wing:club.max(board).max(shop).max(bowl).max(steak)}
}
/// The exposure (mood.rs): of the room the camera is in, or of the one he is in while it still follows him from before the door or through the glass
/// front: inside, floor, and how much night it is. The club and the vault have no window: there it is always night. By day only the rooms at the deck
/// and the lanes reach out for the camera: elsewhere lamps burn for the daylight outside.
fn mood_room(cam:Pt,him:Option<Pt>,t:f32)->(f32,f32,f32){
    let z=zones(cam);
    // The barber by the brick path (27 Dec 2026): by day his lamps burn for the daylight outside his window. At night the game's own exposure
    // for the street left the shop dark, however strong they were: there it is a room like the others.
    let barber=|p:Pt|{let (x,d)=(local_x(p),local_d(p));let v=(x+59.7).min(-52.3-x).min(d-143.9).min(150.2-d).min(p[2]-4.2).min(8.2-p[2]);if t>0.5{(v/0.4).clamp(0.,1.)}else{0.}};
    let (mut inside,mut floor,mut dark)=(z.inside.max(z.steak).max(barber(cam)),z.floor.max(z.still),z.club.max(z.cellar));
    if inside<1.{if let Some(p)=him.filter(|p|dist2(cam,*p)<30.){
        let q=zones([p[0],p[1],p[2]+0.6]);
        let own=if t<0.5{q.wing.max(q.cellar)}else{q.inside.max(q.steak).max(barber([p[0],p[1],p[2]+0.6]))};
        if own>inside{inside=own;floor=floor.max(q.floor.max(q.still).min(own));dark=dark.max(q.club.max(q.cellar).min(own));}
    }}
    // Under the roof of the drive it looked like evening at three in the afternoon: a little of the rooms' exposure there, by day only.
    if t<0.5{inside=inside.max(porch(cam))}
    (inside,floor,if dark>0.5{1.}else{t})
}
/// The drive under its roof, from the street's side of the columns to the doors.
fn porch(cam:Pt)->f32{box_gain(local_x(cam),local_d(cam),cam[2],[-19.,19.,-40.5,-19.5,1.6,9.6],2.0)*(1.-zones(cam).hall)}
/// How much of the rooms' exposure a place gets by day, 0 to 1 (mood.rs). It was made for rooms whose light is their lamps. Under the portico and in the
/// gym with its wall of glass the picture has more depth with a part of it: found on 29 December 2026 in sunshine with the same cameras at 1, 0.75,
/// 0.55, 0.4, 0.28 and 0.18; penthouse, suites and the white passage to the gym look best with all of it. (Numbers from before the moods got their
/// right group, see mood60/make.py, were lower: they made up for what the game did to the moods.)
fn mood_share(cam:Pt,t:f32)->f32{
    const GYM_DAY:f32=0.75;const DRIVE_DAY:f32=0.45;
    let day=1.-ease(t*2.);if day<=0.{return 1.}
    let (x,d,h)=(local_x(cam),local_d(cam),cam[2]);
    // the gym up to its walls, a camera may stand right at them
    let gym=box_gain(x,d,h,[17.5,32.1,20.3,33.8,5.8,12.4],1.2);
    let less=|weight:f32,share:f32|1.-(1.-share)*weight;
    let share=less(gym,GYM_DAY).min(less(porch(cam)*(1.-zones(cam).inside),DRIVE_DAY));
    1.-(1.-share)*day
}
fn tv(i:usize,ms:u32,l:&mut Light){
    let screen=&SCREENS[i];
    let time=ms.wrapping_add(screen.offset);
    let phase=|t:u32,p:u32|{
        let u=t%p;ease(u.min(p-u) as f32*(2./p as f32))
    };
    let a=phase(time,8192);
    let b=phase(time.wrapping_mul(3).wrapping_add(761),8192);
    l.rgb=tint(mix_rgb(screen.tint,screen.second,0.70*a+0.30*b),l.rgb);
    l.power*=0.76+0.16*a+0.08*b;
}
/// The party lamps live (22 Dec 2026, "luxury meets party"): a violet one leans toward magenta and back, a pink one toward violet,
/// each at its own moment, once in 26 seconds. Warm and white lamps stay as they are.
fn alive(c:Rgb,p:Pt,ms:u32)->Rgb{
    const TURN:u32=26_000;
    let [r,g,b]=c;
    let other=if b>200&&r<170&&g<90{[255,24,168]}else if r>200&&b>96&&g<90{[120,28,255]}else{return c};
    let lag=((p[0].abs()*613.) as u32).wrapping_add((p[1].abs()*379.) as u32);
    let t=ms.wrapping_add(lag)%TURN;
    mix_rgb(c,other,t.min(TURN-t) as f32/(TURN/2) as f32*0.8)
}
struct OutputPass<'a,F>{cfg:&'a Config,t:f32,sent:usize,now:u32,draw:F}
impl<F:FnMut(Packed)> OutputPass<'_,F>{
    fn send(&mut self,l:&Light,gain:f32){
        if self.sent<CAP && gain*l.power>0.003{
            let mut l=*l;l.rgb=alive(l.rgb,l.p,self.now);
            (self.draw)(cells(&l,gain));self.sent+=1;
        }
    }
    fn group(&mut self,group:core::ops::Range<usize>,gain:f32){
        // under a twentieth of its strength nobody sees a lamp, but it would take the place of one that is seen
        let gain=if gain<1.{(gain-0.06)/0.94}else{gain};
        if gain<=0.0{return}
        for i in group{
            self.send(&fixture(self.cfg,i,self.t),gain)
        }
    }
    /// The street side has forty small lamps: the ten nearest burn (the five nearest before the doors, where the hall and the
    /// canopy need the places), and one that is about to lose its place has faded out before.
    /// They stand before and beside the house: behind it none of them is seen, and the pools need the places.
    fn arrival(&mut self,cam:Pt){
        const K:usize=10;const Q:usize=5;
        let (x,d)=(local_x(cam),local_d(cam));
        let open=ease((-4.-d)/8.).max(ease((-52.-x)/6.)*ease((62.-d)/10.)).max(ease((x-108.)/6.)*ease((75.-d)/10.));
        if open<0.001{return}
        // whole before the hall's own lamps come on (frame(): d -62..-18, x -26..26)
        let doors=ease((d+76.)/12.)*ease((-12.-d)/5.)*ease((40.-x.abs())/12.);
        let mut near=[1e10f32;K+1];let mut ids=[0usize;K+1];
        for i in ARRIVAL{
            let l=fixture(self.cfg,i,self.t);if l.power<=0.{continue}
            let r=dist2(cam,l.p);if r>=l.far*l.far||r>=near[K]{continue}
            let mut j=K;while j>0&&r<near[j-1]{near[j]=near[j-1];ids[j]=ids[j-1];j-=1}
            near[j]=r;ids[j]=i;
        }
        let part=|k:usize,n:usize|if k>=n{0.}else if near[n]>1e9{1.}else{ease(4.*(near[n]-near[k])/near[n])};
        for k in 0..K{
            if near[k]>1e9{break}
            let l=fixture(self.cfg,ids[k],self.t);
            let fall=part(k,K)*(1.-doors)+part(k,Q)*doors;
            self.send(&l,open*ease((1.-near[k]/(l.far*l.far))/0.36)*fall);
        }
    }
    /// The rattan lamps of the five round bars under thatch: the six nearest, so a bar's own four and what is seen of the next one.
    fn tiki(&mut self,cam:Pt){
        const K:usize=6;
        let mut near=[1e10f32;K+1];let mut ids=[0usize;K+1];
        for i in TIKI{
            let l=fixture(self.cfg,i,self.t);if l.power<=0.{continue}
            let r=dist2(cam,l.p);if r>=l.far*l.far||r>=near[K]{continue}
            let mut j=K;while j>0&&r<near[j-1]{near[j]=near[j-1];ids[j]=ids[j-1];j-=1}
            near[j]=r;ids[j]=i;
        }
        for k in 0..K{
            if near[k]>1e9{break}
            let l=fixture(self.cfg,ids[k],self.t);
            let fall=if near[K]>1e9{1.}else{ease(4.*(near[K]-near[k])/near[K])};
            self.send(&l,ease((1.-near[k]/(l.far*l.far))/0.36)*fall);
        }
    }
    fn outside(&mut self,eye:Pt,ms:u32,gain:f32)->bool{
        let cam=lighting_origin(eye);
        // the canopy and the drive are seen from the street only, the pools from behind the house only
        let street_gain=ease((-1.-local_d(cam))/15.);
        let yard=ease(local_d(cam)/10.);
        let behind=local_d(cam)< -22.;
        let room_gain=ease((30.-local_d(eye))/4.5);
        let overlook=ease((cam[2]-12.)/33.);
        let fade=|l:&Light|gain*ease((1.-dist2(cam,l.p)/(l.far*l.far))/0.36);
        if street_gain>0.001{for i in STREET{
            let l=fixture(self.cfg,i,self.t);self.send(&l,street_gain*fade(&l));
        }}
        if yard>0.{for i in GROUNDS{
            let l=fixture(self.cfg,i,self.t);self.send(&l,yard*fade(&l));
        }}
        // The tower's twenty faint washes come last: they used to take the places of the lamps he walks under.
        let tower=|s:&mut Self|{let start=s.sent;for i in TOWER{
            let mut l=fixture(s.cfg,i,s.t);if l.power==0.{continue}
            l.rgb=tint(show_colour(ms,META[i].lag),l.rgb);
            if behind{let shift=2.*local_d(l.p);l.p[0]+=0.34202015*shift;l.p[1]+=0.9396926*shift;}
            s.send(&l,fade(&l));
        }start!=s.sent};
        if yard<=0.{return tower(self)}
        // The nearest scored lights share what the nineteen of the grounds leave. The next score controls the exterior handoff to avoid pops.
        const K:usize=30;
        let n=(CAP-self.sent).min(K);
        if n==0{return false}
        let mut scores=[1e10;K+1];let mut ids=[0usize;K+1];
        for i in (GARDEN.start..FOYER.end).chain(FRONT).chain(LAWN){
            let l=fixture(self.cfg,i,self.t);
            if l.power<=0.{continue}
            if STREET.contains(&i){continue}
            let m=&META[i];
            // a small lamp up on the terraces does nothing for the deck, and the other way round
            let up=(l.p[2]-cam[2])/9.;
            let rank=sample_score(cam,overlook,&l,m.weight,m.hero)*(1.+up*up);
            if rank>=scores[n]{continue}
            let mut j=n;
            while j>0 && rank<scores[j-1]{
                scores[j]=scores[j-1];ids[j]=ids[j-1];j-=1;
            }
            scores[j]=rank;ids[j]=i;
        }

        // Preserve the ordered top of the existing night selection. The last four
        // eligible slots fade out, then fade back up on the garden wall. Do not
        // evict a fixture within 55 m or any slot used during daylight.
        let hedge = if self.t>0. && eye[2]<9.1 && local_d(eye)>174.0 {
            let d=local_d(eye);
            let x=local_x(eye);
            ease((d-174.)/10.) * ease((200.-d)/5.) * ease((x+58.)/9.) * ease((-3.-x)/8.)
              *ease((9.1-eye[2])/2.4)*ease((eye[2]-1.7)/1.45)*ease(self.t*4.)
        } else {0.};
        for k in 0..n{
            if scores[k]>=scores[n]{break}
            let i=ids[k];
            let l=fixture(self.cfg,i,self.t);
            let mut fall=yard*ease(6.*(scores[n]-scores[k])/(scores[n]+0.0001));
            if hedge>0. && n>=4 && k>=n-4 {
                let blend=hedge*ease((dist2(cam,l.p)-3025.)/1000.);
                if blend>0.5{
                    let u=[-43.33,-35.67,-20.86,-15.05][k+4-n];
                    let wash=Light{p:at(u,189.28,3.52-2.),rgb:[255,218,157],power:52.,range:4.6,far:55.};
                    self.send(&wash,fade(&wash)*ease(2.*blend-1.)*self.t);
                    continue;
                }
                fall*=ease(1.-2.*blend);
            }
            self.send(&l,fade(&l)*fall*if i>=FOYER.start&&i<FOYER.start+4{room_gain}else{1.});
        }
        tower(self)
    }
}
#[derive(Default)]
struct LightPass{last:Option<f32>,clock:u32,seen:u32,glow:Option<f32>,within:bool}
/// How much stronger the grand hall burns by day for the picture outdoors than for the rooms' own exposure (4.47 to the
/// fourth: 400). `w` 1 = seen from the drive at noon, 0 = the camera is in the house, or it is night.
fn blaze(w:f32)->f32{let a=1.+3.47*w;a*a*a*a}
impl LightPass{
    /// Goes along with the exposure (mood.rs): 0.8 s when it changes to the rooms, 1.2 s when it changes back.
    fn outdoors(&mut self,inside:f32)->f32{
        self.within=if self.within{inside>0.35}else{inside>0.65};
        let goal=if self.within{0.}else{1.};
        let dt=self.clock.wrapping_sub(self.seen).min(200) as f32/1000.;self.seen=self.clock;
        let g=match self.glow{None=>goal,Some(g) if goal<g=>(g-dt/0.8).max(goal),Some(g)=>(g+dt/1.2).min(goal)};
        self.glow=Some(g);g
    }
    fn frame(&mut self,cfg:&Config,cam:Pt,t:f32,ms:u32,clock_ok:bool,
             timer:impl FnOnce()->Option<u32>,draw:impl FnMut(Packed))->(usize,bool){
        if !in_site(cam)|| !(0.0..=1.0).contains(&t){return (0,false)}
        let z=zones(cam);
        if clock_ok{self.last=Some(t)}
        // Do not flash dark when a native clock read is unavailable.
        // Below the casino it is always night: the lamps that shine down from the floor above burn as they do then.
        let t=if z.cellar>0.5{1.}else{self.last.unwrap_or(0.)};
        let hall_gain=blaze(self.outdoors(z.inside)*(1.-t));
        let mut p=OutputPass{cfg,t,sent:0,now:ms,draw};
        if z.inside>0.{
            // from the upper half of the grand stairs the lobby shows through its openings, and the hall from the lobby
            p.group(LOUNGE,z.sky);
            p.group(SKY,z.sky);
            let foyer=z.lobby.max(z.hall*ease((local_d(cam)+4.)/7.));
            let corridor=z.lane.max(z.lobby).max(z.gym.max(z.spa)*0.58);
            let hall=z.hall.max(z.lobby*ease((19.-local_d(cam))/6.));
            p.group(HALL.start..HALL.start+1,hall);
            p.group(HALL.start+1..HALL.end,hall*hall_gain);
            let gallery=1.-ease((local_x(cam)-40.)/6.);
            p.group(DESK,foyer);
            p.group(LOBBY,foyer);
            p.group(GALLERY,corridor*gallery);
            p.group(BAY,z.lane*gallery);
            p.group(SPA,z.spa);
            p.group(GYM,z.gym);
            p.group(SUITE,z.suite);
            p.group(LOGGIA,z.suite);
            p.group(PENT,z.suite);
            p.group(TERRACE,z.suite);
            p.group(BATH,z.suite);
            p.group(LIFTS,foyer);
            p.group(THERMAL,z.spa);
            p.group(PULSE,z.gym);
            p.group(SUN,foyer);
            if z.floor>0.{
                let hi=z.floor*z.upper;
                let lo=z.floor*(1.-z.upper);
                // The west aisle remains visible from the gallery. Fade distant
                // groups out before spending their slots on the stair landing.
                let distant=z.floor*ease((local_x(cam)-45.95)/1.00);
                let east=distant*(1.-ease(z.upper/0.26));
                let middle=distant*(1.-ease((z.upper-0.22)/0.34));
                p.group(AISLE.start..AISLE.start+5,lo);
                p.group(SLOT.start..SLOT.start+10,lo);
                p.group(TABLE.start..TABLE.start+8,lo);
                p.group(UPLINK.start..UPLINK.start+6,z.floor*ease((z.upper-0.26)/0.40));
                p.group(SALON,z.floor*ease((z.upper-0.56)/0.44));
                p.group(VIP,z.floor*ease((z.upper-0.56)/0.44));
                p.group(UPLINK.start+6..UPLINK.end,z.floor*ease((z.upper-0.56)/0.44));
                p.group(TABLE.start+8..TABLE.end,middle);
                p.group(SLOT.start+10..SLOT.end,middle);
                p.group(CASH,east);
                p.group(AISLE.start+5..AISLE.end,east);
                p.group(SKY,east.max(z.floor*ease((z.upper-0.56)/0.44))*(1.-ease(z.sky*4.)));
                if hi>0.95{
                    if let Some(now)=timer(){
                        let x=local_x(cam);
                        for (k,i) in TV.enumerate(){
                            let room=if SCREENS[k].slots{ease((64.-x)/3.)}else{ease((x-68.)/3.)};
                            if room>0.{
                                let mut l=fixture(cfg,i,t);
                                tv(k,now,&mut l);p.send(&l,ease((hi-0.95)/0.05)*room);
                            }
                        }
                    }
                }
            }
        }
        else{
            // seen from the drive, through the open doors
            let (x,d)=(local_x(cam),local_d(cam));
            // By day the picture is exposed for the sun, so what is lit inside has to be much stronger to be seen from out here.
            let sun=1.+11.*(1.-t);
            let hall=ease((d+62.)/22.)*ease((-18.-d)/2.)*ease((26.-x.abs())/8.)*ease((14.-cam[2])/4.);
            p.group(HALL.start..HALL.start+1,hall);          // the lamp right behind the doors would blind whoever stands there
            p.group(HALL.start+1..HALL.end,1.8*hall_gain*hall);
            p.group(DINE,ease((75.-d)/15.)*ease((d-14.)/6.)*ease((60.-x.abs())/15.));
            p.group(DECK,box_gain(x,d,cam[2],[-20.,85.,30.,135.,0.,30.],12.));
            p.group(SWIMBAR,box_gain(x,d,cam[2],[-16.,26.,56.,96.,2.,16.],16.));
            p.arrival(cam);
            p.tiki(cam);
            for i in BARS{
                let q=fixture(cfg,i,t).p;
                p.group(i..i+1,ease((2704.-dist2(cam,q))/1408.));
            }
            // the lit balcony seen from the pools
            p.group(LOGGIA,sun*box_gain(x,d,cam[2],[-57.,40.,60.,130.,2.,40.],14.));
            p.group(TERRACE,sun*box_gain(x,d,cam[2],[-57.,40.,60.,130.,2.,40.],14.));
        }
        let moving=z.inside<1. && p.sent<CAP && p.outside(cam,ms,1.-z.inside);

        // A pair of wall washes, confined to the short section by lift 6.
        let u=local_x(cam);
        let v=local_d(cam);
        if v>91. && v<100. && u> -67.45 && u< -64.54 && cam[2]>23.28 && cam[2]<26.30 {
            let veil=box_gain(u,v,cam[2],[-67.45,-64.54,91.,100.,23.28,26.30],0.48)
                *ease((100.-v)/2.8)*ease((v-91.)/2.5);
            for (x,d,b) in [(-66.55,95.93,8.2),(-65.17,94.32,5.5)]{
                let l=Light{p:at(x,d,25.49-2.),rgb:[255,213,156],range:2.46,power:b*(1.-0.54*t),far:8.};
                p.send(&l,veil);
            }
        }

        (p.sent,moving)
    }
}

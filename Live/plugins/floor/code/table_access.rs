// Coordinates at feet. These do not move the player or create any world object.
#[derive(Clone,Copy)]
struct Place { site:usize, n:u8, feet:V, label:Text }
include!("places.rs");
fn close_to(p:Player,q:V,r:f32)->bool{
    p.can_talk && p.who.valid() && (p.p[2]-q[2]).abs()<0.58 && gap(p.p,q)<square(r)
}
fn local_place(p:Player,only:Option<usize>)->Option<usize>{
    (0..PLACES.len()).filter(|&k|only.is_none_or(|i|i==PLACES[k].site)&&close_to(p,PLACES[k].feet,0.61))
        .min_by(|&a,&b|gap(p.p,PLACES[a].feet).total_cmp(&gap(p.p,PLACES[b].feet)))
}
fn approach(p:Player)->Option<usize>{
    (0..FLOOR.len()).filter(|i|here(*i,p,false)).min_by(|&i,&j|gap(p.p,FLOOR[i].at).total_cmp(&gap(p.p,FLOOR[j].at)))
}
fn target(p:Player)->Option<usize>{
    // A cashier, a neighboring slot and a degree of the upper floor must never alias a rail.
    approach(p).or_else(||local_place(p,None).map(|k|PLACES[k].site))
}
/// `held`: chairs of the house's guests at the Ultimate table, one bit each. They stand close together there, so he is given a free one
/// at once, wherever he comes from, and rather one with nobody beside it.
fn pick(site:usize,p:Player,held:u8,mut taken:impl FnMut(V)->bool)->Option<usize>{
    if held!=0{
        if !here(site,p,false)&&local_place(p,Some(site)).is_none(){return None}
        let guest=|n:u8|n>0&&held>>(n-1)&1!=0;let far=|a:&Place|gap(a.feet,p.p).sqrt()+0.45*(guest(a.n-1) as u8+guest(a.n+1) as u8) as f32;
        let free:Vec<usize>=(0..PLACES.len()).filter(|&k|PLACES[k].site==site&&!guest(PLACES[k].n)&&!taken(PLACES[k].feet)).collect();
        return free.into_iter().min_by(|&a,&b|far(&PLACES[a]).total_cmp(&far(&PLACES[b])))
    }
    if let Some(k)=local_place(p,Some(site)){
        // At an individual chair only that chair is being requested.
        return (!taken(PLACES[k].feet)).then_some(k)
    }
    if !here(site,p,false){return None}
    let mut best=None;
    let mut distance=f32::INFINITY;
    for (k,a) in PLACES.iter().enumerate(){
        if a.site!=site{continue}
        let r=gap(a.feet,p.p);
        if r<distance && !taken(a.feet){distance=r;best=Some(k);}
    }
    best
}
/// So far he goes to a free chair of the table he asked at (metres).
const STEPS:f32=2.6;
/// The nearest free chair of this table, also when he stands right behind a taken one.
fn free_near(site:usize,p:Player,held:u8,mut taken:impl FnMut(V)->bool)->Option<usize>{
    (0..PLACES.len()).filter(|&k|{let q=&PLACES[k];q.site==site&&!(q.n>0&&held>>(q.n-1)&1!=0)&&(p.p[2]-q.feet[2]).abs()<0.58&&!taken(q.feet)})
        .min_by(|&a,&b|gap(PLACES[a].feet,p.p).total_cmp(&gap(PLACES[b].feet,p.p)))
}
fn taken_up(title:Text)->Bar{Bar{title,line:c"Every seat here is taken",keys:c"Try the next table",metres:None}}
impl Trial{
    /// Whose chairs he does not ask for: the guests' at the Ultimate table. A table that plays by itself does.
    fn held(&self,site:usize)->u8{if self.quiet||FLOOR[site].code!=b"16"{0}else{players::HOUSE16.load(std::sync::atomic::Ordering::Relaxed)}}
    fn keep_place(&mut self,site:usize,p:Player)->bool{
        let Some(k)=self.place else{return here(site,p,true)};
        let q=PLACES[k];
        // the new champion stands and cheers beside his chair
        if q.site==site && p.who==self.owner && FLOOR[site].code==b"F1" && crate::final41::on_his_feet(self.seen) && close_to(p,q.feet,2.4){return true}
        if q.site!=site || p.who!=self.owner || !p.can_talk || !p.who.valid(){return false}
        if close_to(p,q.feet,0.61){self.at_place=true}
        if self.at_place{
            // Once at the selected spot, tether there. No oversized trigger across the pit.
            close_to(p,q.feet,1.12) && approach(p).is_none_or(|i|i==site)
        }else{
            // on his way to the chair he was given: from where he asked for it
            (here(site,p,true)||close_to(p,q.feet,STEPS+0.3)) && approach(p).is_none_or(|i|i==site)
        }
    }
    pub fn at_table(&self)->bool{self.active.is_none() && self.invited.is_some_and(|i|FLOOR[i].min!=0)}
}

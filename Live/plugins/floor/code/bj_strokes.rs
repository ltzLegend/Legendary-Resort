// A private clock for the dealer. No card values, wagers or player action IDs
// cross over. Sample the same visible transitions as the projected card painter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DealerStroke { Opening, Give(u8), Turn, Draw, Gather }
pub(crate) type DealerStrokes=[Option<(DealerStroke,u32)>;2];
impl Deal{
    fn note_stroke(&mut self,v:&Public,rows:&[CardRow],fresh:bool,t:u32){
        use DealerStroke::*;
        if !v.single || self.station!=v.id {self.strokes=[None;2]}
        if !v.single || rows.len()<2 || rows[0].cards.len()<2{return}
        let stroke=if fresh{
            if v.state==State::Playing || matches!(v.state,State::Revealing{..}) {Opening}else{return}
        }else if matches!(v.state,State::Result{..}) && !matches!(self.phase,Some(State::Result{..})){
            Gather
        }else if self.rows.first().and_then(|r|r.get(1)).is_some_and(|a|a.card==0) && rows[0].cards[1]!=0{
            Turn
        }else if self.rows.first().is_some_and(|r|r.len()<rows[0].cards.len()){
            Draw
        }else{
            let mut count=0u8;
            for (j,row) in rows.iter().enumerate().skip(1){
                for (i,&c) in row.cards.iter().enumerate(){
                    if !self.rows.get(j).and_then(|r|r.get(i)).is_some_and(|a|a.card==c){
                        count=count.saturating_add(1);
                    }
                }
            }
            if count==0{return}
            Give(count.min(3))
        };
        self.strokes=[Some((stroke,t)),self.strokes[0]];
    }
    fn recent(&self,t:u32,table:Option<&[u8]>)->DealerStrokes{
        if Some(self.station.as_bytes())!=table {return [None;2]}
        self.strokes.map(|event|event.and_then(|(cue,when)|{
            let ms=t.wrapping_sub(when);
            (ms<1700).then_some((cue,ms))
        }))
    }
}

#[cfg(test)] mod dealer_clock {
    use super::*;
    use DealerStroke::*;
    fn public()->Public{
        Public{single:true,placed:vec![],face:Face::None,title:"Blackjack",id:"09",state:State::Playing,
            ball:None,trail:[None;4],go:0,pot:None,mates:vec![],spare:[[0;2];5],prog:[0;9],bet:10,age:0,limit:(10,500),chip:10,paid:0,stake:10,cursor:0,result:String::new()}
    }
    fn hand(a:&[u8],b:&[u8])->Vec<CardRow>{vec![CardRow::new("Dealer",a),CardRow::new("Your hand",b)]}
    #[test]fn dealer_clock_tracks_seen_changes_only(){
        let mut d=Deal::default();let mut v=public();let t=u32::MAX-310;let code=Some(&b"09"[..]);
        let clock=|ms:u32|t.wrapping_add(ms);
        let mut r=hand(&[6,0],&[5,6]);d.sync(&v,&r,t);
        assert_eq!(d.recent(t,code)[0],Some((Opening,0)));
        assert_eq!(d.recent(t,Some(b"T04")),[None;2]);
        for j in 0..4 {
            let lane=if j%2==0{1}else{0};
            assert_eq!(d.rows[lane][j/2].when,clock(BEFORE+300*j as u32));
        }
        d.sync(&v,&r,clock(1324));
        assert_eq!(d.recent(clock(1324),code)[0],Some((Opening,1324)));
        v.state=State::Revealing{until:3800};r[1].cards.push(10);d.sync(&v,&r,clock(1500));
        assert_eq!(d.recent(clock(1500),code)[0],Some((Give(1),0)));
        d.sync(&v,&r,clock(1924));
        assert_eq!(d.recent(clock(1924),code)[0],Some((Give(1),424)));
        r[0].cards[1]=10;d.sync(&v,&r,clock(1925));
        assert!(d.rows[0][1].flip);
        assert_eq!(d.recent(clock(1925),code),[Some((Turn,0)),Some((Give(1),425))]);
        d.sync(&v,&r,clock(2524));
        assert_eq!(d.recent(clock(2524),code)[0],Some((Turn,599)));
        r[0].cards.push(9);d.sync(&v,&r,clock(2525));
        assert_eq!(d.recent(clock(2525),code)[0],Some((Draw,0)));
        assert_eq!(d.rows[0][2].when,clock(2705));
        v.state=State::Result{until:5999};d.sync(&v,&r,clock(3125));
        d.sync(&v,&r,clock(3175));
        assert_eq!(d.recent(clock(3175),code)[0],Some((Gather,50)));
        assert_eq!(d.recent(clock(4825),code),[None;2]);
        // Immediate new hand, then a split. A different table starts clean.
        v.state=State::Playing; r=hand(&[3,0],&[9,9]); d.sync(&v,&r,clock(3350));
        assert_eq!(d.recent(clock(3350),code)[0],Some((Opening,0)));
        r[1].cards[1]=2; r.push(CardRow::new("Hand 2",&[9,4]));d.sync(&v,&r,clock(4800));
        assert!(matches!(d.recent(clock(4800),code)[0],Some((Give(2..=3),0))));
        v.id="T04";d.sync(&v,&r,clock(4900));
        assert_eq!(d.recent(clock(4900),Some(b"T04")),[Some((Opening,0)),None]);
        v.single=false;d.sync(&v,&r,clock(4920));
        assert_eq!(d.recent(clock(4920),Some(b"T04")),[None;2]);
    }
}

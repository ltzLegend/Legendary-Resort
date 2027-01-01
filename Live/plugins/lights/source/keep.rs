// A world light lives one frame. Plugins run inside one of the game's own scripts, and in some sessions the game passes
// that script over in one frame of seven: every lamp in the house then blinks. The lights of the last plugin turn are
// kept here and sent once more in such a frame, by whichever game script asks for the frame number next.
const KEEP_ROWS:usize=384;     // all plugins together, as many as the game's own list holds; at 256 the lamps of the slides came last and flashed at night (24 Dec 2026)
const KEEP_PATIENCE:i32=20;     // frames without a plugin turn after which nothing is sent again (menus, loading)
const KEEP_FIRST:u32=3;         // questions before the plugins' turn until the usual number is known
struct Keep{
    next:[Packed;KEEP_ROWS],m:usize,open:i32,      // the turn being written, and its frame
    rows:[Packed;KEEP_ROWS],n:usize,               // the last whole turn
    // prefix is the number of rows at our close. Later plugins publish one row
    // at a time. previous_end bounds last turn's tail until it is overwritten.
    prefix:usize, previous_end:usize, published:bool, moved_from:Option<Packed>,
    sent:i32,                                      // the frame these rows were sent again in
    frame:i32,asked:u32,turned:bool,               // the current frame, questions in it before the turn, the turn seen
    usual:u32,calm:u32,
    turns:u32,missed:u32,resent:u32,silent:u32,
}
const KEEP_EMPTY:Keep=Keep{next:[[0;7];KEEP_ROWS],m:0,open:i32::MIN,rows:[[0;7];KEEP_ROWS],n:0,prefix:0,previous_end:0,published:false,moved_from:None,sent:i32::MIN,frame:i32::MIN,asked:0,turned:false,usual:KEEP_FIRST,calm:0,turns:0,missed:0,resent:0,silent:0};
impl Keep{
    /// The plugins' turn in frame `f`.
    fn turn(&mut self,f:i32){if self.open!=f{self.open=f;self.m=0;self.published=false;}}
    /// A light of a plugin. false: this frame already has its lights, do not add another.
    fn light(&mut self,f:i32,row:&Packed)->bool{
        self.turn(f);
        if self.m<KEEP_ROWS{
            if self.published {
                // A skipped turn must retain the lamps of plugins that run after us.
                // Preserve the old position for this slot's direct-list check only.
                self.moved_from=if self.m<self.previous_end{Some(self.rows[self.m])}else{None};
                self.rows[self.m]=*row;
                self.n=self.m+1;
            }else{
                self.next[self.m]=*row;
            }
            self.m+=1;
        }
        self.sent!=f
    }
    /// The kept lights that stand for `row`: at its place, or where it was a moment ago when it moves.
    fn near(&self,row:&Packed)->([Packed;8],usize){
        let at=|r:&Packed|[f32::from_bits(r[0] as u32),f32::from_bits((r[0]>>32) as u32),f32::from_bits(r[1] as u32)];
        let (p,mut out,mut n)=(at(row),[[0;7];8],0);
        if self.published && self.n>self.prefix && self.rows[self.n-1]==*row {
            // The direct path asks immediately after light() with the same lock.
            // Other late lamps can be closer than 60 cm. Test the exact position
            // first, never a neighbour. Match movement only for a previous slot
            // with the same colour and range, within the existing travel limit.
            out[0]=*row;
            if let Some(prev)=self.moved_from{
                if prev[..2]!=row[..2] && prev[2..6]==row[2..6] {
                    let q=at(&prev);
                    if (0..3).map(|k|(q[k]-p[k])*(q[k]-p[k])).sum::<f32>()<0.36{
                        out[1]=prev;return (out,2);
                    }
                }
            }
            return (out,1);
        }
        // Keep our own and earlier plugins' lookup exactly as before.
        for r in &self.rows[..self.prefix]{
            let q=at(r);if n<8 && (0..3).map(|k|(q[k]-p[k])*(q[k]-p[k])).sum::<f32>()<0.36{out[n]=*r;n+=1;}
        }
        (out,n)
    }
    /// Publish our prefix. A shorter or empty turn drops old tail rows from replay.
    fn close(&mut self,f:i32){
        self.turn(f);
        self.previous_end=if self.prefix==self.m{self.n}else{0};
        self.rows[..self.m].copy_from_slice(&self.next[..self.m]);
        self.n=self.m;
        self.prefix=self.m;
        self.published=true;
    }
    /// A game script asks for the frame number: `f`. `turned`: the plugins had (or have) their turn in it.
    /// Some(n): send the first n rows now.
    fn ask(&mut self,f:i32,turned:bool)->Option<usize>{
        if f!=self.frame{
            if self.frame!=i32::MIN && f.wrapping_sub(self.frame)<=KEEP_PATIENCE{self.learn(f)}
            self.frame=f;self.asked=0;self.turned=false;
        }
        if turned{self.turned=true;return None}
        self.asked=self.asked.saturating_add(1);
        if self.sent==f || self.n==0 || self.asked<=self.usual || !(0..=KEEP_PATIENCE).contains(&f.wrapping_sub(self.open)){return None}
        self.sent=f;
        Some(self.n)
    }
    fn learn(&mut self,f:i32){
        // Whole frames without a single question cannot be helped from here. Counted, for the log.
        self.silent+=(f.wrapping_sub(self.frame)-1).max(0) as u32;
        if self.turned || self.open==self.frame{
            self.turns+=1;
            if self.asked>self.usual{self.usual+=1;self.calm=0;}
            else if self.asked==self.usual{self.calm=0;}
            else{self.calm+=1;if self.calm>=64{self.calm=0;self.usual=(self.usual-1).max(1);}}
        }else if self.n>0{
            self.missed+=1;
            if self.sent==self.frame{self.resent+=1;}
        }
    }
}
#[cfg(test)]
mod keep_tests{
    use super::*;
    fn row(k:u64)->Packed{[k;7]}
    /// One frame: `before` questions, then the turn with two lights (or none at all), then `after` questions. Lights that reach the game.
    fn play(k:&mut Keep,f:i32,before:u32,turn:bool,after:u32)->usize{
        let mut n=0;
        for _ in 0..before{if let Some(m)=k.ask(f,false){n+=m;}}
        if turn{
            if let Some(m)=k.ask(f,false){n+=m;}                    // the host's own question, just before the turn
            for i in 0..2{if k.light(f,&row(i)){n+=1;}k.ask(f,true);}
            k.close(f);
            for _ in 0..after{assert!(k.ask(f,true).is_none());}
        }else{for _ in 0..after{if let Some(m)=k.ask(f,false){n+=m;}}}
        n
    }
    #[test]fn steady_turns_are_left_alone(){let mut k=KEEP_EMPTY;for f in 0..5000{assert_eq!(play(&mut k,f,2,true,40),2);}assert_eq!((k.missed,k.resent),(0,0));}
    #[test]fn a_missed_turn_gets_its_lights_once(){
        let mut k=KEEP_EMPTY;
        for f in 0..5000{let miss=f%7==5;assert_eq!(play(&mut k,f,1,!miss,30),2,"frame {f}");}
        assert_eq!(k.missed,k.resent);assert!(k.missed>700);assert_eq!(k.usual,2);
    }
    #[test]fn never_double_when_the_turn_comes_late(){
        // other scripts sometimes ask far more often before the plugins' turn: at worst the kept lights go first and the turn adds none
        let mut k=KEEP_EMPTY;for f in 0..6000{let b=if f%11==3{30}else{1};assert_eq!(play(&mut k,f,b,true,5),2,"frame {f}");}
    }
    #[test]fn learns_a_late_place_in_the_frame(){
        let mut k=KEEP_EMPTY;for f in 0..3000{assert_eq!(play(&mut k,f,12,true,20),2);}
        assert_eq!(k.usual,13);
        for f in 3000..3400{let miss=f%5==0;assert_eq!(play(&mut k,f,12,!miss,20),2);}
        for f in 3400..9000{play(&mut k,f,0,true,20);}assert_eq!(k.usual,1);
    }
    #[test]fn nothing_after_the_plugins_stopped(){
        let mut k=KEEP_EMPTY;for f in 0..100{play(&mut k,f,1,true,9);}
        let n:usize=(100..400).map(|f|play(&mut k,f,1,false,9)).sum();assert_eq!(n,2*KEEP_PATIENCE as usize);
        k.turn(500);k.close(500);assert_eq!(play(&mut k,501,1,false,9),0);          // a turn without lights clears them
    }
    #[test]fn more_lights_than_rows_still_reach_the_game(){let mut k=KEEP_EMPTY;assert_eq!((0..440).filter(|&i|k.light(1,&row(i))).count(),440);k.close(1);assert_eq!(k.n,KEEP_ROWS);}
    #[test]fn a_moving_light_is_the_same_light(){
        let at=|x:f32,y:f32,z:f32|[x.to_bits() as u64|(y.to_bits() as u64)<<32,z.to_bits() as u64,1,2,3,4,5];
        let mut k=KEEP_EMPTY;for i in 0..40{k.light(7,&at(-60.+2.*i as f32,3100.,9.5));}k.close(7);
        for i in 0..40{let (r,n)=k.near(&at(-60.+2.*i as f32+0.3,3100.2,9.5));assert_eq!((n,r[0]),(1,at(-60.+2.*i as f32,3100.,9.5)));}
        assert_eq!(k.near(&at(-61.,3100.,9.5)).1,0);
    }
    #[test]fn frame_numbers_may_wrap(){let mut k=KEEP_EMPTY;for i in 0..200{let f=(i32::MAX-100).wrapping_add(i);play(&mut k,f,1,true,4);}}
}

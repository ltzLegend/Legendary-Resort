// Wire format is deliberately narrow. The event callback never loads models or waits.
// ASCII station identifiers and .pix symbol keys require no JSON escape sequences.
type Cells=[[u8;5];3];
#[derive(Clone,Copy,Debug,PartialEq)]
enum Action{Spin,Stop(Cells),/** the same, with the moment each reel comes to rest, in ms from now */Rest(Cells,[u16;5]),
    /** the cells that are not held turn by themselves and come to rest on these faces after so many ms: held coins, respins */Again(Cells,[[bool;5];3],u16),
    /** the player sits down: the reels come to rest and wait for him */Sit,Leave}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a>{
    fn next(&mut self)->Option<u8>{
        while matches!(self.0.first(),Some(b' '|b'\n'|b'\r'|b'\t')){self.0=&self.0[1..]}
        self.0.first().copied()
    }
    fn eat(&mut self,x:u8)->Option<()>{
        if self.next()!=Some(x){return None}
        self.0=&self.0[1..];Some(())
    }
    fn token(&mut self)->Option<&'a [u8]>{
        self.eat(b'"')?;
        let n=self.0.iter().position(|&x|x==b'"')?;
        let word=&self.0[..n];
        if n==0||n>48||!word.iter().all(|b|b.is_ascii_alphanumeric()||b"-_.:+".contains(b)){return None}
        self.0=&self.0[n+1..];Some(word)
    }
    fn digits(&mut self)->Option<&'a[u8]>{
        let n=self.0.iter().take_while(|b|b.is_ascii_digit()).count();
        if n==0{return None}
        let d=&self.0[..n];self.0=&self.0[n..];Some(d)
    }
    /// A whole number of at most 20 000.
    fn short(&mut self)->Option<u16>{
        self.next()?;let n=self.integer()?;
        if n.len()>5{return None}
        let v=n.iter().fold(0u32,|v,&d|10*v+(d-b'0') as u32);
        (v<=20_000).then_some(v as u16)
    }
    fn integer(&mut self)->Option<&'a[u8]>{
        let n=self.digits()?;
        (n.len()==1||n[0]!=b'0').then_some(n)
    }
    fn ignore_win(&mut self)->Option<()>{
        self.next()?;
        if let Some(s)=self.0.strip_prefix(b"-"){self.0=s}
        self.integer()?;
        if let Some(s)=self.0.strip_prefix(b"."){self.0=s;self.digits()?;}
        if let Some([b'e'|b'E',s @ ..])=Some(self.0){
            self.0=match s{[b'+'|b'-',tail @ ..]=>tail,_=>s};self.digits()?;
        }
        Some(())
    }
    fn cell(&mut self)->Option<Cell<'a>>{
        if self.next()?==b'"'{return Some(Cell::Symbol(self.token()?))}
        let n=self.integer()?;
        if n.len()>2{return None}
        Some(Cell::Number(n.iter().fold(0u8,|v,&d|10*v+d-b'0')))
    }
}
#[derive(Clone,Copy)]
enum Cell<'a>{Symbol(&'a [u8]),Number(u8)}
fn parse_event(raw:&[u8])->Option<(usize,Action)>{
    if raw.len()>2048{return None}
    let mut r=Reader(raw);
    let (mut station,mut kind,mut count,mut win)=(None,None,0,false);
    let (mut at,mut times,mut held,mut ms)=(None,[0u16;5],None,None);
    let mut data=[[Cell::Number(0);5];4];
    let mut cols=0;
    r.eat(b'{')?;
    loop{
        let key=r.token()?;r.eat(b':')?;
        match key{
            b"id" if station.is_none()=>{
                let id=r.token()?;
                station=Some(STATIONS.iter().position(|s|s.id==id)?);
            }
            b"e" if kind.is_none()=>kind=Some(r.token()?),
            b"win" if !win=>{r.ignore_win()?;win=true;}
            b"cells" if count==0=>{
                r.eat(b'[')?;
                loop{
                    let row=data.get_mut(count)?;
                    r.eat(b'[')?;
                    let mut n=0;
                    loop{
                        *row.get_mut(n)?=r.cell()?;
                        n+=1;
                        if r.next()!=Some(b','){break}
                        r.eat(b',')?;
                    }
                    if cols!=0&&n!=cols{return None}
                    cols=n;
                    count+=1;
                    r.eat(b']')?;
                    if r.next()!=Some(b','){break}
                    r.eat(b',')?;
                }
                r.eat(b']')?;
            }
            b"at" if at.is_none()=>{
                r.eat(b'[')?;
                let mut n=0;
                loop{
                    *times.get_mut(n)?=r.short()?;n+=1;
                    if r.next()!=Some(b','){break}
                    r.eat(b',')?;
                }
                r.eat(b']')?;at=Some(n);
            }
            b"held" if held.is_none()=>held=Some(r.token()?),
            b"ms" if ms.is_none()=>ms=Some(r.short()?),
            _=>return None
        }
        if r.next()!=Some(b','){break}
        r.eat(b',')?;
    }
    r.eat(b'}')?;
    if r.next().is_some(){return None}
    let sid=station?;
    let s=&STATIONS[sid];let t=&TITLES[s.title];
    let action=match kind?{
        b"spin" if count==0&&!win&&at.is_none()&&held.is_none()&&ms.is_none()=>Action::Spin,
        b"leave" if count==0&&!win&&at.is_none()&&held.is_none()&&ms.is_none()=>Action::Leave,
        b"sit" if count==0&&!win&&at.is_none()&&held.is_none()&&ms.is_none()=>Action::Sit,
        kind @ (b"stop"|b"again") if (count==3 || count==4&&matches!(t.slug,b"champagne-tower"|b"lagoon-lights")) && cols==s.cols=>{
            let mut cells=[[0;5];3];
            for row in 0..count{
                for col in 0..cols{
                    let v=match data[row][col]{
                        Cell::Number(n) if (n as usize)<t.symbols.len()=>n,
                        Cell::Symbol(k)=>t.symbols.iter().position(|&v|v==k)? as u8,
                        _=>return None
                    };
                    if row<3{cells[row][col]=v}
                }
            }
            if kind==b"again"{
                // one letter a cell, row by row: 1 stays, 0 turns
                let word=held?;if word.len()!=3*cols||!word.iter().all(|b|matches!(b,b'0'|b'1'))||at.is_some(){return None}
                let mut stay=[[true;5];3];
                for (i,&b) in word.iter().enumerate(){stay[i/cols][i%cols]=b==b'1'}
                Action::Again(cells,stay,ms?)
            }else{
                if held.is_some()||ms.is_some(){return None}
                match at{None=>Action::Stop(cells),Some(n) if n==cols=>Action::Rest(cells,times),_=>return None}
            }
        }
        _=>return None
    };
    Some((sid,action))
}


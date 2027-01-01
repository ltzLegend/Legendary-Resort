// Wire format is deliberately narrow. The event callback never loads models or waits.
// ASCII station identifiers and .pix symbol keys require no JSON escape sequences.

#[derive(Clone,Copy,Debug,PartialEq)]
enum Action{Spin,Stop(bool),Leave}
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
    fn integer(&mut self)->Option<&'a[u8]>{
        let n=self.digits()?;
        (n.len()==1||n[0]!=b'0').then_some(n)
    }
    fn win(&mut self)->Option<bool>{
        self.next()?;
        let negative=self.0.starts_with(b"-");if negative{self.0=&self.0[1..];}
        let mut positive=self.integer()?.iter().any(|d|*d!=b'0');
        if let Some(s)=self.0.strip_prefix(b"."){self.0=s;positive|=self.digits()?.iter().any(|d|*d!=b'0');}
        if let Some([b'e'|b'E',s @ ..])=Some(self.0){
            self.0=match s{[b'+'|b'-',tail @ ..]=>tail,_=>s};self.digits()?;
        }
        Some(!negative&&positive)
    }
    fn cell(&mut self)->Option<()>{
        if self.next()?==b'"'{self.token()?;return Some(())}
        let n=self.integer()?;
        if n.len()>2{return None}
        Some(())
    }
}

fn parse_event(raw:&[u8])->Option<(usize,Action)>{
    if raw.len()>2048{return None}
    let mut r=Reader(raw);
    let (mut station,mut kind,mut count,mut win)=(None,None,0,None);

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
            b"win" if win.is_none()=>{win=Some(r.win()?);}
            b"cells" if count==0=>{
                r.eat(b'[')?;
                loop{
                    if count>=4{return None}
                    r.eat(b'[')?;
                    let mut n=0;
                    loop{
                        if n>=5{return None}r.cell()?;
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
            _=>return None
        }
        if r.next()!=Some(b','){break}
        r.eat(b',')?;
    }
    r.eat(b'}')?;
    if r.next().is_some(){return None}
    let sid=station?;
    let action=match kind?{
        b"spin" if count==0 && win.is_none()=>Action::Spin,
        b"leave" if count==0 && win.is_none()=>Action::Leave,
        b"stop" if count==0&&win.is_some() || (3..=4).contains(&count)&&matches!(cols,3|5)=> Action::Stop(win.unwrap_or(false)),
        _=>return None
    };
    Some((sid,action))
}


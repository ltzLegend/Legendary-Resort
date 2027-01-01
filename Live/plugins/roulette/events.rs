// Short ASCII wire schema. Every field is validated before touching a table.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct History {pub nums:[u8;20],pub len:usize}
impl History{
    const EMPTY:Self=Self{nums:[0;20],len:0};
    fn front(&self)->Option<u8>{(self.len!=0).then_some(self.nums[0])}
    fn push(&mut self,n:u8){
        self.nums.copy_within(..19,1);
        self.nums[0]=n;
        self.len=(self.len+1).min(20);
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
enum Event{Open,/** the dealer has the ball in his hand */Take,
    /** number, ms until it rests, and where on the rim his hand lets it go (world angle in milliradians, 0: out of its pocket) */Spin(u8,u32,Option<u32>),
    Result(u8),History(History),Leave}
struct Reader<'a>(&'a[u8]);
impl<'a> Reader<'a>{
    fn next(&mut self)->Option<u8>{
        while matches!(self.0.first(),Some(b' '|b'\n'|b'\r'|b'\t')){self.0=&self.0[1..];}
        self.0.first().copied()
    }
    fn accept(&mut self,c:u8)->bool{
        if self.next()==Some(c){self.0=&self.0[1..];true}else{false}
    }
    fn word(&mut self)->Option<&'a[u8]>{
        if !self.accept(b'"'){return None}
        let n=self.0.iter().position(|&b|b==b'"')?;
        let s=&self.0[..n];self.0=&self.0[n+1..];Some(s)
    }
    fn num(&mut self)->Option<u32>{
        self.next()?;
        let n=self.0.iter().take_while(|b|b.is_ascii_digit()).count();
        let val=uint(&self.0[..n])?;
        self.0=&self.0[n..];Some(val)
    }
}
fn parse(data:&[u8])->Option<(usize,Event)>{
    if data.len()>1024{return None}
    let mut q=Reader(data);
    if !q.accept(b'{'){return None}
    let (mut table,mut kind,mut number,mut ms,mut hist,mut from)=(None,None,None,None,None,None);
    let mut bits=0;
    let mut double_zero=false;
    loop{
        let k=q.word()?;
        if !q.accept(b':'){return None}
        let bit=match k{
            b"id"=>{table=Some(match q.word()?{b"07"=>0,b"08"=>1,b"T01"=>2,_=>return None});1}
            b"e"=>{kind=Some(q.word()?);2}
            b"n"=>{
                if q.accept(b'['){
                    let mut h=History::EMPTY;
                    if !q.accept(b']'){
                        loop{
                            let n=q.num()?;
                            if n>37{return None}
                            double_zero|=n==37;
                            if h.len<20{h.nums[h.len]=n as u8;h.len+=1;}
                            if q.accept(b']'){break}
                            if !q.accept(b','){return None}
                        }
                    }
                    hist=Some(h);
                }else{
                    let n=q.num()?;
                    if n>37{return None}
                    number=Some(n as u8);
                }
                4
            }
            b"ms"=>{let d=q.num()?;if d==0{return None}ms=Some(d);8}
            b"from"=>{let a=q.num()?;if a>6283{return None}from=Some(a);16}
            _=>return None
        };
        if bits&bit!=0{return None}
        bits|=bit;
        if q.accept(b'}'){break}
        if !q.accept(b','){return None}
    }
    if q.next().is_some(){return None}
    let t=table?;
    if t==2 && (number==Some(37)||double_zero){return None}
    Some((t,match (kind?,bits){
        (b"open",3)=>Event::Open,
        (b"take",3)=>Event::Take,
        (b"spin",15|31)=>Event::Spin(number?,ms?,from),
        (b"result",7)=>Event::Result(number?),
        (b"history",7)=>Event::History(hist?),
        (b"leave",3)=>Event::Leave,
        _=>return None,
    }))
}

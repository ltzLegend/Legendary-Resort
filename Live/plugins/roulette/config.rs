include!("decimal.rs");
const CONFIG_BYTES:&[u8]=include_bytes!("LegendaryRoulette47.txt");
#[derive(Clone,Copy,Debug,PartialEq)]
struct Config {
    enabled:bool,ambient:bool,sign:bool,
    min_wait:u32,max_wait:u32,roll:u32,show:u32,
    offsets:[V;3],ball:f32,dolly:f32,
}
const DEFAULT:Config=Config{
    enabled:true,ambient:true,sign:true,min_wait:40000,max_wait:60000,roll:9000,show:8000,
    offsets:[[0.;3];3],ball:0.,dolly:0.
};
fn uint(bytes:&[u8])->Option<u32>{
    if bytes.is_empty()||bytes.len()>10||(bytes.len()>1&&bytes[0]==b'0'){return None;}
    let mut v=0u32;
    for &b in bytes{
        if !b.is_ascii_digit(){return None;}
        v=v.checked_mul(10)?.checked_add((b-48) as u32)?;
    }
    Some(v)
}
fn parse_config(bytes:&[u8],out:&mut Config)->Result<(),u32>{
    let mut seen=0u32;
    let mut v=DEFAULT;
    for (n,row) in bytes.strip_prefix(&[239,187,191]).unwrap_or(bytes).split(|&c|c==10).enumerate(){
        let line=n as u32+1;
        let mut words=row.split(|&c|c==b'#').next().unwrap_or_default()
            .split(|c|c.is_ascii_whitespace()).filter(|s|!s.is_empty());
        let Some(k)=words.next() else{continue};
        let x=words.next().ok_or(line)?;
        let on=|| match x { b"0"=>Ok(false),b"1"=>Ok(true),_=>Err(line) };
        let time=|lo,hi|uint(x).filter(|t|(lo..=hi).contains(t)).ok_or(line);
        let trim=|s:&[u8],max:f32|decimal(s).filter(|n|n.abs()<=max).ok_or(line);
        let ix=match k{
            b"enabled"=>{v.enabled=on()?;0}
            b"ambient"=>{v.ambient=on()?;1}
            b"sign"=>{v.sign=on()?;2}
            b"min_wait_ms"=>{v.min_wait=time(40000,60000)?;3}
            b"max_wait_ms"=>{v.max_wait=time(40000,60000)?;4}
            b"roll_ms"=>{v.roll=time(3000,20000)?;5}
            b"show_ms"=>{v.show=time(1000,18000)?;6}
            b"wheel_07"|b"wheel_08"|b"wheel_T01"=>{
                let i=if k==b"wheel_07"{0}else if k==b"wheel_08"{1}else{2};
                v.offsets[i]=[trim(x,0.12)?,trim(words.next().ok_or(line)?,0.12)?,trim(words.next().ok_or(line)?,0.12)?];7+i
            }
            b"ball_z"=>{v.ball=trim(x,0.03)?;10}
            b"dolly_z"=>{v.dolly=trim(x,0.03)?;11}
            _=>return Err(line),
        };
        if words.next().is_some()||seen&(1<<ix)!=0{return Err(line)}
        seen|=1<<ix;
    }
    if seen!=4095||v.min_wait>v.max_wait{return Err(1)}
    *out=v;Ok(())
}

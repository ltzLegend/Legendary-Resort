include!("decimal.rs");
#[derive(Clone,Copy,Debug,PartialEq)]
struct Config {
    enabled:bool,ambient:bool,blur:bool,axis:usize,dir:f32,sign:f32,
    radians:bool,order:u64,zero:f32,inset:f32,rise:f32,keys:[u64;44]
}
const DEFAULT:Config=Config{
    enabled:true,ambient:true,blur:true,axis:0,dir:1.,sign:1.,radians:true,
    order:2,zero:0.,inset:0.,rise:0.,keys:INITIAL_KEYS
};
fn key(t:&[u8])->Option<u64>{
    let h=t.strip_prefix(b"0x")?;
    if h.len()!=16{return None}
    let mut v=0u64;
    for &c in h {
        v=(v<<4)|match c{b'0'..=b'9'=>c-48,b'a'..=b'f'=>c-87,b'A'..=b'F'=>c-55,_=>return None} as u64;
    }
    (v!=0).then_some(v)
}
fn parse_config(data:&[u8],out:&mut Config)->Result<(),u32>{
    let mut v=DEFAULT;
    let mut seen=0u64;
    for (n,row) in data.strip_prefix(&[239,187,191]).unwrap_or(data).split(|&b|b==10).enumerate(){
        let at=(n+1) as u32;
        let mut words=row.split(|&b|b==b'#').next().unwrap_or_default()
            .split(|b|b.is_ascii_whitespace()).filter(|s|!s.is_empty());
        let Some(k)=words.next()else{continue};
        let x=words.next().ok_or(at)?;
        let truth=||match x{b"0"=>Ok(false),b"1"=>Ok(true),_=>Err(at)};
        let sign=||match x{b"1"=>Ok(1.),b"-1"=>Ok(-1.),_=>Err(at)};
        let offset=|m|decimal(x).filter(|a|a.abs()<=m).ok_or(at);
        let ix=match k{
            b"enabled"=>{v.enabled=truth()?;0}
            b"ambient"=>{v.ambient=truth()?;1}
            b"blur"=>{v.blur=truth()?;2}
            b"axis"=>{v.axis=match x{b"x"|b"X"=>0,b"y"|b"Y"=>1,b"z"|b"Z"=>2,_=>return Err(at)};3}
            b"direction"=>{v.dir=sign()?;4}
            b"axis_sign"=>{v.sign=sign()?;5}
            b"units"=>{v.radians=match x{b"rad"=>true,b"deg"=>false,_=>return Err(at)};6}
            b"order"=>{v.order=match x{[c @ b'0'..=b'5']=>u64::from(*c-48),_=>return Err(at)};7}
            b"zero_deg"=>{v.zero=offset(360.)?;8}
            b"inset_m"=>{v.inset=offset(0.25)?;9}
            b"rise_m"=>{v.rise=offset(0.25)?;10}
            b"model"=>{
                let i=TITLES.iter().position(|item|item.slug==x).ok_or(at)?;
                v.keys[2*i]=key(words.next().ok_or(at)?).ok_or(at)?;
                v.keys[2*i+1]=key(words.next().ok_or(at)?).ok_or(at)?;
                11+i
            }
            _=>return Err(at)
        };
        if words.next().is_some() || seen & (1u64<<ix)!=0{return Err(at)}
        seen|=1u64<<ix;
    }
    if seen!=(1u64<<33)-1 || v.keys.iter().enumerate().any(|(i,k)|v.keys[..i].contains(k)){return Err(1)}
    *out=v;
    Ok(())
}


type Packed=[u64;7];
struct Meta { far:f32,weight:f32,hero:bool,lag:u32 }
#[derive(Clone,Copy)]
/// `dusk`: the colour after dark, for the lamps that change it (three more numbers at the end of their line).
struct Spec { day:Light,night:f32,dusk:Rgb }
type Config=[Spec;COUNT];
const EMPTY:Config=[Spec{day:Light{p:[0.;3],rgb:[0;3],range:1.,power:0.,far:0.},night:0.,dusk:[0;3]};COUNT];
const DEFAULTS:&[u8]=include_bytes!("../LegendaryLights41.txt");

// Decimal notation only, no exponent, locale, NaN or partial fields.
fn decimal(s:&[u8])->Option<f32>{
    let neg=s.first()==Some(&b'-');
    let mut dot=false;
    let mut n=0u32;
    let mut div=1u32;
    if s.len()>12 || s.is_empty() || s.last()==Some(&b'.') || s==b"-" {return None;}
    for &b in &s[neg as usize..] {
        if b==b'.' && !dot{dot=true;continue}
        if !b.is_ascii_digit(){return None}
        n=n.checked_mul(10)?.checked_add((b-b'0') as u32)?;
        if dot {div=div.checked_mul(10)?;}
    }
    let v=n as f32/div as f32;
    Some(if neg {-v}else{v})
}
fn parse_config(bytes:&[u8],out:&mut Config)->Result<(),u32>{
    let mut k=0;
    let mut line=0u32;
    if bytes.len()>65536{return Err(1)}
    for raw in bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes).split(|&b|b==10){
        line+=1;
        let content=raw.split(|&c|c==b'#').next().ok_or(line)?;
        let mut cols=content.split(|b|b.is_ascii_whitespace()).filter(|b|!b.is_empty());
        let Some(id)=cols.next() else{continue};
        if k>=COUNT || id!=IDS[k]{return Err(line)}
        let mut val=|lo:f32,hi:f32| ->Result<f32,u32>{
            let a=decimal(cols.next().ok_or(line)?).ok_or(line)?;
            if a<lo || a>hi {Err(line)}else{Ok(a)}
        };
        let x=val(-400.,400.)?;let d=val(-400.,400.)?;let z=val(-10.,240.)?;
        let mut rgb=[0;3];
        for c in &mut rgb {
            let v=val(0.,255.)?;
            if v as u8 as f32!=v{return Err(line)}
            *c=v as u8;
        }
        let range=val(0.1,80.)?;let power=val(0.,200000.)?;let night=val(0.,200000.)?;
        let mut dusk=rgb;
        let mut more=0;
        for c in cols {
            let v=decimal(c).ok_or(line)?;
            if more==3 || !(0.0..=255.0).contains(&v) || v as u8 as f32!=v {return Err(line)}
            dusk[more]=v as u8;more+=1;
        }
        if more!=0 && more!=3{return Err(line)}
        out[k]=Spec{day:Light{p:at(x,d,z-2.),rgb,range,power,far:META[k].far},night,dusk};
        k+=1;
    }
    if k==COUNT {Ok(())}else{Err(line+1)}
}
fn fixture(config:&Config,i:usize,t:f32)->Light {
    let spec=&config[i];
    let mut l=spec.day;
    l.power+=(spec.night-l.power)*t;
    if spec.dusk!=l.rgb {l.rgb=mix_rgb(l.rgb,spec.dusk,t)}
    l
}
fn tint(rgb:Rgb,filter:Rgb)->Rgb{
    core::array::from_fn(|i| ((rgb[i] as u16*filter[i] as u16+127)/255) as u8)
}

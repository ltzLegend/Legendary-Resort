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

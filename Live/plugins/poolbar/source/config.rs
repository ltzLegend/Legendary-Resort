include!("decimal.rs");
const DEFAULTS:&[u8]=include_bytes!("../LegendaryPoolBar43.txt");
// Ordered, complete snapshots. The loader parses into a private candidate.
macro_rules! settings {
    ($($id:ident $kind:ident $lo:literal $hi:literal),+ $(,)?) => {
        #[derive(Copy,Clone,PartialEq,Debug)]
        struct Config {$( $id:$kind ),+}
        const EMPTY:Config=Config{ $($id:0 as $kind),+ };
        const KEYS:&[&[u8]]=&[$(stringify!($id).as_bytes()),+];
        fn parse_config(text:&[u8],cfg:&mut Config)->Result<(),u32>{
            let mut data=text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text).split(|&b|b==b'\n');
            let mut number=0u32;
            let mut next=||{
                for line in data.by_ref(){
                    number+=1;
                    let mut fields=line.split(|&b|b==b'#').next()?.split(|x|x.is_ascii_whitespace()).filter(|s|!s.is_empty());
                    if let Some(k)=fields.next(){return Some((number,k,fields.next(),fields.next().is_some()))}
                }
                None
            };
            let mut candidate=EMPTY;
            $(
                let (n,k,field,extra)=next().ok_or(u32::MAX)?;
                let x=decimal(field.ok_or(n)?).ok_or(n)?;
                if extra || k!=stringify!($id).as_bytes() || x<($lo as f32) || x>($hi as f32) || x as $kind as f32!=x {return Err(n)}
                candidate.$id=x as $kind;
            )+
            if let Some(t)=next(){return Err(t.0)}
            if candidate.day_start>=candidate.night_start{return Err(9)}
            *cfg=candidate;
            Ok(())
        }
    }
}
settings!{
    enabled u8 0 1, music u8 0 1, day_gain f32 0 1, night_gain f32 0 1, range_m f32 8 60,
    day_start u8 0 22, night_start u8 1 23, crossfade_seconds f32 1 12,
    desk u8 1 3, reverse_desk u8 0 1, dj_gap_m f32 0.35 0.48, desk_z_m f32 -0.05 0.05,
    dj_cast u8 0 2, day_style u8 1 3, night_style u8 1 3,
    day_dancers u8 0 4, night_dancers u8 0 4, pool_standing u8 0 2, seat_rotation u8 0 7,
    upper_forward_m f32 -0.08 0.08, upper_z_m f32 -0.05 0.05,
    water_forward_m f32 -0.08 0.08, water_z_m f32 -0.05 0.05, spawn_lift_m f32 0.85 1.15,
    bartender_reach_m f32 -0.06 0.12, serve f32 0 1, diagnostics u8 0 1,
}
impl Config{
    fn night(self,h:u8)->bool{h<self.day_start||h>=self.night_start}
}


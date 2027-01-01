include!("decimal.rs");
const DEFAULTS:&[u8]=include_bytes!("../LegendaryWalkers76.txt");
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
            
            *cfg=candidate;
            Ok(())
        }
    }
}
settings!{
 enabled u8 0 1, staff u8 0 1, guests u8 0 1, cheers u8 0 1,
 staff_pace f32 0.85 1.35, guest_pace f32 0.80 1.15, 
 near_m f32 15 50, clear_m f32 5 12, spawn_lift_m f32 0.85 1.15,
 tray_choice u8 1 4, tray_x f32 -0.35 0.35, tray_y f32 -0.35 0.35,
 tray_z f32 -0.35 0.35, tray_pitch f32 -180 180, tray_roll f32 -180 180,
 tray_yaw f32 -180 180, diagnostics u8 0 1,
}

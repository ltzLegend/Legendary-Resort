// What the guest has on the machine stands on the machine itself: credit, bet and win are lit on its own glass while he plays it
// (the owner, 22 Dec 2026: "I wanna see the actual machine"). The gaming cabinets show it on the plate under the reels, the feature
// machines on the printed meters, the old one-armed machines on their red lamps. Places are in parts of the reel window, from its
// middle: across, and up. Nothing here calls the game; bridge.rs draws the marks.
include!("meters_sheet.rs");
/// The figures' colours, one row of the picture each: warm white, gold for a win, red lamps, and the words.
#[derive(Clone,Copy,PartialEq,Debug)] pub enum Ink{White,Gold,Lamp,Word}
/// One thing to draw, in parts of the screen (0 to 1 both ways).
#[derive(Clone,Debug,PartialEq)] pub enum Mark{Poly([[f32;2];4],u32),Line([f32;2],[f32;2],f32,u32),/** a piece of the picture (x, y, wide, high in its own points) and where it goes */Piece(Ink,[f32;4],[f32;4])}
const TABLE_TOP:[usize;4]=[0,96,192,288];pub const TALL:usize=336;
#[derive(Clone,Copy)] enum Glass{/** the four corners of the plate */Plate([[f32;2];4]),/** middle of the figures, their height */Strip(f32,f32),Lamps}
fn glass(id:&str)->Glass{
 let b=id.as_bytes();
 match (b.first(),b.get(2)){
    (Some(b'0'),Some(b'H')) if b[1]==b'0'=>Glass::Lamps,
    (Some(b'0'),Some(b'L')) if b[1]==b'0'=>Glass::Strip(-0.722,0.122),
    (Some(b'0'),Some(b'V')) if b[1]==b'0'=>Glass::Strip(-0.682,0.092),
    (Some(b'0'),Some(b'W'|b'C')) if b[1]==b'0'=>Glass::Strip(-0.654,0.088),
    (Some(b'2'),_) if b[1]>=b'1'=>Glass::Plate([[-0.500,-0.540],[0.517,-0.540],[0.541,-0.797],[-0.523,-0.797]]),
    _=>Glass::Plate([[-0.482,-0.540],[0.488,-0.540],[0.523,-1.150],[-0.517,-1.150]]),
 }
}
pub fn sum(cents:i64,sign:bool)->String{
 let v=cents.max(0);let mut s=String::new();let whole=(v/100).to_string();
 for (i,c) in whole.chars().enumerate(){if sign&&i>0&&(whole.len()-i)%3==0{s.push(',')}s.push(c)}
 format!("{}{}.{:02}",if sign{"$"}else{""},s,v%100)
}
struct Sheet_<'a>{out:&'a mut Vec<Mark>,aspect:f32}
impl Sheet_<'_>{
 fn glyphs(ink:Ink)->&'static [(char,u16,u16)]{if ink==Ink::Lamp{LAMP}else{BOLD}}
 fn wide(ink:Ink,s:&str)->f32{s.chars().filter_map(|c|Self::glyphs(ink).iter().find(|g|g.0==c)).map(|g|g.2 as f32+2.).sum()}
 /// Figures, `tall` high in parts of the screen's height, their middle at `y`; `x` is their right edge (`side` 1), middle (0.5) or left (0).
 fn figures(&mut self,ink:Ink,s:&str,x:f32,y:f32,tall:f32,room:f32,side:f32){
    let mut k=tall/CAP;let w=Self::wide(ink,s)*k/self.aspect;if w>room{k*=room/w}
    let mut x=x-side*Self::wide(ink,s)*k/self.aspect;let top=TABLE_TOP[ink as usize] as f32;
    for c in s.chars(){let Some(g)=Self::glyphs(ink).iter().find(|g|g.0==c) else{continue};
       let w=g.2 as f32+2.*PAD;self.out.push(Mark::Piece(ink,[g.1 as f32,top,w,CELL],[x-PAD*k/self.aspect,y-(CAP*0.5+PAD)*k,w*k/self.aspect,CELL*k]));x+=(g.2 as f32+2.)*k/self.aspect}
 }
 fn word(&mut self,s:&str,x:f32,y:f32,tall:f32,side:f32){
    let Some(w)=WORDS.iter().find(|w|w.0==s) else{return};let k=tall/28.;let wide=(w.2 as f32+16.)*k/self.aspect;
    self.out.push(Mark::Piece(Ink::Word,[w.1 as f32,TABLE_TOP[3] as f32,w.2 as f32+16.,48.],[x-8.*k/self.aspect-side*(wide-16.*k/self.aspect),y-25.*k,wide,48.*k]));
 }
}
/// Everything that is lit on the machine `id` now. `at` says where a place on it is on the screen.
pub fn meters(id:&str,credit:i64,bet:i64,win:i64,aspect:f32,at:impl Fn(f32,f32)->Option<[f32;2]>)->(Vec<Mark>,f32){
 let mut out=Vec::with_capacity(48);let mut s=Sheet_{out:&mut out,aspect};
 // seen askew, letters that stand upright would not lie on the glass: they go out while he looks around
 let level=|a:[f32;2],b:[f32;2]|{let t=((b[1]-a[1])/((b[0]-a[0]).abs().max(1e-4)*aspect)).abs();1.-((t-0.05)/0.07).clamp(0.,1.)};
 let paid=if win>0{Ink::Gold}else{Ink::White};let mut seen=0.;
 let mut lay=||->Option<()>{match glass(id){
    Glass::Plate(c)=>{
       let q=[at(c[0][0],c[0][1])?,at(c[1][0],c[1][1])?,at(c[2][0],c[2][1])?,at(c[3][0],c[3][1])?];seen=level(q[0],q[1]);
       let p=|u:f32,v:f32|{let m=|i:usize|{let a=q[0][i]+(q[1][i]-q[0][i])*u;let b=q[3][i]+(q[2][i]-q[3][i])*u;a+(b-a)*v};[m(0),m(1)]};
       let high=p(0.5,1.)[1]-p(0.5,0.)[1];let wide=p(1.,0.5)[0]-p(0.,0.5)[0];if high<0.012||wide<0.05{return None}
       let e=(0.0022/high).min(0.05);let f=e*high/(wide*aspect);
       s.out.push(Mark::Poly([p(f,e),p(1.-f,e),p(1.-f,1.-e),p(f,1.-e)],0x100D11FF));
       let slim=high<0.09;let (tag,num)=if slim{(0.15,0.46)}else{(0.105,0.34)};let (yt,yn)=if slim{(0.225,0.635)}else{(0.235,0.60)};
       for u in [0.425,0.665]{s.out.push(Mark::Line(p(u,0.20),p(u,0.80),0.0013,0xD8B26A70))}
       for (w,v,ink,a,b) in [("CREDIT",credit,Ink::White,0.035,0.405),("BET",bet,Ink::White,0.445,0.645),("WIN",win,paid,0.685,0.965)]{
          let m=(a+b)*0.5;let y=p(m,yt);s.word(w,y[0],y[1],tag*high,0.5);let y=p(m,yn);s.figures(ink,&sum(v,true),y[0],y[1],num*high,(b-a)*wide,0.5)}
    }
    Glass::Strip(mid,tall)=>{
       seen=level(at(-0.3,mid)?,at(0.3,mid)?);let high=(at(0.,mid-tall*0.5)?[1]-at(0.,mid+tall*0.5)?[1]).abs();
       for (v,ink,left,right) in [(credit,Ink::White,-0.336,-0.163),(bet,Ink::White,-0.052,0.078),(win,paid,0.186,0.320)]{
          let (h,w)=(tall*0.72,0.006);s.out.push(Mark::Poly([at(left,mid+h)?,at(right+w,mid+h)?,at(right+w,mid-h)?,at(left,mid-h)?],0x0A0B0CFF));
          let (a,b)=(at(left,mid)?,at(right,mid)?);s.figures(ink,&sum(v,true),b[0],b[1],high,(b[0]-a[0])*0.99,1.)}
    }
    Glass::Lamps=>{
       let c=[at(-0.289,-0.733)?,at(0.314,-0.733)?,at(0.315,-0.912)?,at(-0.287,-0.912)?];seen=level(c[0],c[1]);s.out.push(Mark::Poly(c,0x120E0AFF));
       let high=c[3][1]-c[0][1];
       for (w,v,left,right) in [("CREDITS",credit,-0.275,-0.075),("BET",bet,-0.045,0.085),("WINNER PAID",win,0.115,0.300)]{
          let m=(left+right)*0.5;let y=at(m,-0.768)?;s.word(w,y[0],y[1],high*0.13,0.5);let (a,b)=(at(left,-0.852)?,at(right,-0.852)?);
          s.figures(Ink::Lamp,&sum(v,false),(a[0]+b[0])*0.5,b[1],high*0.44,b[0]-a[0],0.5)}
    }
 }Some(())};
 if lay().is_none(){return (vec![],0.)}
 (out,seen)
}
/// The picture the figures are cut from, ready for the screen: every row in its colour (premultiplied BGRA).
pub fn picture()->(Vec<u32>,usize,usize){
 static COVER:&[u8]=include_bytes!("meters.bin");let w=SHEET.0;let mut px=vec![0u32;w*TALL];
 for (row,(from,high,ink)) in [(0usize,96usize,0xFFF3DCu32),(0,96,0xFFC23C),(96,96,0xFF3526),(192,48,0xD9B46C)].into_iter().enumerate(){
    let to=TABLE_TOP[row];for y in 0..high{for x in 0..w{let a=COVER[(from+y)*w+x] as u32;let m=|s:u32|((ink>>s&255)*a+127)/255;px[(to+y)*w+x]=a<<24|m(16)<<16|m(8)<<8|m(0)}}
 }
 (px,w,TALL)
}
#[cfg(test)]
mod meter_tests{
 use super::*;
 fn flat(u:f32,v:f32)->Option<[f32;2]>{Some([0.5+0.12*u,0.56-0.24*v])}
 fn text(m:&[Mark],k:Ink)->usize{m.iter().filter(|m|matches!(m,Mark::Piece(i,..) if *i==k)).count()}
 #[test]fn money_reads_like_money(){
    for (c,s) in [(0,"$0.00"),(88,"$0.88"),(100_000,"$1,000.00"),(123_456_789,"$1,234,567.89")]{assert_eq!(sum(c,true),s)}
    assert_eq!(sum(100_000,false),"1000.00");
 }
 #[test]fn every_machine_shows_all_three(){
    for id in ["16S2","01N1","21N1","26S3","00W1","00L2","00V1","00C6","00H1"]{for (c,b,w) in [(0,88,0),(100_000,2500,0),(98_765_400,50_000,12_345_600)]{
       let (m,seen)=meters(id,c,b,w,16./9.,flat);assert!(seen>0.99&&!m.is_empty(),"{id}");
       let lamp=id.starts_with("00H");let n:usize=[c,b,w].iter().map(|v|sum(*v,!lamp).len()).sum();
       assert_eq!(text(&m,Ink::White)+text(&m,Ink::Gold)+text(&m,Ink::Lamp),n,"{id}");assert_eq!(text(&m,Ink::Gold)>0,w>0&&!lamp);
       // nothing leaves its own field, and no two figures lie on each other
       let mut last=0f32;for p in &m{if let Mark::Piece(k,_,[x,y,w,h])=p{if *k==Ink::Word{continue}assert!(*x>0.42&&x+w<0.58&&*y>0.5&&y+h<0.9,"{id} {x} {y}");let mid=x+w*0.5;assert!(mid>last-0.0001,"{id}");last=mid}}
    }}
 }
 #[test]fn it_goes_out_when_the_glass_is_seen_askew(){
    let turned=|u:f32,v:f32|Some([0.5+0.12*u,0.56-0.24*v+0.10*u]);assert!(meters("16S2",0,88,0,16./9.,turned).1<0.01);
    assert!(meters("16S2",0,88,0,16./9.,|_,_|None).0.is_empty());
 }
 #[test]fn the_picture_has_every_row(){let (p,w,h)=picture();assert_eq!(p.len(),w*h);for r in 0..4{let y=TABLE_TOP[r]+20;assert!(p[y*w..(y+1)*w].iter().any(|v|v>>24>200),"row {r}")}assert!(p.iter().all(|v|(v>>16&255)<=v>>24))}
}

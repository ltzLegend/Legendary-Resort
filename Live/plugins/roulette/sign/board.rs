//! The number board as the guest at the table has it: at the right edge of his picture, upright and sharp. From his chair the
//! board on its mast stands half out of sight, and a board that is not wholly in view is not lit (projection.rs). What it says is
//! what the mast says: the number that hit in its colour, the twenty before it, the newest on top, and whether bets go down.
use super::colour;
use crate::History;
pub trait Pen{fn text(&mut self,s:&[u8],x:f32,y:f32,size:f32,rgba:u32,font:i32);fn poly(&mut self,p:&[f32],rgba:u32);fn line(&mut self,a:[f32;2],b:[f32;2],w:f32,rgba:u32);}
const WIDE:f32=0.1636;const TALL:f32=0.606;const RIGHT:f32=0.988;const TOP:f32=0.040;
const GOLD:u32=0xD9AE5CFF;const ROW:f32=0.0192;const FIRST:f32=0.188;
/// Where a line of figures `size` high has their middle, below the place it is drawn at.
const MIDDLE:f32=0.70;
fn dim(c:u32,k:f32)->u32{c&!255|((c&255) as f32*k) as u32}
fn round(pen:&mut impl Pen,x:f32,y:f32,w:f32,h:f32,r:f32,aspect:f32,c:u32){
    let mut p=[0f32;48];let q=[(x+w-r,y+r,-1.5707964f32),(x+w-r,y+h-r,0.),(x+r,y+h-r,1.5707964),(x+r,y+r,3.1415927)];
    let mut n=0;for (cx,cy,a) in q{for k in 0..6{let t=a+k as f32*0.31415927;p[n]=cx/aspect+r*cos(t)/aspect;p[n+1]=cy+r*sin(t);n+=2}}
    pen.poly(&p,c)
}
fn sin(x:f32)->f32{let mut x=x;while x>3.1415927{x-=6.2831853}while x< -3.1415927{x+=6.2831853}let q=x*x;x*(1.-q/6.*(1.-q/20.*(1.-q/42.*(1.-q/72.*(1.-q/110.)))))}
fn cos(x:f32)->f32{sin(x+1.5707964)}
/// The figures of a pocket: 37 is the double zero.
fn figures(n:u8,b:&mut [u8;3])->usize{if n==37{b[0]=b'0';b[1]=b'0';2}else if n>9{b[0]=b'0'+n/10;b[1]=b'0'+n%10;2}else{b[0]=b'0'+n;1}}
/// `fresh`: milliseconds since the last number hit. `weight`: how much of it is there while he sits down or gets up.
pub fn board(pen:&mut impl Pen,h:&History,open:bool,fresh:u32,weight:f32,aspect:f32){
    let k=weight.clamp(0.,1.);if k<0.01{return}
    let x0=RIGHT*aspect-WIDE;let y0=TOP;let mid=(x0+WIDE*0.5)/aspect;let at=|u:f32|(x0+WIDE*u)/aspect;
    round(pen,x0-0.004,y0-0.003,WIDE+0.008,TALL+0.009,0.014,aspect,dim(0x00000070,k));
    round(pen,x0,y0,WIDE,TALL,0.012,aspect,dim(0x9A7738FF,k));round(pen,x0+0.0016,y0+0.0016,WIDE-0.0032,TALL-0.0032,0.0106,aspect,dim(0x05060AFF,k));
    pen.text(b"L E G E N D A R Y",mid,y0+0.0075,0.0118,dim(0xC9A45CFF,k),3);
    let len=h.len.min(20);
    let flash=if fresh<3600{let t=fresh as f32/600.;0.5+0.5*cos(t*3.1415927)}else{0.};
    let (bx,by,bw,bh)=(x0+WIDE*0.10,y0+0.031,WIDE*0.80,0.112);
    if len>0{
        let n=h.nums[0];let c=colour(n);let edge=if flash>0.5{0xFFE3A0FF}else{0xF4F1EAFF};
        round(pen,bx,by,bw,bh,0.012,aspect,dim(edge,k));
        round(pen,bx+0.0024,by+0.0024,bw-0.0048,bh-0.0048,0.0098,aspect,dim([0xB5162BFFu32,0x0B7A47FF,0x101218FF][c],k));
        let mut b=[0u8;3];let l=figures(n,&mut b);pen.text(&b[..l],mid,by+bh*0.5-0.108*MIDDLE,0.108,dim(0xFFFFFFFF,k),2);
        pen.text([&b"RED"[..],b"GREEN",b"BLACK"][c],mid,by+bh+0.003,0.0165,dim([0xFF6070FFu32,0x46E596FF,0xF1EEE6FF][c],k),3);
    }else{
        round(pen,bx,by,bw,bh,0.012,aspect,dim(0x3A3428FF,k));round(pen,bx+0.0024,by+0.0024,bw-0.0048,bh-0.0048,0.0098,aspect,dim(0x0B0C11FF,k));
        pen.text(b"GOOD LUCK",mid,by+bh*0.5-0.0165*MIDDLE,0.0165,dim(GOLD,k),3);
    }
    let top=y0+FIRST;
    for u in [0.36,0.64]{pen.line([at(u),top],[at(u),top+ROW*20.],0.0010,dim(0xFFFFFF16,k))}
    for i in 0..len{
        let n=h.nums[i];if n>37{continue}let c=colour(n);let u=[0.80,0.50,0.20][c];let y=top+ROW*(i as f32+0.5);
        if i==0{let (w,t)=(WIDE*0.27,ROW*0.94);let (x,y)=(x0+WIDE*u-w*0.5,y-t*0.5);round(pen,x,y,w,t,0.004,aspect,dim(GOLD,k));round(pen,x+0.0013,y+0.0013,w-0.0026,t-0.0026,0.003,aspect,dim(0x05060AFF,k))}
        let mut b=[0u8;3];let l=figures(n,&mut b);
        pen.text(&b[..l],at(u),y-0.0176*MIDDLE,0.0176,dim([0xFF4A5CFFu32,0x3FE08FFF,0xF1EEE6FF][c],k*if i==0{1.}else{1.-0.018*i as f32}),2);
    }
    let (s,c)=if open{(&b"PLACE YOUR BETS"[..],0x4BEBA0FFu32)}else{(&b"NO MORE BETS"[..],0xFF6A55FF)};
    pen.text(s,mid,y0+TALL-0.0245,0.0140,dim(c,k),3);
}
#[cfg(test)]
mod board_tests{
    use super::*;
    #[derive(Default)]struct Paper{t:Vec<(String,f32,f32,f32,u32,i32)>,p:Vec<(Vec<f32>,u32)>,l:Vec<([f32;2],[f32;2],f32,u32)>,all:String}
    impl Pen for Paper{
        fn text(&mut self,s:&[u8],x:f32,y:f32,size:f32,c:u32,f:i32){let s=std::str::from_utf8(s).unwrap().to_string();self.all+=&format!("T|{s}|{x}|{y}|{size}|{c:08X}|{f}\n");self.t.push((s,x,y,size,c,f))}
        fn poly(&mut self,p:&[f32],c:u32){self.all+=&format!("P|{c:08X}|{}\n",p.iter().map(|v|v.to_string()).collect::<Vec<_>>().join(" "));self.p.push((p.to_vec(),c))}
        fn line(&mut self,a:[f32;2],b:[f32;2],w:f32,c:u32){self.all+=&format!("L|{c:08X}|{} {} {} {} {w}\n",a[0],a[1],b[0],b[1]);self.l.push((a,b,w,c))}
    }
    #[test]fn the_board_says_what_hit_and_what_came_before(){
        let mut h=History::EMPTY;for n in [7u8,29,18,22,9,31,14,20,1,33,16,24,37,30,8,11,0,32,5,17]{h.push(n)}
        let mut p=Paper::default();board(&mut p,&h,true,900,1.,16./9.);
        if let Ok(f)=std::env::var("BOARD_OUT"){std::fs::write(f,&p.all).unwrap()}
        let words:Vec<&str>=p.t.iter().map(|t|t.0.as_str()).collect();
        assert_eq!(words[..3],["L E G E N D A R Y","17","BLACK"]);assert_eq!(words[3],"17");assert_eq!(words[4..8],["5","32","0","11"]);assert!(words.contains(&"00"));assert_eq!(words.len(),24);assert_eq!(*words.last().unwrap(),"PLACE YOUR BETS");
        // the newest on top, black to the left, red to the right, green between; everything on the screen
        let rows=&p.t[3..23];assert!(rows.windows(2).all(|w|w[1].2>w[0].2));assert!(rows[1].1>rows[0].1&&rows[3].1<rows[1].1&&rows[3].1>rows[0].1);
        for q in &p.p{assert!(q.0.iter().all(|v|(0.0..=1.0).contains(v)));assert!(q.0.len()/2<=64)}
        h.push(2);let mut q=Paper::default();board(&mut q,&h,false,99999,0.5,16./9.);assert_eq!(q.t[1].0,"2");assert_eq!(q.t[22].0,"29");assert_eq!(q.t.last().unwrap().0,"NO MORE BETS");assert!(q.t.iter().all(|t|t.4&255<=128));
        let mut e=Paper::default();board(&mut e,&History::EMPTY,true,0,1.,16./9.);assert!(e.t.iter().any(|t|t.0=="GOOD LUCK"));let mut z=Paper::default();board(&mut z,&h,true,0,0.,16./9.);assert!(z.t.is_empty()&&z.p.is_empty());
    }
}

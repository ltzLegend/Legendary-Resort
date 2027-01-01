//! Legendary roulette number boards, using the 41B art and fitted 41Q double-sided frames.
//! One registered physical number tile per side. A single perspective-correct ViceHook draw
//! adds the full luminous face to the near, visible side without twenty script objects.
//! Scripts and unload are serialized by ViceHook. No reference crosses a fiber yield.
use super::History;
type Point=[f32;3];
type XY=[f32;2];
pub const W:usize=192;
pub const H:usize=426;
const C:[Point;3]=[[-40.759306,3091.583047,8.89],[-36.060843,3089.873086,8.89],[-43.727040,3092.610103,13.889944]];
// The public models are instanced from 06_cloth. The salon displays are embedded
// in casino and standsmain02. The lit planes are 26 mm either side of their post.
fn axis(t:usize,side:usize)->f32{if (t==2)==(side==1){1.}else{-1.}}
fn at(t:usize,side:usize,x:f32,y:f32,z:f32)->Point{
    let m=axis(t,side);
    [C[t][0]+(0.8660254*x+0.5*y)*m,C[t][1]+(0.5*x-0.8660254*y)*m,C[t][2]+z]
}
pub fn winner(t:usize,side:usize)->(Point,f32){
    (at(t,side,0.,0.030,0.180),if axis(t,side)>0.{core::f32::consts::FRAC_PI_6}else{-5.*core::f32::consts::FRAC_PI_6})
}
#[repr(align(4))]
struct Art([u8;4051968]);
static ART:Art=Art(*include_bytes!("sign/art.bin"));
fn section(out:&mut[u32],y:usize,base:usize,h:usize){
    let row=&mut out[y*W..(y+h)*W];
    // Aligned opaque little-endian BGRA strips compiled by sign/make_art.py.
    let input=unsafe{core::slice::from_raw_parts(ART.0.as_ptr().cast::<u32>(),ART.0.len()/4)};
    let src=&input[base*W..(base+h)*W];
    // Eight pixels per block. Avoid calling the generic byte-at-a-time CRT fallback.
    for (a,b) in row.chunks_exact_mut(8).zip(src.chunks_exact(8)){
        let p=unsafe{b.as_ptr().cast::<[u32;8]>().read()};
        unsafe{a.as_mut_ptr().cast::<[u32;8]>().write(p)};
    }
}
fn colour(n:u8)->usize{
    match n{0|37=>1,1|3|5|7|9|12|14|16|18|19|21|23|25|27|30|32|34|36=>0,_=>2}
}
pub fn paint(t:usize,board:&History,open:bool,out:&mut [u32]){
    if out.len()<W*H{return}
    let len=board.len.min(20);
    let n=if len==0{38}else{board.nums[0].min(38) as usize};
    section(out,0,if t==2{32}else{0},32);
    section(out,32,64+n*108,108);
    const BAR:usize=64+39*108;
    section(out,140,BAR,16);
    let mut counts=[0usize;3];
    for i in 0..20{
        let num=board.nums[i];
        let k=if i<len && num<=37{
            counts[colour(num)]+=1;
            num as usize+if i==0{38}else{0}
        }else{76};
        section(out,156+i*12,BAR+16+k*12,12);
    }
    if len>0 {
        let r=counts[0]*170/len;
        let g=(counts[0]+counts[1])*170/len;
        for y in 142..150{
            let line=&mut out[y*W+11..y*W+181];
            line[..r].fill(0xffbf1837);
            line[r..g].fill(0xff119361);
            line[g..].fill(0xff1c212b);
        }
    }
    section(out,396,BAR+16+77*12+(open as usize)*30,30);
}
#[path="sign/board.rs"] pub mod board;
#[cfg(not(any(test,sign_preview)))]
#[path="sign/live.rs"] mod live;
#[cfg(not(any(test,sign_preview)))]
pub use live::{draw,hide,seated,unload};
#[cfg(any(test,not(sign_preview)))]
#[path="sign/projection.rs"] mod projection;
#[cfg(test)]
mod checks{
 use super::*;
 #[test] fn face_strips(){
    let mut board=History::EMPTY;
    let mut face=vec![0;W*H];
    let mut prev=vec![0;W*H];
    for i in 0..38u8{
        board.push(i);
        paint(0,&board,true,&mut face);
        assert!(face.iter().all(|p|p>>24==255));
        assert_ne!(&face[32*W..140*W],&prev[32*W..140*W]);
        if i>=2{assert_eq!(&face[180*W..396*W],&prev[168*W..384*W]);}
        prev.copy_from_slice(&face);
    }
    assert_eq!(board.nums[0],37);assert_eq!(board.nums[19],18);
    paint(2,&board,false,&mut face);
    assert_ne!(&face[..32*W],&prev[..32*W]);
    assert_ne!(&face[396*W..],&prev[396*W..]);
    assert_eq!(&face[32*W..396*W],&prev[32*W..396*W]);
 }
 #[test] fn forward_and_reverse(){
    for t in 0..3{
        let (a,r)=winner(t,0);let (b,s)=winner(t,1);
        assert!(((s-r).abs()-core::f32::consts::PI).abs()<1e-5);
        assert!((a[0]+b[0]-2.*C[t][0]).abs()<1e-4);
        assert!((a[1]+b[1]-2.*C[t][1]).abs()<1e-3);
        assert_eq!(a[2],b[2]);
    }
 }
}


//! Inverse projective transform from the four measured screen corners to the sign art.
use super::{W,H,XY};
pub const CAP:usize=128*284;
#[derive(Clone,Copy,Debug)]
pub struct Face{
    pub rect:[f32;4],pub corners:[XY;4],pub size:[usize;2],
    // Rows of the inverse homography scaled into output pixels.
    inv:[[f32;3];3]
}
fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
}
pub fn quad(mut corners:[XY;4])->Option<Face>{
    let mut lo=[1f32;2];let mut hi=[0f32;2];
    for k in 0..4{
        let a=corners[k];let b=corners[(k+1)%4];let c=corners[(k+2)%4];
        if (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])<=1e-7{return None}
        for j in 0..2{
            if !(0.0..=1.0).contains(&a[j]) {return None}
            lo[j]=lo[j].min(a[j]);hi[j]=hi[j].max(a[j]);
        }
    }
    let w=hi[0]-lo[0];let h=hi[1]-lo[1];
    if w<0.004 || h<0.035{return None}
    // Quantized backing sizes avoid allocating for every centimetre of motion.
    let size=if h>0.18 {[128,284]}else if h>0.1{[84,188]}else{[48,108]};
    for a in &mut corners{a[0]=(a[0]-lo[0])/w;a[1]=(a[1]-lo[1])/h}
    let [a,b,c,d]=corners;
    let dx=[b[0]-c[0],d[0]-c[0],a[0]-b[0]+c[0]-d[0]];
    let dy=[b[1]-c[1],d[1]-c[1],a[1]-b[1]+c[1]-d[1]];
    let det=dx[0]*dy[1]-dx[1]*dy[0];
    if det.abs()<0.001{return None}
    let g=(dx[2]*dy[1]-dx[1]*dy[2])/det;
    let k=(dx[0]*dy[2]-dx[2]*dy[0])/det;
    let f=|j:usize|[(1.+g)*b[j]-a[j],(1.+k)*d[j]-a[j],a[j]];
    let [rx,ry,rz]=[f(0),f(1),[g,k,1.]];
    let col=[cross(ry,rz),cross(rz,rx),cross(rx,ry)];
    let inv=core::array::from_fn(|i|[col[0][i]/size[0] as f32,col[1][i]/size[1] as f32,col[2][i]]);
    Some(Face{rect:[lo[0],lo[1],w,h],corners,size,inv})
}
impl Face{
    pub fn same_shape(&self,prev:&Self)->bool{
        self.size==prev.size&&(0..4).all(|i|(0..2).all(|j|
            (self.corners[i][j]-prev.corners[i][j]).abs()*(self.size[j] as f32)<0.52))
    }
    pub fn render(&self,art:&[u32],dst:&mut [u32]){
        let [w,h]=self.size;
        let [a,b,c]=self.inv;
        // x86-64 includes SSE2. Solve four inverse rays together. Use a transparent
        // sentinel index for pixels outside the face, including tilted corners.
        use core::arch::x86_64::*;
        debug_assert_eq!(w%4,0);
        unsafe{
            let offsets=_mm_setr_ps(0.5,1.5,2.5,3.5);
            let base=|r:[f32;3]|_mm_mul_ps(offsets,_mm_set1_ps(r[0]));
            let (du,dv,dd)=(_mm_set1_ps(4.*a[0]),_mm_set1_ps(4.*b[0]),_mm_set1_ps(4.*c[0]));
            let zero=_mm_setzero_ps();let one=_mm_set1_ps(1.);
            let ww=_mm_set1_ps(W as f32);let hh=_mm_set1_ps(H as f32);
            for (i,row) in dst[..w*h].chunks_exact_mut(w).enumerate(){
                let y=i as f32+0.5;
                let start=|r:[f32;3]|_mm_add_ps(base(r),_mm_set1_ps(r[1]*y+r[2]));
                let (mut u,mut v,mut d)=(start(a),start(b),start(c));
                for p in row.chunks_exact_mut(4){
                    let f=_mm_div_ps(one,d);
                    let x=_mm_mul_ps(u,f);let y=_mm_mul_ps(v,f);
                    let valid=_mm_and_ps(_mm_cmpge_ps(_mm_min_ps(x,y),zero),_mm_cmplt_ps(_mm_max_ps(x,y),one));
                    let ax=_mm_cvttps_epi32(_mm_mul_ps(x,ww));
                    let ay=_mm_cvttps_epi32(_mm_mul_ps(y,hh));
                    let iy=_mm_add_epi32(_mm_slli_epi32::<7>(ay),_mm_slli_epi32::<6>(ay));
                    let outside=_mm_andnot_si128(_mm_castps_si128(valid),_mm_set1_epi32(-1));
                    let index=_mm_or_si128(_mm_add_epi32(ax,iy),outside);
                    let ids=core::mem::transmute::<__m128i,[u32;4]>(index);
                    for j in 0..4{p[j]=art.get(ids[j] as usize).copied().unwrap_or(0)}
                    u=_mm_add_ps(u,du);v=_mm_add_ps(v,dv);d=_mm_add_ps(d,dd);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn plane_and_perspective(){
        let mut out=vec![0;CAP];
        let src:Vec<u32>=(0..W*H).map(|i|i as u32+1).collect();
        let face=quad([[0.,0.],[1.,0.],[1.,1.],[0.,1.]]).unwrap();
        face.render(&src,&mut out);
        assert_eq!(out[0],1);assert_eq!(out[CAP-1],(W*H) as u32);
        let pts=[[0.15,0.10],[0.47,0.15],[0.52,0.75],[0.2,0.91]];
        let face=quad(pts).unwrap();
        face.render(&src,&mut out);
        assert_eq!(out[127],0);
        assert!(out[CAP/2+64]>0);
        for (i,[x,y]) in face.corners.iter().copied().enumerate(){
            let v=face.inv.map(|r|r[0]*x*face.size[0] as f32+r[1]*y*face.size[1] as f32+r[2]);
            let expected=[[0.,0.],[1.,0.],[1.,1.],[0.,1.]][i];
            for j in 0..2{assert!((v[j]/v[2]-expected[j]).abs()<1e-5)}
        }
        assert!(quad([[0.,0.];4]).is_none());
        assert!(quad([[0.,0.],[1.,1.],[1.,0.],[0.,1.]]).is_none());
    }
}


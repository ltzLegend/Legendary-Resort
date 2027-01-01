//! Calibrate one shared projective transform each camera turn from four
//! coplanar witnesses. No camera memory accesses or baked-in FOV/aspect.
use super::*;
pub struct Lens{eye:V, x:V,y:V,z:V, scale:[f32;2]}
fn unit(v:V)->Option<V>{
    let l=length(v);
    (l>0.001&&l.is_finite()).then(||v.map(|x|x/l))
}
fn cross([a,b,c]:V,[d,e,f]:V)->V{[b*f-c*e,c*d-a*f,a*e-b*d]}
impl Lens {
    pub fn from(eye:V,target:V,project:impl Fn(V)->Option<[f32;2]>)->Option<Self>{
        let ref_uv=project(target)?;
        let f=unit(sub(target,eye))?;
        let r=unit(cross(f,[0.,0.,1.]))?;
        let d=cross(f,r);
        // Large physical baseline to preserve precision at world offsets of kilometres.
        let ref_p=mad(eye,f,96.);
        let h=(0.5-(ref_uv[0]-0.5).abs().max((ref_uv[1]-0.5).abs())).min(0.42)*0.44;
        if h<0.036{return None}
        let p=|x:f32,y:f32|project(mad(mad(ref_p,r,x*h*96.),d,y*h*96.));
        let (a,b,c,e)=(p(-1.,-1.)?,p(1.,-1.)?,p(1.,1.)?,p(-1.,1.)?);
        let dif=|i:usize|[b[i]-c[i],e[i]-c[i],a[i]-b[i]+c[i]-e[i]];
        let [ax,bx,cx]=dif(0);let [ay,by,cy]=dif(1);
        let det=ax*by-bx*ay;
        if det.abs()<1e-6{return None}
        let g=(cx*by-cy*bx)/det;
        let k=(ax*cy-ay*cx)/det;
        let row=|l:f32,m:f32,n:f32|mad(mad(f.map(|x|x*(n+0.5*(l+m))),r,l/(2.*h)),d,m/(2.*h));
        let axis=|i:usize|row(b[i]*(1.+g)-a[i],e[i]*(1.+k)-a[i],a[i]);
        let (x,y,z)=(axis(0),axis(1),row(g,k,1.));
        let sz=dot(z,z);
        let scale=[x,y].map(|a|length(mad(a,z,-dot(a,z)/sz)));
        let lens=Self{eye,x,y,z,scale};
        let [u,v,_,_]=lens.at(target)?;
        (scale.iter().all(|v|v.is_finite()&&(0.03..10.).contains(v))&&
         (ref_uv[0]-u).abs()<0.0004&&(ref_uv[1]-v).abs()<0.0004).then_some(lens)
    }
    /// Normalized screen X, Y, and X/Y screen widths per metre.
    pub fn at(&self,point:V)->Option<[f32;4]>{
        let p=sub(point,self.eye);
        let z=dot(self.z,p);
        if !(0.24..=64.).contains(&z){return None}
        let x=dot(self.x,p)/z;let y=dot(self.y,p)/z;
        ((-0.20..=1.20).contains(&x)&&(-0.20..=1.20).contains(&y))
            .then_some([x,y,self.scale[0]/z,self.scale[1]/z])
    }
}

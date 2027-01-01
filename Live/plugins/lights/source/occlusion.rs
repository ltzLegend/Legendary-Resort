// Project the moving character at multiple heights. Overlay pixels have no depth test.
// Work in normalized screen units, keeping the near shoulder and head clear. Return
// an optional local mask. The lighting pass remains independent of its availability.
#[derive(Clone,Copy,Debug)]
struct Silhouette { cx:f32, cy:f32, sx:f32, sy:f32 }
impl Silhouette {
    fn track(cam:Pt,p:Pt,mut project:impl FnMut(Pt)->Option<[f32;2]>)->Option<Self>{
        if !cam.iter().chain(p.iter()).all(|x|x.is_finite()) ||
           !(0.68..180.).contains(&dist2(cam,p)) {return None;}
        let at_height=|z:f32| [p[0],p[1],p[2]+z];
        // Derive camera scale from the character, not a fixed centre-screen area.
        let mut hi=None;
        for dz in [0.75,0.5,0.25,0.,-0.25,-0.5,-0.75,-1.] {
            if let Some([x,y])=project(at_height(dz)) {
                if !(0.0..=1.).contains(&x)|| !(0.0..=1.).contains(&y){return None;}
                let Some((hx,hy,hz))=hi else {hi=Some((x,y,dz));continue};
                let span:f32=hz-dz;
                if span<0.49 {continue;}
                let ppm:f32=(y-hy)/span;
                if !(0.032..2.2).contains(&ppm){return None;}
                let cx:f32=(x+hx)*0.5;
                let sy=ppm*1.075;
                let sx=sy*0.5625+(x-hx).abs()*0.45;
                return Some(Self{cx,cy:hy+ppm*hz,sx,sy});
            }
        }
        None
    }
    // Conservative silhouette, with extra clearance for motion between presented frames.
    fn span(&self,top:f32,bottom:f32)->Option<(f32,f32)> {
        let z=(self.cy-bottom-0.006)/self.sy;
        let half=if z>0.945 || top>self.cy+1.35*self.sy+0.025 {return None}
            else if z>0.80 {0.225}
            else if z>0.55 {0.255}
            else if z>0.38 {0.435}
            else {0.51};
        let width=half*self.sx+0.008;
        Some((self.cx-width,self.cx+width))
    }
    #[cfg(test)]
    fn covers(&self,x:f32,y:f32,w:f32,h:f32)->bool {
        self.span(y,y+h).is_some_and(|(l,r)|x<r && x+w>l)
    }
    #[cfg(test)]
    fn clip(&self,x:f32,y:f32,w:f32,h:f32,mut paint:impl FnMut(f32,f32,f32,f32)){
        let Some((l,r))=self.span(y,y+h) else {paint(x,y,w,h);return;};
        if x<l {paint(x,y,w.min(l-x),h);}
        if x+w>r {let start=x.max(r);paint(start,y,x+w-start,h);}
    }
}


// When the camera tilts up only one projected sample of the actor can remain
// in view. Anchor a small local mask there. No samples means no body on screen.
fn partial_guard(cam:Pt,p:Pt,mut project:impl FnMut(Pt)->Option<[f32;2]>)->Option<Silhouette>{
    let d=dist2(cam,p);
    if !(0.68..180.).contains(&d){return None;}
    for z in [0.93,0.70,0.35,0.,-0.5,-1.]{
        if let Some([x,y])=project([p[0],p[1],p[2]+z]){
            if !(0.0..=1.).contains(&x)|| !(0.0..=1.).contains(&y){continue;}
            let mut dist=if d<9.{2.}else{8.};
            for _ in 0..4 {dist=0.5*(dist+d/dist);}
            let sy=(1.31/dist).clamp(0.052,1.45);
            return Some(Silhouette{cx:x,cy:y+z*sy,sx:sy*0.5625,sy});
        }
    }
    None
}

#[derive(Clone,Copy,Debug)]
struct Head { x:f32,y:f32,sy:f32,sx:f32 }
#[derive(Clone,Copy,Debug)]
struct Actor { body:Silhouette,head:Option<Head> }
impl Actor {
    // A pose-aware mask. The pivot sits near the base of the skull. Use its
    // measured projection for both size and centre, with a small frame margin.
    fn track(cam:Pt,p:Pt,bone:Option<Pt>,mut project:impl FnMut(Pt)->Option<[f32;2]>)->Option<Self>{
        let body=Silhouette::track(cam,p,&mut project).or_else(||partial_guard(cam,p,&mut project))?;
        let mut head=None;
        if let Some(h)=bone.filter(|&h|dist2(h,p)<1.40 && h[2]-p[2]> -0.55 && h[2]-p[2]<1.03){
            if let (Some([x,y]),Some([_,below]))=(project(h),project([h[0],h[1],h[2]-0.20])){
                let sy=(below-y)*5.;
                if (0.032..2.3).contains(&sy) && sy/body.sy>0.35 && sy/body.sy<2.1 {
                    head=Some(Head{x,y,sy,sx:sy*0.5625});
                }
            }
        }
        Some(Self{body,head})
    }
    fn span(&self,t:f32,b:f32)->Option<(f32,f32)>{
        let Some(h)=self.head else{return self.body.span(t,b)};
        let z=(h.y-b-0.0030)/h.sy;
        if z>0.221 || t>self.body.cy+1.35*self.body.sy+0.025 {return None;}
        let half=if z>0.147 {0.124} else if z>0.052 {0.157} else {0.176};
        let r=half*h.sx+0.0045;
        if z> -0.045 {return Some((h.x-r,h.x+r))}
        let (l,u)=self.body.span(t,b).unwrap_or((self.body.cx-r,self.body.cx+r));
        let half=if z> -0.105 {0.31} else if z> -0.32 {0.435} else {0.51};
        let shoulder=half*self.body.sx+0.005;
        Some(((self.body.cx-shoulder).min(h.x-r).min(l), (self.body.cx+shoulder).max(h.x+r).max(u)))
    }
    #[cfg(test)]
    fn covers(&self,x:f32,y:f32,w:f32,h:f32)->bool{
        self.span(y,y+h).is_some_and(|(l,r)|x<r && x+w>l)
    }
    fn clip(&self,x:f32,y:f32,w:f32,h:f32,mut paint:impl FnMut(f32,f32,f32,f32)){
        let Some((l,r))=self.span(y,y+h) else {paint(x,y,w,h);return};
        if x<l {paint(x,y,w.min(l-x),h);}
        if x+w>r {let z=x.max(r);paint(z,y,x+w-z,h);}
    }
}

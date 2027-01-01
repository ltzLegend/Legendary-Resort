//! All animated pixels follow the same signed world points used by the glass.
//! Paint narrow cores first. Flush all halos in one continuous additive run.
use super::{projection::Lens,*};
pub trait Draw{
    fn line(&mut self,a:[f32;4],b:[f32;4],width:f32,rgba:u32);
    fn halo(&mut self,p:[f32;4],diameter:f32,ratio:f32,tint:u32);
}
fn color(c:V,strength:f32)->u32{
    ((c[0] as u32)<<24)|((c[1] as u32)<<16)|((c[2] as u32)<<8)|strength.clamp(0.,255.) as u32
}
fn spectrum(p:&[V;3],v:f32)->V{
    let t=frac(v)*3.;let i=t as usize%3;
    mix(p[i],p[(i+1)%3],smooth(frac(t)))
}
pub fn paint(d:&mut impl Draw,lens:&Lens,s:&Station,a:&Frame,c:&Config,vis:[f32;4]){
    let light=0.51+0.49*a.pulse;
    let energy=(if a.spinning{1.27}else{light})+a.fade*0.56+a.flash;
    let white=[255.;3];
    let pool_color=mix(s.colors[0],s.colors[1],0.18);
    let spill=mix(pool_color,spectrum(&s.colors,1.+a.win),a.fade);
    // Spill is deliberately soft. Never draw a line through a chair or floor.
    for (j,strength,diameter,ratio) in [(2,31.*c.carpet,1.04,0.34),(3,24.*c.chair,0.52,0.54)]{
        if vis[j]<=0. || j==3&&!s.chair{continue}
        if let Some(p)=lens.at(s.targets[j]){
            d.halo(p,diameter,ratio,color(spill,vis[j]*strength*(0.46+0.55*energy)));
        }
    }
    for (i,path) in s.paths.iter().enumerate(){
        let visible=vis[path.zone];
        if visible<=0. && vis[1]<=0.{continue}
        let tint=s.colors[path.tint];
        // The outer edges climb as a pair. Button, frame and crest echo them.
        let phase=frac(a.head+if i<2{0.}else{i as f32*0.171});
        let ramp=if path.closed{1.}else{smooth(phase*8.)*smooth((1.-phase)*8.)};
        let hot=mix(tint,spectrum(&s.colors,2.+phase-a.win),a.fade);
        let whitehot=mix(hot,white,0.55+0.36*a.flash);
        let chase=ramp*energy;
        let pts=path.samples;
        // Chase is arc-length based. Clip the core to each real segment,
        // even at tight corners. Flash lights the full path with a spectral
        // front advancing along its length, followed by a fade to steady.
        let mut prev=None;
        for w in pts.windows(2){
            let [(p,ta),(q,tb)]=[w[0],w[1]];
            let weight=if (p[2]+q[2])*0.5<s.targets[1][2]+0.28{vis[1]}else{visible};
            if weight<=0.{prev=None;continue}
            let chase=chase*weight;
            if a.fade>0. {
                let x=prev.or_else(||lens.at(p));let y=lens.at(q);prev=y;
                if let (Some(x),Some(y))=(x,y){
                    let h=0.5*(ta+tb);
                    let pulse=wave(2.+h-1.55*a.win);
                    let t=mix(spectrum(&s.colors,2.+h-1.55*a.win),white,0.16+0.75*a.flash);
                    let power=(0.47+0.53*pulse)*weight*a.fade;
                    d.line(x,y,0.024,color(t,74.*power*c.glow));
                    d.line(x,y,0.011,color(mix(t,white,0.36),247.*power*c.cores));
                    if tb-ta>0.038{
                        let mid=mix([x[0],x[1],x[2]],[y[0],y[1],y[2]],0.5);
                        d.halo([mid[0],mid[1],mid[2],(x[3]+y[3])*0.5],0.30,1.,color(t,power*31.*c.glow));
                    }
                }
            }
            if chase<=0. || ta>phase+0.20 || tb<phase-0.38{continue}
            let segment=length(sub(q,p));
            let span=(tb-ta)/segment.max(0.0001);
            let offset=(phase-ta)/(tb-ta);
            if ta<=phase && tb>phase {
                if let Some(z)=lens.at(mix(p,q,offset)){
                    d.halo(z,0.267+0.063*a.fade,1.,color(hot,59.*chase*c.glow));
                    if a.fade>0.||a.spinning{d.halo(z,0.082,1.,color(whitehot,72.*chase*c.glow));}
                }
            }
            let start=(phase-0.093*span).max(ta);
            let end=(phase+0.044*span).min(tb);
            if start>=end{continue}
            let at=|x|lens.at(mix(p,q,(x-ta)/(tb-ta)));
            if let (Some(x),Some(y))=(at(start),at(end)){
                if a.fade>0.{d.line(x,y,0.018,color(hot,78.*chase*c.glow));}
                d.line(x,y,0.008,color(whitehot,206.*chase*c.cores));
            }
        }
    }
}


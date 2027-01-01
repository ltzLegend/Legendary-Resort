// 41Q world coordinates, packing, fixed camera checks and exterior show.
type Pt = [f32;3];
include!("occlusion.rs");
type Rgb = [u8;3];
#[derive(Clone,Copy)]
struct Light { p: Pt, rgb: Rgb, range: f32, power: f32, far: f32 }

const fn at(x:f32, d:f32, z:f32)->Pt {
    let (c,s) = (0.9396926,0.34202015);
    [-116.05+c*x-s*d,3119.125-s*x-c*d,2.0+z]
}
const PERIOD:u32=12_000;
const PINK:Rgb=[255,38,125];
const ICE:Rgb=[52,216,255];

fn xyz(xy:u64,zw:u64)->Pt {
    [f32::from_bits(xy as u32),f32::from_bits((xy>>32) as u32),
     f32::from_bits(zw as u32)]
}

fn ease(t:f32)->f32 {
    if t<=0. {0.} else if t>=1. {1.} else { t*t*(3.-2.*t) }
}
fn dusk(h:i32,m:i32)->f32 {
    if !(0..24).contains(&h) || !(0..60).contains(&m) {return 0.;}
    let t=h as f32+m as f32/60.;
    ease(if t>=12. {t-18.} else {6.-t})
}
fn dist2(a:Pt,b:Pt)->f32 {
    let [x,y,z]=[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
    x*x+y*y+z*z
}
fn in_site(cam:Pt)->bool {dist2(cam,at(18.,82.,32.))<520.*520.}
fn cells(light:&Light,amp:f32)->[u64;7] {
    let [x,y,z]=light.p;
    let [r,g,b]=light.rgb;
    [x.to_bits() as u64 | ((y.to_bits() as u64)<<32),z.to_bits() as u64,
     r as u64,g as u64,b as u64,light.range.to_bits() as u64,
     (light.power*amp).to_bits() as u64]
}
// A smooth, cyclic colour gradient. One second of travel per row,
// six seconds from the bridge to the string tips. Constant lamp power.
fn colour(ms:u32,lag:u32)->Rgb {
    let t=(ms%PERIOD+PERIOD-lag)%PERIOD;
    let rise=t.min(PERIOD-t) as f32 / (PERIOD/2) as f32;
    let f=ease((rise-0.10)/0.80);
    let blend=|i:usize,curve:f32| {
        (PINK[i] as f32*(1.-f)+ICE[i] as f32*f+4.*f*(1.-f)*curve+0.5) as u8
    };
    [blend(0,0.),blend(1,-22.),blend(2,61.)]
}

#[derive(Default)]
struct Wave { previous:Option<u32>, phase:u32, cycles:u32 }
impl Wave {
    // SDK returns i32 milliseconds. Reinterpret the low bits as unsigned
    // so an ordinary rollover does not interrupt the animation.
    fn advance(&mut self,now:Option<u32>)->bool {
        let previous=self.previous;
        self.previous=now;
        if let (Some(a),Some(b))=(previous,now) {
            let delta=b.wrapping_sub(a);
            // Ignore game timer resets or a large discontinuity after loading.
            if delta<PERIOD {
                self.phase+=delta;
                if self.phase>=PERIOD {
                    self.phase-=PERIOD;
                    self.cycles=self.cycles.wrapping_add(1);
                    return self.cycles==1 || self.cycles%5==0;
                }
            }
        }
        false
    }
}

fn focus_distance(cam:Pt,l:&Light,weight:f32)->f32 {
    let d=dist2(cam,l.p);
    let fade=1.-d/(l.far*l.far);
    // Scores diverge smoothly as candidates leave the visible range.
    if fade<=0. {return 1e10;}
    let factor=(fade/0.36).min(1.);
    // a lamp at the end of its reach gives its place up early
    d/(weight*weight*factor*factor*factor*factor)
}
fn sample_score(cam:Pt,overlook:f32,l:&Light,w:f32,feature:bool)->f32 {
    let far_weight=if feature {174.} else {30.};
    focus_distance(cam,l,w+(far_weight-w)*overlook)
}
fn lighting_origin(eye:Pt)->Pt {
    let d=local_d(eye);
    let x=local_x(eye).abs();
    let z=eye[2];
    if d<=3.75 || d>=31. || x>=14.4 || z<=3.60 || z>=16. {return eye;}
    let w=ease((d-3.75)/4.)*ease((31.-d)/5.5)
          *ease((14.4-x)/4.4)*ease((z-3.6)/2.4)*ease((16.-z)/4.);
    let anchor=at(2.40,18.25,7.09);
    if w>=1. {return anchor;}
    let lerp=|i:usize| eye[i]+w*(anchor[i]-eye[i]);
    [lerp(0),lerp(1),lerp(2)]
}
// The original lettering remains on the facade for ordinary gameplay and
// daylight. One complete, opaque sign face replaces it in the concert views.
fn marquee(cam:Pt,night:f32,mut project:impl FnMut(Pt)->Option<[f32;2]>,
           mut rect:impl FnMut(f32,f32,f32,f32,u32),
           mut letter:impl FnMut([u8;2],f32,f32,f32,u32))->usize {
    if !(0.0..=1.).contains(&night) || night<=0. || !showcase(cam) {return 0;}
    let label=b"LEGENDARY CASINO";
    let mut coords=[[0.;3];16];
    // Check the entire sign before submitting any part of it.
    let mut corners=[[0.;2];4];
    for (i,(x,z)) in [(46.28,24.48),(106.72,24.48),(46.28,18.96),(106.72,18.96)].into_iter().enumerate(){
        let Some(pt)=project(at(x,31.52,z)) else{return 0};
        if !pt.iter().all(|v|(0.0..=1.).contains(v)) {return 0;}
        corners[i]=pt;
    }
    let [a,b,c,d]=corners;
    if !(b[0]>a[0] && d[0]>c[0] && c[1]>a[1] && d[1]>b[1]) {return 0;}
    for (i,&ch) in label.iter().enumerate() {
        if ch==b' ' {continue;}
        // Optical spacing for the overlay font. Narrow glyphs need a smaller advance.
        let x=[49.57,52.74,56.30,59.86,63.46,67.41,71.37,75.17,78.87,
               81.24,86.01,89.93,93.61,96.09,98.91,102.94][i];
        let (Some([x0,top]),Some([x1,bottom]))=(project(at(x,31.52,25.)),project(at(x,31.52,18.5))) else{return 0};
        let h=bottom-top;
        if !(0.006..0.084).contains(&h) || !(a[0]..b[0]).contains(&x0){return 0;}
        // The text API positions the line box, including its ascent and leading.
        coords[i]=[(x0+x1)*0.5,top-h*0.047,h*0.808];
    }
    let l=a[0].min(c[0]);let r=b[0].max(d[0]);
    let cuts=(((b[1]-a[1]).abs().max((d[1]-c[1]).abs())*3600.) as usize+12).min(96);
    for j in 0..cuts {
        let f=(j as f32+0.5)/cuts as f32;
        let x=l+(r-l)*j as f32/cuts as f32;
        let y=a[1]+(b[1]-a[1])*f;
        let h=c[1]+(d[1]-c[1])*f-y;
        let w=(r-l)/cuts as f32+0.00036;
        rect(x,y,w,h,0x101c24ff);
        rect(x,y,w,h*0.21,0x172931ff);
        rect(x,y+h*0.81,w,h*0.19,0x101920ff);
    }
    let [r,g,b]=mix_rgb([198,163,100],[255,215,126],night);
    for (i,&ch) in label.iter().enumerate(){
        if ch!=b' ' {
            let [x,y,h]=coords[i];
            letter([ch,0],x,y,h,u32::from_be_bytes([r,g,b,255]));
        }
    }
    15
}

include!("reach.rs");
// Concert views retain the full portal and rim.
fn wing_and_marquee(cam:Pt, night:f32, mut project:impl FnMut(Pt)->Option<[f32;2]>,
        mut rect:impl FnMut(f32,f32,f32,f32,u32))->usize {
    if !showcase(cam){return 0;}
    if !(0.001..=1.).contains(&night) {return 0;}
    let mut count=0;
    let mut line=|a:[f32;2],b:[f32;2],rgb:Rgb|{
        let (dx,dy)=(b[0]-a[0],b[1]-a[1]);
        let short=dy.abs()*960.;
        if dx.abs()+dy.abs()<0.00006 || short>150. {return;}
        let n=(short as usize+1).min(42);
        let scale=1./n as f32;
        let [r,g,b]=rgb;
        let tint=u32::from_be_bytes([r,g,b,0]);
        let ice=u32::from_be_bytes([r.saturating_add(32),g.saturating_add(26),b.saturating_add(33),0]);
        let mut draw=|x:f32,y:f32,w:f32,h:f32,rgba:u32|{
            let l=(x-w*0.5).max(0.);let u=(y-h*0.5).max(0.);
            let r=(x+w*0.5).min(1.);let d=(y+h*0.5).min(1.);
            if r>l && d>u {rect(l,u,r-l,d-u,rgba);count+=1;}
        };
        for i in 0..n {
            let step=(i as f32+0.5)*scale;
            let x=a[0]+dx*step;
            let y=a[1]+dy*step;

            let w=dx.abs()*scale+0.00013;
            let h=0.00101;
            draw(x,y,w,h*4.7,tint|((night*39.)as u32));
            draw(x,y,w,h,ice|((night*201.)as u32));
        }
    };
    // A cool white cove around the crescent and its visible end cap.
    let rim=[(-49.0087,131.7803),(-52.3577,121.3904),(-54.3958,110.5373),(-55.0800,99.4500),(-54.3958,88.3627),(-52.3577,77.5096),(-49.0087,67.1197),(-44.4196,57.4126),(-38.6872,48.5931),(-31.9326,40.8476),(-24.,36.)];
    for z in [28.86,25.72,22.5,19.28,16.06,12.84,9.62,6.4] {
        let mut last=None;
        for &(x,d) in &rim {
            let cur=project(at(x,d,z));
            if let (Some(a),Some(b))=(last,cur) {line(a,b,if z>28. { [158,124,255] }else{[98,167,194]});}
            last=cur;
        }
    }
    for (x,d,r,z,color) in [
        (46.,31.52,107.,24.98,[113,218,231]),(46.,31.52,107.,18.52,[253,125,176]),
        (36.,35.,113.,10.99,[238,154,95]),(31.,30.,111.,18.34,[225,121,208]),
        (38.,34.,112.,7.6,[135,182,205])] {
        if let (Some(a),Some(b))=(project(at(x,d,z)),project(at(r,d,z))){line(a,b,color);}
    }


    count
}

// Each sky beam starts at the top of its physical front lens, 54 mm off
// the sloped rail. From here upwards only. The strings belong to the model.
const RAILS:[(f32,f32);6]=[
    (-6.92,15.383058),(-4.70,15.429464),(-2.48,15.458011),
    (-0.26,15.468879),(1.96,15.462138),(4.18,15.437744)
];
const VIEWS:[Pt;14]=[
    [-198.076,2803.122,123.],[-142.199,2810.453,119.],
    [-109.044,2831.375,98.],[-170.784,2933.660,67.],
    [-191.657,2841.225,103.],[-91.538,2800.528,134.],
    [-191.329,2795.346,118.],[-184.886,2915.381,66.],
    [-201.576,2813.974,89.],
    [-172.846,2892.908,47.000],
    [-148.241,2890.338,69.000],
    [-163.359,2904.353,38.000],
    [-185.663,2886.931,67.000],
    [-175.150,2901.196,56.000],
];
fn showcase(cam:Pt)->bool { VIEWS.iter().any(|&v|dist2(cam,v)<0.01) }
fn rail(i:usize,t:f32)->Pt {
    let (x,d)=RAILS[i];
    at(x+(i as f32-2.5)*3.6*t,d,125.2+80.*t)
}
// Alternate rose and ice above adjacent string tips. The champagne chase
// is applied to the sky beam colors. The static lenses have their own materials.
fn string_colour(ms:u32,i:usize,lag:u32)->Rgb {
    let (phase,t)=playhead(ms);
    let idle=colour(phase+if i%2==0 {0} else {PERIOD/2},lag);
    if ms<PERIOD {return idle;}
    let wave=show_colour(ms,lag);
    let beat=(t+6000-((i as u32*440+lag/3)%6000))%6000;
    let glow=1.-ease((beat.abs_diff(1200) as f32)/1100.);
    let sweep=mix_rgb(wave,[255,236,191],glow*0.86);
    let blend=(t.min(SHOW_MS-t) as f32)/1900.;
    mix_rgb(idle,sweep,blend)
}

fn beams(cam:Pt, night:f32, ms:u32, mut project:impl FnMut(Pt)->Option<[f32;2]>,
         mut rect:impl FnMut(f32,f32,f32,f32,u32))->usize {
    if !(showcase(cam)||walk_tower(cam)) || !in_site(cam) || !(0.0<night && night<=1.) {return 0;}
    let mut n=0;
    for i in 0..6 {
        let base=rail(i,0.);
        let amp=night*ease((1.-dist2(base,cam)/(440.*440.))/0.36);
        if amp<0.005 {continue;}
        let Some([x0,y0])=project(base) else {continue;};
        let mut top=[x0,y0];
        let mut extent=0.;
        if let Some(edge)=project(rail(i,1.)) {top=edge;extent=1.;}
        else {
            // Most tight compositions cut the beam off at the top edge.
            // Find a visible endpoint without drawing across the viewport.
            let mut high=1.;
            for _ in 0..8 {
                let mid=(extent+high)*0.5;
                if let Some(edge)=project(rail(i,mid)) {top=edge;extent=mid;}
                else {high=mid;}
            }
        }
        let [x1,y1]=top;
        if !(y0>y1+0.0005) || (x0-x1).abs()>0.15 {continue;}
        let [r,g,b]=string_colour(ms,i,6000);
        let tone=u32::from_be_bytes([r,g,b,0]);
        let core=u32::from_be_bytes([r.saturating_add(64),g.saturating_add(70),b.saturating_add(64),0]);
        let steps=((y0-y1)*130.+(x0-x1).abs()*750.+1.) as usize;
        let steps=steps.clamp(5,48);
        let step=1./steps as f32;
        let h=(y0-y1)*step;
        for j in 0..steps {
            let t=(j as f32+0.5)*step;
            let x=x0+(x1-x0)*t;
            let y=y0-h*(j+1) as f32;
            let fade=amp*(1.-ease((extent*t-0.2)/0.8));
            if fade<0.005 {continue;}
            for (w,rgb,a) in [(0.0034,tone,56.),(0.00086,core,224.)] {
                let w=w+(x1-x0).abs()*step*0.45;
                let left=(x-w*0.5).max(0.);
                let right=(x+w*0.5).min(1.);
                let upper=y.max(0.);
                let lower=(y+h+0.00016).min(1.);
                if right>left && lower>upper {
                    rect(left,upper,right-left,lower-upper,rgb|((fade*a) as u32));
                    n+=1;
                }
            }
        }
    }
    n
}

// The established sunset cue is game-local 19:00. This is a clock cue, not solar
// ephemeris. Sample while away from the site without drawing or changing time.
// Only a new observed morning/day rearms it. A held or rewound dusk cannot
// restart a completed performance. Accept a short skipped-minute crossing.
const SHOW_HOUR:i32=19;
const SHOW_MS:u32=48_000;
#[derive(Default)]
struct Sundown { started:Option<u32>, fired:bool, last:Option<i32> }
impl Sundown {
 fn update(&mut self,h:i32,m:i32,now:Option<u32>)->Option<u32> {
    if !(0..24).contains(&h) || !(0..60).contains(&m) {return None;}
    let minute=60*h+m;
    let cue=60*SHOW_HOUR;
    if minute<cue {
        if h<17 {self.fired=false;}
        self.started=None;
        self.last=Some(minute);
        return None;
    }
    if minute>cue+119 {
        self.started=None;
        self.last=Some(minute);
        return None;
    }
    let now=now?;
    let crossed=matches!(self.last,Some(prev) if prev<cue && minute-prev<=10);
    let in_window=minute<=cue+2 || crossed;
    if !self.fired && in_window {self.started=Some(now); self.fired=true;}
    self.last=Some(minute);
    let elapsed=now.wrapping_sub(self.started?);
    if elapsed>=SHOW_MS {self.started=None;return None;}
    Some(elapsed)
 }
}

// Preserve the normal wave phase under the timed score. Encode phase plus show
// age in one small integer for the existing lighting and overlay callbacks.
fn clock_phase(phase:u32,elapsed:Option<u32>)->u32 {
    let base=phase%PERIOD;
    match elapsed {
        Some(age) if age<SHOW_MS => PERIOD+((base+PERIOD-age%PERIOD)%PERIOD)*SHOW_MS+age,
        _=>base,
    }
}
fn playhead(ms:u32)->(u32,u32) {
    if ms<PERIOD {return (ms,0);}
    let code=ms-PERIOD;
    let t=code%SHOW_MS;
    ((code/SHOW_MS+t)%PERIOD,t)
}
fn mix_rgb(a:Rgb,b:Rgb,t:f32)->Rgb {
 let t=ease(t);
 let ch=|i:usize| (a[i] as f32+(b[i] as f32-a[i] as f32)*t+0.5_f32) as u8;
 [ch(0),ch(1),ch(2)]
}
fn show_colour(ms:u32,lag:u32)->Rgb {
 if ms<PERIOD {return colour(ms,lag);}
 let (normal,t)=playhead(ms);
 let tint=colour(normal,lag);
 let amber=[255,132,40];let white=[255,225,186];
 // Twilight gold, climbing the strings in a ribbon of warm white.
 let start=lag as f32*0.83;
 let rise=t as f32-start;
 let mut gold=mix_rgb(amber,white,(rise-600.)/1700.);
 gold=mix_rgb(gold,PINK,(rise-2800.)/2300.);
 gold=mix_rgb(tint,gold,t as f32/1600.);
 // Two faster pink and cyan sweeps, then a mirrored cascade.
 let sweep=colour((t*2+6000)%PERIOD,lag);
 let ripple=colour((t*3)%PERIOD,6000_u32.abs_diff(lag*2));
 let sweep=mix_rgb(gold,sweep,(t as f32-9500.)/2500.);
 let ripple=mix_rgb(sweep,ripple,(t as f32-22500.)/2500.);
 // Resolve to champagne, then blend to the phase of the regular night wave.
 let finale=mix_rgb(ripple,white,(t as f32-36500.-start*0.45)/2600.);
 mix_rgb(finale,tint,(t as f32-42000.)/6000.)
}


fn box_gain(x:f32,d:f32,z:f32,b:[f32;6],feather:f32)->f32 {
    let edge=(x-b[0]).min(b[1]-x).min(d-b[2]).min(b[3]-d).min(z-b[4]).min(b[5]-z);
    ease(edge/feather)
}
fn annex(x:f32,d:f32,z:f32)->(f32,f32,f32) {
    // Overlap the door reveals at both sides of the gallery. The connecting
    // passage is narrow, so the exterior near Pulse remains independent.
    let spa=box_gain(x,d,z,[9.30,30.75,1.,12.50,7.03,10.56],0.34)
        .max(box_gain(x,d,z,[23.97,26.40,11.67,13.38,7.03,9.93],0.30));
    let gym=box_gain(x,d,z,[18.73,30.87,20.38,32.60,7.03,11.15],0.34)
        .max(box_gain(x,d,z,[23.97,26.40,14.62,21.23,7.03,9.93],0.30));
    (gym.max(spa),spa,gym)
}

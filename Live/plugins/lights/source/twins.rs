// Real lamps (lamps138.py, 27 December 2026): things with a light in their own definition. They throw shadows, and mirrors and polished floors know them.
// Where one of them hangs, the light that a plugin asks for in the same place only fills, as long as that lamp burns: a third of it beside a lamp that shines
// downwards, nothing beside one that shines all around (the game's list of lights has 384 places). A lamp burns by day (6 to 18) or by night (19 to 5) with the
// strength the hour needs; in the two hours between, when the strength runs from one to the other, the asked light does it alone.
include!("twins.in");      // TWINS: x, y, z of the world; 1 where the lamp burns at every hour, 2 more where it shines all around, 4 without one by day, 8 without one at night; how far off it is still there; in the order of x
const FILL:f32=0.35;
fn share(t:f32,kind:u8)->f32{
    let fill=if kind&2!=0{0.}else{FILL};
    if kind&1!=0 {return fill}
    if kind&(if t<0.5{4}else{8})!=0 {return 1.}
    let e=(t.min(1.-t)/0.015).clamp(0.,1.);fill+(1.-fill)*e
}
/// Does a real lamp hang at `p`, and which kind?
fn twin(p:[f32;3])->Option<(u8,f32)>{
    let i=TWINS.partition_point(|q|q[0]<p[0]-0.06);
    TWINS[i..].iter().take_while(|q|q[0]<=p[0]+0.06).find(|q|(q[1]-p[1]).abs()<0.06&&(q[2]-p[2]).abs()<0.06).map(|q|(q[3] as u8,q[4]))
}
/// A real lamp is there up to `far` metres from him, and shines to sixty: farther out the asked light has its whole strength again.
fn yonder(p:[f32;3],eye:[f32;3],far:f32)->f32{
    let d=(0..3).map(|k|(p[k]-eye[k])*(p[k]-eye[k])).sum::<f32>();let (a,b)=if far>50.{(46f32,58f32)}else{(far-3.,far+3.)};
    ((d-a*a)/(b*b-a*a)).clamp(0.,1.)
}
/// The row of a light as it goes to the game: Some(false) if nothing is left of it.
fn beside(row:&mut Packed,t:f32,eye:[f32;3])->Option<bool>{
    let p=[f32::from_bits(row[0] as u32),f32::from_bits((row[0]>>32) as u32),f32::from_bits(row[1] as u32)];
    let (kind,far)=twin(p)?;
    let s=share(t,kind);let s=s+(1.-s)*yonder(p,eye,far);
    row[6]=(f32::from_bits(row[6] as u32)*s).to_bits() as u64;Some(s>0.004)
}
// The game's list holds 384 lights, its own lamps come last. At night by the pools it was full (384 of 384 in the barber's shop and on the golf deck, 27 December
// 2026): then lamps drop out and in, and the house flickers. So the asked lights give way when it gets narrow, the far and small ones first, and softly.
const NARROW:i32=350;const WIDE:i32=315;
/// How far the asked lights reach out in the next frame, from what the list held in this one.
fn breathe(reach:f32,held:i32)->f32{if held>=NARROW{(reach*0.985).max(22.)}else if held<WIDE{(reach*1.004).min(240.)}else{reach}}
/// The square root (this plugin has no mathematics library).
fn root(v:f32)->f32{if v<=0.{return 0.}let x=f32::from_bits((v.to_bits()>>1)+0x1fbd1df5);let x=0.5*(x+v/x);0.5*(x+v/x)}
/// What is left of a light `range` wide at a distance: a wide one counts as nearer.
fn heard(d:f32,range:f32,reach:f32)->f32{((reach-(d-3.*range))/8.).clamp(0.,1.)}
#[cfg(test)]
mod twin_tests{
    use super::*;
    #[test]fn they_lie_in_order(){assert!(TWINS.windows(2).all(|w|w[0][0]<=w[1][0]));}
    #[test]fn every_one_is_found_and_nothing_beside_it(){
        for q in TWINS.iter(){assert!(twin([q[0],q[1],q[2]]).is_some_and(|k|k.0<16&&k.1>20.));assert!(twin([q[0],q[1],q[2]+0.0002]).is_some());}
        assert_eq!(twin([0.,0.,0.]),None);assert_eq!(twin([1e9,0.,0.]),None);
    }
    #[test]fn the_asked_light_does_the_hours_between_alone(){
        assert_eq!(share(0.,0),FILL);assert_eq!(share(1.,0),FILL);assert_eq!(share(0.5,0),1.);assert_eq!(share(0.5,1),FILL);assert_eq!(share(0.,2),0.);assert_eq!(share(0.5,2),1.);assert_eq!(share(0.5,3),0.);
        assert_eq!((share(0.,4),share(1.,4),share(0.,8),share(1.,8)),(1.,FILL,FILL,1.));
        for k in 0..4{let mut last=share(0.,k);for i in 1..=1000{let s=share(i as f32/1000.,k);assert!((s-last).abs()<0.08);last=s;}}
    }
    #[test]fn a_row_keeps_everything_but_its_strength(){
        for q in TWINS.iter(){
            let o:Packed=[q[0].to_bits() as u64|(q[1].to_bits() as u64)<<32,q[2].to_bits() as u64,255,200,150,5f32.to_bits() as u64,400f32.to_bits() as u64];let night=q[3] as u8;if night&8!=0{continue}let round=night&2!=0;
            let mut r=o;assert_eq!(beside(&mut r,1.,[q[0]+9.,q[1],q[2]]),Some(!round));assert_eq!(r[..6],o[..6]);assert!((f32::from_bits(r[6] as u32)-if round{0.}else{400.*FILL}).abs()<0.01);
            let mut r=o;assert_eq!(beside(&mut r,1.,[q[0]+80.,q[1],q[2]]),Some(true));assert_eq!(r,o);
        }
        let mut r:Packed=[0,0,255,200,150,0,0];assert_eq!(beside(&mut r,1.,[0.;3]),None);
    }
    #[test]fn a_full_list_empties_itself_and_the_near_ones_stay(){
        // 150 lamps of the game, 300 asked lights from 2 to 150 metres away
        let d:[f32;300]=core::array::from_fn(|i|2.+i as f32*0.5);let mut reach=240f32;let mut most=0;
        for n in 0..1200{let sent=d.iter().filter(|d|heard(**d,4.,reach)>0.).count() as i32;let held=(150+sent).min(384);reach=breathe(reach,held);if n>400{most=most.max(held);}}
        assert!(most<NARROW+4,"{most}");assert!(reach>60.);assert_eq!(heard(9.,4.,reach),1.);
        for _ in 0..2000{reach=breathe(reach,200);}assert_eq!(reach,240.);
    }
    #[test]fn the_root_is_near_enough(){for i in 0..4000{let v=i as f32*7.3+0.01;assert!((root(v)-v.sqrt()).abs()<v.sqrt()*0.0005,"{v}");}assert_eq!(root(0.),0.);}
}

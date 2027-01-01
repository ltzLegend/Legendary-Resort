// X, D and absolute world height. Local heading 0 faces -D, 270 faces +X.
// The resort is rotated -20 degrees. Native heading is in radians.
type V=[f32;3];
const C:f32=0.93969262;
const S:f32=0.34202015;
const fn world([x,d,z]:V)->V{[-116.05+C*x-S*d,3119.125-S*x-C*d,z]}
const fn yaw(a:f32)->f32{(a-20.)*core::f32::consts::PI/180.}
const BAR:V=world([4.,75.35,4.45]);
const MIXER:V=world([-3.4,65.,5.55]);
const CENTER:V=world([-3.4,65.,4.45]);
const MAX:usize=18;
const ENTER:f32=78.;
const EXIT:f32=100.;
const ORIGIN:f32=1.045;
const N:usize=22;
const DESK:usize=0;
const DJ:usize=1;
const HOST:usize=2;
const GUEST:usize=3;
const DANCE:usize=5;
const WET:usize=9;
const TOP:usize=14;
const DESKS:[u64;3]=[
    0x32908EF15D022ED9, // prop_am_dj_desk_01a
    0x3C7FB003705BADA4, // int_yht_1_dj_table_01
    0xA5AC7392E85D8F16, // nm19_clb1b_df_dj_table
];
const SWIM:[u64;10]=[
    0xAC4BAF73C30F4990,0x6711F5ABD530E273,0xE81F045CEE8719B0,0xAD10AAE9DA5F8EBE,
    0x21B70666A2511C22,0x713815A915DB4A0A,0xA6FFE863FF226DFF,0xE04153C9461BA415,
    0xE431F192B66BE61B,0xE5C46BAB542BB8BD,
];
const STOOLS:[u64;4]=[0x1A751DE6,0xE82C6C29,0xBEA3A7FB,0x016476CC];
const LABEL:[&[u8];N]=[b"desk",b"DJ",b"bartender",b"pool1",b"pool2",
    b"dance1",b"dance2",b"dance3",b"dance4",b"swimSeat1",b"swimSeat2",b"swimSeat3",
    b"swimSeat4",b"swimSeat5",b"upper1",b"upper2",b"upper3",b"upper4",b"upper5",
    b"upper6",b"upper7",b"upper8"];
fn d2(a:V,b:V)->f32{(a[0]-b[0])*(a[0]-b[0])+(a[1]-b[1])*(a[1]-b[1])+(a[2]-b[2])*(a[2]-b[2])}
fn addz(mut p:V,z:f32)->V{p[2]+=z;p}
fn sane(p:V)->bool{p.iter().all(|x|x.is_finite()&&x.abs()<50000.)}
#[derive(Copy,Clone,PartialEq,Debug,Default)]
struct Aim { point:V, yaw:f32, model:u64, action:u64 }
impl Aim {
    // point is the object origin, a standing surface, or a cushion.
    fn standing(self,i:usize)->V{
        addz(self.point,ORIGIN-if i>=TOP{0.76}else if i>=WET{0.75}else{0.})
    }
    fn spawn(self,i:usize,c:&Config)->V{
        if i==DESK{self.point}else{addz(self.standing(i),-c.spawn_lift_m)}
    }
    fn center(self,i:usize)->V{
        if i==DESK{MIXER}else if i>=WET{addz(self.point,0.26)}else{self.standing(i)}
    }
    // Test the engine vector instead of comparing angles across the 0/2π seam.
    fn facing(self,i:usize,front:V)->bool{
        let (x,y)=if i==DESK && self.yaw==yaw(60.){(-0.6427876,0.76604444)}
            else if i==DESK||i==DJ{(0.6427876,-0.76604444)}
            else if i==HOST{(C,-S)}
            else if i>=TOP+4{(S,C)}
            else if i>=TOP{(-S,-C)}
            else if i>=WET{(-C,S)}
            else{return true};
        sane(front) && front[0]*x+front[1]*y>if i==DESK{0.998}else{0.83}
    }
    fn aligned(self,i:usize,root:V,head:Option<V>)->bool{
        if !sane(root){return false}
        if i==DESK{return d2(self.point,root)<0.055*0.055}
        let Some(h)=head.filter(|p|sane(*p)) else{return false};
        let seat=i>=WET;
        let expected=if seat{self.point}else{self.standing(i)};
        let vertical=if seat{0.145}else{0.155};
        let r=if seat{0.25}else if i==HOST||i==DJ{0.17}else{0.26};
        let dx=root[0]-expected[0];let dy=root[1]-expected[1];
        let height=h[2]-expected[2];
        (root[2]-expected[2]).abs()<vertical && dx*dx+dy*dy<r*r
            && if (GUEST..DANCE).contains(&i){0.02..0.70}else{0.32..0.96}.contains(&height) && d2(h,root)<1.45
    }
}
fn desk(c:&Config,index:usize,min:V,max:V)->Option<(Aim,f32)>{
    if !sane(min)||!sane(max){return None}
    let [w,d,h]=core::array::from_fn(|i|max[i]-min[i]);
    if !(0.75..=3.2).contains(&w)|| !(0.30..=1.30).contains(&d)|| !(0.65..=2.15).contains(&h)
        || min.iter().chain(max.iter()).any(|v|v.abs()>3.25){return None}
    // Offset the object origin so the bounding box is centred on the clear pad.
    let sign=if c.reverse_desk==0{1.}else{-1.};
    let x=(max[0]+min[0])*0.5*sign;
    let y=(max[1]+min[1])*0.5*sign;
    let point=world([-3.40+0.5*x-0.8660254*y,65.-0.8660254*x-0.5*y,4.45+c.desk_z_m-min[2]]);
    Some((Aim{point,yaw:yaw(if sign>0.{240.}else{60.}),model:DESKS[index],action:0},d))
}
fn active(i:usize,c:&Config,night:bool,visit:u32)->bool{
    let k=if night{c.night_dancers}else{c.day_dancers} as usize;
    let wet=c.pool_standing as usize;
    match i{
        0|1=>false,2=>true,3..=4=>i-GUEST<wet,5..=8=>i-DANCE<k,9..=13=>true,
        _=>{
            // A stride of three spaces separates vacancies on the upper island.
            let rank=((i-TOP)*3+visit as usize+c.seat_rotation as usize)%8;
            rank<MAX-2-wet-k-5
        }
    }
}
fn person(i:usize,c:&Config,night:bool,visit:u32,depth:f32,attempt:usize)->Aim {
    let n=visit as usize;
    let mut model=SWIM[(n+3*i+attempt)%SWIM.len()];
    let (p,a,action)=match i {
        DJ=>{
            let sex=if c.dj_cast==0{n%2}else{c.dj_cast as usize-1};
            model=[0x10106997722B9FDF,0x7C6C790DADCBF05B][sex];
            let style=if night{c.night_style}else{c.day_style} as usize-1;
            let offset=depth*0.5+c.dj_gap_m;
            ([-3.40-0.8660254*offset,65.-0.5*offset,4.45],240.,
             if attempt%4==3{0x31903812+0*style as u64}else{[0xBC467459,0x431C74E2,0x7785B0CE][attempt%4]})
        }
        HOST=>{
            model=if night{0xF1A4A15A3C5F920C}else{0x301AE4367F491EE3};
            ([7.25+c.bartender_reach_m,74.35,3.7],270.,[0xBAE80858,0x65DD0BBC][attempt%2])
        }
        3..=4=>([9.50,if i==3{75.81}else{76.96},3.40],if i==3{110.}else{68.},0x392DFEC2),
        5..=8=>{
            let j=i-DANCE;
            let (x,d,h)=[(-2.15,66.73,44.),(-1.25,65.22,76.),(-0.64,67.65,50.),(0.24,66.04,70.)][j];
            let steps=if night{[0x7785B0CE,0xAF92DD46,0xB99AA242,0x431C74E2]}
                       else{[0x77B9DB1C,0x562CB17D,0x431C74E2,0x7785B0CE]};
            let step=steps[(j+attempt)%4];
            ([x,d,4.45],h,step)
        }
        9..=13=>([8.58-c.water_forward_m,73.35+(i-WET) as f32,3.95+c.water_z_m],90.,
             STOOLS[if attempt==0{[0,3,1,2,0][i-WET]}else{(attempt-1)%2}]),
        _=>{
            let j=i-TOP;
            let d=if j<4{72.98+c.upper_forward_m}else{77.42-c.upper_forward_m};
            ([2.185+0.90*(j%4) as f32,d,6.644+c.upper_z_m],if j<4{180.}else{0.},
              STOOLS[if attempt==0{(n+j)%4}else{(attempt-1)%2}])
        }
    };
    Aim{point:world(p),yaw:yaw(a),model,action}
}


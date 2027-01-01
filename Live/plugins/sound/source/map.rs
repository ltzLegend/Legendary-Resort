//! Site coordinates from the team's 41Q origin and Pool-Bar-43 booth.
//! Music follows the player rather than the camera (table shots can be overhead).
use super::config::Room::{self,*};
pub type Point=[f32;3];
pub fn site([x,y,z]:Point)->Point{
    let (a,b)=(x+116.05,y-3119.125);
    [a*0.93969262-b*0.34202015,-(a*0.34202015+b*0.93969262),z]
}
#[derive(Copy,Clone)]
pub struct Zone(pub Room,pub [f32;6]);
// First matching room owns a shared threshold. The south/north entries of
// the gallery lead into two short annex passages. The hall includes stairs.
// Thin floor tolerance accounts for animation/float error at a deck contact.
pub const ZONES:&[Zone]=&[
    Zone(Penthouse,[-67.,-56.,89.,110.,26.25,30.15]),
    Zone(HighLimit,[43.,91.,-10.,10.,10.70,18.7]),
    Zone(Lounge,[76.,110.,17.,28.,10.70,18.5]),
    // Live/plugins/lights/source/show.rs annex() from schedule.rs. Its door
    // returns intentionally take priority over the broad gallery footprint.
    Zone(Spa,[9.30,30.75,1.,12.50,6.69,10.56]),
    Zone(Spa,[23.97,26.40,11.67,13.38,6.73,9.93]),
    Zone(Gym,[18.73,30.87,20.38,32.60,6.69,11.15]),
    Zone(Gym,[23.97,26.40,14.62,21.23,6.73,9.93]),
    Zone(Casino,[42.,112.,-11.,30.,5.90,10.70]),
    Zone(Lobby,[-11.,15.,7.,23.,5.90,12.]),
    Zone(Gallery,[3.,51.,10.,18.,5.90,10.70]),
    Zone(Entrance,[-17.,17.,-21.,8.,1.55,12.]),
    // West balconies and the two south pool garden terraces, including
    // the recliner pairs in Resort-Rooms-55/f. Never paint through the suite.
    Zone(Terrace,[-56.30,-53.60,89.25,109.65,26.25,30.15]),
    Zone(Terrace,[33.,45.,75.,82.,4.05,7.35]),
    Zone(Terrace,[24.,31.,82.,89.,4.05,7.35]),
    // Club centre (-31.10,78.03) from Live/models/lift56/build56.py.
    // Its doors are inside the DJ radius. The west apron extends beyond it.
    Zone(Beach,[-50.,-21.,67.,90.,3.95,8.00]),
    // Lagoon outline spans x -38.19..103.65, d 62..172.51. Include the
    // five deck bars, dry perimeter and stairs down to the 2.60 m swim bed.
    Zone(Pool,[-53.6,113.,30.,187.,2.05,7.60]),
    Zone(Pool,[-35.,42.,23.,30.,2.05,6.35]),
];
pub fn room([x,d,z]:Point)->Option<Room>{
    for &Zone(r,[a,b,c,e,f,g]) in ZONES{
        if x>=a && x<=b && d>=c && d<=e && z>=f && z<=g{return Some(r)}
    }
    None
}
pub fn far([x,d,z]:Point)->bool{
    !((-75. ..=122.).contains(&x)&&(-27. ..=196.).contains(&d)&&(0. ..=34.).contains(&z))
}
pub fn dj([x,d,z]:Point)->f32{
    let (x,d,z)=(x+3.4,d-65.,z-5.55);
    let sq=x*x+d*d+z*z;
    // Feather the final four metres outside the booth's 45 m radius.
    let t=((sq-45.*45.)/(49.*49.-45.*45.)).clamp(0.,1.);
    t*t*(3.-2.*t)
}


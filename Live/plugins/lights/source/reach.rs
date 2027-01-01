fn local_d(p:Pt)->f32 { -(p[0]+116.05)*0.34202015-(p[1]-3119.125)*0.9396926 }
fn local_x(p:Pt)->f32 { (p[0]+116.05)*0.9396926-(p[1]-3119.125)*0.34202015 }
fn walk_tower(cam:Pt)->bool {
    let (x,d)=(local_x(cam),local_d(cam));
    // The rear 1.5 m of the roofed passage used to qualify as an open sky view.
    if (8.8..24.30).contains(&d) && x.abs()<9.2 && cam[2]<11.60 {return false;}
    (1.65..105.).contains(&cam[2]) && x.abs()<154. && ((22.85..292.).contains(&d) || (-176.0..-23.).contains(&d))
}
fn active_walk(cam:Pt,playing:Option<i32>)->bool {
    playing.is_some() && walk_tower(cam)
}

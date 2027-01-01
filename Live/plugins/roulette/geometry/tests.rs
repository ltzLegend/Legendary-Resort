use super::*;
const RPM:f32=16.0;
fn gap(a:[f32;3],b:[f32;3])->f64 {
    let mut d=0.0;
    for i in 0..3 {
        let x=a[i] as f64-b[i] as f64; d+=x*x;
    }
    d.sqrt()
}

#[test]
fn all_423750_pocket_angle_pairs() {
    let mut sampled=0;
    let mut worst:f64=0.0;
    for t in 0..3 {
        let count=if t==2 {37} else {38};
        for k in 0..count {
            let n=ORDER[t][k];
            let mut b=Ball::new(0);
            b.spin(t,n,1234,9000,RPM,None);
            for i in 0..3750 {
                let now=10234+i;
                let pos=b.position(t,now,RPM);
                // Independent inverse rotation in double precision. Test the
                // pocket index and centre, not agreement with the planner.
                let x=pos[0] as f64-CENTERS[t][0] as f64;
                let y=pos[1] as f64-CENTERS[t][1] as f64;
                let a=YAW[t] as f64+TAU*(now%3750) as f64/3750.0;
                let (s,c)=a.sin_cos();
                let (xx,yy)=(x*c+y*s,y*c-x*s);
                let nearest=((xx.atan2(yy)*count as f64/TAU).round() as isize).rem_euclid(count as isize);
                assert_eq!(ORDER[t][nearest as usize],n);
                let expected=TAU*k as f64/count as f64;
                let dx=xx-expected.sin()*RADIUS[t] as f64;
                let dy=yy-expected.cos()*RADIUS[t] as f64;
                let dz=pos[2] as f64-CENTERS[t][2] as f64+0.0015;
                let d=(dx*dx+dy*dy+dz*dz).sqrt();
                worst=worst.max(d);
                assert!(d<0.000124);
                sampled+=1;
            }
        }
    }
    assert_eq!(sampled,423750);
    assert!(worst<0.000124);
}

#[test]
fn boundaries_exact_odd_durations_and_wrap() {
    for t in 0..3 {
        for k in 0..if t==2 {37} else {38} {
            let n=ORDER[t][k];
            for span in [750u32,1997,6000,9000,17431,32116] {
                let now=0xffff_ffffu64-97+k as u64;
                let end=now+span as u64;
                let mut b=Ball::new((n+5)%37);
                let start=b.position(t,now,RPM);
                b.spin(t,n,now,span,RPM,None);
                assert_eq!(b.position(t,now,RPM),start);
                assert_eq!(b.position(t,end,RPM),Ball::new(n).position(t,end,RPM));
                assert!(gap(b.position(t,now,RPM),b.position(t,now+1,RPM))<0.0009);
                assert!(gap(b.position(t,end-1,RPM),b.position(t,end,RPM))<0.0009);
                assert!(gap(b.position(t,end+1,RPM),b.position(t,end,RPM))<0.0009);
                assert!(b.pose(t,end-1).z>REST);
                assert_eq!(b.pose(t,end).z,REST);
                assert_eq!(b.pose(t,end).w,0.0);
            }
            let mut b=Ball::new(1);
            b.spin(t,n,0,0,RPM,None);
            assert_eq!(b.position(t,0,RPM),Ball::new(n).position(t,0,RPM));
        }
    }
}

#[test]
fn interruption_has_no_first_frame_snap() {
    for t in 0..3 {
        let mut ambient=Ball::new(12);
        ambient.spin(t,35,0,9000,RPM,None);
        for ms in 0..=9000 {
            let mut user=ambient;
            user.spin(t,17,ms,9000,RPM,None);
            let before=ambient.position(t,ms,RPM);
            let after=user.position(t,ms,RPM);
            assert!(gap(before,after)<0.000001);
            assert!((ambient.pose(t,ms).w-user.pose(t,ms).w).abs()<1e-8);
            assert_eq!(user.position(t,ms+9000,RPM),Ball::new(17).position(t,ms+9000,RPM));
        }
    }
}

#[test]
fn steady_wheel_reversed_upper_run_and_three_returns() {
    for t in 0..3 {
        let mut b=Ball::new(0);
        b.spin(t,17,0,9000,RPM,None);
        let mut previous=b.position(t,0,RPM);
        let mut vz=0.;
        let mut peaks=0;
        for ms in 1..=9000 {
            let a=angle(t,ms,RPM);
            let da=(a as f64-angle(t,ms-1,RPM) as f64).rem_euclid(TAU);
            assert!((da-TAU/3750.).abs()<1.1e-6);
            let v=b.position(t,ms,RPM);
            assert!(gap(v,previous)<0.006);
            let p=b.pose(t,ms);
            if (530..=7500).contains(&ms) {
                assert!(p.w>TAU/3750.0);
                assert!((p.r-TRACK[t] as f64).abs()<1e-7);
                assert!((p.z-TRACK_HEIGHT).abs()<1e-7);
            }
            let dz=p.z-b.pose(t,ms-1).z;
            if ms>8099 && vz>0. && dz<=0. {peaks+=1;}
            vz=dz;
            previous=v;
        }
        assert_eq!(peaks,3);
        assert!(b.pose(t,800).w>b.pose(t,7300).w);
    }
}


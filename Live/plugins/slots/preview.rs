//! Standalone sampling helper included only by offline tests.
use super::*;
#[test]
fn motion_samples(){
    use std::io::Write;
    let path=std::path::Path::new(env!("SLOTS45_GENERATED")).join("preview.tsv");
    let mut out=std::fs::File::create(path).unwrap();
    let mut r=INITIAL;
    assert_eq!(STATIONS[0].id,b"01S1");
    assert!(r.event(br#"{"id":"01S1","e":"spin"}"#,0));
    r.focus.start=[0.,108.,252.,72.,180.];
    let s=r.selection.near(STATIONS[0].center);
    writeln!(out,"ms\tcol\tangle_deg\tblur\tsides\ttop_deg\tbottom_deg").unwrap();
    for t in (0..=3200).step_by(20){
        if t==900{
            assert!(r.event(br#"{"id":"01S1","e":"stop","cells":[["MIC","REC","PICK","WILD","ENCORE"],["REC","MIC","PICK","MIC","REC"],["ENCORE","WILD","PICK","REC","MIC"]],"win":0}"#,900));
        }
        r.plan.prepare(s,&r.focus,t,&DEFAULT);
        for col in 0..5{
            let want=|row|r.plan.get(Place{station:0,col,row}).unwrap_or(NO_WANT);
            writeln!(out,"{}\t{}\t{:.6}\t{}\t{}\t{:.6}\t{:.6}",t,col,want(0).angle,want(BLUR).show as u8,
                     want(1).show as u8,wrap(want(1).angle),wrap(want(-1).angle)).unwrap();
        }
    }
}

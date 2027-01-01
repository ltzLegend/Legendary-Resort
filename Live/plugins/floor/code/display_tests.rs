use super::*;
use std::fmt::Write;
pub fn save(name:&str,b:&display::Board){
    let base=std::path::Path::new("../build/previews");
    std::fs::create_dir_all(base).unwrap();
    let mut t=String::new();
    for item in &b.items{writeln!(t,"{:?}",item).unwrap()}
    assert!(!t.contains("NaN")&&!t.contains("inf,"));
    std::fs::write(base.join(format!("{name}.draw")),t).unwrap();
}
#[test] fn opening_and_browsing_never_confirm(){
    use crate::host::Key::*;
    let mut w=cashier::Window::default();w.phase=1;w.cage=true;w.statement.vouchers=Some(3750);
    let b=Bar{title:c"CASHIER   /   02",line:c"Exchange cash and value chips",keys:c"",metres:None};
    let draw=|name:&str,w:&cashier::Window|{
        let mut a=display::Board::new();
        a.teller(w,850000,150000,&b);
        save(name,&a)
    };
    draw("cashier",&w);
    assert_eq!(w.control(Some(A),0),Cmd::None);
    assert!(w.buying);
    assert_eq!(w.control(Some(Down),1),Cmd::None);
    assert_eq!(w.option,1);
    draw("cashier-buy",&w);
    assert_eq!(w.control(Some(A),2),Cmd::Talk);
    w.phase=2;draw("cashier-confirm",&w);
    assert_eq!(w.control(Some(B),3),Cmd::Next);
    w.phase=1;
    assert_eq!(w.control(Some(B),4),Cmd::None);assert!(!w.buying);
    for n in 1..5{
        assert_eq!(w.control(Some(Down),5),Cmd::None);assert_eq!(w.page,n);
        assert_eq!(w.control(Some(A),6),Cmd::Talk);assert_eq!(w.option,4+n);
    }
    assert_eq!(w.control(Some(B),7),Cmd::None);assert!(!w.active());
}

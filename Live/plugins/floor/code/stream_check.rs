// Read-only ViceHook 0.23.0 diagnostics for the isolated loose-file build.
#[derive(Clone,Copy)]
#[repr(C)]
struct Entry { name:[u8;256], hash:u32, kind:u32, key:u64, index:u32, flags:u32 }
const _:()=assert!(core::mem::size_of::<Entry>()==280);
const ZERO:Entry=Entry{name:[0;256],hash:0,kind:0,key:0,index:0,flags:0};
const EXPECTED:[&str;120]=include!("stream_names.rs");
fn summary(n:i32,rows:&[Entry])->(usize,usize,String){
    if n<0{return (0,0,"loader unavailable".to_owned())}
    let rows=&rows[..(n as usize).min(rows.len())];
    let mut count=0;
    let mut replaced=0;
    let mut missing=Vec::new();
    for &expected in &EXPECTED {
        let hit=rows.iter().find(|e|{
            let bytes=e.name.split(|&x|x==0).next().unwrap_or_default();
            bytes.eq_ignore_ascii_case(expected.as_bytes()) && e.flags & 3 != 0
        });
        if let Some(e)=hit {
            count+=1;
            replaced+=usize::from(e.flags & 1!=0);
        }else if missing.len()<4 {missing.push(expected);}
    }
    (count,replaced,missing.join(","))
}
#[cfg(not(test))]
#[link(name="ViceHook",kind="raw-dylib")]
extern "C" { fn streamFiles(kind:u32,rows:*mut Entry,cap:i32)->i32; }
#[cfg(not(test))]
pub fn probe()->bool {
    // Keep the buffer off the script fibre's stack.
    let mut rows=vec![ZERO;192];
    let n=unsafe{streamFiles(0,rows.as_mut_ptr(),rows.len() as i32)};
    let (seen,matched,missing)=summary(n,&rows);
    let msg=format!("41Q-T1 stream registered={seen}/120 replaced={matched} reported={n} first_missing={missing}");
    if let Ok(data)=std::ffi::CString::new(msg){unsafe{super::logLine(data.as_ptr())}}
    seen==EXPECTED.len()
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn missing_or_unavailable(){
        assert_eq!(summary(-1,&[]).2,"loader unavailable");assert_eq!(summary(0,&[]).0,0);
    }
    #[test]fn exact_names_only(){
        let mut v=vec![ZERO;120];
        for (row,name) in v.iter_mut().zip(EXPECTED){
            row.name[..name.len()].copy_from_slice(name.to_ascii_uppercase().as_bytes());row.flags=1;
        }
        v[3].flags=2;
        assert_eq!(summary(120,&v),(120,119,String::new()));
        v[10]=v[15];v[9].flags=0;v[12].name.fill(0xff);
        assert_eq!(summary(1999,&v).0,117);assert_eq!(summary(2,&v).0,2);
    }
}

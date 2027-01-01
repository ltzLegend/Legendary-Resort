#![cfg_attr(not(test),no_std)]
#![allow(non_snake_case)]
mod config;
#[cfg_attr(all(test,not(require_tracks)),allow(dead_code))]
mod files;
mod map;
mod host;
mod mail;
mod mixer;
#[cfg(not(test))]mod worker;
#[cfg(any(not(test),require_tracks))]mod audio;
#[cfg(test)]mod tests;
#[cfg(not(test))]
mod runtime{
    use core::ffi::c_void;
    #[no_mangle]pub static _fltused:i32=0;
    #[no_mangle]
    pub unsafe extern "C" fn memset(p:*mut c_void,v:i32,n:usize)->*mut c_void{
        for i in 0..n{p.cast::<u8>().add(i).write_volatile(v as u8)}
        p
    }
    #[no_mangle]
    pub unsafe extern "C" fn memcpy(p:*mut c_void,q:*const c_void,n:usize)->*mut c_void{
        for i in 0..n{p.cast::<u8>().add(i).write_volatile(q.cast::<u8>().add(i).read())}
        p
    }
    #[no_mangle]
    pub unsafe extern "C" fn memcmp(p:*const c_void,q:*const c_void,n:usize)->i32{
        for i in 0..n{
            let d=p.cast::<u8>().add(i).read_volatile() as i32-q.cast::<u8>().add(i).read() as i32;
            if d!=0{return d}
        }
        0
    }
    #[link(name="kernel32")]extern "system"{fn Sleep(ms:u32);}
    #[panic_handler]
    fn panic(_:&core::panic::PanicInfo)->!{loop{unsafe{Sleep(60000)}}}
}


//! LegendaryLights 44: 42 (the other agent's) with stronger lamps allowed, an indoor exposure, and lamps that stay lit in frames without a plugin turn, by Claude.
#![cfg_attr(not(test),no_std)]
#![allow(non_snake_case)]
#![cfg_attr(test,allow(dead_code))]
include!("show.rs");
include!("layout.rs");
include!("screens.rs");
include!("config.rs");
include!("schedule.rs");
include!("mood.rs");
include!("keep.rs");
include!("twins.rs");
#[cfg(not(test))] mod reload;
include!("plugin.rs");
#[cfg(test)] mod tests;

// No CRT startup on the host fiber. MSVC targets emit these for copies.
#[cfg(not(test))]
mod memory {
    use core::ffi::c_void;
    #[no_mangle]
    pub unsafe extern "C" fn memset(p:*mut c_void,v:i32,n:usize)->*mut c_void{
        for i in 0..n{p.cast::<u8>().add(i).write_volatile(v as u8);}
        p
    }
    #[no_mangle]
    pub unsafe extern "C" fn memcpy(p:*mut c_void,q:*const c_void,n:usize)->*mut c_void{
        for i in 0..n{p.cast::<u8>().add(i).write_volatile(q.cast::<u8>().add(i).read());}
        p
    }
    #[no_mangle]
    pub unsafe extern "C" fn memcmp(p:*const c_void,q:*const c_void,n:usize)->i32{
        let (p,q)=(p.cast::<u8>(),q.cast::<u8>());
        for i in 0..n{let d=p.add(i).read_volatile() as i32-q.add(i).read() as i32;if d!=0{return d;}}
        0
    }
}


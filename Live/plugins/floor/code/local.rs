#![no_std]
#[no_mangle]unsafe extern "C" fn memcpy(a:*mut u8,b:*const u8,n:usize)->*mut u8{
    for i in 0..n{a.add(i).write_volatile(b.add(i).read_volatile())}a
}
#[no_mangle]unsafe extern "C" fn memset(a:*mut u8,b:i32,n:usize)->*mut u8{
    for i in 0..n{a.add(i).write_volatile(b as u8)}a
}

#[no_mangle]unsafe extern "C" fn memcmp(a:*const u8,b:*const u8,n:usize)->i32{
    for i in 0..n{
        let delta=a.add(i).read_volatile() as i32-b.add(i).read_volatile() as i32;
        if delta!=0{return delta}
    }0
}

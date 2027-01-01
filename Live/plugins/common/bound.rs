//! Where the lift takes him (29 December 2026). During a ride his body stands in the cabin under the lobby and comes upstairs only when it is over, so the penthouse, the suites and the
//! Sky Bar used to begin with their furniture and their people when he was already looking. The doors plugin writes the end of the ride down when it begins, in the environment all
//! plugins share, as three whole numbers in centimetres of the game's world, and wipes it when he is there. Whoever fills a room by how near he is asks here first.
#[cfg(windows)] #[link(name = "kernel32", kind = "raw-dylib")] extern "system" { fn GetEnvironmentVariableA(name: *const core::ffi::c_char, to: *mut u8, room: u32) -> u32; }
/// The place he is on his way to, in the game's world; None while he goes nowhere.
#[cfg(windows)] pub fn bound() -> Option<[f32; 3]> { let mut b = [0u8; 48]; let n = unsafe { GetEnvironmentVariableA(c"LEGENDARY_BOUND".as_ptr(), b.as_mut_ptr(), 48) } as usize; if n == 0 || n >= 48 { None } else { read(&b[..n]) } }
/// "-6512 299433 2786" is (-65.12, 2994.33, 27.86).
pub fn read(b: &[u8]) -> Option<[f32; 3]> {
    let mut out = [0f32; 3]; let mut n = 0;
    for w in b.split(|&c| c == b' ').filter(|w| !w.is_empty()) {
        if n == 3 { return None } let (minus, w) = if w[0] == b'-' { (true, &w[1..]) } else { (false, w) }; if w.is_empty() || w.len() > 8 { return None }
        let mut v = 0i64; for &c in w { if !c.is_ascii_digit() { return None } v = v * 10 + (c - b'0') as i64; } out[n] = (if minus { -v } else { v }) as f32 * 0.01; n += 1;
    }
    (n == 3).then_some(out)
}

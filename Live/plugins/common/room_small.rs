// Portable, no_std counterpart to room.rs, reconstructed for the V1.0
// source release. The original build referenced an external room_small.rs.
// Environment variables are local to this game process. Slots 10 and 11
// belong to Walkers and PoolBar. Reserve five places for untracked guests.
mod guest_counts {
    use core::sync::atomic::{AtomicUsize, Ordering};
    const LIMIT: usize = 115;
    const SLOTS: usize = 15;
    static LAST: AtomicUsize = AtomicUsize::new(usize::MAX);

    #[link(name = "kernel32", kind = "raw-dylib")]
    extern "system" {
        fn SetEnvironmentVariableA(key: *const u8, value: *const u8) -> i32;
        fn GetEnvironmentVariableA(key: *const u8, value: *mut u8, capacity: u32) -> u32;
    }

    fn key(slot: usize) -> [u8; 14] {
        let mut name = *b"LEGENDARY_P\0\0\0";
        if slot >= 10 {
            name[11] = b'1';
            name[12] = b'0' + (slot - 10) as u8;
        } else {
            name[11] = b'0' + slot as u8;
        }
        name
    }

    pub(super) fn write(slot: usize, count: usize) {
        if slot >= SLOTS || LAST.load(Ordering::Relaxed) == count { return; }
        let mut text = [0u8; 12];
        let mut at = text.len() - 1;
        let mut n = count.min(LIMIT);
        loop {
            at -= 1;
            text[at] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 { break; }
        }
        if unsafe { SetEnvironmentVariableA(key(slot).as_ptr(), text[at..].as_ptr()) } != 0 {
            LAST.store(count, Ordering::Relaxed);
        }
    }

    pub(super) fn room() -> bool {
        let mut total = 0usize;
        for slot in 0..SLOTS {
            let mut text = [0u8; 12];
            let len = unsafe {
                GetEnvironmentVariableA(key(slot).as_ptr(), text.as_mut_ptr(), text.len() as u32)
            } as usize;
            if len == 0 || len >= text.len() { continue; }
            let mut value = 0usize;
            for &b in &text[..len] {
                if !b.is_ascii_digit() { value = 0; break; }
                value = (value * 10 + (b - b'0') as usize).min(LIMIT);
            }
            total += value;
            if total >= LIMIT { return false; }
        }
        true
    }

    #[cfg(test)]
    #[test]
    fn isolated_counts() {
        for i in 0..SLOTS {
            let name = key(i);
            let end = name.iter().position(|b| *b == 0).unwrap();
            assert_eq!(&name[..end], format!("LEGENDARY_P{}", i).as_bytes());
            unsafe { SetEnvironmentVariableA(name.as_ptr(), core::ptr::null()); }
        }
        assert!(room());
        write(10, 114);
        assert!(room());
        write(11, 1);
        assert!(!room());
        write(11, 0);
        assert!(room());
    }
}

fn ledger_write(slot: usize, count: usize) { guest_counts::write(slot, count); }
fn ledger_room() -> bool { guest_counts::room() }

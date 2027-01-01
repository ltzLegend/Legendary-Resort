//! Hot reload for the roulette plugin. The fiber submits at most one job per
//! second. All disk access, byte comparisons and parsing run on a worker.
//! Only the fiber publishes a complete, validated configuration to the game.
use super::{parse_config, Config, DEFAULT};
use core::{
    cell::UnsafeCell,
    ffi::c_void,
    ptr::null_mut,
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*},
};

type Handle = *mut c_void;
#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount64() -> u64;
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut Handle) -> i32;
    fn GetModuleFileNameW(module: Handle, path: *mut u16, count: u32) -> u32;
    fn FreeLibrary(module: Handle) -> i32;
    fn TrySubmitThreadpoolCallback(
        callback: unsafe extern "system" fn(Handle, Handle),
        context: Handle, env: Handle,
    ) -> i32;
    fn FreeLibraryWhenCallbackReturns(instance: Handle, module: Handle);
    fn CreateFileW(
        path: *const u16, access: u32, share: u32, security: Handle,
        disposition: u32, flags: u32, template: Handle,
    ) -> Handle;
    fn ReadFile(file: Handle, dst: *mut u8, size: u32, got: *mut u32, overlapped: Handle) -> i32;
    fn CloseHandle(file: Handle) -> i32;
}

const NAME: &[u8] = b"LegendaryRoulette47.txt\0";
const LIMIT: usize = 64 * 1024;
const IDLE: u32 = 0;
const READING: u32 = 1;
const READY: u32 = 2;
const TAKING: u32 = 3;
static STATE: AtomicU32 = AtomicU32::new(IDLE);
static NEXT: AtomicU64 = AtomicU64::new(0);
static DETACHED: AtomicBool = AtomicBool::new(false);

struct Mail {
    path: [u16; 32768],
    bytes: [[u8; LIMIT + 1]; 2],
    last: usize,
    length: Option<usize>,
    io_failed: bool,
    result: Option<Result<(), u32>>,
    candidate: Config,
}
struct Shared(UnsafeCell<Mail>);
// SAFETY: READING is owned exclusively by the one submitted job. TAKING
// belongs to the caller that acquired READY. Release/acquire transitions
// ensure these references cannot overlap, even during a script restart.
unsafe impl Sync for Shared {}
static MAIL: Shared = Shared(UnsafeCell::new(Mail {
    path: [0; 32768], bytes: [[0; LIMIT + 1]; 2], last: 0, length: None,
    io_failed: false, result: None, candidate: DEFAULT,
}));

// Refuse truncation or a bare filename. Never fall back to the game's CWD.
fn beside(path: &mut [u16], count: usize) -> bool {
    if count == 0 || count >= path.len() { return false; }
    let Some(i) = path[..count].iter().rposition(|&c| c == 92 || c == 47) else {return false};
    let suffix = &mut path[i + 1..];
    if suffix.len() < NAME.len() { return false; }
    for (p, &b) in suffix.iter_mut().zip(NAME) { *p = b as u16; }
    true
}

unsafe fn read(module: Handle, path: &mut [u16], buf: &mut [u8; LIMIT + 1]) -> Option<usize> {
    let count = GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32);
    if !beside(path, count as usize) || DETACHED.load(Acquire) { return None; }
    // GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_DELETE, OPEN_EXISTING.
    // Do not sample a file held for writing. Atomic replacements are safe.
    let file = CreateFileW(path.as_ptr(), 0x80000000, 5, null_mut(), 3, 0x80, null_mut());
    if file as isize == -1 { return None; }
    let mut used = 0;
    let result = loop {
        if used > LIMIT || DETACHED.load(Acquire) { break None; }
        let mut got = 0;
        let space = (buf.len() - used) as u32;
        if ReadFile(file, buf.as_mut_ptr().add(used), space, &mut got, null_mut()) == 0
            || got > space { break None; }
        if got == 0 { break Some(used); }
        used += got as usize;
    };
    CloseHandle(file);
    result
}

impl Mail {
    unsafe fn refresh(&mut self, module: Handle) -> Option<Result<(), u32>> {
        let next = self.last ^ 1;
        let Some(len) = read(module, &mut self.path, &mut self.bytes[next]) else {
            let report = !self.io_failed;
            self.io_failed = true;
            self.length = None;
            return report.then_some(Err(0));
        };
        self.io_failed = false;
        let bytes = &self.bytes[next][..len];
        if self.length == Some(len)
            && bytes.iter().zip(&self.bytes[self.last]).all(|(a,b)| a == b) {
            return None;
        }
        self.last = next;
        self.length = Some(len);
        self.candidate = DEFAULT;
        Some(parse_config(bytes, &mut self.candidate))
    }
}

unsafe extern "system" fn work(instance: Handle, module: Handle) {
    // Balance GetModuleHandleExW after control returns to kernel32, even
    // if the plugin host releases its own reference during the read.
    FreeLibraryWhenCallbackReturns(instance, module);
    if !DETACHED.load(Acquire) {
        let mail = &mut *MAIL.0.get();
        mail.result = mail.refresh(module);
    }
    STATE.store(READY, Release);
}

/// Invoke only from DLL_PROCESS_DETACH. Never wait on the loader lock.
pub fn detach() { DETACHED.store(true, Release); }

/// The caller owns the active configuration. Failures leave it untouched.
/// Zero identifies an I/O or scheduling problem. Other values are line numbers.
pub fn poll(live: &mut Config) -> Option<Result<(), u32>> {
    if DETACHED.load(Acquire) { return None; }
    if STATE.load(Acquire) == READY {
        STATE.compare_exchange(READY, TAKING, Acquire, Relaxed).ok()?;
        let result = unsafe {
            let mail = &mut *MAIL.0.get();
            if mail.result == Some(Ok(())) { *live = mail.candidate; }
            mail.result.take()
        };
        STATE.store(IDLE, Release);
        return result;
    }
    let now = unsafe { GetTickCount64() };
    if now < NEXT.load(Relaxed) { return None; }
    STATE.compare_exchange(IDLE, READING, Acquire, Relaxed).ok()?;
    NEXT.store(now.saturating_add(1000), Relaxed);
    unsafe {
        let mut module = null_mut();
        // GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS acquires a temporary
        // reference to this exact module, independent of its file name.
        if GetModuleHandleExW(4, work as *const () as *const u16, &mut module) != 0 {
            if TrySubmitThreadpoolCallback(work, module, null_mut()) != 0 { return None; }
            FreeLibrary(module);
        }
    }
    STATE.store(IDLE, Release);
    Some(Err(0))
}



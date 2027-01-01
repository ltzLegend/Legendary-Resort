// The game's own animated scenes from a plugin: somebody sits down on a bench, lifts, puts the bar back, all of it one of the game's files with its
// states and switches. The scripts of the game make one with a call, put their people and things into it, start it and turn its switches; so do we.
//
// How it is done was found by ViceHook (src/animscene.cpp, https://github.com/0x000NULL/vicehook, MIT licence, Copyright (c) 2026 Ethan
// Aldrich); this is the same in Rust, because the ViceHook that the resort runs with (0.23) does not have it yet. The licence text stands in
// THIRD-PARTY.md. In short: the call gives a script object. Nobody holds it, so it is pinned with the engine's own handle. Its methods are found by
// the numbers of their names in the class of the object; a method takes the object and its arguments as a row of 8-byte cells. Only from a script.
pub mod scene {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    #[link(name = "ViceHook", kind = "raw-dylib")] extern "C" { fn nativeInit(id: u64); fn nativePush64(cell: u64); fn nativeCall() -> *const u64; fn patternFind(p: *const i8, n: *mut i32) -> *mut u8; fn memRead(a: *const u8, out: *mut u8, n: usize) -> i32; fn getGameImage(size: *mut u64) -> *const u8; }
    const MAKE: u64 = 0x6E60C14FB1196778; const ENTER: u64 = 0xF9BD99BB3DCD64FD; const FROM_ID: u64 = 0x9537FF710F2109A1;
    const PIN: &str = "41 57 41 56 41 54 56 57 53 48 83 EC 38 48 89 D7 8B 05 ? ? ? ?\0"; const UNPIN: &str = "41 57 41 56 41 54 56 57 53 48 83 EC 28 83 39 00 48 89 CE\0";
    const METHODS: &str = "8B 3D ? ? ? ? 48 85 FF 74 ? 48 8B 0D ? ? ? ? 31 C0 89 FA 4C 8B 04 C1\0";
    /// The class of such an object, by its number: the engine looks for the first, then for the second.
    const CLASS: [u64; 2] = [0x4672013ED3CDCAC8, 0xC4C00828E4029999];
    #[derive(Clone, Copy)] enum M { Start, Started, Playing, Loaded, Origin, Bind, SetBool, GetBool, SetFloat, GetFloat, SetInt, GetInt, SetHash, GetHash, State, Handle }
    const NAMES: [u32; 16] = [0x903552FE, 0x152D01D0, 0xC5177966, 0xD1C980A8, 0x5EC0ED81, 0xD54B0BF6, 0x21CAE173, 0xB1F0B127, 0x2678B63B, 0x44293574, 0x2DED4D7A, 0x990AC877, 0x9F72484A, 0x0267B6DB, 0x10A7CDD7, 0x8CECD385];
    #[repr(C)] pub struct Call { pub cells: *mut u64, pub ret: *mut u64, pad: [u64; 6] }
    static FOUND: [AtomicU64; 16] = [const { AtomicU64::new(0) }; 16]; static FOR: AtomicU64 = AtomicU64::new(0);
    #[derive(Clone, Copy, PartialEq, Debug)] pub enum Val { Bool(bool), Int(i32), Hash(u32), Float(f32) }
    pub fn rd<T: Copy + Default>(a: u64) -> Option<T> { let mut v = T::default(); (a >= 0x10000 && a < 1 << 47 && unsafe { memRead(a as *const u8, &mut v as *mut T as *mut u8, core::mem::size_of::<T>()) } != 0).then_some(v) }
    unsafe fn find(p: &str) -> u64 { patternFind(p.as_ptr().cast(), core::ptr::null_mut()) as u64 }
    /// The game's own block of this thread: slot of the list at gs:[58h], the one whose script context lies in the game's image.
    pub unsafe fn block() -> Option<(u64, u64)> {
        static SLOT: AtomicU64 = AtomicU64::new(u64::MAX); let list: u64; core::arch::asm!("mov {}, gs:[0x58]", out(reg) list, options(nostack, preserves_flags));
        let mut size = 0u64; let from = getGameImage(&mut size) as u64; let inside = |p: u64| p >= from && p < from + size;
        let try_ = |k: u64| -> Option<(u64, u64)> { let b: u64 = rd(list + 8 * k)?; let c: u64 = rd(b + 0x1478)?; let v: u64 = rd(c)?; if !inside(v) { return None } let f: u64 = rd(v + 0x20)?; if !inside(f) { return None }
            let prog = core::mem::transmute::<u64, unsafe extern "C" fn(u64) -> u64>(f)(c); let n: u32 = rd(prog + 0x144)?; (n > 0 && rd::<u64>(prog + 0x148).is_some_and(|t| t != 0)).then_some((b, prog)) };
        let k = SLOT.load(Relaxed); if k != u64::MAX { if let Some(r) = try_(k) { return Some(r) } }
        for k in 0..128 { if let Some(r) = try_(k) { SLOT.store(k, Relaxed); return Some(r) } } None
    }
    /// The record of the class and its number in this program.
    unsafe fn class(prog: u64) -> Option<(u64, u32)> {
        let root: u64 = rd(prog + 0x270).unwrap_or(0);
        for want in CLASS { for p in [prog, root] { let (Some(tab), Some(n)) = (rd::<u64>(p + 0x148), rd::<u32>(p + 0x144)) else { continue };
            for i in 0..n.min(256) as u64 { let Some(e) = rd::<[u64; 3]>(tab + 24 * i) else { continue }; let (base, end) = (e[2] as u32, (e[2] >> 32) as u32); let Some(recs) = rd::<u64>(e[0] + 0x30).filter(|r| *r != 0 && end > base) else { continue };
                let mut b = vec![0u8; 136 * 1024]; let mut k = 0; while k < end - base { let c = (end - base - k).min(1024) as usize; if memRead((recs + k as u64 * 136) as *const u8, b.as_mut_ptr(), c * 136) == 0 { break }
                    for j in 0..c { if u64::from_le_bytes(b[j * 136 + 16..j * 136 + 24].try_into().unwrap()) == want { return Some((recs + (k as u64 + j as u64) * 136, base + k + j as u32)) } } k += c as u32; } } } } None
    }
    /// Every method of the object's class: the number of its name and where its code lies.
    pub unsafe fn list(obj: u64) -> Option<Vec<(u32, u64)>> {
        let rec: u64 = rd(obj).filter(|r| *r != 0)?; let vt: u64 = rd(rec + 0x58)?; let vn: u16 = rd(rec + 0x7E)?; let map: u64 = rd(rec + 0x60)?; let n: u16 = rd(rec + 0x80)?; if vt == 0 || map == 0 || n > 16 { return None }
        let at = find(METHODS); if at == 0 { return None } let g = (at + 18).wrapping_add_signed(rd::<i32>(at + 14)? as i64); let table: u64 = rd(g)?;
        let (_, prog) = block()?; let (trec, token) = class(prog)?; let (mt, mc): (u64, u32) = (rd(trec + 0x28)?, rd(trec + 0x30)?); if mt == 0 || mc > 4096 { return None }
        let map: Vec<u64> = (0..n as u64).filter_map(|i| rd(map + 8 * i)).collect(); let mut first = map.iter().find(|e| **e as u32 == token).map(|e| (*e >> 32) as u32);
        if first.is_none() { let top = (0..mc as u64).filter_map(|j| rd::<u16>(mt + 32 * j + 0x12)).max()? as u32 + 1; let fit: Vec<u32> = map.iter().filter(|e| **e as u32 & 0x8000_0000 == 0 && (**e >> 32) as u32 + top == vn as u32).map(|e| (*e >> 32) as u32).collect(); if fit.len() == 1 { first = Some(fit[0]); } }
        let first = first?; let mut out = vec![];
        for j in 0..mc as u64 { let hash: u32 = rd(mt + 32 * j)?; let flags: u16 = rd(mt + 32 * j + 0x10)?; let slot: u16 = rd(mt + 32 * j + 0x12)?; if flags & 0x410 != 0x410 || first + slot as u32 >= vn as u32 { continue }
            let e: u64 = rd(vt + 8 * (first + slot as u32) as u64)?; if e >> 32 != 0xFF { continue } if let Some(code) = rd::<u64>(table + 8 * (e & 0xFFFF)).and_then(|b| rd::<u64>(b + 0x20)) { out.push((hash, code)); } }
        Some(out)
    }
    unsafe fn methods(obj: u64) -> bool {
        let Some(rec) = rd::<u64>(obj).filter(|r| *r != 0) else { return false }; if FOR.load(Relaxed) == rec { return true }
        let Some(l) = list(obj) else { return false }; let got = NAMES.map(|q| l.iter().find(|x| x.0 == q).map_or(0, |x| x.1)); if got.contains(&0) { return false }
        for (a, b) in FOUND.iter().zip(got) { a.store(b, Relaxed); } FOR.store(rec, Relaxed); true
    }
    unsafe fn native(id: u64, a: &[u64]) -> [u64; 2] { nativeInit(id); for c in a { nativePush64(*c); } let r = nativeCall(); if r.is_null() { [0; 2] } else { [r.read_unaligned(), r.add(1).read_unaligned()] } }
    /// One such scene, held until it is dropped with "release".
    pub struct Scene { holder: [u64; 4], rec: u64, ask: Box<[u64; 8]> }
    impl Scene {
        /// A new one by the number of its name, at `at` (place in the world, heading), or where its file says.
        pub unsafe fn make(name: u32, at: Option<([f32; 3], f32)>) -> Option<Scene> {
            let s = Scene::hold(native(MAKE, &[name as u64, 0, 0, 0, 1])[0])?; let f = |x: f32| x.to_bits() as u64;
            if let Some((p, h)) = at { s.call(M::Origin, &[f(p[0]) | f(p[1]) << 32, f(p[2]), 0, f(h), 2])?; } Some(s)
        }
        /// One of the game's own by the 16-byte number that goes with TASK_ENTER_ANIM_SCENE.
        pub unsafe fn of(id: [u64; 2]) -> Option<Scene> { Scene::hold(native(FROM_ID, &id)[0]) }
        unsafe fn hold(obj: u64) -> Option<Scene> {
            let rec: u64 = rd(obj).filter(|r| *r != 0)?; let (pin, unpin) = (find(PIN), find(UNPIN)); if pin == 0 || unpin == 0 { return None }
            let mut s = Scene { holder: [0; 4], rec, ask: Box::new([0; 8]) }; core::mem::transmute::<u64, unsafe extern "C" fn(*mut u64, u64)>(pin)(s.holder.as_mut_ptr(), obj);
            if s.holder[0] as u32 == 0 { return None } if !methods(obj) { s.release(); return None } Some(s)
        }
        pub unsafe fn release(mut self) { let u = find(UNPIN); if u != 0 && self.holder[0] as u32 != 0 { core::mem::transmute::<u64, unsafe extern "C" fn(*mut u64)>(u)(self.holder.as_mut_ptr()); } self.holder = [0; 4]; }
        /// Where the object is now (the engine moves them), or None when it is gone.
        pub unsafe fn object(&self) -> Option<u64> {
            let (b, _) = block()?; let c: u64 = rd(b + 0x1470)?; let slots: u64 = rd(c + 0x1610)?; let step: u32 = rd(c + 0x161C)?; let v: u64 = rd(slots + ((self.holder[0] as u32 >> 4) & 0xFF_FFFF) as u64 * step as u64)?;
            let o = v & 0x00FF_FFFF_FFFF_FFFF; (o != 0 && rd::<u64>(o) == Some(self.rec)).then_some(o)
        }
        unsafe fn call(&self, m: M, a: &[u64]) -> Option<[u64; 4]> {
            let o = self.object()?; if !methods(o) { return None } let mut cells = [0u64; 12]; cells[0] = o; cells[1..=a.len()].copy_from_slice(a); let mut r = [0u64; 4];
            let mut c = Call { cells: cells.as_mut_ptr(), ret: r.as_mut_ptr(), pad: [0; 6] }; core::mem::transmute::<u64, unsafe extern "C" fn(*mut Call)>(FOUND[m as usize].load(Relaxed))(&mut c); Some(r)
        }
        /// Somebody or something takes a part in it, by the number of the part's name.
        pub unsafe fn bind(&self, part: u32, who: [u64; 2]) -> bool { self.call(M::Bind, &[part as u64, who[0], who[1], 0]).is_some_and(|r| r[0] as u8 == 0) }
        pub unsafe fn start(&self) -> bool { self.call(M::Start, &[]).is_some() }
        /// He walks to it and takes his part.
        pub unsafe fn enter(&mut self, ped: [u64; 2], part: u32) -> bool {
            let Some(h) = self.call(M::Handle, &[]) else { return false }; let none = (-1.0f32).to_bits() as u64;
            *self.ask = [0, h[0], h[1], part as u64 | none << 32, 9, 20000 | none << 32, none | none << 32, 0]; let p = self.ask.as_ptr() as u64; native(ENTER, &[ped[0], ped[1], p])[0] != 0
        }
        /// Loaded, begun, playing; and the number of the state it is in.
        pub unsafe fn state(&self) -> Option<([bool; 3], u32)> { let q = |m: M| self.call(m, &[0]).map(|r| r[0] as u8 != 0); Some(([q(M::Loaded)?, q(M::Started)?, q(M::Playing)?], self.call(M::State, &[])?[0] as u32)) }
        pub unsafe fn set(&self, name: u32, v: Val) -> bool { let n = name as u64; match v { Val::Bool(b) => self.call(M::SetBool, &[n, b as u64, 0]), Val::Int(i) => self.call(M::SetInt, &[n, i as u32 as u64, 0]), Val::Hash(h) => self.call(M::SetHash, &[n, h as u64, 0]), Val::Float(x) => self.call(M::SetFloat, &[n, x.to_bits() as u64, 0, 0]) }.is_some() }
        pub unsafe fn get(&self, name: u32, like: Val) -> Option<Val> { let n = [name as u64]; Some(match like { Val::Bool(_) => Val::Bool(self.call(M::GetBool, &n)?[0] as u8 != 0), Val::Int(_) => Val::Int(self.call(M::GetInt, &n)?[0] as i32), Val::Hash(_) => Val::Hash(self.call(M::GetHash, &n)?[0] as u32), Val::Float(_) => Val::Float(f32::from_bits(self.call(M::GetFloat, &n)?[0] as u32)) }) }
    }
}

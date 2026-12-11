#![no_std]
#![crate_type = "lib"]
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut a = [0u32; 200]; let mut x = 12345u32;
    for v in a.iter_mut() { x ^= x << 13; x ^= x >> 17; x ^= x << 5; *v = x % 1000; }
    a.sort_unstable();
    let mut b = [(0u16, 0u8); 50]; for (i, v) in b.iter_mut().enumerate() { *v = (((i * 37) % 11) as u16, i as u8); }
    b.sort_unstable_by_key(|p| p.0);
    let pos = a.binary_search(&500).unwrap_or_else(|e| e) as u64;
    a.iter().enumerate().fold(0u64, |s, (i, &v)| s.wrapping_mul(13).wrapping_add(v as u64 * i as u64)) ^ pos ^ b.iter().fold(0, |s, p| s * 3 + p.1 as u64)
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

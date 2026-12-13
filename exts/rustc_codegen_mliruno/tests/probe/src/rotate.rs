#![no_std]
#![crate_type = "lib"]
use core::hint::black_box as bb;
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut h: u64 = 0;
    for i in 0..64u32 {
        let a = bb(0x1234_5678_9abc_def0u64.wrapping_mul(i as u64 + 1));
        let b = bb(0x0f1e_2d3c_4b5a_6978u64 ^ (i as u64) << 7);
        let n = bb(i);
        let x = (a as u8).rotate_left(n) as u64 ^ (a as u16).rotate_right(n) as u64
            ^ (a as u32).rotate_left(n) as u64 ^ a.rotate_right(n) ^ a.rotate_left(13) ^ (a as u32).rotate_right(7) as u64
            ^ (a as i8).rotate_left(3) as u64 ^ (a as i32).rotate_left(n) as u64
            ^ a.funnel_shl(b, n % 64) ^ a.funnel_shr(b, n % 64) ^ (a as u32).funnel_shl(b as u32, n % 32) as u64
            ^ (a as u16).funnel_shr(b as u16, 5) as u64 ^ a.funnel_shl(b, 17) ^ (a as u128).rotate_left(n) as u64;
        h = h.rotate_left(5) ^ x;
    }
    h
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

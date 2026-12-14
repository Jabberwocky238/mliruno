#![no_std]
#![crate_type = "lib"]
use core::hint::black_box as bb;
// i128 与标量混合的块参数（分支合流后各自取用）：各半的次序要和前驱传参一致
#[inline(never)] fn pick(c: bool, a: u128, b: u64, d: u128) -> (u128, u64, u128) {
    let (x, y, z) = if c { (a, b, d) } else { (d.rotate_left(7), b ^ 0x55, a ^ 0x1234) };
    (x, y.wrapping_add(1), z)
}
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut h = 0u64;
    let mut a: u128 = bb(0x0123_4567_89ab_cdef_fedc_ba98_7654_3210);
    let mut d: u128 = bb(0x1111_2222_3333_4444_5555_6666_7777_8888);
    let mut b = bb(9u64);
    for i in 0..40u32 {
        let (x, y, z) = pick(bb(i % 3 == 0), a, b, d);
        a = z.wrapping_mul(3) ^ x; d = x.wrapping_add(z); b = y;
        h = h.rotate_left(3) ^ (x as u64) ^ ((x >> 64) as u64) ^ y ^ (z >> 64) as u64;
    }
    h
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

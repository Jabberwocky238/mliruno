#![no_std]
#![crate_type = "lib"]
#[inline(never)] fn m(a: u128, b: u128) -> u128 { a.wrapping_mul(b) }
#[inline(never)] fn d(a: u128, b: u128) -> (u128, u128) { (a / b, a % b) }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let a: u128 = 0x1234_5678_9abc_def0_1122_3344_5566_7788; let b: u128 = 0xfedc_ba98_7654_3210;
    let x = m(a, b); let (q, r) = d(a, b | 1);
    let i: i128 = -(a as i128) >> 17;
    let c = a.checked_mul(b).is_none() as u64;
    (x as u64) ^ ((x >> 64) as u64) ^ (q as u64).rotate_left(5) ^ (r as u64) ^ (i as u64) ^ c ^ (a.leading_zeros() as u64) << 50
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

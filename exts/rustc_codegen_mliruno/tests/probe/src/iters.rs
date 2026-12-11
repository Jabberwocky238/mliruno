#![no_std]
#![crate_type = "lib"]
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let a = (1..=100u64).filter(|x| x % 3 != 0).map(|x| x * x).take_while(|&x| x < 5000).sum::<u64>();
    let b = (0..50u32).zip((0..50u32).rev()).enumerate().map(|(i, (x, y))| (i as u64) * (x ^ y) as u64).max().unwrap_or(0);
    let c = (0..30u64).rev().skip(3).step_by(4).chain(100..103).fold(0, |acc, x| acc * 7 + x) ;
    let d = (1..20u64).flat_map(|x| 0..x).filter(|x| x & 1 == 1).count() as u64;
    let e = (1..10u64).any(|x| x * x == 49) as u64 + (1..10u64).all(|x| x < 9) as u64 * 10;
    a ^ b ^ c.wrapping_mul(3) ^ (d << 20) ^ (e << 40)
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

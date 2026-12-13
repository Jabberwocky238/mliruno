#![no_std]
#![crate_type = "lib"]
// i128 / u128 上的 match（llvm.switch 的 i128）
#[inline(never)] fn cls(x: u128) -> u64 {
    match x { 0 => 1, 1 => 10, 7 => 100, 0xffff_ffff => 1000, 0x1_0000_0000 => 10000, _ => 7 }
}
#[inline(never)] fn scls(x: i128) -> u64 {
    match x { -1 => 3, 0 => 5, 42 => 9, -4096 => 11, i128::MIN => 13, _ => 17 }
}
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let xs = [0u128, 1, 7, 0xffff_ffff, 0x1_0000_0000, 1 << 64, (1 << 64) | 7, u128::MAX];
    let ys = [-1i128, 0, 42, -4096, i128::MIN, i128::MAX, -(1 << 70), 4096];
    let mut acc = 0u64;
    for (&x, &y) in xs.iter().zip(&ys) { acc = acc.wrapping_mul(131).wrapping_add(cls(x)).wrapping_mul(7).wrapping_add(scls(y)); }
    acc
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

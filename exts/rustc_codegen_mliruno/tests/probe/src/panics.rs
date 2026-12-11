#![no_std]
#![crate_type = "lib"]
// O0 / -O 都要走到 panic（下标越界：panic_bounds_check 带下标、长度、调用位置），驱动打印 PANIC
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let v = [1u64, 2, 3];
    let i = core::hint::black_box(5usize);
    v[i]
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

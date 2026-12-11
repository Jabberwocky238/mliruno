#![no_std]
#![crate_type = "lib"]
#[inline(never)] fn apply<F: Fn(u64) -> u64>(f: F, n: u64) -> u64 { let mut x = 1; for _ in 0..n { x = f(x); } x }
#[inline(never)] fn apply_mut(mut f: impl FnMut() -> u64) -> u64 { f() + f() + f() }
fn dbl(x: u64) -> u64 { x * 2 }
#[inline(never)] fn via_ptr(f: fn(u64) -> u64, x: u64) -> u64 { f(f(x)) }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let k = 3; let add = |x| x * k + 1;
    let mut cnt = 10; let s1 = apply_mut(|| { cnt += 5; cnt });
    let fs: [fn(u64) -> u64; 2] = [dbl, |x| x + 100];
    apply(add, 10) + s1 + via_ptr(dbl, 7) + fs[1](fs[0](4)) + cnt
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

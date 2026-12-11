#![no_std]
#![crate_type = "lib"]
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut s = 0u64; let mut i = 0u64;
    while i < 1000 { if i % 3 == 0 { s += i * i; } else if i % 5 == 0 { s ^= i; } else { s = s.wrapping_add(7); } i += 1; }
    for a in 0..20u64 { for b in (a..40).step_by(3) { if b == 33 { break; } if b % 7 == 0 { continue; } s = s.wrapping_mul(31).wrapping_add(a * b); } }
    let mut n = 27u64; let mut steps = 0; loop { if n == 1 { break; } n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 }; steps += 1; }
    s + steps
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

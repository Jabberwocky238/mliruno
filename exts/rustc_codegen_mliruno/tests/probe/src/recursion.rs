#![no_std]
#![crate_type = "lib"]
#[inline(never)] fn fib(n: u32) -> u64 { if n < 2 { n as u64 } else { fib(n - 1) + fib(n - 2) } }
#[inline(never)] fn ack(m: u64, n: u64) -> u64 { if m == 0 { n + 1 } else if n == 0 { ack(m - 1, 1) } else { ack(m - 1, ack(m, n - 1)) } }
#[inline(never)] fn hanoi(n: u32, a: u8, b: u8, c: u8, out: &mut u64) { if n == 0 { return; } hanoi(n - 1, a, c, b, out); *out = out.wrapping_mul(7).wrapping_add((a * 3 + c) as u64); hanoi(n - 1, b, a, c, out); }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 { let mut h = 0; hanoi(12, 0, 1, 2, &mut h); fib(24) + ack(2, 30) * 1000 + h }
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

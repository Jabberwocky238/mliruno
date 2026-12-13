#![no_std]
#![crate_type = "lib"]
// volatile 读写（标量、bool、聚合）与 align_offset（内部是 exact_div）
use core::ptr::{read_volatile, write_volatile};
#[derive(Clone, Copy)] struct P { a: u32, b: u16, c: u8 }
#[inline(never)] fn vol(x: f64, n: u8) -> u64 {
    let mut slot = 0f64; let mut flag = false; let mut p = P { a: 1, b: 2, c: 3 }; let mut k = 0u8;
    unsafe {
        write_volatile(&mut slot, x * 3.0);
        write_volatile(&mut flag, n > 3);
        write_volatile(&mut p, P { a: n as u32 * 1000, b: 77, c: n });
        write_volatile(&mut k, n.wrapping_mul(9));
        let s = read_volatile(&slot); let f = read_volatile(&flag); let q = read_volatile(&p); let kk = read_volatile(&k);
        s.to_bits() ^ (f as u64) << 63 ^ (q.a as u64) << 20 ^ (q.b as u64) << 8 ^ q.c as u64 ^ (kk as u64) << 40
    }
}
#[inline(never)] fn align(buf: &[u8]) -> u64 {
    let mut acc = 0u64;
    for i in 0..9 {
        let p = buf[i..].as_ptr();
        acc = acc.wrapping_mul(31).wrapping_add(p.align_offset(8) as u64).wrapping_add((p as *const u32).align_offset(4) as u64).wrapping_mul(7);
    }
    let (pre, mid, post) = unsafe { buf.align_to::<u64>() };
    acc ^ (pre.len() as u64) << 32 ^ (mid.len() as u64) << 40 ^ (post.len() as u64) << 48
}
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let buf = [7u8; 100];
    vol(1.25, 5) ^ vol(-2.0, 2).rotate_left(17) ^ align(&buf[3..])
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

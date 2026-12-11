#![no_std]
#![crate_type = "lib"]
#[inline(never)] fn rev(xs: &mut [u32]) { let n = xs.len(); for i in 0..n / 2 { xs.swap(i, n - 1 - i); } }
#[inline(never)] fn mx(xs: &[u32]) -> u32 { *xs.iter().max().unwrap() }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut a = [0u32; 64];
    for i in 0..64 { a[i] = (i as u32).wrapping_mul(2654435761u32) >> 7; }
    rev(&mut a[3..50]);
    let (l, r) = a.split_at(20);
    let mut s = l.iter().map(|&x| x as u64).sum::<u64>() ^ r.iter().fold(0u64, |acc, &x| acc.wrapping_mul(3).wrapping_add(x as u64));
    s += mx(&a) as u64;
    let m = [[1u8; 8]; 4]; s += m.iter().flatten().map(|&x| x as u64).sum::<u64>();
    for w in a.windows(3).take(5) { s += (w[0] ^ w[2]) as u64; }
    for c in a.chunks(10) { s += c.len() as u64; }
    s
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

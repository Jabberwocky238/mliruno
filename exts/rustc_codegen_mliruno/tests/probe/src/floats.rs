#![no_std]
#![crate_type = "lib"]
#[inline(never)] fn poly(x: f64) -> f64 { ((3.5 * x - 2.0) * x + 0.25) * x - 1.0 }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut s = 0.0f64; let mut t = 0.0f32;
    for i in 0..100 { let x = i as f64 * 0.37 - 10.0; s += poly(x); t += (x as f32).abs() * 1.5 - (i as f32) / 3.0; }
    let mn = f64::min(s, -1e9); let mx = 3.0f64.max(f64::NAN);
    let r = (s.to_bits() ^ (t.to_bits() as u64)) ^ ((mn as i64) as u64) ^ ((mx * 1000.0) as u64);
    let c = (-7.9f64) as u8 as u64 + (1e20f64) as u32 as u64 + (f64::NAN as i32) as u64 + (2.5f32 as i16) as u64;
    r ^ c ^ ((s < t as f64) as u64) << 33 ^ ((-0.0f64).to_bits() >> 60)
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

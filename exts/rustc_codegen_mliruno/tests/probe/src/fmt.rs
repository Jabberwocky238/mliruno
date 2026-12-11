#![no_std]
#![crate_type = "lib"]
use core::fmt::Write;
struct Buf { b: [u8; 256], n: usize }
impl Write for Buf { fn write_str(&mut self, s: &str) -> core::fmt::Result { for &c in s.as_bytes() { self.b[self.n] = c; self.n += 1; } Ok(()) } }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut w = Buf { b: [0; 256], n: 0 };
    let _ = write!(w, "x={} y={:08x} z={:?} s={:>6}|", 12345, 0xbeefu32, Some(-3i8), "ab");
    w.b[..w.n].iter().fold(0u64, |h, &c| (h ^ c as u64).wrapping_mul(0x100000001b3)) ^ w.n as u64
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

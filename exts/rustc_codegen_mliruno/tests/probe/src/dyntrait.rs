#![no_std]
#![crate_type = "lib"]
trait Animal { fn legs(&self) -> u32; fn noise(&self) -> u64 { self.legs() as u64 * 11 } }
struct Dog(u32); struct Bird; struct Snake { len: u64 }
impl Animal for Dog { fn legs(&self) -> u32 { 4 } fn noise(&self) -> u64 { 100 + self.0 as u64 } }
impl Animal for Bird { fn legs(&self) -> u32 { 2 } }
impl Animal for Snake { fn legs(&self) -> u32 { 0 } fn noise(&self) -> u64 { self.len * 3 } }
#[inline(never)] fn total(zoo: &[&dyn Animal]) -> u64 { zoo.iter().map(|a| a.legs() as u64 * 1000 + a.noise()).sum() }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let d = Dog(7); let b = Bird; let s = Snake { len: 42 };
    total(&[&d, &b, &s, &d])
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

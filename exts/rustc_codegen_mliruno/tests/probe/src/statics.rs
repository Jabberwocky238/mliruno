#![no_std]
#![crate_type = "lib"]
use core::sync::atomic::{AtomicU64, Ordering};
static TABLE: [u16; 8] = [1, 1, 2, 3, 5, 8, 13, 21];
static mut COUNTER: u64 = 5;
static ATOM: AtomicU64 = AtomicU64::new(10);
static NAMES: [&str; 3] = ["alpha", "be", "gamma!"];
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut s = 0;
    for i in 0..8 { s += TABLE[i] as u64 * i as u64; unsafe { COUNTER += i as u64; } ATOM.fetch_add(i as u64, Ordering::SeqCst); }
    let _ = ATOM.compare_exchange(38, 1000, Ordering::AcqRel, Ordering::Relaxed);
    s + unsafe { COUNTER } * 100 + ATOM.load(Ordering::Relaxed) + NAMES.iter().map(|n| n.len() as u64).product::<u64>()
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

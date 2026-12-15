#![no_std]
#![crate_type = "lib"]
// `#[used] #[link_section = ".init_array"]` 的构造函数（inventory / ctor 的做法）：启动时由 C 运行时调用，各往计数器上加
// 一个数（顺序无关）。静态被丢掉时构造函数不跑，结果是 0（rust-analyzer 的 salsa 靠 inventory 登记，LLVM 版 .init_array
// 170 项、我们 2 项）
use core::sync::atomic::{AtomicU64, Ordering};
static COUNT: AtomicU64 = AtomicU64::new(0);
extern "C" fn ctor_a() { COUNT.fetch_add(1, Ordering::Relaxed); }
extern "C" fn ctor_b() { COUNT.fetch_add(20, Ordering::Relaxed); }
extern "C" fn ctor_c() { COUNT.fetch_add(300, Ordering::Relaxed); }
#[used] #[unsafe(link_section = ".init_array")] static CTOR_A: extern "C" fn() = ctor_a;
#[used] #[unsafe(link_section = ".init_array")] static CTOR_B: extern "C" fn() = ctor_b;
// 数组形式：一项里放两个函数指针
#[used] #[unsafe(link_section = ".init_array")] static CTORS: [extern "C" fn(); 2] = [ctor_c, ctor_c];
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    COUNT.load(Ordering::Relaxed)
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

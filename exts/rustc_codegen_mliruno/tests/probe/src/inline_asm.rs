#![no_std]
#![crate_type = "lib"]
// 内联汇编（只有 aarch64 有内容）：vreg 的 inout、修饰符 d / s / w、reg 的多个结果、const 操作数、显式寄存器
#[cfg(target_arch = "aarch64")]
mod a {
    use core::arch::asm;
    #[inline(never)] pub fn fma(mut x: f64, y: f64, z: f64) -> f64 {
        unsafe { asm!("fmadd {x:d}, {x:d}, {y:d}, {z:d}", x = inout(vreg) x, y = in(vreg) y, z = in(vreg) z, options(nomem, nostack, pure)) }
        x
    }
    #[inline(never)] pub fn rintf(mut x: f32) -> f32 {
        unsafe { asm!("frintn {x:s}, {x:s}", x = inout(vreg) x, options(nomem, nostack, pure)) }
        x
    }
    #[inline(never)] pub fn add3(a: u64, b: u64) -> (u64, u32) {
        let (s, t): (u64, u32);
        unsafe { asm!("add {s}, {a}, {b}", "add {t:w}, {a:w}, #{k}", s = out(reg) s, t = out(reg) t, a = in(reg) a, b = in(reg) b, k = const 7, options(nomem, nostack, pure)) }
        (s, t)
    }
    #[inline(never)] pub fn fixed(a: u64) -> u64 {
        let r: u64;
        unsafe { asm!("lsl x0, x1, #3", out("x0") r, in("x1") a, options(nomem, nostack, pure)) }
        r
    }
}
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    #[cfg(target_arch = "aarch64")]
    {
        let f = a::fma(1.5, 2.25, -0.125).to_bits();
        let g = a::rintf(2.5).to_bits() as u64 ^ (a::rintf(-3.5).to_bits() as u64) << 32;
        let (s, t) = a::add3(0x1234_5678_9abc, 0xffff_ffff_0000_0001);
        f ^ g.rotate_left(7) ^ s ^ (t as u64) << 13 ^ a::fixed(0x0123_4567)
    }
    #[cfg(not(target_arch = "aarch64"))]
    { 0 }
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

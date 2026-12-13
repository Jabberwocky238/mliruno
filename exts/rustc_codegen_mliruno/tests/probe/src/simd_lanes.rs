#![no_std]
#![crate_type = "lib"]
// NEON 的取 / 插元素、窄化右移（simd_cast）、整数与浮点向量互转
#[cfg(target_arch = "aarch64")]
mod a {
    use core::arch::aarch64::*;
    #[inline(never)] pub fn lanes(x: u64, y: u64) -> u64 {
        unsafe {
            let v = vcombine_u64(vcreate_u64(x), vcreate_u64(y));
            let w = vsetq_lane_u64::<0>(x ^ 0x55, v);
            vgetq_lane_u64::<0>(w).wrapping_add(vgetq_lane_u64::<1>(w).rotate_left(3)) ^ vget_lane_u64::<0>(vcreate_u64(y))
        }
    }
    #[inline(never)] pub fn narrow(x: u64, y: u64) -> u64 {
        unsafe {
            let v = vreinterpretq_u16_u64(vcombine_u64(vcreate_u64(x), vcreate_u64(y)));
            let n = vshrn_n_u16::<4>(v);
            vget_lane_u64::<0>(vreinterpret_u64_u8(n))
        }
    }
    #[inline(never)] pub fn conv(a: i32, b: i32) -> u64 {
        unsafe {
            let v = vsetq_lane_s32::<1>(b, vdupq_n_s32(a));
            let f = vcvtq_f32_s32(v);
            let g = vmulq_f32(f, vdupq_n_f32(0.5));
            let back = vcvtq_s32_f32(g);
            (vgetq_lane_s32::<0>(back) as u32 as u64) | (vgetq_lane_s32::<1>(back) as u32 as u64) << 32 ^ vgetq_lane_f32::<2>(g).to_bits() as u64
        }
    }
}
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    #[cfg(target_arch = "aarch64")]
    { a::lanes(0x0102_0304_0506_0708, 0x1112_1314_1516_1718) ^ a::narrow(0xf0e1_d2c3_b4a5_9687, 0x7869_5a4b_3c2d_1e0f).rotate_left(11) ^ a::conv(-7, 1001).rotate_left(29) }
    #[cfg(not(target_arch = "aarch64"))]
    { 0 }
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

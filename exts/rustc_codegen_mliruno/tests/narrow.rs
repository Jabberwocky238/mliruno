// 窄整数过调用边界：LLVM 编的另一方把 `extern "C"` 的窄实参、窄返回值当成已扩展到 32 位的来用，所以产生它的一方必须扩展。
// 本文件由被测后端编，`narrow_peer.rs` 由普通 rustc（LLVM）编，`narrow_driver.c` 由 C 编译器编，三方互相调用；
// 传的都是 `u64` 截出来的，高位是垃圾
#![no_std]
#![crate_type = "lib"]
#![allow(clippy::too_many_arguments)]

unsafe extern "C" {
    fn peer_bool(x: bool) -> i64;
    fn peer_ret_bool(x: u64) -> bool;
    fn peer_stack_bool(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: bool, y: bool) -> i64;
    fn peer_u8(x: u8) -> i64;
    fn peer_ret_u8(x: u64) -> u8;
    fn peer_stack_u8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u8, y: u8) -> i64;
    fn peer_i8(x: i8) -> i64;
    fn peer_ret_i8(x: u64) -> i8;
    fn peer_stack_i8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i8, y: i8) -> i64;
    fn peer_u16(x: u16) -> i64;
    fn peer_ret_u16(x: u64) -> u16;
    fn peer_stack_u16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u16, y: u16) -> i64;
    fn peer_i16(x: i16) -> i64;
    fn peer_ret_i16(x: u64) -> i16;
    fn peer_stack_i16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i16, y: i16) -> i64;
    fn peer_u32(x: u32) -> i64;
    fn peer_ret_u32(x: u64) -> u32;
    fn peer_stack_u32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u32, y: u32) -> i64;
    fn peer_i32(x: i32) -> i64;
    fn peer_ret_i32(x: u64) -> i32;
    fn peer_stack_i32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i32, y: i32) -> i64;
    fn c_bool(x: bool) -> i64;
    fn c_ret_bool(x: u64) -> bool;
    fn c_u8(x: u8) -> i64;
    fn c_ret_u8(x: u64) -> u8;
    fn c_stack_u8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u8, y: u8) -> i64;
    fn c_i8(x: i8) -> i64;
    fn c_ret_i8(x: u64) -> i8;
    fn c_stack_i8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i8, y: i8) -> i64;
    fn c_u16(x: u16) -> i64;
    fn c_ret_u16(x: u64) -> u16;
    fn c_stack_u16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u16, y: u16) -> i64;
    fn c_i16(x: i16) -> i64;
    fn c_ret_i16(x: u64) -> i16;
    fn c_stack_i16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i16, y: i16) -> i64;
    fn c_u32(x: u32) -> i64;
    fn c_ret_u32(x: u64) -> u32;
    fn c_stack_u32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u32, y: u32) -> i64;
    fn c_i32(x: i32) -> i64;
    fn c_ret_i32(x: u64) -> i32;
    fn c_stack_i32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i32, y: i32) -> i64;
    fn c_variadic(n: u8, ...) -> i64;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}

/// 挡住对函数指针来源的推断：真的经指针调
#[inline(never)]
fn indirect<T>(f: T) -> T {
    f
}

/// 依次用 `x` 的低位调各函数，结果写进 `out`，返回写了几个
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_calls(x: u64, out: *mut i64) -> usize {
    let mut n = 0;
    let mut put = |v: i64| {
        unsafe { out.add(n).write(v) };
        n += 1;
    };
    unsafe {
        put(peer_bool(x & 1 != 0));
        put(indirect(peer_bool as unsafe extern "C" fn(bool) -> i64)((x >> 8) & 1 != 0));
        put(peer_stack_bool(1, 2, 3, 4, 5, 6, 7, 8, x & 1 != 0, (x >> 16) & 1 != 0));
        put(peer_ret_bool(x) as i64);
        put((peer_ret_bool(x >> 8) == ((x >> 8) & 1 != 0)) as i64);
        put(peer_u8(x as u8));
        put(indirect(peer_u8 as unsafe extern "C" fn(u8) -> i64)((x >> 8) as u8));
        put(peer_stack_u8(1, 2, 3, 4, 5, 6, 7, 8, x as u8, (x >> 16) as u8));
        put(peer_ret_u8(x) as i64);
        put((peer_ret_u8(x >> 8) == (x >> 8) as u8) as i64);
        put(peer_i8(x as i8));
        put(indirect(peer_i8 as unsafe extern "C" fn(i8) -> i64)((x >> 8) as i8));
        put(peer_stack_i8(1, 2, 3, 4, 5, 6, 7, 8, x as i8, (x >> 16) as i8));
        put(peer_ret_i8(x) as i64);
        put((peer_ret_i8(x >> 8) == (x >> 8) as i8) as i64);
        put(peer_u16(x as u16));
        put(indirect(peer_u16 as unsafe extern "C" fn(u16) -> i64)((x >> 8) as u16));
        put(peer_stack_u16(1, 2, 3, 4, 5, 6, 7, 8, x as u16, (x >> 16) as u16));
        put(peer_ret_u16(x) as i64);
        put((peer_ret_u16(x >> 8) == (x >> 8) as u16) as i64);
        put(peer_i16(x as i16));
        put(indirect(peer_i16 as unsafe extern "C" fn(i16) -> i64)((x >> 8) as i16));
        put(peer_stack_i16(1, 2, 3, 4, 5, 6, 7, 8, x as i16, (x >> 16) as i16));
        put(peer_ret_i16(x) as i64);
        put((peer_ret_i16(x >> 8) == (x >> 8) as i16) as i64);
        put(peer_u32(x as u32));
        put(indirect(peer_u32 as unsafe extern "C" fn(u32) -> i64)((x >> 8) as u32));
        put(peer_stack_u32(1, 2, 3, 4, 5, 6, 7, 8, x as u32, (x >> 16) as u32));
        put(peer_ret_u32(x) as i64);
        put((peer_ret_u32(x >> 8) == (x >> 8) as u32) as i64);
        put(peer_i32(x as i32));
        put(indirect(peer_i32 as unsafe extern "C" fn(i32) -> i64)((x >> 8) as i32));
        put(peer_stack_i32(1, 2, 3, 4, 5, 6, 7, 8, x as i32, (x >> 16) as i32));
        put(peer_ret_i32(x) as i64);
        put((peer_ret_i32(x >> 8) == (x >> 8) as i32) as i64);
        put(c_bool(x & 1 != 0));
        put(indirect(c_bool as unsafe extern "C" fn(bool) -> i64)((x >> 8) & 1 != 0));
        // 栈上的 bool 不拿 C 的来比：riscv64 上 rustc（LLVM）存的高位是垃圾，gcc 按 psABI 当它是 0 / 1，对照自己就不对
        put(c_ret_bool(x) as i64);
        put((c_ret_bool(x >> 8) == ((x >> 8) & 1 != 0)) as i64);
        put(c_u8(x as u8));
        put(indirect(c_u8 as unsafe extern "C" fn(u8) -> i64)((x >> 8) as u8));
        put(c_stack_u8(1, 2, 3, 4, 5, 6, 7, 8, x as u8, (x >> 16) as u8));
        put(c_ret_u8(x) as i64);
        put((c_ret_u8(x >> 8) == (x >> 8) as u8) as i64);
        put(c_i8(x as i8));
        put(indirect(c_i8 as unsafe extern "C" fn(i8) -> i64)((x >> 8) as i8));
        put(c_stack_i8(1, 2, 3, 4, 5, 6, 7, 8, x as i8, (x >> 16) as i8));
        put(c_ret_i8(x) as i64);
        put((c_ret_i8(x >> 8) == (x >> 8) as i8) as i64);
        put(c_u16(x as u16));
        put(indirect(c_u16 as unsafe extern "C" fn(u16) -> i64)((x >> 8) as u16));
        put(c_stack_u16(1, 2, 3, 4, 5, 6, 7, 8, x as u16, (x >> 16) as u16));
        put(c_ret_u16(x) as i64);
        put((c_ret_u16(x >> 8) == (x >> 8) as u16) as i64);
        put(c_i16(x as i16));
        put(indirect(c_i16 as unsafe extern "C" fn(i16) -> i64)((x >> 8) as i16));
        put(c_stack_i16(1, 2, 3, 4, 5, 6, 7, 8, x as i16, (x >> 16) as i16));
        put(c_ret_i16(x) as i64);
        put((c_ret_i16(x >> 8) == (x >> 8) as i16) as i64);
        put(c_u32(x as u32));
        put(indirect(c_u32 as unsafe extern "C" fn(u32) -> i64)((x >> 8) as u32));
        put(c_stack_u32(1, 2, 3, 4, 5, 6, 7, 8, x as u32, (x >> 16) as u32));
        put(c_ret_u32(x) as i64);
        put((c_ret_u32(x >> 8) == (x >> 8) as u32) as i64);
        put(c_i32(x as i32));
        put(indirect(c_i32 as unsafe extern "C" fn(i32) -> i64)((x >> 8) as i32));
        put(c_stack_i32(1, 2, 3, 4, 5, 6, 7, 8, x as i32, (x >> 16) as i32));
        put(c_ret_i32(x) as i64);
        put((c_ret_i32(x >> 8) == (x >> 8) as i32) as i64);
    }
    n
}

/// 变参：固定的窄实参照样扩展，变参按各自的宽度取
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_variadic(x: u64) -> i64 {
    unsafe { c_variadic(x as u8, x as i32, x, 2.5f64, (x >> 32) as i32) }
}

#[unsafe(no_mangle)]
pub extern "C" fn test_bool(x: bool) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_ret_bool(x: u64) -> bool {
    x & 1 != 0
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn test_stack_bool(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: bool, y: bool) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_u8(x: u8) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_ret_u8(x: u64) -> u8 {
    x as u8
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn test_stack_u8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u8, y: u8) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_i8(x: i8) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_ret_i8(x: u64) -> i8 {
    x as i8
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn test_stack_i8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i8, y: i8) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_u16(x: u16) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_ret_u16(x: u64) -> u16 {
    x as u16
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn test_stack_u16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u16, y: u16) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_i16(x: i16) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_ret_i16(x: u64) -> i16 {
    x as i16
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn test_stack_i16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i16, y: i16) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_u32(x: u32) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_ret_u32(x: u64) -> u32 {
    x as u32
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn test_stack_u32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u32, y: u32) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_i32(x: i32) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn test_ret_i32(x: u64) -> i32 {
    x as i32
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn test_stack_i32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i32, y: i32) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

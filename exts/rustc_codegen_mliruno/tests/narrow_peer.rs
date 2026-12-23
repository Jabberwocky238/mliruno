// `narrow.rs` 的另一方：总由普通 rustc（LLVM）编
#![no_std]
#![crate_type = "lib"]
#![allow(clippy::too_many_arguments)]

unsafe extern "C" {
    fn test_bool(x: bool) -> i64;
    fn test_ret_bool(x: u64) -> bool;
    fn test_stack_bool(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: bool, y: bool) -> i64;
    fn test_u8(x: u8) -> i64;
    fn test_ret_u8(x: u64) -> u8;
    fn test_stack_u8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u8, y: u8) -> i64;
    fn test_i8(x: i8) -> i64;
    fn test_ret_i8(x: u64) -> i8;
    fn test_stack_i8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i8, y: i8) -> i64;
    fn test_u16(x: u16) -> i64;
    fn test_ret_u16(x: u64) -> u16;
    fn test_stack_u16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u16, y: u16) -> i64;
    fn test_i16(x: i16) -> i64;
    fn test_ret_i16(x: u64) -> i16;
    fn test_stack_i16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i16, y: i16) -> i64;
    fn test_u32(x: u32) -> i64;
    fn test_ret_u32(x: u64) -> u32;
    fn test_stack_u32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u32, y: u32) -> i64;
    fn test_i32(x: i32) -> i64;
    fn test_ret_i32(x: u64) -> i32;
    fn test_stack_i32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i32, y: i32) -> i64;
}

/// 挡住对函数指针来源的推断：真的经指针调
#[inline(never)]
fn indirect<T>(f: T) -> T {
    f
}

/// 依次用 `x` 的低位调各函数，结果写进 `out`，返回写了几个
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_calls(x: u64, out: *mut i64) -> usize {
    let mut n = 0;
    let mut put = |v: i64| {
        unsafe { out.add(n).write(v) };
        n += 1;
    };
    unsafe {
        put(test_bool(x & 1 != 0));
        put(indirect(test_bool as unsafe extern "C" fn(bool) -> i64)((x >> 8) & 1 != 0));
        put(test_stack_bool(1, 2, 3, 4, 5, 6, 7, 8, x & 1 != 0, (x >> 16) & 1 != 0));
        put(test_ret_bool(x) as i64);
        put((test_ret_bool(x >> 8) == ((x >> 8) & 1 != 0)) as i64);
        put(test_u8(x as u8));
        put(indirect(test_u8 as unsafe extern "C" fn(u8) -> i64)((x >> 8) as u8));
        put(test_stack_u8(1, 2, 3, 4, 5, 6, 7, 8, x as u8, (x >> 16) as u8));
        put(test_ret_u8(x) as i64);
        put((test_ret_u8(x >> 8) == (x >> 8) as u8) as i64);
        put(test_i8(x as i8));
        put(indirect(test_i8 as unsafe extern "C" fn(i8) -> i64)((x >> 8) as i8));
        put(test_stack_i8(1, 2, 3, 4, 5, 6, 7, 8, x as i8, (x >> 16) as i8));
        put(test_ret_i8(x) as i64);
        put((test_ret_i8(x >> 8) == (x >> 8) as i8) as i64);
        put(test_u16(x as u16));
        put(indirect(test_u16 as unsafe extern "C" fn(u16) -> i64)((x >> 8) as u16));
        put(test_stack_u16(1, 2, 3, 4, 5, 6, 7, 8, x as u16, (x >> 16) as u16));
        put(test_ret_u16(x) as i64);
        put((test_ret_u16(x >> 8) == (x >> 8) as u16) as i64);
        put(test_i16(x as i16));
        put(indirect(test_i16 as unsafe extern "C" fn(i16) -> i64)((x >> 8) as i16));
        put(test_stack_i16(1, 2, 3, 4, 5, 6, 7, 8, x as i16, (x >> 16) as i16));
        put(test_ret_i16(x) as i64);
        put((test_ret_i16(x >> 8) == (x >> 8) as i16) as i64);
        put(test_u32(x as u32));
        put(indirect(test_u32 as unsafe extern "C" fn(u32) -> i64)((x >> 8) as u32));
        put(test_stack_u32(1, 2, 3, 4, 5, 6, 7, 8, x as u32, (x >> 16) as u32));
        put(test_ret_u32(x) as i64);
        put((test_ret_u32(x >> 8) == (x >> 8) as u32) as i64);
        put(test_i32(x as i32));
        put(indirect(test_i32 as unsafe extern "C" fn(i32) -> i64)((x >> 8) as i32));
        put(test_stack_i32(1, 2, 3, 4, 5, 6, 7, 8, x as i32, (x >> 16) as i32));
        put(test_ret_i32(x) as i64);
        put((test_ret_i32(x >> 8) == (x >> 8) as i32) as i64);
    }
    n
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_bool(x: bool) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_ret_bool(x: u64) -> bool {
    x & 1 != 0
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn peer_stack_bool(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: bool, y: bool) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_u8(x: u8) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_ret_u8(x: u64) -> u8 {
    x as u8
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn peer_stack_u8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u8, y: u8) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_i8(x: i8) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_ret_i8(x: u64) -> i8 {
    x as i8
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn peer_stack_i8(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i8, y: i8) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_u16(x: u16) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_ret_u16(x: u64) -> u16 {
    x as u16
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn peer_stack_u16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u16, y: u16) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_i16(x: i16) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_ret_i16(x: u64) -> i16 {
    x as i16
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn peer_stack_i16(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i16, y: i16) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_u32(x: u32) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_ret_u32(x: u64) -> u32 {
    x as u32
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn peer_stack_u32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: u32, y: u32) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_i32(x: i32) -> i64 {
    x as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn peer_ret_i32(x: u64) -> i32 {
    x as i32
}

/// 第 9 个起在栈上
#[unsafe(no_mangle)]
pub extern "C" fn peer_stack_i32(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, x: i32, y: i32) -> i64 {
    (a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7) as i64 + x as i64 * 3 + y as i64
}

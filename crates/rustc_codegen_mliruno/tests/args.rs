// 栈上传参：整数、浮点超过 8 个寄存器；浮点寄存器用完后占整数寄存器；Rust 调 Rust、C 调 Rust、Rust 调 C
#![no_std]
#![crate_type = "lib"]

unsafe extern "C" {
    fn c_many(a: i64, b: i32, c: f64, d: i64, e: f32, f: i64, g: i64, h: i64, i: i64, j: i16, k: f64, l: i64, m: i8) -> i64;
}

#[unsafe(no_mangle)]
pub extern "C" fn ints12(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, i: i32, j: u8, k: i16, l: i64) -> i64 {
    a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f + 7 * g + 8 * h + 9 * i as i64 + 10 * j as i64 + 11 * k as i64 + 12 * l
}

#[unsafe(no_mangle)]
pub extern "C" fn floats11(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, g: f64, h: f64, i: f64, j: f32, k: f64) -> f64 {
    a + 2.0 * b + 3.0 * c + 4.0 * d + 5.0 * e + 6.0 * f + 7.0 * g + 8.0 * h + 9.0 * i + 10.0 * j as f64 + 11.0 * k
}

/// 浮点 10 个 + 整数 7 个：多出的浮点先占剩下的整数寄存器，再上栈
#[unsafe(no_mangle)]
pub extern "C" fn mixed(
    f0: f64, i0: i64, f1: f64, i1: i64, f2: f64, i2: i64, f3: f64, i3: i64, f4: f64, i4: i64,
    f5: f64, i5: i64, f6: f64, i6: i64, f7: f64, f8: f64, f9: f32,
) -> f64 {
    let fs = f0 + f1 * 2.0 + f2 * 3.0 + f3 * 4.0 + f4 * 5.0 + f5 * 6.0 + f6 * 7.0 + f7 * 8.0 + f8 * 9.0 + f9 as f64 * 10.0;
    let is = i0 + i1 * 2 + i2 * 3 + i3 * 4 + i4 * 5 + i5 * 6 + i6 * 7;
    fs + is as f64 * 0.5
}

#[inline(never)]
fn inner(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64, i: u64, j: u64, k: u64) -> u64 {
    a ^ b.rotate_left(1) ^ c.rotate_left(2) ^ d.rotate_left(3) ^ e.rotate_left(4) ^ f.rotate_left(5) ^ g.rotate_left(6)
        ^ h.rotate_left(7) ^ i.rotate_left(8) ^ j.rotate_left(9) ^ k.rotate_left(10)
}

/// Rust 调 Rust：调用方存栈上实参
#[unsafe(no_mangle)]
pub extern "C" fn rust_calls(x: u64) -> u64 {
    let mut acc = 0;
    for k in 0..3 {
        acc ^= inner(x, x + 1, x + 2, x + 3, x + 4, x + 5, x + 6, x + 7, x + 8 + k, x + 9, x + 10);
    }
    acc
}

/// Rust 调 C：栈上实参按 C 的约定
#[unsafe(no_mangle)]
pub extern "C" fn calls_c(x: i64) -> i64 {
    unsafe { c_many(x, 2, 3.5, x * 4, 5.25, 6, 7, 8, x + 9, -10, 11.5, 12, -13) }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

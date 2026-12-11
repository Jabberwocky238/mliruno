// 算术：带溢出标志的加减乘（各位宽、有无符号）、三路比较、结构体拷贝（memcpy）
#![no_std]
#![crate_type = "lib"]

// O0 的溢出 / 下标检查同 rustc 调 core 的 panic：要有 panic handler（这里直接 abort）
#[panic_handler]
fn on_panic(_: &core::panic::PanicInfo) -> ! {
    unsafe extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[unsafe(no_mangle)]
pub extern "C" fn ovf(a: i64, b: i64) -> u32 {
    let mut bits = 0u32;
    let mut k = 0;
    let mut push = |o: bool| {
        bits |= (o as u32) << k;
        k += 1;
    };
    push((a as i8).overflowing_add(b as i8).1);
    push((a as u8).overflowing_add(b as u8).1);
    push((a as i16).overflowing_sub(b as i16).1);
    push((a as u16).overflowing_sub(b as u16).1);
    push((a as i32).overflowing_mul(b as i32).1);
    push((a as u32).overflowing_mul(b as u32).1);
    push(a.overflowing_add(b).1);
    push((a as u64).overflowing_add(b as u64).1);
    push(a.overflowing_sub(b).1);
    push((a as u64).overflowing_sub(b as u64).1);
    push(a.overflowing_mul(b).1);
    push((a as u64).overflowing_mul(b as u64).1);
    bits
}

#[unsafe(no_mangle)]
pub extern "C" fn wrap(a: i64, b: i64) -> i64 {
    (a as i32).wrapping_mul(b as i32) as i64 ^ a.wrapping_mul(b) ^ ((a as u8).wrapping_sub(b as u8) as i64)
}

#[unsafe(no_mangle)]
pub extern "C" fn ord(a: i32, b: i32) -> i32 {
    match a.cmp(&b) {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Equal => 0,
        core::cmp::Ordering::Greater => 1,
    }
}

#[derive(Clone, Copy)]
pub struct Big {
    v: [u64; 5],
}

fn mix(mut b: Big, k: u64) -> Big {
    for x in b.v.iter_mut() {
        *x = x.wrapping_mul(k) ^ (*x >> 3);
    }
    b
}

#[unsafe(no_mangle)]
pub extern "C" fn big(seed: u64) -> u64 {
    let a = Big { v: [seed, seed + 1, seed + 2, seed + 3, seed + 4] };
    let c = mix(a, 7);
    let d = mix(c, 11);
    a.v[0] ^ c.v[2] ^ d.v[4]
}

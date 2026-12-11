// 后端冒烟测试：只用目前支持的构造（标量、标量对、分支、循环、调用、枚举判别值）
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
pub extern "C" fn add(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn checked(a: i32, b: i32) -> i32 {
    a + b
}

#[unsafe(no_mangle)]
pub extern "C" fn max(a: u64, b: u64) -> u64 {
    if a > b { a } else { b }
}

#[unsafe(no_mangle)]
pub extern "C" fn sum_to(n: u32) -> u32 {
    let mut i = 0u32;
    let mut s = 0u32;
    while i < n {
        s = s.wrapping_add(i);
        i += 1;
    }
    s
}

fn pick(x: Option<u8>) -> u8 {
    match x {
        Some(v) => v,
        None => 7,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn use_pick(b: bool) -> u8 {
    pick(if b { Some(3) } else { None })
}

#[unsafe(no_mangle)]
pub extern "C" fn pair(a: u32) -> (u32, bool) {
    a.overflowing_mul(3)
}

#[unsafe(no_mangle)]
pub extern "C" fn deref(p: &mut i64) -> i64 {
    *p = (*p << 2) ^ 5;
    *p
}

#[unsafe(no_mangle)]
pub extern "C" fn pair_flag(a: u32) -> bool {
    pair(a).1
}

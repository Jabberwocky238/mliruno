// 寄存器分配：循环里互换的块参数（并行拷贝成环）、跨调用活着的大量值、浮点、递归、数组排序
#![no_std]
#![crate_type = "lib"]

#[unsafe(no_mangle)]
pub extern "C" fn fib(n: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        let t = a.wrapping_add(b);
        a = b;
        b = t;
    }
    a
}

/// 三个值循环轮换
#[unsafe(no_mangle)]
pub extern "C" fn rotate(n: u32, x: u64, y: u64, z: u64) -> u64 {
    let (mut a, mut b, mut c) = (x, y, z);
    for _ in 0..n {
        (a, b, c) = (b, c, a);
    }
    a.wrapping_mul(100).wrapping_add(b.wrapping_mul(10)).wrapping_add(c)
}

#[inline(never)]
fn mix(a: u64, b: u64) -> u64 {
    a.rotate_left(5) ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// 许多值跨调用活着
#[unsafe(no_mangle)]
pub extern "C" fn many(s: u64) -> u64 {
    let v0 = mix(s, 1);
    let v1 = mix(v0, 2);
    let v2 = mix(v1, 3);
    let v3 = mix(v2, 4);
    let v4 = mix(v3, 5);
    let v5 = mix(v4, 6);
    let v6 = mix(v5, 7);
    let v7 = mix(v6, 8);
    let v8 = mix(v7, 9);
    let v9 = mix(v8, 10);
    let v10 = mix(v9, 11);
    let v11 = mix(v10, 12);
    let v12 = mix(v11, 13);
    let v13 = mix(v12, 14);
    let v14 = mix(v13, 15);
    let v15 = mix(v14, 16);
    v0 ^ v1.wrapping_add(v2) ^ v3.wrapping_sub(v4) ^ v5.wrapping_mul(v6 | 1) ^ (v7 & v8) ^ (v9 | v10) ^ v11.rotate_right(3)
        ^ v12 ^ v13.wrapping_add(v14) ^ v15
}

#[unsafe(no_mangle)]
pub extern "C" fn poly(x: f64, n: u32) -> f64 {
    let mut acc = 0.0;
    let mut p = 1.0;
    for i in 0..n {
        acc += p * (i as f64 + 0.5);
        p *= x;
    }
    acc
}

#[unsafe(no_mangle)]
pub extern "C" fn fmix(a: f32, b: f64, c: f32, d: f64) -> f64 {
    let s = a as f64 * d - b * c as f64;
    if s > 0.0 { s * 0.5 } else { -s }
}

#[unsafe(no_mangle)]
pub extern "C" fn ack(m: u64, n: u64) -> u64 {
    if m == 0 {
        n + 1
    } else if n == 0 {
        ack(m - 1, 1)
    } else {
        ack(m - 1, ack(m, n - 1))
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn sort(p: *mut i32, len: usize) -> i64 {
    let a = unsafe { core::slice::from_raw_parts_mut(p, len) };
    // 插入排序
    for i in 1..a.len() {
        let mut j = i;
        while j > 0 && a[j - 1] > a[j] {
            a.swap(j - 1, j);
            j -= 1;
        }
    }
    let mut h = 0i64;
    for (k, &x) in a.iter().enumerate() {
        h = h.wrapping_mul(31).wrapping_add(x as i64 * (k as i64 + 1));
    }
    h
}

// O0 时 core 里的前置条件检查会调 panic；链接时带上目标的 libcore，panic 处理在这里
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

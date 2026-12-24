#![no_std]
#![crate_type = "lib"]
// 两个寄存器返回（&str）、各路的长度宽度不同：一路是读出来的字节零扩展（32 位），其余是 64 位常量；
// 返回块复制进前驱后第二个返回寄存器的拷贝不能丢
static NAMES: [&str; 4] = ["zero", "one-one", "two-two-two", "three"];
static LENS: [u8; 4] = [4, 7, 11, 5];
#[inline(never)] fn pick(v: i32) -> &'static str {
    let i = v.wrapping_add(70000) as u32;
    if i < 4 {
        unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(NAMES[i as usize].as_ptr(), LENS[i as usize] as usize)) }
    } else {
        match v { 77777 => "aaaaaaaaaaaa", 77778 => "bbbbbbbb", _ => "??" }
    }
}
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut h = 0u64;
    for v in (-70003..-69994).chain(77770..77785).chain(-3..3) {
        let s = core::hint::black_box(pick(core::hint::black_box(v)));
        h = h.wrapping_mul(31).wrapping_add(s.len() as u64 * 7 + s.as_bytes()[0] as u64);
    }
    h
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

#![no_std]
#![crate_type = "lib"]
// 稀疏的 match：值分成几段各自稠密（负数段、0 附近、1000 附近、i32 / u64 的两头），另有零散的几个；各路返回 &str
#[inline(never)]
fn sg(v: i32) -> &'static str {
    match v {
        -70000 => "sg_m11170",
        -69999 => "sg_m1116fx",
        -69998 => "sg_m1116exx",
        -69997 => "sg_m1116dxxx",
        -69995 => "sg_m1116bxxxx",
        -69994 => "sg_m1116a",
        -69993 => "sg_m11169x",
        -69992 => "sg_m11168xx",
        -6 => "sg_m6xxx",
        -5 => "sg_m5xxxx",
        -2 => "sg_m2",
        -1 => "sg_m1x",
        0 => "sg_0xx",
        1 => "sg_1xxx",
        2 => "sg_2xxxx",
        3 => "sg_3",
        4 => "sg_4x",
        5 => "sg_5xx",
        6 => "sg_6xxx",
        1000 => "sg_3e8xxxx",
        1001 => "sg_3e9",
        1002 => "sg_3eax",
        1003 => "sg_3ebxx",
        1004 => "sg_3ecxxx",
        77777 => "sg_12fd1xxxx",
        77778 => "sg_12fd2",
        2147483640 => "sg_7ffffff8x",
        2147483642 => "sg_7ffffffaxx",
        2147483643 => "sg_7ffffffbxxx",
        2147483644 => "sg_7ffffffcxxxx",
        2147483645 => "sg_7ffffffd",
        2147483646 => "sg_7ffffffex",
        2147483647 => "sg_7fffffffxx",
        _ => "??",
    }
}
#[inline(never)]
fn big(v: u64) -> Option<&'static str> {
    Some(match v {
        0 => "big_0",
        1 => "big_1x",
        2 => "big_2xx",
        3 => "big_3xxx",
        4 => "big_4xxxx",
        5 => "big_5",
        4294967296 => "big_100000000x",
        4294967297 => "big_100000001xx",
        4294967298 => "big_100000002xxx",
        4294967299 => "big_100000003xxxx",
        4294967300 => "big_100000004",
        4294967302 => "big_100000006x",
        4294967303 => "big_100000007xx",
        4294967304 => "big_100000008xxx",
        4294967305 => "big_100000009xxxx",
        18446744073709551600 => "big_fffffffffffffff0",
        18446744073709551601 => "big_fffffffffffffff1x",
        18446744073709551602 => "big_fffffffffffffff2xx",
        18446744073709551604 => "big_fffffffffffffff4xxx",
        18446744073709551605 => "big_fffffffffffffff5xxxx",
        18446744073709551606 => "big_fffffffffffffff6",
        18446744073709551607 => "big_fffffffffffffff7x",
        18446744073709551608 => "big_fffffffffffffff8xx",
        18446744073709551610 => "big_fffffffffffffffaxxx",
        18446744073709551611 => "big_fffffffffffffffbxxxx",
        18446744073709551612 => "big_fffffffffffffffc",
        18446744073709551613 => "big_fffffffffffffffdx",
        18446744073709551614 => "big_fffffffffffffffexx",
        18446744073709551615 => "big_ffffffffffffffffxxx",
        _ => return None,
    })
}
fn mix(h: u64, s: &str) -> u64 { s.bytes().fold(h ^ s.len() as u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for r in (-70020i64..-69980).chain(-20..20).chain(990..1010).chain(77770..77785).chain(2147483630..=2147483647).chain(-2147483648..-2147483640) {
        h = mix(h, sg(core::hint::black_box(r as i32)));
    }
    for r in (0u64..12).chain(0xfffffff8..0x100000010).chain(0xffffffffffffffe0..=u64::MAX) {
        h = match big(core::hint::black_box(r)) { Some(s) => mix(h, s), None => h.wrapping_add(5) };
    }
    h
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

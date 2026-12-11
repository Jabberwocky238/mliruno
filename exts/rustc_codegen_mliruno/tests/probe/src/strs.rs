#![no_std]
#![crate_type = "lib"]
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let s = "héllo wörld, 你好 rust";
    let a = s.chars().filter(|c| c.is_alphabetic()).count() as u64;
    let b = s.split(' ').map(|w| w.len() as u64).fold(0, |x, y| x * 10 + y);
    let c = s.bytes().rev().position(|c| c == b'o').unwrap_or(0) as u64;
    let d: u64 = "12345".parse::<u64>().unwrap_or(0).wrapping_add("-17".parse::<i32>().map(|x| x as u64).unwrap_or(1));
    let e = s.starts_with("hé") as u64 + s.contains("你") as u64 * 2 + s.find("rust").unwrap_or(0) as u64 * 4;
    a ^ b ^ (c << 16) ^ d ^ (e << 32)
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

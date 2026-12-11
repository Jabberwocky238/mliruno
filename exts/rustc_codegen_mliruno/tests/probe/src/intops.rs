#![no_std]
#![crate_type = "lib"]
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut s = 0u64;
    for i in 0..64u32 { let x = 0x9e37_79b9_7f4a_7c15u64.rotate_right(i);
        s = s.wrapping_add(x.count_ones() as u64 + x.leading_zeros() as u64 * 3 + x.trailing_zeros() as u64 * 5);
        s ^= x.swap_bytes() ^ x.reverse_bits();
        s = s.wrapping_add((i as u8).saturating_mul(9) as u64).wrapping_add((i as i8).wrapping_neg() as u64).wrapping_add((200u8).saturating_add(i as u8) as u64);
        s = s.wrapping_add(u32::MAX.checked_add(i).map(|v| v as u64).unwrap_or(1) + (i as i32 - 30).abs() as u64 + (i as i16).pow(2) as u64);
        let (v, o) = (i as u8).overflowing_mul(13); s = s.wrapping_add(v as u64 + o as u64);
        s = s.wrapping_add((-(i as i64)).rem_euclid(7) as u64).wrapping_add((i64::MIN / -(i as i64 + 2)) as u64); }
    s
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

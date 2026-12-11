#![no_std]
#![crate_type = "lib"]
#[derive(Clone, Copy)] enum Shape { Circle(u32), Rect { w: u32, h: u32 }, Tri(u16, u16, u16), Empty }
#[inline(never)] fn area(s: Shape) -> u64 { match s { Shape::Circle(r) => 3 * (r as u64) * (r as u64), Shape::Rect { w, h } => w as u64 * h as u64, Shape::Tri(a, b, c) => (a as u64 + b as u64 + c as u64) / 2, Shape::Empty => 0 } }
#[inline(never)] fn div(a: u32, b: u32) -> Result<u32, u8> { if b == 0 { Err(7) } else { Ok(a / b) } }
#[inline(never)] fn find(xs: &[i32], t: i32) -> Option<usize> { xs.iter().position(|&x| x == t) }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let shapes = [Shape::Circle(3), Shape::Rect { w: 4, h: 5 }, Shape::Tri(3, 4, 5), Shape::Empty, Shape::Circle(10)];
    let mut s: u64 = shapes.iter().map(|&x| area(x)).sum();
    for i in 0..6u32 { s += match div(100, i) { Ok(v) => v as u64, Err(e) => 1000 * e as u64 }; }
    let xs = [5, -3, 9, 12, 0, 7];
    s += find(&xs, 12).unwrap_or(99) as u64 * 10 + find(&xs, 42).map(|x| x as u64).unwrap_or(77);
    let o: Option<Option<u8>> = Some(None); if let Some(None) = o { s += 5; }
    s
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

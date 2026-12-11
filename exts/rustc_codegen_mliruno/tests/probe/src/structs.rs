#![no_std]
#![crate_type = "lib"]
#[derive(Clone, Copy)] struct V3 { x: f64, y: f64, z: f64 }
#[derive(Clone, Copy)] struct Big { a: u64, b: u32, c: u16, d: u8, e: [u32; 5] }
impl V3 { fn dot(self, o: V3) -> f64 { self.x*o.x + self.y*o.y + self.z*o.z } fn cross(self, o: V3) -> V3 { V3 { x: self.y*o.z-self.z*o.y, y: self.z*o.x-self.x*o.z, z: self.x*o.y-self.y*o.x } } }
#[inline(never)] fn mk(i: u32) -> Big { Big { a: i as u64 * 1000 + 1, b: i * 3, c: i as u16, d: i as u8, e: [i, i+1, i+2, i+3, i+4] } }
#[inline(never)] fn sum(b: Big) -> u64 { b.a + b.b as u64 + b.c as u64 + b.d as u64 + b.e.iter().map(|&x| x as u64).sum::<u64>() }
#[inline(never)] fn upd(b: &mut Big) { b.e[2] *= 10; b.a -= 1; }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let a = V3 { x: 1.0, y: 2.0, z: 3.0 }; let b = V3 { x: -2.0, y: 0.5, z: 4.0 };
    let c = a.cross(b); let mut s = (c.dot(a) * 1000.0 + c.x * 7.0 + c.y * 11.0 + c.z) as i64 as u64;
    for i in 0..10 { let mut x = mk(i); upd(&mut x); s = s.wrapping_add(sum(x)); }
    s
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

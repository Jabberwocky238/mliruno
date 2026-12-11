#![no_std]
#![crate_type = "lib"]
use core::ops::Add;
#[derive(Clone, Copy, PartialEq, PartialOrd)] struct P<T> { x: T, y: T }
impl<T: Add<Output = T>> Add for P<T> { type Output = P<T>; fn add(self, o: Self) -> Self { P { x: self.x + o.x, y: self.y + o.y } } }
trait Area { fn area(&self) -> u64; }
impl Area for P<u32> { fn area(&self) -> u64 { self.x as u64 * self.y as u64 } }
impl Area for P<u8> { fn area(&self) -> u64 { (self.x as u64) << 8 | self.y as u64 } }
fn tot<A: Area>(xs: &[A]) -> u64 { xs.iter().map(Area::area).sum() }
struct Stack<T, const N: usize> { d: [T; N], n: usize }
impl<T: Copy + Default, const N: usize> Stack<T, N> { fn new() -> Self { Stack { d: [T::default(); N], n: 0 } } fn push(&mut self, v: T) -> bool { if self.n == N { return false; } self.d[self.n] = v; self.n += 1; true } fn pop(&mut self) -> Option<T> { if self.n == 0 { None } else { self.n -= 1; Some(self.d[self.n]) } } }
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let a = P { x: 3u32, y: 4 } + P { x: 10, y: 20 }; let b = P { x: 1u8, y: 2 } + P { x: 5, y: 6 };
    let mut st: Stack<u16, 5> = Stack::new(); let mut pushed = 0; for i in 0..8 { pushed += st.push(i * 3) as u64; }
    let mut popped = 0; while let Some(v) = st.pop() { popped = popped * 10 + v as u64; }
    tot(&[a, a]) + tot(&[b]) * 7 + pushed * 1000 + popped + (a > P { x: 13, y: 0 }) as u64
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

// 全局量：静态量（含可变、含指针）、字符串字面量、函数指针表、trait 对象虚调用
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

static TABLE: [u16; 4] = [10, 20, 30, 40];
static mut COUNTER: u32 = 0;
static GREETING: &str = "hello, mliruno";
static NEXT: &[u16; 4] = &TABLE;

fn double(x: i32) -> i32 {
    x * 2
}
fn square(x: i32) -> i32 {
    x * x
}
static OPS: [fn(i32) -> i32; 2] = [double, square];

trait Shape {
    fn area(&self) -> u32;
}
struct Rect(u32, u32);
struct Square(u32);
impl Shape for Rect {
    fn area(&self) -> u32 {
        self.0 * self.1
    }
}
impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn area_of(s: &dyn Shape) -> u32 {
    s.area()
}

#[unsafe(no_mangle)]
pub extern "C" fn table_at(i: usize) -> u16 {
    TABLE[i & 3] + NEXT[(i + 1) & 3]
}

#[unsafe(no_mangle)]
pub extern "C" fn bump() -> u32 {
    unsafe {
        COUNTER += 1;
        COUNTER
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn greeting_len() -> usize {
    GREETING.len()
}

#[unsafe(no_mangle)]
pub extern "C" fn greeting_byte(i: usize) -> u8 {
    let b = GREETING.as_bytes();
    b[i % 14]
}

#[unsafe(no_mangle)]
pub extern "C" fn apply(op: usize, x: i32) -> i32 {
    let f = OPS[op & 1];
    f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn dyn_area(which: bool, a: u32) -> u32 {
    let r = Rect(a, 3);
    let s = Square(a);
    let shape: &dyn Shape = if which { &r } else { &s };
    area_of(shape)
}

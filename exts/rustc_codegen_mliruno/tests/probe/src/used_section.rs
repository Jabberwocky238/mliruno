#![no_std]
#![crate_type = "lib"]
// `#[used]` 的静态放进自定义节（linkme / inventory 的分布式切片）：代码里没人直接引用它们，只经链接器给的
// `__start_<节名>` / `__stop_<节名>` 遍历。`#[used]` 的静态被丢掉时节是空的，结果是 0
#[used] #[unsafe(link_section = "probe_set")] static ITEM_A: u64 = 3;
#[used] #[unsafe(link_section = "probe_set")] static ITEM_B: u64 = 50;
#[used] #[unsafe(link_section = "probe_set")] static ITEM_C: [u64; 2] = [700, 9000];
// 只 `#[used]`、不指定节：照样要留在目标文件里（经符号地址取）
#[used] static PLAIN: u64 = 0x1_0000;
unsafe extern "C" {
    static __start_probe_set: u64;
    static __stop_probe_set: u64;
}
#[unsafe(no_mangle)] pub extern "C" fn probe() -> u64 {
    let mut s = 0u64;
    unsafe {
        let mut p = &raw const __start_probe_set;
        let end = &raw const __stop_probe_set;
        while p < end {
            s = s.wrapping_add(core::ptr::read_volatile(p));
            p = p.add(1);
        }
        s + core::ptr::read_volatile(&raw const PLAIN)
    }
}
unsafe extern "C" { fn probe_panic() -> !; }
#[panic_handler] fn on_panic(_: &core::panic::PanicInfo) -> ! { unsafe { probe_panic() } }

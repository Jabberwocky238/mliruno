//! 代码缓存：在本机（aarch64）上装入、调用、换版本、退役回收

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{CodeBlock, CodeCache, CodeReloc, CodeState, CodeTier, Dependency, DependsOn};
use crate::Aarch64;

/// 指令字拼成字节
fn code(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn func(name: &str, words: &[u32], relocs: Vec<CodeReloc>) -> CodeBlock {
    CodeBlock { bytes: code(words), align: 16, symbols: vec![(String::from(name), 0)], relocs, ..CodeBlock::default() }
}

fn call26(offset: u64, symbol: &str) -> CodeReloc {
    CodeReloc { offset, r_type: 283, symbol: String::from(symbol), addend: 0 }
}

/// `mov w0, #n；ret`
fn ret_n(n: u32) -> [u32; 2] {
    [0x5280_0000 | (n << 5), 0xD65F_03C0]
}

/// `g`：调 `callee`，结果加 1
fn plus_one(callee: &str) -> CodeBlock {
    // stp x29, x30, [sp, #-16]!；bl callee；add w0, w0, #1；ldp x29, x30, [sp], #16；ret
    func("g", &[0xA9BF_7BFD, 0x9400_0000, 0x1100_0400, 0xA8C1_7BFD, 0xD65F_03C0], vec![call26(4, callee)])
}

fn no_host(_: &str) -> Option<u64> {
    None
}

/// 按 `extern "C" fn() -> i32` 调用地址 `addr`
fn call(addr: u64) -> i32 {
    // SAFETY: 测试装进去的都是这个签名的函数
    let f = unsafe { core::mem::transmute::<usize, extern "C" fn() -> i32>(addr as usize) };
    f()
}

extern "C" fn host_seven() -> i32 {
    7
}

#[test]
fn install_call_replace_collect() {
    let mut c = CodeCache::new(Aarch64::new()).unwrap();
    let f1 = c.install(CodeTier::Baseline, &func("f", &ret_n(42), Vec::new()), &no_host).unwrap();
    assert_eq!(call(c.function("f").unwrap().addr()), 42);
    let g = c.install(CodeTier::Optimized, &plus_one("f"), &no_host).unwrap();
    assert_eq!(call(c.function("g").unwrap().addr()), 43);

    // 换 f 的版本：g 经入口桩调到新版本，指令不改
    let f2 = c.install(CodeTier::Baseline, &func("f", &ret_n(100), Vec::new()), &no_host).unwrap();
    assert_eq!(c.state(f1), Some(CodeState::NotEntrant));
    assert_eq!(call(c.function("g").unwrap().addr()), 101);

    // 旧版本退役、回收：内存填成陷阱指令
    c.retire(f1);
    let (addr, _) = c.range(f1).unwrap();
    let freed = c.collect();
    assert_eq!(freed.len(), 1);
    assert_eq!(freed[0].id, f1);
    assert_eq!(freed[0].addr, addr);
    assert_eq!(c.state(f1), Some(CodeState::Freed));
    assert_eq!(c.state(f2), Some(CodeState::Live));
    assert_eq!(c.state(g), Some(CodeState::Live));

    // 回收的空间被复用
    let f3 = c.install(CodeTier::Baseline, &func("f", &ret_n(5), Vec::new()), &no_host).unwrap();
    assert_eq!(c.range(f3).unwrap().0, addr);
    assert_eq!(call(c.function("g").unwrap().addr()), 6);
}

#[test]
fn host_call_through_trampoline() {
    let mut c = CodeCache::new(Aarch64::new()).unwrap();
    let host = |n: &str| (n == "host_seven").then_some(host_seven as *const () as usize as u64);
    c.install(CodeTier::Baseline, &plus_one("host_seven"), &host).unwrap();
    assert_eq!(call(c.function("g").unwrap().addr()), 8);
    assert!(c.install(CodeTier::Baseline, &plus_one("nowhere"), &host).is_err(), "未定义的符号要报错");
}

#[test]
fn data_object() {
    let mut c = CodeCache::new(Aarch64::new()).unwrap();
    let d = CodeBlock { bytes: 99i32.to_le_bytes().to_vec(), align: 4, symbols: vec![(String::from("d"), 0)], ..CodeBlock::default() };
    c.install_data(&d, &no_host).unwrap();
    // adrp x8, d；ldr w0, [x8, :lo12:d]；ret
    let relocs = vec![
        CodeReloc { offset: 0, r_type: 275, symbol: String::from("d"), addend: 0 },
        CodeReloc { offset: 4, r_type: 285, symbol: String::from("d"), addend: 0 },
    ];
    c.install(CodeTier::Baseline, &func("load", &[0x9000_0008, 0xB940_0100, 0xD65F_03C0], relocs), &no_host).unwrap();
    assert_eq!(call(c.function("load").unwrap().addr()), 99);
}

#[test]
fn lazy_reserve_and_invalidate() {
    let mut c = CodeCache::new(Aarch64::new()).unwrap();
    // 先只有入口桩，槽指向"编译桩"（这里用一个返回 -1 的函数代替）
    let resolver = c.install(CodeTier::Baseline, &func("resolver", &ret_n(0xFFFF), Vec::new()), &no_host).unwrap();
    let (r_addr, _) = c.range(resolver).unwrap();
    let stub = c.reserve("f", r_addr).unwrap();
    assert_eq!(call(stub), 0xFFFF);
    let f = c.install(CodeTier::Baseline, &func("f", &ret_n(3), Vec::new()), &no_host).unwrap();
    assert_eq!(call(stub), 3, "装入后同一个桩调到新代码");
    // f 依赖符号 `x`；`x` 变了：f 不再可进，槽改回编译桩
    c.add_dependency(Dependency { code: f, on: DependsOn::Symbol(String::from("x")) });
    assert_eq!(c.invalidate(&DependsOn::Symbol(String::from("x")), r_addr), vec![f]);
    assert_eq!(c.state(f), Some(CodeState::NotEntrant));
    assert_eq!(call(stub), 0xFFFF);
}

#[test]
fn module_with_eh_frame() {
    let mut c = CodeCache::new(Aarch64::new()).unwrap();
    // 代码块引用同一次装入的数据块；数据块里存着函数地址（R_AARCH64_ABS64 = 257）
    let mut f = func("load", &[0x9000_0008, 0xB940_0100, 0xD65F_03C0], vec![
        CodeReloc { offset: 0, r_type: 275, symbol: String::from("d"), addend: 0 },
        CodeReloc { offset: 4, r_type: 285, symbol: String::from("d"), addend: 0 },
    ]);
    // 假的 `.eh_frame`：第 8 字节起是指向函数的绝对地址
    f.eh_frame = vec![0; 16];
    f.eh_relocs = vec![CodeReloc { offset: 8, r_type: 257, symbol: String::from("load"), addend: 0 }];
    let d = CodeBlock { bytes: 7i32.to_le_bytes().to_vec(), align: 4, symbols: vec![(String::from("d"), 0)], ..CodeBlock::default() };
    let ids = c.install_module(CodeTier::Optimized, &[f], &[d], &no_host).unwrap();
    assert_eq!(call(c.function("load").unwrap().addr()), 7);
    let (eh, len) = c.eh_frame(ids[0]).unwrap();
    assert_eq!(len, 16);
    // SAFETY: eh_frame 给出的地址在数据区里，有 16 字节
    let word = unsafe { core::ptr::read_unaligned((eh + 8) as *const u64) };
    assert_eq!(word, c.range(ids[0]).unwrap().0, ".eh_frame 里填的是代码的装入地址");
    c.retire(ids[0]);
    c.retire(ids[1]);
    let freed = c.collect();
    assert_eq!(freed.len(), 2);
    assert_eq!(freed[0].eh_frame, Some((eh, 16)));
    assert_eq!(c.object("d"), None);
}

#[test]
fn failed_install_publishes_nothing() {
    let mut c = CodeCache::new(Aarch64::new()).unwrap();
    let ok = func("f", &ret_n(1), Vec::new());
    assert!(c.install_module(CodeTier::Baseline, &[ok, plus_one("missing")], &[], &no_host).is_err());
    // f 的槽还指着陷阱，没有块装进来
    assert!(c.state(super::CodeId(0)).is_none());
    let f = c.install(CodeTier::Baseline, &func("f", &ret_n(2), Vec::new()), &no_host).unwrap();
    assert_eq!(c.range(f).unwrap().0 % 16, 0);
    assert_eq!(call(c.function("f").unwrap().addr()), 2);
}

//! 代码缓存：在本机上装入、调用、换版本、退役回收。机器码手写，不依赖任何方言

#![cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#![cfg(not(miri))]

mod machine;

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use machine::{ABS64, call, call_got, call_got_own, foreign, load, load_got, load_got_local, native, no_host, plus_one, ret};
use mlirtarget::{CodeBlock, CodeCache, CodeReloc, CodeState, CodeTier, Dependency, DependsOn, Exit, ExitType, ExitValue};

extern "C" fn host_seven() -> i32 {
    7
}

fn i32_object(name: &str, v: i32) -> CodeBlock {
    CodeBlock::new(v.to_le_bytes().to_vec(), 4).symbol(name, 0)
}

fn threads(n: usize) -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::new(n).unwrap())
}

fn run(c: &CodeCache, name: &str) -> i32 {
    call(c.function(name).unwrap().addr())
}

#[test]
fn foreign_architecture_is_refused() {
    assert!(CodeCache::new(foreign()).is_err());
    assert!(CodeCache::new(native()).is_ok());
}

#[test]
fn install_call_replace_collect() {
    let mut c = CodeCache::new(native()).unwrap();
    let f1 = c.install(&threads(1), CodeTier::Baseline, &ret("f", 42), &no_host).unwrap();
    assert_eq!(run(&c, "f"), 42);
    let g = c.install(&threads(1), CodeTier::Optimized, &plus_one("g", "f"), &no_host).unwrap();
    assert_eq!(run(&c, "g"), 43);

    // 换 f 的版本：g 经入口桩调到新版本，指令不改
    let f2 = c.install(&threads(1), CodeTier::Baseline, &ret("f", 100), &no_host).unwrap();
    assert_eq!(c.state(f1), Some(CodeState::NotEntrant));
    assert_eq!(run(&c, "g"), 101);

    // 没退役的不回收
    assert!(c.collect().is_empty());
    c.retire(f1);
    let (addr, size) = c.range(f1).unwrap();
    let freed = c.collect();
    assert_eq!(freed.len(), 1);
    assert_eq!((freed[0].id(), freed[0].addr(), freed[0].size()), (f1, addr, size));
    assert_eq!(c.state(f1), Some(CodeState::Freed));
    assert_eq!(c.state(f2), Some(CodeState::Live));
    assert_eq!(c.state(g), Some(CodeState::Live));

    // 回收的空间被复用
    let f3 = c.install(&threads(1), CodeTier::Baseline, &ret("f", 5), &no_host).unwrap();
    assert_eq!(c.range(f3).unwrap().0, addr);
    assert_eq!(run(&c, "g"), 6);
}

#[test]
fn host_call_through_trampoline() {
    let mut c = CodeCache::new(native()).unwrap();
    let host = |n: &str| (n == "host_seven").then_some(host_seven as extern "C" fn() -> i32 as usize as u64);
    c.install(&threads(1), CodeTier::Baseline, &plus_one("g", "host_seven"), &host).unwrap();
    assert_eq!(run(&c, "g"), 8);
    assert!(c.install(&threads(1), CodeTier::Baseline, &plus_one("g", "nowhere"), &host).is_err(), "未定义的符号要报错");
    assert_eq!(run(&c, "g"), 8, "装入失败不影响旧版本");
}

#[test]
fn data_object() {
    let mut c = CodeCache::new(native()).unwrap();
    c.install_data(&threads(1), &i32_object("d", 99), &no_host).unwrap();
    c.install(&threads(1), CodeTier::Baseline, &load("load", "d"), &no_host).unwrap();
    assert_eq!(run(&c, "load"), 99);
}

#[test]
fn lazy_reserve_and_invalidate() {
    let mut c = CodeCache::new(native()).unwrap();
    // 先只有入口桩，槽指向"编译桩"（这里用一个返回 0xFFFF 的函数代替）
    let resolver = c.install(&threads(1), CodeTier::Baseline, &ret("resolver", 0xFFFF), &no_host).unwrap();
    let (r_addr, _) = c.range(resolver).unwrap();
    let stub = c.reserve("f", r_addr).unwrap();
    assert_eq!(call(stub), 0xFFFF);
    let f = c.install(&threads(1), CodeTier::Baseline, &ret("f", 3), &no_host).unwrap();
    assert_eq!(call(stub), 3, "装入后同一个桩调到新代码");
    // f 依赖符号 `x`：别的前提变了不影响它，`x` 变了它不再可进
    let x = DependsOn::Symbol("x".into());
    c.add_dependency(Dependency::new(f, x.clone()));
    assert!(c.invalidate(&DependsOn::Symbol("y".into()), r_addr).is_empty());
    assert_eq!(call(stub), 3);
    assert_eq!(c.invalidate(&x, r_addr), vec![f]);
    assert_eq!(c.state(f), Some(CodeState::NotEntrant));
    assert_eq!(call(stub), 0xFFFF);
}

/// 自定义前提失效：依赖它的都不再进得去（经别的代码调也一样），不相关的照常；之后走现有的退役、回收
#[test]
fn premise_invalidates_only_its_dependents() {
    let mut c = CodeCache::new(native()).unwrap();
    let slow = c.install(&threads(1), CodeTier::Baseline, &ret("slow", 500), &no_host).unwrap();
    let slow = c.range(slow).unwrap().0;
    let mut add = |name: &str, n, on: &[u64]| {
        let id = c.install(&threads(1), CodeTier::Optimized, &ret(name, n), &no_host).unwrap();
        on.iter().for_each(|&p| c.add_dependency(Dependency::new(id, DependsOn::Premise(p))));
        id
    };
    let (a, b, other, free) = (add("a", 1, &[7]), add("b", 2, &[7, 8]), add("other", 3, &[8]), add("free", 4, &[]));
    let caller = c.install(&threads(1), CodeTier::Optimized, &plus_one("caller", "a"), &no_host).unwrap();
    assert_eq!(run(&c, "caller"), 2);

    // 没人依赖的编号，以及编号相同的别种前提：都不影响
    assert!(c.invalidate(&DependsOn::Premise(9), slow).is_empty());
    assert!(c.invalidate(&DependsOn::Symbol("7".into()), slow).is_empty());
    assert_eq!((run(&c, "a"), run(&c, "b")), (1, 2));

    assert_eq!(c.invalidate(&DependsOn::Premise(7), slow), [a, b]);
    assert_eq!((run(&c, "a"), run(&c, "b"), run(&c, "caller")), (500, 500, 501));
    assert_eq!((run(&c, "other"), run(&c, "free")), (3, 4));
    assert_eq!([a, b, other, free, caller].map(|id| c.state(id).unwrap()), [CodeState::NotEntrant, CodeState::NotEntrant, CodeState::Live, CodeState::Live, CodeState::Live]);

    // 换上不依赖它的新版本；旧的退役、释放后，前提再失效也碰不到新的
    c.install(&threads(1), CodeTier::Optimized, &ret("a", 10), &no_host).unwrap();
    c.retire(a);
    c.retire(b);
    assert_eq!(c.collect().len(), 2);
    assert!(c.invalidate(&DependsOn::Premise(7), slow).is_empty());
    assert_eq!((run(&c, "a"), run(&c, "caller"), run(&c, "other")), (10, 11, 3));
}

/// 出口表随代码块：同一编号各块各有自己的，失效、退役后还查得到，释放后没有
#[test]
fn exits_live_as_long_as_their_code() {
    let mut c = CodeCache::new(native()).unwrap();
    let a = c.install(&threads(1), CodeTier::Baseline, &ret("a", 1), &no_host).unwrap();
    let b = c.install(&threads(1), CodeTier::Baseline, &ret("b", 2), &no_host).unwrap();
    let d = c.install_data(&threads(1), &i32_object("d", 3), &no_host).unwrap();
    let one = Exit::new(1).value(ExitValue::new(0, ExitType::Int(64))).value(ExitValue::new(8, ExitType::Float(64)));
    c.add_exit(a, one.clone()).unwrap();
    c.add_exit(a, Exit::new(2)).unwrap();
    c.add_exit(b, Exit::new(1)).unwrap();
    assert!(c.add_exit(a, Exit::new(1)).is_err(), "编号重复");
    assert!(c.add_exit(d, Exit::new(1)).is_err(), "数据块没有出口");
    assert_eq!(c.exit(a, 1), Some(&one), "报错时不改原来的");
    assert_eq!((c.exit(a, 3), c.exit(b, 2), c.exit(d, 1)), (None, None, None));
    assert!(c.exit(b, 1).unwrap().values().is_empty());

    c.install(&threads(1), CodeTier::Baseline, &ret("a", 5), &no_host).unwrap();
    assert_eq!((c.state(a), c.exit(a, 1)), (Some(CodeState::NotEntrant), Some(&one)));
    c.retire(a);
    assert_eq!(c.exit(a, 1), Some(&one));
    c.collect();
    assert_eq!(c.exit(a, 1), None);
    assert!(c.add_exit(a, Exit::new(1)).is_err(), "已释放");
    assert!(c.exit(b, 1).is_some());
}

#[test]
fn module_with_eh_frame() {
    let mut c = CodeCache::new(native()).unwrap();
    // 代码块引用同一次装入的数据块；假的 `.eh_frame` 第 8 字节起是指向函数的绝对地址
    let f = load("load", "d").eh_frame(vec![0; 16], vec![CodeReloc::new(8, ABS64, "load", 0)]);
    let ids = c.install_module(&threads(1), CodeTier::Optimized, &[f], &[i32_object("d", 7)], &no_host).unwrap();
    assert_eq!(run(&c, "load"), 7);
    let (eh, len) = c.eh_frame(ids[0]).unwrap();
    assert_eq!(len, 16);
    // SAFETY: eh_frame 给出的地址在数据区里，有 16 字节
    let word = unsafe { core::ptr::read_unaligned((eh + 8) as *const u64) };
    assert_eq!(word, c.range(ids[0]).unwrap().0, ".eh_frame 里填的是代码的装入地址");
    c.retire(ids[0]);
    c.retire(ids[1]);
    let freed = c.collect();
    assert_eq!(freed.len(), 2);
    assert_eq!(freed[0].eh_frame(), Some((eh, 16)));
    assert_eq!(c.object("d"), None);
}

#[test]
fn failed_install_publishes_nothing() {
    let mut c = CodeCache::new(native()).unwrap();
    let a = c.install(&threads(1), CodeTier::Baseline, &ret("a", 1), &no_host).unwrap();
    let (at, size) = c.range(a).unwrap();
    assert!(c.install_module(&threads(1), CodeTier::Baseline, &[ret("f", 1), plus_one("g", "missing")], &[], &no_host).is_err());
    // 重定位填不进去（越过块尾）也一样
    assert!(c.install(&threads(1), CodeTier::Baseline, &ret("h", 1).reloc(CodeReloc::new(1 << 20, ABS64, "a", 0)), &no_host).is_err());
    assert!(c.function("f").is_none() && c.function("g").is_none() && c.function("h").is_none(), "没装成的函数不留入口");
    // 分配的都还回去了：下一块紧挨着 a
    let f = c.install(&threads(1), CodeTier::Baseline, &ret("f", 2), &no_host).unwrap();
    assert_eq!(c.range(f).unwrap().0, at + size);
    assert_eq!(run(&c, "f"), 2);
}

/// 很多块互相调用，一次装入：几个线程都一样
#[test]
fn many_blocks_at_once() {
    for exec in [threads(1), threads(4)] {
        let mut c = CodeCache::new(native()).unwrap();
        let mut blocks = vec![ret("f0", 0)];
        blocks.extend((1..5000).map(|i| plus_one(&format!("f{i}"), &format!("f{}", i - 1))));
        let ids = c.install_module(&exec, CodeTier::Baseline, &blocks, &[], &no_host).unwrap();
        assert_eq!(ids.len(), 5000);
        assert_eq!(run(&c, "f4999"), 4999);
        // 中间一块的符号找不到，或重定位填不进去：整批都不发布
        let good = core::mem::replace(&mut blocks[2500], plus_one("f2500", "missing"));
        assert!(c.install_module(&exec, CodeTier::Baseline, &blocks, &[], &no_host).is_err());
        blocks[2500] = good.reloc(CodeReloc::new(1 << 20, ABS64, "f0", 0));
        assert!(c.install_module(&exec, CodeTier::Baseline, &blocks, &[], &no_host).is_err());
        assert!(ids.iter().all(|&id| c.state(id) == Some(CodeState::Live)));
        assert_eq!(run(&c, "f4999"), 4999);
    }
}

/// 同一次装入里，宿主的名字只问一次
#[test]
fn host_is_asked_once_per_name() {
    let asked = core::cell::Cell::new(0);
    let host = |n: &str| {
        asked.set(asked.get() + 1);
        (n == "host_seven").then_some(host_seven as extern "C" fn() -> i32 as usize as u64)
    };
    let mut c = CodeCache::new(native()).unwrap();
    let blocks: Vec<_> = (0..3000).map(|i| plus_one(&format!("f{i}"), "host_seven")).collect();
    c.install_module(&threads(4), CodeTier::Baseline, &blocks, &[], &host).unwrap();
    assert_eq!(asked.get(), 1);
    assert_eq!(run(&c, "f0") + run(&c, "f2999"), 16);
}

/// GOT 槽按名字共用：函数换版本、数据对象重定义、先从宿主找后来才定义，新装的代码都要用现在的地址
#[test]
fn got_follows_redefinition() {
    let mut c = CodeCache::new(native()).unwrap();
    c.install_module(&threads(1), CodeTier::Baseline, &[ret("f", 1), call_got("f1", "f")], &[i32_object("d", 10)], &no_host).unwrap();
    c.install(&threads(1), CodeTier::Baseline, &load_got("d1", "d"), &no_host).unwrap();
    assert_eq!((run(&c, "f1"), run(&c, "d1")), (1, 10));
    c.install(&threads(1), CodeTier::Baseline, &ret("f", 2), &no_host).unwrap();
    c.install_data(&threads(1), &i32_object("d", 20), &no_host).unwrap();
    c.install(&threads(1), CodeTier::Baseline, &load_got("d2", "d"), &no_host).unwrap();
    assert_eq!((run(&c, "f1"), run(&c, "d2")), (2, 20));

    let host = |n: &str| (n == "late").then_some(host_seven as extern "C" fn() -> i32 as usize as u64);
    c.install(&threads(1), CodeTier::Baseline, &call_got("a", "late"), &host).unwrap();
    assert_eq!(run(&c, "a"), 7);
    c.install(&threads(1), CodeTier::Baseline, &ret("late", 8), &no_host).unwrap();
    c.install(&threads(1), CodeTier::Baseline, &call_got("b", "late"), &no_host).unwrap();
    assert_eq!(run(&c, "b"), 8);
}

/// 块里经 GOT 取自己定义的函数：换版本后，别的块经同一个 GOT 槽要调到新版本
#[test]
fn got_of_own_function_is_its_stub() {
    let mut c = CodeCache::new(native()).unwrap();
    // 一块两个函数：`f` 在后面，前面的经 GOT 调它
    c.install(&threads(1), CodeTier::Baseline, &call_got_own("caller", "f", 1), &no_host).unwrap();
    assert_eq!(run(&c, "caller"), 1);
    c.install(&threads(1), CodeTier::Baseline, &ret("f", 2), &no_host).unwrap();
    c.install(&threads(1), CodeTier::Baseline, &call_got("other", "f"), &no_host).unwrap();
    assert_eq!((run(&c, "caller"), run(&c, "other")), (2, 2));
}

/// 两块各有同名的局部符号：经 GOT 也各取各的
#[test]
fn locals_of_two_blocks_do_not_share_got() {
    let mut c = CodeCache::new(native()).unwrap();
    c.install_module(&threads(1), CodeTier::Baseline, &[load_got_local("a", "x", 1), load_got_local("b", "x", 2)], &[], &no_host).unwrap();
    assert_eq!((run(&c, "a"), run(&c, "b")), (1, 2));
}

/// 装入失败不留 GOT 槽：之后同名符号从宿主找到时用宿主的地址
#[test]
fn failed_install_leaves_no_got() {
    let mut c = CodeCache::new(native()).unwrap();
    assert!(c.install_module(&threads(1), CodeTier::Baseline, &[load_got("a", "d"), plus_one("b", "missing")], &[i32_object("d", 1)], &no_host).is_err());
    let seven = 7i32;
    let host = |n: &str| (n == "d").then_some(&raw const seven as u64);
    c.install(&threads(1), CodeTier::Baseline, &load_got("a", "d"), &host).unwrap();
    assert_eq!(run(&c, "a"), 7);
}

/// 装入失败后用同一个宿主地址再装：失败那次建的 GOT 槽还没写过内容，不能当成现成的用
#[test]
fn failed_install_leaves_no_unwritten_got() {
    let mut c = CodeCache::new(native()).unwrap();
    let seven = 7i32;
    let host = |n: &str| (n == "d").then_some(&raw const seven as u64);
    assert!(c.install_module(&threads(1), CodeTier::Baseline, &[load_got("a", "d"), plus_one("b", "missing")], &[], &host).is_err());
    c.install(&threads(1), CodeTier::Baseline, &load_got("a", "d"), &host).unwrap();
    assert_eq!(run(&c, "a"), 7);
}

/// 几个线程同时建缓存：代码区与数据区总在够得着的距离内
#[test]
fn caches_created_concurrently() {
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for i in 0..50 {
                    let mut c = CodeCache::new(native()).unwrap();
                    c.install_data(&threads(1), &i32_object("d", i), &no_host).unwrap();
                    c.install(&threads(1), CodeTier::Baseline, &load("load", "d"), &no_host).unwrap();
                    assert_eq!(run(&c, "load"), i);
                }
            });
        }
    });
}

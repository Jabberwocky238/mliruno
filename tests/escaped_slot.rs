//! 栈槽的地址交给别的函数、对方经它写，之后再读：优化不能拿交出去之前的值当现在的值。一个槽交出去多次、之间有分支或循环，
//! 跑不跑优化结果都要一样。装进 JIT 在本机真跑。
#![cfg(any(all(feature = "dialect-x86", target_arch = "x86_64"), all(feature = "dialect-aarch64", target_arch = "aarch64")))]
#![cfg_attr(miri, allow(unused))]

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mliruno::context::{Context, StaticSingleAssignment};
use mliruno::format::dialects::builtin::ModuleOp;
use mliruno::format::Dialects;
use mliruno::format::dialects::{builtin::BuiltinDialect, func::FuncDialect, llvm::LlvmDialect};
use mliruno::pass::{Behaviors, ConstantCopyElim, FunctionAttrs, GlobalValueNumbering, InstCombine, LoopHoist, Mem2Reg, P64, PassCx, PassManager, ScalarReplacementOfAggregates};
use mliruno::target::{ElfObject, ElfWriter, JitEngine, Module, ObjectBuilder};

#[cfg(target_arch = "aarch64")]
use mliruno::{format::dialects::aarch64::Aarch64 as Isa, pass::{Aarch64RegAlloc as Alloc, LlvmToAarch64 as Select}, target::Aarch64 as Arch};
#[cfg(target_arch = "x86_64")]
use mliruno::{format::dialects::x86::X86 as Isa, pass::{LlvmToX86 as Select, X86RegAlloc as Alloc}, target::X86_64 as Arch};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

#[cfg(target_arch = "aarch64")]
fn arch() -> Arch {
    Arch::new()
}

#[cfg(target_arch = "x86_64")]
fn arch() -> Arch {
    Arch
}

/// `*holder` 是槽的地址：槽乘 10 加 1，返回新值
unsafe extern "C" fn bump(holder: *const *mut u64) -> u64 {
    // SAFETY: 编出来的函数传的是装着槽地址的内存，槽在调用期间活着
    unsafe {
        let slot = *holder;
        *slot = (*slot).wrapping_mul(10).wrapping_add(1);
        *slot
    }
}

/// 槽地址存进 %h 交给 @bump
const GIVE: &str = "llvm.store %a, %h : !llvm.ptr, !llvm.ptr\n%rN = llvm.call @bump(%h) : (!llvm.ptr) -> i64\n";

fn give(n: u32) -> String {
    GIVE.replace("%rN", &format!("%r{n}"))
}

/// @f(%v, %n)：槽先写 %v，再走 `body`；@bump 每次返回槽的新值
fn module(body: &str) -> String {
    format!("module {{\nllvm.func @bump(!llvm.ptr) -> i64\nllvm.func @f(%v: i64, %n: i64) -> i64 {{\n%c0 = llvm.mlir.constant(0 : i64) : i64\n%c1 = llvm.mlir.constant(1 : i64) : i64\n%h = llvm.alloca %c1 x !llvm.ptr : (i64) -> !llvm.ptr\n%a = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr\nllvm.store %v, %a : i64, !llvm.ptr\n{body}}}\n}}\n")
}

/// 各组优化；空的那组只选指令和分配寄存器
fn passes(set: usize) -> PassManager<functable::MultiThreadExecutor> {
    let pm = PassManager::new();
    match set {
        0 => pm,
        1 => pm.add(GlobalValueNumbering::<P64>::new()),
        2 => pm.add(FunctionAttrs::new()).add(GlobalValueNumbering::<P64>::new()).add(InstCombine::new()).add(GlobalValueNumbering::<P64>::new()),
        _ => pm
            .add(ScalarReplacementOfAggregates::<P64>::new())
            .add(Mem2Reg::new())
            .add(InstCombine::new())
            .add(ConstantCopyElim::new())
            .add(GlobalValueNumbering::<P64>::new())
            .add(LoopHoist::<P64>::new())
            .add(GlobalValueNumbering::<P64>::new()),
    }
}

fn run(ir: &str, set: usize, v: u64, n: u64) -> u64 {
    let mut ds = Dialects::new();
    ds.add(<Isa>::default());
    ds.add(FuncDialect::all());
    ds.add(BuiltinDialect::all());
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut cfg = ds.parse((&one_thread(), &ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    passes(set).add(Select::new()).add(Alloc::new()).run((&one_thread(), PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let m = ssa.block(ssa.cfg().top()).ops().find(|&o| ssa.op(o).is::<ModuleOp>()).unwrap();
    let body = ssa.region(ssa.op(m).regions()[0]).blocks()[0];
    let b = ObjectBuilder::new();
    let obj = ElfObject::new(ElfWriter::new(arch()), &b, Module::new(&ds, &ctx, &ssa, body));
    let mut jit = JitEngine::new(arch()).unwrap();
    jit.add(&one_thread(), &obj, &|name: &str| (name == "bump").then_some(bump as *const () as u64)).unwrap();
    // SAFETY: 装进去的 f 收两个 i64、返回 i64；@bump 就是上面的 bump
    let f = unsafe { core::mem::transmute::<usize, extern "C" fn(u64, u64) -> u64>(jit.function("f").unwrap().addr() as usize) };
    f(v, n)
}

/// 每组优化都得到 `want`
#[track_caller]
fn check(body: &str, cases: &[(u64, u64, u64)]) {
    let ir = module(body);
    for &(v, n, want) in cases {
        for set in 0..4 {
            assert_eq!(run(&ir, set, v, n), want, "第 {set} 组优化，v = {v}，n = {n}\n{ir}");
        }
    }
}

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_slot_handed_out_again_keeps_what_the_callee_wrote() {
    check(&format!("{}llvm.return %r1 : i64\n", give(1)), &[(0, 0, 1), (7, 0, 71)]);
    check(&format!("{}{}llvm.return %r2 : i64\n", give(1), give(2)), &[(0, 0, 11), (7, 0, 711)]);
    check(&format!("{}{}{}llvm.return %r3 : i64\n", give(1), give(2), give(3)), &[(0, 0, 111), (7, 0, 7111)]);
}

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_slot_handed_out_on_some_paths() {
    // 先交一次，n 非零时再交一次，合流后再交一次
    let twice = format!("{}%c = llvm.icmp \"ne\" %n, %c0 : i64\nllvm.cond_br %c, ^b1, ^b2\n^b1:\n{}llvm.br ^b2\n^b2:\n{}llvm.return %r3 : i64\n", give(1), give(2), give(3));
    check(&twice, &[(7, 0, 711), (7, 1, 7111)]);
    // 两条互斥的路各交一次：每条都看得到最初写的值
    let either = format!("%c = llvm.icmp \"ne\" %n, %c0 : i64\nllvm.cond_br %c, ^b1, ^b2\n^b1:\n{}llvm.return %r1 : i64\n^b2:\n{}%s = llvm.add %r2, %c1 : i64\nllvm.return %s : i64\n", give(1), give(2));
    check(&either, &[(7, 0, 72), (7, 1, 71)]);
}

#[test]
#[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
fn a_slot_handed_out_in_a_loop() {
    let l = format!("llvm.br ^b1(%c0 : i64)\n^b1(%i: i64):\n{}%j = llvm.add %i, %c1 : i64\n%c = llvm.icmp \"ult\" %j, %n : i64\nllvm.cond_br %c, ^b1(%j : i64), ^b2\n^b2:\nllvm.return %r1 : i64\n", give(1));
    check(&l, &[(7, 1, 71), (7, 3, 7111)]);
}

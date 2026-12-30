//! 寄存器分配前后的通用 pass（`pre-regalloc`、`post-ra-forward`、`dead-slot-elim`）都可省：不跑、只跑一部分、重复跑，分配结果都
//! 正确；分配器自己当 pass 跑（老写法）等于按那个目标的次序把几步写全。本机的架构装进 JIT 真跑，与 Rust 算的比；三个架构都查编得出完整的汇编（没有虚拟寄存器）。
#![cfg(all(feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv"))]

use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mliruno::context::{Context, StaticSingleAssignment};
use mliruno::format::dialects::builtin::ModuleOp;
use mliruno::format::dialects::{aarch64::Aarch64, builtin::BuiltinDialect, func::{FuncDialect, FuncOp}, llvm::LlvmDialect, riscv::{Riscv, Rv64}, x86::X86};
use mliruno::format::{Dialect, Dialects};
use mliruno::pass::{Aarch64RegAlloc, Behaviors, DeadSlotElim, LlvmToAarch64, LlvmToRiscv, LlvmToX86, Pass, PassCx, PassManager, PostRaForward, PreRegAlloc, RegAllocOnly, RiscvRegAlloc, X86RegAlloc};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

/// 循环里有调用（许多值跨调用活着，要溢出）、栈上传进来与传出去的实参、局部数组、两条指令才装得出的常量
const IR: &str = r#"module {
  llvm.func @host(i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64
  llvm.func @f(%a: i64, %b: i64, %c: i64, %d: i64, %e: i64, %g: i64, %h: i64, %i: i64, %s0: i64, %s1: i64) -> i64 {
    %zero = llvm.mlir.constant(0 : i64) : i64
    %one = llvm.mlir.constant(1 : i64) : i64
    %three = llvm.mlir.constant(3 : i64) : i64
    %four = llvm.mlir.constant(4 : i64) : i64
    %n = llvm.mlir.constant(9 : i64) : i64
    %magic = llvm.mlir.constant(1311768467463790320 : i64) : i64
    %buf = llvm.alloca %four x i64 : (i64) -> !llvm.ptr
    %p0 = llvm.getelementptr %buf[0] : (!llvm.ptr) -> !llvm.ptr, i64
    %p1 = llvm.getelementptr %buf[1] : (!llvm.ptr) -> !llvm.ptr, i64
    %p2 = llvm.getelementptr %buf[2] : (!llvm.ptr) -> !llvm.ptr, i64
    %p3 = llvm.getelementptr %buf[3] : (!llvm.ptr) -> !llvm.ptr, i64
    llvm.store %a, %p0 : i64, !llvm.ptr
    llvm.store %b, %p1 : i64, !llvm.ptr
    llvm.store %c, %p2 : i64, !llvm.ptr
    llvm.store %d, %p3 : i64, !llvm.ptr
    llvm.br ^head(%zero, %e : i64, i64)
  ^head(%k: i64, %acc: i64):
    %more = llvm.icmp "slt" %k, %n : i64
    llvm.cond_br %more, ^body, ^exit
  ^body:
    %slot = llvm.and %k, %three : i64
    %q = llvm.getelementptr %buf[%slot] : (!llvm.ptr, i64) -> !llvm.ptr, i64
    %old = llvm.load %q : !llvm.ptr -> i64
    %m = llvm.xor %acc, %magic : i64
    %r = llvm.call @host(%m, %old, %a, %b, %g, %h, %i, %s0, %s1, %k) : (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64
    llvm.store %r, %q : i64, !llvm.ptr
    %t = llvm.mul %r, %s1 : i64
    %u = llvm.add %t, %magic : i64
    %next = llvm.sub %u, %c : i64
    %k1 = llvm.add %k, %one : i64
    llvm.br ^head(%k1, %next : i64, i64)
  ^exit:
    %v0 = llvm.load %p0 : !llvm.ptr -> i64
    %v3 = llvm.load %p3 : !llvm.ptr -> i64
    %w = llvm.xor %v0, %v3 : i64
    %x = llvm.add %w, %acc : i64
    %y = llvm.add %x, %d : i64
    llvm.return %y : i64
  }
}
"#;

/// 分配前后跑哪些；`whole` 是只写分配器
const MODES: [&str; 6] = ["alone", "pre", "pre-twice", "post", "all", "whole"];

fn pipeline<A: Pass<functable::MultiThreadExecutor> + 'static>(select: impl Pass<functable::MultiThreadExecutor> + 'static, alloc: impl Fn() -> A, mode: &str) -> PassManager<functable::MultiThreadExecutor>
where
    PreRegAlloc<A>: From<A> + Pass<functable::MultiThreadExecutor>,
    RegAllocOnly<A>: From<A> + Pass<functable::MultiThreadExecutor>,
    PostRaForward<A>: From<A> + Pass<functable::MultiThreadExecutor>,
    DeadSlotElim<A>: From<A> + Pass<functable::MultiThreadExecutor>,
{
    let mut pm = PassManager::new().add(select);
    if mode == "whole" {
        return pm.add(alloc());
    }
    let pre = match mode {
        "pre" | "all" => 1,
        "pre-twice" => 2,
        _ => 0,
    };
    for _ in 0..pre {
        pm = pm.add(PreRegAlloc::from(alloc()));
    }
    pm = pm.add(RegAllocOnly::from(alloc()));
    if matches!(mode, "post" | "all") {
        pm = pm.add(PostRaForward::from(alloc())).add(DeadSlotElim::from(alloc()));
    }
    pm
}

fn x86(mode: &str) -> PassManager<functable::MultiThreadExecutor> {
    pipeline(LlvmToX86::new(), X86RegAlloc::new, mode)
}

fn aarch64(mode: &str) -> PassManager<functable::MultiThreadExecutor> {
    pipeline(LlvmToAarch64::new(), Aarch64RegAlloc::new, mode)
}

fn riscv(mode: &str) -> PassManager<functable::MultiThreadExecutor> {
    pipeline(<LlvmToRiscv>::rv64(), <RiscvRegAlloc>::new, mode)
}

fn dialects(target: impl Dialect + 'static) -> (Dialects, Context) {
    let mut ds = Dialects::new();
    ds.add(target);
    ds.add(FuncDialect::all());
    ds.add(BuiltinDialect::all());
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    (ds, ctx)
}

/// 每种跑法编出的 `f` 的汇编（有虚拟寄存器就打印不出来）
fn asm(target: impl Dialect + 'static, passes: fn(&str) -> PassManager<functable::MultiThreadExecutor>) -> Vec<String> {
    let (ds, ctx) = dialects(target);
    let behaviors = Behaviors::upstream(&ds);
    MODES
        .iter()
        .map(|mode| {
            let mut cfg = ds.parse((&one_thread(), &ctx), IR).unwrap();
            let mut ssa = StaticSingleAssignment::new(&mut cfg);
            passes(mode).run((&one_thread(), PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap_or_else(|e| panic!("{mode}: {e}"));
            let f = ssa.block(ssa.cfg().top()).ops().flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).is::<FuncOp>() && !ssa.region(ssa.op(o).regions()[0]).blocks().is_empty()).unwrap();
            ds.print_asm(&ctx, &ssa, ssa.op(f).regions()[0]).unwrap_or_else(|e| panic!("{mode}: {e}"))
        })
        .collect()
}

#[test]
fn every_target_allocates_with_or_without_them() {
    for (name, out) in [("x86", asm(<X86>::default(), x86)), ("aarch64", asm(Aarch64::default(), aarch64)), ("riscv", asm(Riscv::<Rv64>::default(), riscv))] {
        // 反例：分配前优化不是空转，跑与不跑的代码不同（riscv 上这个函数里没有它能改的）；分配后两步只会删指令
        assert!(name == "riscv" || out[0] != out[1], "{name}");
        assert!(out[3].lines().count() <= out[0].lines().count(), "{name}");
        // 老写法一步不少：x86 是四步写全；aarch64 的转发归 aarch64-post-ra；riscv 只有分配前那步
        match name {
            "x86" => assert_eq!(out[5], out[4]),
            "riscv" => assert_eq!(out[5], out[1]),
            _ => assert!(out[5].lines().count() <= out[1].lines().count() && out[5] != out[0], "{name}"),
        }
    }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod run {
    use super::*;
    use mliruno::target::{ElfObject, ElfWriter, JitEngine, Module, ObjectBuilder};
    #[cfg(target_arch = "aarch64")]
    use {super::aarch64 as passes, Aarch64 as Isa};
    #[cfg(target_arch = "x86_64")]
    use {super::x86 as passes, X86 as Isa};

    #[cfg(target_arch = "aarch64")]
    fn arch() -> mliruno::target::Aarch64 {
        mliruno::target::Aarch64::new()
    }

    #[cfg(target_arch = "x86_64")]
    fn arch() -> mliruno::target::X86_64 {
        mliruno::target::X86_64
    }

    /// 每个实参都进结果；调用前后别的寄存器都可能被它用掉
    #[allow(clippy::too_many_arguments)]
    extern "C" fn host(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, i: i64, j: i64) -> i64 {
        [b, c, d, e, f, g, h, i, j].into_iter().fold(a, |x, y| x.wrapping_mul(1_000_003).wrapping_add(y))
    }

    type F = extern "C" fn(i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64;

    /// 同 IR 里的 `f`
    fn expect([a, b, c, d, e, g, h, i, s0, s1]: [i64; 10]) -> i64 {
        const MAGIC: i64 = 1_311_768_467_463_790_320;
        let (mut buf, mut acc) = ([a, b, c, d], e);
        for k in 0..9 {
            let q = &mut buf[k & 3];
            *q = host(acc ^ MAGIC, *q, a, b, g, h, i, s0, s1, k as i64);
            acc = q.wrapping_mul(s1).wrapping_add(MAGIC).wrapping_sub(c);
        }
        (buf[0] ^ buf[3]).wrapping_add(acc).wrapping_add(d)
    }

    #[test]
    #[cfg_attr(miri, ignore = "执行 JIT 出的机器码，Miri 不支持")]
    fn same_result_in_every_mode() {
        let (ds, ctx) = dialects(<Isa>::default());
        let behaviors = Behaviors::upstream(&ds);
        for mode in MODES {
            let mut cfg = ds.parse((&one_thread(), &ctx), IR).unwrap();
            let mut ssa = StaticSingleAssignment::new(&mut cfg);
            passes(mode).run((&one_thread(), PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap_or_else(|e| panic!("{mode}: {e}"));
            let module = ssa.block(ssa.cfg().top()).ops().find(|&o| ssa.op(o).is::<ModuleOp>()).unwrap();
            let body = ssa.region(ssa.op(module).regions()[0]).blocks()[0];
            let b = ObjectBuilder::new();
            let obj = ElfObject::new(ElfWriter::new(arch()), &b, Module::new(&ds, &ctx, &ssa, body));
            let mut jit = JitEngine::new(arch()).unwrap();
            jit.add(&one_thread(), &obj, &|n: &str| (n == "host").then_some(host as *const () as u64)).unwrap();
            // SAFETY: 装进去的 f 就是这个签名
            let f = unsafe { core::mem::transmute::<usize, F>(jit.function("f").unwrap().addr() as usize) };
            for x in [[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], [-1, i64::MAX, 0, i64::MIN, 77, -5, 1 << 40, 3, -9, 65537]] {
                let [a, b, c, d, e, g, h, i, s0, s1] = x;
                assert_eq!(f(a, b, c, d, e, g, h, i, s0, s1), expect(x), "{mode} {x:?}");
            }
        }
    }
}

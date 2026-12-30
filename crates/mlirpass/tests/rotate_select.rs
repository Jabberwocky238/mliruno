//! 循环移位（两个操作数相同的 `fshl` / `fshr`）在 x86 上选成一条 `rol` / `ror`。
#![cfg(feature = "dialect-x86")]

use mlircontext::StaticSingleAssignment;
use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mlircontext::Context;
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, LlvmToX86, PassCx, PassManager};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

/// 选完指令后 `rol` / `ror` 与 `or` 各几条
fn select(op: &str, w: u32, second: &str, fixed: bool) -> (usize, usize) {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    ds.add(mlirformat::dialects::x86::X86::<mlirformat::dialects::x86::Bits64>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = one_thread();
    let (k, n) = if fixed { (format!("%k = llvm.mlir.constant(5 : i{w}) : i{w}\n"), "%k") } else { (String::new(), "%n") };
    let ir = format!("module {{\nllvm.func @f(%a: i{w}, %b: i{w}, %n: i{w}) -> i{w} {{\n{k}%r = llvm.intr.{op}(%a, {second}, {n}) : (i{w}, i{w}, i{w}) -> i{w}\nllvm.return %r : i{w}\n}}\n}}\n");
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToX86::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let out = ds.print((&exec, &ctx), &ssa, false);
    (out.matches("x86.rol_").count() + out.matches("x86.ror_").count(), out.matches("x86.or_").count())
}

/// 32、64 位，常量与可变位移都是一条
#[test]
fn rotates_are_one_instruction() {
    for op in ["fshl", "fshr"] {
        for w in [32, 64] {
            for fixed in [true, false] {
                assert_eq!(select(op, w, "%a", fixed), (1, 0), "{op} i{w}，常量位移 {fixed}");
            }
        }
    }
}

/// 反例：两个操作数不同不是循环移位；8、16 位仍是两次移位或起来
#[test]
fn other_funnel_shifts_are_not_rotates() {
    for op in ["fshl", "fshr"] {
        for (w, second) in [(32, "%b"), (64, "%b"), (8, "%a"), (16, "%a")] {
            assert_eq!(select(op, w, second, true), (0, 1), "{op} i{w} {second}");
        }
    }
}

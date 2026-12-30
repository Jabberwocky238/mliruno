//! 装进 64 位寄存器的非负小常数用 32 位形式 `mov r32, imm32`（5 字节），不用 7 字节的 `mov r64, imm32`。
#![cfg(feature = "dialect-x86")]

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::dialects::{func::FuncOp, x86::X86};
use mlirformat::{Dialects, dialect};
use mlirpass::{Behaviors, LlvmToX86, PassCx, PassManager, X86ExtElim, X86RegAlloc, X86Sched};

/// 返回 `i64` 常量 `k` 的函数，经寄存器分配后的汇编
fn ret_const(k: i64) -> String {
    let ir = format!("module {{\n  llvm.func @f() -> i64 {{\n  %k = llvm.mlir.constant({k} : i64) : i64\n  llvm.return %k : i64\n  }}\n}}\n");
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    ds.add(<X86>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToX86::new()).add(X86ExtElim::new()).add(X86Sched::new()).add(X86RegAlloc::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let f = ssa.block(ssa.cfg().top()).ops().flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).is::<FuncOp>()).unwrap();
    ds.print_asm(&ctx, &ssa, ssa.op(f).regions()[0]).unwrap()
}

/// 正例：0 到 2^31 - 1 写 32 位寄存器（高 32 位由处理器清零）
#[test]
fn small_constants_use_the_32_bit_form() {
    for k in [0, 5, i64::from(i32::MAX)] {
        let out = ret_const(k);
        assert!(out.contains(&format!("mov eax, {k}")) && !out.contains("rax"), "{k}: {out}");
    }
}

/// 反例：负数要符号扩展、2^31 以上放不进，仍按 64 位装
#[test]
fn other_constants_keep_the_64_bit_form() {
    for k in [-1, i64::from(i32::MAX) + 1, 1 << 40] {
        let out = ret_const(k);
        assert!(out.contains("rax") && !out.contains("eax"), "{k}: {out}");
    }
}

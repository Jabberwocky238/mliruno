//! 放不进 `i64` 的 i128 常量（存成 `WideInt`）在三种架构上都能选出指令，高、低 64 位各装各的。
#![cfg(all(feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv"))]

use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::dialects::{aarch64::Aarch64, func::FuncOp, riscv::{Riscv, Rv64}, x86::X86};
use mlirformat::{Dialects, dialect};
use mlirpass::{Aarch64RegAlloc, Behaviors, LlvmToAarch64, LlvmToRiscv, LlvmToX86, PassCx, PassManager, RiscvRegAlloc, X86RegAlloc};

fn asm(k: i128, target: impl FnOnce(&mut Dialects), pm: PassManager<functable::MultiThreadExecutor>) -> String {
    let ir = format!("module {{\n  llvm.func @f() -> i128 {{\n  %k = llvm.mlir.constant({k} : i128) : i128\n  llvm.return %k : i128\n  }}\n}}\n");
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    target(&mut ds);
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    pm.run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let f = ssa.block(ssa.cfg().top()).ops().flat_map(|o| ssa.op(o).preorder().collect::<Vec<_>>()).find(|&o| ssa.op(o).is::<FuncOp>()).unwrap();
    ds.print_asm(&ctx, &ssa, ssa.op(f).regions()[0]).unwrap()
}

/// 三种架构的汇编
fn all(k: i128) -> [String; 3] {
    [
        asm(k, |ds| ds.add(<X86>::default()), PassManager::new().add(LlvmToX86::new()).add(X86RegAlloc::new())),
        asm(k, |ds| ds.add(Aarch64::default()), PassManager::new().add(LlvmToAarch64::new()).add(Aarch64RegAlloc::new())),
        asm(k, |ds| ds.add(Riscv::<Rv64>::default()), PassManager::new().add(LlvmToRiscv::<Rv64>::new()).add(RiscvRegAlloc::<Rv64>::new())),
    ]
}

/// 立即数 `n` 作为一个完整的数出现
fn has(out: &str, n: i64) -> bool {
    out.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).any(|w| w == n.to_string() || w == format!("{n:#x}"))
}

/// 正例：高半 7、低半 9，两半都装出来
#[test]
fn both_halves_are_materialized() {
    for out in all((7 << 64) | 9) {
        assert!(has(&out, 7) && has(&out, 9), "{out}");
    }
}

/// 反例：放得进 `i64` 的，高半是符号，不能把低半抄一份过去
#[test]
fn small_values_extend_the_sign() {
    for out in all(9) {
        assert_eq!(out.matches('9').count(), 1, "{out}");
        assert!(!has(&out, 7), "{out}");
    }
}

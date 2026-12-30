//! 返回的聚合里没填过的字段不占指令：不清零、不拷贝，返回指令也不读那个寄存器
#![cfg(all(feature = "dialect-aarch64", feature = "dialect-x86", feature = "dialect-riscv"))]

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::dialects::{aarch64::Aarch64, riscv::{Riscv, Rv64}, x86::{Bits64, X86}};
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, LlvmToAarch64, LlvmToRiscv, LlvmToX86, Pass, PassCx, PassManager};

/// 选完指令后函数体里的 op 数
fn select(pass: impl Pass<functable::MultiThreadExecutor> + 'static, body: &str) -> usize {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    ds.add(Aarch64::default());
    ds.add(X86::<Bits64>::default());
    ds.add(Riscv::<Rv64>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let ir = format!("llvm.func @f(%a: i64) -> !llvm.struct<(i64, i64)> {{\n  %u = llvm.mlir.undef : !llvm.struct<(i64, i64)>\n{body}\n}}\n");
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(pass).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    let func = ssa.block(ssa.cfg().top()).ops().next().unwrap();
    let entry = ssa.region(ssa.op(func).regions()[0]).blocks()[0];
    ssa.block(entry).ops().count()
}

#[test]
fn a_field_never_filled_costs_nothing() {
    let whole = "  llvm.return %u : !llvm.struct<(i64, i64)>";
    let one = |i: u32| format!("  %x = llvm.insertvalue %a, %u[{i}] : !llvm.struct<(i64, i64)>\n  llvm.return %x : !llvm.struct<(i64, i64)>");
    let both = "  %x = llvm.insertvalue %a, %u[0] : !llvm.struct<(i64, i64)>\n  %y = llvm.insertvalue %a, %x[1] : !llvm.struct<(i64, i64)>\n  llvm.return %y : !llvm.struct<(i64, i64)>";
    let cases = |select: &dyn Fn(&str) -> usize| [whole, &one(0), &one(1), both].map(select);
    // 都不填时只有返回；全填比只填一个恰好多一条拷贝
    for got in [cases(&|b| select(LlvmToAarch64::new(), b)), cases(&|b| select(LlvmToX86::new(), b)), cases(&|b| select(LlvmToRiscv::new(), b))] {
        let one = got[1];
        assert_eq!(got, [1, one, one, one + 1]);
    }
}

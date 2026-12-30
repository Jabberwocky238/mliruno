//! `llvm-sroa` 的预拆分：宽整数的读与写之间不写内存时换成复制（放在写处）；中间有会写内存的 op 时不能换，否则读到改过的值。

use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::{Dialects, dialect};
use mlirpass::{Behaviors, PassCx, PassManager, ScalarReplacementOfAggregates};

/// 槽先按两个 i64 写、再整块读成 i128，隔着 `between` 写到 `%out`：跑完整块读还在不在
fn wide_load_stays(between: &str) -> bool {
    let ir = format!(
        "llvm.func @g()\nllvm.func @f(%x: i64, %y: i64, %out: !llvm.ptr) {{\n  %c = llvm.mlir.constant(1 : i64) : i64\n  %s = llvm.alloca %c x !llvm.array<2 x i64> : (i64) -> !llvm.ptr\n  %h = llvm.getelementptr %s[8] : (!llvm.ptr) -> !llvm.ptr, i8\n  llvm.store %x, %s : i64, !llvm.ptr\n  llvm.store %y, %h : i64, !llvm.ptr\n  %v = llvm.load %s : !llvm.ptr -> i128\n{between}\n  llvm.store %v, %out : i128, !llvm.ptr\n  llvm.return\n}}\n"
    );
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(ScalarReplacementOfAggregates::<mlirpass::P64>::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false).contains("-> i128")
}

/// 正例：中间什么都没有，或只有纯运算与普通的读
#[test]
fn splits_when_nothing_writes_between() {
    for between in ["", "  %t = llvm.add %x, %y : i64", "  %t = llvm.load %out : !llvm.ptr -> i64"] {
        assert!(!wide_load_stays(between), "{between}");
    }
}

/// 反例：中间的 op 改了源槽（或可能改）
#[test]
fn keeps_the_load_across_a_write() {
    for between in [
        "  llvm.store %y, %s : i64, !llvm.ptr",
        "  llvm.call @g() : () -> ()",
        "  %o = llvm.atomicrmw add %s, %y monotonic : !llvm.ptr, i64",
        "  %o = llvm.cmpxchg %s, %x, %y monotonic monotonic : !llvm.ptr, i64",
        "  llvm.fence seq_cst",
        "  llvm.inline_asm has_side_effects \"str $1, [$0]\", \"r,r,~{memory}\" %s, %y : (!llvm.ptr, i64) -> ()",
    ] {
        assert!(wide_load_stays(between), "{between}");
    }
}

//! `llvm.getelementptr` 的折叠与它的预判（`Fold::may_fold`）：能折的折掉，折不动的原样留着。
//! 测试构建里预判答否时照旧折一遍，折动了就断言（见 `FoldHandler::fold_or_in_place`）。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::{Dialects, dialect};
use mlirpass::{Behaviors, Canonicalize, PassCx, PassManager};

/// 函数里只有 `%r = llvm.getelementptr %p[下标]`，跑 canonicalize 后的打印结果
fn canon(index: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let ty = if index.starts_with('%') { "(!llvm.ptr, i64)" } else { "(!llvm.ptr)" };
    let ir = format!(
        "llvm.func @f(%p: !llvm.ptr, %i: i64) -> !llvm.ptr {{\n  %z = llvm.mlir.constant(0 : i64) : i64\n  %k = llvm.mlir.constant(3 : i64) : i64\n  %r = llvm.getelementptr %p[{index}] : {ty} -> !llvm.ptr, i32\n  llvm.return %r : !llvm.ptr\n}}\n"
    );
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(Canonicalize::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false)
}

#[test]
fn zero_index_is_the_base() {
    for index in ["0", "%z"] {
        let out = canon(index);
        assert!(!out.contains("getelementptr") && out.contains("llvm.return %arg0"), "{index}：{out}");
    }
}

#[test]
fn constant_operand_becomes_static_index() {
    let out = canon("%k");
    assert!(out.contains("getelementptr %arg0[3]"), "{out}");
}

#[test]
fn nonzero_or_unknown_index_stays() {
    assert!(canon("1").contains("getelementptr %arg0[1]"), "{}", canon("1"));
    assert!(canon("%i").contains("getelementptr %arg0[%arg1]"), "{}", canon("%i"));
}

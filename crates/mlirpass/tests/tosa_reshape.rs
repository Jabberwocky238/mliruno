//! `tosa.reshape` → tensor：输入有动态维时不拿动态维的标记值去算元素总数；都是静态的才算 `-1` 那一维。

use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::{Dialects, dialect};
use mlirpass::{Behaviors, PassManager, TosaToTensor};

/// `from` 按 `shape` 改形状成 `to`，转换后的 IR
fn reshape(from: &str, shape: &str, rank: usize, to: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Tosa));
    ds.add(dialect!(Tensor));
    ds.add(dialect!(Arith));
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let ir = format!("module {{\nfunc.func @f(%a: tensor<{from}xf32>) -> tensor<{to}xf32> {{\n%s = tosa.const_shape {{ values = dense<{shape}> : tensor<{rank}xindex> }} : () -> !tosa.shape<{rank}>\n%0 = tosa.reshape %a, %s : (tensor<{from}xf32>, !tosa.shape<{rank}>) -> tensor<{to}xf32>\nreturn %0 : tensor<{to}xf32>\n}}\n}}\n");
    let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(TosaToTensor::default()).run(&exec, &ds, &behaviors, &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false)
}

/// 输入有动态维：`-1` 那一维仍是动态的，运行时用总数除以其余各维
#[test]
fn dynamic_input_divides_at_run_time() {
    let out = reshape("2x?x?", "[2, -1, 4]", 3, "2x?x4");
    assert!(out.contains("arith.constant 8 : index") && out.contains("arith.divsi"), "{out}");
    assert!(out.contains("into tensor<2x?x4xf32>"), "{out}");
}

/// 都是静态的：编译期就算出来，不留除法
#[test]
fn static_input_is_solved_at_compile_time() {
    let out = reshape("6x4", "[2, -1, 4]", 3, "2x3x4");
    assert!(out.contains("into tensor<2x3x4xf32>") && !out.contains("arith.divsi"), "{out}");
}

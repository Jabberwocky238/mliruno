//! trait 位 IsIsolatedFromAbove：经 cse 检验——与外隔离的 region 里不复用外面算过的值。每个用例一个检验点。

use mlirpass::CommonSubexpressionElimination;

use crate::run;

/// 外面和 `op` 的 region 里各有一个 `arith.constant 7`
fn cse(op: &str) -> String {
    let src = format!("func.func @f() -> i32 {{\n  %c = arith.constant 7 : i32\n  {op} {{\n    %d = arith.constant 7 : i32\n    %e = test.load %d : i32\n  }}\n  return %c : i32\n}}\n");
    run(CommonSubexpressionElimination::new(), &src)
}

#[test]
fn isolated_region_keeps_own_value() {
    let out = cse("test.isolated");
    assert_eq!(out.matches("arith.constant 7").count(), 2, "{out}");
}

#[test]
fn non_isolated_region_reuses_outer_value() {
    let out = cse("test.exec");
    assert_eq!(out.matches("arith.constant 7").count(), 1, "{out}");
}

//! trait 位 IsTerminator：经 cse 检验——终结符不合并（即使无副作用、操作数相同）。每个用例一个检验点。

use mlirpass::CommonSubexpressionElimination;

use crate::run;

fn cse(op: &str) -> String {
    let src = format!("func.func @f(%x: i32) -> (i32, i32) {{\n  %0 = {op} %x : i32\n  %1 = {op} %x : i32\n  return %0, %1 : i32, i32\n}}\n");
    run(CommonSubexpressionElimination::new(), &src)
}

#[test]
fn terminator_not_merged() {
    let out = cse("test.term");
    assert_eq!(out.matches("test.term").count(), 2, "{out}");
}

#[test]
fn non_terminator_merged() {
    let out = cse("test.copy");
    assert_eq!(out.matches("test.copy").count(), 1, "{out}");
}

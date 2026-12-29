//! cf 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/ControlFlow/invalid.mlir`、`IR/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, cf, func};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(cf::CfDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let mut cfg = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
    let id = ssa.op(top).preorder().find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn successor_operands() {
    err::<cf::Br>(
        "func.func @f(%a: i17, %b: i1) {\n  cf.br ^bb1(%a, %b : i17, i1)\n^bb1(%x: i17):\n  return\n}",
        "branch has 2 operands for successor #0, but target block has 1",
    );
    err::<cf::Br>("func.func @f(%a: i1) {\n  cf.br ^bb1(%a : i1)\n^bb1(%x: i32):\n  return\n}", "type mismatch for bb argument #0 of successor #0");
    err::<cf::CondBr>(
        "func.func @f(%c: i1, %a: i32) {\n  cf.cond_br %c, ^bb1, ^bb2(%a : i32)\n^bb1:\n  return\n^bb2:\n  return\n}",
        "branch has 1 operands for successor #1, but target block has 0",
    );
    assert_eq!(verify::<cf::Br>("func.func @f(%a: i32) {\n  cf.br ^bb1(%a : i32)\n^bb1(%x: i32):\n  return\n}"), Ok(()));
}

#[test]
fn branch_weights() {
    err::<cf::CondBr>(
        "func.func @f(%c: i1) {\n  cf.cond_br %c weights([100]), ^bb1, ^bb2\n^bb1:\n  return\n^bb2:\n  return\n}",
        "expects number of branch weights to match number of successors: 1 vs 2",
    );
    err::<cf::CondBr>("func.func @f(%c: i1) {\n  cf.cond_br %c weights([0, 0]), ^bb1, ^bb2\n^bb1:\n  return\n^bb2:\n  return\n}", "branch weights cannot all be zero");
    assert_eq!(verify::<cf::CondBr>("func.func @f(%c: i1) {\n  cf.cond_br %c weights([1, 3]), ^bb1, ^bb2\n^bb1:\n  return\n^bb2:\n  return\n}"), Ok(()));
}

#[test]
fn condition_is_i1() {
    err::<cf::Assert>("func.func @f(%a: i32) {\n  \"cf.assert\"(%a) <{msg = \"m\"}> : (i32) -> ()\n  return\n}", "operand #0 must be 1-bit signless integer, but got 'i32'");
}

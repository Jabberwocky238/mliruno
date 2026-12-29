//! shape 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Shape/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, shape};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(shape::ShapeDialect::all());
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

const SIZE: &str = "if at least one of the operands can hold error values then the result must be of type `size` to propagate them";
const SHAPE: &str = "if at least one of the operands can hold error values then the result must be of type `shape` to propagate them";

#[test]
fn error_propagation() {
    err::<shape::RankOp>("func.func @f(%a: !shape.shape) { %0 = shape.rank %a : !shape.shape -> index  return }", SIZE);
    err::<shape::MulOp>("func.func @f(%a: !shape.size, %b: index) { %0 = shape.mul %a, %b : !shape.size, index -> index  return }", SIZE);
    err::<shape::AddOp>("func.func @f(%a: !shape.size, %b: index) { %0 = shape.add %a, %b : !shape.size, index -> index  return }", SIZE);
    err::<shape::NumElementsOp>("func.func @f(%a: !shape.shape) { %0 = shape.num_elements %a : !shape.shape -> index  return }", SIZE);
    err::<shape::ShapeOfOp>("func.func @f(%a: !shape.value_shape) { %0 = shape.shape_of %a : !shape.value_shape -> tensor<?xindex>  return }", SHAPE);
    err::<shape::BroadcastOp>("func.func @f(%a: !shape.shape, %b: tensor<?xindex>) { %0 = shape.broadcast %a, %b : !shape.shape, tensor<?xindex> -> tensor<?xindex>  return }", SHAPE);
    assert_eq!(verify::<shape::AddOp>("func.func @f(%a: index, %b: index) { %0 = shape.add %a, %b : index, index -> index  return }"), Ok(()));
    assert_eq!(verify::<shape::RankOp>("func.func @f(%a: !shape.shape) { %0 = shape.rank %a : !shape.shape -> !shape.size  return }"), Ok(()));
}

#[test]
fn operand_counts() {
    err::<shape::AssumingAllOp>("func.func @f() { %0 = shape.assuming_all  return }", "no operands specified");
    err::<shape::CstrBroadcastableOp>("func.func @f(%a: !shape.shape) { %0 = shape.cstr_broadcastable %a : !shape.shape  return }", "required at least 2 input shapes");
    // 结果类型由格式里省掉的 !shape.witness 补上（同上游可推出的结果类型），合法的不报类型错
    assert_eq!(verify::<shape::AssumingAllOp>("func.func @f() { %w = shape.const_witness true  %0 = shape.assuming_all %w  return }"), Ok(()));
    assert_eq!(verify::<shape::CstrEqOp>("func.func @f(%a: !shape.shape, %b: !shape.shape) { %0 = shape.cstr_eq %a, %b : !shape.shape, !shape.shape  return }"), Ok(()));
}

#[test]
fn yield_matches_parent() {
    err::<shape::YieldOp>(
        "func.func @f(%s: !shape.shape, %i: !shape.size) { %0 = shape.reduce(%s, %i) : !shape.shape -> !shape.size { ^bb0(%k: index, %e: !shape.size, %a: !shape.size): shape.yield %e, %a : !shape.size, !shape.size }  return }",
        "number of operands does not match number of results of its parent",
    );
    err::<shape::YieldOp>(
        "func.func @f(%s: !shape.shape, %i: !shape.size) { %0 = shape.reduce(%s, %i) : !shape.shape -> !shape.size { ^bb0(%k: index, %e: !shape.size, %a: !shape.size): %c = arith.constant 1 : index  shape.yield %c : index }  return }",
        "types mismatch between yield op and its parent",
    );
}

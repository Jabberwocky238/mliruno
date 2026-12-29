//! index 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Index/index-errors.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{builtin, func, index};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(index::IndexDialect::all());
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
fn casts() {
    err::<index::CastSOp>("func.func @f(%a: index) { %0 = index.casts %a : index to index  return }", "operand type 'index' and result type 'index' are cast incompatible");
    err::<index::CastSOp>("func.func @f(%a: i64) { %0 = index.casts %a : i64 to i64  return }", "are cast incompatible");
    err::<index::CastUOp>("func.func @f(%a: index) { %0 = index.castu %a : index to index  return }", "are cast incompatible");
    err::<index::CastUOp>("func.func @f(%a: f32) { %0 = index.castu %a : f32 to index  return }", "operand #0 must be integer or index, but got 'f32'");
    assert_eq!(verify::<index::CastSOp>("func.func @f(%a: i64) { %0 = index.casts %a : i64 to index  return }"), Ok(()));
}

#[test]
fn constants() {
    assert_eq!(verify::<index::ConstantOp>("func.func @f() { %0 = index.constant 5  return }"), Ok(()));
    assert_eq!(verify::<index::BoolConstantOp>("func.func @f() { %0 = index.bool.constant true  return }"), Ok(()));
}

//! complex 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Complex/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{builtin, complex, func};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(complex::ComplexDialect::all());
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
fn constant_and_bitcast() {
    err::<complex::ConstantOp>("func.func @f() { %0 = complex.constant [1.0 : f32] : complex<f32>  return }", "requires 'value' to be a complex constant, represented as array of two values");
    err::<complex::ConstantOp>(
        "func.func @f() { %0 = complex.constant [1.0 : f32, -1.0 : f32] : complex<f64>  return }",
        "requires attribute's element types ('f32', 'f32') to match the element type of the op's return type ('f64')",
    );
    err::<complex::ConstantOp>(
        "func.func @f() { %0 = complex.constant [1.0 : f32, -1.0 : f64] : complex<f64>  return }",
        "requires attribute's element types ('f32', 'f64') to match the element type of the op's return type ('f64')",
    );
    err::<complex::BitcastOp>("func.func @f(%a: i64) { %0 = complex.bitcast %a : i64 to f64  return }", "requires that either input or output has a complex type");
    err::<complex::BitcastOp>("func.func @f(%a: complex<f32>) { %0 = complex.bitcast %a : complex<f32> to i32  return }", "casting bitwidths do not match");
    assert_eq!(verify::<complex::BitcastOp>("func.func @f(%a: complex<f32>) { %0 = complex.bitcast %a : complex<f32> to i64  return }"), Ok(()));
    assert_eq!(verify::<complex::ConstantOp>("func.func @f() { %0 = complex.constant [1.0 : f32, 2.0 : f32] : complex<f32>  return }"), Ok(()));
}

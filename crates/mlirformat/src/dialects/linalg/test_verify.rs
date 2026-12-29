//! linalg 非结构化 op 的约束（index、yield、softmax、unpack、winograd）：报错文字同上游 `Dialect/Linalg/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{builtin, func, linalg, tensor};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(tensor::TensorDialect::all());
    d.add(linalg::LinalgDialect::all());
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

/// 只有一个输出、零个循环的 linalg.generic，函数体是 `inner`
fn generic(inner: &str) -> String {
    format!("func.func @f(%arg0: memref<f32>, %b: i1) {{\n  linalg.generic {{indexing_maps = [affine_map<() -> ()>], iterator_types = []}} outs(%arg0 : memref<f32>) {{\n  ^bb0(%x: f32):\n    {inner}\n  }}\n  return\n}}")
}

#[test]
fn index_and_yield() {
    err::<linalg::IndexOp>("func.func @f() {\n  %0 = linalg.index 0 : index\n  return\n}", "expected parent op with LinalgOp interface");
    err::<linalg::IndexOp>(&generic("%i = linalg.index 2 : index\n    linalg.yield %x : f32"), "expected dim (2) to be lower than the number of loops (0) of the enclosing LinalgOp");
    err::<linalg::IndexOp>(&generic("%i = linalg.index -1 : index\n    linalg.yield %x : f32"), "attribute 'dim' failed to satisfy constraint: 64-bit signless integer attribute whose minimum value is 0");
    err::<linalg::Yield>(&generic("linalg.yield"), "expected number of yield values (0) to match the number of inits / outs operands of the enclosing LinalgOp (1)");
    err::<linalg::Yield>(&generic("linalg.yield %b : i1"), "type of yield operand 1 ('i1') doesn't match the element type of the enclosing linalg.generic op ('f32')");
    assert_eq!(verify::<linalg::Yield>(&generic("linalg.yield %x : f32")), Ok(()));
}

#[test]
fn softmax_and_winograd() {
    err::<linalg::SoftmaxOp>(
        "func.func @f(%a: tensor<2x16x32xf32>, %o: tensor<2x16xf32>) {\n  %1 = linalg.softmax dimension(2) ins(%a : tensor<2x16x32xf32>) outs(%o : tensor<2x16xf32>) -> tensor<2x16xf32>\n  return\n}",
        "incompatible output shape",
    );
    err::<linalg::WinogradFilterTransformOp>(
        "func.func @f(%a: tensor<2x4x3x5xf32>, %o: tensor<6x6x5x2xf32>) {\n  %0 = linalg.winograd_filter_transform fmr(F_4_3) ins(%a : tensor<2x4x3x5xf32>) outs(%o : tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32>\n  return\n}",
        "expect filter height either equals to r or 1",
    );
    err::<linalg::WinogradOutputTransformOp>(
        "func.func @f(%a: tensor<5x6x3x3x2x2xf32>, %o: tensor<2x12x12x2xf32>) {\n  %0 = linalg.winograd_output_transform fmr(F_4_3) ins(%a : tensor<5x6x3x3x2x2xf32>) outs(%o : tensor<2x12x12x2xf32>) -> tensor<2x12x12x2xf32>\n  return\n}",
        "expect input height equals to input tile size",
    );
    assert_eq!(
        verify::<linalg::WinogradFilterTransformOp>(
            "func.func @f(%a: tensor<2x3x3x5xf32>, %o: tensor<6x6x5x2xf32>) {\n  %0 = linalg.winograd_filter_transform fmr(F_4_3) ins(%a : tensor<2x3x3x5xf32>) outs(%o : tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32>\n  return\n}"
        ),
        Ok(())
    );
}

//! linalg 命名 op 的结构化 op 公共校验（`structured.rs`，宏统一生成）：用例同 unotest `verify/linalg/*/mixed-semantics-bad.uno`
use mlircontext::{Context, Op};

use crate::dialects::{builtin, func, linalg};
use crate::{Dialects, IRVerify, SsaCfg};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(linalg::LinalgDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: for<'a> Op<'a> + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let ssa: SsaCfg<'_> = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let top = ssa.block(ssa.top()).ops().next().expect("有顶层 op");
    let id = ssa.op(top).preorder().find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id)
}

fn err<T: for<'a> Op<'a> + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn mixed_matmul() {
    err::<linalg::Matmul>(r#"func.func @f(%a0: tensor<?x?xf32>, %a1: memref<?x?xf32>, %a2: memref<?x?xf32>) {
  linalg.matmul ins(%a0, %a1 : tensor<?x?xf32>, memref<?x?xf32>) outs(%a2 : memref<?x?xf32>)
  return
}"#, "expected to have pure tensor or buffer semantics");
}

#[test]
fn mixed_add() {
    err::<linalg::Add>(r#"func.func @f(%a0: tensor<128x128xf32>, %a1: tensor<128x128xf32>, %a2: memref<128x128xf32>) {
  linalg.add ins(%a0, %a1 : tensor<128x128xf32>, tensor<128x128xf32>) outs(%a2 : memref<128x128xf32>)
  return
}"#, "expected to have pure tensor or buffer semantics");
}

#[test]
fn mixed_exp() {
    err::<linalg::Exp>(r#"func.func @f(%a0: tensor<7x14x21xf32>, %a1: memref<7x14x21xf32>) {
  linalg.exp ins(%a0 : tensor<7x14x21xf32>) outs(%a1 : memref<7x14x21xf32>)
  return
}"#, "expected to have pure tensor or buffer semantics");
}

#[test]
fn mixed_pooling_nhwc_max() {
    err::<linalg::PoolingNhwcMax>(r#"func.func @f(%a0: tensor<1x4x16x1xf32>, %a1: tensor<2x2xf32>, %a2: memref<1x2x4x1xf32>) {
  linalg.pooling_nhwc_max {dilations = dense<[1, 2]> : tensor<2xi64>, strides = dense<[2, 4]> : tensor<2xi64>} ins(%a0, %a1 : tensor<1x4x16x1xf32>, tensor<2x2xf32>) outs(%a2 : memref<1x2x4x1xf32>)
  return
}"#, "expected to have pure tensor or buffer semantics");
}

#[test]
fn shape_add() {
    err::<linalg::Add>(r#"func.func @f(%a0: tensor<128x128xf32>, %a1: tensor<128x128xf32>, %a2: tensor<129x128xf32>) {
  %r = linalg.add ins(%a0, %a1 : tensor<128x128xf32>, tensor<128x128xf32>) outs(%a2 : tensor<129x128xf32>) -> tensor<129x128xf32>
  return
}"#, r#"inferred input/output operand #2 has shape's dimension #0 to be 128, but found 129"#);
}

#[test]
fn shape_exp() {
    err::<linalg::Exp>(r#"func.func @f(%a0: memref<7x14x21xf32>, %a1: memref<8x14x21xf32>) {
  linalg.exp ins(%a0 : memref<7x14x21xf32>) outs(%a1 : memref<8x14x21xf32>)
  return
}"#, r#"inferred input/output operand #1 has shape's dimension #0 to be 7, but found 8"#);
}

#[test]
fn shape_pooling_nhwc_max() {
    err::<linalg::PoolingNhwcMax>(r#"func.func @f(%a0: tensor<1x4x16x1xf32>, %a1: tensor<2x2xf32>, %a2: tensor<2x2x4x1xf32>) {
  %r = linalg.pooling_nhwc_max {dilations = dense<[1, 2]> : tensor<2xi64>, strides = dense<[2, 4]> : tensor<2xi64>} ins(%a0, %a1 : tensor<1x4x16x1xf32>, tensor<2x2xf32>) outs(%a2 : tensor<2x2x4x1xf32>) -> tensor<2x2x4x1xf32>
  return
}"#, r#"inferred input/output operand #2 has shape's dimension #0 to be 1, but found 2"#);
}

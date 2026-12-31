//! linalg 命名 op 的结构化 op 公共校验（`structured.rs`，宏统一生成）：用例同 unotest `verify/linalg/*/mixed-semantics-bad.uno`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{builtin, func, linalg};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(linalg::LinalgDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse: {e}"));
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

/// 秩也不对时先报混用，再比对 maps
#[test]
fn mixed_before_rank() {
    err::<linalg::FillRng2d>(r#"func.func @f(%a: f64, %b: tensor<4xf64>, %s: i32, %o: memref<16x32xf32>) {
  linalg.fill_rng_2d ins(%a, %b, %s : f64, tensor<4xf64>, i32) outs(%o : memref<16x32xf32>)
  return
}"#, "expected to have pure tensor or buffer semantics");
    err::<linalg::FillRng2d>(r#"func.func @f(%a: f64, %b: memref<4xf64>, %s: i32, %o: memref<16x32xf32>) {
  linalg.fill_rng_2d ins(%a, %b, %s : f64, memref<4xf64>, i32) outs(%o : memref<16x32xf32>)
  return
}"#, "to match the result rank of indexing_map");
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

#[test]
fn matmul_maps_00() {
    err::<linalg::Matmul>(r#"func.func @invalid_matmul_dim_a(%arg0: memref<5x5xf32>, %arg1: memref<5x5xf32>, %arg2: memref<5x5xf32>) {
  linalg.matmul indexing_maps = [
                       affine_map<(d0, d1, d2) -> (d1, d2)>,
                       affine_map<(d0, d1, d2) -> (d2, d1)>,
                       affine_map<(d0, d1, d2) -> (d0, d1)>
                     ]
                     ins(%arg0, %arg1 : memref<5x5xf32>, memref<5x5xf32>) outs(%arg2: memref<5x5xf32>)
  return
}"#, r#"Unexpected dim expression in map result"#);
}

#[test]
fn matmul_maps_01() {
    err::<linalg::Matmul>(r#"func.func @invalid_matmul_dim_b(%arg0: memref<5x5xf32>, %arg1: memref<5x5xf32>, %arg2: memref<5x5xf32>) {
  linalg.matmul indexing_maps = [
                       affine_map<(d0, d1, d2) -> (d0, d2)>,
                       affine_map<(d0, d1, d2) -> (d2, d0)>,
                       affine_map<(d0, d1, d2) -> (d0, d1)>
                     ]
                     ins(%arg0, %arg1 : memref<5x5xf32>, memref<5x5xf32>) outs(%arg2: memref<5x5xf32>)
  return
}"#, r#"Unexpected dim expression in map result"#);
}

#[test]
fn matmul_maps_02() {
    err::<linalg::Matmul>(r#"func.func @invalid_bcast_a(%arg0: memref<3xf32>, %arg1: memref<5x7xf32>, %arg2: memref<3x7xf32>) {
  linalg.matmul indexing_maps = [
                       affine_map<(d0, d1, d2) -> (d0)>,
                       affine_map<(d0, d1, d2) -> (d1, d2)>,
                       affine_map<(d0, d1, d2) -> (d0, d1)>
                     ]
                     ins(%arg0, %arg1 : memref<3xf32>, memref<5x7xf32>) outs(%arg2: memref<3x7xf32>)
  return
}"#, r#"Invalid broadcast requested, should be (d2)"#);
}

#[test]
fn matmul_maps_03() {
    err::<linalg::Matmul>(r#"func.func @invalid_bcast_b(%arg0: memref<3x5xf32>, %arg1: memref<7xf32>, %arg2: memref<3x7xf32>) {
  linalg.matmul indexing_maps = [
                       affine_map<(d0, d1, d2) -> (d0, d2)>,
                       affine_map<(d0, d1, d2) -> (d1)>,
                       affine_map<(d0, d1, d2) -> (d0, d1)>
                     ]
                     ins(%arg0, %arg1 : memref<3x5xf32>, memref<7xf32>) outs(%arg2: memref<3x7xf32>)
  return
}"#, r#"Invalid broadcast requested, should be (d2)"#);
}

#[test]
fn matmul_maps_04() {
    err::<linalg::Matmul>(r#"func.func @invalid_matmul_bcast_b_transpose_a_wrong_dim(%arg0: memref<3x5xf32>, %arg1: memref<5xf32>, %arg2: memref<3x7xf32>) {
  linalg.matmul indexing_maps = [
                       affine_map<(d0, d1, d2) -> (d1, d2)>,
                       affine_map<(d0, d1, d2) -> (d2)>,
                       affine_map<(d0, d1, d2) -> (d0, d1)>
                     ]
                     ins(%arg0, %arg1 : memref<3x5xf32>, memref<5xf32>) outs(%arg2: memref<3x7xf32>)
  return
}"#, r#"Unexpected dim expression in map result."#);
}

#[test]
fn matmul_maps_05() {
    err::<linalg::BatchMatmul>(r#"func.func @indexing_map_size_mismatch_batch_matmul(%arg0: memref<?x?x?xf32>,
     %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
     linalg.batch_matmul indexing_maps = [
      affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
      affine_map<(d0, d1, d2, d3) -> (d0, d2, d3)>
    ]
    ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>)
    outs(%arg2: memref<?x?x?xf32>)
    return
}"#, r#"Indexing_map attribute must have 3 affine maps"#);
}

#[test]
fn matmul_maps_06() {
    err::<linalg::BatchMatmul>(r#"func.func @indexing_map_size_one_batch_matmul(%arg0: memref<?x?x?xf32>,
     %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
     linalg.batch_matmul indexing_maps = [
      affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>
    ]
    ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>)
    outs(%arg2: memref<?x?x?xf32>)
    return

}"#, r#"Indexing_map attribute must have 3 affine maps"#);
}

#[test]
fn matmul_maps_07() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_dim_expr_batch_matmul_a(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                       affine_map<(d0, d1, d2, d3) -> (d0, d2, d3)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                     ]
                     ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>) outs(%arg2 :memref<?x?x?xf32>)
  return
}"#, r#"Unexpected result dim expression (outside the set of default result dims)"#);
}

#[test]
fn matmul_maps_08() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_dim_expr_batch_matmul_b(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d3, d1)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                     ]
                     ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>) outs(%arg2 :memref<?x?x?xf32>)
  return
}"#, r#"Unexpected result dim expression (outside the set of default result dims)"#);
}

#[test]
fn matmul_maps_09() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_bcast_batch_matmul_a(%arg0: memref<?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                       affine_map<(d0, d1, d2, d3) -> (d0)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                     ]
                     ins(%arg0, %arg1 : memref<?xf32>, memref<?x?x?xf32>) outs(%arg2: memref<?x?x?xf32>)
  return
}"#, r#"Invalid broadcast requested"#);
}

#[test]
fn matmul_maps_10() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_single_dim_bcast_expr_batch_matmul_a(%arg0: memref<?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                       affine_map<(d0, d1, d2, d3) -> (d3, d0)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                     ]
                     ins(%arg0, %arg1 : memref<?x?xf32>, memref<?x?x?xf32>) outs(%arg2: memref<?x?x?xf32>)
  return
}"#, r#"Invalid broadcast requested"#);
}

#[test]
fn matmul_maps_11() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_single_dim_bcast_expr_batch_matmul_B(%A: memref<?x?x?xf32>, %B: memref<?x?xf32>, %C: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
                       affine_map<(d0, d1, d2, d3) -> (d3, d0)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                     ]
                     ins(%A, %B : memref<?x?x?xf32>, memref<?x?xf32>) outs(%C: memref<?x?x?xf32>)
  return
}"#, r#"Invalid broadcast requested"#);
}

#[test]
fn matmul_maps_12() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_bcast_batch_matmul_b(%arg0: memref<?x?x?xf32>, %arg1: memref<?xf32>, %arg2: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
                       affine_map<(d0, d1, d2, d3) -> (d2)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                     ]
                     ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?xf32>) outs(%arg2: memref<?x?x?xf32>)
  return
}"#, r#"Invalid broadcast requested"#);
}

#[test]
fn matmul_maps_13() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_batch_dim_batch_matmul_a(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                       affine_map<(d0, d1, d2, d3) -> (d1, d0, d3)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                     ]
                     ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>) outs(%arg2 :memref<?x?x?xf32>)
  return
}"#, r#"Invalid batch dimension expression"#);
}

#[test]
fn matmul_maps_14() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_batch_dim_batch_matmul_b(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
                       affine_map<(d0, d1, d2, d3) -> (d2, d3, d0)>,
                       affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                     ]
                     ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>) outs(%arg2 :memref<?x?x?xf32>)
  return
}"#, r#"Invalid batch dimension expression"#);
}

#[test]
fn matmul_maps_15() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_A_map_result_num_batch_matmul(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                            affine_map<(d0, d1, d2, d3) -> (d0, d1, d3, d3)>,
                            affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>,
                            affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                           ]
    ins(%arg0, %arg1: memref<?x?x?xf32>, memref<?x?x?xf32>)
    outs(%arg2: memref<?x?xf32>)
    return
}"#, r#"no. of result dim expressions exceeds 3."#);
}

#[test]
fn matmul_maps_16() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_B_map_result_num_batch_matmul(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                            affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
                            affine_map<(d0, d1, d2, d3) -> (d0, d3, d2, d3)>,
                            affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
                           ]
    ins(%arg0, %arg1: memref<?x?x?xf32>, memref<?x?x?xf32>)
    outs(%arg2: memref<?x?xf32>)
    return
}"#, r#"no. of result dim expressions exceeds 3."#);
}

#[test]
fn matmul_maps_17() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_C_map_result_num_batch_matmul(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                            affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
                            affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>,
                            affine_map<(d0, d1, d2, d3) -> (d1, d2)>
                           ]
    ins(%arg0, %arg1: memref<?x?x?xf32>, memref<?x?x?xf32>)
    outs(%arg2: memref<?x?xf32>)
    return
}"#, r#"expects 3 dims, but got (2)."#);
}

#[test]
fn matmul_maps_18() {
    err::<linalg::BatchMatmul>(r#"func.func @invalid_C_map_result_dim_batch_matmul(%arg0: memref<?x?x?xf32>, %arg1: memref<?x?x?xf32>, %arg2: memref<?x?x?xf32>) {
  linalg.batch_matmul indexing_maps = [
                            affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>,
                            affine_map<(d0, d1, d2, d3) -> (d0, d3, d2)>,
                            affine_map<(d0, d1, d2, d3) -> (d0, d1, d3)>
                           ]
    ins(%arg0, %arg1: memref<?x?x?xf32>, memref<?x?x?xf32>)
    outs(%arg2: memref<?x?x?xf32>)
    return
}"#, r#"Invalid output map result dimension."#);
}

#[test]
fn matmul_maps_19() {
    err::<linalg::BatchReduceMatmul>(r#"//===----------------------------------------------------------------------===//
// linalg.batch_reduce_matmul
//===----------------------------------------------------------------------===//

func.func @missing_one_indexing_map(%arg0: memref<?x?x?xf32>,
     %arg1: memref<?x?x?xf32>, %arg2: memref<?x?xf32>) {
     linalg.batch_reduce_matmul
         indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>,
                          affine_map<(batch, m, n, k) -> (batch, n, k)>]
         ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>)
         outs(%arg2: memref<?x?xf32>)
     return
}"#, r#"Indexing_map attribute must have 3 affine maps"#);
}

#[test]
fn matmul_maps_20() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @missing_two_indexing_map(%arg0: memref<?x?x?xf32>,
     %arg1: memref<?x?x?xf32>, %arg2: memref<?x?xf32>) {
     linalg.batch_reduce_matmul
         indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>]
         ins(%arg0, %arg1 : memref<?x?x?xf32>, memref<?x?x?xf32>)
         outs(%arg2: memref<?x?xf32>)
     return

}"#, r#"Indexing_map attribute must have 3 affine maps"#);
}

#[test]
fn matmul_maps_21() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_dim_expr_A(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, n, k)>,
                       affine_map<(batch, m, n, k) -> (batch, k, n)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B : memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C :memref<?x?xf32>)
  return
}"#, r#"Unexpected result dim expression (outside the set of default result dims)"#);
}

#[test]
fn matmul_maps_22() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_dim_expr_B(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>,
                       affine_map<(batch, m, n, k) -> (batch, k, m)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B : memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C :memref<?x?xf32>)
  return
}"#, r#"Unexpected result dim expression (outside the set of default result dims)"#);
}

#[test]
fn matmul_maps_23() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_bcast_A(%A: memref<?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch)>,
                       affine_map<(batch, m, n, k) -> (batch, k, n)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B : memref<?xf32>, memref<?x?x?xf32>)
      outs(%C: memref<?x?xf32>)
  return
}"#, r#"Invalid broadcast requested"#);
}

#[test]
fn matmul_maps_24() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_multi_dim_bcast_expr_A(%A: memref<?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (k, batch)>,
                       affine_map<(batch, m, n, k) -> (batch, k, n)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B : memref<?x?xf32>, memref<?x?x?xf32>)
      outs(%C: memref<?x?xf32>)
  return
}"#, r#"Invalid broadcast requested"#);
}

#[test]
fn matmul_maps_25() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_multi_dim_bcast_expr_B(%A: memref<?x?x?xf32>, %B: memref<?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>,
                       affine_map<(batch, m, n, k) -> (k, batch)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B : memref<?x?x?xf32>, memref<?x?xf32>)
      outs(%C: memref<?x?xf32>)
  return
}"#, r#"Invalid broadcast requested"#);
}

#[test]
fn matmul_maps_26() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_bcast_B(%A: memref<?x?x?xf32>, %B: memref<?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>,
                       affine_map<(batch, m, n, k) -> (n)>,
                       affine_map<(batch, m, n, k) -> (batch, m, n)>]
      ins(%A, %B : memref<?x?x?xf32>, memref<?xf32>)
      outs(%C: memref<?x?xf32>)
  return
}"#, r#"Invalid broadcast requested"#);
}

#[test]
fn matmul_maps_27() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_batch_dim_A(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (m, batch, k)>,
                       affine_map<(batch, m, n, k) -> (batch, k, n)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B : memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C :memref<?x?xf32>)
  return
}"#, r#"Invalid batch dimension expression"#);
}

#[test]
fn matmul_maps_28() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_batch_dim_B(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>,
                       affine_map<(batch, m, n, k) -> (n, k, batch)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B : memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C :memref<?x?xf32>)
  return
}"#, r#"Invalid batch dimension expression"#);
}

#[test]
fn matmul_maps_29() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_A_map_result_num(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k, k)>,
                       affine_map<(batch, m, n, k) -> (batch, k, n)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B: memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C: memref<?x?xf32>)
  return
}"#, r#"no. of result dim expressions exceeds 3."#);
}

#[test]
fn matmul_maps_30() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_B_map_result_num(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>,
                       affine_map<(batch, m, n, k) -> (batch, k, n, k)>,
                       affine_map<(batch, m, n, k) -> (m, n)>]
      ins(%A, %B: memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C: memref<?x?xf32>)
  return
}"#, r#"no. of result dim expressions exceeds 3."#);
}

#[test]
fn matmul_maps_31() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_C_map_result_num(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>,
                       affine_map<(batch, m, n, k) -> (batch, k, n)>,
                       affine_map<(batch, m, n, k) -> (m)>]
      ins(%A, %B: memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C: memref<?x?xf32>)
  return
}"#, r#"expects 2 dims, but got (1)."#);
}

#[test]
fn matmul_maps_32() {
    err::<linalg::BatchReduceMatmul>(r#"func.func @invalid_C_map_result_dim(%A: memref<?x?x?xf32>, %B: memref<?x?x?xf32>, %C: memref<?x?xf32>) {
  linalg.batch_reduce_matmul
      indexing_maps = [affine_map<(batch, m, n, k) -> (batch, m, k)>,
                       affine_map<(batch, m, n, k) -> (batch, k, n)>,
                       affine_map<(batch, m, n, k) -> (m, k)>]
      ins(%A, %B: memref<?x?x?xf32>, memref<?x?x?xf32>)
      outs(%C: memref<?x?xf32>)
  return
}"#, r#"Invalid output map result dimension."#);
}

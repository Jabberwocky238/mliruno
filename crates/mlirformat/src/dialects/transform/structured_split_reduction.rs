#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that the given `target` op should be transformed with the
/// `splitReduction` transformation and split factor provided as attribute.
///
/// The `splitReduction` transformation splits the first single linalg op
/// reduction into a parallel and reduction dimension.
/// A new `linalg.generic` op is created to perform the rest of the reduction.
///
/// The transformation supports different configurations attributes:
///   - split_factor: the factor by which to split (i.e. the size of the
///     remaining reduction after splitting).
///   - insert_split_dimension: the dimension in the temporary tensor into
///     which the new parallel dimension is inserted.
///   - inner_parallel: specifies whether the parallel dimension is before or
///     after the reduction dimension in the splitting op.
///   - use_scaling_algorithm: whether to use a scaling based formulation that
///     does not create an ExpandShapeOp (default: do not use scaling)
///   - use_alloc: whether to use an alloc op to allocate the temporary
///     tensor (default: do not use alloc op)
///
/// #### Return modes
///
/// This operation ignores non-Linalg ops and drops them in the return.
/// This operation produces a definite failure if the splitting fails for any
/// reason.
///
/// If all the operations referred to by the `target` handle split
/// properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure.  The 4 returned handles points to only the subset of
/// successfully produced computational operations, which can all be empty.
/// This 4 returned handles point to:
///   - the init op (or tensor_alloc op if use_alloc = true),
///   - the fill op used to initialize the neutral element,
///   - the split op and
///   - the result-combining op.
///
/// #### Example (default: `use_scaling_algorithm = false, use_alloc = false`):
///
/// ```text
///   %r = linalg.generic {indexing_maps = [affine_map<(d0) -> (d0)>,
///                                         affine_map<(d0) -> ()>],
///         iterator_types = ["reduction"]}
///   ins(%in : tensor<32xf32>)
///   outs(%out : tensor<f32>) {
///   ^bb0(%arg1: f32, %arg2: f32):
///     %y = arith.addf %arg1, %arg2 : f32
///     linalg.yield %y : f32
///   } -> tensor<f32>
/// ```
///
/// is split into:
///
/// ```text
///   %cst = arith.constant 0.000000e+00 : f32
///   %0 = tensor.expand_shape %in [[0, 1]] : tensor<32xf32> into tensor<4x8xf32>
///   %1 = tensor.empty() : tensor<4xf32>
///   %2 = linalg.fill ins(%cst : f32) outs(%1 : tensor<4xf32>) -> tensor<4xf32>
///   %3 = linalg.generic {indexing_maps = [affine_map<(d0, d1) -> (d0, d1)>,
///                                         affine_map<(d0, d1) -> (d0)>],
///     iterator_types = ["parallel", "reduction"]}
///     ins(%0 : tensor<4x8xf32>) outs(%2 : tensor<4xf32>) {
///     ^bb0(%arg3: f32, %arg5: f32):
///     %5 = arith.addf %arg3, %arg4 : f32
///     linalg.yield %5 : f32
///   } -> tensor<4xf32>
///   %r = linalg.generic {indexing_maps = [affine_map<(d0) -> (d0)>,
///                                         affine_map<(d0) -> ()>],
///     iterator_types = ["reduction"]}
///     ins(%3 : tensor<4xf32>) outs(%out : tensor<f32>) {
///     ^bb0(%arg3: f32, %arg4: f32):
///     %5 = arith.addf %arg3, %arg4 : f32
///     linalg.yield %5 : f32
///   } -> tensor<f32>
/// ```
///
/// #### Example (`use_scaling_algorithm = true, use_alloc = true`):
///
/// Instead of introducing an ExpandShapeOp, this scaling-based implementation
/// rewrites a reduction dimension `k` into `k * split_factor + kk`.
/// The dimension `kk` is added as an extra parallel dimension to the
/// intermediate output tensor at position `insert_split_dimension`.
///
/// Consider a minimal example where `k` is reduced:
///     O(i, j) += I(i, j, k)
/// Assume i=3, j=5, k=128, split_factor=16 and insert_split_dimension=0.
/// The compute is rewritten as:
///   a. O_i(kk, i, j) += I(i, j, 16 * k + kk)
///   b. O(i, j) += O_i(kk, i, j)
/// The intermediate tensor O_i is of shape (128/16)x3x5 == 8x3x5.
///
/// #### Example:
///
/// ```text
///  %0 = linalg.matmul ins(%A, %B: tensor<16x256xf32>, tensor<256x32xf32>)
///    outs(%C: tensor<16x32xf32>) -> tensor<16x32xf32>
/// ```
///
/// Is transformed to:
///
/// ```text
///  #map0 = affine_map<(d0, d1, d2, d3) -> (d0, d2 * 4 + d3)>
///  #map1 = affine_map<(d0, d1, d2, d3) -> (d2 * 4 + d3, d1)>
///  #map2 = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
///  #map3 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
///  #map4 = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
///  #map5 = affine_map<(d0, d1, d2) -> (d0, d1)>
///  %0 = tensor.empty() : tensor<16x32x64xf32>
///  %cst = arith.constant 0.000000e+00 : f32
///  %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<16x32x64xf32>) ->
///     tensor<16x32x64xf32>
///  %2 = tensor.empty() : tensor<64x4xi1>
///
///  %3 = linalg.generic {indexing_maps = [#map0, #map1, #map2, #map3],
///    iterator_types = ["parallel", "parallel", "parallel", "reduction"]}
///    ins(%A, %B, %2 : tensor<16x256xf32>, tensor<256x32xf32>, tensor<64x4xi1>)
///    outs(%1 : tensor<16x32x64xf32>) {
///      ^bb0(%arg3: f32, %arg4: f32, %arg5: i1, %arg6: f32):
///        %5 = arith.mulf %arg3, %arg4 : f32
///        %6 = arith.addf %arg6, %5 : f32
///        linalg.yield %6 : f32
///  } -> tensor<16x32x64xf32>
///
///  %4 = linalg.generic {indexing_maps = [#map4, #map5],
///    iterator_types = ["parallel", "parallel", "reduction"]}
///    ins(%3 : tensor<16x32x64xf32>)
///    outs(%C : tensor<16x32xf32>) {
///      ^bb0(%arg3: f32, %arg4: f32):
///        %5 = arith.addf %arg3, %arg4 : f32
///        linalg.yield %5 : f32
///  } -> tensor<16x32xf32>
///
///  return %4 : tensor<16x32xf32>
/// ```
#[mlir::op(
    "transform.structured.split_reduction",
    format = "$target attr-dict `:`functional-type($target, $init_or_alloc_op $fill_op $split_linalg_op $combining_linalg_op)",
    results(
        init_or_alloc_op,
        fill_op,
        split_linalg_op,
        combining_linalg_op
    )
)]
pub struct SplitReductionOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64", default = "0")]
    pub split_factor: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "0")]
    pub insert_split_dimension: Option<Attribute<'a>>,
    pub inner_parallel: bool,
    pub use_scaling_algorithm: bool,
    pub use_alloc: bool,
    pub target_ty: Type<'a>,
    pub init_or_alloc_op: Type<'a>,
    pub fill_op: Type<'a>,
    pub split_linalg_op: Type<'a>,
    pub combining_linalg_op: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_split_reduction_accept_0 {
            input: r#"func.func @matmul_split(%A : tensor<16x256xf32>, %B: tensor<256x32xf32>, %C: tensor<16x32xf32>) -> tensor<16x32xf32> {
  %0 = linalg.matmul ins(%A, %B: tensor<16x256xf32>, tensor<256x32xf32>)
                    outs(%C: tensor<16x32xf32>) -> tensor<16x32xf32>
  return %0: tensor<16x32xf32>
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1:4 = transform.structured.split_reduction %0 { split_factor = 4, insert_split_dimension = 2}
      : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @matmul_split(%arg0: tensor<16x256xf32>, %arg1: tensor<256x32xf32>, %arg2: tensor<16x32xf32>) -> tensor<16x32xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<16x256xf32>, tensor<256x32xf32>) outs(%arg2 : tensor<16x32xf32>) -> tensor<16x32xf32>
    return %0 : tensor<16x32xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %init_or_alloc_op, %fill_op, %split_linalg_op, %combining_linalg_op = transform.structured.split_reduction %0 {insert_split_dimension = 2 : i64, split_factor = 4 : i64} : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x256xf32>, tensor<256x32xf32>, tensor<16x32xf32>) -> tensor<16x32xf32>, sym_name = "matmul_split"}> ({
  ^bb0(%arg1: tensor<16x256xf32>, %arg2: tensor<256x32xf32>, %arg3: tensor<16x32xf32>):
    %2 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %3 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%arg6, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<16x256xf32>, tensor<256x32xf32>, tensor<16x32xf32>) -> tensor<16x32xf32>
    "func.return"(%2) : (tensor<16x32xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %1:4 = "transform.structured.split_reduction"(%0) <{insert_split_dimension = 2 : i64, split_factor = 4 : i64}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_split_reduction_accept_1 {
            input: r#"func.func @matmul_split(%A : tensor<16x256xf32>, %B: tensor<256x32xf32>, %C: tensor<16x32xf32>) -> tensor<16x32xf32> {
  %0 = linalg.matmul ins(%A, %B: tensor<16x256xf32>, tensor<256x32xf32>)
                    outs(%C: tensor<16x32xf32>) -> tensor<16x32xf32>
  return %0: tensor<16x32xf32>
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1:4 = transform.structured.split_reduction %0 { split_factor = 4, insert_split_dimension = 2, inner_parallel}
      : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @matmul_split(%arg0: tensor<16x256xf32>, %arg1: tensor<256x32xf32>, %arg2: tensor<16x32xf32>) -> tensor<16x32xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<16x256xf32>, tensor<256x32xf32>) outs(%arg2 : tensor<16x32xf32>) -> tensor<16x32xf32>
    return %0 : tensor<16x32xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %init_or_alloc_op, %fill_op, %split_linalg_op, %combining_linalg_op = transform.structured.split_reduction %0 {inner_parallel, insert_split_dimension = 2 : i64, split_factor = 4 : i64} : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x256xf32>, tensor<256x32xf32>, tensor<16x32xf32>) -> tensor<16x32xf32>, sym_name = "matmul_split"}> ({
  ^bb0(%arg1: tensor<16x256xf32>, %arg2: tensor<256x32xf32>, %arg3: tensor<16x32xf32>):
    %2 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %3 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%arg6, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<16x256xf32>, tensor<256x32xf32>, tensor<16x32xf32>) -> tensor<16x32xf32>
    "func.return"(%2) : (tensor<16x32xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %1:4 = "transform.structured.split_reduction"(%0) <{inner_parallel, insert_split_dimension = 2 : i64, split_factor = 4 : i64}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_split_reduction_accept_2 {
            input: r#"func.func @matmul_split(%A : tensor<?x256xf32>, %B: tensor<256x32xf32>, %C: tensor<?x32xf32>) -> tensor<?x32xf32> {


  %0 = linalg.matmul ins(%A, %B: tensor<?x256xf32>, tensor<256x32xf32>)
                    outs(%C: tensor<?x32xf32>) -> tensor<?x32xf32>
  return %0: tensor<?x32xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1:4 = transform.structured.split_reduction %0
      { split_factor = 4, insert_split_dimension = 2, use_scaling_algorithm, use_alloc}
      : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @matmul_split(%arg0: tensor<?x256xf32>, %arg1: tensor<256x32xf32>, %arg2: tensor<?x32xf32>) -> tensor<?x32xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<?x256xf32>, tensor<256x32xf32>) outs(%arg2 : tensor<?x32xf32>) -> tensor<?x32xf32>
    return %0 : tensor<?x32xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %init_or_alloc_op, %fill_op, %split_linalg_op, %combining_linalg_op = transform.structured.split_reduction %0 {insert_split_dimension = 2 : i64, split_factor = 4 : i64, use_alloc, use_scaling_algorithm} : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x256xf32>, tensor<256x32xf32>, tensor<?x32xf32>) -> tensor<?x32xf32>, sym_name = "matmul_split"}> ({
  ^bb0(%arg1: tensor<?x256xf32>, %arg2: tensor<256x32xf32>, %arg3: tensor<?x32xf32>):
    %2 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %3 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%arg6, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<?x256xf32>, tensor<256x32xf32>, tensor<?x32xf32>) -> tensor<?x32xf32>
    "func.return"(%2) : (tensor<?x32xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %1:4 = "transform.structured.split_reduction"(%0) <{insert_split_dimension = 2 : i64, split_factor = 4 : i64, use_alloc, use_scaling_algorithm}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}

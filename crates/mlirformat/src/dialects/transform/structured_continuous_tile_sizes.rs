#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This transform emits the IR computing the list of (1) exponentially
/// diminishing tile sizes that are powers of 2; and (2) the corresponding
/// chunk-sizes the target op should be split into along the given dimension.
///
/// For example, for `target_size` 9, and `dimension` 0 for the following
/// linalg op as target
///
/// ```text
///   %0 = linalg.matmul  ins(%arg0, %arg1: tensor<25x34xf32>, tensor<34x25xf32>)
///                   outs(%arg2: tensor<25x25xf32>)
/// ```
///
/// the first result `tile_sizes` will be a list of diminishing tile sizes
/// 9, 4, 2, 1; and the second result will be a list of chunk sizes
/// 18, 4, 2, 1 that the corresponding dimension should be split into.
///
/// After the target op has been split along the given dimension (for example
/// using multiway split), each chunk can be tiled with the corresponding tile
/// size in the `tile_sizes` list generated as a result of this op.
///
/// Specifying the output type as !transform.param<i64> will cause `tile_sizes`
/// and `chunk_sizes` to be computed statically and not dynamically.
#[mlir::op(
    "transform.structured.continuous_tile_sizes",
    format = "$target attr-dict `:` custom<ContinuousTileSizeTypes>(type($target), type($tile_sizes), type($chunk_sizes))",
    results(
        tile_sizes,
        chunk_sizes
    )
)]
pub struct ContinuousTileSizesOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'a>,
    #[attr(int = "i64")]
    pub target_size: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub tile_sizes: Type<'a>,
    pub chunk_sizes: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_continuous_tile_sizes_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %tiles, %splits = transform.structured.continuous_tile_sizes %0 { dimension = 1, target_size = 9} : (!transform.any_op) -> !transform.any_op
    %splits2 = transform.structured.split %0 after %splits { dimension = 1, multiway } : !transform.any_op, !transform.any_op
    transform.yield
  }
}

func.func @continuous_tile_linalg_matmul(
  %arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32> {
  %0 = linalg.matmul  ins(%arg0, %arg1: tensor<25x34xf32>, tensor<34x25xf32>)
                     outs(%arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32>

  return %0 : tensor<25x25xf32>
}
"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tile_sizes, %chunk_sizes = transform.structured.continuous_tile_sizes %0 {dimension = 1 : i64, target_size = 9 : i64} : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.split %0 after %chunk_sizes  {dimension = 1 : i64, multiway} : !transform.any_op, !transform.any_op
      transform.yield 
    }
  }
  func.func @continuous_tile_linalg_matmul(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>) -> tensor<25x25xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<25x34xf32>, tensor<34x25xf32>) outs(%arg2 : tensor<25x25xf32>) -> tensor<25x25xf32>
    return %0 : tensor<25x25xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg6: !transform.any_op):
      %3 = "transform.structured.match"(%arg6) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %4:2 = "transform.structured.continuous_tile_sizes"(%3) <{dimension = 1 : i64, target_size = 9 : i64}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %5 = "transform.structured.split"(%3, %4#1) <{dimension = 1 : i64, multiway, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>, sym_name = "continuous_tile_linalg_matmul"}> ({
  ^bb0(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>):
    %0 = "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>
    "func.return"(%0) : (tensor<25x25xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept structured_continuous_tile_sizes_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %tiles, %splits = transform.structured.continuous_tile_sizes %0 { dimension = 1, target_size = 9} : (!transform.any_op) -> !transform.param<i64>
    %splits2 = transform.structured.split %0 after %splits { dimension = 1, multiway } : !transform.any_op, !transform.param<i64>
    transform.yield
  }
}

func.func @continuous_tile_static_linalg_matmul(
  %arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32> {
  %0 = linalg.matmul  ins(%arg0, %arg1: tensor<25x34xf32>, tensor<34x25xf32>)
                     outs(%arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32>

  return %0 : tensor<25x25xf32>
}
"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tile_sizes, %chunk_sizes = transform.structured.continuous_tile_sizes %0 {dimension = 1 : i64, target_size = 9 : i64} : (!transform.any_op) -> !transform.param<i64>
      %1 = transform.structured.split %0 after %chunk_sizes  {dimension = 1 : i64, multiway} : !transform.any_op, !transform.param<i64>
      transform.yield 
    }
  }
  func.func @continuous_tile_static_linalg_matmul(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>) -> tensor<25x25xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<25x34xf32>, tensor<34x25xf32>) outs(%arg2 : tensor<25x25xf32>) -> tensor<25x25xf32>
    return %0 : tensor<25x25xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg6: !transform.any_op):
      %3 = "transform.structured.match"(%arg6) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %4:2 = "transform.structured.continuous_tile_sizes"(%3) <{dimension = 1 : i64, target_size = 9 : i64}> : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>)
      %5 = "transform.structured.split"(%3, %4#1) <{dimension = 1 : i64, multiway, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.param<i64>) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>, sym_name = "continuous_tile_static_linalg_matmul"}> ({
  ^bb0(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>):
    %0 = "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>
    "func.return"(%0) : (tensor<25x25xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept structured_continuous_tile_sizes_accept_2 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %tile_sizes, %chunk_sizes = transform.structured.continuous_tile_sizes %0 { dimension = 0, target_size = 9 } : (!transform.any_op) -> !transform.any_op
    %linalg_splits = transform.structured.split %0 after %chunk_sizes { dimension = 0, multiway } : !transform.any_op, !transform.any_op
    transform.foreach %linalg_splits, %tile_sizes : !transform.any_op, !transform.any_op {
    ^bb1(%linalg_split: !transform.any_op, %tile_size: !transform.any_op):
      %tiled_linalg_split, %dim0_loop = transform.structured.tile_using_for %linalg_split tile_sizes [%tile_size] : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      transform.yield
    }
    transform.yield
  }
}

func.func @continuous_tile_linalg_matmul(
  %arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32> {
  %0 = linalg.matmul  ins(%arg0, %arg1: tensor<25x34xf32>, tensor<34x25xf32>)
                     outs(%arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32>

  return %0 : tensor<25x25xf32>
}
"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tile_sizes, %chunk_sizes = transform.structured.continuous_tile_sizes %0 {dimension = 0 : i64, target_size = 9 : i64} : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.split %0 after %chunk_sizes  {dimension = 0 : i64, multiway} : !transform.any_op, !transform.any_op
      transform.foreach %1, %tile_sizes : !transform.any_op, !transform.any_op {
      ^bb0(%arg1: !transform.any_op, %arg2: !transform.any_op):
        %tiled_linalg_op, %loops = transform.structured.tile_using_for %arg1 tile_sizes [%arg2] : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      }
      transform.yield 
    }
  }
  func.func @continuous_tile_linalg_matmul(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>) -> tensor<25x25xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<25x34xf32>, tensor<34x25xf32>) outs(%arg2 : tensor<25x25xf32>) -> tensor<25x25xf32>
    return %0 : tensor<25x25xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg6: !transform.any_op):
      %3 = "transform.structured.match"(%arg6) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %4:2 = "transform.structured.continuous_tile_sizes"(%3) <{dimension = 0 : i64, target_size = 9 : i64}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %5 = "transform.structured.split"(%3, %4#1) <{dimension = 0 : i64, multiway, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.any_op) -> !transform.any_op
      "transform.foreach"(%5, %4#0) ({
      ^bb0(%arg7: !transform.any_op, %arg8: !transform.any_op):
        %6:2 = "transform.structured.tile_using_for"(%arg7, %arg8) <{scalable_sizes = array<i1: false>, static_sizes = array<i64: -9223372036854775808>}> : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
        "transform.yield"() : () -> ()
      }) : (!transform.any_op, !transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>, sym_name = "continuous_tile_linalg_matmul"}> ({
  ^bb0(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>):
    %0 = "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>
    "func.return"(%0) : (tensor<25x25xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

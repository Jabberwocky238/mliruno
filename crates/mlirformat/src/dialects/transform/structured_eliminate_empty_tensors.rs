#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Try to eliminate all `tensor.empty` op uses that are anchored on a LinalgOp
/// within the targeted op.
///
/// This op is similar to `bufferization.eliminate_empty_tensors`, but specific
/// to LinalgOps.
///
/// `tensor.empty` ops cannot be bufferized. They can either be converted to
/// `bufferization.alloc_tensor` or replaced with another tensor (via this
/// transform). `tensor.empty` does not specify the contents of the returned
/// tensor so their results can be replaced with arbitrary tensor values as long
/// as the dimensions match.
///
/// This transform looks for `tensor.empty` ops where the SSA use-def chain of
/// the result ends in a supported LinalgOp (always following the aliasing
/// OpOperand/OpResult chain). The following LinalgOps are supported:
/// - Only parallel iterator types.
/// - The use-def chain ends in an input operand of the LinalgOp.
/// - The LinalgOp has an unused output operand with the same shape and
///   indexing map.
///
/// Example:
///
/// ```text
/// %0 = tensor.empty()
/// %1 = linalg.matmul ins(...) outs(%0)
/// %2 = linalg.generic ins(%1) outs(%dest) {
///   ^bb0(%in: f32, %out: f32):
///   // out not used
/// }
/// ```
///
/// Is rewritten with:
/// ```text
/// %0 = tensor.empty()
/// %1 = linalg.matmul ins(...) outs(%dest)
/// %2 = linalg.generic ins(%0) outs(%1) {
///   ^bb0(%in: f32, %out: f32):
///   // Use %out instead of %in
/// }
/// ```
///
/// After this transformation, the "ins" operand has no uses inside the body of
/// the LinalgOp and can be folded away with existing cleanup patterns.
/// Afterwards, the tensor::EmptyOp can also fold away, so that the example can
/// bufferize without an allocation (in the absence of other conflicts).
///
/// #### Return modes
///
/// This transform reads the target handle and modifies the payload. It does
/// not produce any handle.
#[mlir::op(
    "transform.structured.eliminate_empty_tensors",
    format = "$target attr-dict `:` type($target)"
)]
pub struct EliminateLinalgOpAnchoredEmptyTensorsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_eliminate_empty_tensors_accept_0 {
            input: r#"#map = affine_map<(d0) -> (d0)>


func.func @collapse_shape_prevents_reuse(%fill_value: f32) -> tensor<56xf32>
{
  %init0 = tensor.empty() : tensor<56xf32>
  %init1 = tensor.empty() : tensor<56x1xf32>

  %filled_tensor = linalg.fill
    ins(%fill_value : f32)
    outs(%init1 : tensor<56x1xf32>) -> tensor<56x1xf32>

  %reshaped_tensor = tensor.collapse_shape %filled_tensor [[0, 1]]
    : tensor<56x1xf32> into tensor<56xf32>

  %bias = linalg.generic {
    indexing_maps = [#map, #map],
    iterator_types = ["parallel"]
  } ins(%reshaped_tensor : tensor<56xf32>)
    outs(%init0 : tensor<56xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
  } -> tensor<56xf32>

  return %bias : tensor<56xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.structured.eliminate_empty_tensors %0 : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @collapse_shape_prevents_reuse(%arg0: f32) -> tensor<56xf32> {
    %0 = tensor.empty() : tensor<56xf32>
    %1 = tensor.empty() : tensor<56x1xf32>
    %2 = linalg.fill ins(%arg0 : f32) outs(%1 : tensor<56x1xf32>) -> tensor<56x1xf32>
    %collapsed = tensor.collapse_shape %2 [[0, 1]] : tensor<56x1xf32> into tensor<56xf32>
    %3 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%collapsed : tensor<56xf32>) outs(%0 : tensor<56xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    } -> tensor<56xf32>
    return %3 : tensor<56xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.structured.eliminate_empty_tensors %0 : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> tensor<56xf32>, sym_name = "collapse_shape_prevents_reuse"}> ({
  ^bb0(%arg1: f32):
    %1 = "tensor.empty"() : () -> tensor<56xf32>
    %2 = "tensor.empty"() : () -> tensor<56x1xf32>
    %3 = "linalg.fill"(%arg1, %2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<56x1xf32>) -> tensor<56x1xf32>
    %4 = "tensor.collapse_shape"(%3) <{reassociation = [[0, 1]]}> : (tensor<56x1xf32>) -> tensor<56xf32>
    %5 = "linalg.generic"(%4, %1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (tensor<56xf32>, tensor<56xf32>) -> tensor<56xf32>
    "func.return"(%5) : (tensor<56xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.structured.eliminate_empty_tensors"(%0) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_eliminate_empty_tensors_accept_1 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>


func.func @collapse_cast_prevents_reuse(%fill_value: f32) -> tensor<56x?xf32>
{
  %c1 = arith.constant 1 : index
  %init0 = tensor.empty(%c1) : tensor<56x?xf32>
  %init1 = tensor.empty() : tensor<56x1xf32>

  %filled_tensor = linalg.fill
    ins(%fill_value : f32)
    outs(%init1 : tensor<56x1xf32>) -> tensor<56x1xf32>

  %cast = tensor.cast %filled_tensor : tensor<56x1xf32> to tensor<56x?xf32>

  %bias = linalg.generic {
    indexing_maps = [#map, #map],
    iterator_types = ["parallel", "parallel"]
  } ins(%cast : tensor<56x?xf32>)
    outs(%init0 : tensor<56x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
  } -> tensor<56x?xf32>

  return %bias : tensor<56x?xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.structured.eliminate_empty_tensors %0 : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @collapse_cast_prevents_reuse(%arg0: f32) -> tensor<56x?xf32> {
    %c1 = arith.constant 1 : index
    %0 = tensor.empty(%c1) : tensor<56x?xf32>
    %1 = tensor.empty() : tensor<56x1xf32>
    %2 = linalg.fill ins(%arg0 : f32) outs(%1 : tensor<56x1xf32>) -> tensor<56x1xf32>
    %cast = tensor.cast %2 : tensor<56x1xf32> to tensor<56x?xf32>
    %3 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel", "parallel"]} ins(%cast : tensor<56x?xf32>) outs(%0 : tensor<56x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    } -> tensor<56x?xf32>
    return %3 : tensor<56x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.structured.eliminate_empty_tensors %0 : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (f32) -> tensor<56x?xf32>, sym_name = "collapse_cast_prevents_reuse"}> ({
  ^bb0(%arg1: f32):
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "tensor.empty"(%1) : (index) -> tensor<56x?xf32>
    %3 = "tensor.empty"() : () -> tensor<56x1xf32>
    %4 = "linalg.fill"(%arg1, %3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<56x1xf32>) -> tensor<56x1xf32>
    %5 = "tensor.cast"(%4) : (tensor<56x1xf32>) -> tensor<56x?xf32>
    %6 = "linalg.generic"(%5, %2) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (tensor<56x?xf32>, tensor<56x?xf32>) -> tensor<56x?xf32>
    "func.return"(%6) : (tensor<56x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.structured.eliminate_empty_tensors"(%0) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_eliminate_empty_tensors_accept_2 {
            input: r#"func.func @eliminate_tensor_empty(
    %arg0: tensor<50x91xf32>, %arg1: tensor<91xf32>, %arg2: tensor<50x1280xf32>,
    %arg3: tensor<1280x91xf32>) -> tensor<50x91xf32>
{
  %cst = arith.constant 0.0 : f32
  %0 = tensor.empty() : tensor<50x91xf32>
  %1 = linalg.fill ins(%cst : f32)
                    outs(%0 : tensor<50x91xf32>) -> tensor<50x91xf32>
  %2 = linalg.matmul
      ins(%arg2, %arg3 : tensor<50x1280xf32>, tensor<1280x91xf32>)
      outs(%1 : tensor<50x91xf32>) -> tensor<50x91xf32>
  %3 = linalg.generic
      {indexing_maps = [affine_map<(d0, d1) -> (d1)>,
                        affine_map<(d0, d1) -> (d0, d1)>,
                        affine_map<(d0, d1) -> (d0, d1)>],
       iterator_types = ["parallel", "parallel"]}
      ins(%arg1, %2 : tensor<91xf32>, tensor<50x91xf32>)
      outs(%arg0 : tensor<50x91xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %16 = arith.addf %in, %in_0 : f32
    linalg.yield %16 : f32
  } -> tensor<50x91xf32>
  return %3 : tensor<50x91xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.structured.eliminate_empty_tensors %0 : !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.linalg.erase_unnecessary_inputs
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d1)>
#map1 = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @eliminate_tensor_empty(%arg0: tensor<50x91xf32>, %arg1: tensor<91xf32>, %arg2: tensor<50x1280xf32>, %arg3: tensor<1280x91xf32>) -> tensor<50x91xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<50x91xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<50x91xf32>) -> tensor<50x91xf32>
    %2 = linalg.matmul ins(%arg2, %arg3 : tensor<50x1280xf32>, tensor<1280x91xf32>) outs(%1 : tensor<50x91xf32>) -> tensor<50x91xf32>
    %3 = linalg.generic {indexing_maps = [#map, #map1, #map1], iterator_types = ["parallel", "parallel"]} ins(%arg1, %2 : tensor<91xf32>, tensor<50x91xf32>) outs(%arg0 : tensor<50x91xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %4 = arith.addf %in, %in_0 : f32
      linalg.yield %4 : f32
    } -> tensor<50x91xf32>
    return %3 : tensor<50x91xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.structured.eliminate_empty_tensors %0 : !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.linalg.erase_unnecessary_inputs
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map3 = affine_map<(d0, d1) -> (d1)>
#map4 = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<50x91xf32>, tensor<91xf32>, tensor<50x1280xf32>, tensor<1280x91xf32>) -> tensor<50x91xf32>, sym_name = "eliminate_tensor_empty"}> ({
  ^bb0(%arg1: tensor<50x91xf32>, %arg2: tensor<91xf32>, %arg3: tensor<50x1280xf32>, %arg4: tensor<1280x91xf32>):
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "tensor.empty"() : () -> tensor<50x91xf32>
    %3 = "linalg.fill"(%1, %2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg11: f32, %arg12: f32):
      "linalg.yield"(%arg11) : (f32) -> ()
    }) : (f32, tensor<50x91xf32>) -> tensor<50x91xf32>
    %4 = "linalg.matmul"(%arg3, %arg4, %3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg8: f32, %arg9: f32, %arg10: f32):
      %7 = "arith.mulf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %8 = "arith.addf"(%arg10, %7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (tensor<50x1280xf32>, tensor<1280x91xf32>, tensor<50x91xf32>) -> tensor<50x91xf32>
    %5 = "linalg.generic"(%arg2, %4, %arg1) <{indexing_maps = [#map3, #map4, #map4], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32, %arg7: f32):
      %6 = "arith.addf"(%arg5, %arg6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) : (tensor<91xf32>, tensor<50x91xf32>, tensor<50x91xf32>) -> tensor<50x91xf32>
    "func.return"(%5) : (tensor<50x91xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.structured.eliminate_empty_tensors"(%0) : (!transform.any_op) -> ()
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.linalg.erase_unnecessary_inputs"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}

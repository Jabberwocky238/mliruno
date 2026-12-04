#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply vector patterns to fold unit dims with vector.shape_cast Ops:
///   - DropUnitDimFromElementwiseOps
///   - DropUnitDimsFromScfForOp
///   - DropUnitDimsFromTransposeOp
///
/// Excludes patterns for vector.transfer Ops. This is complemented by
/// shape_cast folding patterns.
#[mlir::op(
    "transform.apply_patterns.vector.drop_unit_dims_with_shape_cast",
    format = "attr-dict"
)]
pub struct ApplyDropUnitDimWithShapeCastPatternsOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_drop_unit_dims_with_shape_cast_accept_0 {
            input: r#"func.func @fixed_width(%arg0 : vector<2x4xf32>) -> vector<2x4xf32> {
  %0 = vector.shape_cast %arg0 : vector<2x4xf32> to vector<8xf32>
  %1 = vector.shape_cast %0 : vector<8xf32> to vector<2x4xf32>
  return %1 : vector<2x4xf32>
}

func.func @scalable(%arg0 : vector<2x[4]xf32>) -> vector<2x[4]xf32> {
  %0 = vector.shape_cast %arg0 : vector<2x[4]xf32> to vector<[8]xf32>
  %1 = vector.shape_cast %0 : vector<[8]xf32> to vector<2x[4]xf32>
  return %1 : vector<2x[4]xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root : !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %root : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %func_op {
      transform.apply_patterns.vector.drop_unit_dims_with_shape_cast
    } : !transform.op<"func.func">
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @fixed_width(%arg0: vector<2x4xf32>) -> vector<2x4xf32> {
    %0 = vector.shape_cast %arg0 : vector<2x4xf32> to vector<8xf32>
    %1 = vector.shape_cast %0 : vector<8xf32> to vector<2x4xf32>
    return %1 : vector<2x4xf32>
  }
  func.func @scalable(%arg0: vector<2x[4]xf32>) -> vector<2x[4]xf32> {
    %0 = vector.shape_cast %arg0 : vector<2x[4]xf32> to vector<[8]xf32>
    %1 = vector.shape_cast %0 : vector<[8]xf32> to vector<2x[4]xf32>
    return %1 : vector<2x[4]xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
      transform.apply_patterns to %0 {
        transform.apply_patterns.vector.drop_unit_dims_with_shape_cast
      } : !transform.op<"func.func">
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x4xf32>) -> vector<2x4xf32>, sym_name = "fixed_width"}> ({
  ^bb0(%arg2: vector<2x4xf32>):
    %3 = "vector.shape_cast"(%arg2) : (vector<2x4xf32>) -> vector<8xf32>
    %4 = "vector.shape_cast"(%3) : (vector<8xf32>) -> vector<2x4xf32>
    "func.return"(%4) : (vector<2x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2x[4]xf32>) -> vector<2x[4]xf32>, sym_name = "scalable"}> ({
  ^bb0(%arg1: vector<2x[4]xf32>):
    %1 = "vector.shape_cast"(%arg1) : (vector<2x[4]xf32>) -> vector<[8]xf32>
    %2 = "vector.shape_cast"(%1) : (vector<[8]xf32>) -> vector<2x[4]xf32>
    "func.return"(%2) : (vector<2x[4]xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.drop_unit_dims_with_shape_cast"() : () -> ()
      }) : (!transform.op<"func.func">) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}

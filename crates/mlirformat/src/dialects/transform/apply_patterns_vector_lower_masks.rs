#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector.create_mask and vector.constant_mask operations
/// should be lowered to finer-grained vector primitives.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op(
    "transform.apply_patterns.vector.lower_masks",
    format = "attr-dict"
)]
pub struct ApplyLowerMasksPatternsOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_lower_masks_accept_0 {
            input: r#"func.func @genbool_1d() -> vector<8xi1> {
  %0 = vector.constant_mask [4] : vector<8xi1>
  return %0 : vector<8xi1>
}


func.func @genbool_2d() -> vector<4x4xi1> {
  %v = vector.constant_mask [2, 2] : vector<4x4xi1>
  return %v: vector<4x4xi1>
}


func.func @genbool_3d() -> vector<2x3x4xi1> {
  %v = vector.constant_mask [1, 1, 3] : vector<2x3x4xi1>
  return %v: vector<2x3x4xi1>
}


func.func @genbool_var_1d(%arg0: index) -> vector<3xi1> {
  %0 = vector.create_mask %arg0 : vector<3xi1>
  return %0 : vector<3xi1>
}


func.func @genbool_var_2d(%arg0: index, %arg1: index) -> vector<2x3xi1> {
  %0 = vector.create_mask %arg0, %arg1 : vector<2x3xi1>
  return %0 : vector<2x3xi1>
}


func.func @genbool_var_3d(%arg0: index, %arg1: index, %arg2: index) -> vector<2x1x7xi1> {
  %0 = vector.create_mask %arg0, %arg1, %arg2 : vector<2x1x7xi1>
  return %0 : vector<2x1x7xi1>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %f = transform.structured.match ops{["func.func"]} in %module_op
      : (!transform.any_op) -> !transform.any_op

    transform.apply_patterns to %f {
      transform.apply_patterns.vector.lower_masks
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @genbool_1d() -> vector<8xi1> {
    %0 = vector.constant_mask [4] : vector<8xi1>
    return %0 : vector<8xi1>
  }
  func.func @genbool_2d() -> vector<4x4xi1> {
    %0 = vector.constant_mask [2, 2] : vector<4x4xi1>
    return %0 : vector<4x4xi1>
  }
  func.func @genbool_3d() -> vector<2x3x4xi1> {
    %0 = vector.constant_mask [1, 1, 3] : vector<2x3x4xi1>
    return %0 : vector<2x3x4xi1>
  }
  func.func @genbool_var_1d(%arg0: index) -> vector<3xi1> {
    %0 = vector.create_mask %arg0 : vector<3xi1>
    return %0 : vector<3xi1>
  }
  func.func @genbool_var_2d(%arg0: index, %arg1: index) -> vector<2x3xi1> {
    %0 = vector.create_mask %arg0, %arg1 : vector<2x3xi1>
    return %0 : vector<2x3xi1>
  }
  func.func @genbool_var_3d(%arg0: index, %arg1: index, %arg2: index) -> vector<2x1x7xi1> {
    %0 = vector.create_mask %arg0, %arg1, %arg2 : vector<2x1x7xi1>
    return %0 : vector<2x1x7xi1>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.vector.lower_masks
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> vector<8xi1>, sym_name = "genbool_1d"}> ({
    %6 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 4>}> : () -> vector<8xi1>
    "func.return"(%6) : (vector<8xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<4x4xi1>, sym_name = "genbool_2d"}> ({
    %5 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 2, 2>}> : () -> vector<4x4xi1>
    "func.return"(%5) : (vector<4x4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<2x3x4xi1>, sym_name = "genbool_3d"}> ({
    %4 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 1, 1, 3>}> : () -> vector<2x3x4xi1>
    "func.return"(%4) : (vector<2x3x4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> vector<3xi1>, sym_name = "genbool_var_1d"}> ({
  ^bb0(%arg6: index):
    %3 = "vector.create_mask"(%arg6) : (index) -> vector<3xi1>
    "func.return"(%3) : (vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> vector<2x3xi1>, sym_name = "genbool_var_2d"}> ({
  ^bb0(%arg4: index, %arg5: index):
    %2 = "vector.create_mask"(%arg4, %arg5) : (index, index) -> vector<2x3xi1>
    "func.return"(%2) : (vector<2x3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> vector<2x1x7xi1>, sym_name = "genbool_var_3d"}> ({
  ^bb0(%arg1: index, %arg2: index, %arg3: index):
    %1 = "vector.create_mask"(%arg1, %arg2, %arg3) : (index, index, index) -> vector<2x1x7xi1>
    "func.return"(%1) : (vector<2x1x7xi1>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.lower_masks"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}

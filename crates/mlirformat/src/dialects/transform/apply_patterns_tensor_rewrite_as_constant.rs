#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor ops (such as tensor.generate) should be replaced with
/// constants (arith.constant) when possible.
#[mlir::op(
    "transform.apply_patterns.tensor.rewrite_as_constant",
    format = "(`aggressive` $aggressive^)? attr-dict"
)]
pub struct ApplyRewriteTensorOpsAsConstantPatternsOp<'a> {
    pub aggressive: bool,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_tensor_rewrite_as_constant_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root : !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %root : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %func_op {
      transform.apply_patterns.tensor.rewrite_as_constant aggressive
    } : !transform.op<"func.func">
    transform.yield
  }
}

func.func @pad_aggressive_fold() -> (tensor<?x?xi32>, tensor<2x2xi32>) {
  %init = arith.constant dense<7> : tensor<2x2xi32>
  %pad_value = arith.constant 0 : i32

  %c1 = arith.constant 1 : index

  %0 = tensor.pad %init low[%c1, %c1] high[%c1, %c1] {
    ^bb0(%arg1: index, %arg2: index):
      tensor.yield %pad_value : i32
  } : tensor<2x2xi32> to tensor<?x?xi32>

  return %0, %init : tensor<?x?xi32>, tensor<2x2xi32>
}
"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
      transform.apply_patterns to %0 {
        transform.apply_patterns.tensor.rewrite_as_constant aggressive
      } : !transform.op<"func.func">
      transform.yield 
    }
  }
  func.func @pad_aggressive_fold() -> (tensor<?x?xi32>, tensor<2x2xi32>) {
    %cst = arith.constant dense<7> : tensor<2x2xi32>
    %c0_i32 = arith.constant 0 : i32
    %c1 = arith.constant 1 : index
    %padded = tensor.pad %cst low[%c1, %c1] high[%c1, %c1] {
    ^bb0(%arg0: index, %arg1: index):
      tensor.yield %c0_i32 : i32
    } : tensor<2x2xi32> to tensor<?x?xi32>
    return %padded, %cst : tensor<?x?xi32>, tensor<2x2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg2: !transform.any_op):
      %4 = "transform.structured.match"(%arg2) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
      "transform.apply_patterns"(%4) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.tensor.rewrite_as_constant"() <{aggressive}> : () -> ()
      }) : (!transform.op<"func.func">) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = () -> (tensor<?x?xi32>, tensor<2x2xi32>), sym_name = "pad_aggressive_fold"}> ({
    %0 = "arith.constant"() <{value = dense<7> : tensor<2x2xi32>}> : () -> tensor<2x2xi32>
    %1 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "tensor.pad"(%0, %2, %2, %2, %2) <{operandSegmentSizes = array<i32: 1, 2, 2>, static_high = array<i64: -9223372036854775808, -9223372036854775808>, static_low = array<i64: -9223372036854775808, -9223372036854775808>}> ({
    ^bb0(%arg0: index, %arg1: index):
      "tensor.yield"(%1) : (i32) -> ()
    }) : (tensor<2x2xi32>, index, index, index, index) -> tensor<?x?xi32>
    "func.return"(%3, %0) : (tensor<?x?xi32>, tensor<2x2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_patterns_tensor_rewrite_as_constant_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root : !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %root : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %func_op {
      transform.apply_patterns.tensor.rewrite_as_constant
    } : !transform.op<"func.func">
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %0 {
      transform.apply_patterns.tensor.rewrite_as_constant
    } : !transform.op<"func.func">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.tensor.rewrite_as_constant"() : () -> ()
    }) : (!transform.op<"func.func">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector.step operations should be lowered to finer-grained
/// vector primitives.
///
/// `index_bitwidth` is the bitwidth used to materialize `index`-typed steps; a
/// bitwidth of 0 leaves them untouched (e.g. to defer to a later, target-aware
/// lowering). It must not exceed the index storage bitwidth. Integer-typed
/// steps are unaffected by this option.
#[mlir::op(
    "transform.apply_patterns.vector.lower_step",
    format = "`index_bitwidth` `=` $index_bitwidth attr-dict"
)]
pub struct ApplyLowerStepPatternsOp<'a> {
    #[attr(int = "i64")]
    pub index_bitwidth: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_lower_step_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @width64(%root : !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %root : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %func_op {
      transform.apply_patterns.vector.lower_step index_bitwidth = 64
    } : !transform.op<"func.func">
    transform.yield
  }

  transform.named_sequence @skip(%root : !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %root : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %func_op {
      transform.apply_patterns.vector.lower_step index_bitwidth = 0
    } : !transform.op<"func.func">
    transform.yield
  }

  transform.named_sequence @width8(%root : !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %root : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %func_op {
      transform.apply_patterns.vector.lower_step index_bitwidth = 8
    } : !transform.op<"func.func">
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @width64(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %0 {
      transform.apply_patterns.vector.lower_step index_bitwidth = 64
    } : !transform.op<"func.func">
    transform.yield 
  }
  transform.named_sequence @skip(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %0 {
      transform.apply_patterns.vector.lower_step index_bitwidth = 0
    } : !transform.op<"func.func">
    transform.yield 
  }
  transform.named_sequence @width8(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %0 {
      transform.apply_patterns.vector.lower_step index_bitwidth = 8
    } : !transform.op<"func.func">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "width64"}> ({
  ^bb0(%arg2: !transform.any_op):
    %2 = "transform.structured.match"(%arg2) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
    "transform.apply_patterns"(%2) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.vector.lower_step"() <{index_bitwidth = 64 : i64}> : () -> ()
    }) : (!transform.op<"func.func">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "skip"}> ({
  ^bb0(%arg1: !transform.any_op):
    %1 = "transform.structured.match"(%arg1) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
    "transform.apply_patterns"(%1) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.vector.lower_step"() <{index_bitwidth = 0 : i64}> : () -> ()
    }) : (!transform.op<"func.func">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "width8"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.vector.lower_step"() <{index_bitwidth = 8 : i64}> : () -> ()
    }) : (!transform.op<"func.func">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

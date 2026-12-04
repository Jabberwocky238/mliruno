#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to rewrite contiguous row-major vector.transfer_read or
/// vector.transfer_write operations to a 1D operation.
#[mlir::op(
    "transform.apply_patterns.vector.flatten_vector_transfer_ops",
    format = "(`target_vector_bitwidth` `=` $target_vector_bitwidth^)? attr-dict"
)]
pub struct ApplyFlattenVectorTransferOpsPatternsOp<'a> {
    #[attr(int = "ui32", default = "4294967295")]
    pub target_vector_bitwidth: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_flatten_vector_transfer_ops_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @flatten(%arg1: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %func {
      transform.apply_patterns.vector.flatten_vector_transfer_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @flatten(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.vector.flatten_vector_transfer_ops
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "flatten"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.vector.flatten_vector_transfer_ops"() <{target_vector_bitwidth = 4294967295 : ui32}> : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

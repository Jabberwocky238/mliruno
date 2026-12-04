#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collection of patterns to bubble up or down data layout ops across other
/// operations.
#[mlir::op(
    "transform.apply_patterns.linalg.data_layout_propagation",
    format = "attr-dict"
)]
pub struct ApplyDataLayoutPropagationPatternsOp<'a> {
    #[attr(default = "false")]
    pub poison_padding: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_linalg_data_layout_propagation_accept_0 {
            input: r#"module @transforms attributes { transform.with_named_sequence } {
  transform.named_sequence @propagate_data_layout(%module: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %module : (!transform.any_op) -> !transform.any_op

    transform.apply_patterns to %func {
      transform.apply_patterns.linalg.data_layout_propagation {poison_padding = true}
      transform.apply_patterns.linalg.extract_slice_sinking
    } : !transform.any_op

    transform.yield
  }
}
"#,
            custom: r#"module @transforms attributes {transform.with_named_sequence} {
  transform.named_sequence @propagate_data_layout(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.linalg.data_layout_propagation {poison_padding = true}
      transform.apply_patterns.linalg.extract_slice_sinking
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "transforms"}> ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "propagate_data_layout"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.linalg.data_layout_propagation"() <{poison_padding = true}> : () -> ()
      "transform.apply_patterns.linalg.extract_slice_sinking"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Simplify the targeted `affine.min` / `affine.max` ops using the
/// `mlir::affine::simplifyAffineMinMaxOps` transform.
///
/// Example:
/// ```text
/// %0 = transform.structured.match ops{["affine.max"]} in %arg1
/// transform.affine.simplify_min_max_affine_ops %0 : !transform.any_op
/// ```
///
/// #### Return modes
///
/// This transform consumes the target handle and does not produce any results.
/// This transforms definitely fails if any of the targeted operations is not an
/// `affine.min` or `affine.max` operation, or if the canonicalization patterns
/// failed to converge.
/// This transform silently fails if none of the operations were simplified.
/// Otherwise, it succeeds.
#[mlir::op(
    "transform.affine.simplify_min_max_affine_ops",
    format = "$target attr-dict `:` type($target)"
)]
pub struct SimplifyMinMaxAffineOpsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept affine_simplify_min_max_affine_ops_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["affine.min", "affine.max"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.affine.simplify_min_max_affine_ops %0 : !transform.any_op
    transform.yield 
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["affine.min", "affine.max"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.affine.simplify_min_max_affine_ops %0 : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["affine.min", "affine.max"]}> : (!transform.any_op) -> !transform.any_op
    "transform.affine.simplify_min_max_affine_ops"(%0) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

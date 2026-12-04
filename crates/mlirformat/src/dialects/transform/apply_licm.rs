#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_licm`: Move loop-invariant code out of a loop-like op
///
/// This transform moves side-effect free, loop invariant code out of the
/// targeted loop-like op. The targeted op must implement the
/// `LoopLikeOpInterface`.
///
/// Note: To move invariant ops from a loop nest, this transform must be applied
/// to each loop of the loop nest, starting with the inner-most loop.
///
/// This transform reads the target handle and modifies the payload.
#[mlir::op(
    "transform.apply_licm",
    format = "`to` $target attr-dict `:` type($target)",
    traits(
        ReportTrackingListenerFailuresOpTrait,
        TransformEachOpTrait
    ),
    effects(custom)
)]
pub struct ApplyLoopInvariantCodeMotionOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_licm_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.apply_licm to %0 : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_licm to %0 : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.for"]}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_licm"(%0) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

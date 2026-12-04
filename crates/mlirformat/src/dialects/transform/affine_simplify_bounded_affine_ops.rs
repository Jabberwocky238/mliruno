#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Attribute;
use alloc::format;

///
/// Simplify the targeted affine.min / affine.max ops given the supplied
/// lower and upper bounds for values that may be used as target op operands.
///
/// Example:
/// ```text
/// %0 = transform.structured.match ops{["affine.min", "affine.max"]} in %arg1
/// %1 = transform.structured.match ops{["gpu.lane_id"]} in %arg1
/// transform.affine.simplify_bounded_affine_ops %0 with [%1] within [0] and [32]
///
/// // Multiple bounds can be specified.
/// transform.affine.simplify_bounded_affine_ops %0 with [%1, %2] within [0, 5] and [32, 50]
/// ```
///
/// Bounded op handles (`%1` and `%2) must be mapped to ops that have a single
/// result of index type. The sets of target ops and bounded ops must not
/// overlap.
///
/// #### Return modes
///
/// Target ops must be affine.min or affine.max ops. This transform consumes the
/// target handle and does not produce any handle. It reads the bounded op
/// handles.
///
/// TODO: Support affine.apply targets.
/// TODO: Allow mixed PDL_Operation/int64_t for lower_bounds and upper_bounds.
#[mlir::op(
    "transform.affine.simplify_bounded_affine_ops",
    format = "$target `with` `[` ($bounded_values^ `:` type($bounded_values))? `]` `within` $lower_bounds `and` $upper_bounds attr-dict `:` type($target)",
    verifier
)]
pub struct SimplifyBoundedAffineOpsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(bounded_values_ty)]
    pub bounded_values: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub lower_bounds: Attribute<'a>,
    #[attr(dense = "i64")]
    pub upper_bounds: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub bounded_values_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for SimplifyBoundedAffineOpsOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let n = v.ssa().operands(op).len().saturating_sub(1);
            for (prop, what) in [("lower_bounds", "lower"), ("upper_bounds", "upper")] {
                let k = match crate::Op::prop(self, prop).as_ref() {
                    Some(Attribute::Array(xs)) => xs.len(),
                    Some(Attribute::DenseArray { values, .. }) => values.len(),
                    _ => continue,
                };
                if k != n {
                    return Err(format!("incorrect number of {what} bounds, expected {n} but found {k}"));
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify affine_simplify_bounded_affine_ops_reject_verify_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["affine.min"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.affine.simplify_bounded_affine_ops %0 with [] within [0] and [] : !transform.any_op
    transform.yield
  }
}
"#,
            error: r#"'transform.affine.simplify_bounded_affine_ops' op incorrect number of lower bounds, expected 0 but found 1"#,
        }
        reject_verify affine_simplify_bounded_affine_ops_reject_verify_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["affine.min"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.affine.simplify_bounded_affine_ops %0 with [] within [] and [5] : !transform.any_op
    transform.yield
  }
}
"#,
            error: r#"'transform.affine.simplify_bounded_affine_ops' op incorrect number of upper bounds, expected 0 but found 1"#,
        }
        accept affine_simplify_bounded_affine_ops_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["affine.min", "affine.max"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.match ops{["test.some_op"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.affine.simplify_bounded_affine_ops %0 with [%1 : !transform.any_op] within [0] and [20] : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["affine.min", "affine.max"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.match ops{["test.some_op"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.affine.simplify_bounded_affine_ops %0 with[%1 : !transform.any_op] within [0] and [20] : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["affine.min", "affine.max"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.match"(%arg0) <{ops = ["test.some_op"]}> : (!transform.any_op) -> !transform.any_op
    "transform.affine.simplify_bounded_affine_ops"(%0, %1) <{lower_bounds = array<i64: 0>, upper_bounds = array<i64: 20>}> : (!transform.any_op, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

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
#[mlir::op("transform.affine.simplify_min_max_affine_ops", format = "$target attr-dict `:` type($target)")]
pub struct SimplifyMinMaxAffineOpsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}

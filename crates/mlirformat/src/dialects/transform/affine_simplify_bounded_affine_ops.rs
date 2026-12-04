#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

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
#[mlir::op("transform.affine.simplify_bounded_affine_ops", format = "$target `with` `[` ($bounded_values^ `:` type($bounded_values))? `]` `within` $lower_bounds `and` $upper_bounds attr-dict `:` type($target)")]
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

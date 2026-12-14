use super::*;

#[mlir::op(
    "transform.affine.simplify_bounded_affine_ops",
    format = "$target `with` `[` ($bounded_values^ `:` type($bounded_values))? `]` `within` $lower_bounds `and` $upper_bounds attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(bounded_values), SimplifyBoundedAffineOps(bounded_values, lower_bounds, upper_bounds), DenseI64ArrayAttr(lower_bounds), DenseI64ArrayAttr(upper_bounds))
)]
pub struct SimplifyBoundedAffineOpsOp {
    pub target: ValueId,
    pub bounded_values: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub lower_bounds: Attribute<'static>,
    #[attr(dense = "i64")]
    pub upper_bounds: Attribute<'static>,
}

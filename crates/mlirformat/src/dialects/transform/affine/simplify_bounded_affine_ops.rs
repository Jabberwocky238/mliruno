use super::*;

#[mlir::op(
    "transform.affine.simplify_bounded_affine_ops",
    format = "$target `with` `[` ($bounded_values^ `:` type($bounded_values))? `]` `within` $lower_bounds `and` $upper_bounds attr-dict `:` type($target)"
)]
pub struct SimplifyBoundedAffineOpsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(bounded_values_ty)]
    pub bounded_values: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub lower_bounds: Attribute<'static>,
    #[attr(dense = "i64")]
    pub upper_bounds: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub bounded_values_ty: Vec<Type<'static>>,
}

use super::*;

#[mlir::op(
    "transform.affine.simplify_min_max_affine_ops",
    format = "$target attr-dict `:` type($target)",
    traits(TransformHandleTypeInterface(target))
)]
pub struct SimplifyMinMaxAffineOpsOp {
    pub target: ValueId,
}

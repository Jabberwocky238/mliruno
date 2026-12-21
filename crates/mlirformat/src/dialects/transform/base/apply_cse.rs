use super::*;

#[mlir::op(
    "transform.apply_cse",
    format = "`to` $target attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target))
)]
pub struct ApplyCommonSubexpressionEliminationOp {
    pub target: ValueId,
}

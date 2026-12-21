use super::*;

#[mlir::op(
    "transform.verify",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target))
)]
pub struct VerifyOp {
    pub target: ValueId,
}

use super::*;

#[mlir::op(
    "transform.structured.linalg_copy_to_memref",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LinalgCopyToMemrefOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}

use super::*;

#[mlir::op(
    "transform.structured.linalg_copy_to_memref",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LinalgCopyToMemrefOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}

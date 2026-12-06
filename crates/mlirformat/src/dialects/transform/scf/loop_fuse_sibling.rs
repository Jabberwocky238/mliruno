use super::*;

#[mlir::op(
    "transform.loop.fuse_sibling",
    format = "$target `into` $source attr-dict `:` functional-type(operands, results)",
    results(fused_loop),
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct LoopFuseSiblingOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(source_ty)]
    pub source: ValueId,
    pub target_ty: Type<'static>,
    pub source_ty: Type<'static>,
    pub fused_loop: Type<'static>,
}

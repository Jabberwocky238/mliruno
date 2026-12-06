use super::*;

#[mlir::op(
    "transform.loop.fuse_sibling",
    format = "$target `into` $source attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct LoopFuseSiblingOp {
    pub target: ValueId,
    pub source: ValueId,
    pub fused_loop: Type<'static>,
}

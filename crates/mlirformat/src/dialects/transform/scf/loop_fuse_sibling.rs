use super::*;

#[mlir::op(
    "transform.loop.fuse_sibling",
    format = "$target `into` $source attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(source), TransformHandleTypeInterface(fused_loop))
)]
pub struct LoopFuseSiblingOp {
    pub target: ValueId,
    pub source: ValueId,
    pub fused_loop: Type<'static>,
}

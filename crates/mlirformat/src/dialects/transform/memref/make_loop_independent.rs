use super::*;

#[mlir::op(
    "transform.memref.make_loop_independent",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct MemRefMakeLoopIndependentOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'static>,
    pub transformed: Type<'static>,
}

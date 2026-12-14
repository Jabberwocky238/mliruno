use super::*;

#[mlir::op(
    "transform.memref.make_loop_independent",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), I64Attr(num_loops))
)]
pub struct MemRefMakeLoopIndependentOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'static>,
    pub transformed: Type<'static>,
}

use super::*;

#[mlir::op(
    "transform.memref.make_loop_independent",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct MemRefMakeLoopIndependentOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}

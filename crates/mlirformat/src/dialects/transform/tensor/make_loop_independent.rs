use super::*;

#[mlir::op(
    "transform.tensor.make_loop_independent",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct MakeLoopIndependentOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'static>,
    pub transformed: Type<'static>,
}

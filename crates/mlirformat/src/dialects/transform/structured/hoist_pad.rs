use super::*;

#[mlir::op(
    "transform.structured.hoist_pad",
    format = "$target `by` $num_loops `loops` (`,` `transpose` `by` $transpose^)? attr-dict `:` functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct HoistPadOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'static>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub transpose: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}

use super::*;

#[mlir::op(
    "transform.structured.hoist_pad.build_packing_loop_nest",
    format = "$target `above` $loop (`,` `transpose` `by` $transpose^)? attr-dict `:` functional-type(operands, results)",
    results(packing_loop),
    traits(ReportTrackingListenerFailuresOpTrait)
)]
pub struct HoistPadBuildPackingLoopNestOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(loop_ty, name = "loop")]
    pub loop_: ValueId,
    #[attr(dense = "i64", default = "array<i64>")]
    pub transpose: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub loop_ty: Type<'static>,
    pub packing_loop: Type<'static>,
}

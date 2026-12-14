use super::*;

#[mlir::op(
    "transform.structured.hoist_pad.build_packing_loop_nest",
    format = "$target `above` $loop (`,` `transpose` `by` $transpose^)? attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(loop_), TransformHandleTypeInterface(packing_loop), HoistPadTranspose(transpose), DenseI64ArrayAttr(transpose))
)]
pub struct HoistPadBuildPackingLoopNestOp {
    pub target: ValueId,
    #[name = "loop"]
    pub loop_: ValueId,
    #[attr(dense = "i64", default = "array<i64>")]
    pub transpose: Option<Attribute<'static>>,
    pub packing_loop: Type<'static>,
}

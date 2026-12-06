use super::*;

#[mlir::op(
    "transform.func.cast_and_call",
    format = "($function_name^)? ($function^)? ( `(` $inputs^ `)` )? ( `->` $outputs^ )? (`after` $insert_after^):(`before`)? $insertion_point ($conversions^)? attr-dict `:` functional-type(operands, results)",
    results(result),
    traits(AttrSizedOperandSegments, HasOnlyGraphRegion, NoTerminator, ReportTrackingListenerFailuresOpTrait, SingleBlock)
)]
pub struct CastAndCallOp {
    #[slot(insertion_point_ty)]
    pub insertion_point: ValueId,
    #[attr]
    pub insert_after: bool,
    #[slot(inputs_ty)]
    pub inputs: Option<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Option<ValueId>,
    pub function_name: Option<Attribute<'static>>,
    #[slot(function_ty)]
    pub function: Option<ValueId>,
    #[region]
    pub conversions: RegionId,
    pub insertion_point_ty: Type<'static>,
    pub inputs_ty: Option<Type<'static>>,
    pub outputs_ty: Option<Type<'static>>,
    pub function_ty: Option<Type<'static>>,
    pub result: Type<'static>,
}

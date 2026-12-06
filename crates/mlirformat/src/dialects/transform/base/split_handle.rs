use super::*;

#[mlir::op(
    "transform.split_handle",
    format = "$handle attr-dict `:` functional-type(operands, results)",
    results(results),
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct SplitHandleOp {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[attr(default = "true")]
    pub pass_through_empty_handle: Option<Attribute<'static>>,
    #[attr(default = "true")]
    pub fail_on_payload_too_small: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub overflow_result: Option<Attribute<'static>>,
    pub handle_ty: Type<'static>,
    pub results: Vec<Type<'static>>,
}

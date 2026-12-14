use super::*;

#[mlir::op(
    "transform.split_handle",
    format = "$handle attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, SplitHandle(handle, overflow_result, results), BoolAttr(pass_through_empty_handle), BoolAttr(fail_on_payload_too_small), I64Attr(overflow_result))
)]
pub struct SplitHandleOp {
    pub handle: ValueId,
    #[attr(default = "true")]
    pub pass_through_empty_handle: Option<Attribute<'static>>,
    #[attr(default = "true")]
    pub fail_on_payload_too_small: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub overflow_result: Option<Attribute<'static>>,
    pub results: Vec<Type<'static>>,
}

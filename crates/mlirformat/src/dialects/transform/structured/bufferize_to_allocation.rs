use super::*;

#[mlir::op(
    "transform.structured.bufferize_to_allocation",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformHandleTypeInterface(target), BufferizeToAllocation(memcpy_op, alloc_op), StrAttr(memcpy_op), StrAttr(alloc_op))
)]
pub struct BufferizeToAllocationOp {
    pub target: ValueId,
    pub memory_space: Option<Attribute<'static>>,
    #[attr(default = r#""bufferization.materialize_in_destination""#)]
    pub memcpy_op: Option<Attribute<'static>>,
    #[attr(default = r#""memref.alloc""#)]
    pub alloc_op: Option<Attribute<'static>>,
    pub bufferize_destination_only: bool,
    pub emit_dealloc: bool,
    #[dtype(is = "!transform.any_value")]
    pub allocated_buffer: Type<'static>,
    #[dtype(is = "!transform.any_op")]
    pub new_ops: Type<'static>,
}

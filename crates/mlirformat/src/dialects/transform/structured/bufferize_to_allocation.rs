use super::*;

#[mlir::op(
    "transform.structured.bufferize_to_allocation",
    format = "$target attr-dict `:` type($target)",
    results(allocated_buffer, new_ops),
    traits(ReportTrackingListenerFailuresOpTrait)
)]
pub struct BufferizeToAllocationOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub memory_space: Option<Attribute<'static>>,
    #[attr(default = r#""bufferization.materialize_in_destination""#)]
    pub memcpy_op: Option<Attribute<'static>>,
    #[attr(default = r#""memref.alloc""#)]
    pub alloc_op: Option<Attribute<'static>>,
    #[attr]
    pub bufferize_destination_only: bool,
    #[attr]
    pub emit_dealloc: bool,
    pub target_ty: Type<'static>,
    pub allocated_buffer: Type<'static>,
    pub new_ops: Type<'static>,
}

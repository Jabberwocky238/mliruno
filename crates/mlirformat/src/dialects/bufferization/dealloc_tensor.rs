use super::*;

#[mlir::op("bufferization.dealloc_tensor", format = "$tensor attr-dict `:` type($tensor)")]
pub struct DeallocTensorOp {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'static>,
}

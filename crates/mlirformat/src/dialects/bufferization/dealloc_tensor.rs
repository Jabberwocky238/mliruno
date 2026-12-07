use super::*;

#[mlir::op(
    "bufferization.dealloc_tensor",
    format = "$tensor attr-dict `:` type($tensor)"
)]
pub struct DeallocTensorOp {
    pub tensor: ValueId,
}

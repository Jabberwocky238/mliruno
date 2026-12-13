use super::*;

#[mlir::op(
    "sparse_tensor.print",
    format = "$tensor attr-dict `:` type($tensor)",
)]
pub struct PrintOp {
    pub tensor: ValueId,
}

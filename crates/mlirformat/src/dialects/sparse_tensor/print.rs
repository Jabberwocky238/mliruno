use super::*;

#[mlir::op(
    "sparse_tensor.print",
    format = "$tensor attr-dict `:` type($tensor)",
    traits(AnySparseTensor(tensor))
)]
pub struct PrintOp {
    pub tensor: ValueId,
}

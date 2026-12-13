use super::*;

#[mlir::op(
    "sparse_tensor.values",
    format = "$tensor attr-dict `:` type($tensor) `to` type($result)",
)]
pub struct ToValuesOp {
    pub tensor: ValueId,
    pub result: Type<'static>,
}

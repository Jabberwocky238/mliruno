use super::*;

#[mlir::op(
    "sparse_tensor.positions",
    format = "$tensor attr-dict `:` type($tensor) `to` type($result)",
)]
pub struct ToPositionsOp {
    pub tensor: ValueId,
    #[attr(int = "index")]
    pub level: Attribute<'static>,
    pub result: Type<'static>,
}

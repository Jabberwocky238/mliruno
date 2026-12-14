use super::*;

#[mlir::op(
    "sparse_tensor.positions",
    format = "$tensor attr-dict `:` type($tensor) `to` type($result)",
    traits(AnySparseTensor(tensor), AnyTypeOf<AnyNon0RankedMemRef>(result), ToPositions(tensor, level, result))
)]
pub struct ToPositionsOp {
    pub tensor: ValueId,
    #[attr(int = "index")]
    pub level: Attribute<'static>,
    pub result: Type<'static>,
}

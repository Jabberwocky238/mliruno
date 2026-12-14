use super::*;

#[mlir::op(
    "sparse_tensor.values",
    format = "$tensor attr-dict `:` type($tensor) `to` type($result)",
    traits(AnySparseTensor(tensor), AnyTypeOf<AnyNon0RankedMemRef>(result), ToValues(tensor, result))
)]
pub struct ToValuesOp {
    pub tensor: ValueId,
    pub result: Type<'static>,
}

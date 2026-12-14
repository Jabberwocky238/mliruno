use super::*;

#[mlir::op(
    "sparse_tensor.coordinates_buffer",
    format = "$tensor attr-dict `:` type($tensor) `to` type($result)",
    traits(AnySparseTensor(tensor), AnyTypeOf<AnyNon0RankedMemRef>(result), ToCoordinatesBuffer(tensor))
)]
pub struct ToCoordinatesBufferOp {
    pub tensor: ValueId,
    pub result: Type<'static>,
}

use super::*;

use mlircontext::Attr;

#[mlir::op(
    "sparse_tensor.coordinates",
    format = "$tensor attr-dict `:` type($tensor) `to` type($result)",
    traits(AnySparseTensor(tensor), AnyTypeOf<AnyNon0RankedMemRef>(result), ToCoordinates(tensor, level, result))
)]
pub struct ToCoordinatesOp {
    pub tensor: ValueId,
    #[attr(int = "index")]
    pub level: Attr,
    pub result: Ty,
}

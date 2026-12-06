use super::*;

#[mlir::op(
    "bufferization.to_tensor",
    format = "$buffer (`restrict` $restrict^)? (`writable` $writable^)? attr-dict `:` type($buffer) `to` type($result)",
    results(result),
    traits(SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct ToTensorOp {
    #[slot(buffer_ty)]
    pub buffer: ValueId,
    #[attr]
    pub restrict: bool,
    #[attr]
    pub writable: bool,
    pub buffer_ty: Type<'static>,
    pub result: Type<'static>,
}

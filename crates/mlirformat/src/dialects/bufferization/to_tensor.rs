use super::*;

#[mlir::op(
    "bufferization.to_tensor",
    format = "$buffer (`restrict` $restrict^)? (`writable` $writable^)? attr-dict `:` type($buffer) `to` type($result)",
    traits(SameOperandsAndResultElementType, SameOperandsAndResultShape)
)]
pub struct ToTensorOp {
    pub buffer: ValueId,
    #[attr]
    pub restrict: bool,
    #[attr]
    pub writable: bool,
    pub result: Type<'static>,
}

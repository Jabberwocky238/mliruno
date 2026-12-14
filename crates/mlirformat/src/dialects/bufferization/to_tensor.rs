use super::*;

#[mlir::op(
    "bufferization.to_tensor",
    format = "$buffer (`restrict` $restrict^)? (`writable` $writable^)? attr-dict `:` type($buffer) `to` type($result)",
    traits(SameOperandsAndResultElementType, SameOperandsAndResultShape, Reads(buffer))
)]
pub struct ToTensorOp {
    pub buffer: ValueId,
    pub restrict: bool,
    pub writable: bool,
    pub result: Type<'static>,
}

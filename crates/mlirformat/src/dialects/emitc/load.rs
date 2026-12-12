use super::*;

/// Load an lvalue into an SSA value.
#[mlir::op(
    "emitc.load",
    format = "$operand attr-dict `:` type($operand)"
)]
pub struct LoadOp {
    #[dtype(stripped = "!emitc.lvalue")]
    pub operand: ValueId,
    pub result: Type<'static>,
}

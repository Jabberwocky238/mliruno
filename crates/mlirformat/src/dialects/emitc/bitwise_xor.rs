use super::*;

/// Bitwise xor operation
#[mlir::op(
    "emitc.bitwise_xor",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct BitwiseXorOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}

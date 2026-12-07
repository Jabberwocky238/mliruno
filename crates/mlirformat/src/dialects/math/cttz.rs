use super::*;

#[mlir::op(
    "math.cttz",
    format = "$operand attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CountTrailingZerosOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}

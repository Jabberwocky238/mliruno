use super::*;

#[mlir::op(
    "math.ctpop",
    format = "$operand attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CtPopOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}

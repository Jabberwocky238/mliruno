use super::*;

#[mlir::op(
    "math.ctlz",
    format = "$operand attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CountLeadingZerosOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}

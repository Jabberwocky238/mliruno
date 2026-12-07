use super::*;

#[mlir::op(
    "math.absi",
    format = "$operand attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct AbsIOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}

use super::*;

#[mlir::op(
    "math.absi",
    format = "$operand attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct AbsIOp {
    pub operand: ValueId,
    pub result: Ty,
}

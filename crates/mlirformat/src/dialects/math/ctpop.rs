use super::*;

#[mlir::op(
    "math.ctpop",
    format = "$operand attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CtPopOp {
    pub operand: ValueId,
    pub result: Ty,
}

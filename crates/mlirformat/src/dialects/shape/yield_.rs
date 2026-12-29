use super::*;

/// Returns the value to parent op
#[mlir::op(
    "shape.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator, ReturnLike),
    verify(YieldMatchesParent(operands))
)]
pub struct YieldOp {
    pub operands: Vec<ValueId>,
}

use super::*;

#[mlir::op(
    "transform.yield",
    format = "operands attr-dict (`:` type($operands)^)?",
    traits(IsTerminator)
)]
pub struct YieldOp {
    pub operands: Vec<ValueId>,
}

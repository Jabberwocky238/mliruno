use super::*;

#[mlir::op(
    "vector.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator, ReturnLike, AnyType(operands))
)]
pub struct YieldOp {
    pub operands: Vec<ValueId>,
}
